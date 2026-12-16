#![allow(clippy::all)]
//! Scene extras: BVH (M6-82), occlusion culling (M6-81),
//! world partition (M6-87), tessellation (M1-20).

use nova3d_math::Vec3;
use nova3d_core::mesh::Vertex;

// ---- BVH (M6-82) ----

#[derive(Clone, Debug)]
pub struct BvhNode {
    pub min: Vec3,
    pub max: Vec3,
    pub left: Option<Box<BvhNode>>,
    pub right: Option<Box<BvhNode>>,
    pub triangle_index: Option<usize>,
}

impl BvhNode {
    pub fn leaf(min: Vec3, max: Vec3, tri: usize) -> Self {
        Self {
            min,
            max,
            left: None,
            right: None,
            triangle_index: Some(tri),
        }
    }
    pub fn branch(min: Vec3, max: Vec3, l: BvhNode, r: BvhNode) -> Self {
        Self {
            min,
            max,
            left: Some(Box::new(l)),
            right: Some(Box::new(r)),
            triangle_index: None,
        }
    }
    /// Simple containment test: does a point fall inside this node's AABB?
    pub fn contains(&self, p: Vec3) -> bool {
        p.x >= self.min.x
            && p.x <= self.max.x
            && p.y >= self.min.y
            && p.y <= self.max.y
            && p.z >= self.min.z
            && p.z <= self.max.z
    }
}

/// Build a simple BVH from a list of triangle AABBs (midpoint split).
pub fn build_bvh(tri_aabbs: &[(Vec3, Vec3, usize)]) -> Option<BvhNode> {
    if tri_aabbs.is_empty() {
        return None;
    }
    if tri_aabbs.len() == 1 {
        let (mn, mx, idx) = tri_aabbs[0];
        return Some(BvhNode::leaf(mn, mx, idx));
    }
    let (global_min, global_max) = tri_aabbs.iter().fold(
        (
            Vec3::new(f32::INFINITY, f32::INFINITY, f32::INFINITY),
            Vec3::new(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY),
        ),
        |(mn, mx), (l, h, _)| (mn.min(*l), mx.max(*h)),
    );
    let mid = tri_aabbs.len() / 2;
    let left = build_bvh(&tri_aabbs[..mid])?;
    let right = build_bvh(&tri_aabbs[mid..])?;
    Some(BvhNode::branch(global_min, global_max, left, right))
}

// ---- Occlusion culling (M6-81) ----

/// Hierarchical-Z approximation: check if a depth value is occluded by
/// comparing against the maximum depth in a neighborhood.
pub fn is_occluded(depth_buffer: &[f32], width: u32, x: u32, y: u32, obj_depth: f32) -> bool {
    let mut max_depth = 0.0f32;
    let r = 2i32;
    for dy in -r..=r {
        for dx in -r..=r {
            let nx = x as i32 + dx as i32;
            let ny = y as i32 + dy as i32;
            if nx >= 0 && ny >= 0 && (nx as u32) < width {
                let idx = (ny as u32 * width + nx as u32) as usize;
                if let Some(&d) = depth_buffer.get(idx) {
                    max_depth = max_depth.max(d);
                }
            }
        }
    }
    obj_depth > max_depth
}

// ---- World partition (M6-87) ----

use std::collections::HashMap as StdMap;

#[derive(Clone, Debug, Default)]
pub struct WorldPartition {
    pub cell_size: f32,
    pub sectors: StdMap<(i32, i32), Vec<u32>>, // entity IDs by XZ sector
}

impl WorldPartition {
    pub fn new(cell_size: f32) -> Self {
        Self {
            cell_size,
            sectors: StdMap::new(),
        }
    }
    pub fn insert(&mut self, entity: u32, pos: Vec3) {
        let key = (
            (pos.x / self.cell_size).floor() as i32,
            (pos.z / self.cell_size).floor() as i32,
        );
        self.sectors.entry(key).or_default().push(entity);
    }
    pub fn query_sector(&self, cx: i32, cz: i32) -> &[u32] {
        self.sectors
            .get(&(cx, cz))
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }
}

// ---- Tessellation (M1-20) ----

/// Subdivide a triangle into `4^levels` sub-triangles (midpoint).
pub fn subdivide_triangle(
    v0: Vertex,
    v1: Vertex,
    v2: Vertex,
    levels: u32,
) -> Vec<(Vertex, Vertex, Vertex)> {
    if levels == 0 {
        return vec![(v0, v1, v2)];
    }
    let mid = |a: Vertex, b: Vertex| Vertex {
        position: (a.position + b.position) * 0.5,
        normal: ((a.normal + b.normal) * 0.5).normalize(),
        uv: a.uv.lerp(b.uv, 0.5),
    };
    let m01 = mid(v0, v1);
    let m12 = mid(v1, v2);
    let m20 = mid(v2, v0);
    let mut out = Vec::new();
    out.extend(subdivide_triangle(v0, m01, m20, levels - 1));
    out.extend(subdivide_triangle(m01, v1, m12, levels - 1));
    out.extend(subdivide_triangle(m20, m12, v2, levels - 1));
    out.extend(subdivide_triangle(m01, m12, m20, levels - 1));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bvh_contains_query() {
        let tris = vec![
            (Vec3::new(-1.0, -1.0, -1.0), Vec3::new(0.0, 0.0, 0.0), 0),
            (Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0), 1),
        ];
        let bvh = build_bvh(&tris).unwrap();
        assert!(bvh.contains(Vec3::new(0.5, 0.5, 0.5)));
    }

    #[test]
    fn occlusion_detected() {
        let depth = vec![0.3f32, 0.5, 0.7, 0.9];
        // obj at depth 0.95 behind existing geometry at ~0.9
        assert!(is_occluded(&depth, 2, 1, 0, 0.95));
        // obj at depth 0.1 in front
        assert!(!is_occluded(&depth, 2, 0, 0, 0.1));
    }

    #[test]
    fn world_partition_buckets() {
        let mut wp = WorldPartition::new(10.0);
        wp.insert(0, Vec3::new(5.0, 0.0, 5.0));
        wp.insert(1, Vec3::new(15.0, 0.0, 5.0));
        assert_eq!(wp.query_sector(0, 0), &[0]);
        assert_eq!(wp.query_sector(1, 0), &[1]);
    }

    #[test]
    fn tessellation_produces_4_subtriangles() {
        let v = Vertex::new(Vec3::ZERO, Vec3::UP, nova3d_math::Vec2::ZERO);
        let tris = subdivide_triangle(v, v, v, 1);
        assert_eq!(tris.len(), 4);
    }
}
