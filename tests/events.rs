//! Typed event bus tests (M8-106).

use nova3d::ecs::World;
use nova3d::Events;

#[test]
fn events_round_trip_as_resource() {
    let mut w = World::new();
    w.insert_resource(Events::<i32>::new());

    w.resource_mut::<Events<i32>>().unwrap().send(7);
    w.resource_mut::<Events<i32>>().unwrap().send(9);
    assert_eq!(w.resource::<Events<i32>>().unwrap().len(), 2);

    let drained = w.resource_mut::<Events<i32>>().unwrap().drain();
    assert_eq!(drained, vec![7, 9]);
    assert!(w.resource::<Events<i32>>().unwrap().is_empty());
}
