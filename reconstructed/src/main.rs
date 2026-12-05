// Nexus Cheat - Reconstructed Main Entry Point


mod config;
mod sdk;
mod features;
mod render;
mod utils;

use config::Config;
use features::games::GameModuleRegistry;
use sdk::SdkContext;
use anyhow::Result;
use std::sync::Arc;
use std::time::Duration;

fn main() -> Result<()> {
    // Initialize logging
    env_logger::init();
    log::info!("Nexus Cheat starting...");

    // Load configuration
    let config = Config::load()?;
    log::info!("Config loaded: version {}", config.config_version);

    // Initialize SDK context (attaches to Roblox process)
    let sdk = Arc::new(SdkContext::new("RobloxPlayerBeta.exe")?);
    log::info!("Attached to Roblox (PID: {})", sdk.process.process_id);

    // Initialize game modules
    let mut game_registry = GameModuleRegistry::new(&config, sdk.clone());

    // Initialize render system
    let mut render = render::RenderSystem::new(&config)?;

    // Main loop
    let mut running = true;
    while running {
        // Handle input/events
        running = render.handle_events();

        // Update SDK cache
        sdk.cache.update()?;

        // Update game modules
        game_registry.update_all()?;

        // Render UI
        render.begin_frame();
        render.render_main_menu(&config, &mut game_registry);
        render.end_frame();

        // Frame timing
        std::thread::sleep(Duration::from_millis(16));
    }

    // Cleanup
    game_registry.disable_all()?;
    config.save()?;
    log::info!("Nexus Cheat shutdown complete");

    Ok(())
}

// Config persistence
impl Config {
    pub fn load() -> Result<Self> {
        let path = std::path::PathBuf::from("config.json");
        if path.exists() {
            let content = std::fs::read_to_string(&path)?;
            Ok(serde_json::from_str(&content)?)
        } else {
            Ok(Config::default())
        }
    }

    pub fn save(&self) -> Result<()> {
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write("config.json", content)?;
        Ok(())
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            config_version: 1,
            general: Default::default(),
            visuals: Default::default(),
            aimbot: Default::default(),
            triggerbot: Default::default(),
            camera_aim: Default::default(),
            silent_aim: Default::default(),
            viewport_aim: Default::default(),
            mouse_aim: Default::default(),
            movement: Default::default(),
            world: Default::default(),
            camera: Default::default(),
            interface: Default::default(),
            performance: Default::default(),
            hotkeys: Default::default(),
            hotkey_bindings: Default::default(),
            autoclicker: Default::default(),
            hitbox: Default::default(),
            anti_afk: Default::default(),
            vc_bypass: Default::default(),
            rivals_no_recoil: Default::default(),
            rivals_no_spread: Default::default(),
            rivals_hitreg: Default::default(),
            rivals_utilities: Default::default(),
            rivals_aim: Default::default(),
            rivals_movement: Default::default(),
            desync: Default::default(),
            fake_lag: Default::default(),
            cosmetics: Default::default(),
            blade_ball: Default::default(),
            streamer: Default::default(),
            fps_unlocker: Default::default(),
            ninety_nine_days: Default::default(),
            slayers2: Default::default(),
            blox_fruits: Default::default(),
            freestyle_football: Default::default(),
            imposter: Default::default(),
            dandys_world: Default::default(),
            aegis: Default::default(),
            prison_life: Default::default(),
            tribes: Default::default(),
            blitz: Default::default(),
            deadline: Default::default(),
            operation_one: Default::default(),
            counter_blox: Default::default(),
            aftermath: Default::default(),
            arsenal: Default::default(),
            rapid_swing: Default::default(),
            rivals_rapid_fire: Default::default(),
            rivals_skins: Default::default(),
            rivals_wraps: Default::default(),
            slime_game: Default::default(),
            slime_rapid_fire: Default::default(),
            rob_it: Default::default(),
            btools: Default::default(),
            radar: Default::default(),
            range_extender: Default::default(),
            sound_esp: Default::default(),
            noise_esp: Default::default(),
            aim_state_filter: Default::default(),
            hit_feedback: Default::default(),
            projectile_esp: Default::default(),
            prompt_esp: Default::default(),
            geometry_dash: Default::default(),
            boxing_beta: Default::default(),
            wall_bang: Default::default(),
            magic_bullet: Default::default(),
            phantom_forces: Default::default(),
        }
    }
}