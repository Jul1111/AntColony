//! Zoom and pan of the view.
//!
//! - Wheel or trackpad pinch: zoom toward the cursor.
//! - Middle drag, or `[keys] pan` held with a left drag: move the view.
//! - `[keys] fit_view`, or a new map: frame the whole map again.
//!
//! The view is a zoom factor and the world point shown at the centre of the part
//! of the window that no panel covers; the scene turns it into a camera transform (see `scene::fit_world`).

use bevy::input::gestures::PinchGesture;
use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::config::{CameraConfig, KeysConfig};
use crate::editor::PointerCaptured;
use crate::input::{wheel_lines, KeyboardCaptured};
use crate::scene::MainCamera;
use crate::simulation::{MapChanged, Sim};

/// What the camera shows: `zoom` (1 frames the whole map) and `center`, the
/// world point at the centre of the free part of the window. `target_*` are where the view
/// eases to.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct CameraView {
    /// Current zoom.
    pub zoom: f32,
    /// Current centre, in millimetres.
    pub center: Vec2,
    /// Zoom eased toward.
    pub target_zoom: f32,
    /// Centre eased toward.
    pub target_center: Vec2,
    /// Logical pixels hidden by panels, beside which the map is shown: `x` on the right, or
    /// on the left if negative, and `y` at the bottom.
    pub covered: Vec2,
    /// Covered size eased toward.
    pub target_covered: Vec2,
}

impl CameraView {
    /// The whole world of `size`, at zoom 1.
    pub fn fit(size: Vec2) -> Self {
        Self {
            zoom: 1.0,
            center: size / 2.0,
            target_zoom: 1.0,
            target_center: size / 2.0,
            covered: Vec2::ZERO,
            target_covered: Vec2::ZERO,
        }
    }
}

/// Mouse drag state, shared with the editor and the keyboard shortcuts.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct ViewDrag {
    /// The pan key is held: the left button moves the view instead of editing.
    pub key_held: bool,
    /// The view is being dragged.
    pub panning: bool,
    /// The view moved since the pan key was pressed (the pause key, when it is
    /// the same key, then does not toggle on release).
    pub moved_while_held: bool,
    /// Cursor position at the previous frame of the drag, in logical pixels.
    last_cursor: Option<Vec2>,
}

/// Keeps `center` such that a view `zoom` times smaller than the world stays
/// inside it; at zoom 1 the world is centred.
pub fn clamp_center(center: Vec2, zoom: f32, world: Vec2) -> Vec2 {
    let slack = world / 2.0 * (1.0 - 1.0 / zoom.max(1.0));
    center.clamp(world / 2.0 - slack, world / 2.0 + slack)
}

/// New centre when zooming from `from` to `to` so that `anchor` (a world point,
/// e.g. under the cursor) stays at the same place on screen.
pub fn zoom_about(center: Vec2, anchor: Vec2, from: f32, to: f32) -> Vec2 {
    anchor + (center - anchor) * (from / to)
}

/// Settings and world size read by the view systems.
#[derive(bevy::ecs::system::SystemParam)]
struct ViewSettings<'w> {
    config: Res<'w, CameraConfig>,
    bindings: Res<'w, KeysConfig>,
    keyboard: Res<'w, KeyboardCaptured>,
    pointer: Res<'w, PointerCaptured>,
    sim: Res<'w, Sim>,
}

impl ViewSettings<'_> {
    fn world(&self) -> Vec2 {
        self.sim.world().size()
    }
}

/// Owns [`CameraView`] and [`ViewDrag`].
///
/// Requires the `CameraConfig` and `KeysConfig` resources and the `Sim` resource.
pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        let size = app
            .world()
            .get_resource::<Sim>()
            .expect("ViewPlugin needs the Sim resource")
            .world()
            .size();
        app.insert_resource(CameraView::fit(size))
            .init_resource::<ViewDrag>()
            .init_resource::<PointerCaptured>()
            .init_resource::<KeyboardCaptured>()
            .add_systems(
                Update,
                (reset_on_map_change, zoom, pan, fit_key, ease).chain(),
            );
    }
}

fn reset_on_map_change(
    mut changes: MessageReader<MapChanged>,
    sim: Res<Sim>,
    mut view: ResMut<CameraView>,
) {
    if changes.read().count() > 0 {
        *view = CameraView {
            covered: view.covered,
            target_covered: view.target_covered,
            ..CameraView::fit(sim.world().size())
        };
    }
}

