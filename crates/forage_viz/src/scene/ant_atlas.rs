//! Ant sprites drawn by code: a texture atlas of walk frames, generated at
//! startup and again when the palette changes.
//!
//! Layout: `FRAMES` columns (a tripod-gait walk cycle) by two rows (row 0 a
//! plain ant, row 1 an ant carrying a crumb). Each frame is a square of
//! `frame_pixels`, the ant pointing right (+x), with a soft halo baked in and
//! mipmaps so legs do not shimmer when ants are small on screen.

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// Walk frames per cycle.
pub const FRAMES: usize = 6;
/// Atlas rows: plain, carrying.
pub const ROWS: usize = 2;
/// Sprite units per frame side; shapes below are drawn in these units.
const FRAME_UNITS: f32 = 48.0;
/// From the tip of the abdomen (x = -16) to the front of the head (x = 13).
const BODY_UNITS: f32 = 29.0;
/// Smallest mip level kept, in pixels per frame (smaller levels blend frames).
const SMALLEST_MIP: usize = 4;
/// Halo blur radius, in sprite units.
const HALO_UNITS: f32 = 3.0;

/// Colors of the sprites.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AntColors {
    /// Body, legs and antennae.
    pub body: Srgba,
    /// Crumb carried in the mandibles.
    pub crumb: Srgba,
    /// Halo strength, 0 to 1.
    pub glow: f32,
}

/// Side of the square quad drawn for an ant whose body is `ant_length` long.
pub fn quad_side(ant_length: f32) -> f32 {
    ant_length * FRAME_UNITS / BODY_UNITS
}

/// Corners of an ant quad (bottom-left, bottom-right, top-right, top-left in the
/// ant's own frame), centred on `position` and rotated to `heading`.
pub fn ant_quad(position: Vec2, heading: f32, side: f32) -> [Vec2; 4] {
    let half = side / 2.0;
    let rotation = Vec2::from_angle(heading);
    [(-half, -half), (half, -half), (half, half), (-half, half)]
        .map(|(x, y)| position + rotation.rotate(Vec2::new(x, y)))
}

/// UV rectangle `(min, max)` of a frame; v grows downward.
pub fn frame_uv(frame: usize, row: usize) -> (Vec2, Vec2) {
    let size = Vec2::new(1.0 / FRAMES as f32, 1.0 / ROWS as f32);
    let min = Vec2::new(frame as f32, row as f32) * size;
    (min, min + size)
}

/// Walk frame of the ant at `index` after `time` seconds of simulation at
/// `speed` world units per second, one gait cycle every `stride` units. Each
/// ant gets its own offset so the colony does not march in step.
pub fn walk_frame(time: f64, speed: f32, stride: f32, index: usize) -> usize {
    let offset = (index as f64 * 0.618_034).fract();
    let cycles = time * f64::from(speed / stride) + offset;
    ((cycles.fract() * FRAMES as f64) as usize).min(FRAMES - 1)
}

/// The atlas image, with mipmaps and a trilinear sampler.
pub fn ant_atlas(colors: AntColors, frame_pixels: usize) -> Image {
    let (width, height) = (frame_pixels * FRAMES, frame_pixels * ROWS);
    let mut base = vec![[0.0f32; 4]; width * height];
    for row in 0..ROWS {
        for frame in 0..FRAMES {
            draw_frame(&mut base, width, frame_pixels, frame, row, &colors);
        }
    }
    let mut levels = vec![base];
    let (mut w, mut h, mut frame) = (width, height, frame_pixels);
    while frame / 2 >= SMALLEST_MIP {
        let next = downsample(levels.last().expect("at least the base level"), w, h);
        levels.push(next);
        (w, h, frame) = (w / 2, h / 2, frame / 2);
    }
    let level_count = levels.len() as u32;
    let data: Vec<u8> = levels
        .iter()
        .flatten()
        .flat_map(|&[r, g, b, a]| [r, g, b, a].map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8))
        .collect();
    let first = width * height * 4;
    let mut image = Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data[..first].to_vec(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = level_count;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor::linear());
    image
}

/// Draws one frame into `pixels` (straight sRGBA in 0..1, row-major, top row first).
fn draw_frame(
    pixels: &mut [[f32; 4]],
    width: usize,
    size: usize,
    frame: usize,
    row: usize,
    colors: &AntColors,
) {
    let scale = size as f32 / FRAME_UNITS;
    let swing = (frame as f32 / FRAMES as f32 * TAU).sin() * 0.45;
    let shapes = ant_shapes(swing, row == 1);
    let (ox, oy) = (frame * size, row * size);
    let body = colors.body;
    let mut local = vec![[0.0f32; 4]; size * size];
    for py in 0..size {
        for px in 0..size {
            // Pixel centre in sprite units, origin at the frame centre, y up.
            let p = Vec2::new(
                (px as f32 + 0.5) / scale - FRAME_UNITS / 2.0,
                FRAME_UNITS / 2.0 - (py as f32 + 0.5) / scale,
            );
            let mut out = [0.0f32; 4];
            for shape in &shapes {
                let coverage = (0.5 - shape.distance(p) * scale).clamp(0.0, 1.0);
                if coverage > 0.0 {
                    let (color, alpha) = match shape.paint {
                        Paint::Legs => (body, 0.85),
                        Paint::Body => (body, 1.0),
                        Paint::Crumb => (colors.crumb, 1.0),
                    };
                    over(
                        &mut out,
                        [color.red, color.green, color.blue, alpha * coverage],
                    );
                }
            }
            local[py * size + px] = out;
        }
    }
    // Halo: blurred coverage, in the body color, under the ant.
    let radius = (HALO_UNITS * scale).round().max(1.0) as isize;
    let blurred = blur_alpha(&local, size, radius);
    for py in 0..size {
        for px in 0..size {
            let halo = blurred[py * size + px] * 0.55 * colors.glow;
            let mut out = [body.red, body.green, body.blue, halo];
            over(&mut out, local[py * size + px]);
            pixels[(oy + py) * width + ox + px] = out;
        }
    }
}

