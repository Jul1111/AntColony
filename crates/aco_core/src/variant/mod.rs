//! ACO variants.
//!
//! A variant decides how an ant picks its next node and how pheromones evolve.
//! To add one: implement [`AcoVariant`], add a [`VariantConfig`] entry and map it in
//! [`VariantConfig::build`].

mod acs;
mod max_min;

pub use acs::AntColonySystem;
pub use max_min::{DepositSource, MaxMinAntSystem};

use std::fmt::Debug;

use rand::RngExt;
use serde::{Deserialize, Serialize};

use crate::error::AcoResult;
use crate::pheromone::PheromoneMatrix;
use crate::tour::Tour;
use crate::SimRng;

/// Read-only data an ant needs to pick its next node.
#[derive(Debug, Clone, Copy)]
pub struct TransitionContext<'a> {
    /// Current pheromone levels.
    pub pheromones: &'a PheromoneMatrix,
    /// Heuristic visibility `η(i, j) = 1 / d(i, j)`, row-major `n × n`.
    pub heuristic: &'a [f64],
    /// Pheromone weight (α).
    pub alpha: f64,
    /// Heuristic weight (β).
    pub beta: f64,
}

impl TransitionContext<'_> {
    /// Desirability `τ(i, j)^α · η(i, j)^β` of moving from `i` to `j`.
    pub fn attractiveness(&self, i: usize, j: usize) -> f64 {
        let n = self.pheromones.size();
        self.pheromones.get(i, j).powf(self.alpha) * self.heuristic[i * n + j].powf(self.beta)
    }
}

/// Data available to the end-of-iteration pheromone update.
#[derive(Debug, Clone, Copy)]
pub struct GlobalUpdateContext<'a> {
    /// Best tour of the iteration that just ended.
    pub iteration_best: &'a Tour,
    /// Best tour since the last reset (may equal `iteration_best`).
    pub best_so_far: &'a Tour,
    /// Global evaporation rate (ρ).
    pub evaporation: f64,
    /// Deposit factor (Q).
    pub deposit: f64,
}

/// Behaviour of an ACO variant, called at three points of the algorithm.
pub trait AcoVariant: Debug + Send + Sync {
    /// Short human readable name.
    fn name(&self) -> &'static str;

    /// Picks the next node among the non-empty `candidates` (unvisited nodes).
    fn choose_next(
        &self,
        current: usize,
        candidates: &[usize],
        ctx: &TransitionContext<'_>,
        rng: &mut SimRng,
    ) -> usize;

    /// Called each time an ant crosses edge `(from, to)`. Default: nothing.
    fn local_update(&self, _from: usize, _to: usize, _pheromones: &mut PheromoneMatrix) {}

    /// Called once every ant has completed its tour.
    fn global_update(&self, ctx: &GlobalUpdateContext<'_>, pheromones: &mut PheromoneMatrix);

    /// Called after pheromones are reset to τ₀. Default: nothing.
    fn on_reset(&self, _pheromones: &mut PheromoneMatrix) {}
}

/// Identifies a variant without its parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VariantKind {
    /// Ant Colony System.
    Acs,
    /// MAX-MIN Ant System.
    MaxMin,
}

impl VariantKind {
    /// Every known variant, in display order.
    pub const ALL: [Self; 2] = [Self::Acs, Self::MaxMin];

    /// Human readable name.
    pub fn label(self) -> &'static str {
        match self {
            Self::Acs => "Ant Colony System",
            Self::MaxMin => "MAX-MIN Ant System",
        }
    }
}

/// Declarative description of a variant, loaded from configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum VariantConfig {
    /// Ant Colony System (Dorigo & Gambardella, 1997).
    Acs {
        /// Probability of exploiting the best edge instead of sampling (q₀), in `[0, 1]`.
        q0: f64,
        /// Local evaporation rate (ξ), in `[0, 1]`.
        local_evaporation: f64,
    },
    /// MAX-MIN Ant System (Stützle & Hoos, 2000).
    MaxMin {
        /// Lower pheromone bound.
        tau_min: f64,
        /// Upper pheromone bound.
        tau_max: f64,
        /// Which tour deposits pheromone.
        deposit_source: DepositSource,
    },
}

impl VariantConfig {
    /// Which variant this configures.
    pub fn kind(&self) -> VariantKind {
        match self {
            Self::Acs { .. } => VariantKind::Acs,
            Self::MaxMin { .. } => VariantKind::MaxMin,
        }
    }

    /// Checks the variant parameters.
    pub fn validate(&self) -> AcoResult<()> {
        match self {
            Self::Acs {
                q0,
                local_evaporation,
            } => AntColonySystem::validate(*q0, *local_evaporation),
            Self::MaxMin {
                tau_min, tau_max, ..
            } => MaxMinAntSystem::validate(*tau_min, *tau_max),
        }
    }

    /// Builds the variant. `initial_pheromone` is τ₀, used by ACS local updates.
    pub fn build(&self, initial_pheromone: f64) -> Box<dyn AcoVariant> {
        match *self {
            Self::Acs {
                q0,
                local_evaporation,
            } => Box::new(AntColonySystem {
                q0,
                local_evaporation,
                initial_pheromone,
            }),
            Self::MaxMin {
                tau_min,
                tau_max,
                deposit_source,
            } => Box::new(MaxMinAntSystem {
                tau_min,
                tau_max,
                deposit_source,
            }),
        }
    }
}

/// Random-proportional rule: picks `j` with probability `attractiveness(i, j) / Σ`.
///
/// Falls back to a uniform pick when every weight is zero or not finite.
pub fn proportional_choice(
    current: usize,
    candidates: &[usize],
    ctx: &TransitionContext<'_>,
    rng: &mut SimRng,
) -> usize {
    let weights: Vec<f64> = candidates
        .iter()
        .map(|&j| ctx.attractiveness(current, j))
        .collect();
    let total: f64 = weights.iter().sum();
    if !(total.is_finite() && total > 0.0) {
        return candidates[rng.random_range(0..candidates.len())];
    }
    let mut threshold = rng.random::<f64>() * total;
    for (&j, &w) in candidates.iter().zip(&weights) {
        if threshold < w {
            return j;
        }
        threshold -= w;
    }
    // Floating point rounding can leave a tiny remainder: take the last candidate.
    candidates[candidates.len() - 1]
}

/// Deposits `amount` on every edge of `tour`.
pub fn deposit_on_tour(tour: &Tour, amount: f64, pheromones: &mut PheromoneMatrix) {
    for (a, b) in tour.edges() {
        pheromones.deposit(a, b, amount);
    }
}
