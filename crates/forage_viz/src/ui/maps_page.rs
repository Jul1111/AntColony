//! Map selection page: one tile with a preview per map, plus "New empty".

use bevy::ecs::change_detection::Tick;
use bevy::prelude::*;
use bevy_egui::egui;
use egui_phosphor::regular as icons;
use forage_core::Map;

use super::style::soft_accent;
use super::{HudData, HudOutput};
use crate::maps_plugin::MapRequest;
use crate::menu::{Leave, MenuRequest};
use crate::preview::{self, PreviewColors};
use crate::scene::ActivePalette;

/// Picture and size of a map, or `None` when its file cannot be read.
type Tile = Option<(egui::TextureHandle, String)>;

/// Previews of the catalog, in its order. Drawn again when the catalog or the
/// palette changes.
#[derive(Resource, Default)]
pub struct Previews {
    drawn_for: Option<(Tick, ActivePalette)>,
    tiles: Vec<Tile>,
    experiments: Vec<Tile>,
}

impl Previews {
    /// Picture of an experiment, by its place in the list.
    pub fn experiment(&self, index: usize) -> Option<&egui::TextureHandle> {
        let tile = self.experiments.get(index)?.as_ref();
        tile.map(|(texture, _)| texture)
    }

    pub fn update(&mut self, ui: &egui::Ui, data: &HudData, palette: &ActivePalette) {
        let key = (data.catalog.last_changed(), palette.clone());
        if self.drawn_for.as_ref() == Some(&key) {
            return;
        }
        let colors = PreviewColors {
            background: rgb(palette.floor()),
            walls: rgb(palette.walls()),
            // As in the scene, where card has holes instead of walls.
            wall_opacity: if palette.glows() {
                preview::WALL_OPACITY
            } else {
                1.0
            },
            nest: rgb(palette.palette.nest.0),
            food: rgb(palette.palette.food.0),
        };
        // Sharp on high density screens too.
        let scale = ui.ctx().pixels_per_point();
        let [width, height] = data
            .config
            .menu
            .preview_size
            .map(|s| (s * scale).ceil() as usize);
        self.tiles = data
            .catalog
            .entries
            .iter()
            .map(|entry| {
                let map = entry.load().ok()?;
                Some(tile(ui.ctx(), &map, &colors, width, height))
            })
            .collect();
        self.experiments = data
            .experiments
            .0
            .iter()
            .map(|experiment| {
                let map = experiment.map().ok()?;
                Some(tile(ui.ctx(), &map, &colors, width, height))
            })
            .collect();
        self.drawn_for = Some(key);
    }
}

fn rgb(color: Color) -> [u8; 3] {
    let [r, g, b, _] = color.to_srgba().to_u8_array();
    [r, g, b]
}

fn tile(
    ctx: &egui::Context,
    map: &Map,
    colors: &PreviewColors,
    width: usize,
    height: usize,
) -> (egui::TextureHandle, String) {
    let preview = preview::draw(map, colors, width, height);
    let image = egui::ColorImage::new(
        [preview.width, preview.height],
        preview
            .pixels
            .iter()
            .map(|&[r, g, b]| egui::Color32::from_rgb(r, g, b))
            .collect(),
    );
    let texture = ctx.load_texture(&map.name, image, egui::TextureOptions::LINEAR);
    (texture, crate::units::size(map.width, map.height))
}

/// Draws the page. A click on a tile plays its map.
pub fn show(ui: &mut egui::Ui, data: &HudData, out: &mut HudOutput) {
    let menu = &data.config.menu;
    out.previews.update(ui, data, &out.palette);
    // Smaller in a small window; the rest of the page takes a few buttons' height.
    let config = &data.config;
    let around = 2.0 * (config.hud_margin + config.style.item_spacing);
    let room = ui.ctx().viewport_rect().size() - egui::Vec2::splat(around);
    let chrome = 3.0 * (menu.button_height + config.style.item_spacing);
    ui.set_width(menu.maps_width.min(room.x));
    egui::ScrollArea::vertical()
        .max_height(menu.maps_height.min(room.y - chrome))
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (index, entry) in data.catalog.entries.iter().enumerate() {
                    let tile = out.previews.tiles.get(index).and_then(Option::as_ref);
                    let selected = data.catalog.selected == Some(index);
                    let detail = tile.map_or("Cannot be read", |(_, size)| size);
                    let picture = tile.map(|(texture, _)| texture);
                    let response = draw_tile(
                        ui,
                        data,
                        picture,
                        icons::WARNING_CIRCLE,
                        &entry.label,
                        detail,
                        selected,
                    );
                    if response.clicked() && picture.is_some() {
                        let leave = Leave::Load(entry.source.clone());
                        out.menu.write(MenuRequest::Leave(leave));
                    }
                }
                if draw_tile(
                    ui,
                    data,
                    None,
                    icons::PLUS,
                    "New empty",
                    "Draw your own",
                    false,
                )
                .clicked()
                {
                    out.menu.write(MenuRequest::Leave(Leave::NewEmpty));
                }
            });
        });
    ui.separator();
    if ui
        .button(format!("{} Refresh", icons::ARROWS_CLOCKWISE))
        .on_hover_text("Scan the maps folder again")
        .clicked()
    {
        out.maps.write(MapRequest::Refresh);
    }
}

/// A clickable preview above a name and a detail; `glyph` replaces a missing picture.
fn draw_tile(
    ui: &mut egui::Ui,
    data: &HudData,
    picture: Option<&egui::TextureHandle>,
    glyph: &str,
    name: &str,
    detail: &str,
    selected: bool,
) -> egui::Response {
    let style = &data.config.style;
    let padding = style.item_spacing;
    let preview = egui::Vec2::from(data.config.menu.preview_size);
    let text_height = style.text_size + style.small_size + 2.0 * padding;
    let size = preview + egui::vec2(2.0 * padding, 2.0 * padding + text_height);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let widget = ui.style().interact(&response);
    let accent = ui.visuals().hyperlink_color;
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    painter.rect(
        rect,
        widget.corner_radius,
        if selected {
            soft_accent(ui.visuals())
        } else {
            widget.bg_fill
        },
        egui::Stroke::new(
            1.0,
            if response.hovered() || selected {
                accent
            } else {
                egui::Color32::TRANSPARENT
            },
        ),
        egui::StrokeKind::Inside,
    );
    let area = egui::Rect::from_min_size(rect.min + egui::Vec2::splat(padding), preview);
    match picture {
        Some(texture) => {
            // The picture has the map's proportions: fit it in the preview area.
            let pixels = texture.size_vec2();
            let fitted = pixels * (area.size() / pixels).min_elem();
            painter.image(
                texture.id(),
                egui::Rect::from_center_size(area.center(), fitted),
                egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        }
        None => {
            painter.text(
                area.center(),
                egui::Align2::CENTER_CENTER,
                glyph,
                egui::FontId::proportional(2.0 * style.icon_size),
                accent,
            );
        }
    }
    let text = ui.visuals().text_color();
    let name_top = egui::pos2(area.left(), area.bottom() + padding);
    let name_rect = painter.text(
        name_top,
        egui::Align2::LEFT_TOP,
        name,
        egui::TextStyle::Body.resolve(ui.style()),
        text,
    );
    painter.text(
        name_rect.left_bottom(),
        egui::Align2::LEFT_TOP,
        detail,
        egui::TextStyle::Small.resolve(ui.style()),
        text.gamma_multiply(0.7),
    );
    response
}
