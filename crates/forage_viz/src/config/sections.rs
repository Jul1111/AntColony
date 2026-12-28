//! One struct per configuration section, plus reusable value types.

use std::path::PathBuf;

use bevy::prelude::{KeyCode, Resource};
use serde::{Deserialize, Serialize};

use super::theme::HexColor;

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
    /// Smallest width, in logical pixels.
    pub min_width: f32,
    /// Smallest height, in logical pixels.
    pub min_height: f32,
    /// Start in full screen.
    pub fullscreen: bool,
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

/// `[ui.style]`: widget look.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UiStyle {
    /// Widget corner radius, in pixels.
    pub corner_radius: f32,
    /// Corner radius of the check boxes, in logical pixels.
    pub check_radius: f32,
    /// Corner radius of the floating panels, in pixels.
    pub panel_radius: f32,
    /// Opacity of the floating panels, 0 to 1.
    pub panel_opacity: f32,
    /// Spacing between widgets, and padding of the panels, in pixels.
    pub item_spacing: f32,
    /// Size of ordinary text, in logical pixels.
    pub text_size: f32,
    /// Size of hints and chart labels.
    pub small_size: f32,
    /// Size of section titles.
    pub heading_size: f32,
    /// Size of the icons of the bars.
    pub icon_size: f32,
    /// Opacity of the scroll bar of the lists that the mouse is not over, 0 to 1.
    pub scroll_bar_opacity: f32,
}

/// `[ui.menu]`: home screen and pause menu.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MenuConfig {
    /// Start on the home screen; otherwise directly in the simulation.
    pub show_home: bool,
    /// Size of the title on the home screen, in logical pixels.
    pub title_size: f32,
    /// Space on the left of the home menu.
    pub home_margin: f32,
    /// Width taken from the scene by the home menu, its margin included.
    pub home_width: f32,
    /// Height of the other lines of the menus.
    pub row_height: f32,
    /// Space on the left of the icons of the menus.
    pub entry_padding: f32,
    /// Text size of the main button.
    pub primary_size: f32,
    /// Width of the menu buttons, in logical pixels.
    pub button_width: f32,
    /// Height of the main button.
    pub button_height: f32,
    /// Width of the map selection page.
    pub maps_width: f32,
    /// Height of the map selection page, at most.
    pub maps_height: f32,
    /// Size of a map preview: `[width, height]`.
    pub preview_size: [f32; 2],
    /// Size of the picture of an experiment in the list, in pixels.
    pub experiment_picture: [f32; 2],
    /// Darkening of the scene behind the menus, 0 to 1.
    pub veil_opacity: f32,
}

/// `[ui]`: layout of the HUD drawn over the map.
#[derive(Debug, Clone, PartialEq, Deserialize, Resource)]
#[serde(deny_unknown_fields)]
pub struct UiConfig {
    /// Whether a line tells what the colony is doing.
    pub story: bool,
    /// Fullness, 0 to 1, from which that line says that the colony is well fed.
    pub well_fed: f32,
    /// Space between the HUD and the window edges, in logical pixels.
    pub hud_margin: f32,
    /// Drawer width, in logical pixels.
    pub drawer_width: f32,
    /// Width of the card of the experiment being replayed, in pixels.
    pub experiment_width: f32,
    /// Width beside the drawer from which that card shows the publication, in pixels.
    pub experiment_room: f32,
    /// Seconds the drawer takes to slide, and notifications to fade out.
    pub animation_time: f32,
    /// Seconds a notification stays on screen.
    pub toast_duration: f64,
    /// Seconds a notification with a button stays on screen.
    pub action_duration: f64,
    /// Speed multipliers offered in the top bar.
    pub speed_presets: Vec<f64>,
    /// Longest scale bar, in logical pixels.
    pub scale_bar_width: f32,
    /// Height of each chart, in logical pixels.
    pub chart_height: f32,
    /// Width kept for the labels at the left of a chart.
    pub chart_axis_width: f32,
    /// Width of the names of the settings and statistics, in logical pixels.
    pub name_width: f32,
    /// Width of the sliders of the settings, in logical pixels.
    pub slider_width: f32,
    /// Home screen and menus.
    pub menu: MenuConfig,
    /// Widget look.
    pub style: UiStyle,
    /// Slider bounds.
    pub sliders: Sliders,
}

