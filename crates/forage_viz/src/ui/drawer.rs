//! Drawer on the right: statistics, parameters, map and look.

use bevy::prelude::*;
use bevy_egui::egui;
use egui_phosphor::regular as icons;
use egui_plot::{Line, Plot, PlotPoints};

use super::parameters::{self, Row};
use super::style::{panel_frame, strong, to_egui};
use super::{look, DrawerTab, HudData, HudOutput};
use crate::config::{Palette, UiConfig};
use crate::input::key_name;
use crate::maps_plugin::MapRequest;
use crate::menu::{Leave, MenuRequest};
use crate::simulation::SimCommand;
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
    match out.hud.tab {
        DrawerTab::Stats => {
            statistics(ui, data);
            charts(ui, &data.history, &data.config, &out.palette.palette);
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
    for (subject, rows) in [
        ("Time", time),
        ("Food", food),
        ("Colony", colony),
        ("Ants", ants),
    ] {
        ui.heading(subject);
        egui::Grid::new(subject)
            .num_columns(2)
            .min_col_width(config.name_width)
            .show(ui, |ui| {
                for (name, value) in rows {
                    ui.label(name);
                    ui.label(strong(value, &config.style));
                    ui.end_row();
                }
            });
    }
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
            let peak = points.points().iter().map(|p| p.y).fold(0.0, f64::max);
            ui.small(format!("{name}, peak {peak:.0}"));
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
        "Food delivered per minute (time in min)",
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
