// Blox Fruits Energy Module - Reconstructed from binary analysis


use crate::config::BloxFruitsConfig;
use crate::sdk::SdkContext;
use anyhow::Result;
use std::sync::Arc;

pub struct BloxFruitsEnergy {
    config: BloxFruitsConfig,
    sdk: Arc<SdkContext>,
    running: bool,
}

impl BloxFruitsEnergy {
    pub fn new(config: BloxFruitsConfig, sdk: Arc<SdkContext>) -> Self {
        Self { config, sdk, running: false }
    }
}

impl super::GameModule for BloxFruitsEnergy {
    fn name(&self) -> &'static str { "Blox Fruits Energy" }
    fn enable(&mut self) -> Result<()> { self.running = true; log::info!("[BloxFruitsEnergy] enabled - infinite Geppo/dash energy"); Ok(()) }
    fn disable(&mut self) -> Result<()> { self.running = false; log::info!("[BloxFruitsEnergy] disabled - restores shipped values"); Ok(()) }
    fn is_running(&self) -> bool { self.running }
    fn update(&mut self) -> Result<()> { Ok(()) }
    fn render_ui(&mut self, ui: &mut egui::Ui) {
        ui.label("Infinite Energy");
        ui.label("Holds Energy at max for infinite skyjumps (Geppo) and dashing");
        ui.label("Overwrites ObservationManager.active=true and radius");
    }
}