//! Deduplication (roadmap M12-172): detect identical meshes by hash to avoid
//! storing duplicates.

use nova3d_core::mesh::Mesh;
use std::collections::HashMap;

/// A registry that de-duplicates meshes by a content hash.
pub struct MeshDedup {
    table: HashMap<u64, Mesh>,
}

impl MeshDedup {
    pub fn new() -> Self {
        Self {
            table: HashMap::new(),
        }
    }

    fn hash(mesh: &Mesh) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for v in &mesh.vertices {
            for &f in &[v.position.x, v.position.y, v.position.z] {
                h = (h ^ f.to_bits() as u64).wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        for &i in &mesh.indices {
            h = (h ^ i as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
        h
    }

    /// Insert a mesh; returns a hash key. Identical meshes share one entry.
    pub fn insert(&mut self, mesh: Mesh) -> u64 {
        let h = Self::hash(&mesh);
        self.table.entry(h).or_insert(mesh);
        h
    }

    pub fn get(&self, hash: u64) -> Option<&Mesh> {
        self.table.get(&hash)
    }

    pub fn unique_count(&self) -> usize {
        self.table.len()
    }
}

impl Default for MeshDedup {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nova3d_core::primitives;

    #[test]
    fn dedups_identical_meshes() {
        let mut d = MeshDedup::new();
        let h0 = d.insert(primitives::cube(1.0));
        let h1 = d.insert(primitives::cube(1.0)); // identical
        let h2 = d.insert(primitives::sphere(1.0, 8, 4)); // different
        assert_eq!(h0, h1, "identical meshes must hash equal");
        assert_ne!(h0, h2);
        assert_eq!(d.unique_count(), 2);
    }
}
