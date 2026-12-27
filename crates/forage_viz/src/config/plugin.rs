//! Exposes the configuration to Bevy as resources, one per section.

use bevy::prelude::*;

use forage_core::ForageParams;

use super::AppConfig;

/// Simulation parameters as written in the configuration (the drawer's "Defaults").
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct DefaultParams(pub ForageParams);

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
        let defaults = DefaultParams(config.forage_params());
        app.insert_resource(config.ui)
            .insert_resource(config.settings)
            .insert_resource(config.theme)
            .insert_resource(defaults)
            .insert_resource(config.keys)
            .insert_resource(config.editor)
            .insert_resource(config.maps)
            .insert_resource(config.world)
            .insert_resource(config.capture)
            .insert_resource(config.follow)
            .insert_resource(config.stats)
            .insert_resource(config.simulation)
            .insert_resource(config.render)
            .insert_resource(config.camera);
    }
}
