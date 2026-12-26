//! Runs experiments.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use forage_core::{AntState, Edit, ForageParams, Simulation, Vec2};

use crate::error::BenchError;
use crate::experiment::{Count, Experiment};

/// What one run counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunResult {
    /// Events on the first side.
    pub first: u32,
    /// Events on the second side.
    pub second: u32,
}

impl RunResult {
    /// Share of the events on the first side, if there were any.
    pub fn first_share(&self) -> Option<f32> {
        let events = self.first + self.second;
        (events > 0).then_some(self.first as f32 / events as f32)
    }
}

/// Whether the segments `a` and `b` cross.
fn cross(a: [Vec2; 2], b: [Vec2; 2]) -> bool {
    let side = |line: [Vec2; 2], p: Vec2| (line[1] - line[0]).perp_dot(p - line[0]) >= 0.0;
    side(a, b[0]) != side(a, b[1]) && side(b, a[0]) != side(b, a[1])
}

/// Runs `experiment` once with the random `seed`.
pub fn run_once(
    experiment: &Experiment,
    params: &ForageParams,
    seed: u64,
) -> Result<RunResult, BenchError> {
    let failed = |source| BenchError::Simulation {
        name: experiment.name.clone(),
        source,
    };
    let mut params = params.clone();
    params.ants.count = experiment.ants;
    let map = experiment.map().map_err(failed)?;
    let mut sim = Simulation::new(map, experiment.cell_size, params, Some(seed)).map_err(failed)?;
    let mut late = experiment.late_food.clone();
    let mut result = RunResult {
        first: 0,
        second: 0,
    };
    let mut before: Vec<(Vec2, AntState)> = Vec::new();
    let steps = (experiment.minutes * 60.0 / experiment.step).round() as u64;
    for i in 0..steps {
        let minute = i as f32 * experiment.step / 60.0;
        while let Some(index) = late.iter().position(|l| l.minute <= minute) {
            let food = late.remove(index).food;
            sim.apply(Edit::AddFood {
                position: food.position,
                radius: food.radius,
                amount: food.amount,
                sugar: food.sugar,
            })
            .map_err(failed)?;
        }
        before.clear();
        before.extend(sim.ants().iter().map(|a| (a.position, a.state)));
        sim.step(experiment.step);
        if minute < experiment.count_from {
            continue;
        }
        for (ant, &(position, state)) in sim.ants().iter().zip(&before) {
            let (first, second) = match experiment.count {
                Count::Crossings { first, second } => {
                    let step = [position, ant.position];
                    (cross(step, first), cross(step, second))
                }
                Count::Loads { first, second } => {
                    let loaded = state == AntState::Searching && ant.state == AntState::Carrying;
                    let nearer_first =
                        ant.position.distance(first) <= ant.position.distance(second);
                    (loaded && nearer_first, loaded && !nearer_first)
                }
            };
            result.first += u32::from(first);
            result.second += u32::from(second);
        }
    }
    Ok(result)
}

/// Runs every experiment with seeds 1, 2, 3..., on `threads` threads. The results
/// are in the order of the experiments and seeds, whatever the number of threads.
pub fn run_all(
    experiments: &[Experiment],
    params: &ForageParams,
    threads: usize,
) -> Result<Vec<Vec<RunResult>>, BenchError> {
    let jobs: Vec<(usize, u64)> = experiments
        .iter()
        .enumerate()
        .flat_map(|(i, e)| (1..=e.runs).map(move |seed| (i, seed)))
        .collect();
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::with_capacity(jobs.len()));
    std::thread::scope(|scope| {
        for _ in 0..threads.max(1) {
            scope.spawn(|| {
                while let Some(&(i, seed)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let result = run_once(&experiments[i], params, seed);
                    done.lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .push(((i, seed), result));
                }
            });
        }
    });
    let mut done = done.into_inner().unwrap_or_else(|e| e.into_inner());
    done.sort_by_key(|(job, _)| *job);
    let mut results = vec![Vec::new(); experiments.len()];
    for ((i, _), result) in done {
        results[i].push(result?);
    }
    Ok(results)
}
