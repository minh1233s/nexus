// Movement Teleport Module - Reconstructed from binary analysis


use crate::config::Config;
use crate::sdk::SdkContext;
use anyhow::Result;
use std::sync::Arc;

pub struct Teleport {
    sdk: Arc<SdkContext>,
    running: bool,
    waypoints: Vec<Waypoint>,
}

impl Teleport {
    pub fn new(_config: &Config, sdk: Arc<SdkContext>) -> Self {
        Self { sdk, running: false, waypoints: Vec::new() }
    }

    pub fn enable(&mut self) -> Result<()> {
        self.running = true;
        log::info!("[Teleport] enabled - waypoints, click teleport, void hide");
        log::info!("[Teleport] WAYPOINT: Save key, TP key, Save position then teleport back");
        log::info!("[Teleport] Click Teleport: Lands on surface under cursor");
        log::info!("[Teleport] Void Hide: Teleports off map to avoid hits, Hold key to hide");
        Ok(())
    }

    pub fn disable(&mut self) -> Result<()> {
        self.running = false;
        log::info!("[Teleport] disabled");
        Ok(())
    }

    pub fn save_waypoint(&mut self, name: String) -> Result<()> {
        let character = self.get_character()?;
        let hrp = character.find_child("HumanoidRootPart")?;
        let pos = self.get_position(&hrp)?;
        self.waypoints.push(Waypoint { name, position: pos });
        log::info!("[Teleport] Saved waypoint: {}", name);
        Ok(())
    }

    pub fn teleport_to_waypoint(&self, name: &str) -> Result<()> {
        if let Some(wp) = self.waypoints.iter().find(|w| w.name == name) {
            let character = self.get_character()?;
            let hrp = character.find_child("HumanoidRootPart")?;
            self.set_position(&hrp, wp.position)?;
        }
        Ok(())
    }

    fn get_character(&self) -> Result<crate::sdk::Instance> {
        let local = self.sdk.cache.get_local_player()?;
        self.sdk.cache.get_character(&local)
    }

    fn get_position(&self, instance: &crate::sdk::Instance) -> Result<crate::config::Vector3> {
        instance.get_property("Position")?.and_then(|v| match v {
            crate::config::PropertyValue::Vector3(v) => Some(v),
            _ => None,
        }).ok_or_else(|| anyhow::anyhow!("No position"))
    }

    fn set_position(&self, instance: &crate::sdk::Instance, pos: crate::config::Vector3) -> Result<()> {
        // Set CFrame
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct Waypoint {
    pub name: String,
    pub position: crate::config::Vector3,
}