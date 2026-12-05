// Rivals Spread Probe Module - Reconstructed from binary analysis


use crate::sdk::{Instance, ProcessMemory};
use crate::utils::offsets::Offsets;
use anyhow::Result;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpreadPattern {
    pub weapon_name: String,
    pub spread_samples: Vec<f32>,      // Per-shot spread angle
    pub barrel_deviation: Vec<f32>,    // Per-shot barrel deviation
    pub pellet_count: u32,             // For shotguns
    pub shots_recorded: u32,
    pub scan_duration: Duration,
    pub timestamp: u64,
}

pub struct RivalsSpreadProbe {
    process: Arc<ProcessMemory>,
    offsets: Arc<Offsets>,
    running: Arc<AtomicBool>,
    worker_handle: Option<thread::JoinHandle<()>>,
    patterns: HashMap<String, SpreadPattern>,
    output_path: PathBuf,
    current_weapon: Option<String>,
    scan_start: Option<Instant>,
}

impl RivalsSpreadProbe {
    pub fn new(process: Arc<ProcessMemory>, offsets: Arc<Offsets>) -> Self {
        Self {
            process,
            offsets,
            running: Arc::new(AtomicBool::new(false)),
            worker_handle: None,
            patterns: HashMap::new(),
            output_path: PathBuf::from(".").join("rivals_spread_patterns.json"),
            current_weapon: None,
            scan_start: None,
        }
    }

    pub fn start_probe(&mut self, weapon_name: String) -> Result<()> {
        if self.running.load(Ordering::Relaxed) {
            return Err(anyhow::anyhow!("Probe already running"));
        }

        self.running.store(true, Ordering::Relaxed);
        self.current_weapon = Some(weapon_name.clone());
        self.scan_start = Some(Instant::now());

        log::info!("[SpreadProbe] Starting spread probe for: {}", weapon_name);

        let running = self.running.clone();
        let process = self.process.clone();
        let offsets = self.offsets.clone();
        let weapon = weapon_name.clone();
        let output_path = self.output_path.clone();

        self.worker_handle = Some(thread::spawn(move || {
            Self::probe_loop(running, process, offsets, weapon, output_path);
        }));

        Ok(())
    }

    pub fn stop_probe(&mut self) -> Result<()> {
        if !self.running.load(Ordering::Relaxed) {
            return Ok(());
        }

        self.running.store(false, Ordering::Relaxed);

        if let Some(handle) = self.worker_handle.take() {
            let _ = handle.join();
        }

        if let Some(weapon) = self.current_weapon.take() {
            self.save_pattern(&weapon)?;
        }

        log::info!("[SpreadProbe] Probe stopped");
        Ok(())
    }

    fn probe_loop(
        running: Arc<AtomicBool>,
        process: Arc<ProcessMemory>,
        offsets: Arc<Offsets>,
        weapon_name: String,
        output_path: PathBuf,
    ) {
        let mut spread_samples = Vec::new();
        let mut deviation_samples = Vec::new();
        let start = Instant::now();

        while running.load(Ordering::Relaxed) {
            let fc = match Self::find_fighter_controller(&process, &offsets) {
                Ok(fc) if fc != 0 => fc,
                _ => {
                    thread::sleep(Duration::from_millis(100));
                    continue;
                }
            };

            // Read spread state
            let spread = Self::read_spread_state(&process, &offsets, fc);

            // Detect shot and measure spread
            if Self::detect_shot(&spread) {
                spread_samples.push(spread.spread_angle);
                deviation_samples.push(spread.barrel_deviation);

                log::trace!("[SpreadProbe] Shot {}: spread={:.4}, dev={:.4}",
                    spread_samples.len(), spread.spread_angle, spread.barrel_deviation);
            }

            if start.elapsed() > Duration::from_secs(60) {
                log::info!("[SpreadProbe] Probe timeout for {}", weapon_name);
                break;
            }

            if spread_samples.len() >= 30 {
                log::info!("[SpreadProbe] Enough samples for {}", weapon_name);
                break;
            }

            thread::sleep(Duration::from_millis(16));
        }

        let pattern = SpreadPattern {
            weapon_name: weapon_name.clone(),
            spread_samples,
            barrel_deviation: deviation_samples,
            pellet_count: 1, // Would detect from weapon type
            shots_recorded: spread_samples.len() as u32,
            scan_duration: start.elapsed(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        };

        log::info!("[SpreadProbe] Probe complete for {}: {} shots", weapon_name, pattern.shots_recorded);
        Self::save_pattern_static(&output_path, &weapon_name, &pattern);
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

    fn read_spread_state(process: &ProcessMemory, offsets: &Offsets, fc: usize) -> SpreadState {
        SpreadState {
            spread_angle: process.read_f32(fc + offsets.fighter_controller.spread_angle.unwrap_or(0))
                .unwrap_or(0.0),
            barrel_deviation: process.read_f32(fc + offsets.fighter_controller.barrel_deviation.unwrap_or(0))
                .unwrap_or(0.0),
            pellet_spread: process.read_f32(fc + offsets.fighter_controller.pellet_spread.unwrap_or(0))
                .unwrap_or(0.0),
        }
    }

    fn detect_shot(state: &SpreadState) -> bool {
        // Detect when spread/deviation changes (shot fired)
        state.spread_angle > 0.001 || state.barrel_deviation > 0.001
    }

    fn save_pattern_static(path: &PathBuf, weapon: &str, pattern: &SpreadPattern) {
        let mut patterns = HashMap::new();
        if path.exists() {
            if let Ok(content) = fs::read_to_string(path) {
                if let Ok(existing) = serde_json::from_str::<HashMap<String, SpreadPattern>>(&content) {
                    patterns = existing;
                }
            }
        }
        patterns.insert(weapon.to_string(), pattern.clone());
        let _ = fs::write(path, serde_json::to_string_pretty(&patterns).unwrap_or_default());
    }

    fn save_pattern(&self, weapon: &str) -> Result<()> {
        if let Some(pattern) = self.patterns.get(weapon) {
            Self::save_pattern_static(&self.output_path, weapon, pattern);
        }
        Ok(())
    }

    pub fn get_pattern(&self, weapon: &str) -> Option<&SpreadPattern> {
        self.patterns.get(weapon)
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }
}

#[derive(Debug, Clone)]
struct SpreadState {
    spread_angle: f32,
    barrel_deviation: f32,
    pellet_spread: f32,
}