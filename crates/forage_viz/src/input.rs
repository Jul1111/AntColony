//! Keyboard input: capture flag shared with the UI, and simulation shortcuts.

use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::prelude::*;

use crate::config::KeysConfig;
use crate::simulation::SimCommand;
use crate::view::ViewDrag;

/// Set by whichever UI is active when it is using the keyboard (e.g. a text
/// field has focus); keyboard shortcuts must be ignored meanwhile.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct KeyboardCaptured(pub bool);

/// Wheel movement in lines; a trackpad scrolls `pixels_per_line` pixels per line.
pub fn wheel_lines(wheel: &MouseWheel, pixels_per_line: f32) -> Vec2 {
    let moved = Vec2::new(wheel.x, wheel.y);
    match wheel.unit {
        MouseScrollUnit::Line => moved,
        MouseScrollUnit::Pixel => moved / pixels_per_line,
    }
}

/// Short name of a key, for hints: `KeyR` is "R", `ShiftLeft` is "Shift".
pub fn key_name(key: KeyCode) -> String {
    let name = format!("{key:?}");
    match name.as_str() {
        "ArrowRight" => return "Right arrow".into(),
        "ArrowLeft" => return "Left arrow".into(),
        "ArrowUp" => return "Up arrow".into(),
        "ArrowDown" => return "Down arrow".into(),
        "Escape" => return "Esc".into(),
        _ => {}
    }
    let name = name
        .strip_prefix("Key")
        .or_else(|| name.strip_prefix("Digit"))
        .unwrap_or(&name);
    name.strip_suffix("Left")
        .or_else(|| name.strip_suffix("Right"))
        .unwrap_or(name)
        .to_owned()
}

/// Owns the keyboard state and turns `[keys]` shortcuts into [`SimCommand`]s.
pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<KeyboardCaptured>()
            .init_resource::<ViewDrag>()
            .add_systems(Update, shortcuts);
    }
}

fn shortcuts(
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeysConfig>,
    captured: Res<KeyboardCaptured>,
    drag: Res<ViewDrag>,
    mut commands: MessageWriter<SimCommand>,
) {
    if captured.0 {
        return;
    }
    // Shared with the pan key: toggle on release, unless the view was dragged.
    let pause = if bindings.pause == bindings.pan {
        keys.just_released(bindings.pause) && !drag.moved_while_held
    } else {
        keys.just_pressed(bindings.pause)
    };
    if pause {
        commands.write(SimCommand::TogglePause);
    }
    let bound = [
        (bindings.step, SimCommand::Step),
        (bindings.reset, SimCommand::Reset),
    ];
    for (key, command) in bound {
        if keys.just_pressed(key) {
            commands.write(command);
        }
    }
}
