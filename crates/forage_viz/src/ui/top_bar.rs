//! Top bar: play / pause, step, speeds, live counters and the drawer button.

use bevy::prelude::*;
use bevy_egui::egui;
use egui_phosphor::regular as icons;

use super::style::{icon, panel_frame, strong};
use super::{DrawerTab, HudData, HudOutput};
use crate::capture::CaptureRequest;
use crate::config::UiStyle;
use crate::input::key_name;
use crate::menu::MenuRequest;
use crate::simulation::SimCommand;
use crate::units::{clock, hour};

/// Draws the bar; returns the vertical position of its bottom edge.
pub fn show(ctx: &egui::Context, data: &HudData, out: &mut HudOutput) -> f32 {
    let margin = data.config.hud_margin;
    // Counter names are dropped when the window is too narrow for the whole bar.
    let full_width_id = egui::Id::new("top_bar_full_width");
    let full_width = ctx.data(|d| d.get_temp::<f32>(full_width_id));
    let compact = full_width.is_some_and(|width| width > ctx.viewport_rect().width());
    let bar = egui::Area::new("top_bar".into())
        .anchor(egui::Align2::LEFT_TOP, egui::vec2(margin, margin))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                controls(ui, data, out);
                speeds(ui, data, out);
                let stats = data.sim.stats();
                let ants = format!("{} / {}", stats.outside(), stats.outside() + stats.resting);
                chip(
                    ui,
                    data,
                    icons::HEXAGON,
                    "Food delivered",
                    (!compact).then_some("Food"),
                    stats.delivered.to_string(),
                );
                chip(
                    ui,
                    data,
                    icons::BUG,
                    "Ants out of the nest, out of the whole colony",
                    (!compact).then_some("Ants"),
                    ants,
                );
                chip(
                    ui,
                    data,
                    icons::CLOCK,
                    "Simulated time",
                    (!compact).then_some("Time"),
                    clock(data.sim.time()),
                );
                chip(
                    ui,
                    data,
                    icons::THERMOMETER,
                    &temperature_hint(data),
                    None,
                    format!("{:.0} °C", data.sim.temperature()),
                );
            });
        });
    let buttons = egui::Area::new("drawer_button".into())
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-margin, margin))
        .show(ctx, |ui| {
            panel_frame(ctx, &data.config.style).show(ui, |ui| {
                ui.horizontal(|ui| {
                    let menu = icon(icons::LIST, &data.config.style);
                    if ui
                        .selectable_label(false, menu)
                        .on_hover_text(format!("Menu ({})", key_name(data.keys.menu)))
                        .clicked()
                    {
                        out.menu.write(MenuRequest::Open);
                    }
                    if let Some(pair) = data.library.pair(&out.palette.palette) {
                        let glyph = if ui.visuals().dark_mode {
                            icons::SUN
                        } else {
                            icons::MOON
                        };
                        if ui
                            .selectable_label(false, icon(glyph, &data.config.style))
                            .on_hover_text(format!("Switch to {}", pair.name))
                            .clicked()
                        {
                            out.palette.palette = pair.clone();
                        }
                    }
                    if ui
                        .selectable_label(false, icon(icons::CAMERA, &data.config.style))
                        .on_hover_text(format!(
                            "Save a picture without the interface ({})",
                            key_name(data.keys.screenshot)
                        ))
                        .clicked()
                    {
                        out.capture.write(CaptureRequest);
                    }
                    let key = key_name(data.keys.drawer);
                    let stats = out.hud.tab == DrawerTab::Stats;
                    for (glyph, name, tab, mine) in [
                        (icons::CHART_LINE, "Statistics", DrawerTab::Stats, stats),
                        (icons::GEAR, "Settings", DrawerTab::Parameters, !stats),
                    ] {
                        let shown = out.hud.drawer_open && mine;
                        if ui
                            .selectable_label(shown, icon(glyph, &data.config.style))
                            .on_hover_text(format!("{name} ({key} opens and closes the panel)"))
                            .clicked()
                        {
                            out.hud.drawer_open = !shown;
                            if !mine {
                                out.hud.tab = tab;
                            }
                        }
                    }
                });
            });
        });
    if !compact {
        let width = bar.response.rect.width() + buttons.response.rect.width() + 3.0 * margin;
        ctx.data_mut(|d| d.insert_temp(full_width_id, width));
    }
    bar.response.rect.bottom()
}

