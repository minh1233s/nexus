// Rivals Projectile Probe Module - Reconstructed from binary analysis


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
pub struct ProjectileData {
    pub weapon_name: String,
    pub projectile_speed: f32,
    pub projectile_gravity: f32,
    pub projectile_lifetime: f32,
    pub projectile_size: f32,
    pub drop_samples: Vec<ProjectileDropSample>,
    pub velocity_samples: Vec<f32>,
    pub shots_recorded: u32,
    pub scan_duration: Duration,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectileDropSample {
    pub distance: f32,
    pub drop: f32,
    pub time: f32,
}

pub struct RivalsProjectileProbe {
    process: Arc<ProcessMemory>,
    offsets: Arc<Offsets>,
    running: Arc<AtomicBool>,
    worker_handle: Option<thread::JoinHandle<()>>,
    data: HashMap<String, ProjectileData>,
    output_path: PathBuf,
    current_weapon: Option<String>,
    scan_start: Option<Instant>,
}

impl RivalsProjectileProbe {
    pub fn new(process: Arc<ProcessMemory>, offsets: Arc<Offsets>) -> Self {
        Self {
            process,
            offsets,
            running: Arc::new(AtomicBool::new(false)),
            worker_handle: None,
            data: HashMap::new(),
            output_path: PathBuf::from(".").join("rivals_projectile_data.json"),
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

        log::info!("[FieldProbe] Starting projectile probe for: {}", weapon_name);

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
            self.save_data(&weapon)?;
        }

        log::info!("[FieldProbe] Probe stopped");
        Ok(())
    }

    fn probe_loop(
        running: Arc<AtomicBool>,
        process: Arc<ProcessMemory>,
        offsets: Arc<Offsets>,
        weapon_name: String,
        output_path: PathBuf,
    ) {
        let mut drop_samples = Vec::new();
        let mut velocity_samples = Vec::new();
        let mut base_speed = 0.0f32;
        let mut base_gravity = 0.0f32;
        let start = Instant::now();

        while running.load(Ordering::Relaxed) {
            let fc = match Self::find_fighter_controller(&process, &offsets) {
                Ok(fc) if fc != 0 => fc,
                _ => {
                    thread::sleep(Duration::from_millis(100));
                    continue;
                }
            };

            // Read projectile data from equipped weapon
            let equipped = match process.read_usize(fc + offsets.fighter_controller.equipped_item) {
                Ok(e) if e != 0 => e,
                _ => {
                    thread::sleep(Duration::from_millis(100));
                    continue;
                }
            };

            // Read projectile properties
            let speed = process.read_f32(equipped + offsets.weapon_data.projectile_speed.unwrap_or(0))
                .unwrap_or(0.0);
            let gravity = process.read_f32(equipped + offsets.weapon_data.projectile_gravity.unwrap_or(0))
                .unwrap_or(0.0);
            let lifetime = process.read_f32(equipped + offsets.weapon_data.projectile_lifetime.unwrap_or(0))
                .unwrap_or(0.0);
            let size = process.read_f32(equipped + offsets.weapon_data.projectile_size.unwrap_or(0))
                .unwrap_or(0.0);

            if base_speed == 0.0 && speed > 0.0 {
                base_speed = speed;
                base_gravity = gravity;
            }

            // Detect projectile fire and track trajectory
            if Self::detect_projectile_fire(&process, &offsets, fc) {
                // Sample trajectory over time
                for tick in 0..20 {
                    thread::sleep(Duration::from_millis(50));
                    let pos = Self::read_projectile_position(&process, &offsets, fc);
                    let time = tick as f32 * 0.05;
                    let expected_drop = 0.5 * gravity * time * time;
                    let actual_drop = pos.1; // Y difference

                    drop_samples.push(ProjectileDropSample {
                        distance: pos.0,
                        drop: actual_drop,
                        time,
                    });
                    velocity_samples.push(speed);
                }
            }

            if start.elapsed() > Duration::from_secs(60) {
                log::info!("[FieldProbe] Probe timeout for {}", weapon_name);
                break;
            }

            if drop_samples.len() >= 20 {
                log::info!("[FieldProbe] Enough trajectory samples for {}", weapon_name);
                break;
            }

            thread::sleep(Duration::from_millis(100));
        }

        let data = ProjectileData {
            weapon_name: weapon_name.clone(),
            projectile_speed: base_speed,
            projectile_gravity: base_gravity,
            projectile_lifetime: lifetime,
            projectile_size: size,
            drop_samples,
            velocity_samples,
            shots_recorded: drop_samples.len() as u32 / 20,
            scan_duration: start.elapsed(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        };

        log::info!("[FieldProbe] Probe complete for {}: {} projectiles tracked", weapon_name, data.shots_recorded);
        Self::save_data_static(&output_path, &weapon_name, &data);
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

    fn detect_projectile_fire(process: &ProcessMemory, offsets: &Offsets, fc: usize) -> bool {
        // Detect when a projectile is fired
        // Could check for projectile creation event or ammo decrement
        false // Simplified
    }

    fn read_projectile_position(process: &ProcessMemory, offsets: &Offsets, fc: usize) -> (f32, f32) {
        // Read active projectile position (distance, drop)
        (0.0, 0.0)
    }

    fn save_data_static(path: &PathBuf, weapon: &str, data: &ProjectileData) {
        let mut map = HashMap::new();
        if path.exists() {
            if let Ok(content) = fs::read_to_string(path) {
                if let Ok(existing) = serde_json::from_str::<HashMap<String, ProjectileData>>(&content) {
                    map = existing;
                }
            }
        }
        map.insert(weapon.to_string(), data.clone());
        let _ = fs::write(path, serde_json::to_string_pretty(&map).unwrap_or_default());
    }

    fn save_data(&self, weapon: &str) -> Result<()> {
        if let Some(data) = self.data.get(weapon) {
            Self::save_data_static(&self.output_path, weapon, data);
        }
        Ok(())
    }

    pub fn get_data(&self, weapon: &str) -> Option<&ProjectileData> {
        self.data.get(weapon)
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }
}