//! Makes translucent colors of the interface blend as they should.
//!
//! egui multiplies colors by their opacity as sRGB values, but the camera blends in linear
//! light: a translucent light color came out darker than both the color and what is behind it.

use bevy::prelude::*;
use bevy_egui::{egui, EguiRenderOutput};

/// Multiplies the translucent colors by their opacity in linear light instead.
pub(super) fn correct(mut outputs: Query<&mut EguiRenderOutput, Changed<EguiRenderOutput>>) {
    for mut output in &mut outputs {
        for job in &mut output.paint_jobs {
            if let egui::epaint::Primitive::Mesh(mesh) = &mut job.primitive {
                for vertex in &mut mesh.vertices {
                    vertex.color = linear_multiplied(vertex.color);
                }
            }
        }
    }
}

/// `color`, multiplied by its opacity in linear light. Opaque colors stay the same, as do
/// colors that only add light (no opacity).
pub fn linear_multiplied(color: egui::Color32) -> egui::Color32 {
    let [r, g, b, a] = color.to_array();
    if a == 0 || a == u8::MAX {
        return color;
    }
    let opacity = f32::from(a) / 255.0;
    let channel = |value: u8| {
        let light = Srgba::gamma_function((f32::from(value) / 255.0 / opacity).min(1.0));
        (Srgba::gamma_function_inverse(light * opacity) * 255.0).round() as u8
    };
    egui::Color32::from_rgba_premultiplied(channel(r), channel(g), channel(b), a)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the camera shows for `color` over an opaque grey `behind`.
    fn shown(color: egui::Color32, behind: u8) -> f32 {
        let light = |value: u8| Srgba::gamma_function(f32::from(value) / 255.0);
        let rest = 1.0 - f32::from(color.a()) / 255.0;
        Srgba::gamma_function_inverse(light(color.r()) + rest * light(behind)) * 255.0
    }

    #[test]
    fn a_translucent_color_stays_between_itself_and_what_is_behind() {
        for (grey, behind) in [(250, 250), (250, 200), (230, 250), (40, 20), (20, 250)] {
            for opacity in [0.1, 0.5, 0.95] {
                let color = egui::Color32::from_gray(grey).gamma_multiply(opacity);
                let result = shown(linear_multiplied(color), behind);
                let (low, high) = (grey.min(behind), grey.max(behind));
                // Dark colors at a low opacity have few levels left.
                let range = f32::from(low) - 3.0..=f32::from(high) + 3.0;
                assert!(
                    range.contains(&result),
                    "{grey} at {opacity} over {behind}: {result}"
                );
            }
        }
    }

    #[test]
    fn opaque_and_invisible_colors_do_not_change() {
        for color in [
            egui::Color32::from_rgb(12, 200, 90),
            egui::Color32::TRANSPARENT,
        ] {
            assert_eq!(linear_multiplied(color), color);
        }
    }
}
