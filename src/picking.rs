//! Picking / raycasting (roadmap M6-88): screen-to-world rays and ray-vs-AABB
//! / ray-vs-sphere intersection for object selection.

use nova3d_math::{Mat4, Vec3, Vec4};

/// Unproject a screen pixel to a world-space ray (origin, normalized direction).
pub fn screen_to_ray(vp: &Mat4, x: f32, y: f32, width: f32, height: f32) -> Option<(Vec3, Vec3)> {
    let inv = vp.invert()?;
    let ndc_x = 2.0 * x / width - 1.0;
    let ndc_y = 1.0 - 2.0 * y / height;

    let unproj = |z: f32| -> Vec3 {
        let c = inv.transform_vec4(Vec4::new(ndc_x, ndc_y, z, 1.0));
        c.persp_div()
    };
    let near = unproj(-1.0);
    let far = unproj(1.0);
    let dir = (far - near).normalize();
    Some((near, dir))
}

/// Ray vs AABB (slab method). Returns the hit distance, or `None`.
pub fn ray_aabb(origin: Vec3, dir: Vec3, min: Vec3, max: Vec3) -> Option<f32> {
    fn slab(o: f32, d: f32, lo: f32, hi: f32) -> (f32, f32) {
        if d.abs() < 1e-9 {
            // Parallel to this slab.
            if o < lo || o > hi {
                (1.0, -1.0) // always outside -> no hit
            } else {
                (f32::NEG_INFINITY, f32::INFINITY)
            }
        } else {
            let inv = 1.0 / d;
            let t1 = (lo - o) * inv;
            let t2 = (hi - o) * inv;
            (t1.min(t2), t1.max(t2))
        }
    }
    let (tx1, tx2) = slab(origin.x, dir.x, min.x, max.x);
    let (ty1, ty2) = slab(origin.y, dir.y, min.y, max.y);
    let (tz1, tz2) = slab(origin.z, dir.z, min.z, max.z);
    let tmin = tx1.max(ty1).max(tz1);
    let tmax = tx2.min(ty2).min(tz2);
    if tmax >= tmin && tmax >= 0.0 {
        Some(tmin.max(0.0))
    } else {
        None
    }
}

/// Ray vs sphere. Returns the nearest hit distance, or `None`.
pub fn ray_sphere(origin: Vec3, dir: Vec3, center: Vec3, radius: f32) -> Option<f32> {
    let oc = origin - center;
    let b = oc.dot(dir);
    let c = oc.dot(oc) - radius * radius;
    let h = b * b - c;
    if h < 0.0 {
        return None;
    }
    let t = -b - h.sqrt();
    if t >= 0.0 {
        Some(t)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ray_hits_box_in_front() {
        let hit = ray_aabb(
            Vec3::new(0.0, 0.0, 5.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(-1.0, -1.0, -1.0),
            Vec3::new(1.0, 1.0, 1.0),
        );
        assert!(hit.is_some(), "ray should hit the box");
    }

    #[test]
    fn ray_misses_box() {
        let hit = ray_aabb(
            Vec3::new(10.0, 10.0, 5.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(-1.0, -1.0, -1.0),
            Vec3::new(1.0, 1.0, 1.0),
        );
        assert!(hit.is_none(), "ray should miss the box");
    }

    #[test]
    fn ray_hits_sphere() {
        let hit = ray_sphere(
            Vec3::new(0.0, 0.0, 5.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::ZERO,
            1.0,
        );
        assert!(hit.unwrap() > 3.0 && hit.unwrap() < 5.0);
    }
}
