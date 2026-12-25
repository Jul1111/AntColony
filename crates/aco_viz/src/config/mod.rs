//! Application configuration: loading, validation and Bevy resources.

mod colony;
mod layout;
mod plugin;
mod sections;
mod theme;

pub use colony::{AcsPreset, ColonySection, MaxMinPreset, VariantPresets};
pub use layout::{CirclePreset, ClustersPreset, InstanceSection, LayoutPresets, UniformPreset};
pub use plugin::{ColonySettings, ConfigPlugin, InstanceSettings};
pub use sections::{
    Bounds, KeysConfig, PanelSide, RenderConfig, SimulationConfig, Span, UiConfig, UiRanges,
    UiStyle, WindowConfig,
};
pub use theme::{HexColor, Theme};

use std::fmt;
use std::path::{Path, PathBuf};

use aco_core::{ColonyParams, InstanceConfig, LayoutKind, VariantKind};
use serde::Deserialize;
use thiserror::Error;

/// The configuration shipped with the binary (`config/default.toml`).
pub const DEFAULT_CONFIG: &str = include_str!("../../../../config/default.toml");

/// Environment variable naming a configuration file.
pub const CONFIG_ENV_VAR: &str = "ACO_CONFIG";

/// Where a configuration was read from, for error messages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigOrigin {
    /// The embedded default.
    Embedded,
    /// A file on disk.
    File(PathBuf),
}

impl fmt::Display for ConfigOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Embedded => f.write_str("embedded default config"),
            Self::File(path) => write!(f, "{}", path.display()),
        }
    }
}

/// Why a configuration could not be loaded.
#[derive(Debug, Error)]
pub enum ConfigError {
    /// The file could not be read.
    #[error("cannot read {origin}: {source}")]
    Io {
        /// Source of the configuration.
        origin: ConfigOrigin,
        /// Underlying error.
        source: std::io::Error,
    },
    /// The TOML is malformed or does not match the schema.
    #[error("cannot parse {origin}: {source}")]
    Parse {
        /// Source of the configuration.
        origin: ConfigOrigin,
        /// Underlying error (includes line and key).
        source: toml::de::Error,
    },
    /// A value is outside its valid domain.
    #[error("invalid value in {origin}: {reason}")]
    Invalid {
        /// Source of the configuration.
        origin: ConfigOrigin,
        /// Human readable explanation.
        reason: String,
    },
}

/// The whole configuration file.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppConfig {
    /// `[window]`.
    pub window: WindowConfig,
    /// `[instance]`.
    pub instance: InstanceSection,
    /// `[layouts]`.
    pub layouts: LayoutPresets,
    /// `[colony]`.
    pub colony: ColonySection,
    /// `[variants]`.
    pub variants: VariantPresets,
    /// `[simulation]`.
    pub simulation: SimulationConfig,
    /// `[render]`.
    pub render: RenderConfig,
    /// `[ui]`.
    pub ui: UiConfig,
    /// `[theme]`.
    pub theme: Theme,
    /// `[keys]`.
    pub keys: KeysConfig,
}

impl AppConfig {
    /// City generator at startup: the active `[layouts]` preset.
    pub fn instance_config(&self) -> InstanceConfig {
        self.layouts.get(self.instance.layout)
    }

    /// Colony parameters at startup: `[colony]` with its active `[variants]` preset.
    pub fn colony_params(&self) -> ColonyParams {
        self.colony.to_params(&self.variants)
    }

    /// Parses and validates the embedded default configuration.
    pub fn embedded() -> Result<Self, ConfigError> {
        Self::parse(DEFAULT_CONFIG, ConfigOrigin::Embedded)
    }

    /// Reads, parses and validates a configuration file.
    pub fn from_file(path: &Path) -> Result<Self, ConfigError> {
        let origin = ConfigOrigin::File(path.to_path_buf());
        let text = std::fs::read_to_string(path).map_err(|source| ConfigError::Io {
            origin: origin.clone(),
            source,
        })?;
        Self::parse(&text, origin)
    }

    /// Loads `path` when given, otherwise the embedded default.
    pub fn load(path: Option<&Path>) -> Result<Self, ConfigError> {
        match path {
            Some(path) => Self::from_file(path),
            None => Self::embedded(),
        }
    }

    /// Parses and validates TOML text.
    pub fn parse(text: &str, origin: ConfigOrigin) -> Result<Self, ConfigError> {
        let config: Self = toml::from_str(text).map_err(|source| ConfigError::Parse {
            origin: origin.clone(),
            source,
        })?;
        config
            .validate()
            .map_err(|reason| ConfigError::Invalid { origin, reason })?;
        Ok(config)
    }

    /// Checks values serde cannot check by itself.
    pub fn validate(&self) -> Result<(), String> {
        self.colony_params()
            .validate()
            .map_err(|e| format!("[colony] {e}"))?;
        for kind in VariantKind::ALL {
            self.variants
                .get(kind)
                .validate()
                .map_err(|e| format!("[variants] {e}"))?;
        }
        for kind in LayoutKind::ALL {
            self.layouts
                .get(kind)
                .validate()
                .map_err(|e| format!("[layouts.{}] {e}", kind.label().to_lowercase()))?;
        }
        if self.simulation.max_steps_per_frame == 0 {
            return Err("simulation.max_steps_per_frame must be at least 1".into());
        }
        if !(0.0..=0.5).contains(&self.render.ant_fade) {
            return Err("render.ant_fade must be in [0, 0.5]".into());
        }

        let positive = [
            ("window.width", f64::from(self.window.width)),
            ("window.height", f64::from(self.window.height)),
            (
                "simulation.steps_per_second",
                self.simulation.steps_per_second,
            ),
            ("render.node_radius", f64::from(self.render.node_radius)),
            ("render.ant_radius", f64::from(self.render.ant_radius)),
            (
                "render.best_tour_width",
                f64::from(self.render.best_tour_width),
            ),
            ("ui.panel_width", f64::from(self.ui.panel_width)),
            ("ui.chart_height", f64::from(self.ui.chart_height)),
        ];
        if let Some((name, _)) = positive.iter().find(|(_, v)| !(v.is_finite() && *v > 0.0)) {
            return Err(format!("{name} must be a finite number > 0"));
        }
        if self.render.padding < 0.0 {
            return Err("render.padding must be >= 0".into());
        }
        let edge = self.render.edge_width;
        if !(edge.min >= 0.0 && edge.min <= edge.max) {
            return Err("render.edge_width needs 0 <= min <= max".into());
        }
        if !(0.0..=1.0).contains(&self.render.edge_visibility_threshold) {
            return Err("render.edge_visibility_threshold must be in [0, 1]".into());
        }
        if self.ui.style.corner_radius < 0.0 || self.ui.style.item_spacing < 0.0 {
            return Err("ui.style values must be >= 0".into());
        }
        if self.ui.history_window == 0 {
            return Err("ui.history_window must be at least 1".into());
        }
        if let Some(name) = self.ui.ranges.first_invalid() {
            return Err(format!("ui.ranges.{name} needs min < max"));
        }
        Ok(())
    }
}

/// Configuration path from `--config <path>`, else from [`CONFIG_ENV_VAR`].
pub fn config_path_from_env() -> Option<PathBuf> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--config" {
            return args.next().map(PathBuf::from);
        }
        if let Some(path) = arg.strip_prefix("--config=") {
            return Some(PathBuf::from(path));
        }
    }
    std::env::var_os(CONFIG_ENV_VAR).map(PathBuf::from)
}
