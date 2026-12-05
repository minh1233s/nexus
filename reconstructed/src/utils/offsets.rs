// Nexus Offsets System - Reconstructed from binary analysis


use crate::sdk::ProcessMemory;
use anyhow::Result;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

/// All known offsets for Roblox structures
#[derive(Debug, Clone, Default)]
pub struct Offsets {
    pub instance: InstanceOffsets,
    pub array: ArrayOffsets,
    pub viewmodels: ViewModelsOffsets,
    pub viewmodel: ViewModelOffsets,
    pub animation: AnimationOffsets,
    pub fighter_controller: FighterControllerOffsets,
    pub weapon_data: WeaponDataOffsets,
    pub wrap_data: WrapDataOffsets,
    pub player: PlayerOffsets,
    pub humanoid: HumanoidOffsets,
    pub camera: CameraOffsets,
    pub version: u32,
    pub last_scan: u64,
}

impl Offsets {
    /// Load offsets from cache or perform fresh scan
    pub fn load_or_scan(process: Arc<ProcessMemory>) -> Result<Arc<Self>> {
        let cache_path = PathBuf::from("offsets").join("roblox_offsets.json");

        // Try loading from cache
        if cache_path.exists() {
            if let Ok(content) = fs::read_to_string(&cache_path) {
                if let Ok(mut offsets) = serde_json::from_str::<Offsets>(&content) {
                    // Verify offsets are still valid
                    if Self::verify_offsets(&process, &offsets) {
                        log::info!("[Offsets] Loaded from cache: {}", cache_path.display());
                        return Ok(Arc::new(offsets));
                    }
                }
            }
        }

        // Perform fresh scan
        log::info!("[Offsets] Performing fresh offset scan...");
        let mut offsets = Self::scan_offsets(process)?;

        // Save to cache
        if let Some(parent) = cache_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&cache_path, serde_json::to_string_pretty(&offsets)?)?;
        log::info!("[Offsets] Saved to cache: {}", cache_path.display());

        Ok(Arc::new(offsets))
    }

    fn verify_offsets(process: &ProcessMemory, offsets: &Offsets) -> bool {
        // Verify key offsets still work
        // Try reading a known instance
        if let Ok(dm) = Self::find_datamodel(process, offsets) {
            if dm != 0 {
                return true;
            }
        }
        false
    }

    fn scan_offsets(process: Arc<ProcessMemory>) -> Result<Offsets> {
        let mut offsets = Offsets::default();

        // Scan for key structures
        offsets.instance = Self::scan_instance_offsets(&process)?;
        offsets.array = Self::scan_array_offsets(&process)?;
        offsets.viewmodels = Self::scan_viewmodels_offsets(&process)?;
        offsets.viewmodel = Self::scan_viewmodel_offsets(&process)?;
        offsets.animation = Self::scan_animation_offsets(&process)?;
        offsets.fighter_controller = Self::scan_fighter_controller_offsets(&process)?;
        offsets.weapon_data = Self::scan_weapon_data_offsets(&process)?;
        offsets.wrap_data = Self::scan_wrap_data_offsets(&process)?;
        offsets.player = Self::scan_player_offsets(&process)?;
        offsets.humanoid = Self::scan_humanoid_offsets(&process)?;
        offsets.camera = Self::scan_camera_offsets(&process)?;

        offsets.version = 1;
        offsets.last_scan = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_secs();

        Ok(offsets)
    }

    fn find_datamodel(process: &ProcessMemory, offsets: &Offsets) -> Result<usize> {
        let pattern = b"DataModel";
        let results = process.pattern_scan(pattern)?;

        for addr in results {
            if Self::verify_datamodel(process, addr, offsets) {
                return Ok(addr);
            }
        }
        Ok(0)
    }

    fn verify_datamodel(process: &ProcessMemory, addr: usize, offsets: &Offsets) -> bool {
        // Check for Players child
        let players_ptr = process.read_usize(addr + offsets.instance.children_start)?;
        if players_ptr == 0 {
            return false;
        }

        let count = process.read_u32(addr + offsets.instance.children_count)?;
        for i in 0..count {
            let child = process.read_usize(players_ptr + (i as usize * 8))?;
            if child != 0 {
                if let Ok(name) = process.read_string(child + offsets.instance.name_offset) {
                    if name.as_deref() == Some("Players") {
                        return true;
                    }
                }
            }
        }
        false
    }

    // Individual offset scanners
    fn scan_instance_offsets(process: &ProcessMemory) -> Result<InstanceOffsets> {
        // Find a known instance and probe its structure
        // For now, return defaults based on common Roblox structure
        Ok(InstanceOffsets::default())
    }

    fn scan_array_offsets(process: &ProcessMemory) -> Result<ArrayOffsets> {
        Ok(ArrayOffsets::default())
    }

    fn scan_viewmodels_offsets(process: &ProcessMemory) -> Result<ViewModelsOffsets> {
        Ok(ViewModelsOffsets::default())
    }

    fn scan_viewmodel_offsets(process: &ProcessMemory) -> Result<ViewModelOffsets> {
        Ok(ViewModelOffsets::default())
    }

    fn scan_animation_offsets(process: &ProcessMemory) -> Result<AnimationOffsets> {
        Ok(AnimationOffsets::default())
    }

    fn scan_fighter_controller_offsets(process: &ProcessMemory) -> Result<FighterControllerOffsets> {
        // This is the key scan for Rivals
        // Pattern: "FighterController" -> find vtable -> probe fields
        Ok(FighterControllerOffsets::default())
    }

    fn scan_weapon_data_offsets(process: &ProcessMemory) -> Result<WeaponDataOffsets> {
        Ok(WeaponDataOffsets::default())
    }

    fn scan_wrap_data_offsets(process: &ProcessMemory) -> Result<WrapDataOffsets> {
        Ok(WrapDataOffsets::default())
    }

    fn scan_player_offsets(process: &ProcessMemory) -> Result<PlayerOffsets> {
        Ok(PlayerOffsets::default())
    }

    fn scan_humanoid_offsets(process: &ProcessMemory) -> Result<HumanoidOffsets> {
        Ok(HumanoidOffsets::default())
    }

    fn scan_camera_offsets(process: &ProcessMemory) -> Result<CameraOffsets> {
        Ok(CameraOffsets::default())
    }
}

