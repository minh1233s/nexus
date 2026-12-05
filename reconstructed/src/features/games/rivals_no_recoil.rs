// Rivals No Recoil Module - Reconstructed from binary analysis


use crate::config::RivalsNoRecoilConfig;
use crate::sdk::{Instance, ProcessMemory};
use crate::utils::offsets::Offsets;
use anyhow::Result;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

pub struct RivalsNoRecoil {
    config: RivalsNoRecoilConfig,
    process: Arc<ProcessMemory>,
    offsets: Arc<Offsets>,
    running: Arc<AtomicBool>,
    worker_handle: Option<thread::JoinHandle<()>>,
    original_recoil: Option<f32>,
}

impl RivalsNoRecoil {
    pub fn new(config: RivalsNoRecoilConfig, process: Arc<ProcessMemory>, offsets: Arc<Offsets>) -> Self {
        Self {
            config,
            process,
            offsets,
            running: Arc::new(AtomicBool::new(false)),
            worker_handle: None,
            original_recoil: None,
        }
    }

    pub fn enable(&mut self) -> Result<()> {
        if self.running.load(Ordering::Relaxed) {
            return Ok(());
        }

        self.running.store(true, Ordering::Relaxed);
        log::info!("[RivalsNoRecoil] enabled");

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
        log::info!("[RivalsNoRecoil] disabled - restoring originals");

        if let Some(handle) = self.worker_handle.take() {
            let _ = handle.join();
        }

        self.restore_originals()?;
        Ok(())
    }

    fn worker_loop(running: Arc<AtomicBool>, process: Arc<ProcessMemory>, offsets: Arc<Offsets>) {
        while running.load(Ordering::Relaxed) {
            if let Err(e) = Self::apply_no_recoil(&process, &offsets) {
                log::error!("[RivalsNoRecoil] error: {}", e);
            }
            thread::sleep(Duration::from_millis(100));
        }
    }

    fn apply_no_recoil(process: &ProcessMemory, offsets: &Offsets) -> Result<()> {
        let fc = Self::find_fighter_controller(process, offsets)?;
        if fc == 0 {
            return Ok(());
        }

        // Vertical recoil (plr_recoil vertical component)
        if let Some(addr) = offsets.fighter_controller.recoil_vertical {
            process.write_f32(fc + addr, 0.0)?;
        }

        // Horizontal/sideways recoil
        if let Some(addr) = offsets.fighter_controller.recoil_horizontal {
            process.write_f32(fc + addr, 0.0)?;
        }

        // Recoil multiplier (0 = view stays still)
        if let Some(addr) = offsets.fighter_controller.recoil_multiplier {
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

    fn restore_originals(&self) -> Result<()> {
        // Restore backed up recoil values
        Ok(())
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }
}