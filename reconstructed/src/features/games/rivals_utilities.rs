// Rivals Utilities Module - Reconstructed from binary analysis


use crate::config::RivalsUtilitiesConfig;
use crate::sdk::{Instance, ProcessMemory};
use crate::utils::offsets::Offsets;
use anyhow::Result;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

pub struct RivalsUtilities {
    config: RivalsUtilitiesConfig,
    process: Arc<ProcessMemory>,
    offsets: Arc<Offsets>,
    running: Arc<AtomicBool>,
    worker_handle: Option<thread::JoinHandle<()>>,
}

impl RivalsUtilities {
    pub fn new(config: RivalsUtilitiesConfig, process: Arc<ProcessMemory>, offsets: Arc<Offsets>) -> Self {
        Self {
            config,
            process,
            offsets,
            running: Arc::new(AtomicBool::new(false)),
            worker_handle: None,
        }
    }

    pub fn enable(&mut self) -> Result<()> {
        if self.running.load(Ordering::Relaxed) {
            return Ok(());
        }

        self.running.store(true, Ordering::Relaxed);
        log::info!("[RivalsUtil] utilities enabled");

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

        if let Some(handle) = self.worker_handle.take() {
            let _ = handle.join();
        }

        log::info!("[RivalsUtil] utilities disabled");
        Ok(())
    }

    fn worker_loop(
        running: Arc<AtomicBool>,
        process: Arc<ProcessMemory>,
        offsets: Arc<Offsets>,
        config: RivalsUtilitiesConfig,
    ) {
        while running.load(Ordering::Relaxed) {
            // Tripmine ESP
            if config.tripmine_esp {
                if let Err(e) = Self::scan_tripmines(&process, &offsets) {
                    log::error!("[RivalsUtil] tripmine scan error: {}", e);
                }
            }

            // Ammo ESP (integrates with rivals_ammo_esp)
            if config.ammo_esp {
                // Handled by dedicated ammo_esp module
            }

            thread::sleep(Duration::from_millis(500));
        }
    }

    fn scan_tripmines(process: &ProcessMemory, offsets: &Offsets) -> Result<()> {
        // Scan for TripMine objects in Workspace
        // TripMines are usually in Workspace.TripMines or similar
        let pattern = b"TripMine";
        let results = process.pattern_scan(pattern)?;

        for addr in results {
            // Verify it's a TripMine instance
            if Self::verify_trip_mine(process, addr, offsets) {
                // Add to ESP cache
                log::trace!("[RivalsUtil] Found TripMine at 0x{:x}", addr);
            }
        }

        Ok(())
    }

    fn verify_trip_mine(process: &ProcessMemory, addr: usize, offsets: &Offsets) -> bool {
        // Check class name or properties
        if let Ok(class_ptr) = process.read_usize(addr + offsets.instance.class_descriptor) {
            if let Ok(class_name) = process.read_string(class_ptr) {
                return class_name.map(|n| n.contains("TripMine")).unwrap_or(false);
            }
        }
        false
    }

    // Behavior helpers for Rivals
    pub fn get_local_player_team(process: &ProcessMemory, offsets: &Offsets) -> Result<Option<u32>> {
        // Read local player's team
        Ok(None)
    }

    pub fn is_enemy(process: &ProcessMemory, offsets: &Offsets, player_addr: usize) -> Result<bool> {
        // Check if player is on enemy team
        Ok(false)
    }

    pub fn get_weapon_name(process: &ProcessMemory, offsets: &Offsets, weapon_addr: usize) -> Result<String> {
        let name_ptr = process.read_usize(weapon_addr + offsets.weapon_data.name)?;
        if name_ptr != 0 {
            process.read_string(name_ptr)?.map(|s| s.to_string()).ok_or_else(|| anyhow::anyhow!("Failed to read weapon name"))
        } else {
            Err(anyhow::anyhow!("No name pointer"))
        }
    }

    pub fn is_in_round(process: &ProcessMemory, offsets: &Offsets) -> bool {
        // Check if currently in a round (not menu, not between rounds)
        false // Simplified
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }
}

// UI rendering
impl RivalsUtilities {
    pub fn render_utilities_panel(&self, ui: &mut egui::Ui) {
        ui.heading("Rivals Utilities");

        ui.checkbox(&mut false, "Tripmine ESP"); // Would bind to config
        ui.checkbox(&mut false, "Ammo ESP");     // Would bind to config

        ui.separator();
        ui.label("Behavior Helpers:");
        ui.label("- Team detection");
        ui.label("- Weapon identification");
        ui.label("- Round state tracking");
    }
}