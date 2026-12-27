//! Card of the ant being followed.

use bevy::prelude::*;
use bevy_egui::egui;
use egui_phosphor::regular as icons;

use forage_core::AntState;

use super::style::{icon, panel_frame, strong};
use super::{HudData, HudOutput};
use crate::follow::activity;
use crate::units;

/// Draws the card under the bar that ends at `top`, if an ant is followed.
pub fn show(
    ctx: &egui::Context,
    top: f32,
    magnifier: egui::TextureId,
    data: &HudData,
    out: &mut HudOutput,
) {
    let Some(ant) = out.followed.find(&data.sim) else {
        return;
    };
    let config = &data.config;
    let margin = config.hud_margin;
    let home = ant.position.distance(data.sim.world().nest.position);
    let mut rows = vec![
        ("Now", activity(ant).to_owned()),
        ("From the nest", units::length(home.round())),
    ];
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
    let trail = if ant.ignores_trail {
        "Ignores them"
    } else {
        "Follows them"
    };
    rows.push(("Trails", trail.to_owned()));
    let (mut close, mut center) = (false, false);
    egui::Area::new("ant_card".into())
        .fixed_pos(egui::pos2(margin, top + margin))
        .show(ctx, |ui| {
            panel_frame(ctx, &config.style).show(ui, |ui| {
                let size = egui::Vec2::from(data.follow.magnifier_size);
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
                ui.add(
                    egui::Image::new((magnifier, size)).corner_radius(config.style.corner_radius),
                );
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
}
