//! Generic object pool (roadmap M8-112). Reuse heap allocations to keep the
//! hot path allocation-free. (Note: entity slots are already recycled by the
//! ECS allocator — this is for arbitrary reusable buffers/objects.)

/// A simple free-list pool. `acquire` reuses a released item or builds a new one.
pub struct Pool<T> {
    free: Vec<T>,
}

impl<T> Default for Pool<T> {
    fn default() -> Self {
        Self { free: Vec::new() }
    }
}

impl<T> Pool<T> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Return an item to the pool for later reuse.
    pub fn release(&mut self, item: T) {
        self.free.push(item);
    }

    /// Take a released item, or create one via `factory` if none are available.
    pub fn acquire(&mut self, factory: impl FnOnce() -> T) -> T {
        self.free.pop().unwrap_or_else(factory)
    }

    /// Items currently waiting to be reused.
    pub fn available(&self) -> usize {
        self.free.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reuses_released_items() {
        let mut pool: Pool<Vec<u32>> = Pool::new();
        let mut calls = 0;
        let a = pool.acquire(|| {
            calls += 1;
            vec![1, 2, 3]
        });
        pool.release(a);
        let b = pool.acquire(|| {
            calls += 1;
            vec![]
        });
        assert_eq!(b, vec![1, 2, 3], "must reuse the released buffer");
        assert_eq!(calls, 1, "factory must not run when a free item exists");
        assert_eq!(pool.available(), 0);
    }
}
