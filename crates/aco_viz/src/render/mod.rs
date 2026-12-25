//! Draws the scene: pheromone trails, best tour, cities and ants.

mod actors;
mod lines;
mod trails;
mod transform;

pub use actors::{AntSprite, City};
pub use lines::LineBatch;
pub use trails::{BestTourMesh, PheromoneMesh};
pub use transform::SceneTransform;

use bevy::prelude::*;

use crate::simulation::SimSet;

/// Draw order (camera-space z). Higher is drawn on top.
pub mod layers {
    /// Pheromone edges.
    pub const PHEROMONES: f32 = 0.0;
    /// Best tour, above pheromones.
    pub const BEST_TOUR: f32 = 1.0;
    /// Cities.
    pub const CITIES: f32 = 2.0;
    /// Ants, on top.
    pub const ANTS: f32 = 3.0;
}

/// Systems updating scene entities, ordered after the simulation advanced.
#[derive(Debug, Clone, PartialEq, Eq, Hash, SystemSet)]
pub struct RenderSet;

/// Renders the colony with meshes and materials.
pub struct RenderPlugin;

impl Plugin for RenderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SceneTransform>()
            .configure_sets(Update, RenderSet.after(SimSet::Advance))
            .add_systems(
                Startup,
                (spawn_camera, spawn_trails, actors::init_actor_assets),
            )
            .add_systems(
                Update,
                (
                    transform::update_scene_transform,
                    (actors::sync_cities, actors::sync_ants),
                    (
                        trails::update_pheromones,
                        trails::update_best_tour,
                        actors::place_cities,
                        actors::move_ants,
                        actors::fade_ants,
                    ),
                )
                    .chain()
                    .in_set(RenderSet),
            );
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn spawn_trails(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    // White material: the vertex colors written by `LineBatch` carry the color.
    let material = materials.add(ColorMaterial {
        color: Color::WHITE,
        alpha_mode: bevy::sprite_render::AlphaMode2d::Blend,
        ..default()
    });
    commands.spawn((
        PheromoneMesh,
        Mesh2d(meshes.add(LineBatch::empty_mesh())),
        MeshMaterial2d(material.clone()),
        Transform::from_xyz(0.0, 0.0, layers::PHEROMONES),
        Visibility::Hidden,
    ));
    commands.spawn((
        BestTourMesh,
        Mesh2d(meshes.add(LineBatch::empty_mesh())),
        MeshMaterial2d(material),
        Transform::from_xyz(0.0, 0.0, layers::BEST_TOUR),
        Visibility::Hidden,
    ));
}
