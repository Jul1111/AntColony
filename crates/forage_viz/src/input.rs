//! Keyboard input shared by every plugin.

use bevy::prelude::*;

/// Set by whichever UI is active when it is using the keyboard (e.g. a text
/// field has focus); keyboard shortcuts must be ignored meanwhile.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct KeyboardCaptured(pub bool);

/// Owns the keyboard state shared between the UI and shortcut handlers.
pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<KeyboardCaptured>();
    }
}
