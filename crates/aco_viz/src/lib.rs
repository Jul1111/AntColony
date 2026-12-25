//! Interactive Bevy visualization of Ant Colony Optimization.
//!
//! The application is a set of independent plugins that talk only through
//! resources and messages. [`build_app`] wires them together.

pub mod config;
pub mod input;
pub mod render;
pub mod simulation;
pub mod ui;

use bevy::prelude::*;
use bevy::window::WindowResolution;

use config::{AppConfig, ConfigPlugin};
use input::InputPlugin;
use render::RenderPlugin;
use simulation::SimulationPlugin;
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
    .add_plugins((SimulationPlugin, RenderPlugin, InputPlugin, UiPlugin));
    app
}
