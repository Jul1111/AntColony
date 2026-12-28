//! Application configuration: loading, validation and Bevy resources.

mod plugin;
mod sections;
mod theme;

pub use plugin::{ConfigPlugin, DefaultParams};
pub use sections::{
    Bounds, CameraConfig, CaptureConfig, EditTool, EditorConfig, EmptyMapConfig, FollowConfig,
    KeysConfig, MapsConfig, MenuConfig, RenderConfig, SettingsConfig, SimulationConfig, Sliders,
    Span, StatsConfig, UiConfig, UiStyle, WindowConfig, WorldConfig,
};
pub use theme::{Ground, HexColor, Palette, Theme};

use std::ffi::OsString;
use std::fmt;
use std::path::{Path, PathBuf};

use forage_core::{AntParams, ClimateParams, ColonyParams, ForageParams, PheromoneParams};
use serde::Deserialize;
use thiserror::Error;

/// The configuration shipped with the binary (`config/default.toml`).
pub const DEFAULT_CONFIG: &str = include_str!("../../../../config/default.toml");

/// Environment variable naming a configuration file.
pub const CONFIG_ENV_VAR: &str = "ACO_CONFIG";

/// How to start the application.
const USAGE: &str = "usage: forage_viz [--config <path>]";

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
    /// `[ui]`.
    pub ui: UiConfig,
    /// `[keys]`.
    pub keys: KeysConfig,
    /// `[theme]`.
    pub theme: Theme,
    /// `[simulation]`.
    pub simulation: SimulationConfig,
    /// `[capture]`.
    pub capture: CaptureConfig,
    /// `[follow]`.
    pub follow: FollowConfig,
    /// `[stats]`.
    pub stats: StatsConfig,
    /// `[editor]`.
    pub editor: EditorConfig,
    /// `[settings]`.
    pub settings: SettingsConfig,
    /// `[maps]`.
    pub maps: MapsConfig,
    /// `[world]`.
    pub world: WorldConfig,
    /// `[ants]`.
    pub ants: AntParams,
    /// `[pheromones]`.
    pub pheromones: PheromoneParams,
    /// `[climate]`.
    pub climate: ClimateParams,
    /// `[colony]`.
    pub colony: ColonyParams,
    /// `[render]`.
    pub render: RenderConfig,
    /// `[camera]`.
    pub camera: CameraConfig,
}

impl AppConfig {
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

    /// Parses and validates TOML text. It only needs the values that differ from
    /// the embedded default configuration, see [`merge`].
    pub fn parse(text: &str, origin: ConfigOrigin) -> Result<Self, ConfigError> {
        let parse_error = |source| ConfigError::Parse {
            origin: origin.clone(),
            source,
        };
        let mut merged: toml::Table = DEFAULT_CONFIG.parse().map_err(parse_error)?;
        merge(&mut merged, text.parse().map_err(parse_error)?);
        let config: Self = merged.try_into().map_err(parse_error)?;
        config
            .validate()
            .map_err(|reason| ConfigError::Invalid { origin, reason })?;
        Ok(config)
    }

    /// Behaviour parameters of the simulation (`[ants]`, `[pheromones]`,
    /// `[climate]` and `[colony]`).
    pub fn forage_params(&self) -> ForageParams {
        ForageParams {
            ants: self.ants.clone(),
            pheromones: self.pheromones.clone(),
            climate: self.climate.clone(),
            colony: self.colony.clone(),
        }
    }

