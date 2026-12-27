//! History of simulation counters, sampled for the charts and written to CSV files.

use std::collections::VecDeque;
use std::fmt::Write;
use std::path::{Path, PathBuf};

use bevy::prelude::*;
use forage_core::Stats;

use crate::config::StatsConfig;
use crate::notify::Notification;
use crate::simulation::{PreviousRun, RunResumed, Sim};

/// One chart point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    /// Simulated seconds.
    pub time: f64,
    /// Food delivered so far.
    pub delivered: u64,
    /// Food delivered per second, averaged over `rate_window` or since the last sample.
    pub rate: f64,
    /// Ants carrying food.
    pub carrying: usize,
    /// Ants out of the nest.
    pub outside: usize,
    /// Workers alive.
    pub workers: usize,
    /// Workers born since the start.
    pub born: u64,
    /// Workers dead since the start.
    pub died: u64,
    /// How full the colony is, 0 to 1.
    pub fullness: f32,
}

/// Samples of a whole run.
#[derive(Debug, Clone, PartialEq)]
struct Run {
    samples: VecDeque<Sample>,
    /// Intervals between two samples: doubled each time there are too many of them.
    stride: f64,
}

impl Default for Run {
    fn default() -> Self {
        Self {
            samples: VecDeque::new(),
            stride: 1.0,
        }
    }
}

/// Samples taken every `sample_interval` simulated seconds. When there are more than
/// `history` of them, every other one is dropped and the next ones are twice as far apart:
/// they always cover the whole run.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct StatsHistory {
    current: Run,
    /// The run that the last restart ended.
    previous: Run,
}

impl StatsHistory {
    /// Samples, oldest first.
    pub fn samples(&self) -> impl ExactSizeIterator<Item = &Sample> {
        self.current.samples.iter()
    }

    /// Most recent sample.
    pub fn latest(&self) -> Option<&Sample> {
        self.current.samples.back()
    }

    /// Forgets the samples of the run that the last restart ended.
    pub fn forget_previous(&mut self) {
        self.previous = Run::default();
    }

    /// Shows the run that the last restart ended again.
    pub fn resume(&mut self) {
        self.current = std::mem::take(&mut self.previous);
    }

    /// Records the counters at simulated `time` if a sample is due.
    ///
    /// Time going backwards means the simulation was reset: the history restarts.
    pub fn record(&mut self, time: f64, stats: &Stats, fullness: f32, config: &StatsConfig) {
        if self.latest().is_some_and(|last| time < last.time) {
            let ended = std::mem::take(&mut self.current);
            if self.previous.samples.is_empty() {
                self.previous = ended;
            }
        }
        let interval = config.sample_interval * self.current.stride;
        if self
            .latest()
            .is_some_and(|last| time - last.time < interval)
        {
            return;
        }
        // Oldest sample inside the averaging window, or the last one before it.
        let since = time - config.rate_window;
        let base = self
            .samples()
            .find(|s| s.time >= since)
            .or_else(|| self.latest());
        let rate = match base {
            Some(base) if time > base.time => {
                (stats.delivered - base.delivered) as f64 / (time - base.time)
            }
            _ => 0.0,
        };
        let run = &mut self.current;
        run.samples.push_back(Sample {
            time,
            delivered: stats.delivered,
            rate,
            carrying: stats.carrying,
            outside: stats.outside(),
            workers: stats.outside() + stats.resting,
            born: stats.born,
            died: stats.died,
            fullness,
        });
        if run.samples.len() > config.history {
            let mut index = 0;
            run.samples.retain(|_| {
                index += 1;
                index % 2 == 1
            });
            run.stride *= 2.0;
        }
    }

    /// The samples as a CSV table, with a header.
    pub fn to_csv(&self) -> String {
        let mut table = String::from(
            "time_s,delivered,delivered_per_min,ants_outside,ants_carrying,workers,born,dead,fullness\n",
        );
        for s in self.samples() {
            let _ = writeln!(
                table,
                "{:.1},{},{:.2},{},{},{},{},{},{:.4}",
                s.time,
                s.delivered,
                s.rate * 60.0,
                s.outside,
                s.carrying,
                s.workers,
                s.born,
                s.died,
                s.fullness,
            );
        }
        table
    }
}

/// Asks to write the samples to a CSV file.
#[derive(Message, Debug, Default, Clone, Copy)]
pub struct ExportStats;

/// Path of a new file named `name` with `extension` in `directory`: an existing file is
/// never replaced.
pub fn free_path(directory: &Path, name: &str, extension: &str) -> PathBuf {
    let first = directory.join(format!("{name}.{extension}"));
    std::iter::once(first)
        .chain((2..).map(|n| directory.join(format!("{name}-{n}.{extension}"))))
        .find(|path| !path.exists())
        .expect("there is always a next number")
}

/// Fills [`StatsHistory`] from [`Sim`], and writes it when asked with [`ExportStats`].
pub struct StatsPlugin;

impl Plugin for StatsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<StatsHistory>()
            .add_message::<RunResumed>()
            .add_message::<ExportStats>()
            .add_message::<Notification>()
            .init_resource::<PreviousRun>()
            .add_systems(Update, (record, export).chain());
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
    history.record(sim.time(), &sim.stats(), sim.fullness(), &config);
}

fn export(
    mut requests: MessageReader<ExportStats>,
    sim: Res<Sim>,
    config: Res<StatsConfig>,
    history: Res<StatsHistory>,
    mut notifications: MessageWriter<Notification>,
) {
    if requests.read().count() == 0 {
        return;
    }
    let path = free_path(&config.exports, &format!("run-{}", sim.seed()), "csv");
    let written = std::fs::create_dir_all(&config.exports)
        .and_then(|()| std::fs::write(&path, history.to_csv()));
    notifications.write(match written {
        Ok(()) => Notification::info(format!("Saved {}", path.display())),
        Err(error) => Notification::error(format!("{}: {error}", path.display())),
    });
}
