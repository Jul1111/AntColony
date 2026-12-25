//! 2D camera framing the world in the space left by the control panel.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::config::{PanelSide, RenderConfig, UiConfig};
use crate::simulation::Sim;

/// Camera translation and orthographic scale (world units per logical pixel)
/// that fit `world` inside the window minus the panel, with `margin` pixels around.
pub fn fit_world(window: Vec2, panel: &UiConfig, margin: f32, world: Vec2) -> (Vec2, f32) {
    let available = Vec2::new((window.x - panel.panel_width).max(1.0), window.y);
    let usable = (available - 2.0 * margin).max(Vec2::ONE);
    let scale = (world / usable).max_element();
    // Offset, in pixels, of the free area's centre from the window centre.
    let offset = match panel.panel_side {
        PanelSide::Left => panel.panel_width / 2.0,
        PanelSide::Right => -panel.panel_width / 2.0,
    };
    (world / 2.0 - Vec2::new(offset * scale, 0.0), scale)
}

pub(super) fn spawn(mut commands: Commands) {
    commands.spawn(Camera2d);
}

pub(super) fn fit(
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&mut Transform, &mut Projection), With<Camera2d>>,
    sim: Res<Sim>,
    ui: Res<UiConfig>,
    render: Res<RenderConfig>,
) {
    let (translation, scale) = fit_world(window.size(), &ui, render.margin, sim.world().size());
    let (mut transform, mut projection) = camera.into_inner();
    if transform.translation.truncate() != translation {
        transform.translation = translation.extend(transform.translation.z);
    }
    if let Projection::Orthographic(ortho) = &mut *projection {
        if ortho.scale != scale {
            ortho.scale = scale;
        }
    }
}
