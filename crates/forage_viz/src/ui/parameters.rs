//! Parameters page of the drawer: the behaviour parameters, in groups that fold.

use std::ops::RangeInclusive;

use bevy::prelude::MessageWriter;
use bevy_egui::egui;
use egui_phosphor::regular as icons;
use forage_core::ForageParams;

use super::style::checkbox;
use super::HudData;
use crate::config::{Bounds, Sliders, UiConfig};
use crate::simulation::SimCommand;

/// Groups, in order, and whether they are open at first.
pub const GROUPS: [(&str, bool); 6] = [
    ("Climate", true),
    ("Colony", true),
    ("Trips", false),
    ("Memory", false),
    ("Contacts", false),
    ("Trail", false),
];

/// Name and explanation of the number of workers, the only whole number.
const WORKERS: (&str, &str) = (
    "Workers",
    "Workers in the colony. Only some of them forage.",
);

/// Name of the setting used only by day and night.
const SWING: &str = "Swing over a day";

/// A behaviour parameter that a slider changes.
pub struct Setting {
    /// One of [`GROUPS`].
    pub group: &'static str,
    /// Name shown.
    pub name: &'static str,
    /// Unit written after the value.
    pub unit: &'static str,
    /// Value shown for a parameter of 1.
    pub scale: f32,
    /// Whether the slider is logarithmic.
    pub logarithmic: bool,
    /// The parameter.
    pub value: fn(&mut ForageParams) -> &mut f32,
    /// Bounds of the parameter.
    pub bounds: fn(&Sliders) -> Bounds<f32>,
    /// Explanation.
    pub hint: &'static str,
}

