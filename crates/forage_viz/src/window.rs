//! Full screen: a switch shared by the keyboard and the menus.

use bevy::prelude::*;
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode};

use crate::config::KeysConfig;

/// Whether the window fills the screen.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct FullScreen(pub bool);

/// Applies [`FullScreen`] to the window, and switches it with `[keys] fullscreen`.
pub struct WindowModePlugin {
    fullscreen: bool,
}

impl WindowModePlugin {
    /// Starts in full screen or not.
    pub fn new(fullscreen: bool) -> Self {
        Self { fullscreen }
    }
}

impl Plugin for WindowModePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(FullScreen(self.fullscreen))
            .add_systems(Update, (switch, apply).chain());
    }
}

fn switch(
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeysConfig>,
    mut fullscreen: ResMut<FullScreen>,
) {
    if keys.just_pressed(bindings.fullscreen) {
        fullscreen.0 = !fullscreen.0;
    }
}

fn apply(fullscreen: Res<FullScreen>, mut window: Single<&mut Window, With<PrimaryWindow>>) {
    if !fullscreen.is_changed() {
        return;
    }
    let mode = if fullscreen.0 {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else {
        WindowMode::Windowed
    };
    if window.mode != mode {
        window.mode = mode;
    }
}
