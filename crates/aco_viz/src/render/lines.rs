//! Batched thick lines in a single mesh.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

/// Accumulates quads (one per segment) with per-vertex colors.
#[derive(Debug, Default)]
pub struct LineBatch {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl LineBatch {
    /// Adds a segment from `a` to `b`, `width` pixels thick.
    pub fn push(&mut self, a: Vec2, b: Vec2, width: f32, color: Color) {
        let direction = (b - a).normalize_or_zero();
        let offset = direction.perp() * (width / 2.0);
        let base = u32::try_from(self.positions.len()).expect("line batch exceeds u32 vertices");
        for corner in [a + offset, a - offset, b - offset, b + offset] {
            self.positions.push([corner.x, corner.y, 0.0]);
        }
        let rgba = color.to_linear().to_f32_array();
        self.colors.extend([rgba; 4]);
        self.indices
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    /// Whether no segment was added.
    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    /// Builds an empty mesh ready to receive batches.
    pub fn empty_mesh() -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        LineBatch::default().write_to(&mut mesh);
        mesh
    }

    /// Replaces the geometry of `mesh` with this batch.
    pub fn write_to(self, mesh: &mut Mesh) {
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.colors);
        mesh.insert_indices(Indices::U32(self.indices));
    }
}
