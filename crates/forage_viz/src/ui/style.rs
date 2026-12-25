//! egui look derived from `[theme]` and `[ui.style]`.

use bevy::color::{Color, ColorToPacked};
use bevy_egui::egui;

use crate::config::{Theme, UiStyle};

/// Converts a Bevy color to egui's sRGB representation.
pub fn to_egui(color: Color) -> egui::Color32 {
    let [r, g, b, a] = color.to_srgba().to_u8_array();
    egui::Color32::from_rgba_unmultiplied(r, g, b, a)
}

/// Applies the theme to an egui context.
pub fn apply(ctx: &egui::Context, theme: &Theme, style: &UiStyle) {
    let panel = to_egui(theme.panel.0);
    let text = to_egui(theme.text.0);
    let accent = to_egui(theme.accent.0);
    let radius = egui::CornerRadius::same(style.corner_radius.round().clamp(0.0, 255.0) as u8);

    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = panel;
    visuals.window_fill = panel;
    visuals.override_text_color = Some(text);
    visuals.hyperlink_color = accent;
    visuals.selection.bg_fill = accent;
    visuals.selection.stroke.color = text;
    for widget in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.corner_radius = radius;
    }
    visuals.widgets.active.bg_fill = accent;
    visuals.widgets.hovered.bg_stroke.color = accent;

    ctx.all_styles_mut(|s| {
        s.visuals = visuals.clone();
        s.spacing.item_spacing = egui::vec2(style.item_spacing, style.item_spacing);
    });
}
