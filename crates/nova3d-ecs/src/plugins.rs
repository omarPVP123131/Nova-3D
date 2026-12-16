//! Plugin system (roadmap M8-113): modular bundles of systems/resources that
//! register themselves into the [`App`].

use crate::ecs::App;

/// A plugin configures the app (registers systems, resources, ...).
pub trait Plugin {
    fn build(&self, app: &mut App);
}

impl App {
    /// Apply a plugin to this app.
    pub fn add_plugin<P: Plugin>(&mut self, plugin: P) -> &mut Self {
        plugin.build(self);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ecs::World;

    // Recurso de prueba local: el test solo necesita algún tipo de
    // recurso; antes usaba crate::Config (del facade) en el monolito.
    struct DemoResource;

    struct CounterPlugin;
    impl Plugin for CounterPlugin {
        fn build(&self, app: &mut App) {
            app.add_system(|w: &mut World| {
                let c = w.resource::<DemoResource>().is_some();
                let _ = c;
            });
        }
    }

    #[test]
    fn plugin_registers() {
        let mut app = App::new();
        app.add_plugin(CounterPlugin);
        assert!(!app.schedule.is_empty());
    }
}
