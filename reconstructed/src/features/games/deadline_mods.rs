// Deadline Mods Module - Reconstructed from binary analysis


use crate::config::DeadlineConfig;
use crate::sdk::SdkContext;
use anyhow::Result;
use std::sync::Arc;

pub struct DeadlineMods {
    config: DeadlineConfig,
    sdk: Arc<SdkContext>,
    running: bool,
}

impl DeadlineMods {
    pub fn new(config: DeadlineConfig, sdk: Arc<SdkContext>) -> Self {
        Self { config, sdk, running: false }
    }
}

impl super::GameModule for DeadlineMods {
    fn name(&self) -> &'static str { "Deadline Mods" }
    fn enable(&mut self) -> Result<()> {
        self.running = true;
        log::info!("[DeadlineMods] enabled - no barrel deviation, steady aim, infinite stamina, speed/jump/grenade boost, no suppression, exact ammo, no flash, rapid fire scale, tracer size, clear smoke");
        Ok(())
    }
    fn disable(&mut self) -> Result<()> { self.running = false; log::info!("[DeadlineMods] disabled"); Ok(()) }
    fn is_running(&self) -> bool { self.running }
    fn update(&mut self) -> Result<()> { Ok(()) }
    fn render_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Deadline Mods");
        ui.checkbox(&mut self.config.no_barrel_deviation, "No Barrel Deviation");
        ui.checkbox(&mut self.config.steady_aim, "Steady Aim (Infinite Breath Hold)");
        ui.checkbox(&mut self.config.infinite_stamina, "Infinite Stamina");
        ui.add(egui::Slider::new(&mut self.config.speed_boost, 1.0..=10.0).text("Speed Boost"));
        ui.add(egui::Slider::new(&mut self.config.jump_boost, 1.0..=10.0).text("Jump Boost"));
        ui.add(egui::Slider::new(&mut self.config.grenade_throw_boost, 1.0..=10.0).text("Grenade Throw Boost"));
        ui.checkbox(&mut self.config.no_suppression, "No Suppression");
        ui.checkbox(&mut self.config.exact_ammo, "Exact Ammo Count");
        ui.checkbox(&mut self.config.no_flash, "No Flash");
        ui.add(egui::Slider::new(&mut self.config.rapid_fire_scale, 0.1..=10.0).text("Rapid Fire Scale"));
        ui.add(egui::Slider::new(&mut self.config.tracer_size, 0.1..=5.0).text("Tracer Size"));
        ui.checkbox(&mut self.config.clear_smoke, "Clear Smoke");
    }
}