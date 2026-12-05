// FPS Unlocker Module - Reconstructed from binary analysis


use crate::config::FpsUnlockerConfig;
use crate::sdk::SdkContext;
use anyhow::Result;
use std::sync::Arc;

pub struct FpsUnlocker {
    config: FpsUnlockerConfig,
    sdk: Arc<SdkContext>,
    running: bool,
}

impl FpsUnlocker {
    pub fn new(config: FpsUnlockerConfig, sdk: Arc<SdkContext>) -> Self {
        Self { config, sdk, running: false }
    }

    pub fn enable(&mut self) -> Result<()> {
        if !self.config.enabled { return Ok(()); }
        self.running = true;
        log::info!("[FpsUnlocker] enabled - unlocks frame rate");
        log::info!("[FpsUnlocker] Target FPS: {}", self.config.target_fps);
        Ok(())
    }

    pub fn disable(&mut self) -> Result<()> {
        self.running = false;
        log::info!("[FpsUnlocker] disabled");
        Ok(())
    }

    pub fn update(&mut self) -> Result<()> {
        if !self.running { return Ok(()); }
        // Remove FPS cap via RenderSettings or RunService
        Ok(())
    }
}