/// Every setting but the number of workers and the switch of day and night.
pub const SETTINGS: &[Setting] = &[
    Setting {
        group: "Climate",
        name: "Temperature",
        unit: " °C",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.climate.temperature,
        bounds: |s| s.temperature,
        hint: "Ants walk faster and trails vanish sooner when it is warm. Most ants go out from 26 to 30 °C.",
    },
    Setting {
        group: "Climate",
        name: SWING,
        unit: " °C",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.climate.swing,
        bounds: |s| s.swing,
        hint: "Most difference with the temperature above, which is then the mean over a day.",
    },
    Setting {
        group: "Colony",
        name: "Foragers",
        unit: " %",
        scale: 100.0,
        logarithmic: false,
        value: |p| &mut p.ants.forager_share,
        bounds: |s| s.forager_share,
        hint: "Share of the workers that bring food; the others stay in the nest. About 20 % in black garden ants.",
    },
    Setting {
        group: "Colony",
        name: "Scouting trips",
        unit: " /h",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.ants.scout_rate,
        bounds: |s| s.scout_rate,
        hint: "Trips per hour of a forager that nobody recruits.",
    },
    Setting {
        group: "Colony",
        name: "Ants recruited",
        unit: "",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.ants.recruits,
        bounds: |s| s.recruits,
        hint: "Foragers that leave because of one ant back with rich food, while all wait in the nest.",
    },
    Setting {
        group: "Colony",
        name: "Loads per worker",
        unit: "",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.ants.full_loads,
        bounds: |s| s.full_loads,
        hint: "Loads that each worker holds when the colony is full. 0: it never gets full.",
    },
    Setting {
        group: "Colony",
        name: "Fed at start",
        unit: " %",
        scale: 100.0,
        logarithmic: false,
        value: |p| &mut p.ants.start_fullness,
        bounds: |s| s.start_fullness,
        hint: "How full the colony is at the start: 0 starved, 100 full. Used at the next reset.",
    },
    Setting {
        group: "Colony",
        name: "Digestion",
        unit: " days",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.ants.digestion_days,
        bounds: |s| s.digestion_days,
        hint: "Mean time before food is digested and the colony gets hungry again.",
    },
    Setting {
        group: "Colony",
        name: "Life of a worker",
        unit: " days",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.colony.lifespan_days,
        bounds: |s| s.lifespan_days,
        hint: "Mean life of a worker that stays in the nest. One to two years for this species. 0: nobody dies.",
    },
    Setting {
        group: "Colony",
        name: "Risk outside",
        unit: "×",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.colony.outside_risk,
        bounds: |s| s.outside_risk,
        hint: "How many times more often ants die outside than in the nest. Known to be higher, not measured: an assumption.",
    },
    Setting {
        group: "Colony",
        name: "Eggs",
        unit: " / day",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.colony.eggs_per_day,
        bounds: |s| s.eggs_per_day,
        hint: "Eggs laid per day by the queen of a full colony, fewer when it is hungry. An assumption. 0: no births.",
    },
    Setting {
        group: "Colony",
        name: "Egg to worker",
        unit: " days",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.colony.brood_days,
        bounds: |s| s.brood_days,
        hint: "Mean time from an egg to a worker, at 25 °C.",
    },
    Setting {
        group: "Trips",
        name: "Walking speed",
        unit: " mm/s",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.ants.speed,
        bounds: |s| s.speed,
        hint: "Black garden ants average about 25 mm/s.",
    },
    Setting {
        group: "Trips",
        name: "Drinking time",
        unit: " s",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.ants.drink_time,
        bounds: |s| s.drink_time,
        hint: "Time spent drinking at the food.",
    },
    Setting {
        group: "Trips",
        name: "Unloading time",
        unit: " s",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.ants.unload_time,
        bounds: |s| s.unload_time,
        hint: "Time spent giving the food to other workers in the nest.",
    },
    Setting {
        group: "Trips",
        name: "Gives up after",
        unit: " s",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.ants.give_up_time,
        bounds: |s| s.give_up_time,
        hint: "An ant that finds nothing for this long walks back to the nest.",
    },
    Setting {
        group: "Trips",
        name: "Ignores trails",
        unit: " %",
        scale: 100.0,
        logarithmic: false,
        value: |p| &mut p.ants.ignore_trail,
        bounds: |s| s.ignore_trail,
        hint: "Share of the trips on which an ant explores instead of following trails. About 13 % in black garden ants.",
    },
    Setting {
        group: "Trips",
        name: "U-turns",
        unit: " /s",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.ants.u_turn_rate,
        bounds: |s| s.u_turn_rate,
        hint: "How often an ant turns back on a faint trail that leads the wrong way.",
    },
    Setting {
        group: "Trips",
        name: "Turn to a trail",
        unit: " °/s",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.ants.turn_rate_deg,
        bounds: |s| s.turn_rate_deg,
        hint: "How sharply ants turn toward a trail smelled on one side only.",
    },
    Setting {
        group: "Trips",
        name: "Turn to the nest",
        unit: " °/s",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.ants.compass_rate_deg,
        bounds: |s| s.compass_rate_deg,
        hint: "How sharply ants turn toward the nest they remember, or away from it to follow a trail to the food.",
    },
    Setting {
        group: "Trips",
        name: "Random turning",
        unit: " °",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.ants.wander_deg,
        bounds: |s| s.wander_deg,
        hint: "Random turning in one second. More of it explores better but follows trails less well.",
    },
    Setting {
        group: "Trips",
        name: "Antenna angle",
        unit: " °",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.ants.sensor_angle_deg,
        bounds: |s| s.sensor_angle_deg,
        hint: "Angle between the heading and each antenna. Wider finds trails, narrower follows them.",
    },
    Setting {
        group: "Trips",
        name: "Smell range",
        unit: " mm",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.ants.sensor_distance,
        bounds: |s| s.sensor_distance,
        hint: "How far ants smell trails, and perceive the nest and food.",
    },
    Setting {
        group: "Memory",
        name: "Nest position error",
        unit: " mm",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.ants.path_error,
        bounds: |s| s.path_error,
        hint: "Error on the remembered place of the nest after walking one metre. Ants that miss the nest search around.",
    },
    Setting {
        group: "Memory",
        name: "Recall, 1 visit",
        unit: " %",
        scale: 100.0,
        logarithmic: false,
        value: |p| &mut p.ants.recall_first,
        bounds: |s| s.recall_first,
        hint: "Chance that an ant remembers the way to its food after one visit. Measured: 75 %.",
    },
    Setting {
        group: "Memory",
        name: "Recall, 3 visits",
        unit: " %",
        scale: 100.0,
        logarithmic: false,
        value: |p| &mut p.ants.recall_third,
        bounds: |s| s.recall_third,
        hint: "Chance that an ant remembers the way to its food after three visits or more. Measured: 95 %.",
    },
    Setting {
        group: "Contacts",
        name: "Time per meeting",
        unit: " s",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.ants.contact_time,
        bounds: |s| s.contact_time,
        hint: "Time lost by two ants that meet head-on. Measured: 0.45. 0 turns contacts off.",
    },
    Setting {
        group: "Contacts",
        name: "Marks in a crowd",
        unit: " %",
        scale: 100.0,
        logarithmic: false,
        value: |p| &mut p.ants.crowded_marks,
        bounds: |s| s.crowded_marks,
        hint: "Share of its usual marks that an ant lays after 10 contacts over 20 cm. Measured: 55 %.",
    },
    Setting {
        group: "Contacts",
        name: "Pushed to the other branch",
        unit: " %",
        scale: 100.0,
        logarithmic: false,
        value: |p| &mut p.ants.push_chance,
        bounds: |s| s.push_chance,
        hint: "Chance that an ant which has just entered a narrow branch is pushed to the other one when it meets an ant head-on. Measured: 57 %.",
    },
    Setting {
        group: "Contacts",
        name: "Room to drink",
        unit: " mm",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.ants.drinking_space,
        bounds: |s| s.drinking_space,
        hint: "Edge of a food source taken by each ant drinking there. Ants that find no room look elsewhere. 0 for no limit.",
    },
    Setting {
        group: "Trail",
        name: "Marking strength",
        unit: "",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.pheromones.deposit,
        bounds: |s| s.deposit,
        hint: "Most trail an ant adds: when it leaves rich and far food.",
    },
    Setting {
        group: "Trail",
        name: "Rich food bonus",
        unit: " %",
        scale: 100.0,
        logarithmic: false,
        value: |p| &mut p.pheromones.sugar_effect,
        bounds: |s| s.sugar_effect,
        hint: "How much more ants mark for rich food than for poor food. Measured: 43 %.",
    },
    Setting {
        group: "Trail",
        name: "Unmarked trips",
        unit: " %",
        scale: 100.0,
        logarithmic: false,
        value: |p| &mut p.pheromones.silent_share,
        bounds: |s| s.silent_share,
        hint: "Share of the trips on which an ant marks nothing.",
    },
    Setting {
        group: "Trail",
        name: "Saturation level",
        unit: "",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.pheromones.crowding,
        bounds: |s| s.crowding,
        hint: "Trail level at which ants mark, and turn back, half as much as on a new trail.",
    },
    Setting {
        group: "Trail",
        name: "Faintest trail",
        unit: "",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.pheromones.threshold,
        bounds: |s| s.threshold,
        hint: "Trails fainter than this are hardly perceived.",
    },
    Setting {
        group: "Trail",
        name: "Trail preference",
        unit: "",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.pheromones.choice_power,
        bounds: |s| s.choice_power,
        hint: "How sharply ants favour the stronger side of a trail. Measured: 2.",
    },
    Setting {
        group: "Trail",
        name: "Trail lifetime",
        unit: " min",
        scale: 1.0 / 60.0,
        logarithmic: true,
        value: |p| &mut p.pheromones.lifetime,
        bounds: |s| s.lifetime,
        hint: "Time after which 37 % of an unused trail is left. Short lifetimes forget old trails quickly.",
    },
    Setting {
        group: "Trail",
        name: "Spreading",
        unit: " /s",
        scale: 1.0,
        logarithmic: false,
        value: |p| &mut p.pheromones.diffusion,
        bounds: |s| s.diffusion,
        hint: "How fast pheromones spread to the cells around, making trails wider and fainter.",
    },
];

