//! 2D camera: frames the view (zoom and centre from [`CameraView`]) in the space
//! left by the control panel, with bloom and a vignette.

use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::post_process::bloom::{Bloom, BloomCompositeMode, BloomPrefilter};
use bevy::post_process::effect_stack::Vignette;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::palette::ActivePalette;
use crate::config::{PanelSide, RenderConfig, UiConfig};
use crate::simulation::Sim;
use crate::view::CameraView;

/// Camera translation and orthographic scale (world units per logical pixel)
/// that fit `world` inside the window minus the panel, with `margin` pixels around.
pub fn fit_world(window: Vec2, panel: &UiConfig, margin: f32, world: Vec2) -> (Vec2, f32) {
    frame_view(window, panel, margin, world, 1.0, world / 2.0)
}

/// Camera translation and scale showing `center` in the middle of the free area,
/// `zoom` times closer than [`fit_world`].
pub fn frame_view(
    window: Vec2,
    panel: &UiConfig,
    margin: f32,
    world: Vec2,
    zoom: f32,
    center: Vec2,
) -> (Vec2, f32) {
    let available = Vec2::new((window.x - panel.panel_width).max(1.0), window.y);
    let usable = (available - 2.0 * margin).max(Vec2::ONE);
    let scale = (world / usable).max_element() / zoom;
    // Offset, in pixels, of the free area's centre from the window centre.
    let offset = match panel.panel_side {
        PanelSide::Left => panel.panel_width / 2.0,
        PanelSide::Right => -panel.panel_width / 2.0,
    };
    (center - Vec2::new(offset * scale, 0.0), scale)
}

/// Bloom strength for the current palette and effects switch.
pub fn bloom_intensity(render: &RenderConfig, palette: &ActivePalette) -> f32 {
    if palette.effects {
        render.bloom_intensity * palette.glow
    } else {
        0.0
    }
}

pub(super) fn spawn(
    mut commands: Commands,
    render: Res<RenderConfig>,
    palette: Res<ActivePalette>,
) {
    commands.spawn((
        Camera2d,
        // Colors stay as the palette defines them; bloom only adds light.
        Tonemapping::None,
        Bloom {
            intensity: bloom_intensity(&render, &palette),
            prefilter: BloomPrefilter {
                threshold: render.bloom_threshold,
                threshold_softness: 0.2,
            },
            composite_mode: BloomCompositeMode::Additive,
            ..Bloom::OLD_SCHOOL
        },
        vignette(&render, &palette),
    ));
}

fn vignette(render: &RenderConfig, palette: &ActivePalette) -> Vignette {
    Vignette {
        intensity: if palette.effects {
            render.vignette_intensity
        } else {
            0.0
        },
        radius: render.vignette_radius,
        ..default()
    }
}

/// Follows the glow and effects switch of the palette.
pub(super) fn sync_effects(
    palette: Res<ActivePalette>,
    render: Res<RenderConfig>,
    camera: Single<(&mut Bloom, &mut Vignette)>,
) {
    if !palette.is_changed() {
        return;
    }
    let (mut bloom, mut vignette_settings) = camera.into_inner();
    bloom.intensity = bloom_intensity(&render, &palette);
    *vignette_settings = vignette(&render, &palette);
}

pub(super) fn fit(
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&mut Transform, &mut Projection), With<Camera2d>>,
    sim: Res<Sim>,
    view: Res<CameraView>,
    ui: Res<UiConfig>,
    render: Res<RenderConfig>,
) {
    let (translation, scale) = frame_view(
        window.size(),
        &ui,
        render.margin,
        sim.world().size(),
        view.zoom,
        view.center,
    );
    let (mut transform, mut projection) = camera.into_inner();
    if transform.translation.truncate() != translation {
        transform.translation = translation.extend(transform.translation.z);
    }
    if let Projection::Orthographic(ortho) = &mut *projection {
        if ortho.scale != scale {
            ortho.scale = scale;
        }
    }
}
