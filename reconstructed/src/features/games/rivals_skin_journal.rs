// Rivals Skin Journal Module - Reconstructed from binary analysis


use anyhow::Result;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalEntry {
    pub timestamp: u64,
    pub weapon: String,
    pub skin_name: String,
    pub icon_asset_id: u64,
    pub rarity: String,
    pub full_model: bool,
    pub action: JournalAction,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum JournalAction {
    Applied,
    Restored,
    Removed,
    Swapped,
}

pub struct RivalsSkinJournal {
    journal_path: PathBuf,
    max_entries: usize,
}

impl RivalsSkinJournal {
    pub fn new() -> Self {
        let appdata = std::env::var("APPDATA").unwrap_or_else(|_| ".".to_string());
        let journal_path = PathBuf::from(appdata).join("rivals_skins_journal.txt");

        Self {
            journal_path,
            max_entries: 10000,
        }
    }

    pub fn log_skin_change(
        &self,
        weapon: &str,
        skin_name: &str,
        icon_asset_id: u64,
        rarity: &str,
        full_model: bool,
        action: JournalAction,
    ) -> Result<()> {
        let entry = JournalEntry {
            timestamp: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
            weapon: weapon.to_string(),
            skin_name: skin_name.to_string(),
            icon_asset_id,
            rarity: rarity.to_string(),
            full_model,
            action,
        };

        self.write_entry(&entry)?;
        Ok(())
    }

    fn write_entry(&self, entry: &JournalEntry) -> Result<()> {
        // Format: weapon<TAB>icon_asset_id<TAB>rarity<TAB>full<TAB>action<TAB>skin_name<TAB>timestamp
        let line = format!(
            "{}\t{}\t{}\t{}\t{:?}\t{}\t{}\n",
            entry.weapon,
            entry.icon_asset_id,
            entry.rarity,
            entry.full_model,
            entry.action,
            entry.skin_name,
            entry.timestamp
        );

        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.journal_path)?;

        file.write_all(line.as_bytes())?;
        Ok(())
    }

    pub fn read_journal(&self) -> Result<Vec<JournalEntry>> {
        if !self.journal_path.exists() {
            return Ok(Vec::new());
        }

        let file = fs::File::open(&self.journal_path)?;
        let reader = BufReader::new(file);
        let mut entries = Vec::new();

        for line in reader.lines() {
            let line = line?;
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() >= 7 {
                let entry = JournalEntry {
                    weapon: parts[0].to_string(),
                    icon_asset_id: parts[1].parse().unwrap_or(0),
                    rarity: parts[2].to_string(),
                    full_model: parts[3].parse().unwrap_or(false),
                    action: match parts[4] {
                        "Applied" => JournalAction::Applied,
                        "Restored" => JournalAction::Restored,
                        "Removed" => JournalAction::Removed,
                        "Swapped" => JournalAction::Swapped,
                        _ => JournalAction::Applied,
                    },
                    skin_name: parts[5].to_string(),
                    timestamp: parts[6].parse().unwrap_or(0),
                };
                entries.push(entry);
            }
        }

        Ok(entries)
    }

    pub fn get_weapon_history(&self, weapon: &str) -> Result<Vec<JournalEntry>> {
        let all = self.read_journal()?;
        Ok(all.into_iter().filter(|e| e.weapon == weapon).collect())
    }

    pub fn get_recent(&self, count: usize) -> Result<Vec<JournalEntry>> {
        let mut all = self.read_journal()?;
        all.sort_by_key(|e| std::cmp::Reverse(e.timestamp));
        all.truncate(count);
        Ok(all)
    }

    pub fn clear(&self) -> Result<()> {
        if self.journal_path.exists() {
            fs::remove_file(&self.journal_path)?;
        }
        Ok(())
    }

    pub fn path(&self) -> &PathBuf {
        &self.journal_path
    }
}

// UI rendering
impl RivalsSkinJournal {
    pub fn render_journal_viewer(&self, ui: &mut egui::Ui) {
        ui.heading("Rivals Skin Journal");
        ui.label(format!("Path: {}", self.journal_path.display()));

        if ui.button("Refresh").clicked() {
            // Trigger refresh
        }

        if ui.button("Clear Journal").clicked() {
            let _ = self.clear();
        }

        ui.separator();

        match self.read_journal() {
            Ok(entries) => {
                ui.label(format!("Total entries: {}", entries.len()));

                egui::ScrollArea::vertical().show(ui, |ui| {
                    for entry in entries.iter().rev().take(100) {
                        ui.group(|ui| {
                            let time = chrono::DateTime::from_timestamp(entry.timestamp as i64, 0)
                                .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
                                .unwrap_or_else(|| "Unknown".to_string());

                            ui.label(format!("🔫 {} | {} | {}", entry.weapon, entry.skin_name, entry.rarity));
                            ui.label(format!("Action: {:?} | Asset ID: {} | Full: {}", entry.action, entry.icon_asset_id, entry.full_model));
                            ui.label(format!("Time: {}", time));
                        });
                    }
                });
            }
            Err(e) => {
                ui.colored_label(egui::Color32::RED, format!("Error reading journal: {}", e));
            }
        }
    }
}