//! Interactive Bevy visualization of Ant Colony Optimization.
//!
//! The application is a set of independent plugins that talk only through
//! resources and messages. [`build_app`] wires them together.

pub mod config;

use bevy::prelude::*;
use bevy::window::WindowResolution;

use config::{AppConfig, ConfigPlugin};

/// Builds the Bevy application from a loaded configuration.
pub fn build_app(config: AppConfig) -> App {
    let mut resolution = WindowResolution::default();
    resolution.set(config.window.width, config.window.height);
    let window = Window {
        title: config.window.title.clone(),
        resolution,
        ..default()
    };
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(window),
        ..default()
    }))
    .add_plugins(ConfigPlugin::new(config));
    app
}
