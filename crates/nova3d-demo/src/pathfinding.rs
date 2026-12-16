//! Grid pathfinding (A*) and an ECS path-following system (roadmap M9-128).
//!
//! Self-contained, deterministic and heavily testable — the foundation for
//! strategy/sim unit movement. A* uses 8-connected movement with octile
//! distance and no corner-cutting through obstacles.

use crate::{Transform, Velocity3D};
use nova3d::ecs::World;
use nova3d_math::Vec3;
use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::f32::consts::SQRT_2;

/// A square grid of passable/blocked cells.
#[derive(Clone, Debug)]
pub struct Grid {
    pub width: i32,
    pub height: i32,
    blocked: Vec<bool>,
}

impl Grid {
    pub fn new(width: i32, height: i32) -> Self {
        let n = (width * height).max(0) as usize;
        Self {
            width,
            height,
            blocked: vec![false; n],
        }
    }

    fn idx(&self, x: i32, y: i32) -> Option<usize> {
        if (0..self.width).contains(&x) && (0..self.height).contains(&y) {
            Some((y as usize) * self.width as usize + x as usize)
        } else {
            None
        }
    }

    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        self.idx(x, y).is_some()
    }

    pub fn set_blocked(&mut self, x: i32, y: i32, blocked: bool) {
        if let Some(i) = self.idx(x, y) {
            self.blocked[i] = blocked;
        }
    }

    /// A cell is blocked if out of bounds or explicitly blocked.
    pub fn blocked(&self, x: i32, y: i32) -> bool {
        match self.idx(x, y) {
            Some(i) => self.blocked[i],
            None => true,
        }
    }
}

