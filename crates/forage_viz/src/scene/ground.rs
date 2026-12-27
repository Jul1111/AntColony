//! Card and flat grounds: colors of their walls and shadows. Distances are in wall
//! cells, positive inside walls (see [`super::wall_distance`]).

use bevy::color::ColorToPacked;
use bevy::prelude::*;

use crate::config::RenderConfig;

/// Half width of the smoothed edge of walls, in cells.
const EDGE: f32 = 0.15;

pub(super) fn smooth(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Shadow opacity under something `depth` cells inside the edge of what casts it
/// (negative: outside).
pub fn shade(depth: f32, render: &RenderConfig) -> f32 {
    render.shadow_opacity * smooth(-render.shadow_blur, render.shadow_blur, depth)
}

/// Straight sRGBA of `color` at opacity `alpha`.
pub(super) fn pixel(color: Srgba, alpha: f32) -> [u8; 4] {
    color.with_alpha(alpha).to_u8_array()
}

/// A place without card, at distance `d`: the bench, in the shadow of the card.
/// `shadow` is the distance where the light that comes here crosses the card.
pub fn card_wall_pixel(d: f32, shadow: f32, bench: Srgba, render: &RenderConfig) -> [u8; 4] {
    let light = 1.0 - shade(-shadow, render);
    let color = Srgba::new(
        bench.red * light,
        bench.green * light,
        bench.blue * light,
        1.0,
    );
    pixel(color, smooth(-EDGE, EDGE, d))
}

/// A wall in a plain color, at distance `d`.
pub fn flat_wall_pixel(d: f32, wall: Srgba) -> [u8; 4] {
    pixel(wall, smooth(-EDGE, EDGE, d))
}
