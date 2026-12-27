//! Drawer on the right: statistics, parameters, map and look.

use bevy::prelude::*;
use bevy_egui::egui;
use egui_phosphor::regular as icons;
use egui_plot::{Line, Plot, PlotPoints};
use forage_core::ForageParams;

use super::style::{panel_frame, to_egui};
use super::{look, DrawerTab, HudData, HudOutput};
use crate::config::{Bounds, Palette, Sliders, UiConfig};
use crate::input::key_name;
use crate::maps_plugin::MapRequest;
use crate::menu::{Leave, MenuRequest};
use crate::simulation::{Sim, SimCommand};
use crate::stats::StatsHistory;
use crate::units;

/// Draws the drawer below `top`, sliding in from the right edge. It ends above the
/// tool bar, which covers `tools`, when the window is too narrow for both.
pub fn show(ctx: &egui::Context, top: f32, tools: egui::Rect, data: &HudData, out: &mut HudOutput) {
    let config = &data.config;
    let (margin, width) = (config.hud_margin, config.drawer_width);
    let open = ctx.animate_bool_with_time(
        "drawer_slide".into(),
        out.hud.drawer_open,
        config.animation_time,
    );
    if open == 0.0 {
        return;
    }
    let frame = panel_frame(ctx, &config.style);
    let padding = frame.total_margin().sum();
    let window = ctx.viewport_rect();
    let shown = (width + margin) * open;
    let position = egui::pos2(window.right() - shown, top + margin);
    let bottom = if window.right() - width - 2.0 * margin < tools.right() {
        tools.top()
    } else {
        window.bottom()
    };
    let height = bottom - margin - position.y;
    egui::Area::new("drawer".into())
        .fixed_pos(position)
        // It starts outside of the window while sliding.
        .constrain(false)
        .show(ctx, |ui| {
            // Areas keep their last size: without this, a page longer than the
            // previous one would be cut.
            ui.set_max_height(height);
            frame.show(ui, |ui| {
                ui.set_width(width - padding.x);
                tabs(ui, &mut out.hud.tab);
                ui.separator();
                let used = ui.min_rect().height() + ui.spacing().item_spacing.y;
                egui::ScrollArea::vertical()
                    .id_salt(out.hud.tab as u8)
                    .max_height((height - padding.y - used).max(0.0))
                    .auto_shrink([false, true])
                    .show(ui, |ui| page(ui, data, out));
            });
        });
}

fn tabs(ui: &mut egui::Ui, current: &mut DrawerTab) {
    ui.horizontal(|ui| {
        for (tab, glyph, name) in [
            (DrawerTab::Stats, icons::CHART_LINE, "Stats"),
            (
                DrawerTab::Parameters,
                icons::SLIDERS_HORIZONTAL,
                "Parameters",
            ),
            (DrawerTab::Map, icons::MAP_TRIFOLD, "Map"),
            (DrawerTab::Look, icons::PALETTE, "Look"),
        ] {
            ui.selectable_value(current, tab, format!("{glyph} {name}"));
        }
    });
}

fn page(ui: &mut egui::Ui, data: &HudData, out: &mut HudOutput) {
    let sliders = &data.config.sliders;
    match out.hud.tab {
        DrawerTab::Stats => {
            statistics(ui, &data.sim, &data.history);
            charts(ui, &data.history, &data.config, &out.palette.palette);
        }
        DrawerTab::Parameters => {
            run(ui, data, &mut out.commands);
            ui.separator();
            parameters(ui, &data.sim, &data.defaults.0, sliders, &mut out.commands);
        }
        DrawerTab::Map => map(ui, data, out),
        DrawerTab::Look => look::show(ui, data, out),
    }
}

/// Restarting and fine speed control.
fn run(ui: &mut egui::Ui, data: &HudData, commands: &mut MessageWriter<SimCommand>) {
    ui.heading("Run");
    ui.horizontal(|ui| {
        if ui
            .button(format!("{} Reset", icons::ARROW_COUNTER_CLOCKWISE))
            .on_hover_text(format!(
                "Restart with the same seed ({})",
                key_name(data.keys.reset)
            ))
            .clicked()
        {
            commands.write(SimCommand::Reset);
        }
        if ui
            .button(format!("{} New seed", icons::DICE_FIVE))
            .on_hover_text("Restart with a new random seed")
            .clicked()
        {
            commands.write(SimCommand::NewSeed);
        }
    });
    let mut speed = data.time.relative_speed_f64();
    let range = data.config.sliders.speed_multiplier.range();
    let slider = egui::Slider::new(&mut speed, range)
        .logarithmic(true)
        .text("speed ×");
    if ui.add(slider).changed() {
        commands.write(SimCommand::SetSpeed(speed));
    }
}

