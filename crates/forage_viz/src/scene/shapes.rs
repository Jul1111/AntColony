//! A vertex-colored triangle list built shape by shape: filled polygons, soft
//! halos, thick rings and arcs. Used for animated markers redrawn every frame.

use bevy::prelude::*;
use bevy::sprite_render::AlphaMode2d;

/// Material for vertex-colored meshes: white (vertex colors pass through) and
/// alpha-blended (`ColorMaterial::from(Color::WHITE)` would be opaque).
pub(super) fn vertex_color_material() -> ColorMaterial {
    ColorMaterial {
        color: Color::WHITE,
        alpha_mode: AlphaMode2d::Blend,
        ..default()
    }
}

/// Segments of a full circle.
pub(super) const CIRCLE_SEGMENTS: usize = 48;

/// Triangles waiting to be uploaded to a mesh.
#[derive(Debug, Default, Clone)]
pub struct Shapes {
    /// Vertex positions (z = 0).
    pub positions: Vec<[f32; 3]>,
    /// Linear RGBA vertex colors.
    pub colors: Vec<[f32; 4]>,
}

impl Shapes {
    /// Number of triangles.
    pub fn triangles(&self) -> usize {
        self.positions.len() / 3
    }

    fn triangle(&mut self, corners: [(Vec2, LinearRgba); 3]) {
        for (point, color) in corners {
            self.positions.push(point.extend(0.0).to_array());
            self.colors.push(color.to_f32_array());
        }
    }

    /// A filled convex polygon.
    pub fn polygon(&mut self, points: &[Vec2], color: LinearRgba) {
        for i in 1..points.len().saturating_sub(1) {
            self.triangle([
                (points[0], color),
                (points[i], color),
                (points[i + 1], color),
            ]);
        }
    }

    /// A disc fading from `color` at the centre to transparent at `radius`.
    pub fn halo(&mut self, center: Vec2, radius: f32, color: LinearRgba) {
        let edge = color.with_alpha(0.0);
        let ring = circle(center, radius, CIRCLE_SEGMENTS);
        for i in 0..ring.len() {
            let next = ring[(i + 1) % ring.len()];
            self.triangle([(center, color), (ring[i], edge), (next, edge)]);
        }
    }

    /// A closed outline of `width` around `points`.
    pub fn outline(&mut self, points: &[Vec2], width: f32, color: LinearRgba) {
        let n = points.len();
        for i in 0..n {
            self.segment(points[i], points[(i + 1) % n], width, color);
        }
    }

    /// An arc of `width` from `start` sweeping `sweep` radians counter-clockwise.
    pub fn arc(
        &mut self,
        center: Vec2,
        radius: f32,
        start: f32,
        sweep: f32,
        width: f32,
        color: LinearRgba,
    ) {
        let steps = ((sweep.abs() / std::f32::consts::TAU) * CIRCLE_SEGMENTS as f32)
            .ceil()
            .max(1.0) as usize;
        let (inner, outer) = (radius - width / 2.0, radius + width / 2.0);
        for i in 0..steps {
            let a0 = Vec2::from_angle(start + sweep * i as f32 / steps as f32);
            let a1 = Vec2::from_angle(start + sweep * (i + 1) as f32 / steps as f32);
            let quad = [
                center + a0 * inner,
                center + a0 * outer,
                center + a1 * outer,
                center + a1 * inner,
            ];
            self.polygon(&quad, color);
        }
    }

    /// A ring of `width`.
    pub fn ring(&mut self, center: Vec2, radius: f32, width: f32, color: LinearRgba) {
        self.arc(center, radius, 0.0, std::f32::consts::TAU, width, color);
    }

    fn segment(&mut self, a: Vec2, b: Vec2, width: f32, color: LinearRgba) {
        let side = (b - a).normalize_or_zero().perp() * (width / 2.0);
        self.polygon(&[a - side, b - side, b + side, a + side], color);
    }
}

/// `n` points on a circle, counter-clockwise from angle 0.
pub fn circle(center: Vec2, radius: f32, n: usize) -> Vec<Vec2> {
    (0..n)
        .map(|i| center + Vec2::from_angle(std::f32::consts::TAU * i as f32 / n as f32) * radius)
        .collect()
}

/// Corners of a regular hexagon of circumradius `size`, rotated by `rotation`.
pub fn hexagon(center: Vec2, size: f32, rotation: f32) -> [Vec2; 6] {
    std::array::from_fn(|i| {
        center
            + Vec2::from_angle(
                rotation + std::f32::consts::FRAC_PI_6 + std::f32::consts::FRAC_PI_3 * i as f32,
            ) * size
    })
}

/// Centres of a honeycomb of hexagons of circumradius `size` filling a disc of
/// `radius`, nearest the centre first.
pub fn honeycomb(radius: f32, size: f32) -> Vec<Vec2> {
    let step = Vec2::new(size * 3f32.sqrt(), size * 1.5);
    let reach = (radius / size).ceil() as i32 + 1;
    let mut cells: Vec<Vec2> = (-reach..=reach)
        .flat_map(|r| {
            (-reach..=reach)
                .map(move |q| Vec2::new(step.x * (q as f32 + r as f32 / 2.0), step.y * r as f32))
        })
        .filter(|c| c.length() + size <= radius.max(size))
        .collect();
    cells.sort_by(|a, b| a.length().total_cmp(&b.length()));
    cells
}