    /// Checks values serde cannot check by itself.
    pub fn validate(&self) -> Result<(), String> {
        let render = &self.render;
        let positive = [
            ("window.width", self.window.width),
            ("window.height", self.window.height),
            ("window.min_width", self.window.min_width),
            ("window.min_height", self.window.min_height),
            ("editor.brush_step", self.editor.brush_step),
            ("settings.save_interval", self.settings.save_interval),
            ("ui.drawer_width", self.ui.drawer_width),
            ("ui.name_width", self.ui.name_width),
            ("ui.slider_width", self.ui.slider_width),
            ("ui.animation_time", self.ui.animation_time),
            ("ui.toast_duration", self.ui.toast_duration as f32),
            ("ui.action_duration", self.ui.action_duration as f32),
            ("ui.menu.title_size", self.ui.menu.title_size),
            ("ui.menu.home_margin", self.ui.menu.home_margin),
            ("ui.menu.home_width", self.ui.menu.home_width),
            ("ui.menu.entry_padding", self.ui.menu.entry_padding),
            ("ui.menu.row_height", self.ui.menu.row_height),
            ("ui.menu.primary_size", self.ui.menu.primary_size),
            ("ui.menu.button_width", self.ui.menu.button_width),
            ("ui.menu.button_height", self.ui.menu.button_height),
            ("ui.menu.maps_width", self.ui.menu.maps_width),
            ("ui.menu.maps_height", self.ui.menu.maps_height),
            ("ui.menu.preview_size", self.ui.menu.preview_size[0]),
            ("ui.menu.preview_size", self.ui.menu.preview_size[1]),
            (
                "ui.menu.experiment_picture",
                self.ui.menu.experiment_picture[0],
            ),
            (
                "ui.menu.experiment_picture",
                self.ui.menu.experiment_picture[1],
            ),
            ("ui.experiment_width", self.ui.experiment_width),
            ("ui.experiment_room", self.ui.experiment_room),
            ("ui.style.text_size", self.ui.style.text_size),
            ("ui.style.small_size", self.ui.style.small_size),
            ("ui.style.heading_size", self.ui.style.heading_size),
            ("ui.style.icon_size", self.ui.style.icon_size),
            ("ui.chart_height", self.ui.chart_height),
            ("ui.chart_axis_width", self.ui.chart_axis_width),
            ("ui.scale_bar_width", self.ui.scale_bar_width),
            ("stats.sample_interval", self.stats.sample_interval as f32),
            ("stats.rate_window", self.stats.rate_window as f32),
            ("world.cell_size", self.world.cell_size),
            ("maps.empty.width", self.maps.empty.width),
            ("maps.empty.height", self.maps.empty.height),
            ("maps.empty.nest_radius", self.maps.empty.nest_radius),
            (
                "simulation.ticks_per_second",
                self.simulation.ticks_per_second as f32,
            ),
            (
                "simulation.max_frame_time",
                self.simulation.max_frame_time as f32,
            ),
            ("render.ant_length", render.ant_length),
            ("render.ant_stride", render.ant_stride),
            ("render.max_gait_rate", render.max_gait_rate),
            ("render.pheromone_intensity", render.pheromone_intensity),
            ("render.traffic_contrast", render.traffic_contrast),
            ("render.grid_spacing", render.grid_spacing),
            (
                "render.wall_pixels_per_cell",
                render.wall_pixels_per_cell as f32,
            ),
            ("render.wall_rim_width", render.wall_rim_width),
            ("render.wall_glow_width", render.wall_glow_width),
            ("render.wall_contour_spacing", render.wall_contour_spacing),
            ("render.shadow_blur", render.shadow_blur),
            ("render.food_crystal_size", render.food_crystal_size),
            ("render.nest_ring_period", render.nest_ring_period),
            ("render.vignette_radius", render.vignette_radius),
            ("render.twilight", render.twilight),
            ("camera.min_zoom", self.camera.min_zoom),
            ("camera.zoom_step", self.camera.zoom_step),
            ("follow.reach", self.follow.reach),
            ("follow.zoom", self.follow.zoom),
            ("follow.path_step", self.follow.path_step),
            ("follow.line_width", self.follow.line_width),
            ("follow.senses_size", self.follow.senses_size[0]),
            ("follow.senses_size", self.follow.senses_size[1]),
            ("camera.pixels_per_line", self.camera.pixels_per_line),
            ("camera.smoothing", self.camera.smoothing),
        ];
        if let Some((name, _)) = positive.iter().find(|(_, v)| !(v.is_finite() && *v > 0.0)) {
            return Err(format!("{name} must be a finite number > 0"));
        }
        let style = &self.ui.style;
        let not_negative = [
            ("ui.hud_margin", self.ui.hud_margin),
            ("ui.style.corner_radius", style.corner_radius),
            ("ui.style.panel_radius", style.panel_radius),
            ("ui.style.item_spacing", style.item_spacing),
        ];
        if let Some((name, _)) = not_negative
            .iter()
            .find(|(_, v)| !(v.is_finite() && *v >= 0.0))
        {
            return Err(format!("{name} must be a finite number >= 0"));
        }
        if let Some(name) = self.ui.sliders.first_invalid() {
            return Err(format!(
                "ui.sliders.{name} must be [min, max] with min < max"
            ));
        }
        if !self
            .ui
            .sliders
            .speed_multiplier
            .range()
            .contains(&self.simulation.speed)
        {
            return Err("simulation.speed must be within ui.sliders.speed_multiplier".into());
        }
        let speeds = self.ui.sliders.speed_multiplier.range();
        if !self.ui.speed_presets.iter().all(|s| speeds.contains(s)) {
            return Err("ui.speed_presets must be within ui.sliders.speed_multiplier".into());
        }
        let (editor, sliders) = (&self.editor, &self.ui.sliders);
        if !sliders.brush_radius.range().contains(&editor.brush_radius)
            || !sliders.food_radius.range().contains(&editor.food_radius)
            || !sliders.food_amount.range().contains(&editor.food_amount)
            || !sliders.food_sugar.range().contains(&editor.food_sugar)
        {
            return Err("editor values must be within their ui.sliders bounds".into());
        }
        if self.follow.path_points == 0 {
            return Err("follow.path_points must be at least 1".into());
        }
        for (name, opacity) in [
            ("hover_opacity", self.follow.hover_opacity),
            ("others_opacity", self.follow.others_opacity),
        ] {
            if !(0.0..=1.0).contains(&opacity) {
                return Err(format!("follow.{name} must be in [0, 1]"));
            }
        }
        if self.stats.history < 2 {
            return Err("stats.history must be at least 2".into());
        }
        if !(render.margin.is_finite() && render.margin >= 0.0) {
            return Err("render.margin must be a finite number >= 0".into());
        }
        if render.ant_sprite_pixels < 16 || !render.ant_sprite_pixels.is_power_of_two() {
            return Err("render.ant_sprite_pixels must be a power of two, at least 16".into());
        }
        let unit = [
            ("editor.preview_opacity", self.editor.preview_opacity),
            ("ui.well_fed", self.ui.well_fed),
            ("render.traffic_opacity", render.traffic_opacity),
            ("ui.menu.veil_opacity", self.ui.menu.veil_opacity),
            ("ui.style.panel_opacity", style.panel_opacity),
            ("ui.style.scroll_bar_opacity", style.scroll_bar_opacity),
            ("render.bloom_threshold", render.bloom_threshold),
            ("render.baked_glow_with_bloom", render.baked_glow_with_bloom),
            ("render.vignette_intensity", render.vignette_intensity),
            ("render.shadow_opacity", render.shadow_opacity),
        ];
        if let Some((name, _)) = unit.iter().find(|(_, v)| !(0.0..=1.0).contains(v)) {
            return Err(format!("{name} must be in [0, 1]"));
        }
        if !(render.shadow_offset.is_finite() && render.shadow_offset >= 0.0) {
            return Err("render.shadow_offset must be a finite number >= 0".into());
        }
        if !(render.bloom_intensity.is_finite() && render.bloom_intensity >= 0.0) {
            return Err("render.bloom_intensity must be a finite number >= 0".into());
        }
        if !(self.camera.max_zoom.is_finite() && self.camera.max_zoom >= self.camera.min_zoom) {
            return Err("camera.max_zoom must be >= camera.min_zoom".into());
        }
        if !(0.0..=1.0).contains(&render.homing_opacity) {
            return Err("render.homing_opacity must be in [0, 1]".into());
        }
        if !(0.0..=1.0).contains(&render.night_opacity) {
            return Err("render.night_opacity must be in [0, 1]".into());
        }
        let hours = [render.sunrise, render.sunset];
        if !hours.iter().all(|h| (0.0..=24.0).contains(h)) || render.sunrise >= render.sunset {
            return Err("render: 0 <= sunrise < sunset <= 24 is needed".into());
        }
        if !(0.0..=1.0).contains(&render.poor_food_opacity) {
            return Err("render.poor_food_opacity must be in [0, 1]".into());
        }
        let theme = &self.theme;
        if theme.find_palette(&theme.palette).is_none() {
            return Err(format!(
                "theme.palette `{}` is not one of theme.palettes",
                theme.palette
            ));
        }
        for palette in &theme.palettes {
            if let Some(pair) = &palette.pair {
                if theme.find_palette(pair).is_none() {
                    return Err(format!(
                        "theme.palettes: `{pair}`, the pair of `{}`, does not exist",
                        palette.name
                    ));
                }
            }
        }
        if !(0.0..=100.0).contains(&theme.background_grey) || !(0.0..=1.0).contains(&theme.glow) {
            return Err(
                "theme.background_grey must be in [0, 100] and theme.glow in [0, 1]".into(),
            );
        }
        self.forage_params().validate().map_err(|e| e.to_string())
    }
}

