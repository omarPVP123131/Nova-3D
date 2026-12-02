//! Spatial hash grid (roadmap M1-18): bucket entities by cell for fast
//! neighborhood queries (broadphase, spatial audio, influence maps).

use crate::math::Vec3;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct SpatialHash {
    pub cell_size: f32,
    buckets: HashMap<(i32, i32, i32), Vec<u32>>,
}

impl SpatialHash {
    pub fn new(cell_size: f32) -> Self {
        Self {
            cell_size: cell_size.max(1e-6),
            buckets: HashMap::new(),
        }
    }

    fn key(&self, p: Vec3) -> (i32, i32, i32) {
        (
            (p.x / self.cell_size).floor() as i32,
            (p.y / self.cell_size).floor() as i32,
            (p.z / self.cell_size).floor() as i32,
        )
    }

    pub fn insert(&mut self, id: u32, pos: Vec3) {
        self.buckets.entry(self.key(pos)).or_default().push(id);
    }

    pub fn clear(&mut self) {
        self.buckets.clear();
    }

    /// All ids within `radius` of `center` (checks the 3x3x3 neighborhood).
    pub fn query_radius(&self, center: Vec3, radius: f32) -> Vec<u32> {
        let mut out = Vec::new();
        let (cx, cy, cz) = self.key(center);
        let span = (radius / self.cell_size).ceil() as i32;
        for dx in -span..=span {
            for dy in -span..=span {
                for dz in -span..=span {
                    if let Some(ids) = self.buckets.get(&(cx + dx, cy + dy, cz + dz)) {
                        out.extend_from_slice(ids);
                    }
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_finds_nearby() {
        let mut h = SpatialHash::new(2.0);
        h.insert(1, Vec3::new(0.0, 0.0, 0.0));
        h.insert(2, Vec3::new(1.0, 0.0, 0.0));
        h.insert(3, Vec3::new(50.0, 0.0, 0.0)); // far away
        let near = h.query_radius(Vec3::ZERO, 5.0);
        assert!(near.contains(&1) && near.contains(&2));
        assert!(!near.contains(&3));
    }
}