/// `[ui.sliders]`: bounds of every slider of the HUD.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sliders {
    /// Simulation speed multiplier.
    pub speed_multiplier: Bounds<f64>,
    /// `ants.count`.
    pub count: Bounds<usize>,
    /// `ants.forager_share`.
    pub forager_share: Bounds<f32>,
    /// `ants.scout_rate`.
    pub scout_rate: Bounds<f32>,
    /// `ants.recruits`.
    pub recruits: Bounds<f32>,
    /// `ants.drink_time`.
    pub drink_time: Bounds<f32>,
    /// `ants.unload_time`.
    pub unload_time: Bounds<f32>,
    /// `ants.full_loads`.
    pub full_loads: Bounds<f32>,
    /// `ants.start_fullness`.
    pub start_fullness: Bounds<f32>,
    /// `ants.digestion_days`.
    pub digestion_days: Bounds<f32>,
    /// `pheromones.choice_power`.
    pub choice_power: Bounds<f32>,
    /// `ants.speed`.
    pub speed: Bounds<f32>,
    /// `ants.turn_rate_deg`.
    pub turn_rate_deg: Bounds<f32>,
    /// `ants.compass_rate_deg`.
    pub compass_rate_deg: Bounds<f32>,
    /// `ants.wander_deg`.
    pub wander_deg: Bounds<f32>,
    /// `ants.sensor_angle_deg`.
    pub sensor_angle_deg: Bounds<f32>,
    /// `ants.sensor_distance`.
    pub sensor_distance: Bounds<f32>,
    /// `ants.path_error`.
    pub path_error: Bounds<f32>,
    /// `ants.ignore_trail`.
    pub ignore_trail: Bounds<f32>,
    /// `ants.recall_first`.
    pub recall_first: Bounds<f32>,
    /// `ants.recall_third`.
    pub recall_third: Bounds<f32>,
    /// `ants.contact_time`.
    pub contact_time: Bounds<f32>,
    /// `ants.crowded_marks`.
    pub crowded_marks: Bounds<f32>,
    /// `ants.push_chance`.
    pub push_chance: Bounds<f32>,
    /// `ants.drinking_space`.
    pub drinking_space: Bounds<f32>,
    /// `ants.give_up_time`.
    pub give_up_time: Bounds<f32>,
    /// `pheromones.deposit`.
    pub deposit: Bounds<f32>,
    /// `pheromones.threshold`.
    pub threshold: Bounds<f32>,
    /// `pheromones.lifetime`.
    pub lifetime: Bounds<f32>,
    /// `pheromones.diffusion`.
    pub diffusion: Bounds<f32>,
    /// Editor brush radius.
    pub brush_radius: Bounds<f32>,
    /// Radius of a new food source.
    pub food_radius: Bounds<f32>,
    /// Units in a new food source.
    pub food_amount: Bounds<u32>,
    /// `editor.food_sugar`.
    pub food_sugar: Bounds<f32>,
    /// `ants.u_turn_rate`.
    pub u_turn_rate: Bounds<f32>,
    /// `pheromones.sugar_effect`.
    pub sugar_effect: Bounds<f32>,
    /// `pheromones.silent_share`.
    pub silent_share: Bounds<f32>,
    /// `pheromones.crowding`.
    pub crowding: Bounds<f32>,
    /// `colony.lifespan_days`.
    pub lifespan_days: Bounds<f32>,
    /// `colony.outside_risk`.
    pub outside_risk: Bounds<f32>,
    /// `colony.eggs_per_day`.
    pub eggs_per_day: Bounds<f32>,
    /// `colony.brood_days`.
    pub brood_days: Bounds<f32>,
    /// `climate.temperature`.
    pub temperature: Bounds<f32>,
    /// `climate.swing`.
    pub swing: Bounds<f32>,
}

