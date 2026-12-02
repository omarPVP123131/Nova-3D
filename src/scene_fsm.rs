//! Scene/game state machine (roadmap M8-110): a stack of states with push/pop.

#[derive(Clone, Debug, Default)]
pub struct StateStack<T> {
    stack: Vec<T>,
}

impl<T> StateStack<T> {
    pub fn new() -> Self {
        Self { stack: Vec::new() }
    }
    pub fn push(&mut self, state: T) {
        self.stack.push(state);
    }
    pub fn pop(&mut self) -> Option<T> {
        self.stack.pop()
    }
    pub fn replace(&mut self, state: T) {
        if let Some(top) = self.stack.last_mut() {
            *top = state;
        } else {
            self.stack.push(state);
        }
    }
    pub fn current(&self) -> Option<&T> {
        self.stack.last()
    }
    pub fn is_empty(&self) -> bool {
        self.stack.is_empty()
    }
    pub fn len(&self) -> usize {
        self.stack.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_pop_current() {
        let mut s: StateStack<&str> = StateStack::new();
        s.push("menu");
        s.push("play");
        assert_eq!(s.current(), Some(&"play"));
        assert_eq!(s.pop(), Some("play"));
        assert_eq!(s.current(), Some(&"menu"));
    }
}
