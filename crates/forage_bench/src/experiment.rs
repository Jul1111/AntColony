//! Description of an experiment, loaded from TOML.

use std::path::Path;

use forage_core::{
    FoodSpec, ForageParams, ForageResult, Grid, Map, NestSpec, Shape, Simulation, Vec2,
};
use serde::Deserialize;

use crate::error::BenchError;
use crate::run::RunResult;

/// A published experiment and how to replay it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Experiment {
    /// Title.
    pub name: String,
    /// Whether it is part of the exam: experiments that must never be used to choose
    /// the parameters.
    #[serde(default)]
    pub exam: bool,
    /// What was assumed to replay it, because the publication does not tell it.
    pub assumptions: String,
    /// Number of runs, each with its own seed.
    pub runs: u64,
    /// Number of ants.
    pub ants: usize,
    /// Share of them that bring food, 0 to 1, when the publication tells how many ants
    /// come: replaces `ants.forager_share` of the parameters.
    #[serde(default)]
    pub forager_share: Option<f32>,
    /// Simulated duration, in minutes.
    pub minutes: f32,
    /// Counting starts after this time, in minutes.
    pub count_from: f32,
    /// Duration of a step, in seconds.
    pub step: f32,
    /// Side of a grid cell, in millimetres.
    pub cell_size: f32,
    /// Where it takes place.
    pub arena: Arena,
    /// Food added during the experiment.
    #[serde(default)]
    pub late_food: Vec<LateFood>,
    /// What is counted.
    pub count: Count,
    /// What the publication reports.
    pub checks: Vec<Check>,
}

/// Nest, food and walls.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Arena {
    /// Width, in millimetres.
    pub width: f32,
    /// Height, in millimetres.
    pub height: f32,
    /// The nest.
    pub nest: NestSpec,
    /// Food present from the start.
    pub food: Vec<FoodSpec>,
    /// Where ants can walk; everywhere when empty.
    #[serde(default)]
    pub open: Vec<Shape>,
}

/// Food added during the experiment.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LateFood {
    /// When, in minutes.
    pub minute: f32,
    /// Whether `minute` counts from the first drink instead of from the start.
    #[serde(default)]
    pub after_first_drink: bool,
    /// The source.
    pub food: FoodSpec,
}

/// Events counted on the first and on the second side.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Count {
    /// Ants crossing one of two lines, in either direction.
    Crossings {
        /// Ends of the line across the first branch.
        first: [Vec2; 2],
        /// Ends of the line across the second branch.
        second: [Vec2; 2],
    },
    /// Loads of food taken nearest to one of two places.
    Loads {
        /// First source.
        first: Vec2,
        /// Second source.
        second: Vec2,
    },
    /// Ants drinking nearest to one of two places, every 5 minutes.
    DrinkingAt {
        /// First source.
        first: Vec2,
        /// Second source.
        second: Vec2,
    },
    /// Ants drinking nearest to one of two places, every 5 minutes from the first
    /// drink. The first side is the one that leads at the first count without a tie;
    /// each count weighs the same.
    Drinking {
        /// One source.
        first: Vec2,
        /// The other source.
        second: Vec2,
    },
}

/// A published result.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Check {
    /// What the publication says, in a few words.
    pub published: String,
    /// Where it says so.
    pub source: String,
    /// How it is checked.
    pub expect: Expectation,
}

/// How a published result is checked.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Expectation {
    /// More than `share` of the events on the same side, whichever it is.
    OneSide {
        /// Share of the events, 0.5 to 1.
        share: f32,
        /// How many runs must do so.
        runs: Runs,
    },
    /// No side with more than `share` of the events.
    BothSides {
        /// Share of the events, 0.5 to 1.
        share: f32,
        /// How many runs must do so.
        runs: Runs,
    },
    /// More than `share` of the events on the first side.
    FirstSide {
        /// Share of the events, 0.5 to 1.
        share: f32,
        /// How many runs must do so.
        runs: Runs,
    },
    /// Share of the events on the first side, on average over the runs: the side that
    /// led at the start with [`Count::Drinking`].
    Leader {
        /// Least.
        min: f32,
        /// Most.
        max: f32,
    },
    /// Events per minute on both sides, on average over the runs.
    Rate {
        /// Least.
        min: f32,
        /// Most.
        max: f32,
    },
}

/// How many runs must agree with the publication.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Runs {
    /// Every run ("always").
    All,
    /// More than half of them ("most").
    Most,
}

/// Outcome of a check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    /// Whether the simulation agrees with the publication.
    pub agrees: bool,
    /// What the simulation gave.
    pub simulated: String,
}

impl Experiment {
    /// Parses and checks an experiment.
    pub fn parse(text: &str) -> Result<Self, String> {
        let experiment: Self = toml::from_str(text).map_err(|e| e.to_string())?;
        experiment.validate()?;
        Ok(experiment)
    }