impl Sliders {
    /// Name of the first slider whose bounds are not `min < max`.
    pub fn first_invalid(&self) -> Option<&'static str> {
        let f32_bounds = [
            ("forager_share", self.forager_share),
            ("scout_rate", self.scout_rate),
            ("recruits", self.recruits),
            ("drink_time", self.drink_time),
            ("unload_time", self.unload_time),
            ("full_loads", self.full_loads),
            ("start_fullness", self.start_fullness),
            ("digestion_days", self.digestion_days),
            ("choice_power", self.choice_power),
            ("speed", self.speed),
            ("turn_rate_deg", self.turn_rate_deg),
            ("compass_rate_deg", self.compass_rate_deg),
            ("wander_deg", self.wander_deg),
            ("sensor_angle_deg", self.sensor_angle_deg),
            ("sensor_distance", self.sensor_distance),
            ("path_error", self.path_error),
            ("ignore_trail", self.ignore_trail),
            ("recall_first", self.recall_first),
            ("recall_third", self.recall_third),
            ("contact_time", self.contact_time),
            ("crowded_marks", self.crowded_marks),
            ("push_chance", self.push_chance),
            ("drinking_space", self.drinking_space),
            ("give_up_time", self.give_up_time),
            ("lifespan_days", self.lifespan_days),
            ("outside_risk", self.outside_risk),
            ("eggs_per_day", self.eggs_per_day),
            ("brood_days", self.brood_days),
            ("deposit", self.deposit),
            ("threshold", self.threshold),
            ("food_sugar", self.food_sugar),
            ("u_turn_rate", self.u_turn_rate),
            ("sugar_effect", self.sugar_effect),
            ("silent_share", self.silent_share),
            ("crowding", self.crowding),
            ("temperature", self.temperature),
            ("swing", self.swing),
            ("lifetime", self.lifetime),
            ("diffusion", self.diffusion),
            ("brush_radius", self.brush_radius),
            ("food_radius", self.food_radius),
        ];
        if !self.speed_multiplier.is_valid() || self.speed_multiplier.min <= 0.0 {
            return Some("speed_multiplier");
        }
        if !self.count.is_valid() {
            return Some("count");
        }
        if !self.food_amount.is_valid() || self.food_amount.min == 0 {
            return Some("food_amount");
        }
        f32_bounds
            .into_iter()
            .find(|(_, bounds)| !bounds.is_valid())
            .map(|(name, _)| name)
    }
}

/// `[keys]`: keyboard shortcuts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Resource)]
#[serde(deny_unknown_fields)]
pub struct KeysConfig {
    /// Pause / resume.
    pub pause: KeyCode,
    /// One tick while paused.
    pub step: KeyCode,
    /// Restart with the same seed.
    pub reset: KeyCode,
    /// Held with the left mouse button to move the view. When it is also the
    /// pause key, pause toggles on release, and only if the view was not moved.
    pub pan: KeyCode,
    /// Frame the whole map again.
    pub fit_view: KeyCode,
    /// Open / close the drawer.
    pub drawer: KeyCode,
    /// Open the pause menu, and go back in the menus.
    pub menu: KeyCode,
    /// Show the controls page.
    pub help: KeyCode,
    /// Switch full screen on or off.
    pub fullscreen: KeyCode,
    /// Save a picture of the scene.
    pub screenshot: KeyCode,
    /// Show the trail, where ants walked, or neither.
    pub ground_layer: KeyCode,
    /// Select the wall tool.
    pub tool_walls: KeyCode,
    /// Select the food tool.
    pub tool_food: KeyCode,
    /// Select the nest tool.
    pub tool_nest: KeyCode,
    /// Select the pheromone eraser.
    pub tool_pheromones: KeyCode,
    /// Select the tool that follows an ant.
    pub tool_follow: KeyCode,
    /// Held to resize the brush with the wheel instead of zooming.
    pub brush_size: KeyCode,
    /// With Cmd or Ctrl: undo a map edit; with Shift too: redo it. This is the
    /// character typed, not a key position, so it suits every keyboard layout.
    pub undo: char,
}

