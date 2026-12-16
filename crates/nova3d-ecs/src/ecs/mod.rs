//! # Nova 3D ECS
//!
//! A small, fast entity-component-system: generational entities, sparse-set
//! component storage, zero-allocation queries, mutable joins, resources,
//! systems and a `Schedule`/`App`.
//!
//! ```no_run
//! use nova3d_ecs::ecs::{App, World}; // vía facade: `nova3d::ecs::…`
//!
//! // Components are any 'static + Send + Sync type — no macros needed.
//! #[derive(Clone, Copy)]
//! struct Position { x: f32, y: f32 }
//! #[derive(Clone, Copy)]
//! struct Velocity { x: f32, y: f32 }
//!
//! let mut app = App::new();
//! app.world.spawn((Position { x: 0.0, y: 0.0 }, Velocity { x: 1.0, y: 0.0 }));
//!
//! app.add_system(|world: &mut World| {
//!     world.for_each2_mut::<Position, Velocity>(|_, pos, vel| {
//!         pos.x += vel.x;
//!         pos.y += vel.y;
//!     });
//! });
//!
//! app.tick();
//! ```

pub mod bundle;
pub mod entity;
pub mod query;
pub mod storage;
pub mod system;
pub mod world;

pub use bundle::Bundle;
pub use entity::Entity;
pub use storage::Component;
pub use system::{App, Schedule, System};
pub use world::World;
