//! Near/far frustum clipping in homogeneous clip space (Sutherland–Hodgman).
//!
//! We clip *before* the perspective divide so geometry that crosses the near
//! plane is split cleanly — no "stretched to infinity" artifacts.

use nova3d_core::color::Color;
use nova3d_math::{Vec2, Vec3, Vec4};

/// A vertex carrying everything the rasterizer/fragment stages need, in clip
/// space (so it can be clipped before the perspective divide).
#[derive(Clone, Copy, Debug)]
pub struct ClipVertex {
    pub clip: Vec4,
    pub world_pos: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
    pub color: Color,
}

impl ClipVertex {
    /// Linearly interpolate between two clip vertices by `t` in `[0, 1]`.
    pub fn lerp(&self, other: &Self, t: f32) -> Self {
        Self {
            clip: self.clip.lerp(other.clip, t),
            world_pos: self.world_pos.lerp(other.world_pos, t),
            normal: self.normal.lerp(other.normal, t),
            uv: self.uv.lerp(other.uv, t),
            color: self.color.lerp(other.color, t),
        }
    }
}

/// Signed distance of a clip-space point to frustum plane `plane`.
/// Inside the frustum is the region where all six are >= 0.
#[inline]
fn plane_dist(plane: usize, c: Vec4) -> f32 {
    match plane {
        0 => c.w + c.x, // left:   x >= -w
        1 => c.w - c.x, // right:  x <=  w
        2 => c.w + c.y, // bottom: y >= -w
        3 => c.w - c.y, // top:    y <=  w
        4 => c.w + c.z, // near:   z >= -w
        5 => c.w - c.z, // far:    z <=  w
        _ => unreachable!(),
    }
}

/// True only when all three vertices are inside all six clip planes.
/// The all-inside path preserves vertex order and needs no polygon allocation.
#[inline]
pub(crate) fn triangle_fully_inside(a: &ClipVertex, b: &ClipVertex, c: &ClipVertex) -> bool {
    (0..6).all(|plane| {
        plane_dist(plane, a.clip) >= 0.0
            && plane_dist(plane, b.clip) >= 0.0
            && plane_dist(plane, c.clip) >= 0.0
    })
}

/// Clip a triangle (3 vertices) against the full view frustum.
/// Returns the resulting convex polygon (0, 3, or more vertices); the caller
/// fan-triangulates it.
pub fn clip_triangle(v0: ClipVertex, v1: ClipVertex, v2: ClipVertex) -> Vec<ClipVertex> {
    let mut polygon = vec![v0, v1, v2];

    for plane in 0..6 {
        if polygon.is_empty() {
            break;
        }
        let mut output = Vec::with_capacity(polygon.len() + 1);
        let n = polygon.len();
        for i in 0..n {
            let cur = polygon[i];
            let next = polygon[(i + 1) % n];
            let dc = plane_dist(plane, cur.clip);
            let dn = plane_dist(plane, next.clip);
            let cur_in = dc >= 0.0;
            let next_in = dn >= 0.0;

            if cur_in {
                output.push(cur);
            }
            if cur_in != next_in {
                let t = dc / (dc - dn);
                output.push(cur.lerp(&next, t));
            }
        }
        polygon = output;
    }
    polygon
}

#[cfg(test)]
mod fast_path_tests {
    use super::*;
    #[test]
    fn fully_inside_matches_clipper_including_boundaries() {
        let make = |x, y, z, w| ClipVertex {
            clip: Vec4::new(x, y, z, w),
            world_pos: Vec3::new(x, y, z),
            normal: Vec3::new(0.0, 1.0, 0.0),
            uv: Vec2::new(x, y),
            color: Color::WHITE,
        };
        let samples = [
            make(0.0, 0.0, 0.0, 1.0),
            make(1.0, -1.0, 1.0, 1.0),
            make(-1.0, 1.0, -1.0, 1.0),
            make(2.0, 0.0, 0.0, 1.0),
            make(0.0, 0.0, 0.0, -1.0),
            make(f32::NAN, 0.0, 0.0, 1.0),
        ];
        for a in samples {
            for b in samples {
                for c in samples {
                    if triangle_fully_inside(&a, &b, &c) {
                        let clipped = clip_triangle(a, b, c);
                        assert_eq!(format!("{:?}", clipped), format!("{:?}", vec![a, b, c]));
                    }
                }
            }
        }
        assert!(!triangle_fully_inside(
            &samples[0],
            &samples[1],
            &samples[3]
        ));
        assert!(!triangle_fully_inside(
            &samples[0],
            &samples[1],
            &samples[5]
        ));
    }
}
