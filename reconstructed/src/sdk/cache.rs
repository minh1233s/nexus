// Nexus SDK Instance Cache - Reconstructed from binary analysis


use crate::sdk::{Instance, ProcessMemory};
use anyhow::Result;
use std::collections::HashMap;
use std::sync::Arc;

/// Instance cache for fast lookups
pub struct InstanceCache {
    process: Arc<ProcessMemory>,
    by_name: HashMap<String, usize>,
    by_class: HashMap<String, Vec<usize>>,
    by_address: HashMap<usize, Instance>,
    datamodel_addr: Option<usize>,
    local_player_addr: Option<usize>,
    camera_addr: Option<usize>,
    workspace_addr: Option<usize>,
    last_update: std::time::Instant,
}

impl InstanceCache {
    pub fn new(process: Arc<ProcessMemory>) -> Self {
        Self {
            process,
            by_name: HashMap::new(),
            by_class: HashMap::new(),
            by_address: HashMap::new(),
            datamodel_addr: None,
            local_player_addr: None,
            camera_addr: None,
            workspace_addr: None,
            last_update: std::time::Instant::now(),
        }
    }

    /// Full cache rebuild - scans DataModel hierarchy
    pub fn rebuild(&mut self) -> Result<()> {
        self.by_name.clear();
        self.by_class.clear();
        self.by_address.clear();

        // Find DataModel
        self.datamodel_addr = self.find_datamodel()?;

        if let Some(dm) = self.datamodel_addr {
            let datamodel = Instance::new(dm, self.process.clone());
            self.cache_subtree(&datamodel)?;
        }

        // Find key instances
        self.local_player_addr = self.find_local_player()?;
        self.camera_addr = self.find_camera()?;
        self.workspace_addr = self.find_workspace()?;

        self.last_update = std::time::Instant::now();
        log::info!("[Cache] Rebuilt: {} instances cached", self.by_address.len());

        Ok(())
    }

    fn find_datamodel(&self) -> Result<Option<usize>> {
        // Pattern scan for DataModel
        let pattern = b"DataModel";
        let results = self.process.pattern_scan(pattern)?;

        for addr in results {
            if let Ok(inst) = Instance::new(addr, self.process.clone()) {
                if inst.class_name()? == Some("DataModel".to_string()) {
                    return Ok(Some(addr));
                }
            }
        }
        Ok(None)
    }

    fn find_local_player(&self) -> Result<Option<usize>> {
        // DataModel -> Players -> LocalPlayer
        if let Some(dm) = self.datamodel_addr {
            let players = self.find_child_by_name(dm, "Players")?;
            if let Some(p) = players {
                // LocalPlayer is a property of Players service
                let local_player_ptr = self.process.read_usize(p.address + 0x150)?; // LocalPlayer offset
                if local_player_ptr != 0 {
                    return Ok(Some(local_player_ptr));
                }
            }
        }
        Ok(None)
    }

    fn find_camera(&self) -> Result<Option<usize>> {
        // Workspace -> Camera
        if let Some(ws) = self.workspace_addr {
            let camera = self.find_child_by_name(ws, "Camera")?;
            if let Some(c) = camera {
                return Ok(Some(c.address));
            }
        }
        Ok(None)
    }

    fn find_workspace(&self) -> Result<Option<usize>> {
        // DataModel -> Workspace
        if let Some(dm) = self.datamodel_addr {
            self.find_child_by_name(dm, "Workspace").map(|c| c.map(|i| i.address))
        } else {
            Ok(None)
        }
    }

    fn find_child_by_name(&self, parent_addr: usize, name: &str) -> Result<Option<Instance>> {
        let parent = Instance::new(parent_addr, self.process.clone());
        parent.find_child(name)
    }

    fn cache_subtree(&mut self, instance: &Instance) -> Result<()> {
        let addr = instance.address;
        if self.by_address.contains_key(&addr) {
            return Ok(()); // Already cached
        }

        // Cache by address
        self.by_address.insert(addr, instance.clone());

        // Cache by name
        if let Ok(Some(name)) = instance.name() {
            self.by_name.insert(name, addr);
        }

        // Cache by class
        if let Ok(Some(class)) = instance.class_name() {
            self.by_class.entry(class).or_default().push(addr);
        }

        // Recurse children
        if let Ok(children) = instance.children() {
            for child in children {
                self.cache_subtree(&child)?;
            }
        }

        Ok(())
    }

    /// Incremental update - check for changes
    pub fn update(&mut self) -> Result<()> {
        // Check if enough time passed for incremental update
        if self.last_update.elapsed().as_secs() < 5 {
            return Ok(());
        }

        // For now, just rebuild on significant changes
        // In production, would do incremental diff
        self.rebuild()
    }

    pub fn find_by_name(&self, name: &str) -> Option<Instance> {
        self.by_name.get(name)
            .and_then(|addr| self.by_address.get(addr).cloned())
    }

