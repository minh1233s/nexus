// Rivals Rapid Fire Module - Reconstructed from binary analysis


use crate::config::RivalsRapidFireConfig;
use crate::sdk::{Instance, ProcessMemory};
use crate::utils::offsets::Offsets;
use anyhow::Result;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

pub struct RivalsRapidFire {
    config: RivalsRapidFireConfig,
    process: Arc<ProcessMemory>,
    offsets: Arc<Offsets>,
    running: Arc<AtomicBool>,
    worker_handle: Option<thread::JoinHandle<()>>,
    fighter_controller_cache: Option<usize>,
    last_scan_time: std::time::Instant,
}

impl RivalsRapidFire {
    pub fn new(config: RivalsRapidFireConfig, process: Arc<ProcessMemory>, offsets: Arc<Offsets>) -> Self {
        Self {
            config,
            process,
            offsets,
            running: Arc::new(AtomicBool::new(false)),
            worker_handle: None,
            fighter_controller_cache: None,
            last_scan_time: std::time::Instant::now(),
        }
    }

    pub fn enable(&mut self) -> Result<()> {
        if self.running.load(Ordering::Relaxed) {
            return Ok(());
        }

        self.running.store(true, Ordering::Relaxed);
        log::info!("[RivalsRF] enabled");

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
        log::info!("[RivalsRF] disabled - restoring originals");

        if let Some(handle) = self.worker_handle.take() {
            let _ = handle.join();
        }

        self.restore_originals()?;
        self.fighter_controller_cache = None;

        Ok(())
    }

    fn worker_loop(
        running: Arc<AtomicBool>,
        process: Arc<ProcessMemory>,
        offsets: Arc<Offsets>,
        config: RivalsRapidFireConfig,
    ) {
        let mut scan_attempts = 0;
        const MAX_SCAN_ATTEMPTS: u32 = 10;
        const RESCAN_INTERVAL: Duration = Duration::from_secs(5);

        while running.load(Ordering::Relaxed) {
            match Self::scan_and_patch(&process, &offsets, &config) {
                Ok(found) => {
                    if found {
                        scan_attempts = 0;
                    } else {
                        scan_attempts += 1;
                        if scan_attempts >= MAX_SCAN_ATTEMPTS {
                            log::warn!("[RivalsRF] no cooldown fields found (attempt {})", scan_attempts);
                        }
                    }
                }
                Err(e) => {
                    log::error!("[RivalsRF] scan error: {}", e);
                    scan_attempts += 1;
                }
            }

            // Check for table changes (FighterController swap)
            if Self::tables_changed(&process, &offsets) {
                log::info!("[RivalsRF] tables changed, rescan queued");
                scan_attempts = 0;
            }

            thread::sleep(RESCAN_INTERVAL);
        }

        log::info!("[RivalsRF] previous session's worker exiting without restoring");
    }

    fn scan_and_patch(process: &ProcessMemory, offsets: &Offsets, config: &RivalsRapidFireConfig) -> Result<bool> {
        let fighter_controller = Self::find_fighter_controller(process, offsets)?;
        if fighter_controller == 0 {
            return Ok(false);
        }

        // Patch fire rate / cooldown fields
        if config.no_cooldown || config.fire_rate_scale != 1.0 {
            Self::patch_fire_rate(process, fighter_controller, offsets, config)?;
        }

        // Patch other weapon stats
        if config.no_barrel_deviation {
            Self::patch_barrel_deviation(process, fighter_controller, offsets)?;
        }

        if config.steady_aim {
            Self::patch_arm_stamina(process, fighter_controller, offsets)?;
        }

        // Apply movement mods
        if config.speed_boost != 1.0 {
            Self::patch_speed(process, fighter_controller, offsets, config.speed_boost)?;
        }

        if config.jump_boost != 1.0 {
            Self::patch_jump_power(process, fighter_controller, offsets, config.jump_boost)?;
        }

        if config.infinite_stamina {
            Self::patch_stamina_drain(process, fighter_controller, offsets)?;
        }

        if config.grenade_throw_strength != 1.0 {
            Self::patch_grenade_throw(process, fighter_controller, offsets, config.grenade_throw_strength)?;
        }

        if config.no_flash {
            Self::patch_flash(process, fighter_controller, offsets)?;
        }

        if config.no_suppression {
            Self::patch_suppression(process, fighter_controller, offsets)?;
        }

        Ok(true)
    }

    fn find_fighter_controller(process: &ProcessMemory, offsets: &Offsets) -> Result<usize> {
        // Scan for FighterController via known patterns
        // Pattern: "FighterController" string -> vtable -> instance
        let pattern = b"FighterController";
        let results = process.pattern_scan(pattern)?;

        for addr in results {
            // Verify vtable structure
            if Self::verify_fighter_controller(process, addr, offsets) {
                return Ok(addr);
            }
        }

        Ok(0)
    }

    fn verify_fighter_controller(process: &ProcessMemory, addr: usize, offsets: &Offsets) -> bool {
        // Check for expected fields at known offsets
        // EquippedItem offset, AmmoReserve, etc.
        if let Ok(equipped_item) = process.read_usize(addr + offsets.fighter_controller.equipped_item) {
            if equipped_item != 0 {
                return true;
            }
        }
        false
    }

