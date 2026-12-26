//! Palettes saved by the user, in a file with the same `[[theme.palettes]]`
//! format as the configuration.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::config::Palette;

/// Why user palettes could not be read or written.
#[derive(Debug, Error)]
pub enum PaletteError {
    /// The palette has no name.
    #[error("give the palette a name")]
    EmptyName,
    /// The name is taken by a built-in palette.
    #[error("`{0}` is a built-in palette: choose another name")]
    BuiltIn(String),
    /// The file could not be read or written.
    #[error("cannot access {path}: {source}", path = path.display())]
    Io {
        /// Palettes file.
        path: PathBuf,
        /// Underlying error.
        source: std::io::Error,
    },
    /// The file is not a list of palettes. It is then never written to.
    #[error("cannot parse {path}: {source}", path = path.display())]
    Parse {
        /// Palettes file.
        path: PathBuf,
        /// Underlying error (includes line and key).
        source: toml::de::Error,
    },
    /// The palettes could not be turned into TOML.
    #[error("cannot serialize the palette: {0}")]
    Serialize(#[from] toml::ser::Error),
}

/// Layout of the palettes file: `[[theme.palettes]]` tables only.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PaletteFile {
    #[serde(default)]
    theme: PaletteList,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PaletteList {
    #[serde(default)]
    palettes: Vec<Palette>,
}

/// `palettes` as `[[theme.palettes]]` tables, ready for a configuration file.
pub fn to_toml(palettes: &[Palette]) -> Result<String, toml::ser::Error> {
    toml::to_string(&PaletteFile {
        theme: PaletteList {
            palettes: palettes.to_vec(),
        },
    })
}

/// Reads the palettes of `path`; a missing file holds none.
pub fn load(path: &Path) -> Result<Vec<Palette>, PaletteError> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(source) => {
            return Err(PaletteError::Io {
                path: path.to_path_buf(),
                source,
            })
        }
    };
    toml::from_str::<PaletteFile>(&text)
        .map(|file| file.theme.palettes)
        .map_err(|source| PaletteError::Parse {
            path: path.to_path_buf(),
            source,
        })
}

fn write(path: &Path, palettes: &[Palette]) -> Result<(), PaletteError> {
    let io = |source| PaletteError::Io {
        path: path.to_path_buf(),
        source,
    };
    let text = to_toml(palettes)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(io)?;
    }
    std::fs::write(path, text).map_err(io)
}

/// Adds `palette` to the file, replacing the user palette of the same name.
/// Returns every palette of the file.
///
/// The file is read again first, so edits made outside the application are kept
/// and a file that cannot be parsed is left untouched.
pub fn save(
    path: &Path,
    palette: Palette,
    built_in: &[Palette],
) -> Result<Vec<Palette>, PaletteError> {
    if palette.name.trim().is_empty() {
        return Err(PaletteError::EmptyName);
    }
    if built_in.iter().any(|p| p.name == palette.name) {
        return Err(PaletteError::BuiltIn(palette.name));
    }
    let mut palettes = load(path)?;
    match palettes.iter_mut().find(|p| p.name == palette.name) {
        Some(existing) => *existing = palette,
        None => palettes.push(palette),
    }
    write(path, &palettes)?;
    Ok(palettes)
}

/// Removes the palette called `name` from the file. Returns the remaining ones.
pub fn delete(path: &Path, name: &str) -> Result<Vec<Palette>, PaletteError> {
    let mut palettes = load(path)?;
    palettes.retain(|p| p.name != name);
    write(path, &palettes)?;
    Ok(palettes)
}
