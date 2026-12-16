//! Undo/redo tests (M8-114).

use nova3d::ecs::World;
use nova3d_demo::undo::{Command, UndoRedo};

#[derive(Default)]
struct Counter(i32);

struct Inc;
impl Command for Inc {
    fn redo(&mut self, world: &mut World) {
        world.resource_mut::<Counter>().unwrap().0 += 1;
    }
    fn undo(&mut self, world: &mut World) {
        world.resource_mut::<Counter>().unwrap().0 -= 1;
    }
}

#[test]
fn push_undo_redo() {
    let mut w = World::new();
    w.insert_resource(Counter(0));
    let mut h = UndoRedo::new();

    h.push(Box::new(Inc), &mut w);
    h.push(Box::new(Inc), &mut w);
    assert_eq!(w.resource::<Counter>().unwrap().0, 2);

    assert!(h.undo(&mut w));
    assert_eq!(w.resource::<Counter>().unwrap().0, 1);

    assert!(h.redo(&mut w));
    assert_eq!(w.resource::<Counter>().unwrap().0, 2);

    assert!(!h.redo(&mut w), "nothing left to redo");
}
