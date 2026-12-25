//! AntColony entry point.
//!
//! Usage: `forage_viz [--config <path>]` (or set `ACO_CONFIG`). Without either,
//! the embedded `config/default.toml` is used.

use std::process::ExitCode;

use forage_viz::config::{config_path_from_env, AppConfig};

fn main() -> ExitCode {
    match AppConfig::load(config_path_from_env().as_deref()) {
        Ok(config) => {
            forage_viz::build_app(config).run();
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
