// Game Modules Registry - Reconstructed from binary analysis


pub mod rivals_rapid_fire;
pub mod rivals_no_recoil;
pub mod rivals_no_spread;
pub mod rivals_weapon_mods;
pub mod rivals_ammo_esp;
pub mod rivals_skin_changer;
pub mod rivals_wrap_changer;
pub mod rivals_skin_model;
pub mod rivals_skin_journal;
pub mod rivals_skin_record;
pub mod rivals_recoil_probe;
pub mod rivals_spread_probe;
pub mod rivals_projectile_probe;
pub mod rivals_utilities;

// Other game modules (stubs)
pub mod phantom_forces;
pub mod aegis_bones;
pub mod aegis_gun_mods;
pub mod aegis_held;
pub mod aegis_probe;
pub mod aegis_records;
pub mod aegis_life;
pub mod aegis_magic_bullet;
pub mod blade_ball;
pub mod blox_fruits_energy;
pub mod blox_fruits_observation;
pub mod blox_fruits_probe;
pub mod blox_fruits_weapon_mods;
pub mod blox_fruits_aim_assist;
pub mod counter_blox;
pub mod deadline_mods;
pub mod deadline_probe;
pub mod ninety_nine_days;
pub mod slayers2_stats;
pub mod slayers2_combat;
pub mod slayers2_probe;
pub mod arsenal;
pub mod prison_life_items;
pub mod prison_life_guns;
pub mod prison_life_player;
pub mod prison_life_world;
pub mod tribes;
pub mod tribes_probe;
pub mod blitz_hit_reveal;
pub mod blitz_probe;
pub mod blitz_weapon_mods;
pub mod boxing_combat;
pub mod boxing_fight;
pub mod boxing_probe;
pub mod dandys_world_esp;
pub mod dandys_world_stats;
pub mod imp_world;
pub mod imp_probe;
pub mod operation_one_mods;
pub mod aftermath;
pub mod freestyle_football;
pub mod rob_it;
pub mod slime_gate_bypass;
pub mod slime_rapid_fire;
pub mod geometry_dash;
pub mod cb_extras;
pub mod cb_skins;
pub mod cb_weapon_mods;
pub mod cb_world;

use crate::config::Config;
use crate::sdk::SdkContext;
use std::sync::Arc;

/// Game module trait for unified management
pub trait GameModule: Send + Sync {
    fn name(&self) -> &'static str;
    fn enable(&mut self) -> anyhow::Result<()>;
    fn disable(&mut self) -> anyhow::Result<()>;
    fn is_running(&self) -> bool;
    fn update(&mut self) -> anyhow::Result<()>;
    fn render_ui(&mut self, ui: &mut egui::Ui);
}

/// Registry of all game modules
pub struct GameModuleRegistry {
    modules: Vec<Box<dyn GameModule>>,
}

impl GameModuleRegistry {
    pub fn new(config: &Config, sdk: Arc<SdkContext>) -> Self {
        let mut modules: Vec<Box<dyn GameModule>> = Vec::new();

        // Rivals modules (primary)
        modules.push(Box::new(rivals_rapid_fire::RivalsRapidFire::new(
            config.rivals_rapid_fire.clone(),
            sdk.process.clone(),
            sdk.offsets.clone(),
        )));
        modules.push(Box::new(rivals_no_recoil::RivalsNoRecoil::new(
            config.rivals_no_recoil.clone(),
            sdk.process.clone(),
            sdk.offsets.clone(),
        )));
        modules.push(Box::new(rivals_no_spread::RivalsNoSpread::new(
            config.rivals_no_spread.clone(),
            sdk.process.clone(),
            sdk.offsets.clone(),
        )));
        modules.push(Box::new(rivals_weapon_mods::RivalsWeaponMods::new(
            config.rivals_movement.clone(),
            sdk.process.clone(),
            sdk.offsets.clone(),
        )));
        modules.push(Box::new(rivals_ammo_esp::RivalsAmmoEsp::new(
            config.rivals_utilities.clone(),
            sdk.process.clone(),
            sdk.offsets.clone(),
        )));
        modules.push(Box::new(rivals_skin_changer::RivalsSkinChanger::new(
            config.rivals_skins.clone(),
            sdk.process.clone(),
            sdk.offsets.clone(),
        )));
        modules.push(Box::new(rivals_wrap_changer::RivalsWrapChanger::new(
            config.rivals_wraps.clone(),
            sdk.process.clone(),
            sdk.offsets.clone(),
        )));
        modules.push(Box::new(rivals_skin_model::RivalsSkinModel::new(
            sdk.process.clone(),
            sdk.offsets.clone(),
        )));
        modules.push(Box::new(rivals_skin_journal::RivalsSkinJournal::new()));
        modules.push(Box::new(rivals_skin_record::RivalsSkinRecord::new()));
        modules.push(Box::new(rivals_recoil_probe::RivalsRecoilProbe::new(
            sdk.process.clone(),
            sdk.offsets.clone(),
        )));
        modules.push(Box::new(rivals_spread_probe::RivalsSpreadProbe::new(
            sdk.process.clone(),
            sdk.offsets.clone(),
        )));
        modules.push(Box::new(rivals_projectile_probe::RivalsProjectileProbe::new(
            sdk.process.clone(),
            sdk.offsets.clone(),
        )));
        modules.push(Box::new(rivals_utilities::RivalsUtilities::new(
            config.rivals_utilities.clone(),
            sdk.process.clone(),
            sdk.offsets.clone(),
        )));

        // Other game modules would be added here
        // modules.push(Box::new(phantom_forces::PhantomForces::new(...)));
        // etc.

        Self { modules }
    }

