//! Ant Colony System.

use rand::RngExt;

use super::{proportional_choice, AcoVariant, GlobalUpdateContext, TransitionContext};
use crate::error::AcoResult;
use crate::params::unit_interval;
use crate::pheromone::PheromoneMatrix;
use crate::SimRng;

/// Ant Colony System (Dorigo & Gambardella, 1997).
///
/// - Transition: with probability `q0` take the most attractive edge, otherwise
///   sample with the random-proportional rule.
/// - Local update: `τ ← (1 − ξ)·τ + ξ·τ₀` on every crossed edge, which pushes
///   following ants toward unexplored edges.
/// - Global update: only the best-so-far tour evaporates and receives `ρ·Q/L`.
#[derive(Debug, Clone, PartialEq)]
pub struct AntColonySystem {
    /// Exploitation probability (q₀).
    pub q0: f64,
    /// Local evaporation rate (ξ).
    pub local_evaporation: f64,
    /// Initial pheromone (τ₀), target of the local update.
    pub initial_pheromone: f64,
}

impl AntColonySystem {
    pub(crate) fn validate(q0: f64, local_evaporation: f64) -> AcoResult<()> {
        unit_interval("variant.q0", q0)?;
        unit_interval("variant.local_evaporation", local_evaporation)
    }
}

impl AcoVariant for AntColonySystem {
    fn name(&self) -> &'static str {
        "Ant Colony System"
    }

    fn choose_next(
        &self,
        current: usize,
        candidates: &[usize],
        ctx: &TransitionContext<'_>,
        rng: &mut SimRng,
    ) -> usize {
        if rng.random::<f64>() < self.q0 {
            candidates
                .iter()
                .copied()
                .max_by(|&a, &b| {
                    ctx.attractiveness(current, a)
                        .total_cmp(&ctx.attractiveness(current, b))
                })
                .unwrap_or(candidates[0])
        } else {
            proportional_choice(current, candidates, ctx, rng)
        }
    }

    fn local_update(&self, from: usize, to: usize, pheromones: &mut PheromoneMatrix) {
        let xi = self.local_evaporation;
        let updated = (1.0 - xi) * pheromones.get(from, to) + xi * self.initial_pheromone;
        pheromones.set(from, to, updated);
    }

    fn global_update(&self, ctx: &GlobalUpdateContext<'_>, pheromones: &mut PheromoneMatrix) {
        let rho = ctx.evaporation;
        let delta = ctx.deposit / ctx.best_so_far.length();
        for (a, b) in ctx.best_so_far.edges() {
            let updated = (1.0 - rho) * pheromones.get(a, b) + rho * delta;
            pheromones.set(a, b, updated);
        }
    }
}