    pub fn find_by_class(&self, class: &str) -> Vec<Instance> {
        self.by_class.get(class)
            .map(|addrs| addrs.iter().filter_map(|a| self.by_address.get(a).cloned()).collect())
            .unwrap_or_default()
    }

    pub fn get_by_address(&self, addr: usize) -> Option<Instance> {
        self.by_address.get(&addr).cloned()
    }

    pub fn get_local_player(&self) -> Option<Instance> {
        self.local_player_addr.and_then(|a| self.by_address.get(&a).cloned())
    }

    pub fn get_camera(&self) -> Option<Instance> {
        self.camera_addr.and_then(|a| self.by_address.get(&a).cloned())
    }

    pub fn get_workspace(&self) -> Option<Instance> {
        self.workspace_addr.and_then(|a| self.by_address.get(&a).cloned())
    }

    pub fn get_datamodel(&self) -> Option<Instance> {
        self.datamodel_addr.and_then(|a| self.by_address.get(&a).cloned())
    }

    pub fn count(&self) -> usize {
        self.by_address.len()
    }

    /// Get property cache for ESP
    pub fn get_esp_data(&self) -> EspData {
        let mut players = Vec::new();

        if let Some(local) = self.get_local_player() {
            if let Ok(players_service) = self.find_players_service() {
                if let Ok(children) = players_service.children() {
                    for child in children {
                        if child.is_a("Player").unwrap_or(false) {
                            if let Ok(character) = self.get_character(&child) {
                                players.push(PlayerEspData {
                                    address: character.address,
                                    name: child.name().unwrap_or(None).unwrap_or_default(),
                                    team: self.get_player_team(&child).unwrap_or(0),
                                    health: self.get_health(&character).unwrap_or(100.0),
                                    max_health: self.get_max_health(&character).unwrap_or(100.0),
                                    position: self.get_position(&character).unwrap_or_default(),
                                });
                            }
                        }
                    }
                }
            }
        }

        EspData { players }
    }

    fn find_players_service(&self) -> Result<Instance> {
        if let Some(dm) = self.get_datamodel() {
            dm.find_child("Players")?.ok_or_else(|| anyhow::anyhow!("Players not found"))
        } else {
            Err(anyhow::anyhow!("DataModel not found"))
        }
    }

    fn get_character(&self, player: &Instance) -> Result<Instance> {
        // Player.Character property
        let char_ptr = self.process.read_usize(player.address + 0x158)?; // Character offset
        if char_ptr != 0 {
            Ok(Instance::new(char_ptr, self.process.clone()))
        } else {
            Err(anyhow::anyhow!("No character"))
        }
    }

    fn get_player_team(&self, player: &Instance) -> Result<u32> {
        let team_ptr = self.process.read_usize(player.address + 0x160)?; // Team offset
        if team_ptr != 0 {
            let team = Instance::new(team_ptr, self.process.clone());
            Ok(team.name()?.unwrap_or_default().len() as u32) // Simplified
        } else {
            Ok(0)
        }
    }

    fn get_health(&self, character: &Instance) -> Result<f32> {
        if let Ok(humanoid) = character.find_child_class("Humanoid") {
            humanoid.get_property("Health")?.and_then(|v| match v {
                PropertyValue::Float(f) => Some(f),
                PropertyValue::Int(i) => Some(i as f32),
                _ => None,
            }).ok_or_else(|| anyhow::anyhow!("No health property"))
        } else {
            Err(anyhow::anyhow!("No humanoid"))
        }
    }

    fn get_max_health(&self, character: &Instance) -> Result<f32> {
        if let Ok(humanoid) = character.find_child_class("Humanoid") {
            humanoid.get_property("MaxHealth")?.and_then(|v| match v {
                PropertyValue::Float(f) => Some(f),
                PropertyValue::Int(i) => Some(i as f32),
                _ => None,
            }).ok_or_else(|| anyhow::anyhow!("No max health property"))
        } else {
            Err(anyhow::anyhow!("No humanoid"))
        }
    }

    fn get_position(&self, character: &Instance) -> Result<crate::config::Vector3> {
        if let Ok(hrp) = character.find_child("HumanoidRootPart") {
            hrp.get_property("Position")?.and_then(|v| match v {
                PropertyValue::Vector3(v) => Some(v),
                _ => None,
            }).ok_or_else(|| anyhow::anyhow!("No position"))
        } else {
            Err(anyhow::anyhow!("No HumanoidRootPart"))
        }
    }
}

#[derive(Debug, Clone)]
pub struct EspData {
    pub players: Vec<PlayerEspData>,
}

#[derive(Debug, Clone)]
pub struct PlayerEspData {
    pub address: usize,
    pub name: String,
    pub team: u32,
    pub health: f32,
    pub max_health: f32,
    pub position: crate::config::Vector3,
}

use crate::sdk::instance::PropertyValue;