//! Pictures of the scene, without the interface.
//!
//! The interface is not drawn during the frame that is saved.

use std::path::{Path, PathBuf};

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};

use crate::config::{CaptureConfig, KeysConfig};
use crate::input::KeyboardCaptured;
use crate::notify::Notification;

/// Asks for a picture of the scene.
#[derive(Message, Debug, Default, Clone, Copy)]
pub struct CaptureRequest;

/// Whether the current frame is being saved: the interface must not draw anything.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Capturing(pub bool);

/// Path of a new file named `name` with `extension` in `directory`: an existing file is
/// never replaced.
pub fn free_path(directory: &Path, name: &str, extension: &str) -> PathBuf {
    let first = directory.join(format!("{name}.{extension}"));
    std::iter::once(first)
        .chain((2..).map(|n| directory.join(format!("{name}-{n}.{extension}"))))
        .find(|path| !path.exists())
        .expect("there is always a next number")
}

/// Writes `image` as a new PNG file of `directory`.
pub fn save(image: &Image, directory: &Path) -> Result<PathBuf, String> {
    std::fs::create_dir_all(directory).map_err(|e| format!("{}: {e}", directory.display()))?;
    let path = free_path(directory, "antcolony", "png");
    let picture = image
        .clone()
        .try_into_dynamic()
        .map_err(|e| e.to_string())?;
    picture
        .to_rgb8()
        .save(&path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

/// Runs before the systems that draw over the scene, which skip the frame being saved.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct CaptureSet;

/// Saves pictures with `[keys] screenshot` or [`CaptureRequest`].
///
/// Requires the `CaptureConfig` and `KeysConfig` resources.
pub struct CapturePlugin;

impl Plugin for CapturePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Capturing>()
            .init_resource::<KeyboardCaptured>()
            .add_message::<CaptureRequest>()
            .add_message::<Notification>()
            .add_systems(Update, capture.in_set(CaptureSet));
    }
}

fn capture(
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeysConfig>,
    captured: Res<KeyboardCaptured>,
    mut requests: MessageReader<CaptureRequest>,
    mut capturing: ResMut<Capturing>,
    mut commands: Commands,
) {
    let key = !captured.0 && keys.just_pressed(bindings.screenshot);
    let asked = requests.read().count() > 0 || key;
    capturing.set_if_neq(Capturing(asked));
    if asked {
        commands.spawn(Screenshot::primary_window()).observe(write);
    }
}

fn write(
    captured: On<ScreenshotCaptured>,
    config: Res<CaptureConfig>,
    mut notifications: MessageWriter<Notification>,
) {
    notifications.write(match save(&captured.image, &config.directory) {
        Ok(path) => Notification::info(format!("Saved {}", path.display())),
        Err(error) => Notification::error(error),
    });
}
