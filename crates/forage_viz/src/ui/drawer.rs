//! Drawer on the right: statistics, parameters, map and look.

use bevy::prelude::*;
use bevy_egui::egui;
use egui_phosphor::regular as icons;
use egui_plot::{AxisHints, Line, Plot, PlotPoints};

use super::fields::name_field;
use super::parameters::{self, Row};
use super::style::{panel_frame, strong, to_egui};
use super::{look, DrawerTab, HudData, HudOutput};
use crate::config::{Palette, UiConfig};
use crate::home;
use crate::input::key_name;
use crate::maps_plugin::MapRequest;
use crate::menu::{MenuRequest, Page};
use crate::notify::Notification;
use crate::simulation::SimCommand;
use crate::stats::{ExportStats, Sample, StatsHistory};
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
    match out.hud.tab {
        DrawerTab::Stats => {
            // The numbers are at the right: leave them clear of the scroll bar.
            ui.set_max_width(ui.available_width() - ui.spacing().item_spacing.x);
            statistics(ui, data);
            charts(ui, data, &out.palette.palette, &mut out.export);
        }
        DrawerTab::Parameters => {
            run(ui, data, &mut out.commands);
            ui.separator();
            parameters::show(ui, data, &mut out.commands);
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
            .button(format!("{} Restart", icons::ARROW_COUNTER_CLOCKWISE))
            .on_hover_text(format!(
                "From the start, with the same seed ({})",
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
    let speed = data.time.relative_speed_f64();
    let bounds = data.config.sliders.speed_multiplier;
    let row = Row {
        name: "Speed",
        hint: "Simulated seconds per real second.",
        value: speed,
        range: bounds.range(),
        suffix: "×",
        logarithmic: true,
        whole: false,
        default: None,
    };
    if let Some(speed) = row.show(ui, &data.config) {
        commands.write(SimCommand::SetSpeed(speed));
    }
}

/// Counters of the simulation, by subject.
fn statistics(ui: &mut egui::Ui, data: &HudData) {
    let (sim, config) = (&data.sim, &data.config);
    let stats = sim.stats();
    let rate = data.history.latest().map_or(0.0, |s| s.rate);
    let mut time = vec![("Elapsed", units::clock(sim.time()))];
    if sim.params().climate.day_night {
        time.push(("Hour", units::hour(sim.hour())));
    }
    time.push(("Temperature", format!("{:.1} °C", sim.temperature())));
    time.push(("Seed", sim.seed().to_string()));
    let fed = if sim.params().ants.full_loads > 0.0 {
        format!("{:.0} %", 100.0 * sim.fullness())
    } else {
        "off".into()
    };
    let food = vec![
        ("Delivered", stats.delivered.to_string()),
        ("Left", stats.remaining.to_string()),
        ("Delivery rate", format!("{:.0} / min", rate * 60.0)),
        ("Colony fed", fed),
    ];
    let colony = vec![
        ("Workers", sim.workers().to_string()),
        ("Brood", stats.brood.to_string()),
        ("Born", stats.born.to_string()),
        ("Dead", stats.died.to_string()),
    ];
    let ants = vec![
        ("In the nest", stats.resting.to_string()),
        ("Searching", stats.searching.to_string()),
        ("Carrying food", stats.carrying.to_string()),
        ("Back empty", stats.homing.to_string()),
    ];
    // Two subjects side by side, so that the charts show without scrolling.
    for pair in [
        [("Time", time), ("Food", food)],
        [("Colony", colony), ("Ants", ants)],
    ] {
        let spacing = ui.spacing().item_spacing.x;
        // The gap between columns is wider than the one between a name and its value.
        let gap = 2.0 * spacing;
        ui.spacing_mut().item_spacing.x = gap;
        ui.columns_const(|columns: &mut [egui::Ui; 2]| {
            for (ui, (subject, rows)) in columns.iter_mut().zip(pair) {
                ui.spacing_mut().item_spacing.x = spacing;
                ui.heading(subject);
                for (name, value) in rows {
                    ui.horizontal(|ui| {
                        ui.label(name);
                        let right = egui::Layout::right_to_left(egui::Align::Center);
                        ui.with_layout(right, |ui| {
                            ui.label(strong(value, &config.style));
                        });
                    });
                }
            }
        });
        ui.spacing_mut().item_spacing.x = spacing;
    }
}

/// Distance between grid lines from which their labels appear, and are fully visible.
const LABELS: egui::Rangef = egui::Rangef {
    min: 14.0,
    max: 28.0,
};

/// A line of a chart.
type Curve = (&'static str, Color, fn(&Sample) -> f64);

/// Food, ants and colony over the whole run, and a button to save them.
fn charts(
    ui: &mut egui::Ui,
    data: &HudData,
    palette: &Palette,
    export: &mut MessageWriter<ExportStats>,
) {
    let (food, accent, ants) = (palette.food, palette.accent, palette.ants);
    let config = &data.config;
    ui.heading("Over time");
    chart(
        ui,
        config,
        &data.history,
        "Food per minute",
        true,
        &[("Delivered", food.into(), |s| s.rate * 60.0)],
    );
    chart(
        ui,
        config,
        &data.history,
        "Ants",
        true,
        &[
            ("Outside", ants.into(), |s| s.outside as f64),
            ("Carrying food", accent.into(), |s| s.carrying as f64),
        ],
    );
    chart(
        ui,
        config,
        &data.history,
        "Workers",
        false,
        &[("Workers", ants.into(), |s| s.workers as f64)],
    );
    if data.sim.params().ants.full_loads > 0.0 {
        chart(
            ui,
            config,
            &data.history,
            "Colony fed, in %",
            true,
            &[("Fed", food.into(), |s| 100.0 * f64::from(s.fullness))],
        );
    }
    if ui
        .button(format!("{} Export as CSV", icons::DOWNLOAD_SIMPLE))
        .on_hover_text("Save these values in a file for a spreadsheet")
        .clicked()
    {
        export.write(ExportStats);
    }
}

/// One chart; its scale starts at 0 with `from_zero`.
fn chart(
    ui: &mut egui::Ui,
    config: &UiConfig,
    history: &StatsHistory,
    title: &str,
    from_zero: bool,
    curves: &[Curve],
) {
    // Hours for long runs.
    let last = history.latest().map_or(0.0, |s| s.time);
    let (unit, seconds) = if last > 3.0 * 3600.0 {
        ("h", 3600.0)
    } else {
        ("min", 60.0)
    };
    ui.horizontal_wrapped(|ui| {
        ui.label(title);
        if curves.len() > 1 {
            for (name, color, _) in curves {
                let size = egui::Vec2::splat(ui.spacing().item_spacing.x);
                let (mark, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                ui.painter()
                    .circle_filled(mark.center(), size.x / 2.0, to_egui(*color));
                ui.small(*name);
            }
        }
    });
    let plot = Plot::new(title)
        .height(config.chart_height)
        .allow_drag(false)
        .allow_zoom(false)
        .allow_scroll(false)
        .custom_x_axes(vec![AxisHints::new_x()
            .label_spacing(LABELS)
            .formatter(move |mark, _| format!("{} {unit}", mark.value))])
        .custom_y_axes(vec![AxisHints::new_y()
            .label_spacing(LABELS)
            .min_thickness(config.chart_axis_width)]);
    let plot = if from_zero { plot.include_y(0.0) } else { plot };
    plot.show(ui, |plot| {
        for (name, color, value) in curves {
            let points: PlotPoints = history
                .samples()
                .map(|s| [s.time / seconds, value(s)])
                .collect();
            plot.line(Line::new(*name, points).color(to_egui(*color)));
        }
    });
}

/// The current map: choosing another one, reverting and saving.
fn map(ui: &mut egui::Ui, data: &HudData, out: &mut HudOutput) {
    let catalog = &data.catalog;
    let name = catalog
        .selected
        .and_then(|i| catalog.entries.get(i))
        .map_or(data.sim.map().name.as_str(), |e| e.label.as_str());
    let edited = data.sim.has_unsaved_edits();
    ui.heading(name);
    ui.label(if edited {
        "Edited, not saved yet."
    } else {
        "Draw on it with the tools below the map."
    });
    ui.horizontal(|ui| {
        if ui
            .button(format!("{} All maps", icons::MAP_TRIFOLD))
            .on_hover_text("Choose another map, or start from an empty one")
            .clicked()
        {
            out.menu.write(MenuRequest::Show(Page::Maps));
        }
        let revert = format!("{} Revert map", icons::ARROW_COUNTER_CLOCKWISE);
        if ui
            .add_enabled(edited, egui::Button::new(revert))
            .on_hover_text("Drop the edits made since the map was loaded or saved, and restart")
            .on_disabled_hover_text("No edit to drop")
            .clicked()
        {
            out.commands.write(SimCommand::RevertMap);
        }
    });
    ui.separator();
    ui.heading("Save as");
    let name = &mut out.hud.map_name;
    let entered = name_field(ui, name, "Map name", false);
    ui.horizontal(|ui| {
        let save = egui::Button::new(format!("{} Save", icons::FLOPPY_DISK));
        let clicked = ui
            .add_enabled(!name.trim().is_empty(), save)
            .on_hover_text("Save the edited map in the maps folder (never overwrites)")
            .on_disabled_hover_text("Give the map a name to save it")
            .clicked();
        if clicked || entered {
            out.maps.write(MapRequest::Save(name.clone()));
        }
        if ui
            .button(format!("{} Files", icons::FOLDER_OPEN))
            .on_hover_text("Open the folder with your maps, pictures and exports")
            .clicked()
        {
            if let Err(error) = home::show() {
                out.notifications.write(Notification::error(error));
            }
        }
    });
}
