//! High-level game entry point (roadmap M14-183): a friendly `Game` builder
//! that wraps the [`App`] so a whole game can be a few lines.

use crate::plugins::Plugin;
use crate::{App, System};
use nova3d::ecs::World;

pub struct Game {
    pub app: App,
}

impl Game {
    pub fn new() -> Self {
        Self { app: App::new() }
    }

    pub fn add_plugin<P: Plugin>(&mut self, plugin: P) -> &mut Self {
        self.app.add_plugin(plugin);
        self
    }

    pub fn add_system<S: System + 'static>(&mut self, system: S) -> &mut Self {
        self.app.add_system(system);
        self
    }

    pub fn tick(&mut self) {
        self.app.tick();
    }

    pub fn run_for(&mut self, ticks: usize) {
        for _ in 0..ticks {
            self.tick();
        }
    }

    /// Run the simulation for approximately `seconds` of game time.
    pub fn run_seconds(&mut self, seconds: f32) {
        let dt = crate::Time::default().fixed_dt;
        let ticks = (seconds / dt).round() as usize;
        self.run_for(ticks);
    }

    pub fn world(&self) -> &World {
        &self.app.world
    }

    pub fn world_mut(&mut self) -> &mut World {
        &mut self.app.world
    }
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_systems() {
        #[derive(Default)]
        struct Counter(i32);
        let mut g = Game::new();
        g.world_mut().insert_resource(Counter(0));
        g.add_system(|w: &mut World| {
            w.resource_mut::<Counter>().unwrap().0 += 1;
        });
        g.run_for(5);
        assert_eq!(g.world().resource::<Counter>().unwrap().0, 5);
    }
}
