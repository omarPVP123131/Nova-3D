//! Bridge between the ECS [`World`] and the renderer — the "render system".
//!
//! Entities that carry a [`SceneObject`] component are turned into renderable
//! [`Object`]s each frame. (A future asset-handle system will avoid cloning the
//! meshes/materials here.)

use crate::ecs::World;
use crate::{Camera, Framebuffer, Material, Mesh, Object, Renderer, Scene};
use nova3d_math::Mat4;

/// A renderable entity: mesh + material + world transform.
pub struct SceneObject {
    pub mesh: Mesh,
    pub material: Material,
    pub transform: Mat4,
}

impl SceneObject {
    pub fn new(mesh: Mesh, material: Material) -> Self {
        Self {
            mesh,
            material,
            transform: Mat4::identity(),
        }
    }

    pub fn with_transform(mut self, transform: Mat4) -> Self {
        self.transform = transform;
        self
    }
}

/// Collect every entity with a [`SceneObject`] into a renderable [`Scene`].
pub fn scene_from_world(world: &World) -> Scene {
    let mut scene = Scene::new();
    for (_, obj) in world.query::<SceneObject>() {
        scene.add_object(
            Object::new(obj.mesh.clone(), obj.material.clone()).with_matrix(obj.transform),
        );
    }
    scene
}

/// Render every [`SceneObject`] in `world` with `camera`. Returns the framebuffer.
pub fn render_world(world: &World, renderer: &Renderer, camera: &Camera) -> Framebuffer {
    let scene = scene_from_world(world);
    renderer.render(&scene, camera)
}
