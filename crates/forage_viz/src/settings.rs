//! Choices remembered from one session to the next, in the `[settings] file`.
//!
//! Only what differs from the configuration is written, so a later change of the
//! configuration still applies to everything the user left alone.

use std::path::{Path, PathBuf};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::config::{
    EditTool, EditorConfig, Palette, RenderConfig, SettingsConfig, SimulationConfig, Theme,
    UiConfig,
};
use crate::editor::EditorState;
use crate::notify::Notification;
use crate::scene::ActivePalette;
use crate::simulation::SimCommand;

/// Remembered values; `None` follows the configuration.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    /// Background lightness, 0 to 100.
    pub background_grey: Option<f32>,
    /// Glow intensity, 0 to 1.
    pub glow: Option<f32>,
    /// Bloom and vignette on.
    pub effects: Option<bool>,
    /// Simulation speed multiplier.
    pub speed: Option<f64>,
    /// Editing tool.
    pub tool: Option<EditTool>,
    /// Brush radius, in millimetres.
    pub brush_radius: Option<f32>,
    /// Palette, with its colors: it may be an edited one that was never saved.
    pub palette: Option<Palette>,
}

/// Why the settings could not be read or written.
#[derive(Debug, Error)]
pub enum SettingsError {
    /// The file could not be read or written.
    #[error("cannot access {path}: {source}", path = path.display())]
    Io {
        /// Settings file.
        path: PathBuf,
        /// Underlying error.
        source: std::io::Error,
    },
    /// The file does not hold settings.
    #[error("settings ignored, cannot parse {path}: {source}", path = path.display())]
    Parse {
        /// Settings file.
        path: PathBuf,
        /// Underlying error (includes line and key).
        source: toml::de::Error,
    },
    /// The settings could not be turned into TOML.
    #[error("cannot serialize the settings: {0}")]
    Serialize(#[from] toml::ser::Error),
}

impl Settings {
    /// Reads `path`; a missing file holds no settings.
    pub fn load(path: &Path) -> Result<Self, SettingsError> {
        let path_buf = || path.to_path_buf();
        match std::fs::read_to_string(path) {
            Ok(text) => toml::from_str(&text).map_err(|source| SettingsError::Parse {
                path: path_buf(),
                source,
            }),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(source) => Err(SettingsError::Io {
                path: path_buf(),
                source,
            }),
        }
    }

    /// Writes the settings to `path`.
    pub fn save(&self, path: &Path) -> Result<(), SettingsError> {
        let io = |source| SettingsError::Io {
            path: path.to_path_buf(),
            source,
        };
        let text = toml::to_string(self)?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(io)?;
        }
        std::fs::write(path, text).map_err(io)
    }
}

/// Forget the remembered settings and go back to the configuration.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResetSettings;

/// What the file holds.
#[derive(Resource, Debug, Default)]
struct Written {
    settings: Settings,
    /// The file could not be read: it is left as it is.
    locked: bool,
}

/// Values of the configuration that settings can replace.
#[derive(bevy::ecs::system::SystemParam)]
struct Configured<'w> {
    settings: Res<'w, SettingsConfig>,
    theme: Res<'w, Theme>,
    render: Res<'w, RenderConfig>,
    editor: Res<'w, EditorConfig>,
    simulation: Res<'w, SimulationConfig>,
    ui: Res<'w, UiConfig>,
}

/// Loads the settings at startup and writes them when they change.
///
/// Requires the configuration sections, [`ActivePalette`] and [`EditorState`].
pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Written>()
            .add_message::<ResetSettings>()
            .add_message::<Notification>()
            .add_systems(PreStartup, load)
            .add_systems(Update, reset)
            // Also written on the way: some ways of quitting stop the application at once.
            .add_systems(
                Last,
                (save.run_if(is_due), save.run_if(on_message::<AppExit>)),
            );
    }
}

fn is_due(time: Res<Time<Real>>, config: Res<SettingsConfig>, mut since: Local<f32>) -> bool {
    *since += time.delta_secs();
    let due = *since >= config.save_interval;
    if due {
        *since = 0.0;
    }
    due
}

fn load(
    configured: Configured,
    mut written: ResMut<Written>,
    mut active: ResMut<ActivePalette>,
    mut editor: ResMut<EditorState>,
    mut commands: MessageWriter<SimCommand>,
    mut notifications: MessageWriter<Notification>,
) {
    let settings = match Settings::load(&configured.settings.file) {
        Ok(settings) => settings,
        Err(error) => {
            written.locked = true;
            notifications.write(Notification::error(error));
            return;
        }
    };
    written.settings = settings.clone();
    // The file can be edited by hand: keep values where the sliders can reach them.
    let within = |value: Option<f32>, min: f32, max: f32| {
        value.filter(|v| v.is_finite()).map(|v| v.clamp(min, max))
    };
    let sliders = &configured.ui.sliders;
    if let Some(palette) = settings.palette {
        active.palette = palette;
    }
    if let Some(grey) = within(settings.background_grey, 0.0, 100.0) {
        active.grey = grey;
    }
    if let Some(glow) = within(settings.glow, 0.0, 1.0) {
        active.glow = glow;
    }
    if let Some(effects) = settings.effects {
        active.effects = effects;
    }
    if let Some(tool) = settings.tool {
        editor.tool = tool;
    }
    let brush = sliders.brush_radius;
    if let Some(radius) = within(settings.brush_radius, brush.min, brush.max) {
        editor.brush_radius = radius;
    }
    let bounds = sliders.speed_multiplier;
    if let Some(speed) = settings.speed.filter(|s| s.is_finite()) {
        commands.write(SimCommand::SetSpeed(speed.clamp(bounds.min, bounds.max)));
    }
}

fn reset(
    mut requests: MessageReader<ResetSettings>,
    configured: Configured,
    mut active: ResMut<ActivePalette>,
    mut editor: ResMut<EditorState>,
    mut commands: MessageWriter<SimCommand>,
    mut notifications: MessageWriter<Notification>,
) {
    if requests.read().count() == 0 {
        return;
    }
    *active = ActivePalette::from_config(&configured.theme, &configured.render);
    *editor = EditorState::from(*configured.editor);
    commands.write(SimCommand::SetSpeed(configured.simulation.speed));
    notifications.write(Notification::info("Settings back to the configuration"));
}

/// Writes what differs from the configuration, if it changed since the last time.
fn save(
    configured: Configured,
    mut written: ResMut<Written>,
    active: Res<ActivePalette>,
    editor: Res<EditorState>,
    time: Res<Time<Virtual>>,
    mut notifications: MessageWriter<Notification>,
) {
    let defaults = ActivePalette::from_config(&configured.theme, &configured.render);
    let speed = time.relative_speed_f64();
    let settings = Settings {
        background_grey: changed(active.grey, defaults.grey),
        glow: changed(active.glow, defaults.glow),
        effects: changed(active.effects, defaults.effects),
        speed: changed(speed, configured.simulation.speed),
        tool: changed(editor.tool, configured.editor.tool),
        brush_radius: changed(editor.brush_radius, configured.editor.brush_radius),
        palette: changed(active.palette.clone(), defaults.palette),
    };
    if written.locked || settings == written.settings {
        return;
    }
    if let Err(error) = settings.save(&configured.settings.file) {
        notifications.write(Notification::error(error));
    }
    // Also after a failure, so the error is reported once per change.
    written.settings = settings;
}

/// `value`, unless it is the configured one.
fn changed<T: PartialEq>(value: T, configured: T) -> Option<T> {
    (value != configured).then_some(value)
}
