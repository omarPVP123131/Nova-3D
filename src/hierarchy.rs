//! Transform hierarchy (roadmap M6-79): children inherit a parent's world
//! transform, composed with their own local transform.

use crate::ecs::{Entity, World};
use nova3d_math::Mat4;

/// Local transform relative to the parent (absolute if no parent).
#[derive(Clone, Debug, Default)]
pub struct Local(pub crate::Transform);

/// Resolved world matrix, written by `hierarchy_system`.
#[derive(Clone, Debug, Default)]
pub struct WorldTransform(pub Mat4);

/// Optional parent reference.
#[derive(Clone, Copy, Debug)]
pub struct Parent(pub Entity);

/// Resolve every `Local` into a `WorldTransform`, propagating parent transforms
/// across a bounded number of passes (supports finite-depth trees).
pub fn hierarchy_system(world: &mut World) {
    let entries: Vec<(Entity, Option<Entity>, Mat4)> = world
        .query::<Local>()
        .map(|(e, l)| (e, world.get::<Parent>(e).map(|p| p.0), l.0.to_matrix()))
        .collect();

    let mut world_mats: std::collections::HashMap<Entity, Mat4> = std::collections::HashMap::new();
    // Fixed-point: converge within `max_depth` passes.
    for _ in 0..16 {
        let mut changed = false;
        for &(e, parent, local) in &entries {
            let computed = match parent {
                None => local,
                Some(p) => match world_mats.get(&p) {
                    Some(pw) => pw.mul_mat(&local),
                    None => continue, // parent not resolved yet
                },
            };
            let entry = world_mats.entry(e).or_insert(local);
            if entry.m != computed.m {
                *entry = computed;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }

    for (e, m) in world_mats {
        world.insert(e, WorldTransform(m));
    }
}
