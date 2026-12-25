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

/// Every color of the application.
#[derive(Debug, Clone, PartialEq, Deserialize, Resource)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    /// Scene background.
    pub background: HexColor,
    /// Cities.
    pub node: HexColor,
    /// Ants.
    pub ant: HexColor,
    /// Pheromone edges (alpha scales with τ).
    pub pheromone: HexColor,
    /// Best tour found so far.
    pub best_tour: HexColor,
    /// UI panel background.
    pub panel: HexColor,
    /// UI text.
    pub text: HexColor,
    /// UI accent (sliders, buttons, chart).
    pub accent: HexColor,
    /// Error messages.
    pub error: HexColor,
}
