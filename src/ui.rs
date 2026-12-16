//! Immediate-mode UI (roadmap M10-137): draw widgets (rectangles, text labels)
//! directly into a framebuffer with a simple stacking cursor.

use nova3d_render::framebuffer::Framebuffer;
use crate::text;

pub struct Ui {
    cursor_x: i32,
    cursor_y: i32,
}

impl Ui {
    pub fn new() -> Self {
        Self {
            cursor_x: 0,
            cursor_y: 0,
        }
    }

    pub fn begin(&mut self, x: i32, y: i32) {
        self.cursor_x = x;
        self.cursor_y = y;
    }

    /// Draw a filled rectangle with an optional 1-px border.
    pub fn rect(
        &mut self,
        fb: &mut Framebuffer,
        w: u32,
        h: u32,
        fill: [u8; 4],
        border: Option<[u8; 4]>,
    ) {
        let x0 = self.cursor_x;
        let y0 = self.cursor_y;
        fb.clear_rect(x0 as u32, y0 as u32, w, h, fill);
        if let Some(bc) = border {
            for dx in 0..w as i32 {
                fb.set_pixel(x0 + dx, y0, bc);
                fb.set_pixel(x0 + dx, y0 + h as i32 - 1, bc);
            }
            for dy in 0..h as i32 {
                fb.set_pixel(x0, y0 + dy, bc);
                fb.set_pixel(x0 + w as i32 - 1, y0 + dy, bc);
            }
        }
        self.cursor_y += h as i32;
    }

    /// Draw a text label (digits/punctuation only in the built-in font).
    pub fn label(&mut self, fb: &mut Framebuffer, text: &str, color: [u8; 4]) {
        text::draw_text(fb, text, self.cursor_x, self.cursor_y, color);
        self.cursor_y += 7;
    }

    pub fn spacer(&mut self, px: i32) {
        self.cursor_y += px;
    }

    /// Draw a button and return whether it was "clicked" (passed by caller
    /// since there is no real input in headless mode — M10-141 events).
    pub fn button(
        &mut self,
        fb: &mut Framebuffer,
        w: u32,
        h: u32,
        label: &str,
        hovered: bool,
        pressed: bool,
    ) -> bool {
        let bg = if pressed {
            [80, 80, 80, 255]
        } else if hovered {
            [60, 60, 60, 255]
        } else {
            [40, 40, 40, 255]
        };
        let border = if hovered {
            [255, 255, 0, 255]
        } else {
            [120, 120, 120, 255]
        };
        let save_y = self.cursor_y;
        self.rect(fb, w, h, bg, Some(border));
        text::draw_text(
            fb,
            label,
            self.cursor_x + 2,
            save_y + 1,
            [255, 255, 255, 255],
        );
        pressed
    }

    pub fn cursor(&self) -> (i32, i32) {
        (self.cursor_x, self.cursor_y)
    }
}

impl Default for Ui {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Color;

    #[test]
    fn draws_rect_and_label() {
        let mut fb = Framebuffer::new(64, 32);
        fb.clear(Color::BLACK);
        let mut ui = Ui::new();
        ui.begin(2, 2);
        ui.rect(
            &mut fb,
            20,
            10,
            [40, 40, 40, 255],
            Some([255, 255, 255, 255]),
        );
        ui.label(&mut fb, "42", [255, 255, 0, 255]);
        let lit = fb
            .pixels
            .iter()
            .filter(|p| p.color != [0, 0, 0, 255])
            .count();
        assert!(lit > 0, "UI must produce visible pixels");
    }
}