    pub fn enable_all(&mut self) -> anyhow::Result<()> {
        for module in &mut self.modules {
            module.enable()?;
        }
        Ok(())
    }

    pub fn disable_all(&mut self) -> anyhow::Result<()> {
        for module in &mut self.modules {
            module.disable()?;
        }
        Ok(())
    }

    pub fn update_all(&mut self) -> anyhow::Result<()> {
        for module in &mut self.modules {
            module.update()?;
        }
        Ok(())
    }

    pub fn render_all(&mut self, ui: &mut egui::Ui) {
        for module in &mut self.modules {
            if module.is_running() {
                ui.collapsing(module.name(), |ui| {
                    module.render_ui(ui);
                });
            }
        }
    }

    pub fn get_module(&mut self, name: &str) -> Option<&mut dyn GameModule> {
        self.modules.iter_mut().find(|m| m.name() == name).map(|m| m.as_mut())
    }
}

// Stub implementations for other games
macro_rules! stub_game_module {
    ($name:ident, $display:expr) => {
        pub mod $name {
            use super::*;
            use anyhow::Result;

            pub struct $name;

            impl $name {
                pub fn new() -> Self { Self }
            }

            impl GameModule for $name {
                fn name(&self) -> &'static str { $display }
                fn enable(&mut self) -> Result<()> { Ok(()) }
                fn disable(&mut self) -> Result<()> { Ok(()) }
                fn is_running(&self) -> bool { false }
                fn update(&mut self) -> Result<()> { Ok(()) }
                fn render_ui(&mut self, ui: &mut egui::Ui) {
                    ui.label(format!("{} - Not implemented", $display));
                }
            }
        }
    };
}

stub_game_module!(phantom_forces, "Phantom Forces");
stub_game_module!(aegis_bones, "AEGIS Bones");
stub_game_module!(aegis_gun_mods, "AEGIS Gun Mods");
stub_game_module!(aegis_held, "AEGIS Held");
stub_game_module!(aegis_probe, "AEGIS Probe");
stub_game_module!(aegis_records, "AEGIS Records");
stub_game_module!(aegis_life, "AEGIS Life");
stub_game_module!(aegis_magic_bullet, "AEGIS Magic Bullet");
stub_game_module!(blade_ball, "Blade Ball");
stub_game_module!(blox_fruits_energy, "Blox Fruits Energy");
stub_game_module!(blox_fruits_observation, "Blox Fruits Observation");
stub_game_module!(blox_fruits_probe, "Blox Fruits Probe");
stub_game_module!(blox_fruits_weapon_mods, "Blox Fruits Weapon Mods");
stub_game_module!(blox_fruits_aim_assist, "Blox Fruits Aim Assist");
stub_game_module!(counter_blox, "Counter Blox");
stub_game_module!(deadline_mods, "Deadline Mods");
stub_game_module!(deadline_probe, "Deadline Probe");
stub_game_module!(ninety_nine_days, "99 Nights");
stub_game_module!(slayers2_stats, "Slayers 2 Stats");
stub_game_module!(slayers2_combat, "Slayers 2 Combat");
stub_game_module!(slayers2_probe, "Slayers 2 Probe");
stub_game_module!(arsenal, "Arsenal");
stub_game_module!(prison_life_items, "Prison Life Items");
stub_game_module!(prison_life_guns, "Prison Life Guns");
stub_game_module!(prison_life_player, "Prison Life Player");
stub_game_module!(prison_life_world, "Prison Life World");
stub_game_module!(tribes, "Tribes");
stub_game_module!(tribes_probe, "Tribes Probe");
stub_game_module!(blitz_hit_reveal, "Blitz Hit Reveal");
stub_game_module!(blitz_probe, "Blitz Probe");
stub_game_module!(blitz_weapon_mods, "Blitz Weapon Mods");
stub_game_module!(boxing_combat, "Boxing Combat");
stub_game_module!(boxing_fight, "Boxing Fight");
stub_game_module!(boxing_probe, "Boxing Probe");
stub_game_module!(dandys_world_esp, "Dandy's World ESP");
stub_game_module!(dandys_world_stats, "Dandy's World Stats");
stub_game_module!(imp_world, "Imposter World");
stub_game_module!(imp_probe, "Imposter Probe");
stub_game_module!(operation_one_mods, "Operation One Mods");
stub_game_module!(aftermath, "Aftermath");
stub_game_module!(freestyle_football, "Freestyle Football");
stub_game_module!(rob_it, "Rob It");
stub_game_module!(slime_gate_bypass, "Slime Gate Bypass");
stub_game_module!(slime_rapid_fire, "Slime Rapid Fire");
stub_game_module!(geometry_dash, "Geometry Dash");
stub_game_module!(cb_extras, "CB Extras");
stub_game_module!(cb_skins, "CB Skins");
stub_game_module!(cb_weapon_mods, "CB Weapon Mods");
stub_game_module!(cb_world, "CB World");