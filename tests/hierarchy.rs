//! Transform hierarchy tests (M6-79).

use nova3d::ecs::World;
use nova3d::hierarchy::{hierarchy_system, Local, Parent, WorldTransform};
use nova3d::math::Vec3;
use nova3d::Transform;

#[test]
fn child_inherits_parent_transform() {
    let mut w = World::new();
    let parent = w.spawn_one(Local(Transform::at(Vec3::new(10.0, 0.0, 0.0))));
    let child = w.spawn_one(Local(Transform::at(Vec3::new(1.0, 2.0, 0.0))));
    w.insert(child, Parent(parent));

    hierarchy_system(&mut w);

    let world = w
        .get::<WorldTransform>(child)
        .expect("world transform resolved");
    let origin = world.0.transform_point(Vec3::ZERO);
    assert!(
        (origin.x - 11.0).abs() < 1e-2,
        "child x must be 11, got {}",
        origin.x
    );
    assert!(
        (origin.y - 2.0).abs() < 1e-2,
        "child y must be 2, got {}",
        origin.y
    );
}