/// One slider per behaviour parameter; `defaults` restores the configuration.
fn parameters(
    ui: &mut egui::Ui,
    sim: &Sim,
    defaults: &ForageParams,
    sliders: &Sliders,
    commands: &mut MessageWriter<SimCommand>,
) {
    let mut params = sim.params().clone();
    let mut changed = false;
    ui.heading("Climate");
    let climate = &mut params.climate;
    changed |= slider(
        ui,
        &mut climate.temperature,
        sliders.temperature,
        "temperature °C",
        "Ants walk faster and trails vanish sooner when it is warm. Most ants go out from 26 to 30 °C.",
    );
    changed |= ui
        .checkbox(&mut climate.day_night, "Day and night")
        .on_hover_text("The temperature changes over 24 hours, and the scene darkens at night.")
        .changed();
    ui.add_enabled_ui(climate.day_night, |ui| {
        changed |= slider(
            ui,
            &mut climate.swing,
            sliders.swing,
            "day / night ± °C",
            "Most difference with the temperature above, which is then the mean over a day.",
        );
    });
    ui.heading("Ants");
    let ants = &mut params.ants;
    changed |= ui
        .add(egui::Slider::new(&mut ants.count, sliders.count.range()).text("count"))
        .on_hover_text("Workers in the colony. Only some of them forage.")
        .changed();
    changed |= slider(
        ui,
        &mut ants.forager_share,
        sliders.forager_share,
        "foragers",
        "Share of the workers that bring food; the others stay in the nest. About 0.2 in black garden ants.",
    );
    changed |= slider(
        ui,
        &mut ants.scout_rate,
        sliders.scout_rate,
        "scouting /h",
        "Trips per hour of a forager that nobody recruits.",
    );
    changed |= slider(
        ui,
        &mut ants.recruits,
        sliders.recruits,
        "recruits",
        "Foragers that leave because of one ant back with rich food, while all wait in the nest.",
    );
    changed |= slider(
        ui,
        &mut ants.drink_time,
        sliders.drink_time,
        "drinking s",
        "Time spent drinking at the food.",
    );
    changed |= slider(
        ui,
        &mut ants.unload_time,
        sliders.unload_time,
        "unloading s",
        "Time spent giving the food to other workers in the nest.",
    );
    changed |= slider(
        ui,
        &mut ants.full_loads,
        sliders.full_loads,
        "loads if full",
        "Loads that each worker holds when the colony is full. 0: it never gets full.",
    );
    changed |= slider(
        ui,
        &mut ants.start_fullness,
        sliders.start_fullness,
        "fed at start",
        "How full the colony is at the start: 0 starved, 1 full. Used at the next reset.",
    );
    changed |= slider(
        ui,
        &mut ants.digestion_days,
        sliders.digestion_days,
        "digestion days",
        "Mean time before food is digested and the colony gets hungry again.",
    );
    changed |= slider(
        ui,
        &mut ants.speed,
        sliders.speed,
        "speed mm/s",
        "Walking speed. Black garden ants average about 25 mm/s.",
    );
    changed |= slider(
        ui,
        &mut ants.turn_rate_deg,
        sliders.turn_rate_deg,
        "trail turn °/s",
        "How sharply ants turn toward a trail smelled on one side only.",
    );
    changed |= slider(
        ui,
        &mut ants.compass_rate_deg,
        sliders.compass_rate_deg,
        "compass turn °/s",
        "How sharply ants turn toward the nest they remember, or away from it to follow a trail to the food.",
    );
    changed |= slider(
        ui,
        &mut ants.wander_deg,
        sliders.wander_deg,
        "random turn °",
        "Random turning in one second. More of it explores better but follows trails less well.",
    );
    changed |= slider(
        ui,
        &mut ants.sensor_angle_deg,
        sliders.sensor_angle_deg,
        "antenna angle °",
        "Angle between the heading and each antenna. Wider finds trails, narrower follows them.",
    );
    changed |= slider(
        ui,
        &mut ants.sensor_distance,
        sliders.sensor_distance,
        "sensor distance mm",
        "How far ants smell trails, and perceive the nest and food.",
    );
    changed |= slider(
        ui,
        &mut ants.path_error,
        sliders.path_error,
        "memory error mm",
        "Error on the remembered place of the nest after walking one metre. Ants that miss the nest search around.",
    );
    changed |= slider(
        ui,
        &mut ants.ignore_trail,
        sliders.ignore_trail,
        "ignore trail",
        "Share of the trips on which an ant explores instead of following trails. About 0.13 in black garden ants.",
    );
    changed |= slider(
        ui,
        &mut ants.recall_first,
        sliders.recall_first,
        "memory, 1 visit",
        "Chance that an ant remembers the way to its food after one visit. Measured: 0.75.",
    );
    changed |= slider(
        ui,
        &mut ants.recall_third,
        sliders.recall_third,
        "memory, 3 visits",
        "Chance that an ant remembers the way to its food after three visits or more. Measured: 0.95.",
    );
    changed |= slider(
        ui,
        &mut ants.contact_time,
        sliders.contact_time,
        "contact s",
        "Time lost by two ants that meet head-on. Measured: 0.45. 0 turns contacts off.",
    );
    changed |= slider(
        ui,
        &mut ants.crowded_marks,
        sliders.crowded_marks,
        "marks if crowded",
        "Share of its usual marks that an ant lays after 10 contacts over 20 cm. Measured: 0.55.",
    );
    changed |= slider(
        ui,
        &mut ants.drinking_space,
        sliders.drinking_space,
        "drinking mm",
        "Edge of a food source taken by each ant drinking there. Ants that find no room look elsewhere. 0 for no limit.",
    );
    changed |= slider(
        ui,
        &mut ants.u_turn_rate,
        sliders.u_turn_rate,
        "U-turns /s",
        "How often an ant turns back on a faint trail that leads the wrong way.",
    );
    changed |= slider(
        ui,
        &mut ants.give_up_time,
        sliders.give_up_time,
        "give up after s",
        "An ant that finds nothing for this long walks back to the nest.",
    );
    ui.heading("Pheromones");
    let pheromones = &mut params.pheromones;
    changed |= slider(
        ui,
        &mut pheromones.deposit,
        sliders.deposit,
        "deposit",
        "Most trail an ant adds: when it leaves rich and far food.",
    );
    changed |= slider(
        ui,
        &mut pheromones.sugar_effect,
        sliders.sugar_effect,
        "sugar effect",
        "How much more ants mark for rich food than for poor food. Measured: 0.43, that is 43 % more.",
    );
    changed |= slider(
        ui,
        &mut pheromones.silent_share,
        sliders.silent_share,
        "silent trips",
        "Share of the trips on which an ant marks nothing.",
    );
    changed |= slider(
        ui,
        &mut pheromones.crowding,
        sliders.crowding,
        "crowding",
        "Trail level at which ants mark, and turn back, half as much as on a new trail.",
    );
    changed |= slider(
        ui,
        &mut pheromones.threshold,
        sliders.threshold,
        "threshold",
        "Trails fainter than this are hardly perceived.",
    );
    changed |= slider(
        ui,
        &mut pheromones.choice_power,
        sliders.choice_power,
        "choice power",
        "How sharply ants favour the stronger side of a trail. Measured: 2.",
    );
    let mut minutes = pheromones.lifetime / 60.0;
    let bounds = sliders.lifetime;
    let lifetime = egui::Slider::new(&mut minutes, bounds.min / 60.0..=bounds.max / 60.0)
        .logarithmic(true)
        .text("trail lifetime min");
    if ui
        .add(lifetime)
        .on_hover_text("Time after which 37 % of an unused trail is left. Short lifetimes forget old trails quickly.")
        .changed()
    {
        pheromones.lifetime = minutes * 60.0;
        changed = true;
    }
    changed |= slider(
        ui,
        &mut pheromones.diffusion,
        sliders.diffusion,
        "diffusion / s",
        "How fast pheromones spread to the cells around, making trails wider and fainter.",
    );
    if ui
        .add_enabled(sim.params() != defaults, egui::Button::new("Defaults"))
        .clicked()
    {
        params = defaults.clone();
        changed = true;
    }
    if changed {
        commands.write(SimCommand::SetParams(params));
    }
}

