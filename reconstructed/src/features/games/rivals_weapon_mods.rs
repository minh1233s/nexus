// Rivals Weapon Mods Module - Reconstructed from binary analysis


use crate::config::RivalsMovementConfig;
use crate::sdk::{Instance, ProcessMemory};
use crate::utils::offsets::Offsets;
use anyhow::Result;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

pub struct RivalsWeaponMods {
    config: RivalsMovementConfig,  // Uses movement config for fast_dash, long_dash, fast_walk
    process: Arc<ProcessMemory>,
    offsets: Arc<Offsets>,
    running: Arc<AtomicBool>,
    worker_handle: Option<thread::JoinHandle<()>>,
    original_values: WeaponModsBackup,
}

#[derive(Default)]
struct WeaponModsBackup {
    dash_cooldown: Option<f32>,
    dash_distance: Option<f32>,
    aim_zoom_max: Option<f32>,
    aim_zoom_min: Option<f32>,
    weapon_swap_speed: Option<f32>,
    walk_speed: Option<f32>,
}

impl RivalsWeaponMods {
    pub fn new(config: RivalsMovementConfig, process: Arc<ProcessMemory>, offsets: Arc<Offsets>) -> Self {
        Self {
            config,
            process,
            offsets,
            running: Arc::new(AtomicBool::new(false)),
            worker_handle: None,
            original_values: WeaponModsBackup::default(),
        }
    }

    pub fn enable(&mut self) -> Result<()> {
        if self.running.load(Ordering::Relaxed) {
            return Ok(());
        }

        self.running.store(true, Ordering::Relaxed);
        log::info!("[RivalsWeaponMods] enabled");

        // Backup original values before patching
        self.backup_originals()?;

        let running = self.running.clone();
        let process = self.process.clone();
        let offsets = self.offsets.clone();
        let config = self.config.clone();

        self.worker_handle = Some(thread::spawn(move || {
            Self::worker_loop(running, process, offsets, config);
        }));

        Ok(())
    }

    pub fn disable(&mut self) -> Result<()> {
        if !self.running.load(Ordering::Relaxed) {
            return Ok(());
        }

        self.running.store(false, Ordering::Relaxed);
        log::info!("[RivalsWeaponMods] disabled - originals restored");

        if let Some(handle) = self.worker_handle.take() {
            let _ = handle.join();
        }

        self.restore_originals()?;
        Ok(())
    }

    fn worker_loop(running: Arc<AtomicBool>, process: Arc<ProcessMemory>, offsets: Arc<Offsets>, config: RivalsMovementConfig) {
        while running.load(Ordering::Relaxed) {
            if let Err(e) = Self::apply_mods(&process, &offsets, &config) {
                log::error!("[RivalsWeaponMods] error: {}", e);
            }

            // Check for table changes (weapon swap, respawn)
            if Self::tables_changed(&process, &offsets) {
                log::info!("[RivalsWeaponMods] tables changed, rescan queued");
            }

            thread::sleep(Duration::from_millis(500));
        }
    }

    fn apply_mods(process: &ProcessMemory, offsets: &Offsets, config: &RivalsMovementConfig) -> Result<()> {
        let fc = Self::find_fighter_controller(process, offsets)?;
        if fc == 0 {
            return Ok(());
        }

        // Fast Dash - reduced dash cooldown
        if config.fast_dash {
            if let Some(addr) = offsets.fighter_controller.dash_cooldown {
                process.write_f32(fc + addr, 0.5)?; // Default ~1.5s -> 0.5s
            }
        }

        // Long Dash - increased dash distance
        if config.long_dash {
            if let Some(addr) = offsets.fighter_controller.dash_distance {
                process.write_f32(fc + addr, 30.0)?; // Default ~15 -> 30 studs
            }
        }

        // Fast Walk - increased walk speed
        if config.fast_walk {
            if let Some(addr) = offsets.fighter_controller.walk_speed {
                process.write_f32(fc + addr, 24.0)?; // Default 16 -> 24 studs/s
            }
        }

        // Aim Zoom mods (Full/Minimal) - handled via weapon data
        Self::apply_aim_zoom_mods(process, fc, offsets)?;

        // Fast Weapon Swap
        Self::apply_fast_swap(process, fc, offsets)?;

        Ok(())
    }

