//! Geometry / collision tests (roadmap M1-15): sphere/sphere, point/sphere,
//! segment/sphere and point/plane distance. (Ray-vs-AABB/sphere live in
//! `picking.rs`.)

use crate::math::Vec3;

/// Do two spheres overlap?
pub fn sphere_sphere(c1: Vec3, r1: f32, c2: Vec3, r2: f32) -> bool {
    (c2 - c1).length() <= r1 + r2
}

/// Is `p` inside (or on) the sphere?
pub fn point_in_sphere(p: Vec3, center: Vec3, radius: f32) -> bool {
    (p - center).length() <= radius
}

/// Nearest hit parameter `t in [0,1]` of segment p0->p1 vs sphere, if any.
pub fn segment_sphere(p0: Vec3, p1: Vec3, center: Vec3, radius: f32) -> Option<f32> {
    let d = p1 - p0;
    let len2 = d.length_sq();
    if len2 < 1e-9 {
        return if point_in_sphere(p0, center, radius) {
            Some(0.0)
        } else {
            None
        };
    }
    let m = p0 - center;
    let b = m.dot(d);
    let c = m.dot(m) - radius * radius;
    let disc = b * b - len2 * c;
    if disc < 0.0 {
        return None;
    }
    let t = (-b - disc.sqrt()) / len2;
    if (0.0..=1.0).contains(&t) {
        Some(t)
    } else {
        None
    }
}

/// Signed distance from `p` to a plane (normal points to the positive side).
pub fn point_plane_distance(p: Vec3, plane_point: Vec3, normal: Vec3) -> f32 {
    (p - plane_point).dot(normal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spheres_overlap_and_separate() {
        assert!(sphere_sphere(
            Vec3::ZERO,
            1.0,
            Vec3::new(1.5, 0.0, 0.0),
            1.0
        ));
        assert!(!sphere_sphere(
            Vec3::ZERO,
            1.0,
            Vec3::new(5.0, 0.0, 0.0),
            1.0
        ));
    }

    #[test]
    fn segment_hits_sphere() {
        let hit = segment_sphere(
            Vec3::new(-5.0, 0.0, 0.0),
            Vec3::new(5.0, 0.0, 0.0),
            Vec3::ZERO,
            1.0,
        );
        assert!(hit.is_some(), "segment through origin must hit unit sphere");
    }
}