/// A labelled slider explained by `hint`; true when the value changed.
fn slider(ui: &mut egui::Ui, value: &mut f32, bounds: Bounds<f32>, text: &str, hint: &str) -> bool {
    ui.add(egui::Slider::new(value, bounds.range()).text(text))
        .on_hover_text(hint)
        .changed()
}

/// Counters of the simulation.
fn statistics(ui: &mut egui::Ui, sim: &Sim, history: &StatsHistory) {
    let stats = sim.stats();
    let rate = history.latest().map_or(0.0, |s| s.rate);
    egui::Grid::new("stats").num_columns(2).show(ui, |ui| {
        let mut row = |name: &str, value: String| {
            ui.label(name);
            ui.label(value);
            ui.end_row();
        };
        row("Time", units::clock(sim.time()));
        if sim.params().climate.day_night {
            row("Hour", units::hour(sim.hour()));
        }
        row("Temperature", format!("{:.1} °C", sim.temperature()));
        row("Seed", sim.seed().to_string());
        row("Food delivered", stats.delivered.to_string());
        row("Food left", stats.remaining.to_string());
        row("Delivery rate", format!("{:.0} / min", rate * 60.0));
        let fed = if sim.params().ants.full_loads > 0.0 {
            format!("{:.0} %", 100.0 * sim.fullness())
        } else {
            "off".into()
        };
        row("Colony fed", fed);
        row("Ants in the nest", stats.resting.to_string());
        row("Ants searching", stats.searching.to_string());
        row("Ants carrying", stats.carrying.to_string());
        row("Ants homing", stats.homing.to_string());
    });
}

