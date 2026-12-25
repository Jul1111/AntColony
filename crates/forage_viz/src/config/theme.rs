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
    /// UI panel background.
    pub panel: HexColor,
    /// UI text.
    pub text: HexColor,
    /// UI accent (sliders, buttons, chart).
    pub accent: HexColor,
    /// Error messages.
    pub error: HexColor,
    /// Walls.
    pub wall: HexColor,
    /// The nest.
    pub nest: HexColor,
    /// Food sources.
    pub food: HexColor,
    /// Home pheromone (laid by searching ants).
    pub home_pheromone: HexColor,
    /// Food pheromone (laid by carrying ants).
    pub food_pheromone: HexColor,
    /// Ants looking for food.
    pub ant_searching: HexColor,
    /// Ants carrying food.
    pub ant_carrying: HexColor,
    /// Ants heading home empty-handed.
    pub ant_homing: HexColor,
}
