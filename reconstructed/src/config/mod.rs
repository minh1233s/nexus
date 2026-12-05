// Nexus Config Structures - Reconstructed from binary analysis


pub mod types;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
pub use types::{Vector3, Color3, Color4, UDim2, CFrame, Ray};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub config_version: u32,
    pub general: GeneralConfig,
    pub visuals: VisualsConfig,
    pub aimbot: AimbotConfig,
    pub triggerbot: TriggerbotConfig,
    pub camera_aim: CameraAimConfig,
    pub silent_aim: SilentAimConfig,
    pub viewport_aim: ViewportAimConfig,
    pub mouse_aim: MouseAimConfig,
    pub movement: MovementConfig,
    pub world: WorldConfig,
    pub camera: CameraConfig,
    pub interface: InterfaceConfig,
    pub performance: PerformanceConfig,
    pub hotkeys: HotkeyBindings,
    pub hotkey_bindings: HotkeyBindings,
    pub autoclicker: AutoclickerConfig,
    pub hitbox: HitboxConfig,
    pub anti_afk: AntiAfkConfig,
    pub vc_bypass: VcBypassConfig,
    pub rivals_no_recoil: RivalsNoRecoilConfig,
    pub rivals_no_spread: RivalsNoSpreadConfig,
    pub rivals_hitreg: RivalsHitregConfig,
    pub rivals_utilities: RivalsUtilitiesConfig,
    pub rivals_aim: RivalsAimConfig,
    pub rivals_movement: RivalsMovementConfig,
    pub desync: DesyncConfig,
    pub fake_lag: FakeLagConfig,
    pub cosmetics: CosmeticsConfig,
    pub blade_ball: BladeBallConfig,
    pub streamer: StreamerConfig,
    pub fps_unlocker: FpsUnlockerConfig,
    pub ninety_nine_days: NinetyNineDaysConfig,
    pub slayers2: Slayers2Config,
    pub blox_fruits: BloxFruitsConfig,
    pub freestyle_football: FreestyleFootballConfig,
    pub imposter: ImposterConfig,
    pub dandys_world: DandysWorldConfig,
    pub aegis: AegisConfig,
    pub prison_life: PrisonLifeConfig,
    pub tribes: TribesConfig,
    pub blitz: BlitzConfig,
    pub deadline: DeadlineConfig,
    pub operation_one: OperationOneConfig,
    pub counter_blox: CounterBloxConfig,
    pub aftermath: AftermathConfig,
    pub arsenal: ArsenalConfig,
    pub rapid_swing: RapidSwingConfig,
    pub rivals_rapid_fire: RivalsRapidFireConfig,
    pub rivals_skins: RivalsSkinsConfig,
    pub rivals_wraps: RivalsWrapsConfig,
    pub slime_game: SlimeGameConfig,
    pub slime_rapid_fire: SlimeRapidFireConfig,
    pub rob_it: RobItConfig,
    pub btools: BToolsConfig,
    pub radar: RadarConfig,
    pub range_extender: RangeExtenderConfig,
    pub sound_esp: SoundEspConfig,
    pub noise_esp: NoiseEspConfig,
    pub aim_state_filter: AimStateFilterConfig,
    pub hit_feedback: HitFeedbackConfig,
    pub projectile_esp: ProjectileEspConfig,
    pub prompt_esp: PromptEspConfig,
    pub geometry_dash: GeometryDashConfig,
    pub boxing_beta: BoxingBetaConfig,
    pub wall_bang: WallBangConfig,
    pub magic_bullet: MagicBulletConfig,
    pub phantom_forces: PhantomForcesConfig,
}

