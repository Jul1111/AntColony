//! Maps shipped with the binary, and loading of map files.

use std::path::{Path, PathBuf};

use forage_core::Map;
use thiserror::Error;

use crate::config::RenderConfig;
use crate::scene::shadow_reach;
use crate::{files, units};

/// Maps embedded in the binary, by name (the file name in `maps/` without extension).
pub const BUNDLED: [(&str, &str); 7] = [
    (
        "double_bridge",
        include_str!("../../../maps/double_bridge.toml"),
    ),
    ("maze", include_str!("../../../maps/maze.toml")),
    ("open_field", include_str!("../../../maps/open_field.toml")),
    (
        "two_sources",
        include_str!("../../../maps/two_sources.toml"),
    ),
    ("detour", include_str!("../../../maps/detour.toml")),
    ("garden", include_str!("../../../maps/garden.toml")),
    ("rooms", include_str!("../../../maps/rooms.toml")),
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
    /// The pictures of the map would not fit in the memory of every graphics card.
    #[error("map `{name}` is too large: at most {} on each side", units::length(*limit))]
    TooLarge {
        /// Name of the map.
        name: String,
        /// Longest side that can be shown, in millimetres.
        limit: f32,
    },
}

/// Widest picture that every graphics card can show, in pixels (default limit of WebGPU).
const LARGEST_PICTURE: usize = 8192;

/// Whether `map` can be drawn: the application would stop on a map that cannot.
pub fn check_size(map: &Map, cell_size: f32, render: &RenderConfig) -> Result<(), MapError> {
    let cells = LARGEST_PICTURE / (render.wall_pixels_per_cell as usize).max(1);
    let limit = cells.saturating_sub(2 * shadow_reach(render)) as f32 * cell_size;
    if map.width > limit || map.height > limit {
        return Err(MapError::TooLarge {
            name: map.name.clone(),
            limit,
        });
    }
    Ok(())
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

/// Where a catalog entry comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapSource {
    /// Embedded in the binary, by name.
    Bundled(&'static str),
    /// A file of the maps directory.
    File(PathBuf),
}

/// One map that can be selected in the drawer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapEntry {
    /// Shown in the list: the map's name, or the file name when it cannot be parsed.
    pub label: String,
    /// Where to load it from.
    pub source: MapSource,
}

impl MapEntry {
    /// Reads and parses the map.
    pub fn load(&self) -> Result<Map, MapError> {
        match &self.source {
            MapSource::Bundled(name) => load(name),
            MapSource::File(path) => load(&path.to_string_lossy()),
        }
    }
}

/// Bundled maps, then the `.toml` files of `directory` sorted by file name.
///
/// A file named like a bundled map (e.g. `maps/maze.toml` in the repository) is
/// listed once, as the bundled map. A missing directory just lists nothing more.
pub fn scan(directory: &Path) -> Vec<MapEntry> {
    let mut entries: Vec<MapEntry> = BUNDLED
        .iter()
        .map(|(name, text)| MapEntry {
            label: parse(text, name).map_or_else(|_| (*name).to_owned(), |m| m.name),
            source: MapSource::Bundled(name),
        })
        .collect();
    let mut files: Vec<PathBuf> = std::fs::read_dir(directory)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "toml"))
        .filter(|path| {
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default();
            !bundled_names().contains(&stem)
        })
        .collect();
    files.sort();
    entries.extend(files.into_iter().map(|path| {
        let label = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| toml::from_str::<Map>(&text).ok())
            .map_or_else(
                || {
                    path.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned()
                },
                |m| m.name,
            );
        MapEntry {
            label,
            source: MapSource::File(path),
        }
    }));
    entries
}

/// File name for a map called `name`: lowercase ASCII letters, digits and `_`.
///
/// Returns `None` when nothing usable is left.
pub fn file_stem(name: &str) -> Option<String> {
    let mut stem = String::new();
    for c in name.trim().chars() {
        if c.is_ascii_alphanumeric() {
            stem.push(c.to_ascii_lowercase());
        } else if !stem.ends_with('_') {
            stem.push('_');
        }
    }
    let stem = stem.trim_matches('_').to_owned();
    (!stem.is_empty()).then_some(stem)
}

/// Why a map could not be saved.
#[derive(Debug, Error)]
pub enum SaveError {
    /// The name has no letter or digit.
    #[error("give the map a name with at least one letter or digit")]
    EmptyName,
    /// The name is taken by a bundled map.
    #[error("`{0}` is a bundled map: choose another name")]
    Bundled(String),
    /// A file with this name exists (maps are never overwritten).
    #[error("{} already exists: choose another name", .0.display())]
    Exists(PathBuf),
    /// Writing failed.
    #[error("cannot write {path}: {source}", path = path.display())]
    Io {
        /// Target file.
        path: PathBuf,
        /// Underlying error.
        source: std::io::Error,
    },
    /// The map could not be turned into TOML.
    #[error("cannot serialize the map: {0}")]
    Serialize(#[from] toml::ser::Error),
}

/// Writes `map` to `directory/<file_stem(name)>.toml`, never overwriting a file.
pub fn save(map: &Map, directory: &Path) -> Result<PathBuf, SaveError> {
    let stem = file_stem(&map.name).ok_or(SaveError::EmptyName)?;
    if bundled_names().contains(&stem.as_str()) {
        return Err(SaveError::Bundled(stem));
    }
    let path = directory.join(format!("{stem}.toml"));
    if path.exists() {
        return Err(SaveError::Exists(path));
    }
    let text = toml::to_string(map)?;
    let io = |source| SaveError::Io {
        path: path.clone(),
        source,
    };
    files::write(&path, &text).map_err(io)?;
    Ok(path)
}
