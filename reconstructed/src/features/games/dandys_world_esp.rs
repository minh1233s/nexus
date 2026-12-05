// Dandy's World ESP Module - Reconstructed from binary analysis


use crate::config::DandysWorldConfig;
use crate::sdk::SdkContext;
use anyhow::Result;
use std::sync::Arc;

pub struct DandysWorldEsp {
    config: DandysWorldConfig,
    sdk: Arc<SdkContext>,
    running: bool,
}

impl DandysWorldEsp {
    pub fn new(config: DandysWorldConfig, sdk: Arc<SdkContext>) -> Self {
        Self { config, sdk, running: false }
    }
}

impl super::GameModule for DandysWorldEsp {
    fn name(&self) -> &'static str { "Dandy's World ESP" }
    fn enable(&mut self) -> Result<()> {
        self.running = true;
        log::info!("[DandysWorldESP] enabled - monster/generator/ally ESP, auto skillcheck, fast decode, stealth/speed mult");
        Ok(())
    }
    fn disable(&mut self) -> Result<()> { self.running = false; log::info!("[DandysWorldESP] disabled"); Ok(()) }
    fn is_running(&self) -> bool { self.running }
    fn update(&mut self) -> Result<()> { Ok(()) }
    fn render_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Dandy's World ESP");
        ui.checkbox(&mut self.config.monster_esp, "Monster ESP");
        ui.checkbox(&mut self.config.generator_esp, "Generator ESP");
        ui.checkbox(&mut self.config.ally_esp, "Ally ESP");
        ui.checkbox(&mut self.config.auto_skillcheck, "Auto Skillcheck");
        ui.add(egui::Slider::new(&mut self.config.decode_mult, 0.1..=10.0).text("Decode Mult"));
        ui.add(egui::Slider::new(&mut self.config.stealth_mult, 0.1..=10.0).text("Stealth Mult"));
        ui.add(egui::Slider::new(&mut self.config.run_speed, 1.0..=50.0).text("Run Speed"));
        ui.add(egui::Slider::new(&mut self.config.run_speed_mult, 0.1..=10.0).text("Run Speed Mult"));
        ui.checkbox(&mut self.config.flags_only, "Flags Only");
    }
}