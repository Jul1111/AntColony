//! History of simulation counters, sampled for the charts.

use std::collections::VecDeque;

use bevy::prelude::*;
use forage_core::Stats;

use crate::config::StatsConfig;
use crate::simulation::Sim;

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

    /// Records the counters at simulated `time` if a sample is due.
    ///
    /// Time going backwards means the simulation was reset: the history restarts.
    pub fn record(&mut self, time: f64, stats: &Stats, config: &StatsConfig) {
        if self.latest().is_some_and(|last| time < last.time) {
            self.samples.clear();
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
            .add_systems(Update, record);
    }
}

fn record(sim: Res<Sim>, config: Res<StatsConfig>, mut history: ResMut<StatsHistory>) {
    history.record(sim.time(), &sim.stats(), &config);
}
