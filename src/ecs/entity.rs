//! Generational entity handles and the entity allocator.

/// A lightweight, copyable reference to an entity. The `gen` field invalidates
/// stale handles after an entity is despawned and its slot reused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Entity {
    pub id: u32,
    pub gen: u32,
}

#[derive(Default)]
pub struct Entities {
    generations: Vec<u32>,
    alive: Vec<bool>,
    free: Vec<u32>,
    count: usize,
}

impl Entities {
    pub fn new() -> Self {
        Self::default()
    }

    /// Allocate a new entity (reusing a freed slot if available).
    pub fn spawn(&mut self) -> Entity {
        self.count += 1;
        if let Some(id) = self.free.pop() {
            self.alive[id as usize] = true;
            Entity {
                id,
                gen: self.generations[id as usize],
            }
        } else {
            let id = self.generations.len() as u32;
            self.generations.push(0);
            self.alive.push(true);
            Entity { id, gen: 0 }
        }
    }

    /// Free an entity. Returns `false` if the handle is already stale.
    pub fn despawn(&mut self, e: Entity) -> bool {
        if !self.is_alive(e) {
            return false;
        }
        // Bump the generation so any outstanding handle becomes stale.
        let g = &mut self.generations[e.id as usize];
        *g = g.wrapping_add(1);
        self.alive[e.id as usize] = false;
        self.free.push(e.id);
        self.count -= 1;
        true
    }

    pub fn is_alive(&self, e: Entity) -> bool {
        match self.generations.get(e.id as usize) {
            Some(g) => *g == e.gen && self.alive[e.id as usize],
            None => false,
        }
    }

    /// Current generation of a slot (used by queries to label results).
    pub fn generation_of(&self, id: u32) -> u32 {
        self.generations.get(id as usize).copied().unwrap_or(0)
    }

    /// Borrow the generation table (used by query iterators to build entities).
    pub(crate) fn generations(&self) -> &[u32] {
        &self.generations
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Iterate over all currently-alive entities.
    pub fn iter(&self) -> impl Iterator<Item = Entity> + '_ {
        self.alive.iter().enumerate().filter_map(|(i, &alive)| {
            if alive {
                Some(Entity {
                    id: i as u32,
                    gen: self.generations[i],
                })
            } else {
                None
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reuse_invalidates_stale_handles() {
        let mut e = Entities::new();
        let a = e.spawn();
        assert!(e.is_alive(a));
        assert!(e.despawn(a));
        assert!(!e.is_alive(a));
        let b = e.spawn(); // reuses a's slot
        assert_ne!(a.gen, b.gen);
        assert_eq!(a.id, b.id);
        assert!(!e.is_alive(a));
        assert!(e.is_alive(b));
    }
}
