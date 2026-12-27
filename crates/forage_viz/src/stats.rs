//! History of simulation counters, sampled for the charts.

use std::collections::VecDeque;

use bevy::prelude::*;
use forage_core::Stats;

use crate::config::StatsConfig;
use crate::simulation::{PreviousRun, RunResumed, Sim};

/// One chart point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    /// Simulated seconds.
    pub time: f64,
    /// Food delivered so far.
    pub delivered: u64,
    /// Food delivered per second, averaged over `rate_window`.
    pub rate: f64,
    /// Ants carrying food.
    pub carrying: usize,
}

/// Samples taken every `sample_interval` simulated seconds, at most `history` of them.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct StatsHistory {
    samples: VecDeque<Sample>,
    /// Samples of the run that the last restart ended.
    previous: VecDeque<Sample>,
}

impl StatsHistory {
    /// Samples, oldest first.
    pub fn samples(&self) -> impl ExactSizeIterator<Item = &Sample> {
        self.samples.iter()
    }

    /// Most recent sample.
    pub fn latest(&self) -> Option<&Sample> {
        self.samples.back()
    }

    /// Forgets the samples of the run that the last restart ended.
    pub fn forget_previous(&mut self) {
        self.previous.clear();
    }

    /// Shows the run that the last restart ended again.
    pub fn resume(&mut self) {
        self.samples = std::mem::take(&mut self.previous);
    }

    /// Records the counters at simulated `time` if a sample is due.
    ///
    /// Time going backwards means the simulation was reset: the history restarts.
    pub fn record(&mut self, time: f64, stats: &Stats, config: &StatsConfig) {
        if self.latest().is_some_and(|last| time < last.time) {
            let ended = std::mem::take(&mut self.samples);
            if self.previous.is_empty() {
                self.previous = ended;
            }
        }
        if self
            .latest()
            .is_some_and(|last| time - last.time < config.sample_interval)
        {
            return;
        }
        // Oldest sample inside the averaging window (or the oldest one we have).
        let since = time - config.rate_window;
        let base = self.samples.iter().find(|s| s.time >= since);
        let rate = match base {
            Some(base) if time > base.time => {
                (stats.delivered - base.delivered) as f64 / (time - base.time)
            }
            _ => 0.0,
        };
        self.samples.push_back(Sample {
            time,
            delivered: stats.delivered,
            rate,
            carrying: stats.carrying,
        });
        while self.samples.len() > config.history {
            self.samples.pop_front();
        }
    }
}

/// Fills [`StatsHistory`] from [`Sim`].
pub struct StatsPlugin;

impl Plugin for StatsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<StatsHistory>()
            .add_message::<RunResumed>()
            .init_resource::<PreviousRun>()
            .add_systems(Update, record);
    }
}

fn record(
    sim: Res<Sim>,
    config: Res<StatsConfig>,
    previous: Res<PreviousRun>,
    mut resumed: MessageReader<RunResumed>,
    mut history: ResMut<StatsHistory>,
) {
    if resumed.read().count() > 0 {
        history.resume();
    } else if previous.0.is_none() {
        history.forget_previous();
    }
    history.record(sim.time(), &sim.stats(), &config);
}
