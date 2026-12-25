//! Interactive Bevy visualization of ant colony foraging.
//!
//! The application is a set of independent plugins that talk only through
//! resources and messages. [`build_app`] wires them together.

pub mod config;
pub mod input;
pub mod ui;

use bevy::prelude::*;
use bevy::window::WindowResolution;

use config::{AppConfig, ConfigPlugin};
use input::InputPlugin;
use ui::UiPlugin;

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
    // ConfigPlugin first: the other plugins read its resources while building.
    .add_plugins(ConfigPlugin::new(config))
    .add_plugins((InputPlugin, UiPlugin));
    app
}
