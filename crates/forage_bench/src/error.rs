//! Why the bench could not run.

use std::path::PathBuf;

/// Error of the bench.
#[derive(Debug, thiserror::Error)]
pub enum BenchError {
    /// A file could not be read or written.
    #[error("{path}: {source}")]
    Io {
        /// The file.
        path: PathBuf,
        /// The cause.
        source: std::io::Error,
    },
    /// A file is not valid.
    #[error("{path}: {message}")]
    Invalid {
        /// The file.
        path: PathBuf,
        /// What is wrong.
        message: String,
    },
    /// An experiment cannot be simulated.
    #[error("experiment `{name}`: {source}")]
    Simulation {
        /// The experiment.
        name: String,
        /// The cause.
        source: forage_core::ForageError,
    },
    /// Wrong command line.
    #[error("{0}")]
    Usage(String),
}