/// Explains the temperature, with the hour when it changes with it.
fn temperature_hint(data: &HudData) -> String {
    if data.sim.params().climate.day_night {
        format!("Temperature at {}", hour(data.sim.hour()))
    } else {
        "Temperature".into()
    }
}

fn controls(ui: &mut egui::Ui, data: &HudData, out: &mut HudOutput) {
    let (style, keys) = (&data.config.style, &data.keys);
    let paused = data.time.is_paused();
    panel_frame(ui.ctx(), style).show(ui, |ui| {
        let (glyph, action) = if paused {
            (icons::PLAY, "Play")
        } else {
            (icons::PAUSE, "Pause")
        };
        if ui
            .selectable_label(paused, icon(glyph, style))
            .on_hover_text(format!("{action} ({})", key_name(keys.pause)))
            .clicked()
        {
            out.commands.write(SimCommand::TogglePause);
        }
        let step = egui::Button::selectable(false, icon(icons::SKIP_FORWARD, style));
        let hint = format!("Advance one step while paused ({})", key_name(keys.step));
        if ui
            .add_enabled(paused, step)
            .on_hover_text(&hint)
            .on_disabled_hover_text(&hint)
            .clicked()
        {
            out.commands.write(SimCommand::Step);
        }
    });
}

fn speeds(ui: &mut egui::Ui, data: &HudData, out: &mut HudOutput) {
    let style = &data.config.style;
    let current = data.time.relative_speed_f64();
    panel_frame(ui.ctx(), style).show(ui, |ui| {
        // As tall as the icon groups, so the bar stays aligned.
        ui.set_min_height(icon_row_height(ui, style.icon_size));
        for &speed in &data.config.speed_presets {
            let selected = (speed - current).abs() < 1e-6;
            if ui
                .selectable_label(selected, format!("×{speed}"))
                .on_hover_text("Simulation speed")
                .clicked()
            {
                out.commands.write(SimCommand::SetSpeed(speed));
            }
        }
    });
}

/// Height of a button holding an icon.
fn icon_row_height(ui: &egui::Ui, icon_size: f32) -> f32 {
    let font = egui::FontId::proportional(icon_size);
    ui.fonts_mut(|fonts| fonts.row_height(&font)) + 2.0 * ui.spacing().button_padding.y
}

/// A counter: icon, name if there is room, and value.
fn chip(
    ui: &mut egui::Ui,
    data: &HudData,
    glyph: &str,
    hint: &str,
    name: Option<&str>,
    value: String,
) {
    let style = &data.config.style;
    let accent = ui.visuals().hyperlink_color;
    panel_frame(ui.ctx(), style)
        .show(ui, |ui| {
            ui.set_min_height(icon_row_height(ui, style.icon_size));
            ui.label(icon(glyph, style).color(accent));
            if let Some(name) = name {
                ui.label(name);
            }
            steady_value(ui, &value, style);
        })
        .response
        .on_hover_text(hint);
}

/// A number whose width depends only on its number of digits: the digits of the font
/// have different widths, and the bar would otherwise jitter as they change.
fn steady_value(ui: &mut egui::Ui, value: &str, style: &UiStyle) {
    let color = ui.visuals().text_color();
    let layout = |text: String| {
        egui::WidgetText::from(strong(text, style)).into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            egui::TextStyle::Body,
        )
    };
    let zeros = value
        .chars()
        .map(|c| if c.is_ascii_digit() { '0' } else { c })
        .collect();
    let reserved = layout(zeros).size();
    let galley = layout(value.to_owned());
    let (rect, _) = ui.allocate_exact_size(reserved.max(galley.size()), egui::Sense::hover());
    let position = egui::pos2(rect.right() - galley.size().x, rect.top());
    ui.painter().galley(position, galley, color);
}
