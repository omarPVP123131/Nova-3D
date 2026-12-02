//! System scheduler (roadmap M8-105): run systems grouped into ordered stages
//! (barriers), so independent stages can later be parallelized.

use crate::ecs::World;
use std::collections::BTreeMap;

type StageSystems = Vec<Box<dyn FnMut(&mut World)>>;

#[derive(Default)]
pub struct Scheduler {
    stages: BTreeMap<u32, StageSystems>,
}

impl Scheduler {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a system to numeric `stage` (lower runs first).
    pub fn add(&mut self, stage: u32, system: impl FnMut(&mut World) + 'static) -> &mut Self {
        self.stages.entry(stage).or_default().push(Box::new(system));
        self
    }

    /// Run every stage in ascending order.
    pub fn run(&mut self, world: &mut World) {
        for systems in self.stages.values_mut() {
            for s in systems.iter_mut() {
                s(world);
            }
        }
    }

    pub fn stage_count(&self) -> usize {
        self.stages.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_stages_in_order() {
        let mut s = Scheduler::new();
        s.add(0, |w| {
            w.insert_resource(Order(0));
        });
        s.add(1, |w| {
            w.resource_mut::<Order>().unwrap().0 = 1;
        });
        let mut w = World::new();
        s.run(&mut w);
        assert_eq!(w.resource::<Order>().unwrap().0, 1);
        assert_eq!(s.stage_count(), 2);
    }

    #[derive(Default)]
    struct Order(i32);
}
