//! The `World`: entities, component storages and resources, plus the query API.

use std::any::{Any, TypeId};
use std::collections::HashMap;

use super::bundle::Bundle;
use super::entity::{Entities, Entity};
use super::query::{comp_iter, empty_parts, CompIter, CompIterMut, Join2Iter};
use super::storage::{Component, ComponentStorage, ErasedStorage};

type StorageMap = HashMap<TypeId, Box<dyn ErasedStorage>>;

/// Get-or-create a typed storage from the map (borrows only the map).
fn ensure_storage<T: Component>(map: &mut StorageMap) -> &mut ComponentStorage<T> {
    map.entry(TypeId::of::<T>())
        .or_insert_with(|| Box::new(ComponentStorage::<T>::new()))
        .as_any_mut()
        .downcast_mut::<ComponentStorage<T>>()
        .expect("storage type mismatch")
}

/// An ECS world owns entity lifecycle and component storage.
/// Entity allocation is intentionally private so that despawning cannot bypass
/// component cleanup. Use [`World::spawn_empty`] and [`World::despawn`].
///
/// ```compile_fail
/// let mut world = nova3d::ecs::World::new();
/// let entity = world.spawn_empty();
/// world.entities.despawn(entity); // bypasses cleanup; field is private
/// ```
pub struct World {
    entities: Entities,
    storages: StorageMap,
    resources: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

impl World {
    pub fn new() -> Self {
        Self {
            entities: Entities::new(),
            storages: HashMap::new(),
            resources: HashMap::new(),
        }
    }

    // ---- entity lifecycle ------------------------------------------------

    /// Spawn an entity with no components. Attach them using `insert`.
    pub fn spawn_empty(&mut self) -> Entity {
        self.entities.spawn()
    }

    /// Returns whether the exact generational handle is still alive.
    pub fn is_alive(&self, e: Entity) -> bool {
        self.entities.is_alive(e)
    }

    /// Spawn an entity and attach a bundle of components.
    pub fn spawn<B: Bundle>(&mut self, bundle: B) -> Entity {
        let e = self.entities.spawn();
        bundle.insert(self, e);
        e
    }

    /// Spawn an entity with a single component.
    pub fn spawn_one<T: Component>(&mut self, comp: T) -> Entity {
        let e = self.entities.spawn();
        self.insert(e, comp);
        e
    }

    pub fn despawn(&mut self, e: Entity) -> bool {
        if self.entities.despawn(e) {
            for s in self.storages.values_mut() {
                s.remove(e.id);
            }
            true
        } else {
            false
        }
    }

    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }

    /// Number of distinct component types currently stored.
    pub fn storage_count(&self) -> usize {
        self.storages.len()
    }

    /// Total components across all storages.
    pub fn total_components(&self) -> usize {
        self.storages.values().map(|s| s.len()).sum()
    }

