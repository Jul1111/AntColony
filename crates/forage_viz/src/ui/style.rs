//! Fonts and egui look, derived from `[theme]`, `[ui.style]` and the palette's accent.

use bevy::color::{Color, ColorToPacked};
use bevy_egui::egui;
use egui::{FontFamily, FontId, TextStyle};

use crate::config::{Palette, Theme, UiStyle};

const REGULAR: &[u8] = include_bytes!("../../../../assets/fonts/InstrumentSans-Regular.ttf");
const BOLD: &[u8] = include_bytes!("../../../../assets/fonts/InstrumentSans-Bold.ttf");
const BOLD_FAMILY: &str = "bold";

/// Converts a Bevy color to egui's sRGB representation.
pub fn to_egui(color: Color) -> egui::Color32 {
    let [r, g, b, a] = color.to_srgba().to_u8_array();
    egui::Color32::from_rgba_unmultiplied(r, g, b, a)
}

/// Instrument Sans for text and Phosphor for icons; egui's own fonts stay as fallbacks.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    for (name, bytes) in [("instrument_sans", REGULAR), (BOLD_FAMILY, BOLD)] {
        let data = egui::FontData::from_static(bytes);
        fonts.font_data.insert(name.into(), data.into());
    }
    let proportional = fonts.families.entry(FontFamily::Proportional).or_default();
    let mut bold = proportional.clone();
    proportional.insert(0, "instrument_sans".into());
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    bold.insert(0, BOLD_FAMILY.into());
    fonts
        .families
        .insert(FontFamily::Name(BOLD_FAMILY.into()), bold);
    ctx.set_fonts(fonts);
}

/// Whether the fonts of [`install_fonts`] can be used: egui loads them at the
/// start of the next frame, and panics on a font family it does not know.
pub fn fonts_ready(ctx: &egui::Context) -> bool {
    let family = FontFamily::Name(BOLD_FAMILY.into());
    ctx.fonts(|fonts| fonts.definitions().families.contains_key(&family))
}

/// Black or white, whichever reads better on `fill`.
pub fn text_on(fill: egui::Color32) -> egui::Color32 {
    let luminance = {
        let c = egui::Rgba::from(fill);
        0.2126 * c.r() + 0.7152 * c.g() + 0.0722 * c.b()
    };
    // Contrast ratios of WCAG 2.
    if 1.05 / (luminance + 0.05) >= (luminance + 0.05) / 0.05 {
        egui::Color32::WHITE
    } else {
        egui::Color32::BLACK
    }
}

/// The accent, softened to stay behind text.
pub fn soft_accent(visuals: &egui::Visuals) -> egui::Color32 {
    visuals
        .panel_fill
        .lerp_to_gamma(visuals.hyperlink_color, 0.25)
}

/// Applies the colors and sizes to an egui context. Panels are light or dark as in the
/// palette, or else in the theme.
pub fn apply(ctx: &egui::Context, theme: &Theme, palette: &Palette, style: &UiStyle) {
    let panel = to_egui(palette.panel.unwrap_or(theme.panel).0);
    let text = to_egui(palette.text.unwrap_or(theme.text).0);
    let accent = to_egui(palette.accent.0);
    let light = panel.intensity() > text.intensity();
    let raised = |amount: f32| panel.lerp_to_gamma(text, amount);
    let radius = corner(style.corner_radius);

    let mut visuals = if light {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    visuals.panel_fill = panel;
    visuals.window_fill = panel;
    visuals.window_corner_radius = radius;
    visuals.menu_corner_radius = radius;
    // Background of text fields and charts.
    visuals.extreme_bg_color =
        panel.lerp_to_gamma(egui::Color32::BLACK, if light { 0.06 } else { 0.35 });
    visuals.error_fg_color = to_egui(palette.error.unwrap_or(theme.error).0);
    visuals.hyperlink_color = accent;
    // What is selected is filled with the accent.
    visuals.selection.bg_fill = accent;
    visuals.selection.stroke.color = text_on(accent);
    // Edge of the panels.
    visuals.window_stroke = egui::Stroke::new(1.0, raised(0.12));
    visuals.slider_trailing_fill = true;
    for widget in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.corner_radius = radius;
        widget.fg_stroke.color = text;
    }
    // Buttons take the tint of the panel.
    let widgets = &mut visuals.widgets;
    for (widget, amount) in [
        (&mut widgets.inactive, 0.1),
        (&mut widgets.hovered, 0.18),
        (&mut widgets.active, 0.26),
        (&mut widgets.open, 0.18),
    ] {
        widget.bg_fill = raised(amount);
        widget.weak_bg_fill = raised(amount);
    }
    visuals.widgets.hovered.bg_stroke.color = accent;

    let bold = FontFamily::Name(BOLD_FAMILY.into());
    ctx.all_styles_mut(|s| {
        s.visuals = visuals.clone();
        s.spacing.item_spacing = egui::vec2(style.item_spacing, style.item_spacing);
        // A bar tells that a list goes on; a fade would leave a band on light panels.
        s.spacing.scroll.fade.strength = 0.0;
        s.spacing.scroll.dormant_handle_opacity = style.scroll_bar_opacity;
        s.text_styles = [
            (TextStyle::Body, FontId::proportional(style.text_size)),
            (TextStyle::Button, FontId::proportional(style.text_size)),
            (TextStyle::Small, FontId::proportional(style.small_size)),
            (TextStyle::Monospace, FontId::monospace(style.text_size)),
            (
                TextStyle::Heading,
                FontId::new(style.heading_size, bold.clone()),
            ),
        ]
        .into();
    });
}

fn corner(radius: f32) -> egui::CornerRadius {
    egui::CornerRadius::same(radius.round().clamp(0.0, 255.0) as u8)
}

/// Frame of a floating HUD panel.
pub fn panel_frame(ctx: &egui::Context, style: &UiStyle) -> egui::Frame {
    let visuals = &ctx.global_style().visuals;
    egui::Frame::new()
        .fill(visuals.panel_fill.gamma_multiply(style.panel_opacity))
        .stroke(visuals.window_stroke)
        .corner_radius(corner(style.panel_radius))
        .inner_margin(egui::Margin::same(
            style.item_spacing.round().clamp(0.0, 127.0) as i8,
        ))
}

/// An icon at the size of the bars.
pub fn icon(glyph: &str, style: &UiStyle) -> egui::RichText {
    egui::RichText::new(glyph).size(style.icon_size)
}

/// Text in the bold font, at `size`.
pub fn title(text: &str, size: f32) -> egui::RichText {
    egui::RichText::new(text).font(FontId::new(size, FontFamily::Name(BOLD_FAMILY.into())))
}

/// Text in the bold font.
pub fn strong(text: impl Into<String>, style: &UiStyle) -> egui::RichText {
    egui::RichText::new(text).font(FontId::new(
        style.text_size,
        FontFamily::Name(BOLD_FAMILY.into()),
    ))
}

/// A check box with an outline, visible on the panels when it is not checked.
pub fn checkbox(
    ui: &mut egui::Ui,
    style: &UiStyle,
    value: &mut bool,
    text: &str,
) -> egui::Response {
    ui.scope(|ui| {
        let visuals = ui.visuals_mut();
        let outline = visuals.text_color().gamma_multiply(0.6);
        visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, outline);
        let widgets = &mut visuals.widgets;
        for widget in [
            &mut widgets.inactive,
            &mut widgets.hovered,
            &mut widgets.active,
        ] {
            widget.corner_radius = corner(style.check_radius);
        }
        ui.checkbox(value, text)
    })
    .inner
}