/// A named slider, with a button back to the default value once it is changed.
pub(super) struct Row<'a> {
    pub name: &'a str,
    pub hint: &'a str,
    pub value: f64,
    pub range: RangeInclusive<f64>,
    pub suffix: &'a str,
    pub logarithmic: bool,
    pub whole: bool,
    /// Default value, when it is another one.
    pub default: Option<f64>,
}

impl Row<'_> {
    /// Draws the row; returns the new value when it changed.
    pub fn show(self, ui: &mut egui::Ui, config: &UiConfig) -> Option<f64> {
        let mut value = self.value;
        ui.horizontal(|ui| {
            let mut name = egui::RichText::new(self.name);
            if self.default.is_some() {
                name = name.color(ui.visuals().hyperlink_color);
            }
            let size = egui::vec2(config.name_width, ui.spacing().interact_size.y);
            let layout = egui::Layout::left_to_right(egui::Align::Center);
            ui.allocate_ui_with_layout(size, layout, |ui| {
                ui.set_min_width(config.name_width);
                ui.label(name).on_hover_text(self.hint);
            });
            ui.spacing_mut().slider_width = config.slider_width;
            let mut slider = egui::Slider::new(&mut value, self.range)
                .suffix(self.suffix)
                .logarithmic(self.logarithmic);
            if self.whole {
                slider = slider.integer();
            }
            let mut changed = ui.add(slider).on_hover_text(self.hint).changed();
            if let Some(default) = self.default {
                let back = egui::Button::new(icons::ARROW_COUNTER_CLOCKWISE).frame(false);
                let hint = format!("Back to {}{}", rounded(default), self.suffix);
                if ui.add(back).on_hover_text(hint).clicked() {
                    value = default;
                    changed = true;
                }
            }
            changed.then_some(value)
        })
        .inner
    }
}

