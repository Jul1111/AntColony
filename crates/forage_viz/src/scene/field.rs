//! Grid textures: both pheromone fields blended in one image, and the walls
//! drawn from a distance field (glowing rim, halo, topographic lines).

use bevy::asset::RenderAssetUsages;
use bevy::color::ColorToPacked;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use forage_core::{Grid, Pheromone};

use super::palette::ActivePalette;
use super::{layer, MapScoped};
use crate::config::RenderConfig;
use crate::simulation::Sim;

/// Which pheromone fields are drawn.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PheromoneLayers {
    /// Home pheromone (laid by searching ants).
    pub home: bool,
    /// Food pheromone (laid by carrying ants).
    pub food: bool,
}

impl Default for PheromoneLayers {
    fn default() -> Self {
        Self {
            home: true,
            food: true,
        }
    }
}

/// Colors and scale used to turn pheromone levels into pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FieldColors {
    /// Color of the home field.
    pub home: LinearRgba,
    /// Color of the food field.
    pub food: LinearRgba,
    /// Level drawn at full color.
    pub intensity: f32,
}

/// sRGBA pixel for a cell holding `home` and `food` pheromone.
///
/// Each level is scaled by `intensity` and clamped to `[0, 1]`; the hue mixes
/// both colors in proportion, the opacity follows the stronger field, scaled by
/// that field's color alpha (so a translucent theme color stays translucent).
pub fn pheromone_pixel(home: f32, food: f32, colors: &FieldColors) -> [u8; 4] {
    let h = (home / colors.intensity).clamp(0.0, 1.0);
    let f = (food / colors.intensity).clamp(0.0, 1.0);
    let sum = h + f;
    if sum <= 0.0 {
        return [0; 4];
    }
    let mix = (colors.home.to_vec3() * h + colors.food.to_vec3() * f) / sum;
    let opacity = (h * colors.home.alpha).max(f * colors.food.alpha);
    let color = LinearRgba::from_vec3(mix).with_alpha(opacity);
    Color::from(color).to_srgba().to_u8_array()
}

/// Signed distance, in cells, from each cell centre to the wall boundary:
/// positive inside walls, negative outside. Chamfer approximation (1, √2).
pub fn wall_distance(walls: &Grid<bool>) -> Vec<f32> {
    let (w, h) = (walls.width(), walls.height());
    let mut inside = vec![f32::MAX; w * h];
    let mut outside = vec![f32::MAX; w * h];
    for i in 0..w * h {
        if walls.cells()[i] {
            outside[i] = 0.0;
        } else {
            inside[i] = 0.0;
        }
    }
    for field in [&mut inside, &mut outside] {
        chamfer(field, w, h);
    }
    (0..w * h)
        .map(|i| {
            if walls.cells()[i] {
                inside[i] - 0.5
            } else {
                0.5 - outside[i]
            }
        })
        .collect()
}

/// Two-pass distance transform: `field` holds 0 at sources and `MAX` elsewhere.
fn chamfer(field: &mut [f32], w: usize, h: usize) {
    const D: f32 = std::f32::consts::SQRT_2;
    let at = |x: isize, y: isize| -> Option<usize> {
        (x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h)
            .then(|| y as usize * w + x as usize)
    };
    let forward = [(-1, 0, 1.0), (0, -1, 1.0), (-1, -1, D), (1, -1, D)];
    let backward = [(1, 0, 1.0), (0, 1, 1.0), (1, 1, D), (-1, 1, D)];
    for y in 0..h as isize {
        for x in 0..w as isize {
            relax(
                field,
                at(x, y).unwrap(),
                forward
                    .iter()
                    .filter_map(|&(dx, dy, c)| at(x + dx, y + dy).map(|j| (j, c))),
            );
        }
    }
    for y in (0..h as isize).rev() {
        for x in (0..w as isize).rev() {
            relax(
                field,
                at(x, y).unwrap(),
                backward
                    .iter()
                    .filter_map(|&(dx, dy, c)| at(x + dx, y + dy).map(|j| (j, c))),
            );
        }
    }
}

