//! A close view of the followed ant, drawn in an image that the interface shows.

use bevy::camera::visibility::RenderLayers;
use bevy::camera::RenderTarget;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;

use super::camera::MainCamera;
use crate::config::FollowConfig;
use crate::follow::Followed;
use crate::simulation::Sim;

/// Layer of the marks drawn over the scene (rings, ways, brush), which would hide the ant.
const MARKS: usize = 1;

/// The image of the close view.
#[derive(Resource, Debug, Clone)]
pub struct Magnifier(pub Handle<Image>);

/// The camera of the close view.
#[derive(Component)]
pub(super) struct MagnifierCamera;

/// Runs after the main camera is there.
pub(super) fn spawn(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut gizmos: ResMut<GizmoConfigStore>,
    config: Res<FollowConfig>,
    main: Single<Entity, With<MainCamera>>,
) {
    let [width, height] = config
        .magnifier_size
        .map(|side| (side * config.magnifier_density) as u32);
    let format = TextureFormat::Rgba8UnormSrgb;
    let image = images.add(Image::new_target_texture(width, height, format, None));
    commands.insert_resource(Magnifier(image.clone()));
    commands
        .entity(*main)
        .insert(RenderLayers::from_layers(&[0, MARKS]));
    let marks = gizmos.config_mut::<DefaultGizmoConfigGroup>().0;
    marks.render_layers = RenderLayers::layer(MARKS);
    marks.line.width = config.line_width;
    commands.spawn((
        MagnifierCamera,
        Camera2d,
        Camera {
            order: -1,
            is_active: false,
            ..default()
        },
        RenderTarget::Image(image.into()),
        Tonemapping::None,
        Projection::Orthographic(OrthographicProjection {
            scale: config.magnifier_width / width as f32,
            ..OrthographicProjection::default_2d()
        }),
    ));
}

/// Keeps the ant in the middle; draws nothing when no ant is followed.
pub(super) fn update(
    sim: Res<Sim>,
    followed: Res<Followed>,
    steps: Res<Time<Fixed>>,
    camera: Single<(&mut Camera, &mut Transform), With<MagnifierCamera>>,
) {
    let (mut camera, mut transform) = camera.into_inner();
    let ant = followed.find(&sim);
    if camera.is_active != ant.is_some() {
        camera.is_active = ant.is_some();
    }
    if let Some(ant) = ant {
        let (position, _) = ant.pose_at(steps.overstep_fraction());
        transform.translation = position.extend(transform.translation.z);
    }
}