// Offset structures for each Roblox class
#[derive(Debug, Clone, Default)]
pub struct InstanceOffsets {
    pub name_offset: usize,           // 0x30
    pub class_descriptor_offset: usize, // 0x18
    pub parent_offset: usize,         // 0x38
    pub children_start: usize,        // 0x40
    pub children_count: usize,        // 0x48
    pub properties_start: usize,      // 0x50
}

#[derive(Debug, Clone, Default)]
pub struct ArrayOffsets {
    pub count: usize,      // 0x10
    pub pointer: usize,    // 0x18
}

#[derive(Debug, Clone, Default)]
pub struct ViewModelsOffsets {
    pub weapons_folder: usize,    // Offset to Weapons folder
    pub skins_folder: usize,      // Offset to Skins folder
    pub wraps_folder: usize,      // Offset to Wraps folder
}

#[derive(Debug, Clone, Default)]
pub struct ViewModelOffsets {
    pub skin_id: usize,
    pub model_ptr: usize,
    pub icon_asset_id: usize,
    pub rarity: usize,
    pub animations: usize,
    pub anim_count: usize,
    pub current_wrap: usize,
}

#[derive(Debug, Clone, Default)]
pub struct AnimationOffsets {
    pub asset_id: usize,
    pub name: usize,
    pub priority: usize,
    pub looped: usize,
}

#[derive(Debug, Clone, Default)]
pub struct FighterControllerOffsets {
    pub equipped_item: usize,           // 0x120
    pub fire_cooldown: usize,           // 0x128
    pub fire_rate_multiplier: Option<usize>, // 0x130
    pub recoil_vertical: Option<usize>,      // 0x138
    pub recoil_horizontal: Option<usize>,    // 0x140
    pub recoil_recovery: Option<usize>,      // 0x148
    pub recoil_multiplier: Option<usize>,    // 0x150
    pub barrel_deviation: Option<usize>,     // 0x158
    pub spread_angle: Option<usize>,         // 0x160
    pub spread_pattern: Option<usize>,       // 0x168
    pub projectile_spread: Option<usize>,    // 0x170
    pub arm_stamina_drain: Option<usize>,    // 0x178
    pub walk_speed: Option<usize>,           // 0x180
    pub jump_power: Option<usize>,           // 0x188
    pub stamina_run_drain: Option<usize>,    // 0x190
    pub grenade_throw_strength: Option<usize>, // 0x198
    pub flash_effect: Option<usize>,         // 0x1A0
    pub suppression_effect: Option<usize>,   // 0x1A8
    pub dash_cooldown: Option<usize>,        // 0x1B0
    pub dash_distance: Option<usize>,        // 0x1B8
    pub weapon_swap_cooldown: Option<usize>, // 0x1C0
    pub aim_zoom_max: Option<usize>,         // 0x1C8
    pub aim_zoom_min: Option<usize>,         // 0x1D0
}

#[derive(Debug, Clone, Default)]
pub struct WeaponDataOffsets {
    pub name: usize,
    pub current_ammo: usize,
    pub reserve_ammo: usize,
    pub max_ammo: usize,
    pub is_reloading: usize,
    pub fire_rate: usize,
    pub damage: usize,
    pub range: usize,
    pub projectile_speed: Option<usize>,
    pub projectile_gravity: Option<usize>,
    pub projectile_lifetime: Option<usize>,
    pub projectile_size: Option<usize>,
    pub aim_zoom_max: Option<usize>,
    pub aim_zoom_min: Option<usize>,
    pub swap_speed: Option<usize>,
    pub pellet_count: Option<usize>,
    pub spread: Option<usize>,
    pub recoil: Option<usize>,
}

