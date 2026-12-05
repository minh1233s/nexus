// Native Chams System - Reconstructed from binary analysis


use crate::config::{NativeChamsConfig, Color};
use anyhow::Result;

/// Native Chams shader modes (u_mode 0-21, 99)
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ChamsMode {
    Lambert = 0,           // Clean directional diffuse
    LambertFresnel = 1,    // Lambert + Fresnel rim
    CelShading = 2,        // Hard bands
    Outline = 3,           // Silhouette + shaded body
    Rainbow = 4,           // Animated hue shift
    Scanline = 5,          // CS wash + travelling bands
    TronNeon = 6,          // World-space grid lines
    Ghost = 7,             // Edge only
    GlowFilled = 8,        // Bright translucent fill
    CsGlow = 9,            // Team wash + frame + halo
    CsPulse = 10,          // Breathing CS Glow
    FlatUnshaded = 11,     // Stencil outline base
    PolishedMetal = 12,    // Metallic + roughness
    ChromeStudio = 13,     // Sky/horizon/floor env
    CarbonFibre = 14,      // Woven pattern
    Glass = 15,            // Physically-based glass
    FlowingMetal = 16,     // Dual-color sweep
    WorldPosCosine = 17,   // World-position hue cycling
    NeonGrid = 18,         // Sharp neon XZ lines
    HardBanded = 19,       // Hard bands + rim outline
    EmissiveBase = 20,     // Self-emissive (wall viz)
    DualLight = 21,        // Dual-light + emissive + rim
    Debug = 99,
}

impl ChamsMode {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => ChamsMode::Lambert,
            1 => ChamsMode::LambertFresnel,
            2 => ChamsMode::CelShading,
            3 => ChamsMode::Outline,
            4 => ChamsMode::Rainbow,
            5 => ChamsMode::Scanline,
            6 => ChamsMode::TronNeon,
            7 => ChamsMode::Ghost,
            8 => ChamsMode::GlowFilled,
            9 => ChamsMode::CsGlow,
            10 => ChamsMode::CsPulse,
            11 => ChamsMode::FlatUnshaded,
            12 => ChamsMode::PolishedMetal,
            13 => ChamsMode::ChromeStudio,
            14 => ChamsMode::CarbonFibre,
            15 => ChamsMode::Glass,
            16 => ChamsMode::FlowingMetal,
            17 => ChamsMode::WorldPosCosine,
            18 => ChamsMode::NeonGrid,
            19 => ChamsMode::HardBanded,
            20 => ChamsMode::EmissiveBase,
            21 => ChamsMode::DualLight,
            99 => ChamsMode::Debug,
            _ => ChamsMode::Lambert,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            ChamsMode::Lambert => "Lambert",
            ChamsMode::LambertFresnel => "Lambert + Fresnel",
            ChamsMode::CelShading => "Cel Shading",
            ChamsMode::Outline => "Outline",
            ChamsMode::Rainbow => "Rainbow",
            ChamsMode::Scanline => "Scanline",
            ChamsMode::TronNeon => "Tron/Neon",
            ChamsMode::Ghost => "Ghost",
            ChamsMode::GlowFilled => "Glow Filled",
            ChamsMode::CsGlow => "CS Glow",
            ChamsMode::CsPulse => "CS Pulse",
            ChamsMode::FlatUnshaded => "Flat Unshaded",
            ChamsMode::PolishedMetal => "Polished Metal",
            ChamsMode::ChromeStudio => "Chrome Studio",
            ChamsMode::CarbonFibre => "Carbon Fibre",
            ChamsMode::Glass => "Glass",
            ChamsMode::FlowingMetal => "Flowing Metal",
            ChamsMode::WorldPosCosine => "World-Pos Cosine",
            ChamsMode::NeonGrid => "Neon Grid",
            ChamsMode::HardBanded => "Hard-Banded",
            ChamsMode::EmissiveBase => "Emissive Base",
            ChamsMode::DualLight => "Dual Light",
            ChamsMode::Debug => "Debug",
        }
    }
}

/// Shader uniform parameters for Native Chams
#[derive(Debug, Clone)]
pub struct ChamsUniforms {
    pub u_mode: i32,
    pub u_color: [f32; 4],
    pub u_color2: [f32; 4],
    pub u_intensity: f32,
    pub u_metallic: f32,
    pub u_roughness: f32,
    pub u_speed: f32,
    pub u_time: f32,
    pub u_screen_size: [f32; 2],
    pub u_viewport: [f32; 2],
    pub u_model: [[f32; 4]; 4],
    pub u_outline_px: f32,
    pub u_outline_scale: f32,
}

impl Default for ChamsUniforms {
    fn default() -> Self {
        Self {
            u_mode: 0,
            u_color: [1.0, 1.0, 1.0, 1.0],
            u_color2: [1.0, 1.0, 1.0, 1.0],
            u_intensity: 0.5,
            u_metallic: 0.0,
            u_roughness: 0.5,
            u_speed: 1.0,
            u_time: 0.0,
            u_screen_size: [1920.0, 1080.0],
            u_viewport: [1920.0, 1080.0],
            u_model: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
            u_outline_px: 2.0,
            u_outline_scale: 1.0,
        }
    }
}

impl ChamsUniforms {
    pub fn from_config(config: &NativeChamsConfig, time: f32) -> Self {
        let mode = ChamsMode::from_u8(config.mode);
        Self {
            u_mode: mode as i32,
            u_color: [config.color.r, config.color.g, config.color.b, config.color.a],
            u_color2: [config.secondary_color.r, config.secondary_color.g, config.secondary_color.b, config.secondary_color.a],
            u_intensity: config.intensity,
            u_metallic: config.metallic,
            u_roughness: config.roughness,
            u_speed: config.anim_speed,
            u_time: time,
            ..Default::default()
        }
    }
}

/// Chams renderer (GPU-side)
pub struct ChamsRenderer {
    // Would hold wgpu pipeline, bind groups, etc.
    current_mode: ChamsMode,
    uniforms: ChamsUniforms,
}

impl ChamsRenderer {
    pub fn new() -> Self {
        Self {
            current_mode: ChamsMode::Lambert,
            uniforms: ChamsUniforms::default(),
        }
    }

    pub fn set_mode(&mut self, mode: ChamsMode) {
        self.current_mode = mode;
        self.uniforms.u_mode = mode as i32;
    }

    pub fn update_uniforms(&mut self, config: &NativeChamsConfig, time: f32) {
        self.uniforms = ChamsUniforms::from_config(config, time);
    }

    pub fn render(&mut self, meshes: &[RenderMesh]) -> Result<()> {
        // Would submit draw calls with chams pipeline
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct RenderMesh {
    pub vertex_buffer: Vec<Vertex>,
    pub index_buffer: Vec<u32>,
    pub transform: [[f32; 4]; 4],
}

#[derive(Debug, Clone, Copy)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub color: [f32; 4],
}

/// Wall-check chams (render through walls)
pub struct WallChams {
    enabled: bool,
    color: Color,
    tolerance: f32,
}

impl WallChams {
    pub fn new() -> Self {
        Self { enabled: false, color: Color::white(), tolerance: 0.1 }
    }

    pub fn set_config(&mut self, enabled: bool, color: Color, tolerance: f32) {
        self.enabled = enabled;
        self.color = color;
        self.tolerance = tolerance;
    }

    pub fn should_render_through_wall(&self, distance: f32, occlusion: f32) -> bool {
        self.enabled && occlusion < self.tolerance
    }
}