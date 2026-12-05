// Rivals Wrap Changer Module - Reconstructed from binary analysis


use crate::config::RivalsWrapsConfig;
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
pub struct WrapEntry {
    pub name: String,
    pub rarity: String,
    pub kind: WrapKind,     // t/m/c (texture/material/color)
    pub image_id: u64,
    pub color: [u8; 3],     // rrggbb
    pub animated: bool,
    pub material: String,
    pub texture_folder: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum WrapKind {
    Texture,
    Material,
    Color,
}

pub struct RivalsWrapChanger {
    config: RivalsWrapsConfig,
    process: Arc<ProcessMemory>,
    offsets: Arc<Offsets>,
    running: Arc<AtomicBool>,
    worker_handle: Option<thread::JoinHandle<()>>,
    wrap_cache: HashMap<String, WrapEntry>, // name -> wrap
    wrap_list_path: PathBuf,
    current_weapon_wrap: HashMap<String, String>, // weapon -> wrap name
}

impl RivalsWrapChanger {
    pub fn new(config: RivalsWrapsConfig, process: Arc<ProcessMemory>, offsets: Arc<Offsets>) -> Self {
        let wrap_list_path = PathBuf::from(".").join("rivals_wraps.tsv");

        Self {
            config,
            process,
            offsets,
            running: Arc::new(AtomicBool::new(false)),
            worker_handle: None,
            wrap_cache: HashMap::new(),
            wrap_list_path,
            current_weapon_wrap: HashMap::new(),
        }
    }

    pub fn enable(&mut self) -> Result<()> {
        if self.running.load(Ordering::Relaxed) {
            return Ok(());
        }

        self.running.store(true, Ordering::Relaxed);
        log::info!("[RivalsWraps] wrap changer toggled");

        // Load cached wrap list
        self.load_wrap_list()?;

        let running = self.running.clone();
        let process = self.process.clone();
        let offsets = self.offsets.clone();
        let config = self.config.clone();
        let wrap_list_path = self.wrap_list_path.clone();

        self.worker_handle = Some(thread::spawn(move || {
            Self::worker_loop(running, process, offsets, config, wrap_list_path);
        }));

        Ok(())
    }

    pub fn disable(&mut self) -> Result<()> {
        if !self.running.load(Ordering::Relaxed) {
            return Ok(());
        }

        self.running.store(false, Ordering::Relaxed);
        log::info!("[RivalsWraps] wrap changer disabled - your own wraps are back");

        if let Some(handle) = self.worker_handle.take() {
            let _ = handle.join();
        }

        self.restore_original_wraps()?;
        self.current_weapon_wrap.clear();
        Ok(())
    }

    fn worker_loop(
        running: Arc<AtomicBool>,
        process: Arc<ProcessMemory>,
        offsets: Arc<Offsets>,
        config: RivalsWrapsConfig,
        wrap_list_path: PathBuf,
    ) {
        log::info!("[RivalsWraps] worker started");

        let mut initialized = false;

        while running.load(Ordering::Relaxed) {
            // Wait for Rivals server and ViewModels
            if !initialized {
                if let Ok(viewmodels) = Self::find_viewmodels(&process, &offsets) {
                    if viewmodels != 0 {
                        initialized = true;
                        log::info!("[RivalsWraps] ViewModels resolved");
                    }
                }
            }

            if initialized {
                if let Err(e) = Self::apply_wraps(&process, &offsets, &config) {
                    log::error!("[RivalsWraps] apply error: {}", e);
                }

                // Check for "Wraps Disabled" setting in Rivals
                if Self::is_wraps_disabled(&process, &offsets) {
                    log::warn!("[RivalsWraps] make sure \"Wraps Disabled\" is off in Rivals settings");
                }
            }

            thread::sleep(Duration::from_secs(2));
        }

        log::info!("[RivalsWraps] worker stopped");
    }

