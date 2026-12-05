// Dex Explorer Module - Reconstructed from binary analysis


use crate::config::Config;
use crate::sdk::{Instance, SdkContext};
use anyhow::Result;
use std::sync::Arc;

pub struct DexExplorer {
    sdk: Arc<SdkContext>,
    running: bool,
    selected_instance: Option<usize>,
}

impl DexExplorer {
    pub fn new(_config: &Config, sdk: Arc<SdkContext>) -> Self {
        Self { sdk, running: false, selected_instance: None }
    }

    pub fn enable(&mut self) -> Result<()> {
        self.running = true;
        log::info!("[DexExplorer] enabled - instance tree explorer");
        log::info!("[DexExplorer] Protected by PSUMoonsec");
        Ok(())
    }

    pub fn disable(&mut self) -> Result<()> {
        self.running = false;
        log::info!("[DexExplorer] disabled");
        Ok(())
    }

    pub fn get_instance_tree(&self) -> Result<Vec<InstanceNode>> {
        let datamodel = self.sdk.cache.get_datamodel()?;
        self.build_tree(&datamodel, 0)
    }

    fn build_tree(&self, instance: &Instance, depth: usize) -> Result<Vec<InstanceNode>> {
        let mut nodes = Vec::new();
        let name = instance.name()?.unwrap_or_default();
        let class = instance.class_name()?.unwrap_or_default();
        let children = instance.children()?;

        nodes.push(InstanceNode {
            address: instance.address,
            name,
            class,
            depth,
            children: Vec::new(),
        });

        for child in children {
            nodes.extend(self.build_tree(&child, depth + 1)?);
        }

        Ok(nodes)
    }
}

#[derive(Debug, Clone)]
pub struct InstanceNode {
    pub address: usize,
    pub name: String,
    pub class: String,
    pub depth: usize,
    pub children: Vec<InstanceNode>,
}