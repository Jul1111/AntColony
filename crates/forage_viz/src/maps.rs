//! Maps shipped with the binary, and loading of map files.

use std::path::{Path, PathBuf};

use forage_core::Map;
use thiserror::Error;

/// Maps embedded in the binary, by name (the file name in `maps/` without extension).
pub const BUNDLED: [(&str, &str); 3] = [
    (
        "double_bridge",
        include_str!("../../../maps/double_bridge.toml"),
    ),
    ("maze", include_str!("../../../maps/maze.toml")),
    ("open_field", include_str!("../../../maps/open_field.toml")),
];

/// Why a map could not be loaded.
#[derive(Debug, Error)]
pub enum MapError {
    /// Neither a bundled map name nor a `.toml` path.
    #[error("unknown map `{0}` (bundled maps: {names}; or give a path to a .toml file)", names = bundled_names().join(", "))]
    Unknown(String),
    /// The file could not be read.
    #[error("cannot read map {path}: {source}", path = path.display())]
    Io {
        /// Map file.
        path: PathBuf,
        /// Underlying error.
        source: std::io::Error,
    },
    /// The TOML does not describe a map.
    #[error("cannot parse map {origin}: {source}")]
    Parse {
        /// Bundled name or file path.
        origin: String,
        /// Underlying error (includes line and key).
        source: toml::de::Error,
    },
}

/// Names of the bundled maps.
pub fn bundled_names() -> Vec<&'static str> {
    BUNDLED.iter().map(|(name, _)| *name).collect()
}

/// Loads `spec`: a bundled map name, or else a path to a `.toml` file.
pub fn load(spec: &str) -> Result<Map, MapError> {
    if let Some((name, text)) = BUNDLED.iter().find(|(name, _)| *name == spec) {
        return parse(text, name);
    }
    let path = Path::new(spec);
    if path.extension().is_none_or(|ext| ext != "toml") {
        return Err(MapError::Unknown(spec.to_owned()));
    }
    let text = std::fs::read_to_string(path).map_err(|source| MapError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    parse(&text, spec)
}

fn parse(text: &str, origin: &str) -> Result<Map, MapError> {
    toml::from_str(text).map_err(|source| MapError::Parse {
        origin: origin.to_owned(),
        source,
    })
}