// ========================================================================
// RIVALS-SPECIFIC CONFIGS
// ========================================================================

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RivalsNoRecoilConfig {
    // Toggle only - zeroes vertical/horizontal recoil via plr_recoil
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RivalsNoSpreadConfig {
    // Toggle only - zeroes barrel deviation via no_barrel_deviation
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RivalsHitregConfig {
    // Undefined in strings - placeholder
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RivalsUtilitiesConfig {
    pub tripmine_esp: bool,
    pub ammo_esp: bool,
}

impl Default for RivalsUtilitiesConfig {
    fn default() -> Self {
        Self { tripmine_esp: false, ammo_esp: false }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RivalsAimConfig {
    pub enabled: bool,
    pub aim_key: KeyBind,
    pub prediction: bool,
    pub smoothing: f32,
    pub fov: f32,
    pub target_lock: bool,
    pub lead_time: f32,
    pub target_bone: TargetBone,
    pub wall_check: bool,
    pub team_check: bool,
    pub visible_only: bool,
    pub always: bool,
}

impl Default for RivalsAimConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            aim_key: KeyBind::default(),
            prediction: true,
            smoothing: 0.5,
            fov: 100.0,
            target_lock: false,
            lead_time: 0.0,
            target_bone: TargetBone::Nearest,
            wall_check: true,
            team_check: true,
            visible_only: false,
            always: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RivalsMovementConfig {
    pub fast_dash: bool,
    pub long_dash: bool,
    pub fast_walk: bool,
}

impl Default for RivalsMovementConfig {
    fn default() -> Self {
        Self { fast_dash: false, long_dash: false, fast_walk: false }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RivalsRapidFireConfig {
    pub enabled: bool,
    pub fire_rate_scale: f32,        // 0.02s floor (50 RPS max)
    pub no_cooldown: bool,
    pub auto_reload: bool,
    pub fast_ads: bool,
    pub infinite_ammo: bool,
    pub no_flash: bool,
    pub no_suppression: bool,
    pub grenade_throw_strength: f32,
    pub infinite_stamina: bool,
    pub speed_boost: f32,
    pub jump_boost: f32,
    pub tracer_size: f32,
    pub shotgun_pellets: bool,
    pub exact_ammo_count: bool,
    pub steady_aim: bool,
    pub no_barrel_deviation: bool,
}

impl Default for RivalsRapidFireConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            fire_rate_scale: 1.0,
            no_cooldown: false,
            auto_reload: false,
            fast_ads: false,
            infinite_ammo: false,
            no_flash: false,
            no_suppression: false,
            grenade_throw_strength: 1.0,
            infinite_stamina: false,
            speed_boost: 1.0,
            jump_boost: 1.0,
            tracer_size: 1.0,
            shotgun_pellets: false,
            exact_ammo_count: false,
            steady_aim: false,
            no_barrel_deviation: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RivalsSkinsConfig {
    pub enabled: bool,
    pub mode: SkinMode,
    pub auto_apply: bool,
    pub journal_logging: bool,
}

impl Default for RivalsSkinsConfig {
    fn default() -> Self {
        Self { enabled: false, mode: SkinMode::Full, auto_apply: false, journal_logging: true }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SkinMode {
    Full,       // Model, icon, and animations change
    IconOnly,   // Only menus change
    Fx,         // Adds sounds or tracers
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RivalsWrapsConfig {
    pub enabled: bool,
    pub equip_any_owned: bool,
    pub random_wrap_fix: bool,
    pub require_fixed_wrap: bool,
}

impl Default for RivalsWrapsConfig {
    fn default() -> Self {
        Self { enabled: false, equip_any_owned: false, random_wrap_fix: false, require_fixed_wrap: true }
    }
}

// ========================================================================
// SHARED CONFIGS
// ========================================================================

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GeneralConfig {
    pub menu_key: KeyBind,
    pub language: String,
    pub auto_save: bool,
    pub check_updates: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VisualsConfig {
    pub box_esp: BoxEspConfig,
    pub name_tags: NameTagsConfig,
    pub tracers: TracersConfig,
    pub health_bars: HealthBarsConfig,
    pub armour_bars: ArmourBarsConfig,
    pub chams: ChamsConfig,
    pub mesh_chams: MeshChamsConfig,
    pub native_chams: NativeChamsConfig,
    pub distance_colors: DistanceColorsConfig,
    pub target_highlight: TargetHighlightConfig,
    pub team_check: bool,
    pub hide_dead: bool,
    pub show_bots: bool,
    pub zombies_mode: bool,
    pub scope_line: ScopeLineConfig,
    pub free_camera: bool,
    pub mesh_cams: bool,
    pub mem_cams: bool,
    pub korblox: bool,
    pub headless: bool,
    pub hide_face: bool,
}

impl Default for VisualsConfig {
    fn default() -> Self {
        Self {
            box_esp: BoxEspConfig::default(),
            name_tags: NameTagsConfig::default(),
            tracers: TracersConfig::default(),
            health_bars: HealthBarsConfig::default(),
            armour_bars: ArmourBarsConfig::default(),
            chams: ChamsConfig::default(),
            mesh_chams: MeshChamsConfig::default(),
            native_chams: NativeChamsConfig::default(),
            distance_colors: DistanceColorsConfig::default(),
            target_highlight: TargetHighlightConfig::default(),
            team_check: true,
            hide_dead: true,
            show_bots: false,
            zombies_mode: false,
            scope_line: ScopeLineConfig::default(),
            free_camera: false,
            mesh_cams: false,
            mem_cams: false,
            korblox: false,
            headless: false,
            hide_face: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoxEspConfig {
    pub enabled: bool,
    pub style: BoxStyle,
    pub fill: bool,
    pub fill_opacity: f32,
    pub fill_color: Color,
    pub outline_color: Color,
    pub team_color: Color,
    pub enemy_color: Color,
    pub filters: BoxFilters,
}

impl Default for BoxEspConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            style: BoxStyle::Corner,
            fill: false,
            fill_opacity: 0.3,
            fill_color: Color::white(),
            outline_color: Color::white(),
            team_color: Color::blue(),
            enemy_color: Color::red(),
            filters: BoxFilters::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum BoxStyle { Corner, Filled, Outline }

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BoxFilters {
    pub hide_dead: bool,
    pub hide_transparent: bool,
    pub zombies_mode: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NameTagsConfig {
    pub enabled: bool,
    pub show_distance: bool,
    pub show_health: bool,
    pub color: Color,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TracersConfig {
    pub enabled: bool,
    pub origin: TracerOrigin,
    pub color: Color,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TracerOrigin { Crosshair, Viewport, Mouse }

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HealthBarsConfig {
    pub enabled: bool,
    pub style: HealthBarStyle,
    pub color_low: Color,
    pub color_high: Color,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum HealthBarStyle { Horizontal, Vertical, Text }

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ArmourBarsConfig {
    pub enabled: bool,
    pub color: Color,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChamsConfig {
    pub enabled: bool,
    pub mode: ChamsMode,
    pub color: Color,
    pub wireframe: bool,
}

impl Default for ChamsConfig {
    fn default() -> Self {
        Self { enabled: false, mode: ChamsMode::Flat, color: Color::white(), wireframe: false }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ChamsMode { Flat, Textured, Wireframe }

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MeshChamsConfig {
    pub enabled: bool,
    pub color: Color,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NativeChamsConfig {
    pub enabled: bool,
    pub mode: u8,                    // 0-21, 99
    pub intensity: f32,              // 0.0-1.0
    pub roughness: f32,              // 0.0-1.0
    pub metallic: f32,               // 0.0-1.0
    pub wall_check: bool,
    pub wall_color: Color,
    pub wall_tolerance: f32,
    pub live_style: u8,
    pub anim_speed: f32,
    pub brightness: f32,
    pub bloom_glow: f32,
    pub secondary_color: Color,
    pub gpu_render: bool,
    pub per_part_wall_check: bool,
}

impl Default for NativeChamsConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            mode: 0,
            intensity: 0.5,
            roughness: 0.5,
            metallic: 0.0,
            wall_check: true,
            wall_color: Color::white(),
            wall_tolerance: 0.1,
            live_style: 0,
            anim_speed: 1.0,
            brightness: 1.0,
            bloom_glow: 0.0,
            secondary_color: Color::white(),
            gpu_render: true,
            per_part_wall_check: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DistanceColorsConfig {
    pub enabled: bool,
    pub near_color: Color,
    pub far_color: Color,
    pub max_distance: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TargetHighlightConfig {
    pub enabled: bool,
    pub color: Color,
    pub outline: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ScopeLineConfig {
    pub enabled: bool,
    pub color: Color,
    pub thickness: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AimbotConfig {
    pub enabled: bool,
    pub aim_key: KeyBind,
    pub prediction: bool,
    pub smoothing: f32,
    pub fov: f32,
    pub target_lock: bool,
    pub lead_time: f32,
    pub target_bone: TargetBone,
    pub wall_check: bool,
    pub team_check: bool,
    pub visible_only: bool,
    pub always: bool,
    pub silent_aim: SilentAimMode,
}

impl Default for AimbotConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            aim_key: KeyBind::default(),
            prediction: true,
            smoothing: 0.5,
            fov: 100.0,
            target_lock: false,
            lead_time: 0.0,
            target_bone: TargetBone::Nearest,
            wall_check: true,
            team_check: true,
            visible_only: false,
            always: false,
            silent_aim: SilentAimMode::Off,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SilentAimMode { Off, Mouse, Camera, Viewport, MagicBullet }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TargetBone { Head, Torso, Nearest }

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TriggerbotConfig {
    pub enabled: bool,
    pub key: KeyBind,
    pub wall_check: bool,
    pub delay_ms: u32,
    pub max_distance: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CameraAimConfig {
    pub enabled: bool,
    pub key: KeyBind,
    pub smoothing: f32,
    pub fov: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SilentAimConfig {
    pub enabled: bool,
    pub mode: SilentAimMode,
    pub fov: f32,
    pub skip_grenades: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ViewportAimConfig {
    pub enabled: bool,
    pub smoothing: f32,
    pub fov: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MouseAimConfig {
    pub enabled: bool,
    pub smoothing: f32,
    pub fov: f32,
    pub sticky_factor: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MovementConfig {
    pub fly: FlyConfig,
    pub noclip: NoclipConfig,
    pub bhop: BhopConfig,
    pub spiderman: SpidermanConfig,
    pub auto_jump: AutoJumpConfig,
    pub hip_height: HipHeightConfig,
    pub gravity: GravityConfig,
    pub no_fall_damage: bool,
    pub click_teleport: ClickTeleportConfig,
    pub waypoints: WaypointsConfig,
    pub void_hide: VoidHideConfig,
    pub spinbot: SpinbotConfig,
    pub orbit: OrbitConfig,
    pub anti_sit: bool,
    pub desync: DesyncConfig,
    pub fake_lag: FakeLagConfig,
}

impl Default for MovementConfig {
    fn default() -> Self {
        Self {
            fly: FlyConfig::default(),
            noclip: NoclipConfig::default(),
            bhop: BhopConfig::default(),
            spiderman: SpidermanConfig::default(),
            auto_jump: AutoJumpConfig::default(),
            hip_height: HipHeightConfig::default(),
            gravity: GravityConfig::default(),
            no_fall_damage: false,
            click_teleport: ClickTeleportConfig::default(),
            waypoints: WaypointsConfig::default(),
            void_hide: VoidHideConfig::default(),
            spinbot: SpinbotConfig::default(),
            orbit: OrbitConfig::default(),
            anti_sit: false,
            desync: DesyncConfig::default(),
            fake_lag: FakeLagConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlyConfig {
    pub enabled: bool,
    pub speed: f32,
    pub vehicle_fly: bool,
    pub vehicle_speed: f32,
    pub vehicle_boost_speed: f32,
    pub vehicle_jump: bool,
    pub ascend_key: KeyBind,
    pub descend_key: KeyBind,
}

impl Default for FlyConfig {
    fn default() -> Self {
        Self { enabled: false, speed: 50.0, vehicle_fly: false, vehicle_speed: 100.0, vehicle_boost_speed: 200.0, vehicle_jump: false, ascend_key: KeyBind::from_key("Space"), descend_key: KeyBind::from_key("Ctrl") }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NoclipConfig {
    pub enabled: bool,
    pub hip_height: f32,
    pub no_fall_damage: bool,
    pub brake_before_landing: bool,
    pub float_down: bool,
    pub float_speed: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BhopConfig {
    pub enabled: bool,
    pub speed_multiplier: f32,
    pub mode: BhopMode,
    pub max_speed: f32,
}

impl Default for BhopConfig {
    fn default() -> Self {
        Self { enabled: false, speed_multiplier: 1.5, mode: BhopMode::Movement, max_speed: 100.0 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum BhopMode { Movement, Camera, Character }

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SpidermanConfig {
    pub enabled: bool,
    pub climb_speed: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AutoJumpConfig {
    pub enabled: bool,
    pub infinite: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HipHeightConfig {
    pub enabled: bool,
    pub height: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GravityConfig {
    pub enabled: bool,
    pub multiplier: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ClickTeleportConfig {
    pub enabled: bool,
    pub key: KeyBind,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WaypointsConfig {
    pub enabled: bool,
    pub save_key: KeyBind,
    pub tp_key: KeyBind,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VoidHideConfig {
    pub enabled: bool,
    pub key: KeyBind,
    pub offset_x: f32,
    pub offset_y: f32,
    pub offset_z: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpinbotConfig {
    pub enabled: bool,
    pub mode: SpinbotMode,
    pub radius: f32,
    pub height: f32,
    pub wave_height: f32,
    pub spin_speed: f32,
    pub clockwise: bool,
    pub return_when_off: bool,
}

impl Default for SpinbotConfig {
    fn default() -> Self {
        Self { enabled: false, mode: SpinbotMode::VerticalLoop, radius: 10.0, height: 5.0, wave_height: 3.0, spin_speed: 1.0, clockwise: true, return_when_off: true }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SpinbotMode { VerticalLoop, Circle, FigureEight, FlatCircle }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrbitConfig {
    pub enabled: bool,
    pub target: OrbitTarget,
    pub radius: f32,
    pub height: f32,
    pub speed: f32,
    pub mode: OrbitMode,
    pub bob_amplitude: f32,
}

impl Default for OrbitConfig {
    fn default() -> Self {
        Self { enabled: false, target: OrbitTarget::NearestEnemy, radius: 15.0, height: 0.0, speed: 1.0, mode: OrbitMode::Clockwise, bob_amplitude: 0.5 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum OrbitTarget { NearestEnemy, Waypoint, Cursor }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum OrbitMode { Clockwise, CounterClockwise, FigureEight }

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DesyncConfig {
    pub enabled: bool,
    pub key: KeyBind,
    pub mode: DesyncMode,
    pub timer_seconds: f32,
    pub ghost_marker: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DesyncMode { Hold, Toggle, Timer }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FakeLagConfig {
    pub enabled: bool,
    pub choke_ms: u32,
    pub recover_ms: u32,
    pub use_wfp: bool,
}

impl Default for FakeLagConfig {
    fn default() -> Self {
        Self { enabled: false, choke_ms: 100, recover_ms: 50, use_wfp: true }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorldConfig {
    pub anti_fog: bool,
    pub fog_start: f32,
    pub fog_end: f32,
    pub brightness_enabled: bool,
    pub brightness_value: f32,
    pub anti_flash: bool,
    pub max_brightness: f32,
    pub fullbright: bool,
    pub force_lighting: bool,
    pub ambient_color: Color,
    pub outdoor_ambient_color: Color,
    pub clock_time: f32,
    pub no_shadows: bool,
    pub terrain_enabled: bool,
    pub grass_length: f32,
    pub water_transparency: f32,
    pub water_color: Color,
    pub atmosphere_enabled: bool,
    pub atmosphere_density: f32,
    pub atmosphere_haze: f32,
    pub atmosphere_glare: f32,
    pub atmosphere_offset: f32,
    pub atmosphere_color: Color,
    pub bloom_enabled: bool,
    pub bloom_intensity: f32,
    pub bloom_size: f32,
    pub bloom_threshold: f32,
    pub dof_enabled: bool,
    pub dof_far_intensity: f32,
    pub dof_focus_distance: f32,
    pub dof_near_intensity: f32,
    pub sunrays_enabled: bool,
    pub sunrays_intensity: f32,
    pub sunrays_spread: f32,
    pub sky_enabled: bool,
    pub sky_faces: bool,
    pub sky_preset: String,
    pub sun_size: f32,
    pub moon_size: f32,
    pub star_count: u32,
    pub sky_spin: f32,
    pub kill_post_fx: bool,
    pub particle_nuker: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CameraConfig {
    pub fov_override: bool,
    pub fov_value: f32,
    pub zoom_override: bool,
    pub zoom_value: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InterfaceConfig {
    pub theme: String,
    pub streamer_mode: bool,
    pub player_list: bool,
    pub hotkey_panel: bool,
    pub toasts: bool,
    pub game_hud: bool,
    pub scoreboard: bool,
    pub snap_positions: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PerformanceConfig {
    pub esp_thread: bool,
    pub render_optimization: bool,
    pub max_fps: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HotkeyBindings {
    pub slots: Vec<HotkeySlot>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotkeySlot {
    pub feature: String,
    pub key: KeyBind,
    pub mode: KeyBindMode,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum KeyBindMode { Toggle, Hold }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct KeyBind {
    pub key: String,
    pub modifiers: Vec<String>,
}

impl KeyBind {
    pub fn from_key(key: &str) -> Self {
        Self { key: key.to_string(), modifiers: vec![] }
    }

    pub fn default() -> Self {
        Self { key: "None".to_string(), modifiers: vec![] }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AutoclickerConfig {
    pub enabled: bool,
    pub cps: f32,
    pub sequence: Vec<ClickAction>,
    pub recording: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClickAction {
    pub button: MouseButton,
    pub delay_ms: u32,
    pub position: Option<(i32, i32)>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MouseButton { Left, Right, Middle, X1, X2 }

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HitboxConfig {
    pub enabled: bool,
    pub expand_enabled: bool,
    pub expand_radius: f32,
    pub show_visual: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AntiAfkConfig {
    pub enabled: bool,
    pub interval_seconds: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VcBypassConfig {
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CosmeticsConfig {
    pub animation_override: bool,
    pub emote_override: bool,
    pub nexus_cape: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BladeBallConfig {
    pub auto_parry: bool,
    pub auto_ability: bool,
    pub spam_click: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StreamerConfig {
    pub enabled: bool,
    pub hide_visuals: bool,
    pub hide_menu: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FpsUnlockerConfig {
    pub enabled: bool,
    pub target_fps: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NinetyNineDaysConfig {
    pub show_animals: bool,
    pub show_hostile_npcs: bool,
    pub show_friendly_npcs: bool,
    pub show_resources: bool,
    pub show_crafting: bool,
    pub show_chests: bool,
    pub show_quests: bool,
    pub show_entity_names: bool,
    pub survival_hud: bool,
    pub kids_tracker: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Slayers2Config {
    pub auto_block: bool,
    pub auto_dodge: bool,
    pub auto_power_punch: bool,
    pub rapid_punch: bool,
    pub combat_speed: f32,
    pub quicker_dodges: bool,
    pub stamina_reserve: f32,
    pub reaction_delay: f32,
    pub counter_punches: bool,
    pub punch_interval: f32,
    pub counter_delay: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BloxFruitsConfig {
    pub infinite_energy: bool,
    pub observation_haki: bool,
    pub weapon_mods: bool,
    pub aim_assist: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FreestyleFootballConfig {
    pub ball_reach: f32,
    pub stamina: f32,
    pub ball_marker: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ImposterConfig {
    pub body_esp: bool,
    pub decoy_esp: bool,
    pub crew_count: bool,
    pub imposter_count: bool,
    pub tasks: bool,
    pub sabotage_hud: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DandysWorldConfig {
    pub monster_esp: bool,
    pub generator_esp: bool,
    pub ally_esp: bool,
    pub auto_skillcheck: bool,
    pub fast_decode: bool,
    pub decode_mult: f32,
    pub low_detection: bool,
    pub stealth_mult: f32,
    pub run_speed: f32,
    pub run_speed_mult: f32,
    pub flags_only: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AegisConfig {
    pub bomb_esp: bool,
    pub dropped_items: bool,
    pub bullet_lead: bool,
    pub skip_protected: bool,
    pub live_poser: bool,
    pub rapid_fire: bool,
    pub fire_rate_mult: f32,
    pub no_recoil: bool,
    pub full_auto: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PrisonLifeConfig {
    pub gun_mods: GunModsConfig,
    pub doors_cells: bool,
    pub killfeed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GunModsConfig {
    pub auto_fire: bool,
    pub spread: f32,
    pub radius: f32,
    pub projectile_count: u32,
    pub range: f32,
    pub tool_type: String,
    pub max_ammo: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TribesConfig {
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BlitzConfig {
    pub hit_reveal: bool,
    pub weapon_mods: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DeadlineConfig {
    pub no_barrel_deviation: bool,
    pub steady_aim: bool,
    pub infinite_stamina: bool,
    pub speed_boost: f32,
    pub jump_boost: f32,
    pub grenade_throw_boost: f32,
    pub no_suppression: bool,
    pub exact_ammo: bool,
    pub no_flash: bool,
    pub rapid_fire_scale: f32,
    pub tracer_size: f32,
    pub clear_smoke: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OperationOneConfig {
    pub weapon_mods: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CounterBloxConfig {
    pub fast_equip: bool,
    pub reload_scale: f32,
    pub anti_aim_punch: bool,
    pub bomb_hud: bool,
    pub anti_smoke: bool,
    pub weapon_esp: bool,
    pub no_scope_blur: bool,
    pub hostage_esp: bool,
    pub skin_changer: SkinChangerConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SkinChangerConfig {
    pub enabled: bool,
    pub skins_ct: bool,
    pub skins_t: bool,
    pub skins_knife: bool,
    pub pools_ct: bool,
    pub pools_t: bool,
    pub pools_knife: bool,
    pub skin_shuffle: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AftermathConfig {
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ArsenalConfig {
    pub infinite_ammo: bool,
    pub fast_fire_rate: bool,
    pub all_auto: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RapidSwingConfig {
    pub enabled: bool,
    pub speed_multiplier: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SlimeGameConfig {
    pub gate_bypass: bool,
    pub rapid_fire: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SlimeRapidFireConfig {
    pub enabled: bool,
    pub fire_rate_scale: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RobItConfig {
    pub document_esp: bool,
    pub cash_esp: bool,
    pub valuable_esp: bool,
    pub key_item_esp: bool,
    pub misc_esp: bool,
    pub max_distance: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BToolsConfig {
    pub enabled: bool,
    pub watch_map_parts: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RadarConfig {
    pub enabled: bool,
    pub radius_px: f32,
    pub range_studs: f32,
    pub rotation_locked: bool,
    pub show_teammates: bool,
    pub show_bots: bool,
    pub show_names: bool,
    pub show_height: bool,
    pub show_rings: bool,
    pub show_walls: bool,
    pub dot_size: f32,
    pub bg_opacity: f32,
    pub pos_x: f32,
    pub pos_y: f32,
    pub enemy_color: Color,
    pub team_color: Color,
    pub self_color: Color,
    pub wall_color: Color,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RangeExtenderConfig {
    pub interaction_range: f32,
    pub attack_range: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SoundEspConfig {
    pub enabled: bool,
    pub footsteps: bool,
    pub gunshots: bool,
    pub abilities: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NoiseEspConfig {
    pub enabled: bool,
    pub sensitivity: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AimStateFilterConfig {
    pub enabled: bool,
    pub filter_reloading: bool,
    pub filter_vaulting: bool,
    pub filter_stunned: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HitFeedbackConfig {
    pub enabled: bool,
    pub visual: bool,
    pub audio: bool,
    pub damage_numbers: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectileEspConfig {
    pub enabled: bool,
    pub grenades: bool,
    pub gadgets: bool,
    pub bomb_defuser: bool,
    pub friendly_gadgets: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PromptEspConfig {
    pub enabled: bool,
    pub through_walls: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GeometryDashConfig {
    pub auto_play: bool,
    pub noclip: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BoxingBetaConfig {
    pub stamina: bool,
    pub ultimate: bool,
    pub power_punch: bool,
    pub rapid_punch: bool,
    pub reactions: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WallBangConfig {
    pub enabled: bool,
    pub ray_start_studs: f32,
    pub reference_camera_fallback: bool,
    pub diagnostic_log: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MagicBulletConfig {
    pub enabled: bool,
    pub mode: MagicBulletMode,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MagicBulletMode { Standard, Aegis }

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PhantomForcesConfig {
    pub silent_aim: bool,
    pub wallbang: bool,
    pub weapon_mods: bool,
    pub aim_assist: bool,
    pub triggerbot: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, Copy, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub fn white() -> Self { Self { r: 1.0, g: 1.0, b: 1.0, a: 1.0 } }
    pub fn red() -> Self { Self { r: 1.0, g: 0.0, b: 0.0, a: 1.0 } }
    pub fn green() -> Self { Self { r: 0.0, g: 1.0, b: 0.0, a: 1.0 } }
    pub fn blue() -> Self { Self { r: 0.0, g: 0.0, b: 1.0, a: 1.0 } }
    pub fn yellow() -> Self { Self { r: 1.0, g: 1.0, b: 0.0, a: 1.0 } }
    pub fn cyan() -> Self { Self { r: 0.0, g: 1.0, b: 1.0, a: 1.0 } }
    pub fn magenta() -> Self { Self { r: 1.0, g: 0.0, b: 1.0, a: 1.0 } }
    pub fn black() -> Self { Self { r: 0.0, g: 0.0, b: 0.0, a: 1.0 } }
    pub fn transparent() -> Self { Self { r: 0.0, g: 0.0, b: 0.0, a: 0.0 } }
}