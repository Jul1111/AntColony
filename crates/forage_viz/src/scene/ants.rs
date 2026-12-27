//! All ants in one mesh of textured quads, rebuilt every frame from the
//! generated sprite atlas (see [`super::ant_atlas`]).

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::sprite_render::AlphaMode2d;
use forage_core::AntState;

use super::ant_atlas::{ant_atlas, ant_quad, frame_uv, quad_side, walk_frame, AntColors};
use super::layer;
use super::palette::ActivePalette;
use crate::config::{FollowConfig, RenderConfig};
use crate::follow::Followed;
use crate::simulation::Sim;

#[derive(Component)]
pub(super) struct AntMesh(Handle<Mesh>);

fn colors(palette: &ActivePalette) -> AntColors {
    AntColors {
        body: Color::from(palette.palette.ants).to_srgba(),
        crumb: Color::from(palette.palette.food).to_srgba(),
        glow: palette.baked_glow(),
    }
}

pub(super) fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut images: ResMut<Assets<Image>>,
    palette: Res<ActivePalette>,
    render: Res<RenderConfig>,
) {
    let atlas = images.add(ant_atlas(
        colors(&palette),
        render.ant_sprite_pixels as usize,
    ));
    // Starts as one degenerate quad: the renderer rejects meshes without vertices.
    let mesh = meshes.add(
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; 4])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32; 2]; 4])
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32; 4]; 4])
        .with_inserted_indices(Indices::U32(vec![0, 1, 2, 0, 2, 3])),
    );
    commands.spawn((
        AntMesh(mesh.clone()),
        Mesh2d(mesh),
        // Vertex colors (white, with an opacity per state) multiply the atlas.
        MeshMaterial2d(materials.add(ColorMaterial {
            color: Color::WHITE,
            texture: Some(atlas),
            alpha_mode: AlphaMode2d::Blend,
            ..default()
        })),
        Transform::from_xyz(0.0, 0.0, layer::ANTS),
        // The mesh changes every frame: its bounding box computed at spawn is meaningless.
        NoFrustumCulling,
        Visibility::Hidden,
    ));
}

/// Draws the ants in the new colors.
pub(super) fn update_atlas(
    palette: Res<ActivePalette>,
    render: Res<RenderConfig>,
    material: Single<&MeshMaterial2d<ColorMaterial>, With<AntMesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    if !palette.is_changed() || palette.is_added() {
        return;
    }
    if let Some(mut material) = materials.get_mut(&material.0) {
        // A new image: the material would keep showing the old one if it only changed.
        let atlas = ant_atlas(colors(&palette), render.ant_sprite_pixels as usize);
        material.texture = Some(images.add(atlas));
    }
}

/// Clocks used to draw the ants.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Clocks<'w> {
    simulated: Res<'w, Time<Virtual>>,
    real: Res<'w, Time<Real>>,
    steps: Res<'w, Time<Fixed>>,
}

pub(super) fn update(
    sim: Res<Sim>,
    render: Res<RenderConfig>,
    view: Single<(&AntMesh, &mut Visibility)>,
    mut meshes: ResMut<Assets<Mesh>>,
    clocks: Clocks,
    focus: (Res<Followed>, Res<FollowConfig>),
    mut gait: Local<f64>,
) {
    let speed = sim.params().ants.speed;
    let walked = clocks.simulated.delta_secs_f64() * f64::from(speed / render.ant_stride);
    let most = clocks.real.delta_secs_f64() * f64::from(render.max_gait_rate);
    *gait += walked.min(most);
    // The simulation advances in steps: draw the ants between the last two.
    let fraction = clocks.steps.overstep_fraction();
    let (handle, mut visibility) = view.into_inner();
    let ants = sim.ants();
    if ants.iter().all(|a| a.state == AntState::Resting) {
        // Keep the last mesh (never empty) and hide it.
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    visibility.set_if_neq(Visibility::Inherited);
    let Some(mut mesh) = meshes.get_mut(&handle.0) else {
        return;
    };
    let side = quad_side(render.ant_length);
    let mut positions = Vec::with_capacity(ants.len() * 4);
    let mut uvs = Vec::with_capacity(ants.len() * 4);
    let mut colors = Vec::with_capacity(ants.len() * 4);
    let mut indices = Vec::with_capacity(ants.len() * 6);
    // The followed ant stands out: the others fade, and it is drawn over them.
    let (followed, follow) = focus;
    let star = followed.find(&sim).map(|ant| ant.id);
    let last = ants.iter().enumerate().filter(|(_, a)| Some(a.id) == star);
    let others = ants.iter().enumerate().filter(|(_, a)| Some(a.id) != star);
    for (index, ant) in others.chain(last) {
        if ant.state == AntState::Resting {
            continue;
        }
        // Drinking ants stand still.
        let gait = if ant.is_drinking() { 0.0 } else { *gait };
        let frame = walk_frame(gait, index);
        let row = usize::from(ant.state == AntState::Carrying);
        let (min, max) = frame_uv(frame, row);
        let opacity = if ant.state == AntState::Homing {
            render.homing_opacity
        } else {
            1.0
        };
        let opacity = match star {
            Some(id) if id == ant.id => 1.0,
            Some(_) => opacity * follow.others_opacity,
            None => opacity,
        };
        let (position, heading) = ant.pose_at(fraction);
        let first = positions.len() as u32;
        positions.extend(ant_quad(position, heading, side).map(|c| c.extend(0.0).to_array()));
        uvs.extend([
            [min.x, max.y],
            [max.x, max.y],
            [max.x, min.y],
            [min.x, min.y],
        ]);
        colors.extend([[1.0, 1.0, 1.0, opacity]; 4]);
        indices.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
}
