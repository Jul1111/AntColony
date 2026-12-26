//! Floating tool bar at the bottom: editing tools and the settings of the selected one.

use bevy::prelude::*;
use bevy_egui::egui;
use egui_phosphor::regular as icons;

use super::style::{icon, panel_frame};
use super::{HudData, HudOutput};
use crate::config::EditTool;

/// Icon, name and mouse buttons of a tool.
fn describe(tool: EditTool) -> (&'static str, &'static str, &'static str) {
    match tool {
        EditTool::Walls => (
            icons::WALL,
            "Walls",
            "Left: paint walls · Right: erase them",
        ),
        EditTool::Food => (
            icons::HEXAGON,
            "Food",
            "Left: add a source · Right: remove it",
        ),
        EditTool::Nest => (icons::HOUSE_LINE, "Nest", "Left: move the nest"),
        EditTool::Pheromones => (
            icons::ERASER,
            "Pheromone eraser",
            "Click and drag: erase pheromones",
        ),
    }
}

/// Draws the tool bar.
pub fn show(ctx: &egui::Context, data: &HudData, out: &mut HudOutput) {
    let (style, sliders) = (&data.config.style, &data.config.sliders);
    let editor = &mut out.editor;
    egui::Area::new("tool_bar".into())
        .anchor(
            egui::Align2::CENTER_BOTTOM,
            egui::vec2(0.0, -data.config.hud_margin),
        )
        .show(ctx, |ui| {
            panel_frame(ctx, style).show(ui, |ui| {
                ui.horizontal(|ui| {
                    for tool in [
                        EditTool::Walls,
                        EditTool::Food,
                        EditTool::Nest,
                        EditTool::Pheromones,
                    ] {
                        let (glyph, name, hint) = describe(tool);
                        if ui
                            .selectable_label(editor.tool == tool, icon(glyph, style))
                            .on_hover_text(format!("{name}\n{hint}"))
                            .clicked()
                        {
                            editor.tool = tool;
                        }
                    }
                    match editor.tool {
                        EditTool::Walls | EditTool::Pheromones => {
                            ui.separator();
                            ui.label("Brush");
                            ui.add(egui::Slider::new(
                                &mut editor.brush_radius,
                                sliders.brush_radius.range(),
                            ));
                        }
                        EditTool::Food => {
                            ui.separator();
                            ui.label("Radius");
                            ui.add(egui::Slider::new(
                                &mut editor.food_radius,
                                sliders.food_radius.range(),
                            ));
                            ui.label("Amount");
                            ui.add(
                                egui::Slider::new(
                                    &mut editor.food_amount,
                                    sliders.food_amount.range(),
                                )
                                .logarithmic(true),
                            );
                        }
                        EditTool::Nest => {}
                    }
                });
            });
        });
}
