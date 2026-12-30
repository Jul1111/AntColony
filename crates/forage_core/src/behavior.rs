//! How an ant senses, steers and walks.

use std::f32::consts::{PI, TAU};

use glam::Vec2;
use rand::RngExt;

use crate::ant::{Ant, AntState, Detour, Search};
use crate::params::{AntParams, ForageParams, PheromoneParams};
use crate::pheromone::PheromoneField;
use crate::world::World;
use crate::SimRng;

/// How far ahead an ant feels walls with its antennae, in cells.
const FEELER_CELLS: f32 = 1.25;
/// Directions tried around an ant to get along a wall.
const DIRECTIONS: usize = 40;
/// How often an ant walking along a wall looks for its route, per second.
const ROUTE_CHECKS: f32 = 2.0;

/// What the ant is heading for, if it is within `sensor_distance` of it:
/// the nest for carrying and homing ants, the nearest food source for searching ants.
fn perceived_target(ant: &Ant, world: &World, params: &AntParams) -> Option<Vec2> {
    let reach = params.sensor_distance;
    let within = |centre: Vec2, radius: f32| ant.position.distance(centre) <= reach + radius;
    match ant.state {
        AntState::Carrying | AntState::Homing => {
            let nest = &world.nest;
            within(nest.position, nest.radius).then_some(nest.position)
        }
        AntState::Resting => None,
        AntState::Searching => world
            .food
            .iter()
            .filter(|f| f.amount > 0 && within(f.position, f.radius))
            // It does not wait where it was turned away.
            .filter(|f| !(ant.turned_away && f.is_full(params.drinking_space)))
            .filter(|f| ant.refused != Some(f.position))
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
/// 1 (turn left). It is the difference between the chances of taking each side in
/// the choice function measured on *Lasius niger*, `(offset + level)^power`: ants
/// hardly tell levels far below `offset`, and favour the stronger side more than in
/// proportion.
pub fn trail_response(left: f32, right: f32, trail: &PheromoneParams) -> f32 {
    let weight = |level: f32| (trail.choice_offset + level).powf(trail.choice_power);
    let (left, right) = (weight(left), weight(right));
    (left - right) / (left + right)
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

/// Trail levels that the ant takes into account at its left and right antennae: none on the
/// trips during which it ignores trails.
pub(crate) fn smell(
    ant: &Ant,
    trail: &PheromoneField,
    world: &World,
    ants: &AntParams,
) -> (f32, f32) {
    if ant.is_inbound() || !ant.ignores_trail {
        sense(trail, world, ant, ants.sensor_angle(), ants.sensor_distance)
    } else {
        (0.0, 0.0)
    }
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
    if crate::push::steer(ant, params, dt) {
        return;
    }
    let ants = &params.ants;
    let wander = noise(rng) * ants.wander() * dt.sqrt();
    if let Some(target) = perceived_target(ant, world, ants) {
        ant.detour = None;
        let error = wrap_angle((target - ant.position).to_angle() - ant.heading);
        let most = ants.turn_rate() * dt;
        ant.heading += error.clamp(-most, most) + wander;
        return;
    }
    if ant.detour.is_some() && rng.random::<f32>() < ROUTE_CHECKS * dt {
        look_for_route(ant, world, params);
    }
    let remembered = ant.memory.way(ant.position, ant.is_inbound(), ants, dt);
    let goal = if remembered.is_some() {
        remembered
    } else if ant.is_inbound() {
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
    let (left, right) = smell(ant, trail, world, ants);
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
    if ant.turned_back > 0.0 {
        // The ant has just turned back: it only follows the trail.
        ant.turned_back -= dt;
        let turn = trail_response(left, right, &params.pheromones) * ants.turn_rate();
        ant.heading += turn * dt + wander;
        return;
    }
    if let (Some(way), true, None) = (compass, on_trail, remembered) {
        let error = wrap_angle(way.to_angle() - ant.heading);
        let rate = u_turn_rate(error, (left + right) / 2.0, params);
        if rng.random::<f32>() < 1.0 - (-rate * dt).exp() && !is_along_wall(ant, world) {
            ant.heading += PI;
            ant.behind = ant.position;
            ant.turned_back = ants.u_turn_time;
            return;
        }
    }
    let trail_turn = trail_response(left, right, &params.pheromones) * ants.turn_rate() * attention;
    ant.heading += (trail_turn + compass_turn) * dt + wander;
}

/// U-turns per second of an ant on a trail of `level`, whose heading is `error`
/// radians away from where it wants to go: none when the trail leads there, more and
/// more as it leads elsewhere, and fewer on strong trails.
pub fn u_turn_rate(error: f32, level: f32, params: &ForageParams) -> f32 {
    let astray = (1.0 - error.cos()) / 2.0;
    params.ants.u_turn_rate * astray / (1.0 + level / params.pheromones.crowding)
}

/// Whether a wall is within reach of the antennae on either side.
fn is_along_wall(ant: &Ant, world: &World) -> bool {
    let feeler = 2.0 * world.walls().cell_size();
    [-PI / 2.0, 0.0, PI / 2.0]
        .iter()
        .any(|side| world.is_blocked(ant.position + Vec2::from_angle(ant.heading + side) * feeler))
}

/// Trail added to a cell of `level` by an ant crossing it, 0 if it lays none.
///
/// Ants going home mark most beside the food, ants going back to it beside the nest.
pub(crate) fn deposit(ant: &Ant, level: f32, params: &ForageParams) -> f32 {
    let trail = &params.pheromones;
    let direction = match ant.state {
        AntState::Carrying => 1.0,
        // Only on the way to the food: exploring ants mark nothing.
        AntState::Searching if !ant.ignores_trail && level > trail.threshold => trail.outbound,
        AntState::Searching => return 0.0,
        AntState::Homing | AntState::Resting => return 0.0,
    };
    // A lost ant would only mislead the others.
    let Some(food) = ant.food.filter(|_| !ant.silent && !ant.is_lost()) else {
        return 0.0;
    };
    let from_nest = (ant.home.length() / food.distance.max(1.0)).min(1.0);
    let walked = if ant.is_inbound() {
        1.0 - from_nest
    } else {
        from_nest
    };
    trail.deposit
        * direction
        * trail.sugar_factor(food.sugar)
        * trail.distance_factor(food.distance)
        * trail.start_ratio.powf(-walked)
        / (1.0 + level / trail.crowding)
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

/// An ant bringing food, stopped by a wall, looks for its remembered route. Returns
/// whether it follows it from now on.
fn look_for_route(ant: &mut Ant, world: &World, params: &ForageParams) -> bool {
    if ant.state != AntState::Carrying {
        return false;
    }
    // A lost ant looks in every direction: a wall there is not on its way home.
    if !ant.is_lost() {
        ant.memory.note_wall();
    }
    let found = ant.memory.join(ant.position, world, &params.ants);
    if found {
        ant.detour = None;
        ant.search = None;
    }
    found
}

/// Whether nothing blocks `step`. A step longer than a cell is checked on its way too:
/// it could end behind a thin wall.
fn is_passable(from: Vec2, step: Vec2, world: &World) -> bool {
    let checks = (step.length() / world.walls().cell_size()).ceil().max(1.0) as usize;
    (1..=checks).all(|i| !world.is_blocked(from + step * (i as f32 / checks as f32)))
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
            if inbound
                && !ant.memory.is_following()
                && !is_open(ant, world, goal(ant))
                && !look_for_route(ant, world, params)
            {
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
    if !is_passable(ant.position, step, world) {
        ant.heading = rng.random_range(-PI..PI);
        return;
    }
    ant.position += step;
    // Errors add up like a random walk: they grow with the square root of the distance.
    let spread = ants.path_error * (step.length() / 1000.0).sqrt() / 2f32.sqrt();
    let error = Vec2::new(noise(rng), noise(rng)) * spread;
    ant.integrate(step + error);
}
