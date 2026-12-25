//! Theme colors.

use bevy::color::{Color, Srgba};
use bevy::prelude::Resource;
use serde::{Deserialize, Deserializer};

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

impl From<HexColor> for Color {
    fn from(value: HexColor) -> Self {
        value.0
    }
}

/// A set of scene colors. The background takes its hue from `tint` and its
/// lightness from `[theme] background_grey`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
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
    /// UI panel background.
    pub panel: HexColor,
    /// UI text.
    pub text: HexColor,
    /// UI accent (sliders, buttons).
    pub accent: HexColor,
    /// Error messages.
    pub error: HexColor,
    /// Name of the palette used at startup.
    pub palette: String,
    /// Background lightness, from 0 (dark grey) to 100 (mid grey).
    pub background_grey: f32,
    /// Glow intensity, from 0 (none) to 1.
    pub glow: f32,
    /// Selectable scene palettes.
    pub palettes: Vec<Palette>,
}

impl Theme {
    /// The palette called `name`.
    pub fn find_palette(&self, name: &str) -> Option<&Palette> {
        self.palettes.iter().find(|p| p.name == name)
    }
}
