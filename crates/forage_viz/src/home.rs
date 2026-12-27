//! Folder where the packaged application keeps its files.
//!
//! The paths of the configuration (maps, pictures, settings…) are relative. A desktop
//! application is started from anywhere, often from a folder where it cannot write: it
//! moves to its own folder first.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;

/// Name of the folder.
const NAME: &str = "AntColony";

/// Folder of the application for this user, given the environment variables: in
/// `Library/Application Support` on macOS, `%APPDATA%` on Windows, `~/.local/share` elsewhere.
pub fn folder(variable: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let path = |name| variable(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let parent = if cfg!(target_os = "macos") {
        path("HOME")?.join("Library/Application Support")
    } else if cfg!(windows) {
        path("APPDATA")?
    } else {
        path("XDG_DATA_HOME").or_else(|| Some(path("HOME")?.join(".local/share")))?
    };
    Some(parent.join(NAME))
}

/// Creates the folder of the application and works from there.
pub fn enter() -> std::io::Result<()> {
    let folder = folder(|name| std::env::var_os(name)).ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::NotFound, "no folder for this user")
    })?;
    std::fs::create_dir_all(&folder)?;
    std::env::set_current_dir(folder)
}

/// Shows the working folder, with the files of the user, in the file manager.
pub fn show() -> Result<(), String> {
    let program = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    let folder = std::env::current_dir().map_err(|e| e.to_string())?;
    Command::new(program)
        .arg(folder)
        .spawn()
        .map(drop)
        .map_err(|e| format!("{program}: {e}"))
}
