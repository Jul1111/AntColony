//! Draws the simulation: pheromone and wall textures, nest, food sources and ants.
//!
//! Everything is placed in world units (origin at the bottom-left corner of the
//! map, y up); the camera frames the world next to the control panel.

mod ant_atlas;
mod ants;
mod camera;
mod field;
mod markers;
mod palette;
mod shapes;

pub use ant_atlas::{
    ant_atlas, ant_quad, frame_uv, quad_side, walk_frame, AntColors, FRAMES, ROWS,
};
pub use camera::{bloom_intensity, fit_world, frame_view};
pub use field::{pheromone_pixel, wall_distance, wall_pixel, FieldColors, PheromoneLayers};
pub use markers::{draw_food, draw_nest};
pub use palette::{background, ActivePalette};
pub use shapes::{hexagon, honeycomb, Shapes};

use bevy::prelude::*;

use crate::simulation::MapChanged;

/// Entities that depend on the map (grid textures, nest): rebuilt on [`MapChanged`].
#[derive(Component)]
struct MapScoped;

/// Draw order, back to front.
mod layer {
    pub const FLOOR: f32 = -1.0;
    pub const PHEROMONES: f32 = 0.0;
    pub const WALLS: f32 = 1.0;
    pub const MARKERS: f32 = 2.0;
    pub const ANTS: f32 = 3.0;
}

/// Renders the [`crate::simulation::Sim`] resource.
///
/// Requires the `Theme`, `RenderConfig` and `UiConfig` resources; inserts
/// [`ActivePalette`] (from `[theme] palette`) and the matching `ClearColor`.
pub struct ScenePlugin;

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        let palette = ActivePalette::from_config(
            app.world().resource::<crate::config::Theme>(),
            app.world().resource::<crate::config::RenderConfig>(),
        );
        app.insert_resource(ClearColor(palette.background()))
            .insert_resource(palette)
            .init_resource::<PheromoneLayers>()
            .add_systems(
                Startup,
                (camera::spawn, field::spawn, markers::spawn, ants::spawn),
            )
            .add_systems(
                Update,
                (despawn_map_scoped, field::spawn)
                    .chain()
                    .run_if(on_message::<MapChanged>),
            )
            .add_systems(
                Update,
                (
                    camera::fit,
                    camera::sync_effects,
                    field::update_pheromones,
                    field::update_walls,
                    markers::update,
                    palette::apply_background,
                    ants::update,
                    ants::update_atlas,
                ),
            );
    }
}

fn despawn_map_scoped(mut commands: Commands, scoped: Query<Entity, With<MapScoped>>) {
    for entity in &scoped {
        commands.entity(entity).despawn();
    }
}
