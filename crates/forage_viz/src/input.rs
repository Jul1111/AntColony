//! Keyboard input: capture flag shared with the UI, and simulation shortcuts.

use bevy::prelude::*;

use crate::config::KeysConfig;
use crate::simulation::SimCommand;

/// Set by whichever UI is active when it is using the keyboard (e.g. a text
/// field has focus); keyboard shortcuts must be ignored meanwhile.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct KeyboardCaptured(pub bool);

/// Owns the keyboard state and turns `[keys]` shortcuts into [`SimCommand`]s.
pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<KeyboardCaptured>()
            .add_systems(Update, shortcuts);
    }
}

fn shortcuts(
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeysConfig>,
    captured: Res<KeyboardCaptured>,
    mut commands: MessageWriter<SimCommand>,
) {
    if captured.0 {
        return;
    }
    let bound = [
        (bindings.pause, SimCommand::TogglePause),
        (bindings.step, SimCommand::Step),
        (bindings.reset, SimCommand::Reset),
    ];
    for (key, command) in bound {
        if keys.just_pressed(key) {
            commands.write(command);
        }
    }
}
