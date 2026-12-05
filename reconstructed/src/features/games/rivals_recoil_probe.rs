// Rivals Recoil Probe Module - Reconstructed from binary analysis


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
pub struct RecoilPattern {
    pub weapon_name: String,
    pub vertical_recoil: Vec<f32>,    // Per-shot vertical recoil
    pub horizontal_recoil: Vec<f32>,  // Per-shot horizontal recoil
    pub recovery_rate: f32,
    pub shots_recorded: u32,
    pub scan_duration: Duration,
    pub timestamp: u64,
}

pub struct RivalsRecoilProbe {
    process: Arc<ProcessMemory>,
    offsets: Arc<Offsets>,
    running: Arc<AtomicBool>,
    worker_handle: Option<thread::JoinHandle<()>>,
    patterns: HashMap<String, RecoilPattern>,
    output_path: PathBuf,
    current_weapon: Option<String>,
    scan_start: Option<Instant>,
    shot_count: u32,
}

impl RivalsRecoilProbe {
    pub fn new(process: Arc<ProcessMemory>, offsets: Arc<Offsets>) -> Self {
        Self {
            process,
            offsets,
            running: Arc::new(AtomicBool::new(false)),
            worker_handle: None,
            patterns: HashMap::new(),
            output_path: PathBuf::from(".").join("rivals_recoil_patterns.json"),
            current_weapon: None,
            scan_start: None,
            shot_count: 0,
        }
    }

    pub fn start_probe(&mut self, weapon_name: String) -> Result<()> {
        if self.running.load(Ordering::Relaxed) {
            return Err(anyhow::anyhow!("Probe already running"));
        }

        self.running.store(true, Ordering::Relaxed);
        self.current_weapon = Some(weapon_name.clone());
        self.scan_start = Some(Instant::now());
        self.shot_count = 0;

        log::info!("[RivalsProbe] Starting recoil probe for: {}", weapon_name);
        log::info!("[RivalsProbe] Equip a weapon in a match first. Each probe takes about a minute.");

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

        // Save pattern
        if let Some(weapon) = self.current_weapon.take() {
            self.save_pattern(&weapon)?;
        }

        log::info!("[RivalsProbe] Probe stopped");
        Ok(())
    }

