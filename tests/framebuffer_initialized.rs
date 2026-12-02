use nova3d::{Color, Framebuffer};
#[test]
fn cleared_allocation_matches_new_then_clear() {
    for color in [Color::BLACK, Color::WHITE, Color::new(-1.0, 0.25, 1.5, 0.3)] {
        let mut a = Framebuffer::new(7, 5);
        a.clear(color);
        let b = Framebuffer::new_cleared(7, 5, color);
        assert_eq!(a.width, b.width);
        assert_eq!(a.height, b.height);
        for (a, b) in a.pixels.iter().zip(&b.pixels) {
            assert_eq!(a.color, b.color);
            assert_eq!(a.depth, b.depth);
        }
    }
}
