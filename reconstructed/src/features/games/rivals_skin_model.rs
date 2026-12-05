// Rivals Skin Model Module - Reconstructed from binary analysis


use crate::sdk::{Instance, ProcessMemory};
use crate::utils::offsets::Offsets;
use anyhow::Result;
use std::sync::Arc;

pub struct RivalsSkinModel {
    process: Arc<ProcessMemory>,
    offsets: Arc<Offsets>,
}

impl RivalsSkinModel {
    pub fn new(process: Arc<ProcessMemory>, offsets: Arc<Offsets>) -> Self {
        Self { process, offsets }
    }

    /// Diagnostic: Dump ViewModels tree structure
    /// Path: PlayerScripts.Assets.Key.nade.Medkit.Flare Gun.ItemVisualShell
    pub fn dump_viewmodels_tree(&self) -> Result<ViewModelsTree> {
        let viewmodels = self.find_viewmodels()?;
        if viewmodels == 0 {
            return Err(anyhow::anyhow!("ViewModels not found"));
        }

        let mut tree = ViewModelsTree::new();
        self.traverse_viewmodels(viewmodels, 0, &mut tree)?;
        Ok(tree)
    }

    fn find_viewmodels(&self) -> Result<usize> {
        let pattern = b"ViewModels";
        let results = self.process.pattern_scan(pattern)?;

        for addr in results {
            if self.verify_viewmodels(addr) {
                return Ok(addr);
            }
        }
        Ok(0)
    }

    fn verify_viewmodels(&self, addr: usize) -> bool {
        if let Ok(weapons) = self.process.read_usize(addr + self.offsets.viewmodels.weapons_folder) {
            weapons != 0
        } else {
            false
        }
    }

    fn traverse_viewmodels(&self, addr: usize, depth: usize, tree: &mut ViewModelsTree) -> Result<()> {
        if depth > 10 {
            return Ok(()); // Prevent infinite recursion
        }

        // Read instance name
        let name_ptr = self.process.read_usize(addr + self.offsets.instance.name)?;
        let name = if name_ptr != 0 {
            self.process.read_string(name_ptr)?.unwrap_or_default()
        } else {
            format!("Unknown_0x{:x}", addr)
        };

        // Read children
        let children_start = self.process.read_usize(addr + self.offsets.instance.children_start)?;
        let children_count = self.process.read_u32(addr + self.offsets.instance.children_count)?;

        let node = ViewModelNode {
            address: addr,
            name: name.clone(),
            depth,
            children: Vec::new(),
        };

        let node_index = tree.nodes.len();
        tree.nodes.push(node);

        if let Some(parent) = tree.nodes.get_mut(tree.current_parent) {
            parent.children.push(node_index);
        }
        tree.current_parent = node_index;

        // Traverse children
        for i in 0..children_count {
            let child_ptr = self.process.read_usize(children_start + (i as usize * 8))?;
            if child_ptr != 0 {
                self.traverse_viewmodels(child_ptr, depth + 1, tree)?;
            }
        }

        tree.current_parent = tree.nodes[node_index].depth.saturating_sub(1);
        Ok(())
    }

    /// Diagnostic: Parse skin definition from ViewModel
    pub fn parse_skin_definition(&self, viewmodel_addr: usize) -> Result<SkinDefinition> {
        // Read skin metadata from ViewModel
        let skin_id = self.process.read_u64(viewmodel_addr + self.offsets.viewmodel.skin_id)?;
        let model_ptr = self.process.read_usize(viewmodel_addr + self.offsets.viewmodel.model_ptr)?;
        let icon_asset_id = self.process.read_u64(viewmodel_addr + self.offsets.viewmodel.icon_asset_id)?;
        let rarity_ptr = self.process.read_usize(viewmodel_addr + self.offsets.viewmodel.rarity)?;
        let rarity = if rarity_ptr != 0 {
            self.process.read_string(rarity_ptr)?.unwrap_or_default()
        } else {
            "Common".to_string()
        };

        // Read animation pointers
        let mut animations = Vec::new();
        let anim_start = self.process.read_usize(viewmodel_addr + self.offsets.viewmodel.animations)?;
        let anim_count = self.process.read_u32(viewmodel_addr + self.offsets.viewmodel.anim_count)?;

        for i in 0..anim_count {
            let anim_ptr = self.process.read_usize(anim_start + (i as usize * 8))?;
            if anim_ptr != 0 {
                let anim_id = self.process.read_u64(anim_ptr + self.offsets.animation.asset_id)?;
                let anim_name_ptr = self.process.read_usize(anim_ptr + self.offsets.animation.name)?;
                let anim_name = if anim_name_ptr != 0 {
                    self.process.read_string(anim_name_ptr)?.unwrap_or_default()
                } else {
                    format!("Anim_{}", i)
                };
                animations.push(AnimationDef { asset_id: anim_id, name: anim_name });
            }
        }

        Ok(SkinDefinition {
            skin_id,
            model_ptr,
            icon_asset_id,
            rarity,
            animations,
        })
    }

    /// Check if ViewModels path changed (Roblox update)
    pub fn check_viewmodels_path(&self) -> bool {
        self.find_viewmodels().unwrap_or(0) != 0
    }
}

#[derive(Debug, Clone, Default)]
pub struct ViewModelsTree {
    pub nodes: Vec<ViewModelNode>,
    current_parent: usize,
}

#[derive(Debug, Clone)]
pub struct ViewModelNode {
    pub address: usize,
    pub name: String,
    pub depth: usize,
    pub children: Vec<usize>,
}

#[derive(Debug, Clone)]
pub struct SkinDefinition {
    pub skin_id: u64,
    pub model_ptr: usize,
    pub icon_asset_id: u64,
    pub rarity: String,
    pub animations: Vec<AnimationDef>,
}

#[derive(Debug, Clone)]
pub struct AnimationDef {
    pub asset_id: u64,
    pub name: String,
}

// UI rendering for diagnostics
impl RivalsSkinModel {
    pub fn render_diagnostics(&self, ui: &mut egui::Ui) {
        ui.heading("Rivals Skin Model Diagnostics");

        if ui.button("Dump ViewModels Tree").clicked() {
            match self.dump_viewmodels_tree() {
                Ok(tree) => {
                    log::info!("ViewModels tree dumped: {} nodes", tree.nodes.len());
                    self.print_tree(&tree);
                }
                Err(e) => log::error!("Failed to dump ViewModels: {}", e),
            }
        }

        if ui.button("Check ViewModels Path").clicked() {
            let ok = self.check_viewmodels_path();
            log::info!("ViewModels path valid: {}", ok);
        }
    }

    fn print_tree(&self, tree: &ViewModelsTree) {
        for node in &tree.nodes {
            let indent = "  ".repeat(node.depth);
            log::info!("{}0x{:x}: {}", indent, node.address, node.name);
        }
    }
}