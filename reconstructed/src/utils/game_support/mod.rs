// Game Support Utilities - Reconstructed from binary analysis


pub mod deadline;

use crate::sdk::{Instance, SdkContext};
use anyhow::Result;
use std::sync::Arc;

/// Game detection and support utilities
pub struct GameSupport {
    sdk: Arc<SdkContext>,
    current_game: Option<GameType>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GameType {
    Unknown,
    PhantomForces,
    Aegis,
    BladeBall,
    BloxFruits,
    CounterBlox,
    Deadline,
    NinetyNineNights,
    Slayers2,
    Arsenal,
    PrisonLife,
    Tribes,
    Blitz,
    BoxingBeta,
    DandysWorld,
    Imposter,
    OperationOne,
    Aftermath,
    FreestyleFootball,
    RobIt,
    SlimeGame,
    GeometryDash,
    Rivals,
}

impl GameSupport {
    pub fn new(sdk: Arc<SdkContext>) -> Self {
        Self {
            sdk,
            current_game: None,
        }
    }

    pub fn detect_game(&mut self) -> Result<GameType> {
        // Check for game-specific indicators in the DataModel
        let datamodel = self.sdk.cache.get_datamodel()?;

        // Check place name / game ID
        if let Ok(Some(place_name)) = self.get_place_name(&datamodel) {
            return Ok(self.match_game_name(&place_name));
        }

        // Check for specific services/folders
        if datamodel.find_child("RivalsAssets").is_ok() {
            return Ok(GameType::Rivals);
        }
        if datamodel.find_child("AEGIS").is_ok() {
            return Ok(GameType::Aegis);
        }
        if datamodel.find_child("BladeBall").is_ok() {
            return Ok(GameType::BladeBall);
        }
        if datamodel.find_child("BloxFruits").is_ok() {
            return Ok(GameType::BloxFruits);
        }

        Ok(GameType::Unknown)
    }

    fn get_place_name(&self, datamodel: &Instance) -> Result<Option<String>> {
        // Would read from DataModel.PlaceName or similar
        Ok(None)
    }

    fn match_game_name(&self, name: &str) -> GameType {
        let name = name.to_lowercase();
        if name.contains("phantom forces") { return GameType::PhantomForces; }
        if name.contains("aegis") { return GameType::Aegis; }
        if name.contains("blade ball") { return GameType::BladeBall; }
        if name.contains("blox fruits") { return GameType::BloxFruits; }
        if name.contains("counter blox") { return GameType::CounterBlox; }
        if name.contains("deadline") { return GameType::Deadline; }
        if name.contains("99 nights") { return GameType::NinetyNineNights; }
        if name.contains("slayers 2") { return GameType::Slayers2; }
        if name.contains("arsenal") { return GameType::Arsenal; }
        if name.contains("prison life") { return GameType::PrisonLife; }
        if name.contains("tribes") { return GameType::Tribes; }
        if name.contains("blitz") { return GameType::Blitz; }
        if name.contains("boxing") { return GameType::BoxingBeta; }
        if name.contains("dandy") { return GameType::DandysWorld; }
        if name.contains("imposter") || name.contains("among us") { return GameType::Imposter; }
        if name.contains("operation one") { return GameType::OperationOne; }
        if name.contains("aftermath") { return GameType::Aftermath; }
        if name.contains("freestyle football") { return GameType::FreestyleFootball; }
        if name.contains("rob it") { return GameType::RobIt; }
        if name.contains("slime") { return GameType::SlimeGame; }
        if name.contains("geometry dash") { return GameType::GeometryDash; }
        if name.contains("rivals") { return GameType::Rivals; }
        GameType::Unknown
    }

    pub fn current_game(&self) -> Option<GameType> {
        self.current_game
    }
}

/// Deadline-specific game support
pub mod deadline {
    use crate::sdk::{Instance, SdkContext};
    use anyhow::Result;
    use std::sync::Arc;

    pub struct DeadlineSupport {
        sdk: Arc<SdkContext>,
    }

    impl DeadlineSupport {
        pub fn new(sdk: Arc<SdkContext>) -> Self {
            Self { sdk }
        }

        pub fn is_deadline_game(&self) -> Result<bool> {
            let datamodel = self.sdk.cache.get_datamodel()?;
            // Check for Deadline-specific folders/services
            Ok(datamodel.find_child("Deadline").is_ok())
        }

        pub fn get_game_settings(&self) -> Result<DeadlineSettings> {
            // Read Deadline-specific settings
            Ok(DeadlineSettings::default())
        }
    }

    #[derive(Debug, Clone, Default)]
    pub struct DeadlineSettings {
        pub barrel_deviation: f32,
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
}