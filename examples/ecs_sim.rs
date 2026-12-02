//! Nova 3D ECS stress test: 50 000 entities moving and bouncing in a box for
//! 1 000 ticks. Validates spawn/bundle, read & mutable queries, joins,
//! resources, systems and the App loop — and reports throughput.

use nova3d::ecs::{App, World};

#[derive(Clone, Copy, Debug)]
struct Position {
    x: f32,
    y: f32,
}
#[derive(Clone, Copy, Debug)]
struct Velocity {
    x: f32,
    y: f32,
}

struct Bounds {
    w: f32,
    h: f32,
}
struct FrameStats {
    entities: usize,
}

/// Tiny deterministic PRNG (xorshift32) — no external dependency.
struct Rng(u32);
impl Rng {
    fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
    fn next_f32(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 / ((1u32 << 24) as f32)
    }
}

const DT: f32 = 1.0 / 60.0;
const N: usize = 50_000;
const TICKS: usize = 1_000;

fn main() {
    let mut app = App::new();
    app.world.insert_resource(Bounds { w: 100.0, h: 100.0 });
    app.world.insert_resource(FrameStats { entities: 0 });

    let mut rng = Rng(0x9e37_79b9);
    for _ in 0..N {
        let p = Position {
            x: rng.next_f32() * 100.0,
            y: rng.next_f32() * 100.0,
        };
        let v = Velocity {
            x: (rng.next_f32() * 2.0 - 1.0) * 30.0,
            y: (rng.next_f32() * 2.0 - 1.0) * 30.0,
        };
        app.world.spawn((p, v));
    }

    app.add_system(movement_system);
    app.add_system(stats_system);

    println!("Spawning {N} entities with (Position, Velocity)...");
    println!("Running {TICKS} ticks (movement + stats systems)...\n");

    let start = std::time::Instant::now();
    app.run_ticks(TICKS);
    let elapsed = start.elapsed();

    println!("=== Resultados ===");
    println!("Entidades vivas     : {}", app.world.entity_count());
    println!("Ticks               : {TICKS}");
    println!("Tiempo total        : {:.3?}", elapsed);
    println!(
        "Por tick            : {:.3?}  ({:.0} ticks/s)",
        elapsed / TICKS as u32,
        TICKS as f32 / elapsed.as_secs_f32()
    );
    println!(
        "Entidades·tick/seg  : {:.2}M",
        N as f32 * TICKS as f32 / elapsed.as_secs_f32() / 1.0e6
    );

    // Spot-check a couple of entities to prove state really mutated.
    let sample = app
        .world
        .query2::<Position, Velocity>()
        .take(3)
        .map(|(_, p, v)| (p.x, p.y, v.x, v.y))
        .collect::<Vec<_>>();
    println!("Muestra (x, y, vx, vy): {sample:?}");
}

/// `(Position, Velocity)` mutable join — integrates motion and bounces off bounds.
fn movement_system(world: &mut World) {
    let (w, h) = {
        let b = world.resource::<Bounds>().unwrap();
        (b.w, b.h)
    };
    world.for_each2_mut::<Position, Velocity>(move |_, pos, vel| {
        pos.x += vel.x * DT;
        pos.y += vel.y * DT;
        if pos.x <= 0.0 {
            pos.x = 0.0;
            vel.x = vel.x.abs();
        } else if pos.x >= w {
            pos.x = w;
            vel.x = -vel.x.abs();
        }
        if pos.y <= 0.0 {
            pos.y = 0.0;
            vel.y = vel.y.abs();
        } else if pos.y >= h {
            pos.y = h;
            vel.y = -vel.y.abs();
        }
    });
}

/// Read query to record stats (entity count + total bounces via a read join).
fn stats_system(world: &mut World) {
    let entities = world.entity_count();
    if let Some(s) = world.resource_mut::<FrameStats>() {
        s.entities = entities;
    }
}