/// Straight-alpha "source over destination".
fn over(dst: &mut [f32; 4], src: [f32; 4]) {
    let a = src[3] + dst[3] * (1.0 - src[3]);
    if a <= 0.0 {
        return;
    }
    for i in 0..3 {
        dst[i] = (src[i] * src[3] + dst[i] * dst[3] * (1.0 - src[3])) / a;
    }
    dst[3] = a;
}

/// Box blur of the alpha channel, `radius` pixels, clamped to the frame.
fn blur_alpha(pixels: &[[f32; 4]], size: usize, radius: isize) -> Vec<f32> {
    let pass = |src: &[f32], horizontal: bool| -> Vec<f32> {
        let mut dst = vec![0.0; size * size];
        for y in 0..size as isize {
            for x in 0..size as isize {
                let mut sum = 0.0;
                for k in -radius..=radius {
                    let (sx, sy) = if horizontal { (x + k, y) } else { (x, y + k) };
                    if (0..size as isize).contains(&sx) && (0..size as isize).contains(&sy) {
                        sum += src[sy as usize * size + sx as usize];
                    }
                }
                dst[y as usize * size + x as usize] = sum / (2 * radius + 1) as f32;
            }
        }
        dst
    };
    let alpha: Vec<f32> = pixels.iter().map(|p| p[3]).collect();
    pass(&pass(&alpha, true), false)
}

/// Halves an image; colors are averaged weighted by alpha.
fn downsample(src: &[[f32; 4]], width: usize, height: usize) -> Vec<[f32; 4]> {
    let (w, h) = (width / 2, height / 2);
    let mut dst = vec![[0.0f32; 4]; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut sum = [0.0f32; 4];
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let p = src[(2 * y + dy) * width + 2 * x + dx];
                for i in 0..3 {
                    sum[i] += p[i] * p[3];
                }
                sum[3] += p[3];
            }
            let a = sum[3];
            dst[y * w + x] = if a > 0.0 {
                [sum[0] / a, sum[1] / a, sum[2] / a, a / 4.0]
            } else {
                [0.0; 4]
            };
        }
    }
    dst
}

#[derive(Clone, Copy)]
enum Paint {
    Legs,
    Body,
    Crumb,
}

#[derive(Clone, Copy)]
enum Geometry {
    /// Centre and radii.
    Ellipse(Vec2, Vec2),
    /// Segment ends and half width.
    Capsule(Vec2, Vec2, f32),
}

#[derive(Clone, Copy)]
struct Shape {
    geometry: Geometry,
    paint: Paint,
}

impl Shape {
    /// Approximate signed distance, in sprite units.
    fn distance(&self, p: Vec2) -> f32 {
        match self.geometry {
            Geometry::Ellipse(c, r) => (((p - c) / r).length() - 1.0) * r.min_element(),
            Geometry::Capsule(a, b, half) => {
                let ab = b - a;
                let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
                (p - (a + ab * t)).length() - half
            }
        }
    }
}

/// The ant at walk phase `swing`, back to front: legs, antennae, body, crumb.
fn ant_shapes(swing: f32, carrying: bool) -> Vec<Shape> {
    let capsule = |a: Vec2, b: Vec2, width: f32| Shape {
        geometry: Geometry::Capsule(a, b, width / 2.0),
        paint: Paint::Legs,
    };
    let mut shapes = Vec::new();
    // Three pairs of legs in an alternating tripod gait.
    for (k, x) in [-5.0f32, 0.0, 5.0].into_iter().enumerate() {
        let spread = k as f32 - 1.0;
        for side in [-1.0f32, 1.0] {
            let phase = if k % 2 == 0 { 1.0 } else { -1.0 } * side * swing;
            let hip = Vec2::new(x, 0.0);
            let knee = Vec2::new(x + phase.sin() * 4.0 + spread * 1.5, side * 7.0);
            let foot = Vec2::new(knee.x + spread * 3.5 + phase.sin() * 3.0, side * 11.0);
            shapes.push(capsule(hip, knee, 1.6));
            shapes.push(capsule(knee, foot, 1.6));
        }
    }
    // Antennae: quadratic curves, as three segments each.
    for side in [-1.0f32, 1.0] {
        let (a, c, b) = (
            Vec2::new(11.0, side * 1.2),
            Vec2::new(15.0, side * (4.0 + swing)),
            Vec2::new(18.0, side * (6.0 + swing * 2.0)),
        );
        let at = |t: f32| a * (1.0 - t) * (1.0 - t) + c * 2.0 * t * (1.0 - t) + b * t * t;
        for i in 0..3 {
            shapes.push(capsule(at(i as f32 / 3.0), at((i + 1) as f32 / 3.0), 1.1));
        }
    }
    let ellipse = |x: f32, rx: f32, ry: f32, paint| Shape {
        geometry: Geometry::Ellipse(Vec2::new(x, 0.0), Vec2::new(rx, ry)),
        paint,
    };
    shapes.push(ellipse(-9.0, 7.0, 4.8, Paint::Body)); // abdomen
    shapes.push(ellipse(1.0, 4.2, 2.6, Paint::Body)); // thorax
    shapes.push(ellipse(9.5, 3.6, 3.4, Paint::Body)); // head
    if carrying {
        shapes.push(ellipse(15.5, 3.4, 3.4, Paint::Crumb));
    }
    shapes
}
