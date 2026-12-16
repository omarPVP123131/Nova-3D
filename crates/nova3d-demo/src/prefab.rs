//! Prefabs (roadmap M5-76): a reusable entity template, instantiable many times.

use nova3d::ecs::{Entity, World};

type Spawner = Box<dyn Fn(&mut World, Entity)>;

/// A prefab holds a spawn closure that attaches components to a fresh entity.
pub struct Prefab {
    spawn: Spawner,
}

impl Prefab {
    pub fn new<F: Fn(&mut World, Entity) + 'static>(spawn: F) -> Self {
        Self {
            spawn: Box::new(spawn),
        }
    }

    /// Spawn a new entity from this template and return its handle.
    pub fn instantiate(&self, world: &mut World) -> Entity {
        let e = world.spawn_empty();
        (self.spawn)(world, e);
        e
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Transform;
    use nova3d::serialize::Name;
    use nova3d_math::Vec3;

    #[test]
    fn instantiates_many() {
        let prefab = Prefab::new(|w, e| {
            w.insert(e, Name("unit".into()));
            w.insert(e, Transform::at(Vec3::ZERO));
        });
        let mut w = World::new();
        for _ in 0..3 {
            prefab.instantiate(&mut w);
        }
        assert_eq!(w.query::<Name>().count(), 3);
    }
}
