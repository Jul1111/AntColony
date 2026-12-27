//! Ants pushed out of a narrow branch by those that come the other way.

use std::f32::consts::TAU;

use glam::Vec2;
use rand::RngExt;

use crate::ant::{Ant, Push};
use crate::behavior::wrap_angle;
use crate::params::{AntParams, ForageParams};
use crate::world::World;
use crate::SimRng;

/// An ant that has walked less than this since a fork has just entered its branch, in
/// millimetres.
const ENTRY: f32 = 12.0;
/// How far behind an ant is the place that tells where it comes from, in millimetres.
const ROPE: f32 = 25.0;
/// Length of the straight start of a branch, in millimetres.
const REACH: f32 = 15.0;
/// Directions tried around a fork.
const DIRECTIONS: usize = 72;
/// Points checked around a disc.
const RING: usize = 24;
/// Wider places than this many times `push_width` are no branch.
const OPEN: f32 = 2.0;
/// Seconds after which a pushed ant gives up the other branch.
const PATIENCE: f32 = 4.0;

/// Pushes the ant to another branch, if it has just entered a narrow one and with the
/// chance `push_chance`. Tells whether it did.
pub(crate) fn push(ant: &mut Ant, world: &World, params: &AntParams, rng: &mut SimRng) -> bool {
    if rng.random::<f32>() >= params.push_chance
        || !is_narrow(ant.position, params.push_width, world)
    {
        return false;
    }
    let Some((fork, to)) = other_branch(ant, world, params) else {
        return false;
    };
    ant.push = Some(Push {
        fork: Some(fork),
        to,
        left: PATIENCE,
    });
    ant.detour = None;
    // It would lead back to the branch the ant is pushed out of.
    ant.memory.stop();
    true
}

/// Turns a pushed ant toward the other branch. Tells whether the ant is pushed.
pub(crate) fn steer(ant: &mut Ant, params: &ForageParams, dt: f32) -> bool {
    let Some(mut push) = ant.push else {
        return false;
    };
    let near = 2.0 * params.ants.speed * dt;
    if push
        .fork
        .is_some_and(|fork| ant.position.distance(fork) <= near)
    {
        push.fork = None;
    }
    push.left -= dt;
    if push.left <= 0.0 || (push.fork.is_none() && ant.position.distance(push.to) <= near) {
        ant.push = None;
        ant.behind = ant.position;
        // Like after a U-turn: it goes on along its new way.
        ant.turned_back = params.ants.u_turn_time;
        return false;
    }
    ant.heading = (push.fork.unwrap_or(push.to) - ant.position).to_angle();
    ant.push = Some(push);
    true
}

/// Pulls along the place that tells where the ant comes from.
pub(crate) fn follow(ant: &mut Ant) {
    ant.behind = ant.position + (ant.behind - ant.position).clamp_length_max(ROPE);
}

/// The fork that the ant has just left, and a place in a branch that it did not take.
///
/// A fork is a place with at least three separate ways: the one the ant comes from, the
/// one it took, and another. A bend only has two.
fn other_branch(ant: &Ant, world: &World, params: &AntParams) -> Option<(Vec2, Vec2)> {
    let back = ant.behind - ant.position;
    let step = world.walls().cell_size();
    let steps = (back.length().min(ENTRY) / step) as usize;
    let toward = back.normalize_or_zero();
    (1..=steps)
        .map(|i| ant.position + toward * step * i as f32)
        .take_while(|&fork| !world.is_blocked(fork))
        .filter(|&fork| is_narrow(fork, OPEN * params.push_width, world))
        .find_map(|fork| {
            let ways = ways(fork, world);
            let nearest = |place: Vec2| {
                let angle = (place - fork).to_angle();
                (0..ways.len()).min_by(|&a, &b| {
                    let apart = |way: usize| wrap_angle(ways[way] - angle).abs();
                    apart(a).total_cmp(&apart(b))
                })
            };
            let (taken, from) = (nearest(ant.position)?, nearest(ant.behind)?);
            if ways.len() < 3 || taken == from {
                return None;
            }
            (0..ways.len())
                .filter(|&way| way != taken && way != from)
                // It goes on, not back: ants that leave a branch are not pushed.
                .filter(|&way| {
                    let apart = |other: usize| wrap_angle(ways[way] - ways[other]).abs();
                    apart(taken) < apart(from)
                })
                .map(|way| fork + Vec2::from_angle(ways[way]) * REACH)
                .find(|&to| is_narrow(to, OPEN * params.push_width, world))
                .map(|to| (fork, to))
        })
}

/// Directions of the separate ways that leave `place`, each in the middle of its opening.
fn ways(place: Vec2, world: &World) -> Vec<f32> {
    let turn = TAU / DIRECTIONS as f32;
    let open = |i: usize| is_clear(place, turn * (i % DIRECTIONS) as f32, world);
    // Start from a wall, not to cut an opening in two.
    let Some(wall) = (0..DIRECTIONS).find(|&i| !open(i)) else {
        return vec![];
    };
    let mut ways = vec![];
    let mut length = 0;
    for i in wall + 1..=wall + DIRECTIONS {
        if open(i) {
            length += 1;
        } else if length > 0 {
            ways.push(turn * (i as f32 - (length as f32 + 1.0) / 2.0));
            length = 0;
        }
    }
    ways
}

/// Whether the straight way from `from` toward `way` is free over `REACH`.
fn is_clear(from: Vec2, way: f32, world: &World) -> bool {
    let step = world.walls().cell_size() / 2.0;
    let toward = Vec2::from_angle(way) * step;
    (1..=(REACH / step) as usize).all(|i| !world.is_blocked(from + toward * i as f32))
}

/// Whether two ants have no room to pass each other at `place`: no free disc of
/// diameter `width` holds it. Unlike a line between two walls, it is not misled by the
/// edge of an open place.
fn is_narrow(place: Vec2, width: f32, world: &World) -> bool {
    let radius = width / 2.0;
    let ring = |center: Vec2, radius: f32| {
        (0..RING).map(move |i| center + Vec2::from_angle(TAU * i as f32 / RING as f32) * radius)
    };
    let is_free = |center: Vec2| {
        [0.0, 0.5, 1.0]
            .iter()
            .flat_map(|part| ring(center, radius * part))
            .all(|point| !world.is_blocked(point))
    };
    ![0.0, 0.5, 1.0]
        .iter()
        .flat_map(|part| ring(place, radius * part))
        .any(is_free)
}
