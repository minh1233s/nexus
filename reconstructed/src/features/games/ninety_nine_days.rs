// 99 Nights Module - Reconstructed from binary analysis


use crate::config::NinetyNineDaysConfig;
use crate::sdk::SdkContext;
use anyhow::Result;
use std::sync::Arc;

pub struct NinetyNineDays {
    config: NinetyNineDaysConfig,
    sdk: Arc<SdkContext>,
    running: bool,
}

impl NinetyNineDays {
    pub fn new(config: NinetyNineDaysConfig, sdk: Arc<SdkContext>) -> Self {
        Self { config, sdk, running: false }
    }
}

impl super::GameModule for NinetyNineDays {
    fn name(&self) -> &'static str { "99 Nights" }
    fn enable(&mut self) -> Result<()> {
        self.running = true;
        log::info!("[99Nights] enabled - animal/hostile/friendly NPC ESP, resources, crafting, chests, quests, entity names, survival HUD, kids tracker");
        Ok(())
    }
    fn disable(&mut self) -> Result<()> { self.running = false; log::info!("[99Nights] disabled"); Ok(()) }
    fn is_running(&self) -> bool { self.running }
    fn update(&mut self) -> Result<()> { Ok(()) }
    fn render_ui(&mut self, ui: &mut egui::Ui) {
        ui.checkbox(&mut self.config.show_animals, "Show Animals");
        ui.checkbox(&mut self.config.show_hostile_npcs, "Show Hostile NPCs");
        ui.checkbox(&mut self.config.show_friendly_npcs, "Show Friendly NPCs");
        ui.checkbox(&mut self.config.show_resources, "Show Resources");
        ui.checkbox(&mut self.config.show_crafting, "Show Crafting");
        ui.checkbox(&mut self.config.show_chests, "Show Chests");
        ui.checkbox(&mut self.config.show_quests, "Show Quests");
        ui.checkbox(&mut self.config.show_entity_names, "Show Entity Names");
        ui.checkbox(&mut self.config.survival_hud, "Survival HUD");
        ui.checkbox(&mut self.config.kids_tracker, "Kids Tracker");
    }
}