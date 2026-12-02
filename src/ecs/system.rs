//! Systems, schedules and a minimal `App` for the game loop (headless core;
//! the real-time window loop is added in a later milestone).

use super::world::World;

/// A unit of gameplay logic operating on the whole [`World`].
///
/// Blanket-implemented for any `FnMut(&mut World)`, so you can register plain
/// functions and closures directly: `app.add_system(my_system)`.
pub trait System {
    fn run(&mut self, world: &mut World);
}

impl<F> System for F
where
    F: FnMut(&mut World),
{
    fn run(&mut self, world: &mut World) {
        self(world);
    }
}

/// An ordered list of systems executed each tick.
pub struct Schedule {
    systems: Vec<Box<dyn System>>,
}

impl Default for Schedule {
    fn default() -> Self {
        Self::new()
    }
}

impl Schedule {
    pub fn new() -> Self {
        Self {
            systems: Vec::new(),
        }
    }

    pub fn add<S: System + 'static>(&mut self, system: S) -> &mut Self {
        self.systems.push(Box::new(system));
        self
    }

    pub fn run(&mut self, world: &mut World) {
        for s in self.systems.iter_mut() {
            s.run(world);
        }
    }

    pub fn len(&self) -> usize {
        self.systems.len()
    }

    pub fn is_empty(&self) -> bool {
        self.systems.is_empty()
    }
}

/// A tiny ergonomic shell: a [`World`] + a [`Schedule`]. Most games build one of
/// these, register systems and resources, then tick it from the main loop.
pub struct App {
    pub world: World,
    pub schedule: Schedule,
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

impl App {
    pub fn new() -> Self {
        Self {
            world: World::new(),
            schedule: Schedule::new(),
        }
    }

    pub fn add_system<S: System + 'static>(&mut self, system: S) -> &mut Self {
        self.schedule.add(system);
        self
    }

    /// Advance one frame: run every system in schedule order.
    pub fn tick(&mut self) {
        self.schedule.run(&mut self.world);
    }

    pub fn run_ticks(&mut self, ticks: usize) {
        for _ in 0..ticks {
            self.tick();
        }
    }
}
