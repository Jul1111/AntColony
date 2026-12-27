//! What an ant remembers of the way from the nest to its food source.

use glam::Vec2;

use crate::params::AntParams;
use crate::world::World;

/// Points of the route searched ahead of the ant, to skip those it walked past.
const LOOK_AHEAD: usize = 6;

/// The route of an ant to its food source, as a chain of places.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct RouteMemory {
    /// From the nest to the food; empty when the ant knows no source.
    route: Vec<Vec2>,
    /// Places passed since the ant left the nest, without loops.
    passed: Vec<Vec2>,
    /// Visits in a row to the source at the end of the route.
    visits: u32,
    /// A wall was in the way between the food and the nest: the next trips home
    /// follow the route from the start.
    walled: bool,
    /// Number of points already passed, while the ant follows the route.
    following: Option<usize>,
    /// This trip, the ant remembers the route.
    recalled: bool,
    /// Seconds since the last point passed.
    waited: f32,
}

impl RouteMemory {
    /// The route, from the nest to the food.
    pub fn route(&self) -> &[Vec2] {
        &self.route
    }

    /// Whether the ant is following its route.
    pub fn is_following(&self) -> bool {
        self.following.is_some()
    }

    /// Stops following the route, until the next trip.
    pub fn stop(&mut self) {
        self.following = None;
        self.recalled = false;
    }

    /// Forgets the food source.
    pub fn forget(&mut self) {
        *self = Self::default();
    }

    /// Starts a trip from one end of the route. `draw` is a random number in [0, 1).
    pub fn recall(&mut self, inbound: bool, params: &AntParams, draw: f32) {
        self.passed.clear();
        self.waited = 0.0;
        self.recalled = !self.route.is_empty() && draw < recall_chance(self.visits, params);
        self.following = (self.recalled && (!inbound || self.walled)).then_some(0);
    }

    /// Notes the place where an ant on its way out stands.
    pub fn record(&mut self, position: Vec2, world: &World, params: &AntParams) {
        let step = params.route_step;
        if self
            .passed
            .last()
            .is_some_and(|last| last.distance(position) < step)
        {
            return;
        }
        // Back to a place passed before: the loop is left out.
        let earlier = self.passed.len().saturating_sub(3);
        let back = self.passed[..earlier]
            .iter()
            .position(|&p| p.distance(position) < step && is_clear(world, position, p));
        match back {
            Some(index) => self.passed.truncate(index + 1),
            None => self.passed.push(position),
        }
    }

    /// Learns the way to the food found at `position`. A shorter way to a known
    /// source replaces the former one.
    pub fn learn(&mut self, position: Vec2, food: Vec2, food_radius: f32, params: &AntParams) {
        let mut passed = std::mem::take(&mut self.passed);
        passed.push(position);
        let reach = food_radius + params.route_step;
        let known = self.route.last().is_some_and(|p| p.distance(food) <= reach);
        if !known {
            self.visits = 0;
            self.walled = false;
        }
        self.visits = self.visits.saturating_add(1);
        if !known || passed.len() < self.route.len() {
            self.route = passed;
        }
    }

    /// A wall stands between the food and the nest.
    pub fn note_wall(&mut self) {
        self.walled = true;
    }

    /// Joins the route, at the point in sight closest to the nest. Returns whether
    /// the ant follows it.
    pub fn join(&mut self, position: Vec2, world: &World, params: &AntParams) -> bool {
        if !self.recalled {
            return false;
        }
        if self.following.is_none() {
            let joined = self.route.iter().position(|&p| {
                p.distance(position) < params.route_sight && is_clear(world, position, p)
            });
            self.following = joined.map(|index| self.route.len() - 1 - index);
            self.waited = 0.0;
        }
        self.following.is_some()
    }

    /// The next point of the route, relative to an ant at `position`, if it follows it.
    pub fn way(
        &mut self,
        position: Vec2,
        inbound: bool,
        params: &AntParams,
        dt: f32,
    ) -> Option<Vec2> {
        let mut next = self.following?;
        let count = self.route.len();
        let point = |i: usize| self.route[if inbound { count - 1 - i } else { i }];
        let reach = params.route_step;
        let passed = (next..(next + LOOK_AHEAD).min(count))
            .rev()
            .find(|&i| point(i).distance(position) < reach);
        self.waited += dt;
        if let Some(index) = passed {
            next = index + 1;
            self.waited = 0.0;
        }
        if next >= count || self.waited > params.route_patience {
            self.stop();
            return None;
        }
        self.following = Some(next);
        Some(point(next) - position)
    }
}

/// Chance that an ant remembers its route after `visits` to the food source.
pub fn recall_chance(visits: u32, params: &AntParams) -> f32 {
    let (first, third) = (params.recall_first, params.recall_third);
    match visits {
        0 => 0.0,
        1 => first,
        // Errors drop by the same factor at each visit.
        2 => 1.0 - ((1.0 - first) * (1.0 - third)).sqrt(),
        _ => third,
    }
}

/// Whether no wall stands between two places.
fn is_clear(world: &World, from: Vec2, to: Vec2) -> bool {
    let checks = ((to - from).length() / (0.75 * world.walls().cell_size())).ceil() as usize;
    (1..=checks).all(|i| !world.is_blocked(from.lerp(to, i as f32 / checks as f32)))
}
