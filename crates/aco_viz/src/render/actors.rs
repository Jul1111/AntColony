//! Cities and ants: one entity each.

use aco_core::Colony;
use bevy::prelude::*;

use super::layers;
use super::transform::SceneTransform;
use crate::config::{RenderConfig, Theme};
use crate::simulation::{Simulation, StepProgress};

/// A city, by index in the instance.
#[derive(Component, Debug, Clone, Copy)]
pub struct City(pub usize);

/// An ant, by index in the colony.
#[derive(Component, Debug, Clone, Copy)]
pub struct AntSprite(pub usize);

/// Shared assets for cities and ants. Ants share one material so the
/// iteration fade is a single color update.
#[derive(Resource, Debug)]
pub struct ActorAssets {
    city_mesh: Handle<Mesh>,
    city_material: Handle<ColorMaterial>,
    ant_mesh: Handle<Mesh>,
    ant_material: Handle<ColorMaterial>,
}

pub(super) fn init_actor_assets(
    mut commands: Commands,
    render: Res<RenderConfig>,
    theme: Res<Theme>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.insert_resource(ActorAssets {
        city_mesh: meshes.add(Circle::new(render.node_radius)),
        city_material: materials.add(ColorMaterial::from_color(theme.node.0)),
        ant_mesh: meshes.add(Circle::new(render.ant_radius)),
        ant_material: materials.add(ColorMaterial::from_color(theme.ant.0)),
    });
}

/// Respawns city entities whenever a new instance is generated.
pub(super) fn sync_cities(
    mut commands: Commands,
    simulation: Res<Simulation>,
    assets: Res<ActorAssets>,
    cities: Query<Entity, With<City>>,
    mut spawned_generation: Local<Option<u64>>,
) {
    let generation = simulation.instance_generation();
    if *spawned_generation == Some(generation) {
        return;
    }
    *spawned_generation = Some(generation);
    for entity in &cities {
        commands.entity(entity).despawn();
    }
    for index in 0..simulation.colony().instance().len() {
        commands.spawn((
            City(index),
            Mesh2d(assets.city_mesh.clone()),
            MeshMaterial2d(assets.city_material.clone()),
            Transform::from_xyz(0.0, 0.0, layers::CITIES),
        ));
    }
}

/// Places cities on screen.
pub(super) fn place_cities(
    simulation: Res<Simulation>,
    transform: Res<SceneTransform>,
    mut cities: Query<(Ref<City>, &mut Transform)>,
) {
    let nodes = simulation.colony().instance().nodes();
    for (city, mut t) in &mut cities {
        // Only freshly spawned cities move, unless the whole layout changed.
        if transform.is_changed() || city.is_added() {
            t.translation = transform.to_screen(nodes[city.0]).extend(layers::CITIES);
        }
    }
}

/// Keeps one entity per ant (the ant count can change live).
pub(super) fn sync_ants(
    mut commands: Commands,
    simulation: Res<Simulation>,
    assets: Res<ActorAssets>,
    ants: Query<Entity, With<AntSprite>>,
) {
    let wanted = simulation.colony().ants().len();
    if ants.iter().len() == wanted {
        return;
    }
    for entity in &ants {
        commands.entity(entity).despawn();
    }
    for index in 0..wanted {
        commands.spawn((
            AntSprite(index),
            Mesh2d(assets.ant_mesh.clone()),
            MeshMaterial2d(assets.ant_material.clone()),
            Transform::from_xyz(0.0, 0.0, layers::ANTS),
        ));
    }
}

/// Moves ants along their last edge.
pub(super) fn move_ants(
    simulation: Res<Simulation>,
    transform: Res<SceneTransform>,
    progress: Res<StepProgress>,
    mut ants: Query<(&AntSprite, &mut Transform)>,
) {
    let colony = simulation.colony();
    let nodes = colony.instance().nodes();
    let t = f64::from(progress.0.clamp(0.0, 1.0));
    for (sprite, mut tf) in &mut ants {
        let Some(ant) = colony.ants().get(sprite.0) else {
            continue;
        };
        let position = match ant.last_move() {
            Some((from, to)) => nodes[from].lerp(nodes[to], t),
            None => nodes[ant.current()],
        };
        tf.translation = transform.to_screen(position).extend(layers::ANTS);
    }
}

/// Fades ants in and out around iteration changes (one shared material).
pub(super) fn fade_ants(
    simulation: Res<Simulation>,
    progress: Res<StepProgress>,
    render: Res<RenderConfig>,
    theme: Res<Theme>,
    assets: Res<ActorAssets>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let opacity = ant_opacity(
        simulation.colony(),
        progress.0.clamp(0.0, 1.0),
        render.ant_fade,
    );
    if let Some(mut material) = materials.get_mut(&assets.ant_material) {
        material.color = theme.ant.0.with_alpha(opacity);
    }
}

/// Ants fade in during the first step of an iteration and out during the last
/// one. Every ant moves in lockstep, so the first ant tells where we are.
fn ant_opacity(colony: &Colony, progress: f32, fade: f32) -> f32 {
    if fade <= 0.0 {
        return 1.0;
    }
    let Some(ant) = colony.ants().first() else {
        return 1.0;
    };
    if ant.last_move().is_none() {
        // Freshly spawned: fade in over the first `fade` of the step.
        (progress / fade).clamp(0.0, 1.0)
    } else if ant.has_visited_all() {
        // Next step closes the tour and respawns the ants: fade out at the end.
        ((1.0 - progress) / fade).clamp(0.0, 1.0)
    } else {
        1.0
    }
}
