//! The colony: drives ants step by step and applies the variant's updates.

use rand::{RngExt, SeedableRng};

use crate::ant::Ant;
use crate::error::AcoResult;
use crate::instance::Instance;
use crate::params::ColonyParams;
use crate::pheromone::PheromoneMatrix;
use crate::tour::Tour;
use crate::variant::{AcoVariant, GlobalUpdateContext, TransitionContext};
use crate::SimRng;

/// Summary of one completed iteration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IterationStats {
    /// Iteration number, starting at 1.
    pub iteration: u64,
    /// Length of the best tour of this iteration.
    pub iteration_best: f64,
    /// Mean tour length over all ants of this iteration.
    pub mean: f64,
    /// Length of the best tour since the last reset.
    pub best_so_far: f64,
}

/// Full report of a completed iteration.
#[derive(Debug, Clone, PartialEq)]
pub struct IterationReport {
    /// Aggregated numbers.
    pub stats: IterationStats,
    /// Best tour of this iteration.
    pub iteration_best: Tour,
    /// Whether this iteration improved the best-so-far tour.
    pub improved: bool,
}

/// Result of a single [`Colony::step`].
#[derive(Debug, Clone, PartialEq)]
pub enum StepOutcome {
    /// Every ant moved one node; the iteration continues.
    Moved,
    /// The move closed every tour and the iteration ended.
    IterationCompleted(Box<IterationReport>),
}

/// An ant colony solving one TSP instance.
#[derive(Debug)]
pub struct Colony {
    instance: Instance,
    params: ColonyParams,
    seed: u64,
    rng: SimRng,
    heuristic: Vec<f64>,
    pheromones: PheromoneMatrix,
    variant: Box<dyn AcoVariant>,
    ants: Vec<Ant>,
    iteration: u64,
    best: Option<Tour>,
    history: Vec<IterationStats>,
}

impl Colony {
    /// Builds a colony after validating `params`.
    pub fn new(instance: Instance, params: ColonyParams) -> AcoResult<Self> {
        params.validate()?;
        let seed = params.seed.unwrap_or_else(rand::random);
        let n = instance.len();
        let heuristic = (0..n * n)
            .map(|k| visibility(instance.distance(k / n, k % n)))
            .collect();
        let variant = params.variant.build(params.initial_pheromone);
        let mut colony = Self {
            pheromones: PheromoneMatrix::new(n, params.initial_pheromone),
            rng: SimRng::seed_from_u64(seed),
            instance,
            params,
            seed,
            heuristic,
            variant,
            ants: Vec::new(),
            iteration: 0,
            best: None,
            history: Vec::new(),
        };
        colony.reset();
        Ok(colony)
    }

    /// Restarts from scratch: τ₀ everywhere, no best tour, same seed.
    pub fn reset(&mut self) {
        self.rng = SimRng::seed_from_u64(self.seed);
        self.pheromones.fill(self.params.initial_pheromone);
        self.variant.on_reset(&mut self.pheromones);
        self.iteration = 0;
        self.best = None;
        self.history.clear();
        self.spawn_ants();
    }

    /// Applies new parameters. Pheromones and history are kept; the iteration in
    /// progress restarts when the ant count changes.
    pub fn update_params(&mut self, params: ColonyParams) -> AcoResult<()> {
        params.validate()?;
        let ants_changed = params.ant_count != self.params.ant_count;
        self.variant = params.variant.build(params.initial_pheromone);
        self.params = params;
        if ants_changed {
            self.spawn_ants();
        }
        Ok(())
    }

    /// Moves every ant by one node. Ends the iteration when every tour is closed.
    pub fn step(&mut self) -> StepOutcome {
        let n = self.instance.len();
        for ant in &mut self.ants {
            let from = ant.current();
            let to = if ant.has_visited_all() {
                ant.return_home();
                ant.start()
            } else {
                let ctx = TransitionContext {
                    pheromones: &self.pheromones,
                    heuristic: &self.heuristic,
                    alpha: self.params.alpha,
                    beta: self.params.beta,
                };
                let next = self
                    .variant
                    .choose_next(from, &ant.candidates(), &ctx, &mut self.rng);
                ant.visit(next);
                next
            };
            debug_assert!(to < n);
            self.variant.local_update(from, to, &mut self.pheromones);
        }
        if self.ants.iter().all(Ant::is_done) {
            StepOutcome::IterationCompleted(Box::new(self.finish_iteration()))
        } else {
            StepOutcome::Moved
        }
    }

    /// Runs steps until the current iteration completes.
    pub fn iterate(&mut self) -> IterationReport {
        loop {
            if let StepOutcome::IterationCompleted(report) = self.step() {
                return *report;
            }
        }
    }

    /// The problem instance.
    pub fn instance(&self) -> &Instance {
        &self.instance
    }

    /// Current parameters.
    pub fn params(&self) -> &ColonyParams {
        &self.params
    }

    /// Seed actually in use (drawn at construction when the config had none).
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Current pheromone levels.
    pub fn pheromones(&self) -> &PheromoneMatrix {
        &self.pheromones
    }

    /// Ants of the iteration in progress.
    pub fn ants(&self) -> &[Ant] {
        &self.ants
    }

    /// Name of the active variant.
    pub fn variant_name(&self) -> &'static str {
        self.variant.name()
    }

    /// Number of completed iterations since the last reset.
    pub fn iteration(&self) -> u64 {
        self.iteration
    }

    /// Best tour since the last reset.
    pub fn best(&self) -> Option<&Tour> {
        self.best.as_ref()
    }

    /// Stats of every completed iteration since the last reset.
    pub fn history(&self) -> &[IterationStats] {
        &self.history
    }

    fn spawn_ants(&mut self) {
        let n = self.instance.len();
        self.ants = (0..self.params.ant_count)
            .map(|_| Ant::new(self.rng.random_range(0..n), n))
            .collect();
    }

    fn finish_iteration(&mut self) -> IterationReport {
        let ants = std::mem::take(&mut self.ants);
        let tours: Vec<Tour> = ants
            .into_iter()
            .map(|ant| Tour::new(ant.into_path(), &self.instance))
            .collect();
        let mean = tours.iter().map(Tour::length).sum::<f64>() / tours.len() as f64;
        let iteration_best = tours
            .into_iter()
            .min_by(|a, b| a.length().total_cmp(&b.length()))
            .expect("a colony always has at least one ant");

        let improved = self
            .best
            .as_ref()
            .is_none_or(|best| iteration_best.length() < best.length());
        if improved {
            self.best = Some(iteration_best.clone());
        }
        let best_so_far = self.best.as_ref().expect("best is set above");

        self.variant.global_update(
            &GlobalUpdateContext {
                iteration_best: &iteration_best,
                best_so_far,
                evaporation: self.params.evaporation,
                deposit: self.params.deposit,
            },
            &mut self.pheromones,
        );

        self.iteration += 1;
        let stats = IterationStats {
            iteration: self.iteration,
            iteration_best: iteration_best.length(),
            mean,
            best_so_far: best_so_far.length(),
        };
        self.history.push(stats);
        self.spawn_ants();

        IterationReport {
            stats,
            iteration_best,
            improved,
        }
    }
}

/// Heuristic visibility `1 / d`; coincident nodes get the largest finite value.
fn visibility(distance: f64) -> f64 {
    if distance > 0.0 {
        1.0 / distance
    } else {
        f64::MAX.sqrt()
    }
}
