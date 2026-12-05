// Rivals No Spread Module - Reconstructed from binary analysis


use crate::config::RivalsNoSpreadConfig;
use crate::sdk::{Instance, ProcessMemory};
use crate::utils::offsets::Offsets;
use anyhow::Result;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

pub struct RivalsNoSpread {
    config: RivalsNoSpreadConfig,
    process: Arc<ProcessMemory>,
    offsets: Arc<Offsets>,
    running: Arc<AtomicBool>,
    worker_handle: Option<thread::JoinHandle<()>>,
}

impl RivalsNoSpread {
    pub fn new(config: RivalsNoSpreadConfig, process: Arc<ProcessMemory>, offsets: Arc<Offsets>) -> Self {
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
        log::info!("[RivalsNoSpread] enabled");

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
        log::info!("[RivalsNoSpread] disabled");

        if let Some(handle) = self.worker_handle.take() {
            let _ = handle.join();
        }

        Ok(())
    }

    fn worker_loop(running: Arc<AtomicBool>, process: Arc<ProcessMemory>, offsets: Arc<Offsets>) {
        while running.load(Ordering::Relaxed) {
            if let Err(e) = Self::apply_no_spread(&process, &offsets) {
                log::error!("[RivalsNoSpread] error: {}", e);
            }
            thread::sleep(Duration::from_millis(100));
        }
    }

    fn apply_no_spread(process: &ProcessMemory, offsets: &Offsets) -> Result<()> {
        let fc = Self::find_fighter_controller(process, offsets)?;
        if fc == 0 {
            return Ok(());
        }

        // Barrel deviation = 0 (shots leave straight along barrel)
        if let Some(addr) = offsets.fighter_controller.barrel_deviation {
            process.write_f32(fc + addr, 0.0)?;
        }

        // Spread pattern fields (if separate from barrel deviation)
        if let Some(addr) = offsets.fighter_controller.spread_pattern {
            process.write_f32(fc + addr, 0.0)?;
        }

        // Projectile spread (for projectile weapons)
        if let Some(addr) = offsets.fighter_controller.projectile_spread {
            process.write_f32(fc + addr, 0.0)?;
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

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }
}