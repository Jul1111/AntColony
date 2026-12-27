//! Darkens the scene at night, when the simulation follows the time of day.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::{frame_view, layer};
use crate::config::RenderConfig;
use crate::simulation::Sim;
use crate::view::CameraView;

/// The dark layer over the scene.
#[derive(Component)]
pub(super) struct Veil;

/// How dark it is at `hour`: 0 between sunrise and sunset, 1 at night.
pub fn darkness(hour: f32, render: &RenderConfig) -> f32 {
    let since_sunset = (hour - render.sunset).rem_euclid(24.0);
    let before_sunrise = (render.sunrise - hour).rem_euclid(24.0);
    let night = (render.sunrise - render.sunset).rem_euclid(24.0);
    if since_sunset >= night {
        return 0.0;
    }
    (since_sunset.min(before_sunrise) / render.twilight).min(1.0)
}

pub(super) fn spawn(mut commands: Commands) {
    commands.spawn((
        Veil,
        Sprite::default(),
        Transform::from_xyz(0.0, 0.0, layer::NIGHT),
        Visibility::Hidden,
    ));
}

/// Covers the whole window with the veil, as dark as the hour wants.
pub(super) fn update(
    window: Single<&Window, With<PrimaryWindow>>,
    veil: Single<(&mut Sprite, &mut Transform, &mut Visibility), With<Veil>>,
    sim: Res<Sim>,
    view: Res<CameraView>,
    render: Res<RenderConfig>,
) {
    let (mut sprite, mut transform, mut visibility) = veil.into_inner();
    let dark = if sim.params().climate.day_night {
        darkness(sim.hour(), &render)
    } else {
        0.0
    };
    visibility.set_if_neq(if dark > 0.0 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    });
    if dark == 0.0 {
        return;
    }
    let (center, scale) = frame_view(
        window.size(),
        render.margin,
        view.covered,
        sim.world().size(),
        view.zoom,
        view.center,
    );
    transform.translation = center.extend(layer::NIGHT);
    sprite.custom_size = Some(window.size() * scale);
    let color: Color = render.night_color.into();
    sprite.color = color.with_alpha(render.night_opacity * dark);
}
