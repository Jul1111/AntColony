//! Replays published experiments on real ants with `forage_core`, without a window,
//! and compares the results.
//!
//! Each experiment is a TOML file: a map, a duration, what to count and what the
//! publication reports ([`Experiment`]). [`run_all`] runs it with several seeds,
//! [`report`] writes the comparison.

mod error;
mod experiment;
pub mod report;
mod run;

pub use error::BenchError;
pub use experiment::{Arena, Check, Count, Expectation, Experiment, LateFood, Runs, Verdict};
pub use run::{run_all, run_once, Observer, RunResult};