    fn probe_loop(
        running: Arc<AtomicBool>,
        process: Arc<ProcessMemory>,
        offsets: Arc<Offsets>,
        weapon_name: String,
        output_path: PathBuf,
    ) {
        let mut vertical_samples = Vec::new();
        let mut horizontal_samples = Vec::new();
        let mut last_view_angles = (0.0f32, 0.0f32);
        let start = Instant::now();

        log::info!("[RivalsProbe] step 3: scanning for hash nodes referencing {}", weapon_name);

        while running.load(Ordering::Relaxed) {
            // Find FighterController
            let fc = match Self::find_fighter_controller(&process, &offsets) {
                Ok(fc) if fc != 0 => fc,
                _ => {
                    thread::sleep(Duration::from_millis(100));
                    continue;
                }
            };

            // Read current view angles (camera)
            let view_angles = Self::read_view_angles(&process, &offsets);

            // Read weapon recoil state
            let recoil_state = Self::read_recoil_state(&process, &offsets, fc);

            // Detect shot fired (recoil kick)
            if Self::detect_shot(&recoil_state, &last_view_angles) {
                let vertical_kick = recoil_state.vertical - last_view_angles.0;
                let horizontal_kick = recoil_state.horizontal - last_view_angles.1;

                vertical_samples.push(vertical_kick);
                horizontal_samples.push(horizontal_kick);

                log::trace!("[RivalsProbe] Shot {}: vert={:.4}, horiz={:.4}",
                    vertical_samples.len(), vertical_kick, horizontal_kick);
            }

            last_view_angles = view_angles;

            // Timeout after ~60 seconds
            if start.elapsed() > Duration::from_secs(65) {
                log::info!("[RivalsProbe] Probe timeout for {}", weapon_name);
                break;
            }

            // Stop if enough samples collected
            if vertical_samples.len() >= 50 {
                log::info!("[RivalsProbe] Enough samples collected for {}", weapon_name);
                break;
            }

            thread::sleep(Duration::from_millis(16)); // ~60Hz sampling
        }

        // Save results
        let pattern = RecoilPattern {
            weapon_name: weapon_name.clone(),
            vertical_recoil: vertical_samples,
            horizontal_recoil: horizontal_samples,
            recovery_rate: Self::calculate_recovery_rate(&vertical_samples),
            shots_recorded: vertical_samples.len() as u32,
            scan_duration: start.elapsed(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        };

        log::info!("[RivalsProbe] Probe complete for {}: {} shots recorded",
            weapon_name, pattern.shots_recorded);

        // Save to file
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

    fn read_view_angles(process: &ProcessMemory, offsets: &Offsets) -> (f32, f32) {
        // Read camera view angles (pitch, yaw)
        // This would read from Camera or PlayerModule
        (0.0, 0.0)
    }

    fn read_recoil_state(process: &ProcessMemory, offsets: &Offsets, fc: usize) -> RecoilState {
        // Read recoil-related fields from FighterController
        RecoilState {
            vertical: process.read_f32(fc + offsets.fighter_controller.recoil_vertical.unwrap_or(0))
                .unwrap_or(0.0),
            horizontal: process.read_f32(fc + offsets.fighter_controller.recoil_horizontal.unwrap_or(0))
                .unwrap_or(0.0),
            recovery: process.read_f32(fc + offsets.fighter_controller.recoil_recovery.unwrap_or(0))
                .unwrap_or(0.0),
        }
    }

    fn detect_shot(current: &RecoilState, last: &(f32, f32)) -> bool {
        // Detect sudden change in view angles (recoil kick)
        let vert_diff = (current.vertical - last.0).abs();
        let horiz_diff = (current.horizontal - last.1).abs();
        vert_diff > 0.01 || horiz_diff > 0.01
    }

    fn calculate_recovery_rate(samples: &[f32]) -> f32 {
        if samples.len() < 2 {
            return 0.0;
        }
        // Calculate average recovery per frame
        let mut total_recovery = 0.0;
        let mut count = 0;
        for i in 1..samples.len() {
            let diff = samples[i-1] - samples[i];
            if diff > 0.0 {
                total_recovery += diff;
                count += 1;
            }
        }
        if count > 0 {
            total_recovery / count as f32
        } else {
            0.0
        }
    }

    fn save_pattern_static(path: &PathBuf, weapon: &str, pattern: &RecoilPattern) {
        // Load existing, update, save
        let mut patterns = HashMap::new();
        if path.exists() {
            if let Ok(content) = fs::read_to_string(path) {
                if let Ok(existing) = serde_json::from_str::<HashMap<String, RecoilPattern>>(&content) {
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

    pub fn get_pattern(&self, weapon: &str) -> Option<&RecoilPattern> {
        self.patterns.get(weapon)
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }
}

#[derive(Debug, Clone)]
struct RecoilState {
    vertical: f32,
    horizontal: f32,
    recovery: f32,
}

// Header dump analysis for offset discovery
pub struct HeaderDumper;

impl HeaderDumper {
    pub fn dump_headers(process: &ProcessMemory, offsets: &Offsets) -> Result<()> {
        log::info!("[RivalsProbe] See the header dumps above: the offset whose len matches the field's character count is the header size this Roblox build uses.");

        let fc = Self::find_fighter_controller(process, offsets)?;
        if fc == 0 {
            return Ok(());
        }

        // Dump 32 bytes before string pointers to find header size
        log::info!("[RivalsProbe]    -32..0: ");
        log::info!("[RivalsProbe]    base=data-0x{:x}", fc);

        // Read string length at data-4
        // This helps identify the header structure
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
}

// Data type detection (tt values from binary)
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DataType {
    PlainF64 = 3,      // tt=3: plain f64
    InlineVector = 4,  // tt=4: inline vector (Vec3)
    PointerToFloats = 8, // tt=8: pointer to floats
    PointerToFloats2 = 2, // tt=2: pointer to floats (alt)
}

impl DataType {
    pub fn from_tt(tt: u8) -> Option<Self> {
        match tt {
            3 => Some(DataType::PlainF64),
            4 => Some(DataType::InlineVector),
            8 => Some(DataType::PointerToFloats),
            2 => Some(DataType::PointerToFloats2),
            _ => None,
        }
    }
}