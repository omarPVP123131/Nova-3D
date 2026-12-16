//! Bitmap text renderer (roadmap M10-139): a compact 3x5 pixel font for digits
//! and basic punctuation. Draw text directly into a framebuffer.

use nova3d_render::framebuffer::Framebuffer;

fn glyph(ch: char) -> Option<[u8; 5]> {
    // Each byte = one row; low 3 bits = columns (left = bit 2).
    Some(match ch {
        '0' => [0b111, 0b101, 0b101, 0b101, 0b111],
        '1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        '2' => [0b111, 0b001, 0b111, 0b100, 0b111],
        '3' => [0b111, 0b001, 0b111, 0b001, 0b111],
        '4' => [0b101, 0b101, 0b111, 0b001, 0b001],
        '5' => [0b111, 0b100, 0b111, 0b001, 0b111],
        '6' => [0b111, 0b100, 0b111, 0b101, 0b111],
        '7' => [0b111, 0b001, 0b010, 0b010, 0b010],
        '8' => [0b111, 0b101, 0b111, 0b101, 0b111],
        '9' => [0b111, 0b101, 0b111, 0b001, 0b111],
        ':' => [0b000, 0b010, 0b000, 0b010, 0b000],
        '.' => [0b000, 0b000, 0b000, 0b000, 0b010],
        '-' => [0b000, 0b000, 0b111, 0b000, 0b000],
        ' ' => [0b000, 0b000, 0b000, 0b000, 0b000],
        _ => return None,
    })
}

/// Draw `text` at pixel `(x, y)` in `color`. Unsupported chars are skipped.
pub fn draw_text(fb: &mut Framebuffer, text: &str, x: i32, y: i32, color: [u8; 4]) {
    let mut cx = x;
    for ch in text.chars() {
        if let Some(glyph) = glyph(ch) {
            for (row, &bits) in glyph.iter().enumerate() {
                for col in 0..3_i32 {
                    if bits & (1 << (2 - col)) != 0 {
                        fb.set_pixel(cx + col, y + row as i32, color);
                    }
                }
            }
        }
        cx += 4; // 3 px wide + 1 px spacing
    }
}

/// Width in pixels of `text` (including spacing).
pub fn text_width(text: &str) -> i32 {
    text.chars().filter(|c| glyph(*c).is_some()).count() as i32 * 4
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Color;

    #[test]
    fn draws_non_blank_pixels() {
        let mut fb = Framebuffer::new(32, 8);
        fb.clear(Color::BLACK);
        draw_text(&mut fb, "12", 0, 0, [255, 255, 255, 255]);
        let lit = fb
            .pixels
            .iter()
            .filter(|p| p.color == [255, 255, 255, 255])
            .count();
        assert!(lit > 0, "text must produce lit pixels");
    }

    #[test]
    fn width_is_predictable() {
        assert_eq!(text_width("123"), 12);
        assert_eq!(text_width(""), 0);
    }
}
