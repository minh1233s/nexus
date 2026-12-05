// Rob It Module - Reconstructed from binary analysis


use crate::config::RobItConfig;
use crate::sdk::SdkContext;
use anyhow::Result;
use std::sync::Arc;

pub struct RobIt {
    config: RobItConfig,
    sdk: Arc<SdkContext>,
    running: bool,
}

impl RobIt {
    pub fn new(config: RobItConfig, sdk: Arc<SdkContext>) -> Self {
        Self { config, sdk, running: false }
    }
}

impl super::GameModule for RobIt {
    fn name(&self) -> &'static str { "Rob It" }
    fn enable(&mut self) -> Result<()> {
        self.running = true;
        log::info!("[RobIt] enabled - document/cash/valuable/key/misc ESP");
        Ok(())
    }
    fn disable(&mut self) -> Result<()> { self.running = false; log::info!("[RobIt] disabled"); Ok(()) }
    fn is_running(&self) -> bool { self.running }
    fn update(&mut self) -> Result<()> { Ok(()) }
    fn render_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Rob It");
        ui.checkbox(&mut self.config.document_esp, "Document ESP");
        ui.checkbox(&mut self.config.cash_esp, "Cash ESP");
        ui.checkbox(&mut self.config.valuable_esp, "Valuable ESP");
        ui.checkbox(&mut self.config.key_item_esp, "Key Item ESP");
        ui.checkbox(&mut self.config.misc_esp, "Misc ESP");
        ui.add(egui::Slider::new(&mut self.config.max_distance, 10.0..=5000.0).text("Max Distance"));
    }
}