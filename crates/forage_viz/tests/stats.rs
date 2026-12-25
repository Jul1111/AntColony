//! Sampling of the chart history.

use forage_core::Stats;
use forage_viz::config::StatsConfig;
use forage_viz::stats::StatsHistory;

const CONFIG: StatsConfig = StatsConfig {
    sample_interval: 1.0,
    history: 5,
    rate_window: 4.0,
};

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
        history.record(tick as f64 * 0.1, &delivered(0), &CONFIG);
    }
    let times: Vec<f64> = history.samples().map(|s| s.time).collect();
    assert_eq!(times.len(), 3, "{times:?}");
    assert!(
        (times[1] - 1.0).abs() < 1e-9 && (times[2] - 2.0).abs() < 1e-9,
        "{times:?}"
    );
}

#[test]
fn history_keeps_the_latest_samples() {
    let mut history = StatsHistory::default();
    for t in 0..10 {
        history.record(f64::from(t), &delivered(0), &CONFIG);
    }
    let times: Vec<f64> = history.samples().map(|s| s.time).collect();
    assert_eq!(times, [5.0, 6.0, 7.0, 8.0, 9.0]);
}

#[test]
fn rate_is_averaged_over_the_window() {
    let mut history = StatsHistory::default();
    // 3 units per second.
    for t in 0..=8 {
        history.record(f64::from(t), &delivered(3 * t as u64), &CONFIG);
    }
    let latest = history.latest().unwrap();
    assert_eq!(latest.rate, 3.0);
    assert_eq!(latest.carrying, 24);
}

#[test]
fn history_restarts_when_time_goes_back() {
    let mut history = StatsHistory::default();
    for t in 0..4 {
        history.record(f64::from(t), &delivered(t as u64), &CONFIG);
    }
    history.record(0.0, &delivered(0), &CONFIG);
    assert_eq!(history.samples().len(), 1);
    assert_eq!(history.latest().unwrap().rate, 0.0);
}