/// Total-ordering wrapper for f32 costs (costs here are finite & non-negative).
#[derive(PartialEq, Clone, Copy)]
struct Cost(f32);
impl Eq for Cost {}
impl PartialOrd for Cost {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Cost {
    fn cmp(&self, o: &Self) -> Ordering {
        self.0.partial_cmp(&o.0).unwrap_or(Ordering::Equal)
    }
}

/// (f-cost, tie-breaker, cell) — the open-set priority.
type Node = (Cost, u32, (i32, i32));

#[inline]
fn octile(a: (i32, i32), b: (i32, i32)) -> f32 {
    let dx = (a.0 - b.0).abs() as f32;
    let dy = (a.1 - b.1).abs() as f32;
    let (dmin, dmax) = (dx.min(dy), dx.max(dy));
    SQRT_2 * dmin + (dmax - dmin)
}

fn neighbors(grid: &Grid, c: (i32, i32)) -> Vec<((i32, i32), f32)> {
    const DIRS: [(i32, i32, f32); 8] = [
        (1, 0, 1.0),
        (-1, 0, 1.0),
        (0, 1, 1.0),
        (0, -1, 1.0),
        (1, 1, SQRT_2),
        (1, -1, SQRT_2),
        (-1, 1, SQRT_2),
        (-1, -1, SQRT_2),
    ];
    let mut out = Vec::with_capacity(8);
    for (dx, dy, cost) in DIRS {
        let n = (c.0 + dx, c.1 + dy);
        if grid.blocked(n.0, n.1) {
            continue;
        }
        // No cutting through the corner of two blocked orthogonal cells.
        if dx != 0 && dy != 0 && (grid.blocked(c.0 + dx, c.1) || grid.blocked(c.0, c.1 + dy)) {
            continue;
        }
        out.push((n, cost));
    }
    out
}

fn reconstruct(came: HashMap<(i32, i32), (i32, i32)>, goal: (i32, i32)) -> Vec<(i32, i32)> {
    let mut path = vec![goal];
    let mut cur = goal;
    while let Some(&prev) = came.get(&cur) {
        path.push(prev);
        cur = prev;
    }
    path.reverse();
    path
}

/// A* over the grid. Returns the list of cells from `start` to `goal` inclusive,
/// or `None` if unreachable.
pub fn astar(grid: &Grid, start: (i32, i32), goal: (i32, i32)) -> Option<Vec<(i32, i32)>> {
    if grid.blocked(start.0, start.1) || grid.blocked(goal.0, goal.1) {
        return None;
    }
    if start == goal {
        return Some(vec![start]);
    }

    let mut g: HashMap<(i32, i32), f32> = HashMap::new();
    let mut came: HashMap<(i32, i32), (i32, i32)> = HashMap::new();
    let mut closed: HashSet<(i32, i32)> = HashSet::new();
    let mut open: BinaryHeap<Reverse<Node>> = BinaryHeap::new();
    let mut tie = 0u32;

    g.insert(start, 0.0);
    open.push(Reverse((Cost(octile(start, goal)), tie, start)));
    tie += 1;

    while let Some(Reverse((_, _, current))) = open.pop() {
        if current == goal {
            return Some(reconstruct(came, current));
        }
        if !closed.insert(current) {
            continue;
        }
        let g_cur = g[&current];
        for (nb, cost) in neighbors(grid, current) {
            if closed.contains(&nb) {
                continue;
            }
            let tentative = g_cur + cost;
            if tentative < *g.get(&nb).unwrap_or(&f32::INFINITY) {
                came.insert(nb, current);
                g.insert(nb, tentative);
                open.push(Reverse((Cost(tentative + octile(nb, goal)), tie, nb)));
                tie += 1;
            }
        }
    }
    None
}

/// Convert grid cells into world-space XZ waypoints at height `y`.
pub fn to_world(cells: &[(i32, i32)], origin: Vec3, cell_size: f32, y: f32) -> Vec<Vec3> {
    cells
        .iter()
        .map(|&(x, c)| {
            Vec3::new(
                origin.x + x as f32 * cell_size,
                y,
                origin.z + c as f32 * cell_size,
            )
        })
        .collect()
}

/// Render a grid + path as ASCII (blocked `#`, path `*`, start `S`, goal `G`).
pub fn grid_to_ascii(grid: &Grid, path: &[(i32, i32)]) -> String {
    let pset: HashSet<(i32, i32)> = path.iter().copied().collect();
    let start = path.first().copied();
    let goal = path.last().copied();
    let mut s = String::new();
    for y in (0..grid.height).rev() {
        for x in 0..grid.width {
            let ch = if Some((x, y)) == start {
                'S'
            } else if Some((x, y)) == goal {
                'G'
            } else if grid.blocked(x, y) {
                '#'
            } else if pset.contains(&(x, y)) {
                '*'
            } else {
                '.'
            };
            s.push(ch);
        }
        s.push('\n');
    }
    s
}

// ---- ECS path following --------------------------------------------------

/// Follows a list of world-space waypoints, driving `Velocity3D` horizontally.
#[derive(Clone, Debug)]
pub struct PathFollower {
    pub waypoints: Vec<Vec3>,
    pub current: usize,
    pub speed: f32,
    pub arrived: bool,
}

impl PathFollower {
    pub fn new(waypoints: Vec<Vec3>, speed: f32) -> Self {
        Self {
            arrived: waypoints.is_empty(),
            waypoints,
            current: 0,
            speed,
        }
    }
}

const WAYPOINT_EPS: f32 = 0.15;

/// Steer every `PathFollower` toward its current waypoint (XZ plane).
pub fn path_follow_system(world: &mut World) {
    let ids: Vec<nova3d::ecs::Entity> = world.query::<PathFollower>().map(|(e, _)| e).collect();
    for e in ids {
        let (target, speed, pos) = {
            let pf = match world.get::<PathFollower>(e) {
                Some(p) => p,
                None => continue,
            };
            let tf = match world.get::<Transform>(e) {
                Some(t) => t,
                None => continue,
            };
            let target = pf.waypoints.get(pf.current).copied();
            (target, pf.speed, tf.position)
        };

        let (vx, vz, advance) = match target {
            None => (0.0, 0.0, false),
            Some(wp) => {
                let dx = wp.x - pos.x;
                let dz = wp.z - pos.z;
                let dist = (dx * dx + dz * dz).sqrt();
                if dist < WAYPOINT_EPS {
                    (0.0, 0.0, true)
                } else {
                    let s = speed / dist;
                    (dx * s, dz * s, false)
                }
            }
        };

        if let Some(v) = world.get_mut::<Velocity3D>(e) {
            v.linear.x = vx;
            v.linear.z = vz;
        }
        if let Some(pf) = world.get_mut::<PathFollower>(e) {
            if advance {
                pf.current += 1;
            }
            if pf.current >= pf.waypoints.len() {
                pf.arrived = true;
            }
        }
    }
}
