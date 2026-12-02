//! Serialization (save/load) tests (M8-111).

use nova3d::ecs::World;
use nova3d::math::{Quat, Vec3};
use nova3d::serialize::{deserialize, load_into_world, serialize_world, Name};
use nova3d::Transform;
use std::collections::HashMap;

fn hero_tf() -> Transform {
    Transform::at(Vec3::new(1.0, 2.0, 3.0))
        .with_rotation(Quat::from_axis_angle(Vec3::UP, 0.7))
        .with_scale(Vec3::new(2.0, 2.0, 2.0))
}

#[test]
fn roundtrips_named_transforms_losslessly() {
    let mut w = World::new();
    w.spawn((Name("hero".into()), hero_tf()));
    w.spawn((
        Name("enemy".into()),
        Transform::at(Vec3::new(-1.0, -2.0, -3.0)),
    ));

    let bytes = serialize_world(&w);
    assert!(!bytes.is_empty());

    let mut w2 = World::new();
    let n = load_into_world(&mut w2, &bytes).unwrap();
    assert_eq!(n, 2);

    let map: HashMap<String, Transform> = w2
        .query2::<Name, Transform>()
        .map(|(_, name, t)| (name.0.clone(), t.clone()))
        .collect();

    let hero = map.get("hero").expect("hero restored");
    assert_eq!(hero.position, Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(hero.rotation, Quat::from_axis_angle(Vec3::UP, 0.7));
    assert_eq!(hero.scale, Vec3::new(2.0, 2.0, 2.0));

    let enemy = map.get("enemy").expect("enemy restored");
    assert_eq!(enemy.position, Vec3::new(-1.0, -2.0, -3.0));
}

#[test]
fn empty_world_serializes_to_header_only() {
    let w = World::new();
    let bytes = serialize_world(&w);
    let entries = deserialize(&bytes).unwrap();
    assert!(entries.is_empty());
}

#[test]
fn corrupt_input_is_an_error() {
    assert!(deserialize(&[0xff, 0xff, 0xff]).is_err());
}