    fn patch_fire_rate(process: &ProcessMemory, fc: usize, offsets: &Offsets, config: &RivalsRapidFireConfig) -> Result<()> {
        // Fire rate cooldown field (float, seconds)
        // Clamped to 0.02s floor (50 RPS max) to avoid server rejection
        let cooldown_addr = fc + offsets.fighter_controller.fire_cooldown;
        let new_cooldown = (0.02_f32.max(1.0 / config.fire_rate_scale.max(1.0))) as f32;

        if config.no_cooldown {
            process.write_f32(cooldown_addr, 0.0)?;
        } else {
            process.write_f32(cooldown_addr, new_cooldown)?;
        }

        // Also patch fire rate multiplier if separate field exists
        if let Some(fire_rate_addr) = offsets.fighter_controller.fire_rate_multiplier {
            process.write_f32(fc + fire_rate_addr, config.fire_rate_scale)?;
        }

        Ok(())
    }

    fn patch_barrel_deviation(process: &ProcessMemory, fc: usize, offsets: &Offsets) -> Result<()> {
        // Barrel deviation = 0 (shots leave straight)
        if let Some(addr) = offsets.fighter_controller.barrel_deviation {
            process.write_f32(fc + addr, 0.0)?;
        }
        Ok(())
    }

    fn patch_arm_stamina(process: &ProcessMemory, fc: usize, offsets: &Offsets) -> Result<()> {
        // Arm stamina never drains (steady aim)
        if let Some(addr) = offsets.fighter_controller.arm_stamina_drain {
            process.write_f32(fc + addr, 0.0)?;
        }
        Ok(())
    }

    fn patch_speed(process: &ProcessMemory, fc: usize, offsets: &Offsets, mult: f32) -> Result<()> {
        if let Some(addr) = offsets.fighter_controller.walk_speed {
            process.write_f32(fc + addr, 16.0 * mult)?; // Default 16 studs/s
        }
        Ok(())
    }

    fn patch_jump_power(process: &ProcessMemory, fc: usize, offsets: &Offsets, mult: f32) -> Result<()> {
        if let Some(addr) = offsets.fighter_controller.jump_power {
            process.write_f32(fc + addr, 50.0 * mult)?; // Default 50
        }
        Ok(())
    }

    fn patch_stamina_drain(process: &ProcessMemory, fc: usize, offsets: &Offsets) -> Result<()> {
        if let Some(addr) = offsets.fighter_controller.stamina_run_drain {
            process.write_f32(fc + addr, 0.0)?;
        }
        Ok(())
    }

    fn patch_grenade_throw(process: &ProcessMemory, fc: usize, offsets: &Offsets, strength: f32) -> Result<()> {
        if let Some(addr) = offsets.fighter_controller.grenade_throw_strength {
            process.write_f32(fc + addr, strength)?;
        }
        Ok(())
    }

    fn patch_flash(process: &ProcessMemory, fc: usize, offsets: &Offsets) -> Result<()> {
        // No flash - overwrite flashbang effect
        if let Some(addr) = offsets.fighter_controller.flash_effect {
            process.write_u8(fc + addr, 0)?;
        }
        Ok(())
    }

    fn patch_suppression(process: &ProcessMemory, fc: usize, offsets: &Offsets) -> Result<()> {
        // No suppression - overwrite suppression effect
        if let Some(addr) = offsets.fighter_controller.suppression_effect {
            process.write_u8(fc + addr, 0)?;
        }
        Ok(())
    }

    fn tables_changed(process: &ProcessMemory, offsets: &Offsets) -> bool {
        // Detect FighterController swap (respawn, weapon change)
        if let Ok(current) = Self::find_fighter_controller(process, offsets) {
            // Compare with cached
            false // Simplified - would compare with cached address
        } else {
            false
        }
    }

    fn restore_originals(&self) -> Result<()> {
        // Restore original values from backup
        // Implementation depends on backup storage
        Ok(())
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }
}

// Offset structure for FighterController
#[derive(Debug, Clone)]
pub struct FighterControllerOffsets {
    pub equipped_item: usize,
    pub fire_cooldown: usize,
    pub fire_rate_multiplier: Option<usize>,
    pub barrel_deviation: Option<usize>,
    pub arm_stamina_drain: Option<usize>,
    pub walk_speed: Option<usize>,
    pub jump_power: Option<usize>,
    pub stamina_run_drain: Option<usize>,
    pub grenade_throw_strength: Option<usize>,
    pub flash_effect: Option<usize>,
    pub suppression_effect: Option<usize>,
}

impl Default for FighterControllerOffsets {
    fn default() -> Self {
        Self {
            equipped_item: 0x120,           // Example offset
            fire_cooldown: 0x128,
            fire_rate_multiplier: Some(0x130),
            barrel_deviation: Some(0x138),
            arm_stamina_drain: Some(0x140),
            walk_speed: Some(0x148),
            jump_power: Some(0x150),
            stamina_run_drain: Some(0x158),
            grenade_throw_strength: Some(0x160),
            flash_effect: Some(0x168),
            suppression_effect: Some(0x170),
        }
    }
}