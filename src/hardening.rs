//! Hardening / graceful degradation tests (roadmap M15-197): verify the engine
//! never panics on edge-case inputs (empty scenes, degenerate meshes, missing
//! resources). These are inline tests that exercise the renderer and ECS.

#[cfg(test)]
mod tests {
    use nova3d_math::Vec3;
    use nova3d_core::primitives;
    use crate::{Camera, Material, Object, Renderer, Scene, Transform, World};

    #[test]
    fn empty_scene_renders_without_panic() {
        let scene = Scene::new();
        let cam = Camera::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, 1.0, 1.0);
        let r = Renderer::new(16, 12);
        let fb = r.render(&scene, &cam);
        assert_eq!(fb.width, 16);
    }

    #[test]
    fn degenerate_mesh_renders_without_panic() {
        let mut scene = Scene::new();
        let mesh = primitives::cube(0.0); // zero-size
        scene.add_object(Object::new(mesh, Material::default()));
        let cam = Camera::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, 1.0, 1.0);
        let r = Renderer::new(16, 12);
        let _ = r.render(&scene, &cam);
    }

    #[test]
    fn empty_world_works_without_panic() {
        let mut w = World::new();
        w.spawn((crate::Transform::default(),));
        assert_eq!(w.entity_count(), 1);
    }

    #[test]
    fn negative_scale_object_renders() {
        let mut scene = Scene::new();
        let mesh = primitives::sphere(1.0, 8, 4);
        let t = Transform::default().with_scale(Vec3::new(-1.0, 1.0, 1.0));
        scene.add_object(Object::new(mesh, Material::default()).with_transform(&t));
        let cam = Camera::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, 1.0, 1.0);
        let r = Renderer::new(16, 12);
        let _ = r.render(&scene, &cam);
    }
}
