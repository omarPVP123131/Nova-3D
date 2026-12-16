//! Headless scene editor / inspector (roadmap M11-149): textual scene and world
//! inspection without a GUI window.

use nova3d::ecs::World;
use nova3d_scene::scene::Scene;

/// Produce a textual summary of a scene.
pub fn inspect_scene(scene: &Scene) -> String {
    let tris: usize = scene.objects.iter().map(|o| o.mesh.triangle_count()).sum();
    format!(
        "Scene: {} objects | {} triangles | {} lights | bg {:?}",
        scene.objects.len(),
        tris,
        scene.lights.len(),
        scene.background,
    )
}

/// Produce a textual summary of an ECS world.
pub fn inspect_world(world: &World) -> String {
    nova3d::diagnostics::world_summary(world)
}

/// List all entities with their transform (if any).
pub fn list_entities(world: &World) -> Vec<String> {
    world
        .entities()
        .map(|e| {
            let pos = world
                .get::<crate::Transform>(e)
                .map(|t| format!("{:?}", t.position))
                .unwrap_or_else(|| "—".into());
            format!("  entity {} at {}", e.id, pos)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use nova3d::showcase::showcase_scene;

    #[test]
    fn inspects_showcase() {
        let (scene, _) = showcase_scene(4.0 / 3.0);
        let s = inspect_scene(&scene);
        assert!(s.contains("objects"));
        assert!(s.contains("triangles"));
    }
}