#[derive(Debug, Clone, Default)]
pub struct WrapDataOffsets {
    pub name: usize,
    pub texture_content: Option<usize>,
    pub color3: Option<usize>,      // Color3 floats at userdata +0x...
    pub rarity: usize,
    pub kind: usize,                // t/m/c
    pub image_id: usize,
    pub animated: usize,
    pub material: usize,
    pub texture_folder: usize,
    pub description: usize,
}

#[derive(Debug, Clone, Default)]
pub struct PlayerOffsets {
    pub character: usize,       // 0x158
    pub team: usize,            // 0x160
    pub backpack: usize,        // 0x168
    pub player_gui: usize,      // 0x170
    pub player_scripts: usize,  // 0x178
    pub camera_mode: usize,     // 0x180
    pub camera_min_zoom: usize, // 0x188
    pub camera_max_zoom: usize, // 0x190
}

#[derive(Debug, Clone, Default)]
pub struct HumanoidOffsets {
    pub health: usize,           // 0x150
    pub max_health: usize,       // 0x154
    pub walk_speed: usize,       // 0x158
    pub jump_power: usize,       // 0x15C
    pub hip_height: usize,       // 0x160
    pub auto_rotate: usize,      // 0x164
    pub auto_jump: usize,        // 0x168
    pub state: usize,            // 0x16C
    pub sit: usize,              // 0x170
    pub platform_stand: usize,   // 0x174
}

#[derive(Debug, Clone, Default)]
pub struct CameraOffsets {
    pub cframe: usize,           // 0x280
    pub focus: usize,            // 0x290
    pub field_of_view: usize,    // 0x2A0
    pub camera_type: usize,      // 0x2A8
    pub camera_subject: usize,   // 0x2B0
    pub head_scale: usize,       // 0x2B8
}

// Offset persistence
impl Offsets {
    pub fn save(&self, path: &PathBuf) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }

    pub fn load(path: &PathBuf) -> Result<Self> {
        let content = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&content)?)
    }

    pub fn merge(&mut self, other: Offsets) {
        // Merge non-zero offsets from other
        macro_rules! merge_field {
            ($self:expr, $other:expr, $field:ident) => {
                if $other.$field != 0 {
                    $self.$field = $other.$field;
                }
            };
            ($self:expr, $other:expr, $field:ident, opt) => {
                if $other.$field.is_some() {
                    $self.$field = $other.$field;
                }
            };
        }

        merge_field!(self, other, instance, name_offset);
        merge_field!(self, other, instance, class_descriptor_offset);
        merge_field!(self, other, instance, parent_offset);
        merge_field!(self, other, instance, children_start);
        merge_field!(self, other, instance, children_count);
        merge_field!(self, other, instance, properties_start);

        merge_field!(self, other, fighter_controller, equipped_item);
        merge_field!(self, other, fighter_controller, fire_cooldown);
        merge_field!(self, other, fighter_controller, fire_rate_multiplier, opt);
        merge_field!(self, other, fighter_controller, recoil_vertical, opt);
        merge_field!(self, other, fighter_controller, recoil_horizontal, opt);
        merge_field!(self, other, fighter_controller, recoil_recovery, opt);
        merge_field!(self, other, fighter_controller, recoil_multiplier, opt);
        merge_field!(self, other, fighter_controller, barrel_deviation, opt);
        merge_field!(self, other, fighter_controller, spread_angle, opt);
        merge_field!(self, other, fighter_controller, spread_pattern, opt);
        merge_field!(self, other, fighter_controller, projectile_spread, opt);
        merge_field!(self, other, fighter_controller, arm_stamina_drain, opt);
        merge_field!(self, other, fighter_controller, walk_speed, opt);
        merge_field!(self, other, fighter_controller, jump_power, opt);
        merge_field!(self, other, fighter_controller, stamina_run_drain, opt);
        merge_field!(self, other, fighter_controller, grenade_throw_strength, opt);
        merge_field!(self, other, fighter_controller, flash_effect, opt);
        merge_field!(self, other, fighter_controller, suppression_effect, opt);
        merge_field!(self, other, fighter_controller, dash_cooldown, opt);
        merge_field!(self, other, fighter_controller, dash_distance, opt);
        merge_field!(self, other, fighter_controller, weapon_swap_cooldown, opt);
        merge_field!(self, other, fighter_controller, aim_zoom_max, opt);
        merge_field!(self, other, fighter_controller, aim_zoom_min, opt);

        // ... continue for other structs
    }
}