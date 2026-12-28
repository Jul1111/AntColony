//! Home screen, pause menu and the unsaved edits dialog.

use bevy::prelude::*;
use bevy_egui::egui;
use egui_phosphor::regular as icons;

use super::fields::name_field;
use super::style::{icon, panel_frame, title, to_egui};
use super::{controls, experiments_page, look, maps_page, HudData, HudOutput};
use crate::maps_plugin::MapRequest;
use crate::menu::{Leave, MenuRequest, Page, Screen};
use crate::scene::ActivePalette;

/// Draws the menu of the current screen, if any, then the dialog.
pub fn show(ctx: &egui::Context, data: &HudData, out: &mut HudOutput) {
    if data.menu.screen != Screen::Playing {
        match data.menu.page {
            Page::Root => root(ctx, data, out),
            Page::Maps => {
                modal(ctx, data, veil(data, &out.palette), "menu_maps", |ui| {
                    header(ui, "Maps", data, out);
                    maps_page::show(ui, data, out);
                });
            }
            Page::Experiments => {
                modal(
                    ctx,
                    data,
                    veil(data, &out.palette),
                    "menu_experiments",
                    |ui| {
                        scrolling_page(ui, data, out, "Experiments", |ui, out| {
                            experiments_page::show(ui, data, out);
                        });
                    },
                );
            }
            Page::Look => look_page(ctx, data, out),
            Page::Controls => {
                modal(ctx, data, veil(data, &out.palette), "menu_controls", |ui| {
                    scrolling_page(ui, data, out, "Controls", |ui, _| {
                        controls::show(ui, &data.keys);
                    });
                });
            }
        }
    }
    if data.menu.pending.is_some() {
        unsaved_dialog(ctx, data, out);
    }
}

/// Black over a scene made of light, else the background: text stays readable on it.
fn veil(data: &HudData, palette: &ActivePalette) -> egui::Color32 {
    let color = if palette.glows() {
        egui::Color32::BLACK
    } else {
        to_egui(palette.background())
    };
    color.gamma_multiply(data.config.menu.veil_opacity)
}

/// A panel in the middle of the window, over the darkened scene.
fn modal(
    ctx: &egui::Context,
    data: &HudData,
    veil: egui::Color32,
    id: &str,
    content: impl FnOnce(&mut egui::Ui),
) {
    egui::Modal::new(egui::Id::new(id))
        .backdrop_color(veil)
        .frame(panel_frame(ctx, &data.config.style))
        .show(ctx, content);
}

/// Title, then `content`, which scrolls when the window is too small for it.
fn scrolling_page(
    ui: &mut egui::Ui,
    data: &HudData,
    out: &mut HudOutput,
    name: &str,
    content: impl FnOnce(&mut egui::Ui, &mut HudOutput),
) {
    let config = &data.config;
    let around = 2.0 * (config.hud_margin + config.style.item_spacing);
    let height = ui.ctx().viewport_rect().height() - around;
    // The menu keeps its last size: let this page use all the room again.
    ui.set_max_height(height);
    header(ui, name, data, out);
    let used = ui.min_rect().height() + ui.spacing().item_spacing.y;
    egui::ScrollArea::vertical()
        .max_height(height - used)
        .show(ui, |ui| content(ui, out));
}

/// Back button and title of a page.
fn header(ui: &mut egui::Ui, name: &str, data: &HudData, out: &mut HudOutput) {
    ui.horizontal(|ui| {
        if ui.button(icons::ARROW_LEFT).on_hover_text("Back").clicked() {
            if let Some(request) = data.menu.back() {
                out.menu.write(request);
            }
        }
        ui.heading(name);
    });
    ui.separator();
}

/// The home screen, beside the scene, or the pause menu over it.
fn root(ctx: &egui::Context, data: &HudData, out: &mut HudOutput) {
    let config = &data.config;
    if data.menu.screen == Screen::Home {
        egui::Area::new("home".into())
            .anchor(
                egui::Align2::LEFT_CENTER,
                egui::vec2(config.menu.home_margin, 0.0),
            )
            .show(ctx, |ui| {
                let name = title("AntColony", config.menu.title_size);
                ui.add(egui::Label::new(name).extend());
                ui.label("How ants without a leader find the short way to food.");
                ui.add_space(config.style.item_spacing);
                ui.label(format!("Map: {}", data.sim.map().name));
                ui.add_space(config.menu.row_height);
                entries(ui, data, out);
            });
    } else {
        egui::Modal::new(egui::Id::new("pause"))
            .backdrop_color(veil(data, &out.palette))
            .frame(panel_frame(ctx, &config.style))
            .show(ctx, |ui| {
                ui.heading("Paused");
                ui.separator();
                entries(ui, data, out);
            });
    }
}

