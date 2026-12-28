//! Sampling of the chart history.

use std::time::Duration;

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use forage_core::Stats;
use forage_viz::capture::free_path;
use forage_viz::config::{AppConfig, StatsConfig};
use forage_viz::simulation::{Sim, SimCommand, SimulationPlugin};
use forage_viz::stats::{StatsHistory, StatsPlugin};

fn config() -> StatsConfig {
    StatsConfig {
        sample_interval: 1.0,
        history: 5,
        rate_window: 4.0,
        exports: "exports".into(),
    }
}

fn delivered(n: u64) -> Stats {
    Stats {
        delivered: n,
        carrying: n as usize,
        ..Stats::default()
    }
}

#[test]
fn samples_are_spaced_by_the_interval() {
    let mut history = StatsHistory::default();
    for tick in 0..30 {
        history.record(tick as f64 * 0.1, &delivered(0), 0.5, &config());
    }
    let times: Vec<f64> = history.samples().map(|s| s.time).collect();
    assert_eq!(times.len(), 3, "{times:?}");
    assert!(
        (times[1] - 1.0).abs() < 1e-9 && (times[2] - 2.0).abs() < 1e-9,
        "{times:?}"
    );
}

#[test]
fn history_covers_the_whole_run() {
    let mut history = StatsHistory::default();
    for t in 0..10 {
        history.record(f64::from(t), &delivered(0), 0.5, &config());
    }
    let times: Vec<f64> = history.samples().map(|s| s.time).collect();
    assert_eq!(times, [0.0, 2.0, 4.0, 6.0, 8.0]);
}

#[test]
fn rate_is_averaged_over_the_window() {
    let mut history = StatsHistory::default();
    // 3 units per second.
    for t in 0..=8 {
        history.record(f64::from(t), &delivered(3 * t as u64), 0.5, &config());
    }
    let latest = history.latest().unwrap();
    assert_eq!(latest.rate, 3.0);
    assert_eq!(latest.carrying, 24);
}

#[test]
fn history_restarts_when_time_goes_back() {
    let mut history = StatsHistory::default();
    for t in 0..4 {
        history.record(f64::from(t), &delivered(t as u64), 0.5, &config());
    }
    history.record(0.0, &delivered(0), 0.5, &config());
    assert_eq!(history.samples().len(), 1);
    assert_eq!(history.latest().unwrap().rate, 0.0);
}

#[test]
fn long_runs_keep_few_samples_and_a_right_rate() {
    let mut history = StatsHistory::default();
    for t in 0..2000 {
        history.record(f64::from(t), &delivered(3 * t as u64), 0.5, &config());
    }
    let samples: Vec<_> = history.samples().collect();
    assert!((3..=5).contains(&samples.len()), "{}", samples.len());
    assert_eq!(samples[0].time, 0.0);
    assert!(samples.last().unwrap().time > 1000.0);
    // Even when samples are further apart than the averaging window.
    assert!(samples[1..].iter().all(|s| s.rate == 3.0));
}

#[test]
fn a_resumed_run_keeps_its_samples() {
    let mut history = StatsHistory::default();
    for t in 0..20 {
        history.record(f64::from(t), &delivered(0), 0.5, &config());
    }
    let before: Vec<_> = history.samples().copied().collect();
    history.record(0.0, &delivered(0), 0.5, &config());
    assert_eq!(history.samples().len(), 1);
    history.resume();
    assert_eq!(history.samples().copied().collect::<Vec<_>>(), before);
}

#[test]
fn samples_are_written_as_csv() {
    let mut history = StatsHistory::default();
    let stats = Stats {
        delivered: 60,
        searching: 2,
        carrying: 3,
        resting: 10,
        born: 4,
        died: 1,
        ..Stats::default()
    };
    history.record(0.0, &Stats::default(), 0.0, &config());
    history.record(60.0, &stats, 0.25, &config());
    let table = history.to_csv();
    let lines: Vec<_> = table.lines().collect();
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[2], "60.0,60,60.00,5,3,15,4,1,0.2500");
    let columns = |line: &str| line.split(',').count();
    assert!(lines.iter().all(|line| columns(line) == columns(lines[0])));
}

#[test]
fn an_export_never_replaces_a_file() {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("exports");
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).unwrap();
    for expected in ["run.csv", "run-2.csv", "run-3.csv"] {
        let path = free_path(&directory, "run", "csv");
        assert_eq!(path, directory.join(expected));
        std::fs::write(path, "").unwrap();
    }
}

/// Every frame simulates 12 s: more than the whole run before the restart.
#[test]
fn a_restart_starts_the_charts_again_at_any_speed() {
    let mut config = AppConfig::embedded().unwrap();
    config.simulation.speed = 120.0;
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
        .insert_resource(Sim::from_config(&config).unwrap())
        .insert_resource(config.simulation)
        .insert_resource(config.world)
        .insert_resource(config.stats)
        .add_plugins((SimulationPlugin, StatsPlugin));
    app.update();
    app.update();
    let before = app.world().resource::<Sim>().time();
    assert!(before > 0.0);
    app.world_mut().write_message(SimCommand::Reset);
    app.update();
    let history = app.world().resource::<StatsHistory>();
    let times: Vec<f64> = history.samples().map(|s| s.time).collect();
    assert_eq!(times, [0.0], "the restart is not seen in its own frame");
    app.world_mut().write_message(SimCommand::ResumeRun);
    app.update();
    let history = app.world().resource::<StatsHistory>();
    assert!(history.samples().len() > 1, "the former charts are lost");
}
