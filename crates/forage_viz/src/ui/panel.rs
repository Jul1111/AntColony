//! Sections of the control panel. Each one reads resources and sends
//! [`SimCommand`]s; none of them changes the simulation directly.

use bevy::prelude::*;
use bevy_egui::egui;
use egui_plot::{Line, Plot, PlotPoints};
use forage_core::ForageParams;

use super::style::to_egui;
use crate::config::{Bounds, EditTool, KeysConfig, Palette, Sliders, Theme, UiConfig};
use crate::editor::EditorState;
use crate::maps_plugin::{MapCatalog, MapRequest, MapStatus};
use crate::scene::{ActivePalette, PheromoneLayers};
use crate::simulation::{Sim, SimCommand};
use crate::stats::StatsHistory;

/// Play / pause, step, reset, new seed, speed.
pub fn controls(
    ui: &mut egui::Ui,
    time: &Time<Virtual>,
    sliders: &Sliders,
    keys: &KeysConfig,
    commands: &mut MessageWriter<SimCommand>,
) {
    let paused = time.is_paused();
    ui.horizontal(|ui| {
        let label = if paused { "▶ Play" } else { "⏸ Pause" };
        if ui
            .button(label)
            .on_hover_text(format!("{:?}", keys.pause))
            .clicked()
        {
            commands.write(SimCommand::TogglePause);
        }
        if ui
            .add_enabled(paused, egui::Button::new("Step"))
            .on_hover_text(format!("{:?} (while paused)", keys.step))
            .clicked()
        {
            commands.write(SimCommand::Step);
        }
        if ui
            .button("Reset")
            .on_hover_text(format!("{:?}: restart with the same seed", keys.reset))
            .clicked()
        {
            commands.write(SimCommand::Reset);
        }
        if ui
            .button("New seed")
            .on_hover_text("Restart with a new random seed")
            .clicked()
        {
            commands.write(SimCommand::NewSeed);
        }
    });
    let mut speed = time.relative_speed_f64();
    let slider = egui::Slider::new(&mut speed, sliders.speed_multiplier.range())
        .logarithmic(true)
        .text("speed ×");
    if ui.add(slider).changed() {
        commands.write(SimCommand::SetSpeed(speed));
    }
}

/// Which pheromone fields are drawn.
pub fn layers(ui: &mut egui::Ui, layers: &mut PheromoneLayers) {
    ui.horizontal(|ui| {
        ui.label("Show");
        ui.checkbox(&mut layers.home, "home trail");
        ui.checkbox(&mut layers.food, "food trail");
    });
}

/// Scene palette, background grey and glow. Only writes `active` when a value
/// changes, so the scene redraws its textures only then.
pub fn look(ui: &mut egui::Ui, theme: &Theme, active: &mut ResMut<ActivePalette>) {
    let mut next = (**active).clone();
    egui::ComboBox::from_label("palette")
        .selected_text(&next.palette.name)
        .show_ui(ui, |ui| {
            for palette in &theme.palettes {
                let selected = palette.name == next.palette.name;
                if ui.selectable_label(selected, &palette.name).clicked() {
                    next.palette = palette.clone();
                }
            }
        });
    // Bounds are the ones `[theme]` validates: grey 0..=100, glow 0..=1.
    ui.add(egui::Slider::new(&mut next.grey, 0.0..=100.0).text("background grey"));
    ui.add(egui::Slider::new(&mut next.glow, 0.0..=1.0).text("glow"));
    ui.checkbox(&mut next.effects, "Effects (bloom, vignette)");
    if next != **active {
        **active = next;
    }
}