/// The main button, the other lines, then those that leave.
fn entries(ui: &mut egui::Ui, data: &HudData, out: &mut HudOutput) {
    let home = data.menu.screen == Screen::Home;
    let (glyph, name, request) = if home {
        (icons::PLAY, "Play", MenuRequest::Play)
    } else {
        (icons::PLAY, "Resume", MenuRequest::Resume)
    };
    if primary(ui, data, glyph, name) {
        out.menu.write(request);
    }
    ui.add_space(ui.spacing().item_spacing.y);
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        if !home && row(ui, data, icons::ARROW_COUNTER_CLOCKWISE, "Restart") {
            out.menu.write(MenuRequest::Restart);
        }
        for (glyph, name, page) in [
            (icons::MAP_TRIFOLD, "Maps", Page::Maps),
            (icons::FLASK, "Experiments", Page::Experiments),
            (icons::PALETTE, "Look", Page::Look),
            (icons::KEYBOARD, "Controls", Page::Controls),
        ] {
            if row(ui, data, glyph, name) {
                out.menu.write(MenuRequest::Show(page));
            }
        }
        let full = out.fullscreen.0;
        let (glyph, name) = if full {
            (icons::CORNERS_IN, "Leave full screen")
        } else {
            (icons::CORNERS_OUT, "Full screen")
        };
        if row(ui, data, glyph, name) {
            out.fullscreen.0 = !full;
        }
        ui.add_space(data.config.menu.row_height / 2.0);
        if !home && row(ui, data, icons::HOUSE, "Main menu") {
            out.menu.write(MenuRequest::Leave(Leave::MainMenu));
        }
        if row(ui, data, icons::POWER, "Quit") {
            out.menu.write(MenuRequest::Leave(Leave::Quit));
        }
    });
}

/// The main button of a menu, the only one filled with the accent.
fn primary(ui: &mut egui::Ui, data: &HudData, glyph: &str, name: &str) -> bool {
    let menu = &data.config.menu;
    let visuals = ui.visuals();
    let (fill, text) = (visuals.selection.bg_fill, visuals.selection.stroke.color);
    let button = egui::Button::new((
        icon(glyph, &data.config.style).color(text),
        title(name, menu.primary_size).color(text),
    ))
    // Pushes the text to the left.
    .right_text("")
    .fill(fill)
    .min_size(egui::vec2(menu.button_width, menu.button_height));
    ui.scope(|ui| {
        ui.spacing_mut().button_padding.x = menu.entry_padding;
        ui.spacing_mut().icon_spacing = ui.spacing().item_spacing.x;
        ui.add(button).clicked()
    })
    .inner
}

/// Another line of a menu: a frame shows under the cursor only.
fn row(ui: &mut egui::Ui, data: &HudData, glyph: &str, name: &str) -> bool {
    let menu = &data.config.menu;
    let button = egui::Button::selectable(false, (icon(glyph, &data.config.style), name))
        .right_text("")
        .min_size(egui::vec2(menu.button_width, menu.row_height));
    ui.scope(|ui| {
        ui.spacing_mut().button_padding.x = menu.entry_padding;
        ui.spacing_mut().icon_spacing = ui.spacing().item_spacing.x;
        ui.add(button).clicked()
    })
    .inner
}

/// The look settings, on the side and without veil: the scene shows the changes.
fn look_page(ctx: &egui::Context, data: &HudData, out: &mut HudOutput) {
    let config = &data.config;
    let frame = panel_frame(ctx, &config.style);
    let width = config.drawer_width - frame.total_margin().sum().x;
    let id = egui::Id::new("menu_look");
    egui::Modal::new(id)
        .area(egui::Modal::default_area(id).anchor(
            egui::Align2::RIGHT_CENTER,
            egui::vec2(-config.hud_margin, 0.0),
        ))
        .backdrop_color(egui::Color32::TRANSPARENT)
        .frame(frame)
        .show(ctx, |ui| {
            ui.set_width(width);
            scrolling_page(ui, data, out, "Look", |ui, out| look::show(ui, data, out));
        });
}

/// Asks what to do with the edits before leaving the map.
fn unsaved_dialog(ctx: &egui::Context, data: &HudData, out: &mut HudOutput) {
    modal(ctx, data, veil(data, &out.palette), "unsaved_edits", |ui| {
        ui.set_width(data.config.drawer_width);
        ui.heading("Unsaved map");
        ui.label(format!(
            "Your edits of \u{201c}{}\u{201d} are not saved.",
            data.sim.map().name
        ));
        let name = &mut out.hud.map_name;
        let entered = name_field(ui, name, "Map name", true);
        ui.horizontal(|ui| {
            let save = egui::Button::new(format!("{} Save", icons::FLOPPY_DISK));
            let clicked = ui
                .add_enabled(!name.trim().is_empty(), save)
                .on_hover_text("Save under this name, then continue")
                .on_disabled_hover_text("Give the map a name to save it")
                .clicked();
            if clicked || entered {
                out.maps.write(MapRequest::Save(name.clone()));
            }
            if ui
                .button(format!("{} Discard", icons::TRASH))
                .on_hover_text("Continue and lose the edits")
                .clicked()
            {
                out.menu.write(MenuRequest::Discard);
            }
            if ui.button("Cancel").clicked() {
                out.menu.write(MenuRequest::Cancel);
            }
        });
    });
}