/// Delivery rate and carrying ants over time.
fn charts(ui: &mut egui::Ui, history: &StatsHistory, config: &UiConfig, palette: &Palette) {
    let series = |value: fn(&crate::stats::Sample) -> f64| -> PlotPoints<'static> {
        history
            .samples()
            .map(|s| [s.time / 60.0, value(s)])
            .collect()
    };
    let chart =
        |ui: &mut egui::Ui, id: &str, name: &str, color: Color, points: PlotPoints<'static>| {
            ui.small(name);
            Plot::new(id)
                .height(config.chart_height)
                .allow_drag(false)
                .allow_zoom(false)
                .allow_scroll(false)
                .include_y(0.0)
                .show(ui, |plot| {
                    plot.line(Line::new(name, points).color(to_egui(color)));
                });
        };
    chart(
        ui,
        "rate",
        "Food delivered / min (time in min)",
        palette.food.into(),
        series(|s| s.rate * 60.0),
    );
    chart(
        ui,
        "carrying",
        "Ants carrying food (time in min)",
        palette.accent.into(),
        series(|s| s.carrying as f64),
    );
}

/// Map list, refresh, new empty map, save and revert.
fn map(ui: &mut egui::Ui, data: &HudData, out: &mut HudOutput) {
    let catalog = &data.catalog;
    let selected_label = catalog
        .selected
        .and_then(|i| catalog.entries.get(i))
        .map_or(data.sim.map().name.as_str(), |e| e.label.as_str());
    ui.heading("Map");
    egui::ComboBox::from_id_salt("map")
        .selected_text(selected_label)
        .width(ui.available_width())
        .show_ui(ui, |ui| {
            for (index, entry) in catalog.entries.iter().enumerate() {
                let selected = catalog.selected == Some(index);
                if ui.selectable_label(selected, &entry.label).clicked() && !selected {
                    out.menu
                        .write(MenuRequest::Leave(Leave::Load(entry.source.clone())));
                }
            }
        });
    ui.horizontal(|ui| {
        if ui
            .button(format!("{} Refresh", icons::ARROWS_CLOCKWISE))
            .on_hover_text("Scan the maps folder again")
            .clicked()
        {
            out.maps.write(MapRequest::Refresh);
        }
        if ui
            .button(format!("{} New empty", icons::FILE_PLUS))
            .on_hover_text("A map with only the nest: draw it with the tools")
            .clicked()
        {
            out.menu.write(MenuRequest::Leave(Leave::NewEmpty));
        }
    });
    if ui
        .button(format!("{} Revert map", icons::ARROW_COUNTER_CLOCKWISE))
        .on_hover_text("Drop every edit and restart from the original map")
        .clicked()
    {
        out.commands.write(SimCommand::RevertMap);
    }
    ui.separator();
    ui.heading("Save as");
    let name = &mut out.hud.map_name;
    ui.add(
        egui::TextEdit::singleline(name)
            .hint_text("map name")
            .desired_width(f32::INFINITY),
    );
    let save = egui::Button::new(format!("{} Save", icons::FLOPPY_DISK));
    if ui
        .add_enabled(!name.trim().is_empty(), save)
        .on_hover_text("Save the edited map in the maps folder (never overwrites)")
        .clicked()
    {
        out.maps.write(MapRequest::Save(name.clone()));
    }
}
