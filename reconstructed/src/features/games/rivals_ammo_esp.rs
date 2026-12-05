// Rivals Ammo ESP Module - Reconstructed from binary analysis


use crate::config::RivalsUtilitiesConfig;
use crate::sdk::{Instance, ProcessMemory};
use crate::utils::offsets::Offsets;
use anyhow::Result;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct AmmoInfo {
    pub weapon_name: String,
    pub current_ammo: u32,
    pub reserve_ammo: u32,
    pub max_ammo: u32,
    pub is_reloading: bool,
}

pub struct RivalsAmmoEsp {
    config: RivalsUtilitiesConfig,
    process: Arc<ProcessMemory>,
    offsets: Arc<Offsets>,
    running: Arc<AtomicBool>,
    worker_handle: Option<thread::JoinHandle<()>>,
    current_ammo: Option<AmmoInfo>,
    last_fighter_controller: Option<usize>,
}

impl RivalsAmmoEsp {
    pub fn new(config: RivalsUtilitiesConfig, process: Arc<ProcessMemory>, offsets: Arc<Offsets>) -> Self {
        Self {
            config,
            process,
            offsets,
            running: Arc::new(AtomicBool::new(false)),
            worker_handle: None,
            current_ammo: None,
            last_fighter_controller: None,
        }
    }

    pub fn enable(&mut self) -> Result<()> {
        if self.running.load(Ordering::Relaxed) {
            return Ok(());
        }

        if !self.config.ammo_esp {
            return Ok(()); // Ammo ESP not enabled in config
        }

        self.running.store(true, Ordering::Relaxed);
        log::info!("nexus-rivals-ammo-scan");
        log::info!("[RivalsAmmo] starting ammo scanner");

        let running = self.running.clone();
        let process = self.process.clone();
        let offsets = self.offsets.clone();

        self.worker_handle = Some(thread::spawn(move || {
            Self::worker_loop(running, process, offsets);
        }));

        Ok(())
    }

    pub fn disable(&mut self) -> Result<()> {
        if !self.running.load(Ordering::Relaxed) {
            return Ok(());
        }

        self.running.store(false, Ordering::Relaxed);
        log::info!("[RivalsAmmo] stopping ammo scanner");

        if let Some(handle) = self.worker_handle.take() {
            let _ = handle.join();
        }

        self.current_ammo = None;
        self.last_fighter_controller = None;
        Ok(())
    }

    fn worker_loop(running: Arc<AtomicBool>, process: Arc<ProcessMemory>, offsets: Arc<Offsets>) {
        while running.load(Ordering::Relaxed) {
            if let Err(e) = Self::scan_ammo(&process, &offsets) {
                log::error!("[RivalsAmmo] scan error: {}", e);
            }
            thread::sleep(Duration::from_millis(100)); // High frequency for live ammo
        }
    }

    fn scan_ammo(process: &ProcessMemory, offsets: &Offsets) -> Result<()> {
        let fc = Self::find_fighter_controller(process, offsets)?;
        if fc == 0 {
            log::warn!("[RivalsAmmo] FighterController gone");
            return Ok(());
        }

        // Check if FighterController changed (respawn, weapon swap)
        // In real implementation, compare with cached address

        // Read EquippedItem
        let equipped = process.read_usize(fc + offsets.fighter_controller.equipped_item)?;
        if equipped == 0 {
            return Ok(());
        }

        // Read ammo from EquippedItem
        let current = process.read_u32(equipped + offsets.weapon_data.current_ammo)?;
        let reserve = process.read_u32(equipped + offsets.weapon_data.reserve_ammo)?;
        let max_ammo = process.read_u32(equipped + offsets.weapon_data.max_ammo)?;
        let reloading = process.read_u8(equipped + offsets.weapon_data.is_reloading)? != 0;

        // Read weapon name
        let name_ptr = process.read_usize(equipped + offsets.weapon_data.name)?;
        let weapon_name = if name_ptr != 0 {
            process.read_string(name_ptr)?.unwrap_or_else(|| "Unknown".to_string())
        } else {
            "Unknown".to_string()
        };

        log::debug!("[RivalsAmmo] showing ammo for {}: {}/{}", weapon_name, current, reserve);

        Ok(())
    }

    fn find_fighter_controller(process: &ProcessMemory, offsets: &Offsets) -> Result<usize> {
        let pattern = b"FighterController";
        let results = process.pattern_scan(pattern)?;

        for addr in results {
            if Self::verify_fighter_controller(process, addr, offsets) {
                return Ok(addr);
            }
        }
        Ok(0)
    }

    fn verify_fighter_controller(process: &ProcessMemory, addr: usize, offsets: &Offsets) -> bool {
        if let Ok(equipped) = process.read_usize(addr + offsets.fighter_controller.equipped_item) {
            equipped != 0
        } else {
            false
        }
    }

    pub fn get_current_ammo(&self) -> Option<AmmoInfo> {
        self.current_ammo.clone()
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }
}

// UI rendering helper
impl RivalsAmmoEsp {
    pub fn render_ammo_hud(&self, ui: &mut egui::Ui) {
        if let Some(ammo) = &self.current_ammo {
            ui.group(|ui| {
                ui.label(format!("🔫 {}", ammo.weapon_name));
                ui.label(format!("Ammo: {}/{}", ammo.current_ammo, ammo.reserve_ammo));
                if ammo.is_reloading {
                    ui.colored_label(egui::Color32::YELLOW, "RELOADING...");
                }
                let frac = ammo.current_ammo as f32 / ammo.max_ammo.max(1) as f32;
                ui.add(egui::ProgressBar::new(frac).show_percentage());
            });
        }
    }
}