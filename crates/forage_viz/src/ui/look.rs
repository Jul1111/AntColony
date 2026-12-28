//! "Look" page of the drawer: palette list, palette editor, background, glow, trails.

use bevy::prelude::*;
use bevy_egui::egui;
use egui_phosphor::regular as icons;

use super::fields::name_field;
use super::parameters::Row;
use super::style::checkbox;
use super::{HudData, HudOutput};
use crate::config::{Ground, HexColor, Palette};
use crate::notify::Notification;
use crate::palettes;
use crate::palettes_plugin::PaletteRequest;
use crate::scene::ActivePalette;
use crate::settings::ResetSettings;
use crate::traffic::GroundLayer;

/// Draws the page. The active palette is only written when a value changes, so
/// the scene redraws its textures only then.
pub fn show(ui: &mut egui::Ui, data: &HudData, out: &mut HudOutput) {
    let mut next = (*out.palette).clone();
    ui.heading("Palette");
    palette_list(ui, data, &mut out.hud.palette_name, &mut next);
    // Most people only choose a palette.
    egui::CollapsingHeader::new("Colors")
        .show_unindented(ui, |ui| palette_editor(ui, data, out, &mut next.palette));
    ui.separator();
    ui.heading("Scene");
    // Bounds are the ones `[theme]` validates: grey 0..=100, glow 0..=1.
    let mut percent = |name, hint, value: f32| {
        let row = Row {
            name,
            hint,
            value: f64::from(value),
            range: 0.0..=100.0,
            suffix: " %",
            logarithmic: false,
            whole: false,
            default: None,
        };
        row.show(ui, &data.config).map(|value| value as f32)
    };
    // Card has a background of its own, and no glow.
    if next.glows() {
        if let Some(grey) = percent("Background", "From dark grey to mid grey.", next.grey) {
            next.grey = grey;
        }
        if let Some(glow) = percent("Glow", "Light around trails and food.", 100.0 * next.glow) {
            next.glow = (glow / 100.0).clamp(0.0, 1.0);
        }
        checkbox(
            ui,
            &data.config.style,
            &mut next.effects,
            "Effects (bloom, vignette)",
        );
    }
    ui.horizontal(|ui| {
        ui.label("Ground");
        for layer in GroundLayer::ALL {
            let shown = *out.layer == layer;
            let button = ui.selectable_label(shown, layer.name());
            if button.on_hover_text(layer.hint()).clicked() {
                *out.layer = layer;
            }
        }
    });
    checkbox(
        ui,
        &data.config.style,
        &mut out.hud.story,
        "Tell what the colony is doing",
    );
    if next != *out.palette {
        *out.palette = next;
    }
    ui.separator();
    if ui
        .button(format!("{} Reset settings", icons::ARROW_COUNTER_CLOCKWISE))
        .on_hover_text(
            "Forget the remembered palette, look, speed, tool and brush size, \
             and use the configuration again",
        )
        .clicked()
    {
        out.reset_settings.write(ResetSettings);
    }
}

fn palette_list(ui: &mut egui::Ui, data: &HudData, name: &mut String, next: &mut ActivePalette) {
    let library = &data.library;
    let edited = library.find(&next.palette.name) != Some(&next.palette);
    let label = if edited {
        format!("{} (edited)", next.palette.name)
    } else {
        next.palette.name.clone()
    };
    egui::ComboBox::from_id_salt("palette")
        .selected_text(label)
        .width(ui.available_width())
        .show_ui(ui, |ui| {
            for palette in library.iter() {
                let selected = palette.name == next.palette.name;
                if ui.selectable_label(selected, &palette.name).clicked() {
                    next.palette = palette.clone();
                    // Saving again updates a user palette; a built-in one needs a new name.
                    *name = if library.is_user(&palette.name) {
                        palette.name.clone()
                    } else {
                        String::new()
                    };
                }
            }
        });
}

/// Color pickers applied live, then save, delete and copy.
fn palette_editor(ui: &mut egui::Ui, data: &HudData, out: &mut HudOutput, palette: &mut Palette) {
    egui::Grid::new("palette_colors")
        .num_columns(4)
        .show(ui, |ui| {
            let food = if palette.trail.is_some() {
                "Food"
            } else {
                "Food, trail"
            };
            let colors = [
                (food, &mut palette.food),
                ("Nest", &mut palette.nest),
                ("Ants", &mut palette.ants),
                ("Accent", &mut palette.accent),
                ("Background", &mut palette.tint),
            ];
            let more = [
                // Card has no walls: the background shows there.
                (
                    "Walls",
                    (palette.ground != Ground::Card).then_some(&mut palette.walls),
                ),
                ("Trail", palette.trail.as_mut()),
                ("Floor", palette.floor.as_mut()),
            ];
            let more = more
                .into_iter()
                .filter_map(|(label, color)| color.map(|color| (label, color)));
            for (index, (label, color)) in colors.into_iter().chain(more).enumerate() {
                color_picker(ui, color);
                ui.label(label);
                if index % 2 == 1 {
                    ui.end_row();
                }
            }
        });
    let name = &mut out.hud.palette_name;
    let entered = name_field(ui, name, "Name of your palette", false);
    ui.horizontal(|ui| {
        let save = egui::Button::new(format!("{} Save", icons::FLOPPY_DISK));
        let clicked = ui
            .add_enabled(!name.trim().is_empty(), save)
            .on_hover_text(format!(
                "Save in {} (updates your palette of the same name)",
                data.theme.user_palettes.display()
            ))
            .clicked();
        if clicked || entered {
            out.palettes.write(PaletteRequest::Save(Box::new(Palette {
                name: name.trim().to_owned(),
                ..palette.clone()
            })));
        }
        let delete = egui::Button::new(format!("{} Delete", icons::TRASH));
        if ui
            .add_enabled(data.library.is_user(&palette.name), delete)
            .on_hover_text("Delete this palette from your file")
            .on_disabled_hover_text("Built-in palettes cannot be deleted")
            .clicked()
        {
            out.palettes
                .write(PaletteRequest::Delete(palette.name.clone()));
        }
        if ui
            .button(format!("{} Copy TOML", icons::COPY))
            .on_hover_text("Copy as a [[theme.palettes]] block for a configuration file")
            .clicked()
        {
            let mut copied = palette.clone();
            if !name.trim().is_empty() {
                copied.name = name.trim().to_owned();
            }
            out.notifications.write(match palettes::to_toml(&[copied]) {
                Ok(text) => {
                    ui.ctx().copy_text(text);
                    Notification::info("Palette copied to the clipboard")
                }
                Err(error) => Notification::error(error),
            });
        }
    });
}

/// Edits the color, keeping its opacity.
fn color_picker(ui: &mut egui::Ui, color: &mut HexColor) {
    let srgba = color.0.to_srgba();
    let [r, g, b, _] = srgba.to_u8_array();
    let mut rgb = [r, g, b];
    if ui.color_edit_button_srgb(&mut rgb).changed() {
        let [r, g, b] = rgb;
        color.0 = Srgba::rgb_u8(r, g, b).with_alpha(srgba.alpha).into();
    }
}
