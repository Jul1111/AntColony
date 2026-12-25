//! MAX-MIN Ant System.

use serde::{Deserialize, Serialize};

use super::{
    deposit_on_tour, proportional_choice, AcoVariant, GlobalUpdateContext, TransitionContext,
};
use crate::error::{AcoError, AcoResult};
use crate::params::positive;
use crate::pheromone::PheromoneMatrix;
use crate::SimRng;

/// Which tour deposits pheromone in MAX-MIN Ant System.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DepositSource {
    /// Best tour of the current iteration (more exploration).
    IterationBest,
    /// Best tour since the last reset (faster convergence).
    BestSoFar,
}

/// MAX-MIN Ant System (Stützle & Hoos, 2000).
///
/// - Transition: random-proportional rule.
/// - Global update: every edge evaporates, a single tour deposits `Q/L`, then
///   all levels are clamped to `[τmin, τmax]` to avoid stagnation.
#[derive(Debug, Clone, PartialEq)]
pub struct MaxMinAntSystem {
    /// Lower pheromone bound.
    pub tau_min: f64,
    /// Upper pheromone bound.
    pub tau_max: f64,
    /// Which tour deposits.
    pub deposit_source: DepositSource,
}

impl MaxMinAntSystem {
    pub(crate) fn validate(tau_min: f64, tau_max: f64) -> AcoResult<()> {
        positive("variant.tau_min", tau_min)?;
        positive("variant.tau_max", tau_max)?;
        if tau_min >= tau_max {
            return Err(AcoError::param(
                "variant.tau_min",
                "must be lower than variant.tau_max",
            ));
        }
        Ok(())
    }
}

impl AcoVariant for MaxMinAntSystem {
    fn name(&self) -> &'static str {
        "MAX-MIN Ant System"
    }

    fn choose_next(
        &self,
        current: usize,
        candidates: &[usize],
        ctx: &TransitionContext<'_>,
        rng: &mut SimRng,
    ) -> usize {
        proportional_choice(current, candidates, ctx, rng)
    }

    fn global_update(&self, ctx: &GlobalUpdateContext<'_>, pheromones: &mut PheromoneMatrix) {
        pheromones.evaporate(ctx.evaporation);
        let tour = match self.deposit_source {
            DepositSource::IterationBest => ctx.iteration_best,
            DepositSource::BestSoFar => ctx.best_so_far,
        };
        deposit_on_tour(tour, ctx.deposit / tour.length(), pheromones);
        pheromones.clamp(self.tau_min, self.tau_max);
    }

    fn on_reset(&self, pheromones: &mut PheromoneMatrix) {
        pheromones.clamp(self.tau_min, self.tau_max);
    }
}