/// Writes the values of `over` into `base`, section by section.
///
/// Lists are replaced, except `[[theme.palettes]]`: a palette replaces the one of
/// the same name, or is added to the list.
fn merge(base: &mut toml::Table, over: toml::Table) {
    use toml::Value::{Array, Table};
    for (key, value) in over {
        let is_palettes = key == "palettes";
        match (base.entry(key), value) {
            (toml::map::Entry::Occupied(mut slot), value) => match (slot.get_mut(), value) {
                (Table(base), Table(over)) => merge(base, over),
                (Array(base), Array(over)) if is_palettes => merge_palettes(base, over),
                (slot, value) => *slot = value,
            },
            (toml::map::Entry::Vacant(slot), value) => {
                slot.insert(value);
            }
        }
    }
}

fn merge_palettes(base: &mut Vec<toml::Value>, over: Vec<toml::Value>) {
    for palette in over {
        let name = palette.get("name");
        match base.iter_mut().find(|p| p.get("name") == name) {
            Some(existing) => *existing = palette,
            None => base.push(palette),
        }
    }
}

/// Path of the configuration given by `args`, the command line without the name of the
/// program: `--config <path>` or `--config=<path>`. Any other argument is an error, which
/// explains the usage: a misspelt option would otherwise start the default configuration.
pub fn config_path(args: impl IntoIterator<Item = OsString>) -> Result<Option<PathBuf>, String> {
    let mut args = args.into_iter();
    let mut path = None;
    while let Some(arg) = args.next() {
        let text = arg.to_string_lossy();
        let value = if text == "--config" {
            args.next()
        } else if let Some(value) = text.strip_prefix("--config=") {
            Some(value.into())
        } else if text.starts_with("-psn_") {
            // Given by older versions of macOS to the applications opened from the Finder.
            continue;
        } else {
            return Err(format!("unknown argument `{text}`\n{USAGE}"));
        };
        let value = value.filter(|v| !v.is_empty());
        path = Some(value.ok_or_else(|| format!("--config needs a path\n{USAGE}"))?);
    }
    Ok(path.map(PathBuf::from))
}

/// Configuration path from the command line, see [`config_path`], else from
/// [`CONFIG_ENV_VAR`].
pub fn config_path_from_env() -> Result<Option<PathBuf>, String> {
    let given = config_path(std::env::args_os().skip(1))?;
    Ok(given.or_else(|| std::env::var_os(CONFIG_ENV_VAR).map(PathBuf::from)))
}
