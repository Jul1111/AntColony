//! Home screen, pause menu and the unsaved edits dialog.

use bevy::prelude::*;
use bevy_egui::egui;
use egui_phosphor::regular as icons;

use super::style::{checkbox, panel_frame, title, to_egui};
use super::{controls, look, maps_page, HudData, HudOutput};
use crate::input::key_name;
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
                    header(ui, "Maps", out);
                    maps_page::show(ui, data, out);
                });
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
    header(ui, name, out);
    let used = ui.min_rect().height() + ui.spacing().item_spacing.y;
    egui::ScrollArea::vertical()
        .max_height(height - used)
        .show(ui, |ui| content(ui, out));
}

/// Back button and title of a page.
fn header(ui: &mut egui::Ui, name: &str, out: &mut HudOutput) {
    ui.horizontal(|ui| {
        if ui.button(icons::ARROW_LEFT).on_hover_text("Back").clicked() {
            out.menu.write(MenuRequest::Show(Page::Root));
        }
        ui.heading(name);
    });
    ui.separator();
}

/// Buttons of the home screen or of the pause menu.
fn root(ctx: &egui::Context, data: &HudData, out: &mut HudOutput) {
    let menu = &data.config.menu;
    let maps = (icons::MAP_TRIFOLD, "Maps", MenuRequest::Show(Page::Maps));
    let look = (icons::PALETTE, "Look", MenuRequest::Show(Page::Look));
    let help = (
        icons::KEYBOARD,
        "Controls",
        MenuRequest::Show(Page::Controls),
    );
    let quit = (icons::POWER, "Quit", MenuRequest::Leave(Leave::Quit));
    let home = data.menu.screen == Screen::Home;
    let entries = if home {
        vec![
            (icons::PLAY, "Play", MenuRequest::Play),
            maps,
            look,
            help,
            quit,
        ]
    } else {
        vec![
            (icons::PLAY, "Resume", MenuRequest::Resume),
            (
                icons::ARROW_COUNTER_CLOCKWISE,
                "Restart",
                MenuRequest::Restart,
            ),
            maps,
            look,
            help,
            (
                icons::HOUSE,
                "Main menu",
                MenuRequest::Leave(Leave::MainMenu),
            ),
            quit,
        ]
    };
    let frame = if home {
        egui::Frame::new()
    } else {
        panel_frame(ctx, &data.config.style)
    };
    // One id per screen: egui keeps the size of an area, and theirs differ.
    let id = if home { "home" } else { "pause" };
    egui::Modal::new(egui::Id::new(id))
        .backdrop_color(veil(data, &out.palette))
        .frame(frame)
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                if home {
                    let accent = ui.visuals().selection.stroke.color;
                    ui.add(
                        egui::Label::new(title("AntColony", menu.title_size).color(accent))
                            .extend(),
                    );
                    ui.label(&data.sim.map().name);
                    ui.add_space(menu.button_height);
                } else {
                    ui.heading("Paused");
                    ui.separator();
                }
                let size = egui::vec2(menu.button_width, menu.button_height);
                for (glyph, name, request) in entries {
                    if ui
                        .add_sized(size, egui::Button::new(format!("{glyph}  {name}")))
                        .clicked()
                    {
                        out.menu.write(request);
                    }
                }
                let hint = key_name(data.keys.fullscreen);
                let mut fullscreen = out.fullscreen.0;
                if checkbox(ui, &data.config.style, &mut fullscreen, "Full screen")
                    .on_hover_text(hint)
                    .changed()
                {
                    out.fullscreen.0 = fullscreen;
                }
            });
        });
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
        ui.add(
            egui::TextEdit::singleline(name)
                .hint_text("map name")
                .desired_width(f32::INFINITY),
        );
        ui.horizontal(|ui| {
            let save = egui::Button::new(format!("{} Save", icons::FLOPPY_DISK));
            if ui
                .add_enabled(!name.trim().is_empty(), save)
                .on_hover_text("Save under this name, then continue")
                .on_disabled_hover_text("Give the map a name to save it")
                .clicked()
            {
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
