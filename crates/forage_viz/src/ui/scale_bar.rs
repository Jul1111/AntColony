//! Scale bar in the bottom-left corner.

use bevy_egui::egui;

use super::style::panel_frame;
use super::HudData;
use crate::units;

/// Draws the bar with its lower end at `bottom`, for a view showing
/// `mm_per_pixel` millimetres per pixel; returns its top.
pub fn show(ctx: &egui::Context, bottom: f32, mm_per_pixel: f32, data: &HudData) -> f32 {
    let config = &data.config;
    let longest = config.scale_bar_width * mm_per_pixel;
    if !(longest.is_finite() && longest > 0.0) {
        return bottom;
    }
    let millimetres = units::scale_length(longest);
    let width = millimetres / mm_per_pixel;
    let tick = config.style.item_spacing;
    egui::Area::new("scale_bar".into())
        .pivot(egui::Align2::LEFT_BOTTOM)
        .fixed_pos(egui::pos2(config.hud_margin, bottom))
        .interactable(false)
        .show(ctx, |ui| {
            // Readable over any ground, day and night.
            panel_frame(ctx, &config.style).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.small(units::length(millimetres));
                let size = egui::vec2(width, tick);
                let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                let stroke = egui::Stroke::new(1.5, ui.visuals().text_color());
                let ends = [
                    rect.left_top(),
                    rect.left_bottom(),
                    rect.right_bottom(),
                    rect.right_top(),
                ];
                ui.painter().add(egui::Shape::line(ends.to_vec(), stroke));
            });
        })
        .response
        .rect
        .top()
}
