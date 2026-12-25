//! One struct per configuration section.

use bevy::input::keyboard::KeyCode;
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

/// `[simulation]`: how fast the colony advances.
#[derive(Debug, Clone, PartialEq, Deserialize, Resource)]
#[serde(deny_unknown_fields)]
pub struct SimulationConfig {
    /// Colony steps per second (one step = every ant moves one city).
    pub steps_per_second: f64,
    /// Whether the simulation waits for the user before running.
    pub start_paused: bool,
    /// Upper bound on steps run in a single frame, so high speeds cannot stall rendering.
    pub max_steps_per_frame: u32,
    /// Stop automatically after this many iterations; `None` runs forever.
    #[serde(default)]
    pub max_iterations: Option<u64>,
}

/// Minimum and maximum of a scaled value.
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

/// `[render]`: sizes of scene elements, in pixels.
#[derive(Debug, Clone, PartialEq, Deserialize, Resource)]
#[serde(deny_unknown_fields)]
pub struct RenderConfig {
    /// Margin between the scene and the window / panel border.
    pub padding: f32,
    /// City radius.
    pub node_radius: f32,
    /// Ant radius.
    pub ant_radius: f32,
    /// Pheromone edge width, scaled by `τ / τmax`.
    pub edge_width: Span,
    /// Edges with `τ / τmax` below this value are hidden.
    pub edge_visibility_threshold: f32,
    /// Width of the best tour.
    pub best_tour_width: f32,
    /// Share of the first / last step of an iteration spent fading ants in / out, in `[0, 0.5]`.
    pub ant_fade: f32,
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

/// `[ui.ranges]`: bounds of every live-editable value.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UiRanges {
    /// Number of cities (uniform and circle layouts).
    pub city_count: Bounds<usize>,
    /// Number of clusters.
    pub clusters: Bounds<usize>,
    /// Cities per cluster.
    pub per_cluster: Bounds<usize>,
    /// Cluster spread, in world units.
    pub spread: Bounds<f64>,
    /// Number of ants.
    pub ant_count: Bounds<usize>,
    /// Pheromone weight (α).
    pub alpha: Bounds<f64>,
    /// Visibility weight (β).
    pub beta: Bounds<f64>,
    /// Global evaporation (ρ).
    pub evaporation: Bounds<f64>,
    /// Deposit factor (Q).
    pub deposit: Bounds<f64>,
    /// ACS exploitation probability.
    pub q0: Bounds<f64>,
    /// ACS local evaporation (ξ).
    pub local_evaporation: Bounds<f64>,
    /// MAX-MIN lower bound.
    pub tau_min: Bounds<f64>,
    /// MAX-MIN upper bound.
    pub tau_max: Bounds<f64>,
    /// Simulation speed.
    pub steps_per_second: Bounds<f64>,
}

impl UiRanges {
    /// Name of the first range whose `min >= max`, if any.
    pub fn first_invalid(&self) -> Option<&'static str> {
        let usize_ok = [
            ("city_count", self.city_count.is_valid()),
            ("clusters", self.clusters.is_valid()),
            ("per_cluster", self.per_cluster.is_valid()),
            ("ant_count", self.ant_count.is_valid()),
        ];
        let f64_ok = [
            ("spread", self.spread.is_valid()),
            ("alpha", self.alpha.is_valid()),
            ("beta", self.beta.is_valid()),
            ("evaporation", self.evaporation.is_valid()),
            ("deposit", self.deposit.is_valid()),
            ("q0", self.q0.is_valid()),
            ("local_evaporation", self.local_evaporation.is_valid()),
            ("tau_min", self.tau_min.is_valid()),
            ("tau_max", self.tau_max.is_valid()),
            ("steps_per_second", self.steps_per_second.is_valid()),
        ];
        usize_ok
            .into_iter()
            .chain(f64_ok)
            .find_map(|(name, ok)| (!ok).then_some(name))
    }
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
    /// Iterations shown on the convergence chart.
    pub history_window: usize,
    /// Convergence chart height, in logical pixels.
    pub chart_height: f32,
    /// Widget look.
    pub style: UiStyle,
    /// Slider bounds.
    pub ranges: UiRanges,
}

/// `[keys]`: keyboard shortcuts.
#[derive(Debug, Clone, PartialEq, Deserialize, Resource)]
#[serde(deny_unknown_fields)]
pub struct KeysConfig {
    /// Play / pause.
    pub toggle_pause: KeyCode,
    /// Advance a single step while paused.
    pub step: KeyCode,
    /// Reset pheromones and statistics.
    pub reset: KeyCode,
    /// Generate a new set of cities.
    pub new_instance: KeyCode,
}
