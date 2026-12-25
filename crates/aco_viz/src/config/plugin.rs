//! Exposes the configuration to Bevy as resources, one per section.

use aco_core::{ColonyParams, InstanceConfig};
use bevy::prelude::*;

use super::AppConfig;

/// `[colony]` as a resource.
#[derive(Debug, Clone, PartialEq, Resource, Deref, DerefMut)]
pub struct ColonySettings(pub ColonyParams);

/// `[instance]` as a resource.
#[derive(Debug, Clone, PartialEq, Resource, Deref, DerefMut)]
pub struct InstanceSettings(pub InstanceConfig);

/// Inserts every configuration section as its own resource, so each plugin
/// depends only on the section it reads.
pub struct ConfigPlugin {
    config: AppConfig,
}

impl ConfigPlugin {
    /// Wraps an already loaded and validated configuration.
    pub fn new(config: AppConfig) -> Self {
        Self { config }
    }
}

impl Plugin for ConfigPlugin {
    fn build(&self, app: &mut App) {
        let config = self.config.clone();
        app.insert_resource(ClearColor(config.theme.background.into()))
            .insert_resource(ColonySettings(config.colony_params()))
            .insert_resource(config.variants)
            .insert_resource(InstanceSettings(config.instance))
            .insert_resource(config.simulation)
            .insert_resource(config.render)
            .insert_resource(config.ui)
            .insert_resource(config.theme)
            .insert_resource(config.keys);
    }
}
