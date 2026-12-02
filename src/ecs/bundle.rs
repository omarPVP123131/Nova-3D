//! Bundles: spawn an entity with several components in one call.

use super::entity::Entity;
use super::storage::Component;
use super::world::World;

/// A group of components that can be inserted into a freshly-spawned entity.
pub trait Bundle {
    fn insert(self, world: &mut World, entity: Entity);
}

impl Bundle for () {
    fn insert(self, _world: &mut World, _entity: Entity) {}
}

macro_rules! impl_bundle {
    ($($T:ident),*) => {
        impl<$($T: Component),*> Bundle for ($($T,)*) {
            #[allow(non_snake_case)]
            fn insert(self, world: &mut World, entity: Entity) {
                let ($($T,)*) = self;
                $(
                    world.insert(entity, $T);
                )*
            }
        }
    };
}

impl_bundle!(A);
impl_bundle!(A, B);
impl_bundle!(A, B, C);
impl_bundle!(A, B, C, D);
impl_bundle!(A, B, C, D, E);
impl_bundle!(A, B, C, D, E, F);
