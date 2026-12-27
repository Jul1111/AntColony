//! Card and soil: colors of their floor, walls and shadows. Distances are in wall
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

/// Lightness change of a grain of soil, from `-render.grain` to `render.grain`.
pub fn grain(x: usize, y: usize, render: &RenderConfig) -> f32 {
    // Integer hash: the same grains at each redraw.
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    let even = (h & 0xFFFF) as f32 / 65535.0 * 2.0 - 1.0;
    // Mostly faint grains, a few strong ones.
    render.grain * even * even * even
}

/// `color` lighter (positive `by`) or darker, as straight sRGBA.
pub(super) fn tinted(color: Srgba, by: f32, alpha: f32) -> [u8; 4] {
    let change = |v: f32| (v + by).clamp(0.0, 1.0);
    Srgba::new(
        change(color.red),
        change(color.green),
        change(color.blue),
        alpha,
    )
    .to_u8_array()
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
    tinted(color, 0.0, smooth(-EDGE, EDGE, d))
}

/// A raised wall at distance `d`, and the shadow that it casts beside it.
pub fn soil_wall_pixel(
    d: f32,
    shadow: f32,
    wall: Srgba,
    grain: f32,
    render: &RenderConfig,
) -> [u8; 4] {
    if d > -EDGE {
        let cover = smooth(-EDGE, EDGE, d);
        let under = shade(shadow, render);
        let alpha = cover + under * (1.0 - cover);
        let light = cover / alpha.max(f32::EPSILON);
        let color = Srgba::new(wall.red * light, wall.green * light, wall.blue * light, 1.0);
        return tinted(color, grain, alpha);
    }
    tinted(Srgba::BLACK, 0.0, shade(shadow, render))
}
