//! Action mapping (roadmap M9-119): logical actions driven by (rebindable)
//! inputs, decoupling gameplay code from raw keys/buttons.

use std::collections::HashSet;

#[derive(Clone, Debug, Default)]
pub struct ActionMap {
    held: HashSet<String>,
    just_pressed: HashSet<String>,
}

impl ActionMap {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn press(&mut self, action: &str) {
        if self.held.insert(action.to_string()) {
            self.just_pressed.insert(action.to_string());
        }
    }
    pub fn release(&mut self, action: &str) {
        self.held.remove(action);
    }
    pub fn is_down(&self, action: &str) -> bool {
        self.held.contains(action)
    }
    pub fn just_pressed(&self, action: &str) -> bool {
        self.just_pressed.contains(action)
    }
    /// Call at the end of a frame to clear just-pressed edges.
    pub fn end_frame(&mut self) {
        self.just_pressed.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pressed_held_released() {
        let mut a = ActionMap::new();
        a.press("jump");
        assert!(a.just_pressed("jump"));
        assert!(a.is_down("jump"));
        a.end_frame();
        assert!(!a.just_pressed("jump"));
        assert!(a.is_down("jump")); // still held
        a.release("jump");
        assert!(!a.is_down("jump"));
    }
}
