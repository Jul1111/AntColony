//! One line, under the top bar, that tells what the colony is doing.

use bevy_egui::egui;
use forage_core::Stats;

use super::style::panel_frame;
use super::{HudData, HudOutput};

/// What the colony is doing: `workers` alive, `fullness` of their stomachs, 0 to 1.
pub fn story(stats: &Stats, workers: usize, fullness: f32, well_fed: f32) -> &'static str {
    if workers == 0 {
        return "The colony has died out.";
    }
    match (stats.delivered, stats.carrying) {
        (0, 0) if stats.remaining == 0 => "There is no food on this map: add some with a tool.",
        (0, 0) => "Scouts are looking for food. They find it by chance.",
        (0, _) => "Food found! The ant drinks, then goes home and marks a trail.",
        (_, 0) if stats.remaining == 0 => "All the food is gone: the trail evaporates.",
        (_, 0) => "No ant is bringing food home: the trail evaporates.",
        _ if fullness >= well_fed => "The colony is well fed: fewer ants go out.",
        _ => "Ants follow the trail, and those that bring food make it stronger.",
    }
}

/// Draws the line under the bar that ends at `top`, unless the card of an ant tells more
/// or `card` would cover it.
pub fn show(
    ctx: &egui::Context,
    top: f32,
    card: Option<egui::Rect>,
    data: &HudData,
    out: &HudOutput,
) {
    if !out.hud.story || out.followed.find(&data.sim).is_some() {
        return;
    }
    let (sim, config) = (&data.sim, &data.config);
    let fullness = if sim.params().ants.full_loads > 0.0 {
        sim.fullness()
    } else {
        0.0
    };
    let text = story(&sim.stats(), sim.workers(), fullness, config.well_fed);
    // In the middle of the part of the window that the drawer leaves free.
    let shift = -out.view.covered.x / 2.0;
    let style = ctx.global_style();
    let font = egui::TextStyle::Body.resolve(&style);
    let size = ctx.fonts_mut(|f| {
        f.layout_no_wrap(text.into(), font, egui::Color32::WHITE)
            .size()
    });
    let width = size.x + panel_frame(ctx, &config.style).total_margin().sum().x;
    let left = ctx.viewport_rect().center().x + shift - width / 2.0;
    if card.is_some_and(|card| left < card.right() + config.hud_margin) {
        return;
    }
    egui::Area::new("story".into())
        .anchor(
            egui::Align2::CENTER_TOP,
            egui::vec2(shift, top + config.hud_margin),
        )
        .interactable(false)
        .show(ctx, |ui| {
            panel_frame(ctx, &config.style).show(ui, |ui| {
                ui.add(egui::Label::new(text).extend());
            });
        });
}
