//! Draws the simulation: pheromone and wall textures, nest, food sources and ants.
//!
//! Everything is placed in world units (origin at the bottom-left corner of the
//! map, y up); the camera frames the world next to the control panel.

mod ants;
mod camera;
mod field;
mod markers;

pub use ants::ant_triangle;
pub use camera::fit_world;
pub use field::{pheromone_pixel, FieldColors, PheromoneLayers};

use bevy::prelude::*;

use crate::simulation::MapChanged;

/// Entities that depend on the map (grid textures, nest): rebuilt on [`MapChanged`].
#[derive(Component)]
struct MapScoped;

/// Draw order, back to front.
mod layer {
    pub const PHEROMONES: f32 = 0.0;
    pub const WALLS: f32 = 1.0;
    pub const MARKERS: f32 = 2.0;
    pub const ANTS: f32 = 3.0;
}

/// Renders the [`crate::simulation::Sim`] resource.
///
/// Requires the `Theme`, `RenderConfig` and `UiConfig` resources.
pub struct ScenePlugin;

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PheromoneLayers>()
            .add_systems(
                Startup,
                (
                    camera::spawn,
                    field::spawn,
                    markers::spawn_nest,
                    ants::spawn,
                ),
            )
            .add_systems(
                Update,
                (despawn_map_scoped, field::spawn, markers::spawn_nest)
                    .chain()
                    .run_if(on_message::<MapChanged>),
            )
            .add_systems(
                Update,
                (
                    camera::fit,
                    field::update_pheromones,
                    field::update_walls,
                    markers::sync_nest,
                    markers::sync_food,
                    ants::update,
                ),
            );
    }
}

fn despawn_map_scoped(mut commands: Commands, scoped: Query<Entity, With<MapScoped>>) {
    for entity in &scoped {
        commands.entity(entity).despawn();
    }
}
