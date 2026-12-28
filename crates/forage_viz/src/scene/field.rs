//! Grid textures: the floor, the pheromone trail, and the walls drawn from a
//! distance field (glowing rim, halo and topographic lines, or card).

use bevy::asset::RenderAssetUsages;
use bevy::color::ColorToPacked;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::tasks::{ComputeTaskPool, TaskPool};
use forage_core::Grid;

use super::ground::{card_wall_pixel, pixel as srgb_pixel, shade, smooth};
use super::palette::ActivePalette;
use super::{layer, MapScoped};
use crate::config::{Ground, RenderConfig};
use crate::simulation::Sim;
use crate::traffic::{GroundLayer, Traffic};

/// sRGBA pixel of a trail cell: `color`, more and more opaque with `level`, 63 %
/// at `intensity`. Levels have no upper limit: busy trails stay distinct.
pub fn trail_pixel(level: f32, color: LinearRgba, intensity: f32) -> [u8; 4] {
    if level <= 0.0 {
        return [0; 4];
    }
    let opacity = 1.0 - (-level / intensity).exp();
    Color::from(color.with_alpha(color.alpha * opacity))
        .to_srgba()
        .to_u8_array()
}

/// sRGBA pixel of a cell that ants entered `entered` times, when the busiest one was `most`
/// times. The scale is logarithmic: a few ants show beside thousands. A higher `contrast`
/// makes quiet places fainter; `opacity` is that of the busiest cell.
pub fn traffic_pixel(
    entered: u32,
    most: u32,
    color: LinearRgba,
    contrast: f32,
    opacity: f32,
) -> [u8; 4] {
    if entered == 0 {
        return [0; 4];
    }
    let scale = |count: u32| (1.0 + count as f32).ln();
    let busy = scale(entered) / scale(most.max(entered));
    let opacity = opacity * busy.powf(contrast);
    Color::from(color.with_alpha(color.alpha * opacity))
        .to_srgba()
        .to_u8_array()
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

/// The images that depend on the walls, and what they show.
#[derive(Resource)]
pub(super) struct WallsImage {
    handle: Handle<Image>,
    floor: Handle<Image>,
    shadow: Handle<Image>,
    revision: u64,
}

pub(super) fn spawn(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    sim: Res<Sim>,
    render: Res<RenderConfig>,
    palette: Res<ActivePalette>,
) {
    let grid = sim.trail().grid();
    let pheromones = images.add(blank_image(grid.width(), grid.height()));
    commands.spawn((
        MapScoped,
        grid_sprite(grid, pheromones.clone(), layer::PHEROMONES),
    ));
    commands.insert_resource(PheromoneImage(pheromones));

    let walls = sim.world().walls();
    let distance = Distance::new(walls);
    let shadow = images.add(shadow_image(&distance, &render, &palette));
    let around = 2.0 * shadow_reach(&render) as f32 * walls.cell_size();
    let mut under = grid_sprite(walls, shadow.clone(), layer::SHADOW);
    under.0.custom_size = under.0.custom_size.map(|size| size + around);
    commands.spawn((MapScoped, under));
    let floor = images.add(floor_image(walls, &render, &palette));
    commands.spawn((MapScoped, grid_sprite(walls, floor.clone(), layer::FLOOR)));
    let handle = images.add(walls_image(&distance, &render, &palette));
    commands.spawn((MapScoped, grid_sprite(walls, handle.clone(), layer::WALLS)));
    commands.insert_resource(WallsImage {
        handle,
        floor,
        shadow,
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
    let grid = sim.world().walls();
    let distance = Distance::new(grid);
    if let Some(mut image) = images.get_mut(&walls.handle) {
        *image = walls_image(&distance, &render, &palette);
    }
    if let Some(mut image) = images.get_mut(&walls.shadow) {
        *image = shadow_image(&distance, &render, &palette);
    }
    if palette.is_changed() {
        if let Some(mut image) = images.get_mut(&walls.floor) {
            *image = floor_image(grid, &render, &palette);
        }
    }
}

/// The distance to the walls of a grid, at any point.
struct Distance {
    cells: Vec<f32>,
    width: usize,
    height: usize,
}

impl Distance {
    fn new(walls: &Grid<bool>) -> Self {
        Self {
            cells: wall_distance(walls),
            width: walls.width(),
            height: walls.height(),
        }
    }

    /// Bilinear sample at a point in cell coordinates (centres at +0.5).
    fn at(&self, x: f32, y: f32) -> f32 {
        let (w, h) = (self.width, self.height);
        let (fx, fy) = (
            (x - 0.5).clamp(0.0, (w - 1) as f32),
            (y - 0.5).clamp(0.0, (h - 1) as f32),
        );
        let (x0, y0) = (fx.floor() as usize, fy.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
        let (tx, ty) = (fx - x0 as f32, fy - y0 as f32);
        let d = |x: usize, y: usize| self.cells[y * w + x];
        let top = d(x0, y0) + (d(x1, y0) - d(x0, y0)) * tx;
        let bottom = d(x0, y1) + (d(x1, y1) - d(x0, y1)) * tx;
        top + (bottom - top) * ty
    }

    /// The same where the outside of the grid counts as walls.
    fn enclosed(&self, x: f32, y: f32) -> f32 {
        let beyond = |v: f32, size: usize| (-v).max(v - size as f32);
        self.at(x, y)
            .max(beyond(x, self.width))
            .max(beyond(y, self.height))
    }
}

/// An image of `width` x `height` cells, `k` pixels per cell. `pixel` gets the column
/// and line of each pixel, from the bottom left, and its centre in cells.
///
/// Lines are drawn on every core: the walls are drawn again at each stamp of the brush.
fn cell_image(
    width: usize,
    height: usize,
    k: usize,
    pixel: impl Fn(usize, usize, Vec2) -> [u8; 4] + Sync,
) -> Image {
    let (pw, ph) = (width * k, height * k);
    let mut image = blank_image(pw, ph);
    let Some(data) = image.data.as_mut() else {
        return image;
    };
    let pool = ComputeTaskPool::get_or_init(TaskPool::default);
    let pixel = &pixel;
    pool.scope(|scope| {
        // One task per line of cells.
        for (line, row) in data.chunks_exact_mut(k * pw * 4).enumerate() {
            scope.spawn(async move {
                for (i, out) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                    // Image rows go top to bottom, grid rows bottom to top.
                    let (px, py) = (i % pw, ph - 1 - (line * k + i / pw));
                    let centre = (Vec2::new(px as f32, py as f32) + 0.5) / k as f32;
                    *out = pixel(px, py, centre);
                }
            });
        }
    });
    image
}

fn walls_image(distance: &Distance, render: &RenderConfig, palette: &ActivePalette) -> Image {
    let color = palette.walls();
    let (linear, srgb) = (LinearRgba::from(color), color.to_srgba());
    let k = render.wall_pixels_per_cell as usize;
    cell_image(distance.width, distance.height, k, |_, _, p| {
        let d = distance.at(p.x, p.y);
        // The light comes from the top of the map.
        let shadow = distance.at(p.x, p.y + render.shadow_offset);
        match palette.palette.ground {
            Ground::Glow => wall_pixel(d, linear, render, palette.baked_glow()),
            Ground::Card => card_wall_pixel(d, shadow, srgb, render),
        }
    })
}

/// How far around the map the shadow of the card is drawn, in cells.
pub(crate) fn shadow_reach(render: &RenderConfig) -> usize {
    (render.shadow_offset + render.shadow_blur).ceil() as usize
}

/// The shadow of the card on the bench, around the map.
fn shadow_image(distance: &Distance, render: &RenderConfig, palette: &ActivePalette) -> Image {
    let reach = shadow_reach(render);
    let (width, height) = (distance.width + 2 * reach, distance.height + 2 * reach);
    let k = render.wall_pixels_per_cell as usize;
    if palette.palette.ground != Ground::Card {
        // Same size: a sprite keeps showing its old image when the size changes.
        return blank_image(width * k, height * k);
    }
    cell_image(width, height, k, |_, _, p| {
        let p = p - reach as f32;
        let depth = -distance.enclosed(p.x, p.y + render.shadow_offset);
        srgb_pixel(Srgba::BLACK, shade(depth, render))
    })
}

/// Card; else faint grid lines, one pixel wide, every `render.grid_spacing`
/// world units.
fn floor_image(walls: &Grid<bool>, render: &RenderConfig, palette: &ActivePalette) -> Image {
    let k = render.wall_pixels_per_cell as usize;
    let floor = palette.floor().to_srgba();
    let pixel = walls.cell_size() / k as f32;
    let on_line = |p: usize| (p as f32 * pixel) % render.grid_spacing < pixel;
    cell_image(
        walls.width(),
        walls.height(),
        k,
        |px, py, _| match palette.palette.ground {
            Ground::Glow if on_line(px) || on_line(py) => [255, 255, 255, 12],
            Ground::Glow => [0; 4],
            Ground::Card => srgb_pixel(floor, 1.0),
        },
    )
}

/// Draws what the [`GroundLayer`] shows.
pub(super) fn update_ground(
    sim: Res<Sim>,
    layer: Res<GroundLayer>,
    traffic: Res<Traffic>,
    palette: Res<ActivePalette>,
    render: Res<RenderConfig>,
    handle: Res<PheromoneImage>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(mut image) = images.get_mut(&handle.0) else {
        return;
    };
    let color = LinearRgba::from(match *layer {
        GroundLayer::Traffic => palette.palette.ants.into(),
        GroundLayer::Trail | GroundLayer::Nothing => palette.palette.trail_color(),
    });
    let entered = traffic.entered();
    let trail = sim.trail().grid();
    let (width, height) = (trail.width(), trail.height());
    let Some(data) = image.data.as_mut() else {
        return;
    };
    if data.len() != width * height * 4 {
        // The map just changed: the new image is not in place yet.
        return;
    }
    if (entered.width(), entered.height()) != (width, height) {
        // Nor are the counts.
        return;
    }
    for row in 0..height {
        let y = height - 1 - row;
        for x in 0..width {
            let pixel = match *layer {
                GroundLayer::Trail => {
                    trail_pixel(*trail.get(x, y), color, render.pheromone_intensity)
                }
                GroundLayer::Traffic => traffic_pixel(
                    *entered.get(x, y),
                    traffic.most(),
                    color,
                    render.traffic_contrast,
                    render.traffic_opacity,
                ),
                GroundLayer::Nothing => [0; 4],
            };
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
fn grid_sprite<T>(grid: &Grid<T>, image: Handle<Image>, z: f32) -> (Sprite, Transform) {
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