fn fit_key(
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeysConfig>,
    captured: Res<KeyboardCaptured>,
    sim: Res<Sim>,
    mut view: ResMut<CameraView>,
) {
    if !captured.0 && keys.just_pressed(bindings.fit_view) {
        let size = sim.world().size();
        view.target_zoom = 1.0;
        view.target_center = size / 2.0;
    }
}

/// World point under the cursor for the current view, from window geometry
/// alone.
fn cursor_world(window: &Window, camera: &Camera, transform: &GlobalTransform) -> Option<Vec2> {
    let cursor = window.cursor_position()?;
    camera.viewport_to_world_2d(transform, cursor).ok()
}

fn zoom(
    mut wheel: MessageReader<MouseWheel>,
    mut pinch: MessageReader<PinchGesture>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
    keys: Res<ButtonInput<KeyCode>>,
    settings: ViewSettings,
    mut view: ResMut<CameraView>,
) {
    let config = &settings.config;
    let lines: f32 = wheel
        .read()
        .map(|w| wheel_lines(w, config.pixels_per_line).y)
        .sum();
    let pinched: f32 = pinch.read().map(|p| p.0).sum();
    // With this key held, the wheel resizes the editor's brush.
    let resizing_brush = keys.pressed(settings.bindings.brush_size);
    if resizing_brush || settings.pointer.0 || (lines == 0.0 && pinched == 0.0) {
        return;
    }
    let factor = (1.0 + config.zoom_step).powf(lines) * (1.0 + pinched);
    let from = view.target_zoom;
    let to = (from * factor).clamp(config.min_zoom, config.max_zoom);
    let (camera, transform) = *camera;
    let anchor = cursor_world(&window, camera, transform).unwrap_or(view.target_center);
    let world = settings.world();
    view.target_center = clamp_center(zoom_about(view.target_center, anchor, from, to), to, world);
    view.target_zoom = to;
}

fn pan(
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<&Projection, With<MainCamera>>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    settings: ViewSettings,
    mut drag: ResMut<ViewDrag>,
    mut view: ResMut<CameraView>,
) {
    let pan_key = settings.bindings.pan;
    drag.key_held = !settings.keyboard.0 && keys.pressed(pan_key);
    if keys.just_pressed(pan_key) {
        drag.moved_while_held = false;
    }
    let button =
        mouse.pressed(MouseButton::Middle) || (drag.key_held && mouse.pressed(MouseButton::Left));
    let started = mouse.just_pressed(MouseButton::Middle)
        || (drag.key_held && mouse.just_pressed(MouseButton::Left));
    // A drag starts in the scene only, then continues wherever the pointer goes.
    if !button || (!drag.panning && !(started && !settings.pointer.0)) {
        drag.panning = false;
        drag.last_cursor = None;
        return;
    }
    drag.panning = true;
    let Some(cursor) = window.cursor_position() else {
        return;
    };
    if let Some(last) = drag.last_cursor {
        let delta = cursor - last;
        if delta != Vec2::ZERO {
            let scale = match *camera {
                Projection::Orthographic(ortho) => ortho.scale,
                _ => 1.0,
            };
            // Screen y grows downward, world y upward.
            let moved = Vec2::new(-delta.x, delta.y) * scale;
            let world = settings.world();
            view.target_center = clamp_center(view.target_center + moved, view.target_zoom, world);
            view.center = clamp_center(view.center + moved, view.zoom, world);
            drag.moved_while_held |= drag.key_held;
        }
    }
    drag.last_cursor = Some(cursor);
}

fn ease(
    time: Res<Time<Real>>,
    config: Res<CameraConfig>,
    sim: Res<Sim>,
    mut view: ResMut<CameraView>,
) {
    let t = (config.smoothing * time.delta_secs()).min(1.0);
    let (zoom, center) = (view.zoom, view.center);
    // Snap once close enough, so the view settles and stops changing.
    let next_zoom = if (view.target_zoom - zoom).abs() < 1e-4 {
        view.target_zoom
    } else {
        zoom + (view.target_zoom - zoom) * t
    };
    let eased = if (view.target_center - center).length() < 1e-3 {
        view.target_center
    } else {
        center + (view.target_center - center) * t
    };
    let next_center = clamp_center(eased, next_zoom, sim.world().size());
    let covered = view.covered;
    let next_covered = if (view.target_covered - covered).length() < 0.5 {
        view.target_covered
    } else {
        covered + (view.target_covered - covered) * t
    };
    if next_covered != covered {
        view.covered = next_covered;
    }
    if next_zoom != zoom || next_center != center {
        view.zoom = next_zoom;
        view.center = next_center;
    }
}
