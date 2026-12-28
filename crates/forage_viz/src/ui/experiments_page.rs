//! Page of the published experiments that can be replayed.

use bevy_egui::egui;

use super::style::strong;
use super::{HudData, HudOutput};
use crate::menu::{Leave, MenuRequest};

/// Draws the page. A click on an experiment replays it.
pub fn show(ui: &mut egui::Ui, data: &HudData, out: &mut HudOutput) {
    out.previews.update(ui, data, &out.palette);
    let config = &data.config;
    let around = 2.0 * (config.hud_margin + config.style.item_spacing);
    let room = ui.ctx().viewport_rect().width() - around;
    ui.set_width(config.menu.maps_width.min(room));
    ui.label(
        "Laboratory experiments on real ants. Replay one, and compare your colony with the \
         published result.",
    );
    ui.add_space(config.style.item_spacing);
    let picture_size = egui::Vec2::from(config.menu.experiment_picture);
    for (index, experiment) in data.experiments.0.iter().enumerate() {
        let picture = out.previews.experiment(index);
        let row = ui.scope_builder(
            egui::UiBuilder::new()
                .id_salt(index)
                .sense(egui::Sense::click()),
            |ui| {
                let hovered = ui.response().hovered();
                let fill = if hovered {
                    ui.visuals().widgets.hovered.weak_bg_fill
                } else {
                    egui::Color32::TRANSPARENT
                };
                egui::Frame::NONE
                    .fill(fill)
                    .inner_margin(config.style.item_spacing)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (area, _) =
                                ui.allocate_exact_size(picture_size, egui::Sense::hover());
                            if let Some(texture) = picture {
                                let pixels = texture.size_vec2();
                                let fitted = pixels * (area.size() / pixels).min_elem();
                                let place = egui::Rect::from_center_size(area.center(), fitted);
                                egui::Image::new(texture).paint_at(ui, place);
                            }
                            ui.vertical(|ui| {
                                // A click on a text is a click on the row.
                                ui.style_mut().interaction.selectable_labels = false;
                                ui.label(strong(&experiment.name, &config.style));
                                for check in &experiment.checks {
                                    ui.label(&check.published);
                                }
                                ui.small(format!(
                                    "{} ants, {} simulated minutes",
                                    experiment.ants, experiment.minutes
                                ));
                            });
                        });
                    });
            },
        );
        if row.response.clicked() {
            let leave = Leave::Replay(experiment.name.clone());
            out.menu.write(MenuRequest::Leave(leave));
        }
    }
}
