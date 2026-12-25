//! Grid textures: both pheromone fields blended in one image, and the walls.

use bevy::asset::RenderAssetUsages;
use bevy::color::ColorToPacked;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use forage_core::{Grid, Pheromone};

use super::{layer, MapScoped};
use crate::config::{RenderConfig, Theme};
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

#[derive(Resource)]
pub(super) struct PheromoneImage(Handle<Image>);

/// The walls image and the `Simulation::walls_revision` it shows.
#[derive(Resource)]
pub(super) struct WallsImage {
    handle: Handle<Image>,
    revision: u64,
}

pub(super) fn spawn(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    sim: Res<Sim>,
    theme: Res<Theme>,
) {
    let grid = sim.field(Pheromone::Home).grid();
    let pheromones = images.add(blank_image(grid));
    commands.spawn((
        MapScoped,
        grid_sprite(grid, pheromones.clone(), layer::PHEROMONES),
    ));
    commands.insert_resource(PheromoneImage(pheromones));

    let walls = sim.world().walls();
    let mut image = blank_image(walls);
    fill_walls(&mut image, walls, &theme);
    let handle = images.add(image);
    commands.spawn((MapScoped, grid_sprite(walls, handle.clone(), layer::WALLS)));
    commands.insert_resource(WallsImage {
        handle,
        revision: sim.walls_revision(),
    });
}

/// Redraws the walls when an edit or a map revert changed them.
pub(super) fn update_walls(
    sim: Res<Sim>,
    theme: Res<Theme>,
    mut walls: ResMut<WallsImage>,
    mut images: ResMut<Assets<Image>>,
) {
    if walls.revision == sim.walls_revision() {
        return;
    }
    walls.revision = sim.walls_revision();
    if let Some(mut image) = images.get_mut(&walls.handle) {
        fill_walls(&mut image, sim.world().walls(), &theme);
    }
}

fn fill_walls(image: &mut Image, walls: &Grid<bool>, theme: &Theme) {
    let wall = Color::from(theme.wall).to_srgba().to_u8_array();
    fill_rows(image, walls, |&blocked| if blocked { wall } else { [0; 4] });
}

pub(super) fn update_pheromones(
    sim: Res<Sim>,
    layers: Res<PheromoneLayers>,
    theme: Res<Theme>,
    render: Res<RenderConfig>,
    handle: Res<PheromoneImage>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(mut image) = images.get_mut(&handle.0) else {
        return;
    };
    let colors = FieldColors {
        home: Color::from(theme.home_pheromone).into(),
        food: Color::from(theme.food_pheromone).into(),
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
        // Image rows go top to bottom, grid rows bottom to top.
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

fn blank_image<T>(grid: &Grid<T>) -> Image {
    Image::new_fill(
        Extent3d {
            width: grid.width() as u32,
            height: grid.height() as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0; 4],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

fn fill_rows<T>(image: &mut Image, grid: &Grid<T>, pixel: impl Fn(&T) -> [u8; 4]) {
    let (width, height) = (grid.width(), grid.height());
    let Some(data) = image.data.as_mut() else {
        return;
    };
    if data.len() != width * height * 4 {
        return;
    }
    for row in 0..height {
        let y = height - 1 - row;
        for x in 0..width {
            let at = (row * width + x) * 4;
            data[at..at + 4].copy_from_slice(&pixel(grid.get(x, y)));
        }
    }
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
