//! Texture atlas packer (roadmap M3-40): a simple shelf-packing allocator that
//! returns UV rectangles for sub-textures.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

#[derive(Clone, Debug)]
pub struct Atlas {
    pub width: u32,
    pub height: u32,
    cursor_x: u32,
    cursor_y: u32,
    shelf_height: u32,
    pub placements: Vec<Rect>,
}

impl Atlas {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            cursor_x: 0,
            cursor_y: 0,
            shelf_height: 0,
            placements: Vec::new(),
        }
    }

    /// Allocate a rect of size `w x h`. Returns `None` if it won't fit.
    pub fn allocate(&mut self, w: u32, h: u32) -> Option<Rect> {
        if w > self.width || h > self.height {
            return None;
        }
        if self.cursor_x + w > self.width {
            // New shelf.
            self.cursor_y += self.shelf_height;
            self.cursor_x = 0;
            self.shelf_height = 0;
        }
        if self.cursor_y + h > self.height {
            return None;
        }
        let rect = Rect {
            x: self.cursor_x,
            y: self.cursor_y,
            w,
            h,
        };
        self.cursor_x += w;
        self.shelf_height = self.shelf_height.max(h);
        self.placements.push(rect);
        Some(rect)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_within_bounds() {
        let mut a = Atlas::new(64, 64);
        for _ in 0..4 {
            let r = a.allocate(16, 16).expect("fits");
            assert!(r.x + r.w <= 64 && r.y + r.h <= 64);
        }
    }

    #[test]
    fn rejects_too_large() {
        let mut a = Atlas::new(32, 32);
        assert!(a.allocate(64, 64).is_none());
    }
}
