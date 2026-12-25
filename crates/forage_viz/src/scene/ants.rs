//! All ants in one mesh of small triangles, rebuilt every frame.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use forage_core::AntState;

use super::layer;
use super::palette::ActivePalette;
use crate::config::RenderConfig;
use crate::simulation::Sim;

/// Corners of an ant drawn as a triangle centred on `position`, pointing along `heading`.
pub fn ant_triangle(position: Vec2, heading: f32, length: f32, width: f32) -> [Vec2; 3] {
    let forward = Vec2::from_angle(heading);
    let side = forward.perp() * (width / 2.0);
    let tail = position - forward * (length / 2.0);
    [
        position + forward * (length / 2.0),
        tail + side,
        tail - side,
    ]
}

#[derive(Component)]
pub(super) struct AntMesh(Handle<Mesh>);

pub(super) fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    // Starts as one degenerate triangle: the renderer rejects meshes without vertices.
    let mesh = meshes.add(
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; 3])
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32; 4]; 3]),
    );
    commands.spawn((
        AntMesh(mesh.clone()),
        Mesh2d(mesh),
        // Vertex colors are multiplied by the material color.
        MeshMaterial2d(materials.add(super::shapes::vertex_color_material())),
        Transform::from_xyz(0.0, 0.0, layer::ANTS),
        // The mesh changes every frame: its bounding box computed at spawn is meaningless.
        NoFrustumCulling,
        Visibility::Hidden,
    ));
}

pub(super) fn update(
    sim: Res<Sim>,
    palette: Res<ActivePalette>,
    render: Res<RenderConfig>,
    view: Single<(&AntMesh, &mut Visibility)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let (handle, mut visibility) = view.into_inner();
    let ants = sim.ants();
    if ants.is_empty() {
        // Keep the last mesh (never empty) and hide it.
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    visibility.set_if_neq(Visibility::Inherited);
    let Some(mut mesh) = meshes.get_mut(&handle.0) else {
        return;
    };
    let color = |state| {
        // Sprites arrive in the next PR; until then the state shows as a tint.
        let color = match state {
            AntState::Searching => Color::from(palette.palette.ants),
            AntState::Carrying => Color::from(palette.palette.food),
            AntState::Homing => Color::from(palette.palette.ants).with_alpha(0.6),
        };
        LinearRgba::from(color).to_f32_array()
    };
    let mut positions = Vec::with_capacity(ants.len() * 3);
    let mut colors = Vec::with_capacity(ants.len() * 3);
    for ant in ants {
        let corners = ant_triangle(
            ant.position,
            ant.heading,
            render.ant_length,
            render.ant_width,
        );
        positions.extend(corners.map(|c| c.extend(0.0).to_array()));
        colors.extend([color(ant.state); 3]);
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
}