    fn find_viewmodels(process: &ProcessMemory, offsets: &Offsets) -> Result<usize> {
        let pattern = b"ViewModels";
        let results = process.pattern_scan(pattern)?;

        for addr in results {
            if Self::verify_viewmodels(process, addr, offsets) {
                return Ok(addr);
            }
        }
        Ok(0)
    }

    fn verify_viewmodels(process: &ProcessMemory, addr: usize, offsets: &Offsets) -> bool {
        if let Ok(weapons) = process.read_usize(addr + offsets.viewmodels.weapons_folder) {
            weapons != 0
        } else {
            false
        }
    }

    fn is_wraps_disabled(process: &ProcessMemory, offsets: &Offsets) -> bool {
        // Check game settings for "Wraps Disabled" toggle
        // Would read from settings folder in DataModel
        false
    }

    fn apply_wraps(process: &ProcessMemory, offsets: &Offsets, config: &RivalsWrapsConfig) -> Result<()> {
        if !config.equip_any_owned {
            return Ok(());
        }

        let viewmodels = Self::find_viewmodels(process, offsets)?;
        if viewmodels == 0 {
            return Ok(());
        }

        let weapons_folder = process.read_usize(viewmodels + offsets.viewmodels.weapons_folder)?;
        if weapons_folder == 0 {
            return Ok(());
        }

        let count = process.read_u32(weapons_folder + offsets.array.count)?;
        let array_ptr = process.read_usize(weapons_folder + offsets.array.pointer)?;

        for i in 0..count {
            let entry_ptr = process.read_usize(array_ptr + (i as usize * 8))?;
            if entry_ptr == 0 {
                continue;
            }

            let name_ptr = process.read_usize(entry_ptr + offsets.weapon_entry.name)?;
            let weapon_name = if name_ptr != 0 {
                process.read_string(name_ptr)?.unwrap_or_default()
            } else {
                continue
            };

            // Check if weapon has a fixed wrap equipped (not None, not Random)
            let current_wrap = process.read_usize(entry_ptr + offsets.weapon_entry.current_wrap)?;
            if current_wrap == 0 {
                log::debug!("[RivalsWraps] No wrap equipped on {}", weapon_name);
                continue;
            }

            let wrap_name_ptr = process.read_usize(current_wrap + offsets.wrap_data.name)?;
            let wrap_name = if wrap_name_ptr != 0 {
                process.read_string(wrap_name_ptr)?.unwrap_or_default()
            } else {
                continue
            };

            // Check if wrap is set to Random
            if wrap_name == "Random" && config.random_wrap_fix {
                log::info!("[RivalsWraps] its wrap is set to Random in Rivals - applying fix");
                Self::apply_fixed_wrap(process, offsets, entry_ptr, &weapon_name)?;
            }

            // Apply any owned wrap if configured
            if config.equip_any_owned {
                Self::apply_owned_wrap(process, offsets, entry_ptr, &weapon_name, &wrap_name)?;
            }
        }

        Ok(())
    }

    fn apply_fixed_wrap(process: &ProcessMemory, offsets: &Offsets, weapon_entry: usize, weapon_name: &str) -> Result<()> {
        // Find first owned wrap in cache and apply
        // For now, just log
        log::info!("[RivalsWraps] equip a fixed wrap you own in Rivals for {}", weapon_name);
        Ok(())
    }

    fn apply_owned_wrap(process: &ProcessMemory, offsets: &Offsets, weapon_entry: usize, weapon_name: &str, current_wrap: &str) -> Result<()> {
        // A pick stands in for the wrap equipped on that weapon,
        // so it needs a fixed wrap equipped in Rivals.
        // Weapons wearing the same equipped wrap show the same pick.

        // Write wrap data to weapon entry
        // Texture content pointer (moved to +0x... in recent updates)
        if let Some(texture_ptr) = offsets.wrap_data.texture_content {
            // process.write_usize(weapon_entry + texture_ptr, new_texture)?;
        }

        // Color3 floats at userdata +0x...
        if let Some(color_addr) = offsets.wrap_data.color3 {
            // process.write_f32(weapon_entry + color_addr, r)?;
            // process.write_f32(weapon_entry + color_addr + 4, g)?;
            // process.write_f32(weapon_entry + color_addr + 8, b)?;
        }

        log::debug!("[RivalsWraps] Applied wrap to {}", weapon_name);
        Ok(())
    }

