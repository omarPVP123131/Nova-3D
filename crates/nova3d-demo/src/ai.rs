//! AI: behavior trees + steering behaviors (roadmap M9-135, M9-129).
//!
//! Behavior trees are composable, tick-based decision structures. Steering
//! provides the classic seek/flee/arrive helpers for unit movement.

use nova3d::ecs::{Entity, World};
use nova3d_math::Vec3;

/// Result of ticking a behavior node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BtStatus {
    Running,
    Success,
    Failure,
}

/// A node in a behavior tree.
pub trait BehaviorNode {
    fn tick(&mut self, world: &mut World, entity: Entity) -> BtStatus;
}

/// A complete tree with a single root.
pub struct BehaviorTree {
    root: Box<dyn BehaviorNode>,
}
impl BehaviorTree {
    pub fn new(root: Box<dyn BehaviorNode>) -> Self {
        Self { root }
    }
    pub fn tick(&mut self, world: &mut World, entity: Entity) -> BtStatus {
        self.root.tick(world, entity)
    }
}

/// Runs children left-to-right; fails on the first failure, pauses on Running.
pub struct Sequence {
    nodes: Vec<Box<dyn BehaviorNode>>,
    current: usize,
}
impl Sequence {
    pub fn new(nodes: Vec<Box<dyn BehaviorNode>>) -> Self {
        Self { nodes, current: 0 }
    }
}
impl BehaviorNode for Sequence {
    fn tick(&mut self, world: &mut World, e: Entity) -> BtStatus {
        while self.current < self.nodes.len() {
            match self.nodes[self.current].tick(world, e) {
                BtStatus::Success => self.current += 1,
                BtStatus::Running => return BtStatus::Running,
                BtStatus::Failure => {
                    self.current = 0;
                    return BtStatus::Failure;
                }
            }
        }
        self.current = 0;
        BtStatus::Success
    }
}

/// Runs children left-to-right; succeeds on the first success, pauses on Running.
pub struct Selector {
    nodes: Vec<Box<dyn BehaviorNode>>,
    current: usize,
}
impl Selector {
    pub fn new(nodes: Vec<Box<dyn BehaviorNode>>) -> Self {
        Self { nodes, current: 0 }
    }
}
impl BehaviorNode for Selector {
    fn tick(&mut self, world: &mut World, e: Entity) -> BtStatus {
        while self.current < self.nodes.len() {
            match self.nodes[self.current].tick(world, e) {
                BtStatus::Success => {
                    self.current = 0;
                    return BtStatus::Success;
                }
                BtStatus::Running => return BtStatus::Running,
                BtStatus::Failure => self.current += 1,
            }
        }
        self.current = 0;
        BtStatus::Failure
    }
}

/// Wraps an `FnMut(&mut World, Entity) -> BtStatus`.
pub struct Action<F: FnMut(&mut World, Entity) -> BtStatus>(pub F);
impl<F: FnMut(&mut World, Entity) -> BtStatus> BehaviorNode for Action<F> {
    fn tick(&mut self, world: &mut World, e: Entity) -> BtStatus {
        (self.0)(world, e)
    }
}

/// Convenience constructor for an action node.
pub fn action<F: FnMut(&mut World, Entity) -> BtStatus + 'static>(f: F) -> Box<dyn BehaviorNode> {
    Box::new(Action(f))
}

/// Inverts Success/Failure of a child (decorator).
pub struct Invert(pub Box<dyn BehaviorNode>);
impl BehaviorNode for Invert {
    fn tick(&mut self, world: &mut World, e: Entity) -> BtStatus {
        match self.0.tick(world, e) {
            BtStatus::Success => BtStatus::Failure,
            BtStatus::Failure => BtStatus::Success,
            BtStatus::Running => BtStatus::Running,
        }
    }
}

// ---- Steering -----------------------------------------------------------

/// Desired velocity toward `target` at `max_speed`.
pub fn seek(pos: Vec3, target: Vec3, max_speed: f32) -> Vec3 {
    let to = target - pos;
    let len = to.length();
    if len < 1e-5 {
        Vec3::ZERO
    } else {
        to * (max_speed / len)
    }
}

/// Like `seek` but slows down within `slow_radius` of the target.
pub fn arrive(pos: Vec3, target: Vec3, max_speed: f32, slow_radius: f32) -> Vec3 {
    let to = target - pos;
    let dist = to.length();
    if dist < 1e-5 {
        return Vec3::ZERO;
    }
    let speed = if dist < slow_radius {
        max_speed * (dist / slow_radius)
    } else {
        max_speed
    };
    to * (speed / dist)
}

/// Desired velocity directly away from `threat`.
pub fn flee(pos: Vec3, threat: Vec3, max_speed: f32) -> Vec3 {
    let away = pos - threat;
    let len = away.length();
    if len < 1e-5 {
        Vec3::ZERO
    } else {
        away * (max_speed / len)
    }
}
