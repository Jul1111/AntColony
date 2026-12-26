//! The palette in use and the background derived from it.

use bevy::prelude::*;

use crate::config::{Palette, RenderConfig, Theme};

/// Colors in use. The HUD changes it; the scene and the HUD redraw when it changes.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct ActivePalette {
    /// Colors.
    pub palette: Palette,
    /// Background lightness, 0 (dark grey) to 100 (mid grey).
    pub grey: f32,
    /// Glow intensity, 0 to 1.
    pub glow: f32,
    /// Bloom and vignette on.
    pub effects: bool,
    /// Halo scale drawn into textures while bloom is on (`[render] baked_glow_with_bloom`).
    pub baked_with_bloom: f32,
}

impl ActivePalette {
    /// The startup palette of `[theme]`, effects as in `[render]`.
    pub fn from_config(theme: &Theme, render: &RenderConfig) -> Self {
        let palette = theme
            .find_palette(&theme.palette)
            .expect("validated: theme.palette is one of theme.palettes")
            .clone();
        Self {
            palette,
            grey: theme.background_grey,
            glow: theme.glow,
            effects: render.effects,
            baked_with_bloom: render.baked_glow_with_bloom,
        }
    }

    /// Halo strength drawn into textures: lower while bloom adds its own glow.
    pub fn baked_glow(&self) -> f32 {
        if self.effects {
            self.glow * self.baked_with_bloom
        } else {
            self.glow
        }
    }

    /// Background: the tint's hue, a little of its saturation, and a lightness
    /// from 12 % (grey 0) to 34 % (grey 100).
    pub fn background(&self) -> Color {
        background(self.palette.tint.0, self.grey)
    }
}

/// See [`ActivePalette::background`].
pub fn background(tint: Color, grey: f32) -> Color {
    let tint = Hsla::from(tint);
    let lightness = 0.12 + grey.clamp(0.0, 100.0) * 0.0022;
    Color::hsl(tint.hue, tint.saturation.min(0.35) * 0.4, lightness)
}

pub(super) fn apply_background(active: Res<ActivePalette>, mut clear: ResMut<ClearColor>) {
    if active.is_changed() {
        clear.0 = active.background();
    }
}
