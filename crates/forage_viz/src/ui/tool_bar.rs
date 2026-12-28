//! Floating tool bar at the bottom: editing tools and the settings of the selected one.

use bevy::prelude::*;
use bevy_egui::egui;
use egui_phosphor::regular as icons;

use super::controls::undo_keys;
use super::style::{icon, panel_frame};
use super::{HudData, HudOutput};
use crate::config::EditTool;
use crate::input::key_name;
use crate::simulation::SimCommand;

/// Name of the area that holds the bar.
const AREA: &str = "tool_bar";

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
        EditTool::Nest => (icons::HOUSE_LINE, "Nest", "Click: move the nest"),
        EditTool::Pheromones => (
            icons::ERASER,
            "Pheromone eraser",
            "Click and drag: erase pheromones",
        ),
        EditTool::Follow => (
            icons::CROSSHAIR,
            "Follow an ant",
            "Click an ant to follow it, elsewhere to let it go",
        ),
    }
}

/// How far the bar moves to be in the middle of the window left free by the drawer, which
/// covers `covered`: not at all when the bar, `width` wide, has no room beside it.
pub fn shift(window: f32, covered: f32, width: f32, margin: f32) -> f32 {
    if covered > 0.0 && width + 2.0 * margin <= window - covered {
        -covered / 2.0
    } else {
        0.0
    }
}

/// Draws the tool bar; returns the area it covers once the drawer has stopped moving.
pub fn show(ctx: &egui::Context, data: &HudData, out: &mut HudOutput) -> egui::Rect {
    let (style, sliders) = (&data.config.style, &data.config.sliders);
    let margin = data.config.hud_margin;
    // The drawer slides: follow it, but decide from the place where it will stop.
    let window = ctx.viewport_rect().width();
    let width = ctx
        .memory(|memory| memory.area_rect(AREA))
        .map_or(0.0, |area| area.width());
    let end = shift(window, out.view.target_covered.x, width, margin);
    let now = if out.view.target_covered.x > 0.0 && end == 0.0 {
        0.0
    } else {
        -out.view.covered.x.max(0.0) / 2.0
    };
    let editor = &mut out.editor;
    egui::Area::new(AREA.into())
        .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(now, -margin))
        .show(ctx, |ui| {
            panel_frame(ctx, style).show(ui, |ui| {
                let row = ui.horizontal(|ui| {
                    for tool in [
                        EditTool::Walls,
                        EditTool::Food,
                        EditTool::Nest,
                        EditTool::Pheromones,
                        EditTool::Follow,
                    ] {
                        let (glyph, name, hint) = describe(tool);
                        let key = key_name(match tool {
                            EditTool::Walls => data.keys.tool_walls,
                            EditTool::Food => data.keys.tool_food,
                            EditTool::Nest => data.keys.tool_nest,
                            EditTool::Pheromones => data.keys.tool_pheromones,
                            EditTool::Follow => data.keys.tool_follow,
                        });
                        if ui
                            .selectable_label(editor.tool == tool, icon(glyph, style))
                            .on_hover_text(format!("{name} ({key})\n{hint}"))
                            .clicked()
                        {
                            editor.tool = tool;
                        }
                    }
                    ui.separator();
                    for (glyph, hint, enabled, command) in [
                        (
                            icons::ARROW_U_UP_LEFT,
                            format!("Undo ({})", undo_keys(&data.keys, false)),
                            data.sim.can_undo(),
                            SimCommand::Undo,
                        ),
                        (
                            icons::ARROW_U_UP_RIGHT,
                            format!("Redo ({})", undo_keys(&data.keys, true)),
                            data.sim.can_redo(),
                            SimCommand::Redo,
                        ),
                    ] {
                        let button = egui::Button::selectable(false, icon(glyph, style));
                        if ui
                            .add_enabled(enabled, button)
                            .on_hover_text(&hint)
                            .on_disabled_hover_text(&hint)
                            .clicked()
                        {
                            out.commands.write(command);
                        }
                    }
                    match editor.tool {
                        EditTool::Walls | EditTool::Pheromones => {
                            ui.separator();
                            ui.label("Brush");
                            ui.add(
                                egui::Slider::new(
                                    &mut editor.brush_radius,
                                    sliders.brush_radius.range(),
                                )
                                .suffix(" mm"),
                            );
                        }
                        EditTool::Food => {
                            ui.separator();
                            // Three sliders: narrower, to fit in small windows.
                            ui.spacing_mut().slider_width *= 0.7;
                            ui.label("Radius");
                            ui.add(
                                egui::Slider::new(
                                    &mut editor.food_radius,
                                    sliders.food_radius.range(),
                                )
                                .suffix(" mm"),
                            );
                            ui.label("Amount");
                            ui.add(
                                egui::Slider::new(
                                    &mut editor.food_amount,
                                    sliders.food_amount.range(),
                                )
                                .logarithmic(true),
                            );
                            ui.label("Sugar");
                            ui.add(
                                egui::Slider::new(
                                    &mut editor.food_sugar,
                                    sliders.food_sugar.range(),
                                )
                                .logarithmic(true)
                                .max_decimals(2)
                                .suffix(" M"),
                            )
                            .on_hover_text(
                                "Moles of sugar per litre. Ants mark trails to rich food more.",
                            );
                        }
                        EditTool::Nest | EditTool::Follow => {}
                    }
                });
                // What a click does, without having to hover the buttons.
                let (_, name, hint) = describe(editor.tool);
                let line = egui::RichText::new(format!("{name}  —  {hint}")).size(style.small_size);
                let line = egui::WidgetText::from(line).into_galley(
                    ui,
                    Some(egui::TextWrapMode::Extend),
                    f32::INFINITY,
                    egui::TextStyle::Body,
                );
                // As wide as its content: centring in the free width would keep the width
                // of the widest tool.
                let width = row.response.rect.width().max(line.size().x);
                let size = egui::vec2(width, line.size().y);
                let centered = egui::Layout::top_down(egui::Align::Center);
                ui.allocate_ui_with_layout(size, centered, |ui| ui.label(line));
            });
        })
        .response
        .rect
        .translate(egui::vec2(end - now, 0.0))
}

#[cfg(test)]
mod tests {
    use super::shift;

    #[test]
    fn the_bar_is_centred_beside_the_drawer_when_it_fits() {
        // Drawer closed, open with room, open without.
        assert_eq!(shift(1600.0, 0.0, 400.0, 12.0), 0.0);
        assert_eq!(shift(1600.0, 352.0, 400.0, 12.0), -176.0);
        assert_eq!(shift(900.0, 352.0, 840.0, 12.0), 0.0);
    }
}
