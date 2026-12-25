//! Pheromone edges and best tour, each drawn as one dynamic mesh.

use bevy::prelude::*;

use super::lines::LineBatch;
use super::transform::SceneTransform;
use crate::config::{RenderConfig, Theme};
use crate::simulation::Simulation;

/// The mesh holding every visible pheromone edge.
#[derive(Component, Debug)]
pub struct PheromoneMesh;

/// The mesh holding the best tour.
#[derive(Component, Debug)]
pub struct BestTourMesh;

/// Rebuilds the pheromone mesh: width and opacity scale with `τ / τmax`.
pub(super) fn update_pheromones(
    simulation: Res<Simulation>,
    transform: Res<SceneTransform>,
    render: Res<RenderConfig>,
    theme: Res<Theme>,
    mut query: Query<(&Mesh2d, &mut Visibility), With<PheromoneMesh>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    if !(simulation.is_changed() || transform.is_changed()) {
        return;
    }
    let colony = simulation.colony();
    let pheromones = colony.pheromones();
    let nodes = colony.instance().nodes();
    let max = pheromones.max();
    let mut batch = LineBatch::default();
    if max > 0.0 {
        for (i, j, tau) in pheromones.edges() {
            let level = (tau / max) as f32;
            if level < render.edge_visibility_threshold {
                continue;
            }
            batch.push(
                transform.to_screen(nodes[i]),
                transform.to_screen(nodes[j]),
                render.edge_width.lerp(level),
                theme.pheromone.0.with_alpha(level),
            );
        }
    }
    write_batch(batch, &mut query, &mut meshes);
}

/// Rebuilds the best-tour mesh.
pub(super) fn update_best_tour(
    simulation: Res<Simulation>,
    transform: Res<SceneTransform>,
    render: Res<RenderConfig>,
    theme: Res<Theme>,
    mut query: Query<(&Mesh2d, &mut Visibility), With<BestTourMesh>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    if !(simulation.is_changed() || transform.is_changed()) {
        return;
    }
    let colony = simulation.colony();
    let nodes = colony.instance().nodes();
    let mut batch = LineBatch::default();
    if let Some(best) = colony.best() {
        for (a, b) in best.edges() {
            batch.push(
                transform.to_screen(nodes[a]),
                transform.to_screen(nodes[b]),
                render.best_tour_width,
                theme.best_tour.0,
            );
        }
    }
    write_batch(batch, &mut query, &mut meshes);
}

/// Writes `batch` into the mesh; an empty batch hides the entity instead,
/// since the renderer rejects meshes without vertices.
fn write_batch<M: Component>(
    batch: LineBatch,
    query: &mut Query<(&Mesh2d, &mut Visibility), With<M>>,
    meshes: &mut Assets<Mesh>,
) {
    let Some((handle, mut visibility)) = query.iter_mut().next() else {
        return;
    };
    if batch.is_empty() {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    if let Some(mut mesh) = meshes.get_mut(&handle.0) {
        batch.write_to(&mut mesh);
        visibility.set_if_neq(Visibility::Inherited);
    }
}
