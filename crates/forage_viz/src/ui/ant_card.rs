//! Card of the ant being followed.

use bevy::prelude::*;
use bevy_egui::egui;
use egui_phosphor::regular as icons;

use forage_core::AntState;

use super::senses::{self, Senses};
use super::style::{icon, panel_frame, strong, to_egui};
use super::{HudData, HudOutput};
use crate::config::HexColor;
use crate::follow::activity;
use crate::units;

/// Steps per second of the drawn ant.
const STRIDES: f64 = 2.0;

/// Draws the card under the bar that ends at `top`, if an ant is followed;
/// returns the area it covers.
pub fn show(
    ctx: &egui::Context,
    top: f32,
    data: &HudData,
    out: &mut HudOutput,
) -> Option<egui::Rect> {
    let ant = out.followed.find(&data.sim)?;
    let config = &data.config;
    let margin = config.hud_margin;
    let senses = Senses::of(ant, &data.sim);
    let smells = if ant.ignores_trail && !ant.is_inbound() {
        "Ignores trails this time"
    } else {
        // The least that ants perceive, on the scale of the senses.
        let marks = &data.sim.params().pheromones;
        senses.trail(marks.threshold / (marks.threshold + marks.crowding))
    };
    let mut rows = vec![("Now", activity(ant).to_owned())];
    if ant.state != AntState::Resting {
        rows.push(("Smells", smells.to_owned()));
    }
    if let Some((_, distance)) = senses.nest {
        rows.push((
            "Believes nest",
            format!("{} away", units::length(distance.round())),
        ));
        rows.push(("Mistaken by", units::length(senses.error.round())));
    }
    let since = match ant.state {
        AntState::Resting => None,
        AntState::Carrying => Some("Left the food"),
        AntState::Searching => Some("Left the nest"),
        AntState::Homing => Some("Gave up"),
    };
    if let Some(since) = since.filter(|_| ant.elapsed > 0.0) {
        rows.push((since, format!("{} ago", units::clock(ant.elapsed.into()))));
    }
    if let Some(food) = ant.food {
        rows.push(("Its food", format!("{} mol/L", food.sugar)));
    }
    let (mut close, mut center) = (false, false);
    let card = egui::Area::new("ant_card".into())
        .fixed_pos(egui::pos2(margin, top + margin))
        .show(ctx, |ui| {
            panel_frame(ctx, &config.style).show(ui, |ui| {
                let size = egui::Vec2::from(data.follow.senses_size);
                ui.set_width(size.x);
                ui.horizontal(|ui| {
                    ui.label(strong(format!("Ant {}", ant.id + 1), &config.style));
                    let right = egui::Layout::right_to_left(egui::Align::Center);
                    ui.with_layout(right, |ui| {
                        let button =
                            |glyph| egui::Button::selectable(false, icon(glyph, &config.style));
                        close = ui
                            .add(button(icons::X))
                            .on_hover_text("Stop following")
                            .clicked();
                        center = ui
                            .add_enabled(!out.followed.in_view, button(icons::CROSSHAIR))
                            .on_hover_text("Keep it in view")
                            .clicked();
                    });
                });
                let palette = &out.palette.palette;
                let color = |color: HexColor| to_egui(color.into());
                let colors = senses::Colors {
                    body: color(palette.ants),
                    trail: color(palette.accent),
                    food: color(palette.food),
                    faint: ui.visuals().widgets.noninteractive.bg_stroke.color,
                };
                // Its legs move when it does.
                let still =
                    data.time.is_paused() || ant.is_drinking() || ant.state == AntState::Resting;
                let time = if still { 0.0 } else { ui.input(|i| i.time) };
                let stride = (time * STRIDES * std::f64::consts::TAU) as f32;
                senses::draw(ui, size, &senses, stride, &colors);
                egui::Grid::new("ant").num_columns(2).show(ui, |ui| {
                    for (name, value) in rows {
                        ui.label(name);
                        ui.label(strong(value, &config.style));
                        ui.end_row();
                    }
                });
            });
        });
    if center {
        out.followed.in_view = true;
    }
    if close {
        out.followed.let_go();
    }
    Some(card.response.rect)
}
