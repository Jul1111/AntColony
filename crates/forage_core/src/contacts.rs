//! Head-on contacts between ants.

use glam::Vec2;

use crate::ant::{Ant, AntState};
use crate::params::AntParams;
use crate::push::push;
use crate::world::World;
use crate::SimRng;

/// Distance over which an ant remembers its contacts, in millimetres.
const MEMORY: f32 = 200.0;
/// What is left in memory of 10 contacts spread evenly over `MEMORY`.
const CROWDED: f32 = 10.0 * (1.0 - 1.0 / std::f32::consts::E);
/// No ant in a cell, or no other ant after this one.
const NONE: u32 = u32::MAX;

/// Finds the ants that meet, with a grid of cells as wide as their reach.
#[derive(Debug, Default)]
pub(crate) struct Contacts {
    /// First ant of each cell.
    first: Vec<u32>,
    /// Next ant in the same cell, for each ant.
    next: Vec<u32>,
    /// Cells holding an ant.
    used: Vec<usize>,
}

impl Contacts {
    /// Stops the ants that have just met head-on, each with one other at most.
    ///
    /// One of them may be pushed to another branch.
    pub fn update(
        &mut self,
        ants: &mut [Ant],
        world: &World,
        params: &AntParams,
        dt: f32,
        rng: &mut SimRng,
    ) {
        let reach = params.contact_distance;
        let columns = (world.size().x / reach) as usize + 1;
        let rows = (world.size().y / reach) as usize + 1;
        for cell in self.used.drain(..) {
            if let Some(first) = self.first.get_mut(cell) {
                *first = NONE;
            }
        }
        self.first.resize(columns * rows, NONE);
        self.next.clear();
        self.next.resize(ants.len(), NONE);
        // Time for both ants to walk past each other.
        let passing = reach / params.speed;
        for index in 0..ants.len() {
            let ant = &mut ants[index];
            ant.contact_rest = (ant.contact_rest - dt).max(0.0);
            if !can_meet(ant) {
                continue;
            }
            let column = ((ant.position.x / reach) as usize).min(columns - 1);
            let row = ((ant.position.y / reach) as usize).min(rows - 1);
            match self.met(ants, index, (column, row), (columns, rows), reach, world) {
                Some(other) => {
                    for index in [index, other] {
                        let ant = &mut ants[index];
                        ant.halt = params.contact_time;
                        ant.contact_rest = params.contact_time + passing;
                        ant.contacts += 1.0;
                    }
                    // Only an ant that has just entered a branch can be pushed.
                    let _ = push(&mut ants[index], world, params, rng)
                        || push(&mut ants[other], world, params, rng);
                }
                None => {
                    let cell = row * columns + column;
                    self.next[index] = self.first[cell];
                    self.first[cell] = index as u32;
                    self.used.push(cell);
                }
            }
        }
    }

    /// An ant that `index` meets, among those already in the grid.
    fn met(
        &self,
        ants: &[Ant],
        index: usize,
        (column, row): (usize, usize),
        (columns, rows): (usize, usize),
        reach: f32,
        world: &World,
    ) -> Option<usize> {
        for y in row.saturating_sub(1)..=(row + 1).min(rows - 1) {
            for x in column.saturating_sub(1)..=(column + 1).min(columns - 1) {
                let mut other = self.first[y * columns + x];
                while other != NONE {
                    let candidate = other as usize;
                    if can_meet(&ants[candidate])
                        && are_head_on(&ants[index], &ants[candidate], reach, world)
                    {
                        return Some(candidate);
                    }
                    other = self.next[candidate];
                }
            }
        }
        None
    }
}

/// Whether the ant is walking, and past its last contact.
fn can_meet(ant: &Ant) -> bool {
    ant.state != AntState::Resting
        && ant.pause <= 0.0
        && ant.contact_rest <= 0.0
        && ant.push.is_none()
}

/// Whether two ants walk toward each other, within `reach`.
fn are_head_on(a: &Ant, b: &Ant, reach: f32, world: &World) -> bool {
    let between: Vec2 = b.position - a.position;
    between.length_squared() < reach * reach
        && a.direction().dot(b.direction()) < -0.5
        && a.direction().dot(between) > 0.0
        && b.direction().dot(between) < 0.0
        && !world.is_blocked(a.position + between / 2.0)
}

/// What an ant remembers of `contacts` after walking `distance` millimetres.
pub(crate) fn fade(contacts: f32, distance: f32) -> f32 {
    contacts * (-distance / MEMORY).exp()
}

/// Share of its usual marks that an ant lays after meeting others: 1 without any
/// recent contact, `params.crowded_marks` after 10 contacts over 20 cm.
pub(crate) fn marks_left(contacts: f32, params: &AntParams) -> f32 {
    params.crowded_marks.powf(contacts / CROWDED)
}
