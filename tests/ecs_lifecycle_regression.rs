use nova3d::ecs::World;

#[test]
fn stale_handle_cannot_access_or_remove_reused_entity_components() {
    let mut world = World::new();
    let stale = world.spawn_one(10i32);
    assert!(world.despawn(stale));
    let live = world.spawn_one(20i32);
    assert_eq!(stale.id, live.id);
    assert_ne!(stale.gen, live.gen);
    assert!(!world.is_alive(stale));
    assert!(!world.has::<i32>(stale));
    assert_eq!(world.get::<i32>(stale), None);
    assert!(world.get_mut::<i32>(stale).is_none());
    assert_eq!(world.remove::<i32>(stale), None);
    world.insert(stale, 100i32);
    assert_eq!(world.get::<i32>(live), Some(&20));
    assert!(world.has::<i32>(live));
}

#[test]
fn despawn_clears_all_component_stores_and_queries() {
    let mut world = World::new();
    let e = world.spawn((10i32, 5u32, true));
    assert!(world.despawn(e));
    assert_eq!(world.entity_count(), 0);
    assert_eq!(world.total_components(), 0);
    assert_eq!(world.query::<i32>().count(), 0);
    assert_eq!(world.query::<u32>().count(), 0);
    assert!(!world.despawn(e));
    let other = world.spawn_empty();
    assert_eq!(other.id, e.id);
    assert!(world.is_alive(other));
    assert!(!world.has::<i32>(other));
}

#[test]
fn removing_absent_type_does_not_create_a_storage() {
    let mut world = World::new();
    let e = world.spawn_empty();
    assert_eq!(world.storage_count(), 0);
    assert!(world.get_mut::<u64>(e).is_none());
    assert_eq!(world.remove::<u64>(e), None);
    assert_eq!(world.storage_count(), 0);
}

#[test]
fn safe_two_component_join_handles_churn() {
    let mut world = World::new();
    let mut alive = Vec::new();
    for i in 0..1000i32 {
        alive.push(world.spawn((i, i as u32)));
    }
    for (i, e) in alive.iter().enumerate() {
        if i % 2 == 0 {
            assert!(world.despawn(*e));
        }
    }
    for _ in 0..500 {
        world.spawn((1i32, 2u32));
    }
    world.for_each2_mut::<i32, u32>(|_, a, b| {
        *a += 1;
        *b += 2;
    });
    assert_eq!(world.query2::<i32, u32>().count(), 1000);
    world.for_each2_mut::<i32, i32>(|_, _, _| panic!("same type must not alias"));
}
