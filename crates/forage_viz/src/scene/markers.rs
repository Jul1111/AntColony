//! Nest and food sources, redrawn every frame in one mesh.
//!
//! - Food: a honeycomb of pulsing crystals on a soft halo. Outer crystals vanish
//!   first as the source empties; a ring shows the amount left.
//! - Nest: rings expanding outward, a rotating dashed circle and a hexagonal core.
//!
//! On card and flat grounds: a drop that shrinks, and a hole.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use forage_core::{FoodSource, Nest};

use super::layer;
use super::palette::ActivePalette;
use super::shapes::{circle, hexagon, honeycomb, Shapes, CIRCLE_SEGMENTS};
use crate::config::RenderConfig;
use crate::simulation::Sim;

/// Number of dashes of the nest's rotating circle.
const NEST_DASHES: usize = 12;

#[derive(Component)]
pub(super) struct MarkerMesh(Handle<Mesh>);

pub(super) fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    // Starts as one degenerate triangle: the renderer rejects meshes without vertices.
    let mesh = meshes.add(
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; 3])
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32; 4]; 3]),
    );
    commands.spawn((
        MarkerMesh(mesh.clone()),
        Mesh2d(mesh),
        MeshMaterial2d(materials.add(super::shapes::vertex_color_material())),
        Transform::from_xyz(0.0, 0.0, layer::MARKERS),
        NoFrustumCulling,
    ));
}

/// Rebuilds the marker mesh. Animations follow real time, so they keep moving
/// while the simulation is paused.
pub(super) fn update(
    sim: Res<Sim>,
    palette: Res<ActivePalette>,
    render: Res<RenderConfig>,
    time: Res<Time<Real>>,
    view: Single<&MarkerMesh>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Some(mut mesh) = meshes.get_mut(&view.0) else {
        return;
    };
    let t = time.elapsed_secs();
    let mut shapes = Shapes::default();
    let food = LinearRgba::from(Color::from(palette.palette.food));
    for source in &sim.world().food {
        let richness = sim.params().pheromones.richness(source.sugar);
        let opacity = render.poor_food_opacity.lerp(1.0, richness);
        let food = food.with_alpha(food.alpha * opacity);
        if palette.glows() {
            draw_food(&mut shapes, source, food, &render, palette.baked_glow(), t);
        } else {
            draw_drop(&mut shapes, source, food);
        }
    }
    let nest = LinearRgba::from(Color::from(palette.palette.nest));
    let hole = &sim.world().nest;
    if palette.glows() {
        draw_nest(&mut shapes, hole, nest, &render, palette.baked_glow(), t);
    } else {
        draw_hole(&mut shapes, hole, nest);
    }
    if shapes.triangles() == 0 {
        shapes.positions = vec![[0.0; 3]; 3];
        shapes.colors = vec![[0.0; 4]; 3];
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, shapes.positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, shapes.colors);
}

/// `color` at `opacity` times its own.
fn faded(color: LinearRgba, opacity: f32) -> LinearRgba {
    color.with_alpha(color.alpha * opacity)
}

/// Appends one food source.
pub fn draw_food(
    shapes: &mut Shapes,
    source: &FoodSource,
    color: LinearRgba,
    render: &RenderConfig,
    glow: f32,
    t: f32,
) {
    let ratio = source.fill_ratio();
    let center = source.position;
    let size = render.food_crystal_size;
    shapes.halo(
        center,
        source.radius * 1.6,
        faded(color, 0.25 * glow * (0.4 + ratio)),
    );
    let cells = honeycomb(source.radius, size);
    let shown = (cells.len() as f32 * ratio).ceil() as usize;
    for (i, cell) in cells.iter().take(shown).enumerate() {
        let pulse = 0.55 + 0.45 * (t * render.pulse_speed + i as f32 * 1.7).sin();
        let corners = hexagon(center + *cell, size * 0.86, 0.0);
        shapes.polygon(&corners, faded(color, 0.2 + 0.35 * pulse));
        shapes.outline(&corners, size * 0.16, faded(color, 0.7 + 0.3 * pulse));
    }
    let ring = source.radius + size * 1.4;
    shapes.ring(center, ring, size * 0.45, faded(color, 0.2));
    shapes.arc(center, ring, FRAC_PI_2, -ratio * TAU, size * 0.55, color);
}

/// Appends a food source as a drop: its area is the amount left, in a thin circle of
/// its first size.
pub fn draw_drop(shapes: &mut Shapes, source: &FoodSource, color: LinearRgba) {
    let (center, radius) = (source.position, source.radius);
    let left = radius * source.fill_ratio().max(0.0).sqrt();
    shapes.polygon(&circle(center, left, CIRCLE_SEGMENTS), faded(color, 0.9));
    shapes.ring(center, radius, radius * 0.06, faded(color, 0.45));
}

/// Appends the nest as the hole where ants come out.
pub fn draw_hole(shapes: &mut Shapes, nest: &Nest, color: LinearRgba) {
    let (center, radius) = (nest.position, nest.radius);
    shapes.polygon(&circle(center, radius * 0.55, CIRCLE_SEGMENTS), color);
    shapes.ring(center, radius * 0.96, radius * 0.08, color);
}

/// Appends the nest.
pub fn draw_nest(
    shapes: &mut Shapes,
    nest: &Nest,
    color: LinearRgba,
    render: &RenderConfig,
    glow: f32,
    t: f32,
) {
    let (center, radius) = (nest.position, nest.radius);
    let width = radius * 0.08;
    shapes.halo(center, radius * 1.5, color.with_alpha(0.22 * glow));
    for k in 0..2 {
        let p = (t / render.nest_ring_period + k as f32 * 0.5).fract();
        shapes.ring(
            center,
            radius * (1.0 + 0.9 * p),
            width,
            color.with_alpha(0.8 * (1.0 - p)),
        );
    }
    let dash = TAU / NEST_DASHES as f32;
    let spin = -t * 0.4;
    for i in 0..NEST_DASHES {
        shapes.arc(
            center,
            radius * 0.95,
            spin + dash * i as f32,
            dash * 0.55,
            width,
            color,
        );
    }
    let core = hexagon(center, radius * 0.5, t * 0.3);
    shapes.polygon(&core, color.with_alpha(0.35));
    shapes.outline(&core, width * 1.1, color);
}