/// `[camera]`: zoom and pan of the view.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Resource)]
#[serde(deny_unknown_fields)]
pub struct CameraConfig {
    /// Smallest zoom; 1 frames the whole map.
    pub min_zoom: f32,
    /// Largest zoom.
    pub max_zoom: f32,
    /// Zoom factor per wheel line: each line multiplies the zoom by `1 + zoom_step`.
    pub zoom_step: f32,
    /// Trackpad scroll pixels counted as one wheel line.
    pub pixels_per_line: f32,
    /// How fast the view eases toward its target, per second.
    pub smoothing: f32,
}

/// `[capture]`: pictures of the scene.
#[derive(Debug, Clone, PartialEq, Deserialize, Resource)]
#[serde(deny_unknown_fields)]
pub struct CaptureConfig {
    /// Directory of the pictures.
    pub directory: PathBuf,
}

/// `[follow]`: following one ant.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Resource)]
#[serde(deny_unknown_fields)]
pub struct FollowConfig {
    /// Farthest ant that a click picks, in logical pixels.
    pub reach: f32,
    /// Zoom of the view when an ant is picked, unless it is already closer.
    pub zoom: f32,
    /// Distance between two points of the way drawn behind the ant, in millimetres.
    pub path_step: f32,
    /// Points kept.
    pub path_points: usize,
    /// Width of the ring and of the way of the ant, in pixels.
    pub line_width: f32,
    /// Opacity of the other ants while one is followed, 0 to 1.
    pub others_opacity: f32,
    /// Width and height of the drawing of what the ant feels, in logical pixels.
    pub senses_size: [f32; 2],
    /// Opacity of the ring around the ant that a click would pick, 0 to 1.
    pub hover_opacity: f32,
}

/// `[stats]`: chart sampling.
#[derive(Debug, Clone, PartialEq, Deserialize, Resource)]
#[serde(deny_unknown_fields)]
pub struct StatsConfig {
    /// Simulated seconds between two chart points.
    pub sample_interval: f64,
    /// Most chart points: past it, they are spaced out to cover the whole run.
    pub history: usize,
    /// Seconds over which the delivery rate is averaged.
    pub rate_window: f64,
    /// Directory of the CSV files.
    pub exports: PathBuf,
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
    /// Initial speed multiplier.
    pub speed: f64,
    /// Longest frame the simulation catches up with, in real seconds: it slows
    /// down instead of freezing the window on a computer that cannot keep up.
    pub max_frame_time: f64,
    /// Whether the simulation starts paused.
    pub start_paused: bool,
}

/// `[world]`: grid resolution.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Resource)]
#[serde(deny_unknown_fields)]
pub struct WorldConfig {
    /// Side of a pheromone / wall cell, in millimetres.
    pub cell_size: f32,
}

