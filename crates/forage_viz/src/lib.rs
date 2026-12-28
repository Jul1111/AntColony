//! Interactive Bevy visualization of ant colony foraging.
//!
//! The application is a set of independent plugins that talk only through
//! resources and messages. [`build_app`] wires them together.

pub mod capture;
pub mod config;
pub mod editor;
pub mod experiments;
pub mod files;
pub mod follow;
pub mod home;
pub mod input;
pub mod maps;
pub mod maps_plugin;
pub mod menu;
pub mod notify;
pub mod palettes;
pub mod palettes_plugin;
pub mod preview;
pub mod scene;
pub mod settings;
pub mod simulation;
pub mod stats;
pub mod traffic;
pub mod ui;
pub mod units;
pub mod view;
pub mod window;

use bevy::prelude::*;
use bevy::window::{WindowResizeConstraints, WindowResolution};
use thiserror::Error;

use capture::CapturePlugin;
use config::{AppConfig, ConfigError, ConfigPlugin};
use editor::EditorPlugin;
use follow::FollowPlugin;
use input::InputPlugin;
use maps::MapError;
use maps_plugin::MapsPlugin;
use menu::MenuPlugin;
use palettes_plugin::PalettesPlugin;
use scene::ScenePlugin;
use settings::SettingsPlugin;
use simulation::{Sim, SimulationPlugin};
use stats::StatsPlugin;
use traffic::TrafficPlugin;
use ui::UiPlugin;
use view::ViewPlugin;
use window::WindowModePlugin;

/// Why the application could not start.
#[derive(Debug, Error)]
pub enum StartupError {
    /// The command line is not understood.
    #[error("{0}")]
    Arguments(String),
    /// The configuration file is missing or invalid.
    #[error(transparent)]
    Config(#[from] ConfigError),
    /// The map could not be loaded.
    #[error(transparent)]
    Map(#[from] MapError),
    /// The map or the parameters cannot be simulated.
    #[error("{0}")]
    Simulation(#[from] forage_core::ForageError),
}

/// Builds the Bevy application from a loaded configuration.
pub fn build_app(config: AppConfig) -> Result<App, StartupError> {
    let sim = Sim::from_config(&config)?;
    let mut resolution = WindowResolution::default();
    resolution.set(config.window.width, config.window.height);
    let window = Window {
        title: config.window.title.clone(),
        resolution,
        resize_constraints: WindowResizeConstraints {
            min_width: config.window.min_width,
            min_height: config.window.min_height,
            ..default()
        },
        ..default()
    };
    let fullscreen = config.window.fullscreen;
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(window),
        // The menu plugin does it, after asking what to do with unsaved edits.
        close_when_requested: false,
        ..default()
    }))
    // ConfigPlugin first: the other plugins read its resources while building.
    .add_plugins(ConfigPlugin::new(config))
    .insert_resource(sim)
    .add_plugins((
        InputPlugin,
        SimulationPlugin,
        MapsPlugin,
        (StatsPlugin, TrafficPlugin),
        ViewPlugin,
        ScenePlugin,
        PalettesPlugin,
        (EditorPlugin, FollowPlugin, CapturePlugin),
        MenuPlugin,
        SettingsPlugin,
        WindowModePlugin::new(fullscreen),
        UiPlugin,
    ));
    Ok(app)
}
