//! One struct per configuration section, plus reusable value types.

use bevy::prelude::Resource;
use serde::Deserialize;

/// `[window]`: main window.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WindowConfig {
    /// Title bar text.
    pub title: String,
    /// Initial width, in logical pixels.
    pub width: f32,
    /// Initial height, in logical pixels.
    pub height: f32,
}

/// Minimum and maximum of a scaled value, written `{ min = .., max = .. }`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Span {
    /// Value at the low end.
    pub min: f32,
    /// Value at the high end.
    pub max: f32,
}

impl Span {
    /// Linear interpolation, `t` in `[0, 1]`.
    pub fn lerp(&self, t: f32) -> f32 {
        self.min + (self.max - self.min) * t.clamp(0.0, 1.0)
    }
}

/// Slider bounds, written `[min, max]`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(from = "[T; 2]")]
pub struct Bounds<T> {
    /// Lowest value.
    pub min: T,
    /// Highest value.
    pub max: T,
}

impl<T> From<[T; 2]> for Bounds<T> {
    fn from([min, max]: [T; 2]) -> Self {
        Self { min, max }
    }
}

impl<T: PartialOrd + Copy> Bounds<T> {
    /// Whether `min < max`.
    pub fn is_valid(&self) -> bool {
        self.min < self.max
    }

    /// As an inclusive range, for UI sliders.
    pub fn range(&self) -> std::ops::RangeInclusive<T> {
        self.min..=self.max
    }
}

/// Which side of the window holds the control panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PanelSide {
    /// Left edge.
    Left,
    /// Right edge.
    Right,
}

/// `[ui.style]`: widget look.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UiStyle {
    /// Widget corner radius, in pixels.
    pub corner_radius: f32,
    /// Spacing between widgets, in pixels.
    pub item_spacing: f32,
}

/// `[ui]`: control panel layout.
#[derive(Debug, Clone, PartialEq, Deserialize, Resource)]
#[serde(deny_unknown_fields)]
pub struct UiConfig {
    /// Panel position.
    pub panel_side: PanelSide,
    /// Panel width, in logical pixels.
    pub panel_width: f32,
    /// Widget look.
    pub style: UiStyle,
}

/// `[simulation]`: what to simulate and how fast.
#[derive(Debug, Clone, PartialEq, Deserialize, Resource)]
#[serde(deny_unknown_fields)]
pub struct SimulationConfig {
    /// Bundled map name, or path to a map file.
    pub map: String,
    /// Seed of the random generator; drawn at startup when absent.
    #[serde(default)]
    pub seed: Option<u64>,
    /// Fixed simulation steps per second at speed ×1.
    pub ticks_per_second: f64,
    /// Whether the simulation starts paused.
    pub start_paused: bool,
}

/// `[world]`: grid resolution.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldConfig {
    /// Side of a pheromone / wall cell, in world units.
    pub cell_size: f32,
}

/// `[render]`: sizes and scales of the scene.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Resource)]
#[serde(deny_unknown_fields)]
pub struct RenderConfig {
    /// Space kept around the world, in logical pixels.
    pub margin: f32,
    /// Ant length, in world units.
    pub ant_length: f32,
    /// Ant width, in world units.
    pub ant_width: f32,
    /// Pheromone level drawn at full color.
    pub pheromone_intensity: f32,
    /// Opacity of a nearly exhausted food source (a full one is opaque).
    pub empty_food_opacity: f32,
}