    fn apply_aim_zoom_mods(process: &ProcessMemory, fc: usize, offsets: &Offsets) -> Result<()> {
        // Get equipped weapon
        let equipped = process.read_usize(fc + offsets.fighter_controller.equipped_item)?;
        if equipped == 0 {
            return Ok(());
        }

        // Weapon data structure has zoom fields
        if let Some(zoom_max) = offsets.weapon_data.aim_zoom_max {
            process.write_f32(equipped + zoom_max, 1.0)?; // Full zoom
        }
        if let Some(zoom_min) = offsets.weapon_data.aim_zoom_min {
            process.write_f32(equipped + zoom_min, 0.1)?; // Minimal zoom
        }

        Ok(())
    }

    fn apply_fast_swap(process: &ProcessMemory, fc: usize, offsets: &Offsets) -> Result<()> {
        if let Some(addr) = offsets.fighter_controller.weapon_swap_cooldown {
            process.write_f32(fc + addr, 0.0)?; // Instant swap
        }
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

    fn tables_changed(process: &ProcessMemory, offsets: &Offsets) -> bool {
        // Detect weapon table changes (respawn, loadout change)
        false // Simplified
    }

    fn backup_originals(&mut self) -> Result<()> {
        let fc = Self::find_fighter_controller(&self.process, &self.offsets)?;
        if fc == 0 {
            return Ok(());
        }

        if let Some(addr) = self.offsets.fighter_controller.dash_cooldown {
            self.original_values.dash_cooldown = Some(self.process.read_f32(fc + addr)?);
        }
        if let Some(addr) = self.offsets.fighter_controller.dash_distance {
            self.original_values.dash_distance = Some(self.process.read_f32(fc + addr)?);
        }
        if let Some(addr) = self.offsets.fighter_controller.walk_speed {
            self.original_values.walk_speed = Some(self.process.read_f32(fc + addr)?);
        }

        // Weapon data backup
        let equipped = self.process.read_usize(fc + self.offsets.fighter_controller.equipped_item)?;
        if equipped != 0 {
            if let Some(addr) = self.offsets.weapon_data.aim_zoom_max {
                self.original_values.aim_zoom_max = Some(self.process.read_f32(equipped + addr)?);
            }
            if let Some(addr) = self.offsets.weapon_data.aim_zoom_min {
                self.original_values.aim_zoom_min = Some(self.process.read_f32(equipped + addr)?);
            }
            if let Some(addr) = self.offsets.weapon_data.swap_speed {
                self.original_values.weapon_swap_speed = Some(self.process.read_f32(equipped + addr)?);
            }
        }

        Ok(())
    }

    fn restore_originals(&self) -> Result<()> {
        let fc = Self::find_fighter_controller(&self.process, &self.offsets)?;
        if fc == 0 {
            return Ok(());
        }

        if let (Some(addr), Some(val)) = (self.offsets.fighter_controller.dash_cooldown, self.original_values.dash_cooldown) {
            self.process.write_f32(fc + addr, val)?;
        }
        if let (Some(addr), Some(val)) = (self.offsets.fighter_controller.dash_distance, self.original_values.dash_distance) {
            self.process.write_f32(fc + addr, val)?;
        }
        if let (Some(addr), Some(val)) = (self.offsets.fighter_controller.walk_speed, self.original_values.walk_speed) {
            self.process.write_f32(fc + addr, val)?;
        }

        let equipped = self.process.read_usize(fc + self.offsets.fighter_controller.equipped_item)?;
        if equipped != 0 {
            if let (Some(addr), Some(val)) = (self.offsets.weapon_data.aim_zoom_max, self.original_values.aim_zoom_max) {
                self.process.write_f32(equipped + addr, val)?;
            }
            if let (Some(addr), Some(val)) = (self.offsets.weapon_data.aim_zoom_min, self.original_values.aim_zoom_min) {
                self.process.write_f32(equipped + addr, val)?;
            }
            if let (Some(addr), Some(val)) = (self.offsets.weapon_data.swap_speed, self.original_values.weapon_swap_speed) {
                self.process.write_f32(equipped + addr, val)?;
            }
        }

        Ok(())
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }
}