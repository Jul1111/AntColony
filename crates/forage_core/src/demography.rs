//! Births and deaths of workers.

use rand::{RngExt, SeedableRng};

use crate::ant::{Ant, AntState};
use crate::params::ForageParams;
use crate::SimRng;

/// Seconds in a day.
const DAY: f64 = 86_400.0;
/// Told apart from the seed of the ants, whose moves must not depend on births.
const STREAM: u64 = 0x6272_6f6f_6421;

/// The workers that came and went since the start of a run.
#[derive(Debug)]
pub(crate) struct Demography {
    pub born: u64,
    pub died: u64,
    /// Eggs, larvae and pupae.
    pub brood: f64,
    rng: SimRng,
}

impl Demography {
    /// A colony that was fed until now: as much brood as its queen can keep up.
    pub fn new(params: &ForageParams, seed: u64) -> Self {
        let colony = &params.colony;
        Self {
            born: 0,
            died: 0,
            brood: f64::from(colony.eggs_per_day) * f64::from(colony.brood_days),
            rng: SimRng::seed_from_u64(seed ^ STREAM),
        }
    }

    /// Workers alive, out of `count` at the start.
    pub fn workers(&self, count: usize) -> usize {
        (count as u64 + self.born).saturating_sub(self.died) as usize
    }

    /// Lets `dt` seconds pass. `params.ants.count` is the number of workers alive.
    pub fn update(&mut self, ants: &mut Vec<Ant>, fullness: f64, params: &ForageParams, dt: f32) {
        let colony = &params.colony;
        let days = f64::from(dt) / DAY;
        self.brood += f64::from(colony.eggs_per_day) * fullness * days;
        if self.happens(self.brood / f64::from(colony.brood_days) * days) {
            self.brood = (self.brood - 1.0).max(0.0);
            self.born += 1;
        }
        if colony.lifespan_days <= 0.0 {
            return;
        }
        let rate = days / f64::from(colony.lifespan_days);
        let is_outside = |ant: &Ant| ant.state != AntState::Resting;
        let outside = ants.iter().filter(|ant| is_outside(ant)).count();
        let inside = params.ants.count.saturating_sub(outside);
        if self.happens(outside as f64 * f64::from(colony.outside_risk) * rate) {
            let unlucky = self.rng.random_range(0..outside);
            let index = (0..ants.len())
                .filter(|&i| is_outside(&ants[i]))
                .nth(unlucky);
            if let Some(index) = index {
                ants.remove(index);
                self.died += 1;
            }
        }
        if self.happens(inside as f64 * rate) {
            self.died += 1;
            // Another worker takes the place of a forager, unless too few are left.
            if ants.len() > params.ants.foragers_among(params.ants.count - 1) {
                if let Some(index) = ants.iter().rposition(|ant| !is_outside(ant)) {
                    ants.remove(index);
                }
            }
        }
    }

    /// Draws an event of chance `chance`, at most one per step.
    fn happens(&mut self, chance: f64) -> bool {
        chance > 0.0 && self.rng.random::<f64>() < chance
    }
}
