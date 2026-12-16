//! Gamepad / keyboard menu navigation (roadmap M10-145): up/down/confirm
//! navigation over a list of items, usable headlessly.

#[derive(Clone, Debug)]
pub struct MenuNav {
    pub items: Vec<String>,
    pub selected: usize,
}

impl MenuNav {
    pub fn new(items: Vec<String>) -> Self {
        Self { items, selected: 0 }
    }

    /// Move selection up (wraps).
    pub fn up(&mut self) {
        if self.selected == 0 {
            self.selected = self.items.len().saturating_sub(1);
        } else {
            self.selected -= 1;
        }
    }

    /// Move selection down (wraps).
    pub fn down(&mut self) {
        if self.items.is_empty() {
            return;
        }
        self.selected = (self.selected + 1) % self.items.len();
    }

    /// Confirm; returns the selected item text.
    pub fn confirm(&self) -> Option<&str> {
        self.items.get(self.selected).map(|s| s.as_str())
    }

    /// Render the menu into a framebuffer via the bitmap text renderer.
    pub fn draw(&self, fb: &mut nova3d_render::framebuffer::Framebuffer, x: i32, y: i32) {
        for (i, item) in self.items.iter().enumerate() {
            let prefix = if i == self.selected { ">" } else { " " };
            let label = format!("{prefix} {}", item);
            let color = if i == self.selected {
                [255, 255, 0, 255]
            } else {
                [200, 200, 200, 255]
            };
            crate::text::draw_text(fb, &label, x, y + i as i32 * 7, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigates_and_wraps() {
        let mut m = MenuNav::new(vec!["Play".into(), "Options".into(), "Quit".into()]);
        assert_eq!(m.selected, 0);
        m.down();
        assert_eq!(m.selected, 1);
        m.down();
        m.down(); // wraps to 0
        assert_eq!(m.selected, 0);
        m.up(); // wraps to last
        assert_eq!(m.selected, 2);
        assert_eq!(m.confirm(), Some("Quit"));
    }
}
