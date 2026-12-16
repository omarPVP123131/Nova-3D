//! Static batching (roadmap M12-171): merge multiple meshes sharing a material
//! into one draw call.

use nova3d_core::mesh::Mesh;

/// Concatenate `meshes` into a single mesh, re-indexing.
pub fn batch(meshes: &[Mesh]) -> Mesh {
    let mut verts = Vec::new();
    let mut indices = Vec::new();
    for m in meshes {
        let base = verts.len() as u32;
        verts.extend_from_slice(&m.vertices);
        for &i in &m.indices {
            indices.push(i + base);
        }
    }
    Mesh::new(verts, indices)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nova3d_core::primitives;

    #[test]
    fn batch_preserves_triangle_count() {
        let a = primitives::cube(1.0);
        let b = primitives::cube(1.0);
        let merged = batch(&[a.clone(), b.clone()]);
        assert_eq!(
            merged.triangle_count(),
            a.triangle_count() + b.triangle_count()
        );
    }

    #[test]
    fn batch_indices_in_bounds() {
        let merged = batch(&[primitives::cube(1.0), primitives::cube(2.0)]);
        for &i in &merged.indices {
            assert!((i as usize) < merged.vertices.len());
        }
    }
}
