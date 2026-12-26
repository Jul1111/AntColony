//! Theme colors.

use std::path::PathBuf;

use bevy::color::{Color, Srgba};
use bevy::prelude::Resource;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A color written as `#RRGGBB` or `#RRGGBBAA` in the configuration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HexColor(pub Color);

impl<'de> Deserialize<'de> for HexColor {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Srgba::hex(&text)
            .map(|c| Self(c.into()))
            .map_err(|e| serde::de::Error::custom(format!("invalid color `{text}`: {e}")))
    }
}

impl Serialize for HexColor {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&Srgba::from(self.0).to_hex())
    }
}

impl From<HexColor> for Color {
    fn from(value: HexColor) -> Self {
        value.0
    }
}

/// A set of scene colors. The background takes its hue from `tint` and its
/// lightness from `[theme] background_grey`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Palette {
    /// Shown in the palette list.
    pub name: String,
    /// Home pheromone (laid by searching ants).
    pub home: HexColor,
    /// Food pheromone, food sources and the crumb of carrying ants.
    pub food: HexColor,
    /// Walls.
    pub walls: HexColor,
    /// The nest.
    pub nest: HexColor,
    /// Ants.
    pub ants: HexColor,
    /// Accent of the interface.
    pub accent: HexColor,
    /// Hue of the background.
    pub tint: HexColor,
}

/// `[theme]`: interface colors, scene palettes and the look of the scene.
#[derive(Debug, Clone, PartialEq, Deserialize, Resource)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    /// Background of the HUD panels.
    pub panel: HexColor,
    /// UI text.
    pub text: HexColor,
    /// Error messages.
    pub error: HexColor,
    /// Name of the palette used at startup.
    pub palette: String,
    /// Background lightness, from 0 (dark grey) to 100 (mid grey).
    pub background_grey: f32,
    /// Glow intensity, from 0 (none) to 1.
    pub glow: f32,
    /// File holding the palettes saved from the palette editor.
    pub user_palettes: PathBuf,
    /// Built-in scene palettes.
    pub palettes: Vec<Palette>,
}

impl Theme {
    /// The palette called `name`.
    pub fn find_palette(&self, name: &str) -> Option<&Palette> {
        self.palettes.iter().find(|p| p.name == name)
    }
}
