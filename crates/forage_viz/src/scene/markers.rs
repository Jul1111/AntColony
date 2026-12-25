//! Nest and food sources, drawn as discs. A source fades as it empties.

use bevy::prelude::*;

use super::{layer, MapScoped};
use crate::config::{RenderConfig, Theme};
use crate::simulation::Sim;

/// A disc showing the food source at this index of `World::food` and position.
#[derive(Component)]
pub(super) struct FoodView {
    index: usize,
    position: Vec2,
}

/// The nest disc.
#[derive(Component)]
pub(super) struct NestView;

pub(super) fn spawn_nest(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    sim: Res<Sim>,
    theme: Res<Theme>,
) {
    let nest = &sim.world().nest;
    commands.spawn((
        MapScoped,
        NestView,
        Mesh2d(meshes.add(Circle::new(nest.radius))),
        MeshMaterial2d(materials.add(Color::from(theme.nest))),
        Transform::from_translation(nest.position.extend(layer::MARKERS)),
    ));
}

/// Follows the nest when it is moved.
pub(super) fn sync_nest(sim: Res<Sim>, mut nest: Single<&mut Transform, With<NestView>>) {
    let position = sim.world().nest.position;
    if nest.translation.truncate() != position {
        nest.translation = position.extend(nest.translation.z);
    }
}

/// Respawns the food discs when sources are added, removed or run out, and
/// fades them as they empty.
pub(super) fn sync_food(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    sim: Res<Sim>,
    theme: Res<Theme>,
    render: Res<RenderConfig>,
    views: Query<(Entity, &FoodView, &MeshMaterial2d<ColorMaterial>)>,
) {
    let food = &sim.world().food;
    let color = |ratio: f32| {
        let opacity = render.empty_food_opacity + (1.0 - render.empty_food_opacity) * ratio;
        Color::from(theme.food).with_alpha(opacity)
    };
    let stale = views.iter().count() != food.len()
        || views.iter().any(|(_, view, _)| {
            food.get(view.index)
                .is_none_or(|f| f.position != view.position)
        });
    if stale {
        for (entity, ..) in &views {
            commands.entity(entity).despawn();
        }
        for (index, source) in food.iter().enumerate() {
            commands.spawn((
                FoodView {
                    index,
                    position: source.position,
                },
                Mesh2d(meshes.add(Circle::new(source.radius))),
                MeshMaterial2d(materials.add(color(source.fill_ratio()))),
                Transform::from_translation(source.position.extend(layer::MARKERS)),
            ));
        }
        return;
    }
    for (_, view, material) in &views {
        let wanted = color(food[view.index].fill_ratio());
        if let Some(mut material) = materials.get_mut(&material.0) {
            if material.color != wanted {
                material.color = wanted;
            }
        }
    }
}
