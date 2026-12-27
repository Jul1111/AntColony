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

/// What the scene looks made of.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ground {
    /// Light on a dark grey background, whose lightness is `background_grey`.
    #[default]
    Glow,
    /// Card cut out above a bench: walls are the places without card.
    Card,
}

impl Ground {
    /// Whether this is the default, left out of palette files.
    pub fn is_glow(&self) -> bool {
        *self == Self::Glow
    }
}

/// A set of scene colors. The background takes its hue from `tint` and its
/// lightness from `[theme] background_grey`; on card it is `tint` itself. Unknown colors are ignored: palettes
/// saved by earlier versions also have a `home` one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Palette {
    /// Shown in the palette list.
    pub name: String,
    /// Trails, food sources and the crumb of carrying ants.
    pub food: HexColor,
    /// Walls.
    pub walls: HexColor,
    /// The nest.
    pub nest: HexColor,
    /// Ants.
    pub ants: HexColor,
    /// Accent of the interface.
    pub accent: HexColor,
    /// Hue of the background, or its color on card.
    pub tint: HexColor,
    /// What the scene looks made of.
    #[serde(default, skip_serializing_if = "Ground::is_glow")]
    pub ground: Ground,
    /// Where ants walk, on card. The background color if missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub floor: Option<HexColor>,
    /// Trails, when they are not in the color of the food.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trail: Option<HexColor>,
    /// Replaces `[theme] panel`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub panel: Option<HexColor>,
    /// Replaces `[theme] text`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<HexColor>,
    /// Palette that the button of the top bar switches to: the same by day or by night.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pair: Option<String>,
    /// Replaces `[theme] error`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<HexColor>,
}

impl Palette {
    /// Color of the trails.
    pub fn trail_color(&self) -> Color {
        self.trail.unwrap_or(self.food).into()
    }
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
