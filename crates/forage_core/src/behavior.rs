//! How an ant senses, steers and walks.

use glam::Vec2;
use rand::RngExt;

use crate::ant::{Ant, AntState};
use crate::params::AntParams;
use crate::pheromone::PheromoneField;
use crate::world::World;
use crate::SimRng;

/// What the ant is heading for, if it is within `sensor_distance` of it:
/// the nest for carrying and homing ants, the nearest food source for searching ants.
pub fn perceived_target(ant: &Ant, world: &World, params: &AntParams) -> Option<Vec2> {
    let reach = params.sensor_distance;
    let within = |centre: Vec2, radius: f32| ant.position.distance(centre) <= reach + radius;
    match ant.state {
        AntState::Carrying | AntState::Homing => {
            let nest = &world.nest;
            within(nest.position, nest.radius).then_some(nest.position)
        }
        AntState::Searching => world
            .food
            .iter()
            .filter(|f| f.amount > 0 && within(f.position, f.radius))
            .min_by(|a, b| {
                ant.position
                    .distance_squared(a.position)
                    .total_cmp(&ant.position.distance_squared(b.position))
            })
            .map(|f| f.position),
    }
}

/// Turns toward `target` (at most `turn_rate · dt`), plus random wander.
pub fn steer_toward(ant: &mut Ant, target: Vec2, params: &AntParams, dt: f32, rng: &mut SimRng) {
    let wanted = (target - ant.position).to_angle();
    let error = wrap_angle(wanted - ant.heading);
    let max_turn = params.turn_rate() * dt;
    let wander = rng.random_range(-1.0..=1.0) * params.wander() * dt;
    ant.heading += error.clamp(-max_turn, max_turn) + wander;
}

/// Wraps an angle to `(-π, π]`.
pub(crate) fn wrap_angle(angle: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    let wrapped = (angle + PI).rem_euclid(TAU) - PI;
    if wrapped <= -PI {
        wrapped + TAU
    } else {
        wrapped
    }
}

/// Pheromone read by the left, front and right sensors.
///
/// A sensor inside a wall reads `-∞`, so the ant never steers into walls.
pub fn sense(field: &PheromoneField, world: &World, ant: &Ant, params: &AntParams) -> [f32; 3] {
    let angle = params.sensor_angle();
    [angle, 0.0, -angle].map(|offset| {
        let probe = ant.position + Vec2::from_angle(ant.heading + offset) * params.sensor_distance;
        if world.is_blocked(probe) {
            f32::NEG_INFINITY
        } else {
            field.sample(probe)
        }
    })
}

/// Turns toward the strongest reading (at most `turn_rate · dt`), plus random wander.
pub fn steer(
    ant: &mut Ant,
    [left, front, right]: [f32; 3],
    params: &AntParams,
    dt: f32,
    rng: &mut SimRng,
) {
    let toward = if front >= left && front >= right {
        0.0
    } else if left > right {
        1.0
    } else {
        -1.0
    };
    let wander = rng.random_range(-1.0..=1.0) * params.wander();
    ant.heading += (toward * params.turn_rate() + wander) * dt;
}

/// Moves forward by `speed · dt`. A blocked move does not happen: the ant turns
/// back instead, with a random spread of `bounce_spread` on each side.
pub fn walk(ant: &mut Ant, world: &World, params: &AntParams, dt: f32, rng: &mut SimRng) {
    let next = ant.position + ant.direction() * params.speed * dt;
    if world.is_blocked(next) {
        let spread = params.bounce_spread();
        ant.heading += std::f32::consts::PI + rng.random_range(-spread..=spread);
    } else {
        ant.position = next;
    }
}
