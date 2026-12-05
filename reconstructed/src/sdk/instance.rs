// Nexus SDK Instance - Reconstructed from binary analysis


use crate::sdk::ProcessMemory;
use anyhow::Result;
use std::sync::Arc;

/// Roblox Instance wrapper
#[derive(Debug, Clone)]
pub struct Instance {
    pub address: usize,
    pub process: Arc<ProcessMemory>,
    pub class_descriptor: usize,
}

impl Instance {
    pub fn new(address: usize, process: Arc<ProcessMemory>) -> Self {
        // Read class descriptor pointer (usually at offset 0x18 or similar)
        let class_descriptor = process.read_usize(address + 0x18).unwrap_or(0);

        Self {
            address,
            process,
            class_descriptor,
        }
    }

    /// Get instance name
    pub fn name(&self) -> Result<Option<String>> {
        // Name usually at offset 0x30 or similar
        let name_ptr = self.process.read_usize(self.address + 0x30)?;
        if name_ptr != 0 {
            self.process.read_string(name_ptr)
        } else {
            Ok(None)
        }
    }

    /// Get class name
    pub fn class_name(&self) -> Result<Option<String>> {
        if self.class_descriptor != 0 {
            let name_ptr = self.process.read_usize(self.class_descriptor + 0x10)?;
            if name_ptr != 0 {
                return self.process.read_string(name_ptr);
            }
        }
        Ok(None)
    }

    /// Get parent instance
    pub fn parent(&self) -> Result<Option<Instance>> {
        let parent_ptr = self.process.read_usize(self.address + 0x38)?;
        if parent_ptr != 0 {
            Ok(Some(Instance::new(parent_ptr, self.process.clone())))
        } else {
            Ok(None)
        }
    }

    /// Get children
    pub fn children(&self) -> Result<Vec<Instance>> {
        let children_start = self.process.read_usize(self.address + 0x40)?;
        let children_count = self.process.read_u32(self.address + 0x48)?;

        let mut children = Vec::new();
        for i in 0..children_count {
            let child_ptr = self.process.read_usize(children_start + (i as usize * 8))?;
            if child_ptr != 0 {
                children.push(Instance::new(child_ptr, self.process.clone()));
            }
        }
        Ok(children)
    }

    /// Find child by name
    pub fn find_child(&self, name: &str) -> Result<Option<Instance>> {
        let children = self.children()?;
        for child in children {
            if child.name()?.as_deref() == Some(name) {
                return Ok(Some(child));
            }
        }
        Ok(None)
    }

    /// Find child by class name
    pub fn find_child_class(&self, class: &str) -> Result<Option<Instance>> {
        let children = self.children()?;
        for child in children {
            if child.class_name()?.as_deref() == Some(class) {
                return Ok(Some(child));
            }
        }
        Ok(None)
    }

    /// Get property value (simplified)
    pub fn get_property(&self, prop_name: &str) -> Result<Option<PropertyValue>> {
        // Would need to parse instance's property table
        // This is a placeholder for the actual implementation
        Ok(None)
    }

    /// Check if instance is a specific class
    pub fn is_a(&self, class: &str) -> Result<bool> {
        self.class_name().map(|n| n.as_deref() == Some(class)).unwrap_or(Ok(false))
    }

    /// Get full path from DataModel
    pub fn get_full_path(&self) -> Result<String> {
        let mut path = Vec::new();
        let mut current = Some(self.clone());

        while let Some(inst) = current {
            if let Ok(name) = inst.name() {
                if let Some(n) = name {
                    path.push(n);
                }
            }
            current = inst.parent().ok().flatten();
        }

        path.reverse();
        Ok(path.join("."))
    }
}

/// Property value types
#[derive(Debug, Clone)]
pub enum PropertyValue {
    String(String),
    Int(i32),
    Float(f32),
    Bool(bool),
    Vector3(crate::config::Vector3),
    Color3(crate::config::Color3),
    UDim2(crate::config::UDim2),
    BrickColor(u32),
    Enum(u32),
    Instance(Instance),
    Array(Vec<PropertyValue>),
}

/// Common Roblox instance types
pub mod classes {
    use super::*;

    pub struct Player(pub Instance);
    pub struct Model(pub Instance);
    pub struct Part(pub Instance);
    pub struct Humanoid(pub Instance);
    pub struct Tool(pub Instance);
    pub struct LocalScript(pub Instance);
    pub struct ModuleScript(pub Instance);
    pub struct Folder(pub Instance);
    pub struct Camera(pub Instance);
    pub struct Workspace(pub Instance);
    pub struct DataModel(pub Instance);
    pub struct Players(pub Instance);
    pub struct Teams(pub Instance);
    pub struct Lighting(pub Instance);
    pub struct ReplicatedStorage(pub Instance);
    pub struct ServerStorage(pub Instance);
    pub struct StarterGui(pub Instance);
    pub struct StarterPack(pub Instance);
    pub struct StarterPlayer(pub Instance);
    pub struct Sound(pub Instance);
    pub struct Animation(pub Instance);
    pub struct Motor6D(pub Instance);
    pub struct Weld(pub Instance);
    pub struct BasePart(pub Instance);
    pub struct MeshPart(pub Instance);
    pub struct SpecialMesh(pub Instance);
    pub struct Decal(pub Instance);
    pub struct Texture(pub Instance);
    pub struct BillboardGui(pub Instance);
    pub struct SurfaceGui(pub Instance);
    pub struct ScreenGui(pub Instance);
    pub struct TextLabel(pub Instance);
    pub struct TextButton(pub Instance);
    pub struct ImageLabel(pub Instance);
    pub struct ImageButton(pub Instance);
    pub struct Frame(pub Instance);
    pub struct ScrollingFrame(pub Instance);
    pub struct ViewportFrame(pub Instance);
}

impl Instance {
    /// Cast to specific class type
    pub fn as_player(&self) -> Option<classes::Player> {
        self.is_a("Player").ok().flatten().map(|_| classes::Player(self.clone()))
    }

    pub fn as_model(&self) -> Option<classes::Model> {
        self.is_a("Model").ok().flatten().map(|_| classes::Model(self.clone()))
    }

    pub fn as_humanoid(&self) -> Option<classes::Humanoid> {
        self.is_a("Humanoid").ok().flatten().map(|_| classes::Humanoid(self.clone()))
    }

    pub fn as_tool(&self) -> Option<classes::Tool> {
        self.is_a("Tool").ok().flatten().map(|_| classes::Tool(self.clone()))
    }

    pub fn as_part(&self) -> Option<classes::Part> {
        self.is_a("BasePart").ok().flatten().map(|_| classes::Part(self.clone()))
    }
}