fn relax(field: &mut [f32], i: usize, neighbours: impl Iterator<Item = (usize, f32)>) {
    for (j, cost) in neighbours {
        if field[j] != f32::MAX && field[j] + cost < field[i] {
            field[i] = field[j] + cost;
        }
    }
}

/// Look of the walls at signed distance `d` (cells): straight sRGBA.
pub fn wall_pixel(d: f32, color: LinearRgba, render: &RenderConfig, glow: f32) -> [u8; 4] {
    let smooth = |e0: f32, e1: f32, x: f32| {
        let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let rim = 1.0 - smooth(render.wall_rim_width * 0.5, render.wall_rim_width, d.abs());
    let (rgb, mut alpha) = if d > 0.0 {
        // Inside: dark body, lighter toward the rim, with contour lines.
        let phase = (d / render.wall_contour_spacing).fract();
        let line = 1.0 - smooth(0.0, 0.12, phase.min(1.0 - phase));
        let fade = (1.0 - d / (render.wall_contour_spacing * 4.0)).clamp(0.0, 1.0);
        let body = color.to_vec3() * 0.18;
        let contour = color.to_vec3() * 0.6;
        (body.lerp(contour, line * fade), 0.55 + 0.25 * line * fade)
    } else {
        // Outside: soft halo.
        let halo = (1.0 + d / render.wall_glow_width).clamp(0.0, 1.0);
        (color.to_vec3(), 0.35 * glow * halo * halo)
    };
    let rgb = rgb.lerp(color.to_vec3(), rim);
    alpha = alpha.max(rim);
    let out = LinearRgba::from_vec3(rgb).with_alpha(alpha);
    Color::from(out).to_srgba().to_u8_array()
}

#[derive(Resource)]
pub(super) struct PheromoneImage(Handle<Image>);

/// The walls image and what it shows.
#[derive(Resource)]
pub(super) struct WallsImage {
    handle: Handle<Image>,
    revision: u64,
}

pub(super) fn spawn(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    sim: Res<Sim>,
    render: Res<RenderConfig>,
    palette: Res<ActivePalette>,
) {
    let grid = sim.field(Pheromone::Home).grid();
    let pheromones = images.add(blank_image(grid.width(), grid.height()));
    commands.spawn((
        MapScoped,
        grid_sprite(grid, pheromones.clone(), layer::PHEROMONES),
    ));
    commands.insert_resource(PheromoneImage(pheromones));

    let walls = sim.world().walls();
    let k = render.wall_pixels_per_cell as usize;
    let floor = images.add(floor_image(walls, &render));
    commands.spawn((MapScoped, grid_sprite(walls, floor, layer::FLOOR)));
    let mut image = blank_image(walls.width() * k, walls.height() * k);
    fill_walls(&mut image, walls, &render, &palette);
    let handle = images.add(image);
    commands.spawn((MapScoped, grid_sprite(walls, handle.clone(), layer::WALLS)));
    commands.insert_resource(WallsImage {
        handle,
        revision: sim.walls_revision(),
    });
}

/// Redraws the walls when an edit, a map revert or a palette change altered them.
pub(super) fn update_walls(
    sim: Res<Sim>,
    render: Res<RenderConfig>,
    palette: Res<ActivePalette>,
    mut walls: ResMut<WallsImage>,
    mut images: ResMut<Assets<Image>>,
) {
    if walls.revision == sim.walls_revision() && !palette.is_changed() {
        return;
    }
    walls.revision = sim.walls_revision();
    if let Some(mut image) = images.get_mut(&walls.handle) {
        fill_walls(&mut image, sim.world().walls(), &render, &palette);
    }
}

fn fill_walls(
    image: &mut Image,
    walls: &Grid<bool>,
    render: &RenderConfig,
    palette: &ActivePalette,
) {
    let (w, h) = (walls.width(), walls.height());
    let k = render.wall_pixels_per_cell as usize;
    let Some(data) = image.data.as_mut() else {
        return;
    };
    if data.len() != w * k * h * k * 4 {
        return;
    }
    let distance = wall_distance(walls);
    let color = LinearRgba::from(Color::from(palette.palette.walls));
    // Bilinear sample of the distance at a point in cell coordinates (centres at +0.5).
    let sample = |x: f32, y: f32| {
        let (fx, fy) = (
            (x - 0.5).clamp(0.0, (w - 1) as f32),
            (y - 0.5).clamp(0.0, (h - 1) as f32),
        );
        let (x0, y0) = (fx.floor() as usize, fy.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
        let (tx, ty) = (fx - x0 as f32, fy - y0 as f32);
        let d = |x: usize, y: usize| distance[y * w + x];
        let top = d(x0, y0) + (d(x1, y0) - d(x0, y0)) * tx;
        let bottom = d(x0, y1) + (d(x1, y1) - d(x0, y1)) * tx;
        top + (bottom - top) * ty
    };
    let (pw, ph) = (w * k, h * k);
    for row in 0..ph {
        // Image rows go top to bottom, grid rows bottom to top.
        let y = (ph - 1 - row) as f32 / k as f32 + 0.5 / k as f32;
        for px in 0..pw {
            let x = px as f32 / k as f32 + 0.5 / k as f32;
            let pixel = wall_pixel(sample(x, y), color, render, palette.baked_glow());
            let at = (row * pw + px) * 4;
            data[at..at + 4].copy_from_slice(&pixel);
        }
    }
}

/// Faint grid lines, one pixel wide, every `render.grid_spacing` world units.
fn floor_image(walls: &Grid<bool>, render: &RenderConfig) -> Image {
    let k = render.wall_pixels_per_cell as usize;
    let (pw, ph) = (walls.width() * k, walls.height() * k);
    let mut image = blank_image(pw, ph);
    let pixel = walls.cell_size() / k as f32;
    let on_line = |p: usize| (p as f32 * pixel) % render.grid_spacing < pixel;
    let line = [255, 255, 255, 12];
    if let Some(data) = image.data.as_mut() {
        for row in 0..ph {
            for px in 0..pw {
                if on_line(px) || on_line(ph - 1 - row) {
                    let at = (row * pw + px) * 4;
                    data[at..at + 4].copy_from_slice(&line);
                }
            }
        }
    }
    image
}

pub(super) fn update_pheromones(
    sim: Res<Sim>,
    layers: Res<PheromoneLayers>,
    palette: Res<ActivePalette>,
    render: Res<RenderConfig>,
    handle: Res<PheromoneImage>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(mut image) = images.get_mut(&handle.0) else {
        return;
    };
    let colors = FieldColors {
        home: Color::from(palette.palette.home)
            .with_alpha(render.home_trail_opacity)
            .into(),
        food: Color::from(palette.palette.food).into(),
        intensity: render.pheromone_intensity,
    };
    let home = sim.field(Pheromone::Home).grid();
    let food = sim.field(Pheromone::Food).grid();
    let show = |visible: bool, value: f32| if visible { value } else { 0.0 };
    let (width, height) = (home.width(), home.height());
    let Some(data) = image.data.as_mut() else {
        return;
    };
    if data.len() != width * height * 4 {
        // The map just changed: the new image is not in place yet.
        return;
    }
    for row in 0..height {
        let y = height - 1 - row;
        for x in 0..width {
            let pixel = pheromone_pixel(
                show(layers.home, *home.get(x, y)),
                show(layers.food, *food.get(x, y)),
                &colors,
            );
            let at = (row * width + x) * 4;
            data[at..at + 4].copy_from_slice(&pixel);
        }
    }
}

fn blank_image(width: usize, height: usize) -> Image {
    Image::new_fill(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0; 4],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// A sprite covering the grid, its lower-left corner at the world origin.
fn grid_sprite<T>(grid: &Grid<T>, image: Handle<Image>, z: f32) -> impl Bundle {
    let size = Vec2::new(grid.width() as f32, grid.height() as f32) * grid.cell_size();
    (
        Sprite {
            image,
            custom_size: Some(size),
            ..default()
        },
        Transform::from_translation((size / 2.0).extend(z)),
    )
}
