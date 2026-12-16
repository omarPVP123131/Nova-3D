//! RTS-style selection + commands (roadmap gap G3), built on the ECS, physics
//! and pathfinding layers.
//!
//! Headless-testable: you can simulate a box-selection and issue move orders
//! programmatically — no mouse/window required.

use crate::pathfinding::{astar, Grid, PathFollower};
use crate::Transform;
use nova3d::ecs::{Entity, World};
use nova3d_math::Vec3;

/// Marks an entity as selectable (e.g. a unit).
#[derive(Clone, Copy, Debug, Default)]
pub struct Selectable;

/// Present on the currently-selected entities.
#[derive(Clone, Copy, Debug, Default)]
pub struct Selected;

/// Navigation context: the walkable grid + how it maps to world space.
#[derive(Clone, Debug)]
pub struct Navigation {
    pub grid: Grid,
    pub origin: Vec3,
    pub cell_size: f32,
    pub y: f32,
}

impl Navigation {
    pub fn world_to_cell(&self, p: Vec3) -> (i32, i32) {
        (
            ((p.x - self.origin.x) / self.cell_size).round() as i32,
            ((p.z - self.origin.z) / self.cell_size).round() as i32,
        )
    }

    pub fn cell_to_world(&self, c: (i32, i32)) -> Vec3 {
        Vec3::new(
            self.origin.x + c.0 as f32 * self.cell_size,
            self.y,
            self.origin.z + c.1 as f32 * self.cell_size,
        )
    }
}

/// Number of currently-selected entities.
pub fn selection_count(world: &World) -> usize {
    world.query::<Selected>().count()
}

/// The ids of all currently-selected entities.
pub fn selected_ids(world: &World) -> Vec<Entity> {
    world.query::<Selected>().map(|(e, _)| e).collect()
}

/// Deselect everything.
pub fn clear_selection(world: &mut World) {
    let ids: Vec<Entity> = world.query::<Selected>().map(|(e, _)| e).collect();
    for e in ids {
        world.remove::<Selected>(e);
    }
}

/// Select every `Selectable` entity whose XZ position lies inside the box
/// [`min`, `max`] (inclusive), clearing any previous selection.
pub fn select_in_box(world: &mut World, min: Vec3, max: Vec3) {
    let (min_x, max_x) = (min.x.min(max.x), min.x.max(max.x));
    let (min_z, max_z) = (min.z.min(max.z), min.z.max(max.z));

    let ids: Vec<Entity> = world
        .query2::<Selectable, Transform>()
        .filter(|(_, _, t)| {
            t.position.x >= min_x
                && t.position.x <= max_x
                && t.position.z >= min_z
                && t.position.z <= max_z
        })
        .map(|(e, _, _)| e)
        .collect();

    clear_selection(world);
    for e in ids {
        world.insert(e, Selected);
    }
}

/// Order every selected unit to move to `target`, planning a path through the
/// [`Navigation`] grid. Unreachable targets stop the unit (no path assigned).
pub fn command_move(world: &mut World, target: Vec3, speed: f32) {
    let nav = match world.resource::<Navigation>() {
        Some(n) => n.clone(),
        None => return,
    };
    let goal_cell = nav.world_to_cell(target);

    let ids: Vec<Entity> = world.query::<Selected>().map(|(e, _)| e).collect();
    for e in ids {
        let start_cell = match world.get::<Transform>(e) {
            Some(t) => nav.world_to_cell(t.position),
            None => continue,
        };
        match astar(&nav.grid, start_cell, goal_cell) {
            Some(cells) => {
                let waypoints: Vec<Vec3> = cells.iter().map(|&c| nav.cell_to_world(c)).collect();
                world.insert(e, PathFollower::new(waypoints, speed));
            }
            None => {
                world.remove::<PathFollower>(e);
            }
        }
    }
}
