//! Frustum culling tests (M6-80).

use nova3d::math::{Mat4, Vec3};
use nova3d::primitives;
use nova3d::{is_outside_frustum, mesh_world_aabb, Camera};

fn cam() -> Camera {
    Camera::new(
        Vec3::new(0.0, 0.0, 5.0),
        Vec3::ZERO,
        60.0_f32.to_radians(),
        1.0,
    )
}

#[test]
fn object_in_front_is_visible() {
    let vp = cam().view_projection();
    let pts = [Vec3::new(-0.5, -0.5, -0.5), Vec3::new(0.5, 0.5, 0.5)];
    let (min, max) = mesh_world_aabb(&pts, &Mat4::identity());
    assert!(!is_outside_frustum(&vp, min, max));
}

#[test]
fn object_behind_camera_is_culled() {
    let vp = cam().view_projection();
    let pts = [Vec3::new(-0.5, -0.5, 19.5), Vec3::new(0.5, 0.5, 20.5)];
    let (min, max) = mesh_world_aabb(&pts, &Mat4::identity());
    assert!(is_outside_frustum(&vp, min, max));
}

#[test]
fn world_aabb_respects_transform() {
    let cube: Vec<Vec3> = primitives::cube(2.0)
        .vertices
        .iter()
        .map(|v| v.position)
        .collect();
    let (min, max) = mesh_world_aabb(&cube, &Mat4::translation(Vec3::new(10.0, 0.0, 0.0)));
    assert_eq!(min, Vec3::new(9.0, -1.0, -1.0));
    assert_eq!(max, Vec3::new(11.0, 1.0, 1.0));
}