/// `[render]`: sizes and scales of the scene.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Resource)]
#[serde(deny_unknown_fields)]
pub struct RenderConfig {
    /// Space kept around the world, in logical pixels.
    pub margin: f32,
    /// Ant length, in millimetres.
    pub ant_length: f32,
    /// Side of one sprite frame in the generated atlas, in pixels (power of two, at least 16).
    pub ant_sprite_pixels: u32,
    /// Millimetres walked per gait cycle.
    pub ant_stride: f32,
    /// Most gait cycles drawn per real second, so legs stay readable when the
    /// simulation is sped up.
    pub max_gait_rate: f32,
    /// Opacity of ants that gave up and walk home empty-handed.
    pub homing_opacity: f32,
    /// Trail level drawn 63 % opaque; stronger trails get closer to full color.
    pub pheromone_intensity: f32,
    /// Contrast of the traffic map: higher makes quiet places fainter.
    pub traffic_contrast: f32,
    /// Opacity of the traffic map where most ants walked, 0 to 1.
    pub traffic_opacity: f32,
    /// Opacity of poor food; rich food is opaque.
    pub poor_food_opacity: f32,
    /// Bloom and vignette on, at startup (the drawer can switch them off).
    pub effects: bool,
    /// Bloom strength at full glow.
    pub bloom_intensity: f32,
    /// Brightness above which colors bloom, 0 to 1.
    pub bloom_threshold: f32,
    /// Halos drawn into textures are scaled by this while bloom is on, so the
    /// two do not add up.
    pub baked_glow_with_bloom: f32,
    /// Darkening of the window corners, 0 to 1.
    pub vignette_intensity: f32,
    /// Size of the clear centre of the vignette (about 0.5 to 2).
    pub vignette_radius: f32,
    /// Background grid spacing, in millimetres.
    pub grid_spacing: f32,
    /// Resolution of the wall texture, in pixels per wall cell.
    pub wall_pixels_per_cell: u32,
    /// Width of the glowing wall outline, in cells.
    pub wall_rim_width: f32,
    /// Width of the soft halo outside walls, in cells.
    pub wall_glow_width: f32,
    /// Spacing of the topographic lines inside walls, in cells.
    pub wall_contour_spacing: f32,
    /// How far the shadow of the card falls, in cells.
    pub shadow_offset: f32,
    /// Half width of the soft edge of this shadow, in cells.
    pub shadow_blur: f32,
    /// Darkness of this shadow, 0 to 1.
    pub shadow_opacity: f32,
    /// Radius of a food crystal, in millimetres.
    pub food_crystal_size: f32,
    /// Pulse speed of food crystals, in radians per second.
    pub pulse_speed: f32,
    /// Seconds for a nest ring to expand.
    pub nest_ring_period: f32,
    /// Color laid over the scene at night.
    pub night_color: HexColor,
    /// Its opacity in the middle of the night, 0 to 1.
    pub night_opacity: f32,
    /// Hour of the day when it is fully light.
    pub sunrise: f32,
    /// Hour of the day when the light starts to go.
    pub sunset: f32,
    /// Hours that the light takes to come or go.
    pub twilight: f32,
}

/// Mouse editing tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EditTool {
    /// Left paints walls, right erases them.
    Walls,
    /// Left adds a food source, right removes the one under the cursor.
    Food,
    /// Left moves the nest.
    Nest,
    /// Either button erases pheromones.
    Pheromones,
    /// Left picks an ant to follow; the map is not changed.
    Follow,
}

/// `[editor]`: initial editor settings.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Resource)]
#[serde(deny_unknown_fields)]
pub struct EditorConfig {
    /// Selected tool.
    pub tool: EditTool,
    /// Brush radius for walls and the pheromone eraser, in millimetres.
    pub brush_radius: f32,
    /// Radius of a new food source, in millimetres.
    pub food_radius: f32,
    /// Units in a new food source.
    pub food_amount: u32,
    /// Sugar content of new food sources, in moles per litre.
    pub food_sugar: f32,
    /// Growth of the brush per wheel line: each line multiplies its radius by `1 + brush_step`.
    pub brush_step: f32,
    /// Opacity of the brush preview, 0 to 1.
    pub preview_opacity: f32,
    /// Map edits that can be undone.
    pub undo_steps: usize,
}

/// `[settings]`: choices remembered from one session to the next.
#[derive(Debug, Clone, PartialEq, Deserialize, Resource)]
#[serde(deny_unknown_fields)]
pub struct SettingsConfig {
    /// File holding them.
    pub file: PathBuf,
    /// Seconds between two checks for changes to write.
    pub save_interval: f32,
}

/// `[maps]`: where maps are listed and saved.
#[derive(Debug, Clone, PartialEq, Deserialize, Resource)]
#[serde(deny_unknown_fields)]
pub struct MapsConfig {
    /// Folder scanned for `.toml` maps, and where "Save as" writes.
    pub directory: PathBuf,
    /// Size of a "New empty" map.
    pub empty: EmptyMapConfig,
}

/// `[maps.empty]`: the "New empty" map.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EmptyMapConfig {
    /// Width, in millimetres.
    pub width: f32,
    /// Height, in millimetres.
    pub height: f32,
    /// Nest radius, in millimetres.
    pub nest_radius: f32,
}