/// `value` with at most three decimals.
fn rounded(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

/// Number of settings of `group` that differ between `params` and `defaults`.
pub fn changed_in(group: &str, params: &ForageParams, defaults: &ForageParams) -> usize {
    let (mut params, mut defaults) = (params.clone(), defaults.clone());
    let sliders = SETTINGS
        .iter()
        .filter(|s| s.group == group)
        .filter(|s| *(s.value)(&mut params) != *(s.value)(&mut defaults))
        .count();
    let others = match group {
        "Climate" => params.climate.day_night != defaults.climate.day_night,
        "Colony" => params.ants.count != defaults.ants.count,
        _ => false,
    };
    sliders + usize::from(others)
}

/// Draws the page.
pub(super) fn show(ui: &mut egui::Ui, data: &HudData, commands: &mut MessageWriter<SimCommand>) {
    let defaults = &data.defaults.0;
    let mut params = data.sim.params().clone();
    let mut changed = false;
    for (group, open) in GROUPS {
        let title = match changed_in(group, &params, defaults) {
            0 => group.to_owned(),
            count => format!("{group} ({count} changed)"),
        };
        egui::CollapsingHeader::new(egui::RichText::new(title).heading())
            .id_salt(group)
            .default_open(open)
            .show_unindented(ui, |ui| {
                if group == "Colony" {
                    changed |= workers(ui, data, &mut params);
                }
                for setting in SETTINGS.iter().filter(|s| s.group == group) {
                    let swing = setting.name == SWING;
                    if swing {
                        changed |= day_night(ui, data, &mut params);
                    }
                    let usable = !swing || params.climate.day_night;
                    ui.add_enabled_ui(usable, |ui| {
                        changed |= slider(ui, data, setting, &mut params);
                    });
                }
            });
    }
    ui.separator();
    let all = egui::Button::new(format!(
        "{} Reset parameters",
        icons::ARROW_COUNTER_CLOCKWISE
    ));
    if ui
        .add_enabled(data.sim.params() != defaults, all)
        .on_hover_text("Every parameter back to the configuration")
        .clicked()
    {
        params = defaults.clone();
        changed = true;
    }
    if changed {
        commands.write(SimCommand::SetParams(params));
    }
}

fn workers(ui: &mut egui::Ui, data: &HudData, params: &mut ForageParams) -> bool {
    let bounds = data.config.sliders.count;
    let default = data.defaults.0.ants.count;
    let row = Row {
        name: WORKERS.0,
        hint: WORKERS.1,
        value: params.ants.count as f64,
        range: bounds.min as f64..=bounds.max as f64,
        suffix: "",
        logarithmic: false,
        whole: true,
        default: (params.ants.count != default).then_some(default as f64),
    };
    let value = row.show(ui, &data.config);
    if let Some(value) = value {
        params.ants.count = value as usize;
    }
    value.is_some()
}

fn day_night(ui: &mut egui::Ui, data: &HudData, params: &mut ForageParams) -> bool {
    let value = &mut params.climate.day_night;
    checkbox(ui, &data.config.style, value, "Day and night")
        .on_hover_text("The temperature changes over 24 hours, and the scene darkens at night.")
        .changed()
}

fn slider(ui: &mut egui::Ui, data: &HudData, setting: &Setting, params: &mut ForageParams) -> bool {
    let default = *(setting.value)(&mut data.defaults.0.clone());
    let bounds = (setting.bounds)(&data.config.sliders);
    let shown = |value: f32| f64::from(value * setting.scale);
    let value = (setting.value)(params);
    let row = Row {
        name: setting.name,
        hint: setting.hint,
        value: shown(*value),
        range: shown(bounds.min)..=shown(bounds.max),
        suffix: setting.unit,
        logarithmic: setting.logarithmic,
        whole: false,
        default: (*value != default).then(|| shown(default)),
    };
    let Some(new) = row.show(ui, &data.config) else {
        return false;
    };
    // The default comes back exactly, whatever the rounding of the scale.
    *value = if new == shown(default) {
        default
    } else {
        new as f32 / setting.scale
    };
    true
}
