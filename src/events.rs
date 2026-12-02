//! Typed event bus (roadmap M8-106). Each event type is its own resource:
//! `Events<Damage>`, `Events<Pickup>`, ... Producers `send`, consumers `drain`.

/// A per-type event queue stored as an ECS resource.
#[derive(Clone, Debug, Default)]
pub struct Events<T> {
    pub events: Vec<T>,
}

impl<T> Events<T> {
    pub fn new() -> Self {
        Self { events: Vec::new() }
    }

    /// Enqueue an event.
    pub fn send(&mut self, event: T) {
        self.events.push(event);
    }

    /// Take all pending events, leaving the queue empty.
    pub fn drain(&mut self) -> Vec<T> {
        std::mem::take(&mut self.events)
    }

    pub fn len(&self) -> usize {
        self.events.len()
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn send_drain_roundtrip() {
        let mut q: Events<i32> = Events::new();
        q.send(1);
        q.send(2);
        q.send(3);
        assert_eq!(q.len(), 3);
        let taken = q.drain();
        assert_eq!(taken, vec![1, 2, 3]);
        assert!(q.is_empty());
    }
}