/// One slider per behaviour parameter; `defaults` restores the configuration.
pub fn parameters(
    ui: &mut egui::Ui,
    sim: &Sim,
    defaults: &ForageParams,
    sliders: &Sliders,
    commands: &mut MessageWriter<SimCommand>,
) {
    let mut params = sim.params().clone();
    let mut changed = false;
    ui.label(egui::RichText::new("Ants").strong());
    let ants = &mut params.ants;
    changed |= ui
        .add(egui::Slider::new(&mut ants.count, sliders.count.range()).text("count"))
        .changed();
    changed |= slider(
        ui,
        &mut ants.spawn_per_second,
        sliders.spawn_per_second,
        "spawn / s",
    );
    changed |= slider(ui, &mut ants.speed, sliders.speed, "speed");
    changed |= slider(
        ui,
        &mut ants.turn_rate_deg,
        sliders.turn_rate_deg,
        "turn rate °/s",
    );
    changed |= slider(ui, &mut ants.wander_deg, sliders.wander_deg, "wander °/s");
    changed |= slider(
        ui,
        &mut ants.sensor_angle_deg,
        sliders.sensor_angle_deg,
        "sensor angle °",
    );
    changed |= slider(
        ui,
        &mut ants.sensor_distance,
        sliders.sensor_distance,
        "sensor distance",
    );
    changed |= slider(
        ui,
        &mut ants.bounce_spread_deg,
        sliders.bounce_spread_deg,
        "bounce spread °",
    );
    changed |= slider(
        ui,
        &mut ants.give_up_time,
        sliders.give_up_time,
        "give up after s",
    );
    ui.label(egui::RichText::new("Pheromones").strong());
    let pheromones = &mut params.pheromones;
    changed |= slider(ui, &mut pheromones.deposit, sliders.deposit, "deposit");
    changed |= slider(
        ui,
        &mut pheromones.decay_time,
        sliders.decay_time,
        "decay time s",
    );
    changed |= slider(
        ui,
        &mut pheromones.evaporation,
        sliders.evaporation,
        "evaporation / s",
    );
    changed |= slider(
        ui,
        &mut pheromones.diffusion,
        sliders.diffusion,
        "diffusion / s",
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

/// A labelled slider; true when the value changed.
fn slider(ui: &mut egui::Ui, value: &mut f32, bounds: Bounds<f32>, text: &str) -> bool {
    ui.add(egui::Slider::new(value, bounds.range()).text(text))
        .changed()
}

/// Counters of the simulation.
pub fn statistics(ui: &mut egui::Ui, sim: &Sim, history: &StatsHistory) {
    let stats = sim.stats();
    let rate = history.latest().map_or(0.0, |s| s.rate);
    egui::Grid::new("stats").num_columns(2).show(ui, |ui| {
        let mut row = |name: &str, value: String| {
            ui.label(name);
            ui.label(value);
            ui.end_row();
        };
        row("Time", format!("{:.0} s", sim.time()));
        row("Seed", sim.seed().to_string());
        row("Food delivered", stats.delivered.to_string());
        row("Food left", stats.remaining.to_string());
        row("Delivery rate", format!("{rate:.1} / s"));
        row("Ants searching", stats.searching.to_string());
        row("Ants carrying", stats.carrying.to_string());
        row("Ants homing", stats.homing.to_string());
    });
}

/// Delivery rate and carrying ants over time.
pub fn charts(ui: &mut egui::Ui, history: &StatsHistory, config: &UiConfig, palette: &Palette) {
    let series = |value: fn(&crate::stats::Sample) -> f64| -> PlotPoints<'static> {
        history.samples().map(|s| [s.time, value(s)]).collect()
    };
    let chart =
        |ui: &mut egui::Ui, id: &str, name: &str, color: Color, points: PlotPoints<'static>| {
            ui.label(name);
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
        "Food delivered / s",
        palette.food.into(),
        series(|s| s.rate),
    );
    chart(
        ui,
        "carrying",
        "Ants carrying food",
        palette.home.into(),
        series(|s| s.carrying as f64),
    );
}

/// Editing tool, its settings, and reverting the map.
pub fn editor(
    ui: &mut egui::Ui,
    state: &mut EditorState,
    sliders: &Sliders,
    commands: &mut MessageWriter<SimCommand>,
) {
    ui.horizontal_wrapped(|ui| {
        for (tool, name) in [
            (EditTool::Walls, "Walls"),
            (EditTool::Food, "Food"),
            (EditTool::Nest, "Nest"),
            (EditTool::Pheromones, "Pheromones"),
        ] {
            ui.selectable_value(&mut state.tool, tool, name);
        }
    });
    let hint = match state.tool {
        EditTool::Walls => "Left: paint walls · Right: erase",
        EditTool::Food => "Left: add food · Right: remove a source",
        EditTool::Nest => "Left: move the nest",
        EditTool::Pheromones => "Click and drag: erase pheromones",
    };
    ui.label(egui::RichText::new(hint).weak());
    match state.tool {
        EditTool::Walls | EditTool::Pheromones => {
            slider(
                ui,
                &mut state.brush_radius,
                sliders.brush_radius,
                "brush radius",
            );
        }
        EditTool::Food => {
            slider(
                ui,
                &mut state.food_radius,
                sliders.food_radius,
                "food radius",
            );
            ui.add(
                egui::Slider::new(&mut state.food_amount, sliders.food_amount.range())
                    .logarithmic(true)
                    .text("food amount"),
            );
        }
        EditTool::Nest => {}
    }
    if ui
        .button("Revert map")
        .on_hover_text("Drop every edit and restart from the original map")
        .clicked()
    {
        commands.write(SimCommand::RevertMap);
    }
}

/// Map list, refresh, new empty map, save, and the outcome of the last action.
pub fn maps(
    ui: &mut egui::Ui,
    catalog: &MapCatalog,
    status: &MapStatus,
    save_name: &mut String,
    current: &str,
    theme: &Theme,
    requests: &mut MessageWriter<MapRequest>,
) {
    let selected_label = catalog
        .selected
        .and_then(|i| catalog.entries.get(i))
        .map_or(current, |e| e.label.as_str());
    egui::ComboBox::from_id_salt("map")
        .selected_text(selected_label)
        .width(ui.available_width())
        .show_ui(ui, |ui| {
            for (index, entry) in catalog.entries.iter().enumerate() {
                let selected = catalog.selected == Some(index);
                if ui.selectable_label(selected, &entry.label).clicked() && !selected {
                    requests.write(MapRequest::Load(index));
                }
            }
        });
    ui.horizontal(|ui| {
        if ui
            .button("Refresh")
            .on_hover_text("Scan the maps folder again")
            .clicked()
        {
            requests.write(MapRequest::Refresh);
        }
        if ui
            .button("New empty")
            .on_hover_text("A map with only the nest: draw it with the editor")
            .clicked()
        {
            requests.write(MapRequest::NewEmpty);
        }
    });
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(save_name)
                .hint_text("map name")
                .desired_width(ui.available_width() - 70.0),
        );
        if ui
            .add_enabled(!save_name.trim().is_empty(), egui::Button::new("Save as"))
            .on_hover_text("Save the edited map in the maps folder (never overwrites)")
            .clicked()
        {
            requests.write(MapRequest::Save(save_name.clone()));
        }
    });
    if let Some(message) = &status.message {
        let color = if status.is_error {
            to_egui(theme.error.into())
        } else {
            to_egui(theme.text.into())
        };
        ui.label(egui::RichText::new(message).color(color));
    }
}
