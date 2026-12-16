//! Frustum culling (roadmap M6-80). Skip objects whose world-space AABB lies
//! fully outside the camera frustum — a big visibility/perf win that must not
//! change a single visible pixel (so the golden hash is preserved).

use nova3d_math::{Mat4, Vec3, Vec4};

/// World-space AABB of a mesh after `model` — **zero allocation** version.
pub fn mesh_aabb_world(mesh: &nova3d_core::mesh::Mesh, model: &Mat4) -> (Vec3, Vec3) {
    let mut min = Vec3::new(f32::INFINITY, f32::INFINITY, f32::INFINITY);
    let mut max = Vec3::new(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
    for v in &mesh.vertices {
        let w = model.transform_point(v.position);
        min = min.min(w);
        max = max.max(w);
    }
    if !min.x.is_finite() {
        return (Vec3::ZERO, Vec3::ZERO);
    }
    (min, max)
}

/// World-space AABB of a mesh after `model`.
pub fn mesh_world_aabb(positions: &[Vec3], model: &Mat4) -> (Vec3, Vec3) {
    let mut min = Vec3::new(f32::INFINITY, f32::INFINITY, f32::INFINITY);
    let mut max = Vec3::new(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
    for &p in positions {
        let w = model.transform_point(p);
        min = min.min(w);
        max = max.max(w);
    }
    // Degenerate (empty) -> a zero-size box at origin.
    if !min.x.is_finite() {
        return (Vec3::ZERO, Vec3::ZERO);
    }
    (min, max)
}

/// Extract the six frustum planes from a row-major view-projection matrix.
/// Each plane `(a, b, c, d)` satisfies `a*x + b*y + c*z + d >= 0` inside.
fn frustum_planes(vp: &Mat4) -> [Vec4; 6] {
    let m = vp.m;
    let row_x = Vec4::new(m[0], m[1], m[2], m[3]);
    let row_y = Vec4::new(m[4], m[5], m[6], m[7]);
    let row_z = Vec4::new(m[8], m[9], m[10], m[11]);
    let row_w = Vec4::new(m[12], m[13], m[14], m[15]);
    [
        row_w + row_x, // left
        row_w - row_x, // right
        row_w + row_y, // bottom
        row_w - row_y, // top
        row_w + row_z, // near
        row_w - row_z, // far
    ]
}

/// Returns `true` if the AABB is fully outside the frustum (safe to cull).
pub fn is_outside_frustum(vp: &Mat4, min: Vec3, max: Vec3) -> bool {
    let planes = frustum_planes(vp);
    for p in planes {
        // The AABB vertex most aligned with the plane normal.
        let px = if p.x >= 0.0 { max.x } else { min.x };
        let py = if p.y >= 0.0 { max.y } else { min.y };
        let pz = if p.z >= 0.0 { max.z } else { min.z };
        // p.w is the constant term (w coordinate is 1 for points).
        if p.x * px + p.y * py + p.z * pz + p.w < 0.0 {
            return true; // even the nearest corner is outside this plane
        }
    }
    false
}
