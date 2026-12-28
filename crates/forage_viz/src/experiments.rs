//! Published experiments that the application can replay, with the counting of the bench.
//!
//! The maps plugin starts one, the simulation plugin runs it, and the HUD shows [`Replay`].

use bevy::prelude::*;
use forage_bench::{Count, Experiment, Observer, RunResult};
use forage_core::{ForageParams, ForageResult, Simulation, Vec2};

/// Files of `experiments/`, easiest to understand first.
const FILES: [&str; 14] = [
    include_str!("../../../experiments/1_equal_bridge.toml"),
    include_str!("../../../experiments/2_short_branch.toml"),
    include_str!("../../../experiments/3_identical_sources.toml"),
    include_str!("../../../experiments/4_rich_and_poor.toml"),
    include_str!("../../../experiments/5_rich_source_later.toml"),
    include_str!("../../../experiments/10_bridge_6_mm.toml"),
    include_str!("../../../experiments/11_bridge_3_mm.toml"),
    include_str!("../../../experiments/exam_1_wide_or_narrow.toml"),
    include_str!("../../../experiments/6_t_maze_1_hole.toml"),
    include_str!("../../../experiments/7_t_maze_3_holes.toml"),
    include_str!("../../../experiments/8_t_maze_9_holes.toml"),
    include_str!("../../../experiments/9_t_maze_27_holes.toml"),
    include_str!("../../../experiments/exam_2_better_feeder_1_3.toml"),
    include_str!("../../../experiments/exam_3_better_feeder_9_27.toml"),
];

/// Seed of a replay: the first run of the validation report.
pub const FIRST_SEED: u64 = 1;

/// The experiments that can be replayed.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct Experiments(pub Vec<Experiment>);

impl Experiments {
    /// The experiments shipped with the application.
    pub fn bundled() -> Self {
        let parse = |text: &&str| Experiment::parse(text).expect("bundled experiments are valid");
        Self(FILES.iter().map(parse).collect())
    }
}

/// The experiment being replayed.
#[derive(Debug)]
pub struct Replay {
    /// What is replayed.
    pub experiment: Experiment,
    /// The colony was changed by hand: this is no longer the experiment.
    pub altered: bool,
    /// Parameters to give back when another map is loaded.
    pub former_params: ForageParams,
    observer: Observer,
    /// What was counted in the run that the last restart ended.
    former: Option<Observer>,
}

impl Replay {
    /// At the start of `experiment`.
    pub fn new(experiment: Experiment, former_params: ForageParams) -> Self {
        Self {
            observer: Observer::new(&experiment),
            experiment,
            altered: false,
            former_params,
            former: None,
        }
    }

    /// Advances `sim` by `dt` seconds. Nothing is counted once the colony was changed by
    /// hand, or after the end. Returns whether this step ended the experiment.
    pub fn step(&mut self, sim: &mut Simulation, dt: f32) -> ForageResult<bool> {
        if self.altered || self.is_over(sim) {
            sim.step(dt);
            return Ok(false);
        }
        self.observer.step(sim, dt)?;
        Ok(self.is_over(sim))
    }

    /// Whether everything was counted.
    pub fn is_over(&self, sim: &Simulation) -> bool {
        // The clock adds many small steps: half of one is less than an error of rounding.
        sim.time() + f64::from(self.experiment.step) / 2.0
            >= f64::from(self.experiment.minutes) * 60.0
    }

    /// Whether the counting has started.
    pub fn is_counting(&self, sim: &Simulation) -> bool {
        sim.time() >= f64::from(self.experiment.count_from) * 60.0
    }

    /// Counts from the start again; [`Replay::resume`] goes back to what was counted.
    pub fn restart(&mut self) {
        self.altered = false;
        let ended = std::mem::replace(&mut self.observer, Observer::new(&self.experiment));
        // Two restarts in a row: the first run is the one to get back.
        self.former.get_or_insert(ended);
    }

    /// Goes on with the counting that the last restart ended.
    pub fn resume(&mut self) {
        if let Some(former) = self.former.take() {
            self.observer = former;
        }
    }

    /// The run that the last restart ended cannot be resumed any more.
    pub fn forget_former(&mut self) {
        self.former = None;
    }

    /// What was counted so far.
    pub fn result(&self) -> RunResult {
        self.observer.result()
    }
}

/// The experiment being replayed, if any.
#[derive(Resource, Debug, Default)]
pub struct CurrentReplay(pub Option<Replay>);

/// What the two sides of `count` are called, the first one first.
pub fn sides(count: &Count) -> [&'static str; 2] {
    let middle = |line: &[Vec2; 2]| (line[0] + line[1]) / 2.0;
    let (first, second) = match count {
        Count::Drinking { .. } => return ["First to lead", "The other"],
        Count::Crossings { first, second } => (middle(first), middle(second)),
        Count::Loads { first, second } | Count::DrinkingAt { first, second } => (*first, *second),
    };
    let apart = first - second;
    match (apart.x.abs() >= apart.y.abs(), apart.x < 0.0, apart.y > 0.0) {
        (true, true, _) => ["Left", "Right"],
        (true, false, _) => ["Right", "Left"],
        (false, _, true) => ["Top", "Bottom"],
        (false, _, false) => ["Bottom", "Top"],
    }
}

/// What `count` counts, in a few words.
pub fn counted(count: &Count) -> &'static str {
    match count {
        Count::Crossings { .. } => "Ants that cross each branch",
        Count::Loads { .. } => "Ants that load food at each source",
        Count::Drinking { .. } | Count::DrinkingAt { .. } => "Ants that drink at each feeder",
    }
}
