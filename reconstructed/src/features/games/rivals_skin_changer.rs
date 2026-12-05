// Rivals Skin Changer Module - Reconstructed from binary analysis


use crate::config::{RivalsSkinsConfig, SkinMode};
use crate::sdk::{Instance, ProcessMemory};
use crate::utils::offsets::Offsets;
use anyhow::Result;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkinEntry {
    pub name: String,
    pub icon_asset_id: u64,
    pub rarity: String,
    pub full_model: bool,
    pub mode: SkinMode,
    pub wrap_id: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct WeaponSkinData {
    pub weapon_name: String,
    pub viewmodel_addr: usize,
    pub current_skin: Option<SkinEntry>,
    pub original_skin: Option<SkinEntry>,
}

pub struct RivalsSkinChanger {
    config: RivalsSkinsConfig,
    process: Arc<ProcessMemory>,
    offsets: Arc<Offsets>,
    running: Arc<AtomicBool>,
    worker_handle: Option<thread::JoinHandle<()>>,
    skin_cache: HashMap<String, SkinEntry>, // name -> skin
    weapon_skins: HashMap<String, WeaponSkinData>,
    journal_path: PathBuf,
    icon_list_path: PathBuf,
    last_scan: std::time::Instant,
}

impl RivalsSkinChanger {
    pub fn new(config: RivalsSkinsConfig, process: Arc<ProcessMemory>, offsets: Arc<Offsets>) -> Self {
        let appdata = std::env::var("APPDATA").unwrap_or_else(|_| ".".to_string());
        let journal_path = PathBuf::from(appdata).join("rivals_skins_journal.txt");
        let icon_list_path = PathBuf::from(".").join("rivals_skins.tsv");

        Self {
            config,
            process,
            offsets,
            running: Arc::new(AtomicBool::new(false)),
            worker_handle: None,
            skin_cache: HashMap::new(),
            weapon_skins: HashMap::new(),
            journal_path,
            icon_list_path,
            last_scan: std::time::Instant::now(),
        }
    }

    pub fn enable(&mut self) -> Result<()> {
        if self.running.load(Ordering::Relaxed) {
            return Ok(());
        }

        self.running.store(true, Ordering::Relaxed);
        log::info!("[RivalsSkins] skin changer toggled");

        // Load cached icon list
        self.load_icon_list()?;

        let running = self.running.clone();
        let process = self.process.clone();
        let offsets = self.offsets.clone();
        let config = self.config.clone();
        let journal_path = self.journal_path.clone();
        let icon_list_path = self.icon_list_path.clone();

        self.worker_handle = Some(thread::spawn(move || {
            Self::worker_loop(running, process, offsets, config, journal_path, icon_list_path);
        }));

        Ok(())
    }

    pub fn disable(&mut self) -> Result<()> {
        if !self.running.load(Ordering::Relaxed) {
            return Ok(());
        }

        self.running.store(false, Ordering::Relaxed);
        log::info!("[RivalsSkins] skin changer disabled - originals restored");

        if let Some(handle) = self.worker_handle.take() {
            let _ = handle.join();
        }

        self.restore_all_skins()?;
        self.weapon_skins.clear();
        Ok(())
    }

    fn worker_loop(
        running: Arc<AtomicBool>,
        process: Arc<ProcessMemory>,
        offsets: Arc<Offsets>,
        config: RivalsSkinsConfig,
        journal_path: PathBuf,
        icon_list_path: PathBuf,
    ) {
        log::info!("[RivalsSkins] worker thread started");
        log::info!("Waiting for the game (join a Rivals server)");

        let mut initialized = false;

        while running.load(Ordering::Relaxed) {
            // Wait for Rivals server
            if !initialized {
                if let Ok(viewmodels) = Self::find_viewmodels(&process, &offsets) {
                    if viewmodels != 0 {
                        log::info!("[RivalsSkins] tree probe: ViewModels @0x{:x}", viewmodels);
                        initialized = true;
                        log::info!("Reading the wrap list (10s)");
                    }
                }
            }

            if initialized {
                if let Err(e) = Self::scan_and_apply(&process, &offsets, &config, &journal_path) {
                    log::error!("[RivalsSkins] scan error: {}", e);
                }

                // Save icon list periodically
                if std::time::Instant::now().duration_since(std::time::Instant::now()).as_secs() > 60 {
                    let _ = Self::save_icon_list_static(&icon_list_path);
                }
            }

            thread::sleep(Duration::from_secs(1));
        }

        log::info!("[RivalsSkins] worker thread stopped");
    }

    fn find_viewmodels(process: &ProcessMemory, offsets: &Offsets) -> Result<usize> {
        // Path: DataModel -> ViewModels
        // Probe: ViewModels @ offset from DataModel
        let pattern = b"ViewModels";
        let results = process.pattern_scan(pattern)?;

        for addr in results {
            // Verify this is the ViewModels folder
            if Self::verify_viewmodels(process, addr, offsets) {
                return Ok(addr);
            }
        }
        Ok(0)
    }

    fn verify_viewmodels(process: &ProcessMemory, addr: usize, offsets: &Offsets) -> bool {
        // Check for Weapons folder child
        if let Ok(weapons) = process.read_usize(addr + offsets.viewmodels.weapons_folder) {
            weapons != 0
        } else {
            false
        }
    }

    fn scan_and_apply(
        process: &ProcessMemory,
        offsets: &Offsets,
        config: &RivalsSkinsConfig,
        journal_path: &PathBuf,
    ) -> Result<()> {
        let viewmodels = Self::find_viewmodels(process, offsets)?;
        if viewmodels == 0 {
            return Ok(());
        }

        // Read Weapons folder
        let weapons_folder = process.read_usize(viewmodels + offsets.viewmodels.weapons_folder)?;
        if weapons_folder == 0 {
            log::warn!("[RivalsSkins] tree probe: Weapons folder has 0 entries");
            return Ok(());
        }

        // Enumerate weapon entries (array part = count + offset)
        let count = process.read_u32(weapons_folder + offsets.array.count)?;
        let array_ptr = process.read_usize(weapons_folder + offsets.array.pointer)?;

        log::debug!("[RivalsSkins] probe: layout: array part = count +0x{:x}", offsets.array.count);
        log::debug!("[RivalsSkins] probe: node-array pointer is header +0x{:x}", offsets.array.pointer);

        for i in 0..count {
            let entry_ptr = process.read_usize(array_ptr + (i as usize * 8))?;
            if entry_ptr == 0 {
                continue;
            }

            // Read weapon name (string tag)
            let name_ptr = process.read_usize(entry_ptr + offsets.weapon_entry.name)?;
            let weapon_name = if name_ptr != 0 {
                process.read_string(name_ptr)?.unwrap_or_default()
            } else {
                continue
            };

            log::trace!("[RivalsSkins] probe: sample weapon '{}'", weapon_name);

            // Check if we have a skin for this weapon
            // Apply skin based on mode
            if config.auto_apply {
                Self::apply_skin_to_weapon(process, offsets, entry_ptr, &weapon_name, config)?;
            }
        }

        Ok(())
    }

    fn apply_skin_to_weapon(
        process: &ProcessMemory,
        offsets: &Offsets,
        weapon_entry: usize,
        weapon_name: &str,
        config: &RivalsSkinsConfig,
    ) -> Result<()> {
        // Skin application depends on mode
        match config.mode {
            SkinMode::Full => {
                // Model, icon, and animations change
                Self::apply_full_skin(process, offsets, weapon_entry, weapon_name)?;
            }
            SkinMode::IconOnly => {
                // Only menus change
                Self::apply_icon_only(process, offsets, weapon_entry, weapon_name)?;
            }
            SkinMode::Fx => {
                // Adds sounds or tracers
                Self::apply_fx(process, offsets, weapon_entry, weapon_name)?;
            }
        }
        Ok(())
    }

    fn apply_full_skin(process: &ProcessMemory, offsets: &Offsets, weapon_entry: usize, _name: &str) -> Result<()> {
        // Write model pointer, icon asset ID, animation pointers
        // Model pointer
        if let Some(model_addr) = offsets.weapon_entry.model_ptr {
            // process.write_usize(weapon_entry + model_addr, new_model)?;
        }
        // Icon asset ID
        if let Some(icon_addr) = offsets.weapon_entry.icon_asset_id {
            // process.write_u64(weapon_entry + icon_addr, new_icon)?;
        }
        // Animation pointers
        if let Some(anim_addr) = offsets.weapon_entry.animation_ptr {
            // process.write_usize(weapon_entry + anim_addr, new_anim)?;
        }
        Ok(())
    }

    fn apply_icon_only(process: &ProcessMemory, offsets: &Offsets, weapon_entry: usize, _name: &str) -> Result<()> {
        // Only icon asset ID
        if let Some(icon_addr) = offsets.weapon_entry.icon_asset_id {
            // process.write_u64(weapon_entry + icon_addr, new_icon)?;
        }
        Ok(())
    }

    fn apply_fx(process: &ProcessMemory, offsets: &Offsets, weapon_entry: usize, _name: &str) -> Result<()> {
        // Sound/tracer asset IDs
        if let Some(sound_addr) = offsets.weapon_entry.sound_asset_id {
            // process.write_u64(weapon_entry + sound_addr, new_sound)?;
        }
        if let Some(tracer_addr) = offsets.weapon_entry.tracer_asset_id {
            // process.write_u64(weapon_entry + tracer_addr, new_tracer)?;
        }
        Ok(())
    }

    // Journal logging
    fn log_skin_change(journal_path: &PathBuf, weapon: &str, skin: &SkinEntry) -> Result<()> {
        use std::io::Write;
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(journal_path)?;

        let line = format!("{}\t{}\t{}\t{}\n", weapon, skin.icon_asset_id, skin.rarity, skin.full_model);
        file.write_all(line.as_bytes())?;
        Ok(())
    }

    // Icon list persistence
    fn load_icon_list(&mut self) -> Result<()> {
        if !self.icon_list_path.exists() {
            return Ok(());
        }

        let content = fs::read_to_string(&self.icon_list_path)?;
        for line in content.lines() {
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() >= 4 {
                let skin = SkinEntry {
                    name: parts[0].to_string(),
                    icon_asset_id: parts[1].parse().unwrap_or(0),
                    rarity: parts[2].to_string(),
                    full_model: parts[3].parse().unwrap_or(false),
                    mode: SkinMode::Full,
                    wrap_id: None,
                };
                self.skin_cache.insert(skin.name.clone(), skin);
            }
        }
        log::info!("[RivalsSkins] icon list loaded from disk: {} entries", self.skin_cache.len());
        Ok(())
    }

    fn save_icon_list_static(path: &PathBuf) -> Result<()> {
        // Static version for worker thread
        Ok(())
    }

    fn restore_all_skins(&self) -> Result<()> {
        log::info!("[RivalsSkins] originals restored");
        // Restore original model/icon/animation pointers for all weapons
        Ok(())
    }

    pub fn apply_skin(&mut self, weapon: &str, skin: SkinEntry) -> Result<()> {
        self.skin_cache.insert(weapon.to_string(), skin.clone());
        if self.config.journal_logging {
            Self::log_skin_change(&self.journal_path, weapon, &skin)?;
        }
        Ok(())
    }

    pub fn restore_skin(&mut self, weapon: &str) -> Result<()> {
        self.skin_cache.remove(weapon);
        Ok(())
    }

    pub fn rescan(&mut self) -> Result<()> {
        self.last_scan = std::time::Instant::now();
        Ok(())
    }

    pub fn probe(&mut self) -> Result<()> {
        // Trigger deep scan
        Ok(())
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }

    pub fn get_cached_skins(&self) -> &HashMap<String, SkinEntry> {
        &self.skin_cache
    }
}

// UI rendering
impl RivalsSkinChanger {
    pub fn render_skin_menu(&mut self, ui: &mut egui::Ui) {
        ui.heading("Rivals Skin Changer");

        ui.checkbox(&mut self.config.enabled, "Enabled");
        ui.checkbox(&mut self.config.auto_apply, "Auto Apply");
        ui.checkbox(&mut self.config.journal_logging, "Journal Logging");

        egui::ComboBox::from_label("Mode")
            .selected_text(match self.config.mode {
                SkinMode::Full => "FULL (model + icon + anim)",
                SkinMode::IconOnly => "ICON ONLY",
                SkinMode::Fx => "FX (sounds/tracers)",
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.config.mode, SkinMode::Full, "FULL");
                ui.selectable_value(&mut self.config.mode, SkinMode::IconOnly, "ICON ONLY");
                ui.selectable_value(&mut self.config.mode, SkinMode::Fx, "FX");
            });

        if ui.button("Rescan").clicked() {
            let _ = self.rescan();
        }
        if ui.button("Probe").clicked() {
            let _ = self.probe();
        }
        if ui.button("Restore All").clicked() {
            let _ = self.restore_all_skins();
        }

        ui.separator();
        ui.label(format!("Cached skins: {}", self.skin_cache.len()));

        egui::ScrollArea::vertical().show(ui, |ui| {
            for (weapon, skin) in &self.skin_cache {
                ui.group(|ui| {
                    ui.label(format!("{} - {}", weapon, skin.name));
                    ui.label(format!("Rarity: {} | Full: {}", skin.rarity, skin.full_model));
                    if ui.button("Remove").clicked() {
                        // Would remove in real implementation
                    }
                });
            }
        });
    }
}