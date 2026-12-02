//! ECS stress tests: large worlds, churn with generational safety, determinism.
//! Heavy scenarios are `#[ignore]`d so `cargo test` stays fast; run them with
//! `cargo test --release -- --ignored`.

use nova3d::ecs::World;

#[derive(Copy, Clone, Debug, PartialEq)]
struct Pos {
    x: f32,
    y: f32,
}
#[derive(Copy, Clone, Debug, PartialEq)]
struct Vel {
    x: f32,
    y: f32,
}

#[test]
fn stress_many_entities_move() {
    let mut w = World::new();
    const N: usize = 100_000;
    for i in 0..N {
        let f = i as f32 * 0.001;
        w.spawn((Pos { x: f, y: f }, Vel { x: 1.0, y: 0.0 }));
    }
    assert_eq!(w.entity_count(), N);

    for _ in 0..50 {
        w.for_each2_mut::<Pos, Vel>(|_, p, v| {
            p.x += v.x;
        });
    }
    // Entities must have moved (x != y for most).
    let moved = w
        .query::<Pos>()
        .filter(|(_, p)| (p.x - p.y).abs() > 0.1)
        .count();
    assert!(
        moved > N / 2,
        "expected most entities to have moved, got {moved}"
    );
}

#[test]
fn churn_generation_safety() {
    let mut w = World::new();
    let mut handles = Vec::new();
    for _ in 0..2000 {
        handles.push(w.spawn_one(Pos { x: 1.0, y: 1.0 }));
    }
    // Despawn every other entity.
    for (i, h) in handles.iter().enumerate() {
        if i % 2 == 0 {
            assert!(w.despawn(*h));
        }
    }
    // Despawned handles must be dead; survivors alive.
    for (i, h) in handles.iter().enumerate() {
        let present = w.get::<Pos>(*h).is_some();
        if i % 2 == 0 {
            assert!(!present, "despawned handle {i} still present");
        } else {
            assert!(present, "survivor {i} vanished");
        }
    }
    // Recycle a bunch of slots; stale handles must remain dead.
    for _ in 0..800 {
        w.spawn_one(Pos { x: 2.0, y: 2.0 });
    }
    for (i, h) in handles.iter().enumerate() {
        if i % 2 == 0 {
            assert!(
                w.get::<Pos>(*h).is_none(),
                "stale handle {i} resurrected by recycling"
            );
        }
    }
    // Survivor data untouched by recycling.
    for (i, h) in handles.iter().enumerate() {
        if i % 2 == 1 {
            assert_eq!(w.get::<Pos>(*h), Some(&Pos { x: 1.0, y: 1.0 }));
        }
    }
}

#[test]
fn ecs_is_deterministic() {
    fn snapshot() -> Vec<(f32, f32)> {
        let mut w = World::new();
        for i in 0..5_000 {
            let f = i as f32 * 0.1;
            w.spawn((Pos { x: f, y: f }, Vel { x: 0.5, y: -0.25 }));
        }
        for _ in 0..10 {
            w.for_each2_mut::<Pos, Vel>(|_, p, v| {
                p.x += v.x;
                p.y += v.y;
            });
        }
        w.query::<Pos>().map(|(_, p)| (p.x, p.y)).collect()
    }
    assert_eq!(
        snapshot(),
        snapshot(),
        "ECS simulation must be deterministic"
    );
}

#[test]
#[ignore]
fn stress_one_million_entities() {
    let mut w = World::new();
    for i in 0..1_000_000u32 {
        w.spawn_one(Pos {
            x: i as f32,
            y: 0.0,
        });
    }
    assert_eq!(w.entity_count(), 1_000_000);
    let t = std::time::Instant::now();
    let count = w.query::<Pos>().count();
    let iter_ms = t.elapsed().as_secs_f32() * 1000.0;
    assert_eq!(count, 1_000_000);
    println!("iterate 1M entities: {iter_ms:.1} ms");
}
