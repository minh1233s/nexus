// World/Environment Manipulation - Reconstructed from binary analysis


use crate::config::WorldConfig;
use crate::sdk::{Instance, SdkContext};
use anyhow::Result;
use std::sync::Arc;

pub struct WorldManager {
    config: WorldConfig,
    sdk: Arc<SdkContext>,
    original_lighting: Option<LightingState>,
    original_atmosphere: Option<AtmosphereState>,
    original_sky: Option<SkyState>,
    original_bloom: Option<BloomState>,
}

impl WorldManager {
    pub fn new(config: WorldConfig, sdk: Arc<SdkContext>) -> Self {
        Self {
            config,
            sdk,
            original_lighting: None,
            original_atmosphere: None,
            original_sky: None,
            original_bloom: None,
        }
    }

    pub fn update(&mut self) -> Result<()> {
        self.apply_lighting()?;
        self.apply_atmosphere()?;
        self.apply_sky()?;
        self.apply_bloom()?;
        self.apply_dof()?;
        self.apply_sunrays()?;
        self.apply_post_fx()?;
        Ok(())
    }

    fn apply_lighting(&mut self) -> Result<()> {
        let lighting = self.get_lighting()?;

        if self.config.fullbright {
            // Force full brightness
            lighting.set_property("Brightness", 2.0)?;
            lighting.set_property("Ambient", crate::config::PropertyValue::Color3(self.config.ambient_color.into()))?;
            lighting.set_property("OutdoorAmbient", crate::config::PropertyValue::Color3(self.config.outdoor_ambient_color.into()))?;
        }

        if self.config.force_lighting {
            lighting.set_property("TimeOfDay", self.config.clock_time)?;
            lighting.set_property("GlobalShadows", !self.config.no_shadows)?;
        }

        if self.config.anti_fog {
            lighting.set_property("FogStart", self.config.fog_start)?;
            lighting.set_property("FogEnd", self.config.fog_end)?;
            lighting.set_property("FogColor", crate::config::PropertyValue::Color3(Color::white()))?;
        }

        Ok(())
    }

    fn apply_atmosphere(&mut self) -> Result<()> {
        let atmosphere = self.get_atmosphere()?;

        if self.config.atmosphere_enabled {
            atmosphere.set_property("Density", self.config.atmosphere_density)?;
            atmosphere.set_property("Haze", self.config.atmosphere_haze)?;
            atmosphere.set_property("Glare", self.config.atmosphere_glare)?;
            atmosphere.set_property("Offset", self.config.atmosphere_offset)?;
            atmosphere.set_property("Color", crate::config::PropertyValue::Color3(self.config.atmosphere_color.into()))?;
        }

        Ok(())
    }

    fn apply_sky(&mut self) -> Result<()> {
        let sky = self.get_sky()?;

        if self.config.sky_enabled {
            sky.set_property("CelestialBodiesShown", self.config.sky_faces)?;
            sky.set_property("MoonTextureId", self.config.moon_size as u64)?;
            sky.set_property("StarCount", self.config.star_count)?;
            // Skybox textures would be set here
        }

        Ok(())
    }

    fn apply_bloom(&mut self) -> Result<()> {
        let bloom = self.get_bloom()?;

        if self.config.bloom_enabled {
            bloom.set_property("Intensity", self.config.bloom_intensity)?;
            bloom.set_property("Size", self.config.bloom_size)?;
            bloom.set_property("Threshold", self.config.bloom_threshold)?;
        }

        Ok(())
    }

    fn apply_dof(&mut self) -> Result<()> {
        let dof = self.get_dof()?;

        if self.config.dof_enabled {
            dof.set_property("FarIntensity", self.config.dof_far_intensity)?;
            dof.set_property("FocusDistance", self.config.dof_focus_distance)?;
            dof.set_property("NearIntensity", self.config.dof_near_intensity)?;
        }

        Ok(())
    }

    fn apply_sunrays(&mut self) -> Result<()> {
        let sunrays = self.get_sunrays()?;

        if self.config.sunrays_enabled {
            sunrays.set_property("Intensity", self.config.sunrays_intensity)?;
            sunrays.set_property("Spread", self.config.sunrays_spread)?;
        }

        Ok(())
    }

    fn apply_post_fx(&self) -> Result<()> {
        if self.config.kill_post_fx {
            // Disable all post-processing effects
        }
        if self.config.particle_nuker {
            // Remove all particles
        }
        Ok(())
    }

    fn get_lighting(&self) -> Result<Instance> {
        self.sdk.cache.get_datamodel()?
            .find_child("Lighting")?
            .ok_or_else(|| anyhow::anyhow!("Lighting not found"))
    }

    fn get_atmosphere(&self) -> Result<Instance> {
        self.get_lighting()?.find_child("Atmosphere")?
            .ok_or_else(|| anyhow::anyhow!("Atmosphere not found"))
    }

    fn get_sky(&self) -> Result<Instance> {
        self.get_lighting()?.find_child("Sky")?
            .ok_or_else(|| anyhow::anyhow!("Sky not found"))
    }

    fn get_bloom(&self) -> Result<Instance> {
        self.get_lighting()?.find_child("Bloom")?
            .ok_or_else(|| anyhow::anyhow!("Bloom not found"))
    }

    fn get_dof(&self) -> Result<Instance> {
        self.get_lighting()?.find_child("DepthOfField")?
            .ok_or_else(|| anyhow::anyhow!("DepthOfField not found"))
    }

    fn get_sunrays(&self) -> Result<Instance> {
        self.get_lighting()?.find_child("SunRays")?
            .ok_or_else(|| anyhow::anyhow!("SunRays not found"))
    }
}

#[derive(Debug, Clone)]
struct LightingState {
    brightness: f32,
    ambient: crate::config::Color3,
    outdoor_ambient: crate::config::Color3,
    time_of_day: f32,
    global_shadows: bool,
    fog_start: f32,
    fog_end: f32,
}

#[derive(Debug, Clone)]
struct AtmosphereState {
    density: f32,
    haze: f32,
    glare: f32,
    offset: f32,
    color: crate::config::Color3,
}

#[derive(Debug, Clone)]
struct SkyState {
    celestial_bodies: bool,
    moon_size: f32,
    star_count: u32,
}

#[derive(Debug, Clone)]
struct BloomState {
    intensity: f32,
    size: f32,
    threshold: f32,
}

use crate::config::Color;