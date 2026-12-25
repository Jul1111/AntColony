//! Keyboard shortcuts, mapped from `[keys]` to simulation commands.

use bevy::prelude::*;

use crate::config::KeysConfig;
use crate::simulation::{SimCommand, SimSet};

/// Set by whichever UI is active when it is using the keyboard (e.g. a text
/// field has focus); shortcuts are ignored meanwhile.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct KeyboardCaptured(pub bool);

/// Turns key presses into [`SimCommand`]s.
pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<KeyboardCaptured>()
            .add_systems(Update, shortcuts.before(SimSet::Commands));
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
    let mapping = [
        (bindings.toggle_pause, SimCommand::TogglePause),
        (bindings.step, SimCommand::Step),
        (bindings.reset, SimCommand::Reset),
        (bindings.new_instance, SimCommand::NewInstance),
    ];
    for (key, command) in mapping {
        if keys.just_pressed(key) {
            commands.write(command);
        }
    }
}