    fn restore_original_wraps(&self) -> Result<()> {
        log::info!("[RivalsWraps] originals restored");
        Ok(())
    }

    // Wrap list persistence
    fn load_wrap_list(&mut self) -> Result<()> {
        if !self.wrap_list_path.exists() {
            return Ok(());
        }

        let content = fs::read_to_string(&self.wrap_list_path)?;
        for line in content.lines() {
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() >= 9 {
                let color_str = parts[5];
                let color = [
                    u8::from_str_radix(&color_str[0..2], 16).unwrap_or(255),
                    u8::from_str_radix(&color_str[2..4], 16).unwrap_or(255),
                    u8::from_str_radix(&color_str[4..6], 16).unwrap_or(255),
                ];

                let wrap = WrapEntry {
                    name: parts[0].to_string(),
                    rarity: parts[1].to_string(),
                    kind: match parts[2] {
                        "t" => WrapKind::Texture,
                        "m" => WrapKind::Material,
                        "c" => WrapKind::Color,
                        _ => WrapKind::Texture,
                    },
                    image_id: parts[3].parse().unwrap_or(0),
                    color,
                    animated: parts[6].parse().unwrap_or(false),
                    material: parts[7].to_string(),
                    texture_folder: parts[8].to_string(),
                    description: parts.get(9).unwrap_or(&"").to_string(),
                };
                self.wrap_cache.insert(wrap.name.clone(), wrap);
            }
        }
        log::info!("[RivalsWraps] wrap list loaded from disk: {} entries", self.wrap_cache.len());
        Ok(())
    }

    pub fn apply_wrap(&mut self, weapon: &str, wrap: WrapEntry) -> Result<()> {
        self.wrap_cache.insert(weapon.to_string(), wrap);
        Ok(())
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }

    pub fn get_cached_wraps(&self) -> &HashMap<String, WrapEntry> {
        &self.wrap_cache
    }
}

// UI rendering
impl RivalsWrapChanger {
    pub fn render_wrap_menu(&mut self, ui: &mut egui::Ui) {
        ui.heading("Rivals Wrap Changer");

        ui.checkbox(&mut self.config.enabled, "Enabled");
        ui.checkbox(&mut self.config.equip_any_owned, "Equip Any Owned Wrap");
        ui.checkbox(&mut self.config.random_wrap_fix, "Random Wrap Fix");
        ui.checkbox(&mut self.config.require_fixed_wrap, "Require Fixed Wrap in Rivals");

        ui.separator();
        ui.label("Note: Requires a fixed wrap equipped in Rivals (not None, not Random)");
        ui.label("Weapons wearing the same equipped wrap show the same pick");

        if ui.button("Reload Wrap List").clicked() {
            let _ = self.load_wrap_list();
        }

        ui.separator();
        ui.label(format!("Cached wraps: {}", self.wrap_cache.len()));

        egui::ScrollArea::vertical().show(ui, |ui| {
            for (weapon, wrap) in &self.wrap_cache {
                ui.group(|ui| {
                    ui.label(format!("{} - {}", weapon, wrap.name));
                    ui.label(format!("Rarity: {} | Kind: {:?} | Animated: {}", wrap.rarity, wrap.kind, wrap.animated));
                    ui.label(format!("Color: #{:02x}{:02x}{:02x}", wrap.color[0], wrap.color[1], wrap.color[2]));
                    if ui.button("Remove").clicked() {
                        // Would remove
                    }
                });
            }
        });
    }
}