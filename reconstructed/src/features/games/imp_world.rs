// Imposter World Module - Reconstructed from binary analysis


use crate::config::ImposterConfig;
use crate::sdk::SdkContext;
use anyhow::Result;
use std::sync::Arc;

pub struct ImpWorld {
    config: ImposterConfig,
    sdk: Arc<SdkContext>,
    running: bool,
}

impl ImpWorld {
    pub fn new(config: ImposterConfig, sdk: Arc<SdkContext>) -> Self {
        Self { config, sdk, running: false }
    }
}

impl super::GameModule for ImpWorld {
    fn name(&self) -> &'static str { "Imposter World" }
    fn enable(&mut self) -> Result<()> {
        self.running = true;
        log::info!("[ImpWorld] enabled - body/decoy ESP, crew/imposter counts, tasks, sabotage HUD");
        Ok(())
    }
    fn disable(&mut self) -> Result<()> { self.running = false; log::info!("[ImpWorld] disabled"); Ok(()) }
    fn is_running(&self) -> bool { self.running }
    fn update(&mut self) -> Result<()> { Ok(()) }
    fn render_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Imposter World");
        ui.checkbox(&mut self.config.body_esp, "Body ESP");
        ui.checkbox(&mut self.config.decoy_esp, "Decoy ESP");
        ui.checkbox(&mut self.config.crew_count, "Crew Count");
        ui.checkbox(&mut self.config.imposter_count, "Imposter Count");
        ui.checkbox(&mut self.config.tasks, "Tasks Display");
        ui.checkbox(&mut self.config.sabotage_hud, "Sabotage HUD");
    }
}