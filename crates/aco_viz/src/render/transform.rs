//! Mapping from world coordinates to screen pixels.

use aco_core::{Bounds, Point};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::config::{PanelSide, RenderConfig, UiConfig};
use crate::simulation::Simulation;

/// Maps instance coordinates to pixel positions in the 2D camera space.
///
/// Fits the instance bounds into the window area left free by the UI panel,
/// minus padding, keeping the aspect ratio.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct SceneTransform {
    world_center: Vec2,
    screen_center: Vec2,
    scale: f32,
}

impl Default for SceneTransform {
    fn default() -> Self {
        Self {
            world_center: Vec2::ZERO,
            screen_center: Vec2::ZERO,
            scale: 1.0,
        }
    }
}

impl SceneTransform {
    /// Computes the transform for a window of `window` logical pixels.
    pub fn fit(bounds: Bounds, window: Vec2, ui: &UiConfig, render: &RenderConfig) -> Self {
        let free = Vec2::new((window.x - ui.panel_width).max(0.0), window.y);
        let available = (free - Vec2::splat(2.0 * render.padding)).max(Vec2::ONE);
        // Camera space has its origin at the window centre; shift toward the free area.
        let shift = ui.panel_width / 2.0;
        let screen_center = match ui.panel_side {
            PanelSide::Left => Vec2::new(shift, 0.0),
            PanelSide::Right => Vec2::new(-shift, 0.0),
        };
        let size = Vec2::new(bounds.width() as f32, bounds.height() as f32);
        let scale_x = if size.x > 0.0 {
            available.x / size.x
        } else {
            f32::INFINITY
        };
        let scale_y = if size.y > 0.0 {
            available.y / size.y
        } else {
            f32::INFINITY
        };
        let scale = scale_x.min(scale_y);
        let center = bounds.center();
        Self {
            world_center: Vec2::new(center.x as f32, center.y as f32),
            screen_center,
            scale: if scale.is_finite() { scale } else { 1.0 },
        }
    }

    /// Pixel position of a world point.
    pub fn to_screen(&self, point: Point) -> Vec2 {
        (Vec2::new(point.x as f32, point.y as f32) - self.world_center) * self.scale
            + self.screen_center
    }
}

/// Recomputes [`SceneTransform`] when the window, the instance or the layout changes.
pub(super) fn update_scene_transform(
    window: Single<&Window, With<PrimaryWindow>>,
    simulation: Res<Simulation>,
    ui: Res<UiConfig>,
    render: Res<RenderConfig>,
    mut transform: ResMut<SceneTransform>,
) {
    let fitted = SceneTransform::fit(
        simulation.colony().instance().bounds(),
        Vec2::new(window.width(), window.height()),
        &ui,
        &render,
    );
    // Only write on change, so `is_changed()` stays meaningful downstream.
    transform.set_if_neq(fitted);
}
