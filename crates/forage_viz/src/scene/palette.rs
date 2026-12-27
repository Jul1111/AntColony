//! The palette in use and the background derived from it.

use bevy::prelude::*;

use crate::config::{Ground, Palette, RenderConfig, Theme};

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

    /// Whether the scene is made of light: card and flat grounds have no glow, bloom nor vignette.
    pub fn glows(&self) -> bool {
        self.palette.ground == Ground::Glow
    }

    /// Color of the places where ants walk.
    pub fn floor(&self) -> Color {
        match self.palette.floor {
            Some(floor) if !self.glows() => floor.into(),
            _ => self.background(),
        }
    }

    /// Color of the walls: with card, they are the places where the bench shows.
    pub fn walls(&self) -> Color {
        match self.palette.ground {
            Ground::Card => self.background(),
            Ground::Glow | Ground::Flat => self.palette.walls.into(),
        }
    }

    /// Halo strength drawn into textures: lower while bloom adds its own glow.
    pub fn baked_glow(&self) -> f32 {
        if !self.glows() {
            0.0
        } else if self.effects {
            self.glow * self.baked_with_bloom
        } else {
            self.glow
        }
    }

    /// Background: the tint's hue, a little of its saturation, and a lightness
    /// from 12 % (grey 0) to 34 % (grey 100). On card and flat grounds, the tint itself.
    pub fn background(&self) -> Color {
        if self.glows() {
            background(self.palette.tint.0, self.grey)
        } else {
            self.palette.tint.into()
        }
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
