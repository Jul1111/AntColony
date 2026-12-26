//! How an ant senses, steers and walks.

use std::f32::consts::{PI, TAU};

use glam::Vec2;
use rand::RngExt;

use crate::ant::{Ant, AntState, Detour, Search};
use crate::params::ForageParams;
use crate::pheromone::PheromoneField;
use crate::world::World;
use crate::SimRng;

/// How far ahead an ant feels walls with its antennae, in cells.
const FEELER_CELLS: f32 = 1.25;
/// Directions tried around an ant to get along a wall.
const DIRECTIONS: usize = 40;

/// What the ant is heading for, if it is within `sensor_distance` of it:
/// the nest for carrying and homing ants, the nearest food source for searching ants.
fn perceived_target(ant: &Ant, world: &World, reach: f32) -> Option<Vec2> {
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

/// Wraps an angle to `(-π, π]`.
pub(crate) fn wrap_angle(angle: f32) -> f32 {
    let wrapped = (angle + PI).rem_euclid(TAU) - PI;
    if wrapped <= -PI {
        wrapped + TAU
    } else {
        wrapped
    }
}

/// Response to the trail on the `left` and on the `right`, from −1 (turn right) to
/// 1 (turn left): their difference relative to their sum (Weber's law), so a faint
/// trail is followed as well as a strong one. Levels well below `threshold` are
/// not perceived.
pub fn trail_response(left: f32, right: f32, threshold: f32) -> f32 {
    (left - right) / (left + right + threshold)
}

/// Pull toward the direction `error` radians away: full beyond a right angle.
fn pull(error: f32) -> f32 {
    if error.abs() > PI / 2.0 {
        error.signum()
    } else {
        error.sin()
    }
}

/// Random number of mean 0 and variance 1.
fn noise(rng: &mut SimRng) -> f32 {
    rng.random_range(-1.0f32..=1.0) * 3f32.sqrt()
}

/// Trail levels at the left and right antennae; nothing is smelled in walls.
fn sense(trail: &PheromoneField, world: &World, ant: &Ant, angle: f32, reach: f32) -> (f32, f32) {
    let smell = |offset: f32| {
        let probe = ant.position + Vec2::from_angle(ant.heading + offset) * reach;
        if world.is_blocked(probe) {
            0.0
        } else {
            trail.sample(probe)
        }
    };
    (smell(angle), smell(-angle))
}

/// Turns the ant for this step.
pub(crate) fn steer(
    ant: &mut Ant,
    trail: &PheromoneField,
    world: &World,
    params: &ForageParams,
    dt: f32,
    rng: &mut SimRng,
) {
    let ants = &params.ants;
    let wander = noise(rng) * ants.wander() * dt.sqrt();
    if let Some(target) = perceived_target(ant, world, ants.sensor_distance) {
        ant.detour = None;
        let error = wrap_angle((target - ant.position).to_angle() - ant.heading);
        let most = ants.turn_rate() * dt;
        ant.heading += error.clamp(-most, most) + wander;
        return;
    }
    let goal = if ant.is_inbound() {
        Some(way_home(ant, world, params, rng))
    } else {
        None
    };
    if let (Some(detour), Some(goal)) = (ant.detour, goal) {
        let closer = goal.length() < detour.from - world.walls().cell_size();
        if !closer || !is_open(ant, world, goal) {
            // Still along the wall: `walk` keeps the heading.
            return;
        }
        ant.detour = None;
    }
    let threshold = params.pheromones.threshold;
    let (left, right) = if ant.is_inbound() || !ant.ignores_trail {
        let angle = ants.sensor_angle();
        sense(trail, world, ant, angle, ants.sensor_distance)
    } else {
        (0.0, 0.0)
    };
    // The nest tells which way to follow a trail: toward it, or away from it.
    let on_trail = left + right > threshold;
    let compass = match goal {
        // A lost ant that comes across a trail lets it lead the way.
        Some(_) if on_trail && ant.is_lost() => None,
        Some(goal) => Some(goal),
        None if on_trail && ant.home.length() > world.nest.radius => Some(-ant.home),
        None => None,
    };
    let (compass_turn, attention) = match compass {
        Some(way) => {
            let error = wrap_angle(way.to_angle() - ant.heading);
            // Trails are not followed the wrong way, e.g. past the nest.
            (pull(error) * ants.compass_rate(), error.cos().max(0.0))
        }
        None => (0.0, 1.0),
    };
    let trail_turn = trail_response(left, right, threshold) * ants.turn_rate() * attention;
    ant.heading += (trail_turn + compass_turn) * dt + wander;
}

/// Whether the ant can take a few steps toward `goal`, relative to itself.
fn is_open(ant: &Ant, world: &World, goal: Vec2) -> bool {
    let ahead = goal.normalize_or_zero() * 2.0 * world.walls().cell_size();
    !world.is_blocked(ant.position + ahead)
}

/// Where an inbound ant goes, relative to itself.
fn goal(ant: &Ant) -> Vec2 {
    ant.search.map_or(ant.home, |search| search.target)
}

/// Updates where an inbound ant goes: the nest as it remembers it, then wider and
/// wider around that place when the nest is not there.
fn way_home(ant: &mut Ant, world: &World, params: &ForageParams, rng: &mut SimRng) -> Vec2 {
    let reach = params.ants.sensor_distance;
    let cell = world.walls().cell_size();
    let mut went_around = false;
    if let Some(detour) = &mut ant.detour {
        let away = detour.start.length();
        detour.left_start |= away > 4.0 * cell;
        went_around = detour.left_start && away < 2.0 * cell;
    }
    // At the place, or unable to reach it.
    if goal(ant).length() < reach || went_around {
        let radius = match ant.search {
            Some(search) => (search.radius + reach).min(world.size().max_element()),
            None => world.nest.radius + reach,
        };
        let angle = rng.random_range(0.0..TAU);
        let distance = radius * rng.random::<f32>().sqrt();
        ant.search = Some(Search {
            target: ant.home + Vec2::from_angle(angle) * distance,
            radius,
        });
        ant.detour = None;
    }
    goal(ant)
}

/// Moves the ant for this step, along the walls in its way.
pub(crate) fn walk(ant: &mut Ant, world: &World, params: &ForageParams, dt: f32, rng: &mut SimRng) {
    let ants = &params.ants;
    let feeler = FEELER_CELLS * world.walls().cell_size();
    let free = |heading: f32| !world.is_blocked(ant.position + Vec2::from_angle(heading) * feeler);
    let turn = TAU / DIRECTIONS as f32;
    if let Some(mut detour) = ant.detour {
        // Keep the wall at hand: turn into it, then away until the way is free. Past
        // a corner there is no wall any more: walk around it in a small circle.
        let mut from = ant.heading - detour.side * PI * 0.6;
        if free(from) {
            let bend = (ants.speed * dt / feeler).min(PI * 0.6);
            from = ant.heading - detour.side * bend;
            detour.turned += bend;
        } else {
            detour.turned = 0.0;
        }
        let along = (0..DIRECTIONS)
            .map(|i| from + detour.side * turn * i as f32)
            .find(|&heading| free(heading));
        ant.heading = along.unwrap_or(ant.heading);
        // A full circle without touching it: the wall is gone.
        ant.detour = (detour.turned < TAU).then_some(detour);
    } else if !free(ant.heading) {
        // Smallest turn that gets around: from the goal for an inbound ant, from the
        // heading otherwise. The first side is random when both are equal.
        let inbound = ant.is_inbound();
        let from = if inbound {
            goal(ant).to_angle()
        } else {
            ant.heading
        };
        let first = if rng.random::<bool>() { 1.0 } else { -1.0 };
        let around = (0..=DIRECTIONS / 2)
            .flat_map(|i| [(first, i), (-first, i)])
            .find(|&(side, i)| free(from + side * turn * i as f32));
        if let Some((side, i)) = around {
            ant.heading = from + side * turn * i as f32;
            if inbound && !is_open(ant, world, goal(ant)) {
                ant.detour = Some(Detour {
                    side,
                    from: goal(ant).length(),
                    start: Vec2::ZERO,
                    left_start: false,
                    turned: 0.0,
                });
            }
        }
    }
    let step = ant.direction() * ants.speed * dt;
    if world.is_blocked(ant.position + step) {
        ant.heading = rng.random_range(-PI..PI);
        return;
    }
    ant.position += step;
    // Errors add up like a random walk: they grow with the square root of the distance.
    let spread = ants.path_error * (step.length() / 1000.0).sqrt() / 2f32.sqrt();
    let error = Vec2::new(noise(rng), noise(rng)) * spread;
    ant.integrate(step + error);
}
