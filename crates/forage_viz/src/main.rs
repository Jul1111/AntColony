//! AntColony entry point.
//!
//! Usage: `forage_viz [--config <path>]` (or set `ACO_CONFIG`). Without either,
//! the embedded `config/default.toml` is used.

use std::process::ExitCode;

use forage_viz::config::{config_path_from_env, AppConfig};
use forage_viz::StartupError;

fn main() -> ExitCode {
    let app = AppConfig::load(config_path_from_env().as_deref())
        .map_err(StartupError::from)
        .and_then(forage_viz::build_app);
    match app {
        Ok(mut app) => {
            app.run();
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
