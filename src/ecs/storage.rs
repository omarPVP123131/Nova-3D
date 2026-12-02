//! Component storage using sparse-sets: O(1) insert/get/remove and stable
//! iteration order, with cheap add/remove at runtime (great for strategy/sim).

use std::any::Any;

/// Marker trait for any type that can be stored as a component.
/// Blanket-implemented for everything `Send + Sync + 'static`, so user structs
/// need no boilerplate.
pub trait Component: 'static + Send + Sync {}
impl<T: 'static + Send + Sync> Component for T {}

/// Type-erased storage so the `World` can hold heterogeneous component pools
/// in a single map keyed by `TypeId`.
pub trait ErasedStorage: Any + Send + Sync {
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
    fn remove(&mut self, id: u32) -> bool;
    fn contains(&self, id: u32) -> bool;
    fn len(&self) -> usize;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// A sparse-set: `sparse[id] -> index into dense/data`, with `dense`/`data`
/// kept parallel for cache-friendly iteration.
pub struct ComponentStorage<T: Component> {
    pub sparse: Vec<Option<usize>>,
    pub dense: Vec<u32>,
    pub data: Vec<T>,
}

impl<T: Component> Default for ComponentStorage<T> {
    fn default() -> Self {
        Self {
            sparse: Vec::new(),
            dense: Vec::new(),
            data: Vec::new(),
        }
    }
}

impl<T: Component> ComponentStorage<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, id: u32, comp: T) {
        if let Some(Some(idx)) = self.sparse.get(id as usize) {
            self.data[*idx] = comp;
            return;
        }
        let idx = self.dense.len();
        self.dense.push(id);
        self.data.push(comp);
        let idu = id as usize;
        if idu >= self.sparse.len() {
            self.sparse.resize(idu + 1, None);
        }
        self.sparse[idu] = Some(idx);
    }

    pub fn get(&self, id: u32) -> Option<&T> {
        self.sparse
            .get(id as usize)
            .and_then(|o| *o)
            .map(|i| &self.data[i])
    }

    pub fn get_mut(&mut self, id: u32) -> Option<&mut T> {
        self.sparse
            .get(id as usize)
            .and_then(|o| *o)
            .map(move |i| &mut self.data[i])
    }

    /// Swap-remove a component (O(1)); the moved element's sparse index is fixed.
    pub fn remove(&mut self, id: u32) -> Option<T> {
        let idx = *self.sparse.get(id as usize)?.as_ref()?;
        self.sparse[id as usize] = None;
        self.dense.swap_remove(idx);
        let removed = self.data.swap_remove(idx);
        // If we moved another entity's data into `idx`, rebind its sparse entry.
        if idx < self.dense.len() {
            let moved = self.dense[idx];
            self.sparse[moved as usize] = Some(idx);
        }
        Some(removed)
    }

    pub fn contains(&self, id: u32) -> bool {
        self.sparse.get(id as usize).is_some_and(|o| o.is_some())
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

impl<T: Component> ErasedStorage for ComponentStorage<T> {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
    fn remove(&mut self, id: u32) -> bool {
        ComponentStorage::remove(self, id).is_some()
    }
    fn contains(&self, id: u32) -> bool {
        ComponentStorage::contains(self, id)
    }
    fn len(&self) -> usize {
        ComponentStorage::len(self)
    }
}
