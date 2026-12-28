//! Runs experiments.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use forage_core::{Ant, AntState, ForageParams, ForageResult, Simulation, Vec2};

use crate::error::BenchError;
use crate::experiment::{Count, Experiment, LateFood};

/// What one run counted.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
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

/// The ants there before and after a step, with their former position and state. An ant
/// that dies shifts the next ones in the list: they are told apart by their id, which only
/// grows along the list.
fn moves<'a>(
    before: &'a [(u32, Vec2, AntState)],
    ants: &'a [Ant],
) -> impl Iterator<Item = (&'a Ant, Vec2, AntState)> {
    let mut before = before.iter().peekable();
    ants.iter().filter_map(move |ant| {
        while before.next_if(|(id, ..)| *id < ant.id).is_some() {}
        let &(_, position, state) = before.next_if(|(id, ..)| *id == ant.id)?;
        Some((ant, position, state))
    })
}

/// Time between two counts of the ants drinking, in seconds.
const COUNT_EVERY: f64 = 300.0;
/// What each count weighs in a [`RunResult`].
const COUNT_WEIGHT: u32 = 1000;

/// Counts the ants drinking at two sources, see [`Count::Drinking`].
#[derive(Debug, Default)]
struct Drinkers {
    /// Time of the next count, once an ant has drunk.
    next: Option<f64>,
    /// Which source led first.
    leader: Option<usize>,
}

impl Drinkers {
    fn count(&mut self, sim: &Simulation, sources: [Vec2; 2], result: &mut RunResult) {
        let Some(next) = self.next else {
            if sim.ants().iter().any(Ant::is_drinking) {
                self.next = Some(sim.time() + COUNT_EVERY);
            }
            return;
        };
        if sim.time() < next {
            return;
        }
        self.next = Some(next + COUNT_EVERY);
        let mut drinking = [0u32; 2];
        for ant in sim.ants().iter().filter(|a| a.is_drinking()) {
            let [first, second] = sources.map(|s| ant.position.distance(s));
            drinking[usize::from(second < first)] += 1;
        }
        let total = drinking[0] + drinking[1];
        if self.leader.is_none() && drinking[0] != drinking[1] {
            self.leader = Some(usize::from(drinking[1] > drinking[0]));
        }
        let leading = COUNT_WEIGHT * drinking[self.leader.unwrap_or(0)];
        if let Some(leading) = leading.checked_div(total) {
            result.first += leading;
            result.second += COUNT_WEIGHT - leading;
        }
    }
}

/// Runs an experiment step by step, and counts what its publication counts.
#[derive(Debug)]
pub struct Observer {
    experiment: Experiment,
    /// Food still to bring.
    late: Vec<LateFood>,
    result: RunResult,
    drinkers: Drinkers,
    /// When an ant first drank, in minutes.
    first_drink: Option<f32>,
    steps: u64,
    before: Vec<(u32, Vec2, AntState)>,
}

impl Observer {
    /// Ready to count from the start of a run of `experiment`.
    pub fn new(experiment: &Experiment) -> Self {
        Self {
            late: experiment.late_food.clone(),
            experiment: experiment.clone(),
            result: RunResult::default(),
            drinkers: Drinkers::default(),
            first_drink: None,
            steps: 0,
            before: Vec::new(),
        }
    }

    /// What was counted so far.
    pub fn result(&self) -> RunResult {
        self.result
    }

    /// Advances `sim`, which [`Experiment::start`] made, by a step of `dt` seconds. Brings
    /// the food that comes late.
    pub fn step(&mut self, sim: &mut Simulation, dt: f32) -> ForageResult<()> {
        let minute = self.steps as f32 * dt / 60.0;
        self.steps += 1;
        if self.first_drink.is_none() && sim.ants().iter().any(Ant::is_drinking) {
            self.first_drink = Some(minute);
        }
        let first_drink = self.first_drink;
        let is_due = |late: &LateFood| {
            let from = if late.after_first_drink {
                first_drink
            } else {
                Some(0.0)
            };
            from.is_some_and(|from| from + late.minute <= minute)
        };
        while let Some(index) = self.late.iter().position(is_due) {
            sim.bring_food(&self.late.remove(index).food)?;
        }
        self.before.clear();
        self.before
            .extend(sim.ants().iter().map(|a| (a.id, a.position, a.state)));
        sim.step(dt);
        if minute >= self.experiment.count_from {
            self.count(sim);
        }
        Ok(())
    }

    /// Counts what the last step of `sim` did.
    fn count(&mut self, sim: &Simulation) {
        let result = &mut self.result;
        match self.experiment.count {
            Count::Drinking { first, second } => self.drinkers.count(sim, [first, second], result),
            Count::DrinkingAt { first, second } => {
                self.drinkers.leader = Some(0);
                self.drinkers.count(sim, [first, second], result);
            }
            Count::Crossings { first, second } => {
                for (ant, position, _) in moves(&self.before, sim.ants()) {
                    let step = [position, ant.position];
                    result.first += u32::from(cross(step, first));
                    result.second += u32::from(cross(step, second));
                }
            }
            Count::Loads { first, second } => {
                for (ant, _, state) in moves(&self.before, sim.ants()) {
                    if state != AntState::Searching || ant.state != AntState::Carrying {
                        continue;
                    }
                    if ant.position.distance(first) <= ant.position.distance(second) {
                        result.first += 1;
                    } else {
                        result.second += 1;
                    }
                }
            }
        }
    }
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
    let mut sim = experiment.start(params, Some(seed)).map_err(failed)?;
    let mut observer = Observer::new(experiment);
    let steps = (experiment.minutes * 60.0 / experiment.step).round() as u64;
    for _ in 0..steps {
        observer.step(&mut sim, experiment.step).map_err(failed)?;
    }
    Ok(observer.result())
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

#[cfg(test)]
mod tests {
    use super::*;

    fn ant(id: u32, x: f32) -> Ant {
        let mut ant = Ant::new(Vec2::new(x, 0.0), 0.0, Vec2::ZERO);
        ant.id = id;
        ant
    }

    #[test]
    fn a_death_does_not_mix_up_the_ants() {
        let state = AntState::Searching;
        let before = [0, 1, 2, 3].map(|id| (id, Vec2::new(id as f32, 0.0), state));
        // Ant 1 died, ant 4 was born.
        let after = [ant(0, 0.1), ant(2, 2.1), ant(3, 3.1), ant(4, 0.0)];
        let moved: Vec<(u32, f32)> = moves(&before, &after)
            .map(|(ant, from, _)| (ant.id, from.x))
            .collect();
        assert_eq!(moved, [(0, 0.0), (2, 2.0), (3, 3.0)]);
    }
}