    /// Loads an experiment from a file.
    pub fn load(path: &Path) -> Result<Self, BenchError> {
        let text = std::fs::read_to_string(path).map_err(|source| BenchError::Io {
            path: path.into(),
            source,
        })?;
        Self::parse(&text).map_err(|message| BenchError::Invalid {
            path: path.into(),
            message,
        })
    }

    fn validate(&self) -> Result<(), String> {
        for (name, value) in [
            ("minutes", self.minutes),
            ("step", self.step),
            ("cell_size", self.cell_size),
        ] {
            if !(value.is_finite() && value > 0.0) {
                return Err(format!("{name} must be a positive number"));
            }
        }
        if !(0.0..self.minutes).contains(&self.count_from) {
            return Err("count_from must be in [0, minutes)".into());
        }
        if self.runs == 0 || self.ants == 0 {
            return Err("runs and ants must be at least 1".into());
        }
        if self.checks.is_empty() {
            return Err("checks is empty".into());
        }
        for food in &self.late_food {
            if !(0.0..self.minutes).contains(&food.minute) {
                return Err("late_food.minute must be in [0, minutes)".into());
            }
        }
        for check in &self.checks {
            match check.expect {
                Expectation::OneSide { share, .. }
                | Expectation::BothSides { share, .. }
                | Expectation::FirstSide { share, .. } => {
                    if !(0.5..1.0).contains(&share) {
                        return Err("expect.share must be in [0.5, 1)".into());
                    }
                }
                Expectation::Rate { min, max } | Expectation::Leader { min, max } => {
                    if !(min >= 0.0 && max >= min) {
                        return Err("expect.max must be >= expect.min >= 0".into());
                    }
                }
            }
        }
        // Reports unusable arenas (nest in a wall...) before anything runs.
        self.map()
            .and_then(|map| map.build(self.cell_size))
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// The colony of the experiment, ready to run with `params` and a random `seed` (drawn
    /// when `None`).
    pub fn start(&self, params: &ForageParams, seed: Option<u64>) -> ForageResult<Simulation> {
        let mut params = params.clone();
        params.ants.count = self.ants;
        if let Some(share) = self.forager_share {
            params.ants.forager_share = share;
        }
        Simulation::new(self.map()?, self.cell_size, params, seed)
    }

    /// The map of the experiment: everything outside `arena.open` is a wall.
    pub fn map(&self) -> ForageResult<Map> {
        let arena = &self.arena;
        let mut map = Map {
            name: self.name.clone(),
            width: arena.width,
            height: arena.height,
            nest: arena.nest.clone(),
            food: arena.food.clone(),
            walls: Vec::new(),
        };
        if arena.open.is_empty() {
            return Ok(map);
        }
        // Checks the sizes before a grid is made from them.
        map.build(self.cell_size)?;
        let size = Vec2::new(arena.width, arena.height);
        let mut walls = Grid::covering(size, self.cell_size, true);
        for y in 0..walls.height() {
            for x in 0..walls.width() {
                let centre = walls.cell_center(x, y);
                *walls.get_mut(x, y) = !arena.open.iter().any(|shape| shape.contains(centre));
            }
        }
        map.walls = vec![Shape::from_walls(&walls)];
        Ok(map)
    }
}

impl Check {
    /// Compares the `results` of an experiment that counted for `minutes`.
    pub fn verdict(&self, results: &[RunResult], minutes: f32) -> Verdict {
        let sided = |agree: &dyn Fn(f32) -> bool, runs: Runs| {
            let agreeing = results
                .iter()
                .filter(|r| r.first_share().is_some_and(agree))
                .count();
            Verdict {
                agrees: match runs {
                    Runs::All => agreeing == results.len(),
                    Runs::Most => 2 * agreeing > results.len(),
                },
                simulated: format!("{agreeing} of {} runs", results.len()),
            }
        };
        match self.expect {
            Expectation::OneSide { share, runs } => {
                sided(&|first| first.max(1.0 - first) > share, runs)
            }
            Expectation::BothSides { share, runs } => {
                sided(&|first| first.max(1.0 - first) <= share, runs)
            }
            Expectation::FirstSide { share, runs } => sided(&|first| first > share, runs),
            Expectation::Leader { min, max } => {
                let shares: Vec<f32> = results.iter().filter_map(RunResult::first_share).collect();
                let mean = shares.iter().sum::<f32>() / shares.len().max(1) as f32;
                Verdict {
                    agrees: (min..=max).contains(&mean),
                    simulated: format!("{:.0} %", 100.0 * mean),
                }
            }
            Expectation::Rate { min, max } => {
                let events: u32 = results.iter().map(|r| r.first + r.second).sum();
                let rate = events as f32 / (results.len().max(1) as f32 * minutes);
                Verdict {
                    agrees: (min..=max).contains(&rate),
                    simulated: format!("{rate:.0} per minute"),
                }
            }
        }
    }
}
