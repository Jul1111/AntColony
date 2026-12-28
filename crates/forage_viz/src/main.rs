//! AntColony entry point.
//!
//! Usage: `forage_viz [--config <path>]` (or set `ACO_CONFIG`). Without either,
//! the embedded `config/default.toml` is used.

// The packaged application opens no console beside its window.
#![cfg_attr(all(windows, feature = "desktop"), windows_subsystem = "windows")]

use std::process::ExitCode;

use forage_viz::config::{config_path_from_env, AppConfig};
use forage_viz::StartupError;

/// File that says why the packaged application could not start: it has no console.
const ERROR_FILE: &str = "error.txt";

fn main() -> ExitCode {
    // Read first: its path is relative to the folder that the user started from.
    let config = config_path_from_env()
        .map_err(StartupError::Arguments)
        .and_then(|path| Ok(AppConfig::load(path.as_deref())?));
    let packaged = cfg!(feature = "desktop");
    if packaged {
        if let Err(error) = forage_viz::home::enter() {
            eprintln!("error: cannot use the folder of the application: {error}");
            return ExitCode::FAILURE;
        }
    }
    match config.and_then(forage_viz::build_app) {
        Ok(mut app) => {
            app.run();
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            if packaged {
                // Best effort: the error was already printed.
                let _ = std::fs::write(ERROR_FILE, format!("{error}\n"));
            }
            ExitCode::FAILURE
        }
    }
}
