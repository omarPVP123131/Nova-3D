//! Query iterators over component storage (zero-allocation).

use super::entity::Entity;
use super::storage::{Component, ComponentStorage};

/// `(Entity, &T)` over every entity that has component `T`.
pub struct CompIter<'a, T: Component> {
    pub(crate) ids: &'a [u32],
    pub(crate) data: &'a [T],
    pub(crate) i: usize,
    pub(crate) gens: &'a [u32],
}

impl<'a, T: Component> Iterator for CompIter<'a, T> {
    type Item = (Entity, &'a T);
    fn next(&mut self) -> Option<Self::Item> {
        if self.i >= self.ids.len() {
            return None;
        }
        let id = self.ids[self.i];
        let comp = &self.data[self.i];
        self.i += 1;
        let gen = self.gens[id as usize];
        Some((Entity { id, gen }, comp))
    }
}

/// `(Entity, &mut T)`.
pub struct CompIterMut<'a, T: Component> {
    pub(crate) ids: std::slice::Iter<'a, u32>,
    pub(crate) data: std::slice::IterMut<'a, T>,
    pub(crate) gens: &'a [u32],
}

impl<'a, T: Component> Iterator for CompIterMut<'a, T> {
    type Item = (Entity, &'a mut T);
    fn next(&mut self) -> Option<Self::Item> {
        let id = *self.ids.next()?;
        let comp = self.data.next()?;
        let gen = self.gens[id as usize];
        Some((Entity { id, gen }, comp))
    }
}

/// `(Entity, &A, &B)` for entities that have both `A` and `B` (read-only join).
pub struct Join2Iter<'a, A: Component, B: Component> {
    pub(crate) ids: &'a [u32],
    pub(crate) data: &'a [A],
    pub(crate) i: usize,
    pub(crate) b: Option<&'a ComponentStorage<B>>,
    pub(crate) gens: &'a [u32],
}

impl<'a, A: Component, B: Component> Iterator for Join2Iter<'a, A, B> {
    type Item = (Entity, &'a A, &'a B);
    fn next(&mut self) -> Option<Self::Item> {
        let b = self.b?;
        while self.i < self.ids.len() {
            let id = self.ids[self.i];
            let a = &self.data[self.i];
            self.i += 1;
            if let Some(bb) = b.get(id) {
                let gen = self.gens[id as usize];
                return Some((Entity { id, gen }, a, bb));
            }
        }
        None
    }
}

/// Build a `CompIter` from raw slices (missing storage => empty iterator).
pub(crate) fn comp_iter<'a, T: Component>(
    ids: &'a [u32],
    data: &'a [T],
    gens: &'a [u32],
) -> CompIter<'a, T> {
    CompIter {
        ids,
        data,
        i: 0,
        gens,
    }
}

pub(crate) fn empty_parts<T>() -> (&'static [u32], &'static [T]) {
    (&[], &[])
}