    pub fn entities(&self) -> impl Iterator<Item = Entity> + '_ {
        self.entities.iter()
    }

    // ---- component access ------------------------------------------------

    pub fn insert<T: Component>(&mut self, e: Entity, comp: T) {
        if !self.entities.is_alive(e) {
            return;
        }
        ensure_storage::<T>(&mut self.storages).insert(e.id, comp);
    }

    pub fn get<T: Component>(&self, e: Entity) -> Option<&T> {
        if !self.entities.is_alive(e) {
            return None;
        }
        self.storages
            .get(&TypeId::of::<T>())
            .and_then(|b| b.as_any().downcast_ref::<ComponentStorage<T>>())
            .and_then(|s| s.get(e.id))
    }

    pub fn get_mut<T: Component>(&mut self, e: Entity) -> Option<&mut T> {
        if !self.entities.is_alive(e) {
            return None;
        }
        self.storages
            .get_mut(&TypeId::of::<T>())
            .and_then(|b| b.as_any_mut().downcast_mut::<ComponentStorage<T>>())
            .and_then(|s| s.get_mut(e.id))
    }

    pub fn remove<T: Component>(&mut self, e: Entity) -> Option<T> {
        if !self.entities.is_alive(e) {
            return None;
        }
        self.storages
            .get_mut(&TypeId::of::<T>())
            .and_then(|b| b.as_any_mut().downcast_mut::<ComponentStorage<T>>())
            .and_then(|s| s.remove(e.id))
    }

    pub fn has<T: Component>(&self, e: Entity) -> bool {
        if !self.entities.is_alive(e) {
            return false;
        }
        self.storages
            .get(&TypeId::of::<T>())
            .and_then(|b| b.as_any().downcast_ref::<ComponentStorage<T>>())
            .is_some_and(|s| s.contains(e.id))
    }

    // ---- queries ---------------------------------------------------------

    /// Iterate `(Entity, &T)`.
    pub fn query<T: Component>(&self) -> CompIter<'_, T> {
        let gens = self.entities.generations();
        let (ids, data) = match self.storages.get(&TypeId::of::<T>()) {
            Some(b) => match b.as_any().downcast_ref::<ComponentStorage<T>>() {
                Some(s) => (s.dense.as_slice(), s.data.as_slice()),
                None => empty_parts::<T>(),
            },
            None => empty_parts::<T>(),
        };
        comp_iter(ids, data, gens)
    }

    /// Iterate `(Entity, &mut T)`.
    pub fn query_mut<T: Component>(&mut self) -> CompIterMut<'_, T> {
        let gens = self.entities.generations();
        let s = ensure_storage::<T>(&mut self.storages);
        CompIterMut {
            ids: s.dense.iter(),
            data: s.data.iter_mut(),
            gens,
        }
    }

    /// Iterate `(Entity, &A, &B)` over entities with both components.
    pub fn query2<A: Component, B: Component>(&self) -> Join2Iter<'_, A, B> {
        let gens = self.entities.generations();
        let (ids, data, b) = match self.storages.get(&TypeId::of::<A>()) {
            Some(boxed) => match boxed.as_any().downcast_ref::<ComponentStorage<A>>() {
                Some(s) => (
                    s.dense.as_slice(),
                    s.data.as_slice(),
                    self.storages
                        .get(&TypeId::of::<B>())
                        .and_then(|x| x.as_any().downcast_ref::<ComponentStorage<B>>()),
                ),
                None => (empty_parts::<A>().0, empty_parts::<A>().1, None),
            },
            None => (empty_parts::<A>().0, empty_parts::<A>().1, None),
        };
        Join2Iter {
            ids,
            data,
            i: 0,
            b,
            gens,
        }
    }

    /// Run `f` for every entity that has both `A` and `B`, with both mutable.
    /// Workhorse for systems like movement `(Position, Velocity)`.
    pub fn for_each2_mut<A: Component, B: Component>(
        &mut self,
        mut f: impl FnMut(Entity, &mut A, &mut B),
    ) {
        if TypeId::of::<A>() == TypeId::of::<B>() {
            return; // same type twice would alias; no-op for safety
        }
        ensure_storage::<A>(&mut self.storages);
        ensure_storage::<B>(&mut self.storages);

        let gens = self.entities.generations();
        // Distinct TypeIds have been checked above; the standard library checks
        // disjointness and returns independent mutable borrows without unsafe.
        let [a_entry, b_entry] = self
            .storages
            .get_disjoint_mut([&TypeId::of::<A>(), &TypeId::of::<B>()]);
        let a = a_entry
            .expect("A storage must exist")
            .as_any_mut()
            .downcast_mut::<ComponentStorage<A>>()
            .expect("storage type mismatch");
        let b = b_entry
            .expect("B storage must exist")
            .as_any_mut()
            .downcast_mut::<ComponentStorage<B>>()
            .expect("storage type mismatch");
        for (i, &id) in a.dense.iter().enumerate() {
            if let Some(bb) = b.get_mut(id) {
                f(
                    Entity {
                        id,
                        gen: gens[id as usize],
                    },
                    &mut a.data[i],
                    bb,
                );
            }
        }
    }

    // ---- resources -------------------------------------------------------

    pub fn insert_resource<R: 'static + Send + Sync>(&mut self, r: R) {
        self.resources.insert(TypeId::of::<R>(), Box::new(r));
    }

    pub fn resource<R: 'static + Send + Sync>(&self) -> Option<&R> {
        self.resources
            .get(&TypeId::of::<R>())
            .and_then(|b| b.downcast_ref::<R>())
    }

    pub fn resource_mut<R: 'static + Send + Sync>(&mut self) -> Option<&mut R> {
        self.resources
            .get_mut(&TypeId::of::<R>())
            .and_then(|b| b.downcast_mut::<R>())
    }

    pub fn remove_resource<R: 'static + Send + Sync>(&mut self) -> Option<R> {
        self.resources
            .remove(&TypeId::of::<R>())
            .and_then(|b| b.downcast::<R>().ok())
            .map(|b| *b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq)]
    struct Pos(f32, f32);
    #[derive(Debug, PartialEq)]
    struct Vel(f32, f32);
    #[derive(Debug, PartialEq)]
    struct Tag;

    #[test]
    fn spawn_and_get() {
        let mut w = World::new();
        let e = w.spawn((Pos(1.0, 2.0), Vel(3.0, 4.0)));
        assert_eq!(w.get::<Pos>(e), Some(&Pos(1.0, 2.0)));
        assert_eq!(w.get::<Vel>(e), Some(&Vel(3.0, 4.0)));
    }

    #[test]
    fn queries_join() {
        let mut w = World::new();
        w.spawn((Pos(0.0, 0.0), Vel(1.0, 1.0)));
        w.spawn((Pos(0.0, 0.0),));
        w.spawn((Pos(0.0, 0.0), Vel(2.0, 2.0), Tag));

        assert_eq!(w.query::<Pos>().count(), 3);
        assert_eq!(w.query2::<Pos, Vel>().count(), 2);
        assert_eq!(w.query::<Tag>().count(), 1);
    }

    #[test]
    fn mutable_join_updates() {
        let mut w = World::new();
        for _ in 0..1000 {
            w.spawn((Pos(0.0, 0.0), Vel(1.0, 1.0)));
        }
        w.for_each2_mut::<Pos, Vel>(|_, p, v| {
            p.0 += v.0;
            p.1 += v.1;
        });
        let first = w.query2::<Pos, Vel>().next().unwrap();
        assert_eq!(first.1, &Pos(1.0, 1.0));
    }

    #[test]
    fn despawn_removes_components() {
        let mut w = World::new();
        let e = w.spawn((Pos(1.0, 1.0),));
        assert!(w.despawn(e));
        assert_eq!(w.query::<Pos>().count(), 0);
    }

    #[test]
    fn resources() {
        let mut w = World::new();
        #[derive(PartialEq)]
        struct Cfg {
            n: u32,
        }
        w.insert_resource(Cfg { n: 7 });
        assert_eq!(w.resource::<Cfg>().unwrap().n, 7);
        w.resource_mut::<Cfg>().unwrap().n = 9;
        assert_eq!(w.resource::<Cfg>().unwrap().n, 9);
    }
}
