//! Bump arena for temporary byte allocations.

#[derive(Clone, Debug)]
pub struct Arena {
    storage: Vec<u8>,
    offset: usize,
}

impl Arena {
    pub fn new(capacity: usize) -> Self {
        Self {
            storage: vec![0; capacity],
            offset: 0,
        }
    }

    /// Allocate `len` bytes with an absolutely aligned starting address.
    ///
    /// Returns `None` without changing the arena on exhaustion, arithmetic
    /// overflow, or if `align` is zero or not a power of two. Padding counts
    /// towards capacity. As this returns initialized bytes and does not
    /// construct typed values, callers must still uphold any type invariants.
    pub fn alloc_bytes(&mut self, len: usize, align: usize) -> Option<&mut [u8]> {
        if !align.is_power_of_two() {
            return None;
        }
        let base = self.storage.as_ptr() as usize;
        let current = base.checked_add(self.offset)?;
        let aligned = current.checked_add(align - 1)? & !(align - 1);
        let start = aligned.checked_sub(base)?;
        let end = start.checked_add(len)?;
        if end > self.storage.len() {
            return None;
        }
        self.offset = end;
        Some(&mut self.storage[start..end])
    }

    /// Consumed bytes including alignment padding.
    pub fn used(&self) -> usize {
        self.offset
    }
    pub fn reset(&mut self) {
        self.offset = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allocates_and_resets() {
        let mut a = Arena::new(128);
        let s = a.alloc_bytes(8, 4).unwrap();
        assert_eq!((s.as_ptr() as usize) % 4, 0);
        s.fill(7);
        assert!(a.used() >= 8);
        a.reset();
        assert_eq!(a.used(), 0);
    }
    #[test]
    fn aligns_absolute_address() {
        let mut a = Arena::new(512);
        a.alloc_bytes(1, 1).unwrap();
        for align in [2, 4, 8, 16, 32, 64] {
            let s = a.alloc_bytes(1, align).unwrap();
            assert_eq!((s.as_ptr() as usize) % align, 0);
        }
    }
    #[test]
    fn rejects_bad_alignments_and_preserves_offset() {
        let mut a = Arena::new(64);
        a.alloc_bytes(1, 1).unwrap();
        let before = a.used();
        for align in [0, 3, 5, 6, usize::MAX] {
            assert!(a.alloc_bytes(1, align).is_none());
            assert_eq!(a.used(), before);
        }
    }
    #[test]
    fn exhaustion_and_overflow_leave_offset_unchanged() {
        let mut a = Arena::new(16);
        a.alloc_bytes(1, 1).unwrap();
        let before = a.used();
        assert!(a.alloc_bytes(usize::MAX, 1).is_none());
        assert_eq!(a.used(), before);
        assert!(a.alloc_bytes(16, 1).is_none());
        assert_eq!(a.used(), before);
        assert!(a.alloc_bytes(1, 1usize << (usize::BITS - 1)).is_none());
        assert_eq!(a.used(), before);
    }
}
