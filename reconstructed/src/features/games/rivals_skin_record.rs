// Rivals Skin Record Module - Reconstructed from binary analysis


use crate::config::SkinMode;
use anyhow::Result;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordedSkinLoadout {
    pub name: String,
    pub timestamp: u64,
    pub weapon_skins: HashMap<String, RecordedWeaponSkin>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordedWeaponSkin {
    pub weapon_name: String,
    pub skin_name: String,
    pub icon_asset_id: u64,
    pub rarity: String,
    pub full_model: bool,
    pub mode: SkinMode,
    pub wrap_name: Option<String>,
    pub wrap_asset_id: Option<u64>,
}

pub struct RivalsSkinRecord {
    records_path: PathBuf,
    current_recording: Option<RecordedSkinLoadout>,
    saved_recordings: HashMap<String, RecordedSkinLoadout>,
    recording: bool,
}

impl RivalsSkinRecord {
    pub fn new() -> Self {
        let records_path = PathBuf::from(".").join("rivals_skin_recordings.json");

        let mut slf = Self {
            records_path,
            current_recording: None,
            saved_recordings: HashMap::new(),
            recording: false,
        };

        slf.load_recordings();
        slf
    }

    pub fn start_recording(&mut self, name: String) -> Result<()> {
        if self.recording {
            return Err(anyhow::anyhow!("Already recording"));
        }

        self.recording = true;
        self.current_recording = Some(RecordedSkinLoadout {
            name,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs(),
            weapon_skins: HashMap::new(),
        });

        log::info!("[RivalsSkinRecord] Started recording: {}", self.current_recording.as_ref().unwrap().name);
        Ok(())
    }

    pub fn stop_recording(&mut self) -> Result<()> {
        if !self.recording {
            return Ok(());
        }

        self.recording = false;

        if let Some(recording) = self.current_recording.take() {
            self.saved_recordings.insert(recording.name.clone(), recording.clone());
            self.save_recordings()?;
            log::info!("[RivalsSkinRecord] Saved recording: {}", recording.name);
        }

        Ok(())
    }

    pub fn record_skin_apply(&mut self, weapon: &str, skin_name: &str, icon_asset_id: u64, rarity: &str, full_model: bool, mode: SkinMode, wrap_name: Option<String>, wrap_asset_id: Option<u64>) {
        if !self.recording {
            return;
        }

        if let Some(recording) = &mut self.current_recording {
            recording.weapon_skins.insert(weapon.to_string(), RecordedWeaponSkin {
                weapon_name: weapon.to_string(),
                skin_name: skin_name.to_string(),
                icon_asset_id,
                rarity: rarity.to_string(),
                full_model,
                mode,
                wrap_name,
                wrap_asset_id,
            });
        }
    }

    pub fn playback(&self, name: &str) -> Option<&RecordedSkinLoadout> {
        self.saved_recordings.get(name)
    }

    pub fn list_recordings(&self) -> Vec<&RecordedSkinLoadout> {
        self.saved_recordings.values().collect()
    }

    pub fn delete_recording(&mut self, name: &str) -> Result<()> {
        self.saved_recordings.remove(name);
        self.save_recordings()?;
        Ok(())
    }

    fn load_recordings(&mut self) {
        if !self.records_path.exists() {
            return;
        }

        if let Ok(content) = fs::read_to_string(&self.records_path) {
            if let Ok(recordings) = serde_json::from_str::<HashMap<String, RecordedSkinLoadout>>(&content) {
                self.saved_recordings = recordings;
                log::info!("[RivalsSkinRecord] Loaded {} recordings", self.saved_recordings.len());
            }
        }
    }

    fn save_recordings(&self) -> Result<()> {
        let content = serde_json::to_string_pretty(&self.saved_recordings)?;
        fs::write(&self.records_path, content)?;
        Ok(())
    }

    pub fn is_recording(&self) -> bool {
        self.recording
    }

    pub fn current_recording_name(&self) -> Option<&str> {
        self.current_recording.as_ref().map(|r| r.name.as_str())
    }
}

// UI rendering
impl RivalsSkinRecord {
    pub fn render_record_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Rivals Skin Record/Playback");

        if !self.recording {
            if ui.button("Start Recording").clicked() {
                let name = format!("Loadout_{}", chrono::Local::now().format("%Y%m%d_%H%M%S"));
                let _ = self.start_recording(name);
            }
        } else {
            ui.colored_label(egui::Color32::RED, "● RECORDING");
            ui.label(format!("Current: {}", self.current_recording_name().unwrap_or("Unknown")));

            if ui.button("Stop Recording").clicked() {
                let _ = self.stop_recording();
            }
        }

        ui.separator();
        ui.label("Saved Recordings:");

        egui::ScrollArea::vertical().show(ui, |ui| {
            for recording in self.list_recordings() {
                ui.group(|ui| {
                    ui.label(format!("📁 {}", recording.name));
                    ui.label(format!("Weapons: {} | Time: {}",
                        recording.weapon_skins.len(),
                        chrono::DateTime::from_timestamp(recording.timestamp as i64, 0)
                            .map(|dt| dt.format("%Y-%m-%d %H:%M").to_string())
                            .unwrap_or_else(|| "Unknown".to_string())
                    ));

                    ui.horizontal(|ui| {
                        if ui.button("Playback").clicked() {
                            // Trigger playback in skin changer
                            log::info!("[RivalsSkinRecord] Playback requested: {}", recording.name);
                        }
                        if ui.button("Delete").clicked() {
                            let _ = self.delete_recording(&recording.name);
                        }
                    });
                });
            }
        }
    }
}