//! Small pictures of maps for the map selection page.

use forage_core::{Map, Vec2};

/// Smallest radius of the nest and food sources, in pixels, so they stay visible.
const MIN_MARKER_PIXELS: f32 = 3.0;

/// Opacity of the inside of walls that stand on the floor.
pub const WALL_OPACITY: f32 = 0.35;

/// Colors of a preview, as sRGB bytes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PreviewColors {
    /// Floor.
    pub background: [u8; 3],
    /// Walls.
    pub walls: [u8; 3],
    /// Opacity of the inside of walls, 0 to 1; their outline is opaque.
    pub wall_opacity: f32,
    /// The nest.
    pub nest: [u8; 3],
    /// Food sources.
    pub food: [u8; 3],
}

/// An opaque RGB picture, top row first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preview {
    /// Width, in pixels.
    pub width: usize,
    /// Height, in pixels.
    pub height: usize,
    /// Pixels, row by row.
    pub pixels: Vec<[u8; 3]>,
}

/// Draws `map` at the largest size that fits in `max_width` × `max_height` pixels.
pub fn draw(map: &Map, colors: &PreviewColors, max_width: usize, max_height: usize) -> Preview {
    // World units per pixel. A map that cannot be simulated may have any size.
    let unit = (map.width / max_width as f32).max(map.height / max_height as f32);
    let pixels_for = |length: f32, max: usize| ((length / unit).round() as usize).clamp(1, max);
    let width = pixels_for(map.width, max_width);
    let height = pixels_for(map.height, max_height);

    let point =
        |x: usize, y: usize| Vec2::new(x as f32 + 0.5, (height - 1 - y) as f32 + 0.5) * unit;
    let walls: Vec<bool> = (0..width * height)
        .map(|i| {
            let point = point(i % width, i / width);
            map.walls.iter().any(|shape| shape.contains(point))
        })
        .collect();
    let is_wall = |x: usize, y: usize| walls[y * width + x];
    let is_edge = |x: usize, y: usize| {
        (x > 0 && !is_wall(x - 1, y))
            || (x + 1 < width && !is_wall(x + 1, y))
            || (y > 0 && !is_wall(x, y - 1))
            || (y + 1 < height && !is_wall(x, y + 1))
    };
    let inside = |point: Vec2, center: Vec2, radius: f32| {
        point.distance(center) <= radius.max(MIN_MARKER_PIXELS * unit)
    };
    let pixels = (0..width * height)
        .map(|i| {
            let (x, y) = (i % width, i / width);
            let point = point(x, y);
            if inside(point, map.nest.position, map.nest.radius) {
                colors.nest
            } else if map.food.iter().any(|f| inside(point, f.position, f.radius)) {
                colors.food
            } else if !is_wall(x, y) {
                colors.background
            } else if is_edge(x, y) {
                colors.walls
            } else {
                mix(colors.background, colors.walls, colors.wall_opacity)
            }
        })
        .collect();
    Preview {
        width,
        height,
        pixels,
    }
}

fn mix(from: [u8; 3], to: [u8; 3], t: f32) -> [u8; 3] {
    std::array::from_fn(|i| {
        let (from, to) = (f32::from(from[i]), f32::from(to[i]));
        (from + (to - from) * t).round() as u8
    })
}
