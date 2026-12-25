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
        // Derived values first: the inserts below move sections out of `config`.
        let colony = ColonySettings(config.colony_params());
        let instance = InstanceSettings(config.instance_config());
        app.insert_resource(ClearColor(config.theme.background.into()))
            .insert_resource(colony)
            .insert_resource(config.variants)
            .insert_resource(instance)
            .insert_resource(config.layouts)
            .insert_resource(config.simulation)
            .insert_resource(config.render)
            .insert_resource(config.ui)
            .insert_resource(config.theme)
            .insert_resource(config.keys);
    }
}
