//! Asset management (roadmap M5-65, M5-68): generational handles to typed
//! assets with LRU eviction when a budget is exceeded.

use std::marker::PhantomData;

/// Strong, generational reference to an asset of type `T`.
#[derive(Clone, Copy)]
pub struct Handle<T> {
    pub id: u32,
    pub gen: u32,
    _t: PhantomData<T>,
}

struct Slot<T> {
    gen: u32,
    asset: Option<T>,
}

/// A typed asset store with LRU eviction.
pub struct AssetStore<T> {
    slots: Vec<Slot<T>>,
    free: Vec<u32>,
    order: Vec<u32>, // live ids in insertion (LRU) order
}

impl<T> Default for AssetStore<T> {
    fn default() -> Self {
        Self {
            slots: Vec::new(),
            free: Vec::new(),
            order: Vec::new(),
        }
    }
}

impl<T> AssetStore<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, asset: T) -> Handle<T> {
        let id = if let Some(id) = self.free.pop() {
            self.slots[id as usize].gen += 1;
            self.slots[id as usize].asset = Some(asset);
            id
        } else {
            let id = self.slots.len() as u32;
            self.slots.push(Slot {
                gen: 0,
                asset: Some(asset),
            });
            id
        };
        self.order.push(id);
        let gen = self.slots[id as usize].gen;
        Handle {
            id,
            gen,
            _t: PhantomData,
        }
    }

    pub fn get(&self, h: &Handle<T>) -> Option<&T> {
        self.slots.get(h.id as usize).and_then(|s| {
            if s.gen == h.gen {
                s.asset.as_ref()
            } else {
                None
            }
        })
    }

    /// Evict least-recently-inserted assets until at most `max` remain.
    pub fn evict_to(&mut self, max: usize) {
        while self.order.len() > max {
            if let Some(id) = self.order.first().copied() {
                self.order.remove(0);
                if let Some(slot) = self.slots.get_mut(id as usize) {
                    slot.asset = None;
                    slot.gen += 1; // invalidate outstanding handles
                }
                self.free.push(id);
            } else {
                break;
            }
        }
    }

    pub fn len(&self) -> usize {
        self.order.len()
    }

    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_get_evict() {
        let mut store: AssetStore<String> = AssetStore::new();
        let h0 = store.insert("a".into());
        let _h1 = store.insert("b".into());
        let h2 = store.insert("c".into());
        assert_eq!(store.get(&h0), Some(&"a".to_string()));

        // Budget of 2 -> evicts the oldest ("a"), invalidating h0.
        store.evict_to(2);
        assert_eq!(store.len(), 2);
        assert_eq!(store.get(&h0), None, "oldest handle must be invalidated");
        assert_eq!(store.get(&h2), Some(&"c".to_string()));
    }
}
