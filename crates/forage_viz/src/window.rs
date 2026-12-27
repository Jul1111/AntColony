//! Full screen, a switch shared by the keyboard and the menus, and the window icon.

use bevy::asset::RenderAssetUsages;
use bevy::ecs::system::NonSendMarker;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode};

use bevy::winit::WINIT_WINDOWS;
use winit::window::Icon;

use crate::config::KeysConfig;

const ICON: &[u8] = include_bytes!("../../../assets/icon/icon.png");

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
            .add_systems(Update, ((switch, apply).chain(), set_icon));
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

/// The icon of the application, or `None` if its picture cannot be read.
pub fn icon() -> Option<Icon> {
    let image = Image::from_buffer(
        ICON,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::Default,
        RenderAssetUsages::default(),
    )
    .ok()?;
    let (width, height) = (image.width(), image.height());
    Icon::from_rgba(image.data?, width, height).ok()
}

/// Gives its icon to the window, once it exists. macOS ignores it: there, only an
/// application bundle has an icon.
fn set_icon(
    window: Single<Entity, With<PrimaryWindow>>,
    mut done: Local<bool>,
    _main_thread: NonSendMarker,
) {
    if *done {
        return;
    }
    WINIT_WINDOWS.with_borrow(|windows| {
        if let Some(window) = windows.get_window(*window) {
            window.set_window_icon(icon());
            *done = true;
        }
    });
}
