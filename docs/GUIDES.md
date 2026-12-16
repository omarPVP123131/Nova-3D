# Nova 3D — Guides

## Getting Started (5 minutes)

```bash
cargo run --release -p nova3d-demo --bin nova-demo  # render the showcase scene
cargo run --release -p nova3d-demo --bin nova-demo -- --ascii           # see it in the terminal
cargo run --release -p nova3d-demo --bin nova-demo -- --mode depth      # depth visualization
cargo run --release -p nova3d-demo --bin nova-demo -- --frames 36       # orbit animation
```

## Core Concepts

### ECS (Entity Component System)
Everything in your game is an **entity** with **components**, processed by **systems**.
```rust
let mut world = World::new();
world.spawn((Transform::at(pos), Velocity3D::default(), Health(100)));
app.add_system(combat_system);
```

### Rendering
Nova renders **software** (CPU) to a framebuffer. The `Renderer` wraps a `Backend`:
```rust
let fb = renderer.render(&scene, &camera);
fb.save_png("out.png")?;
```

### Headless Observability
See the engine without a display:
```rust
let report = nova3d::diagnostics::analyze(&fb, bg);
println!("{}", report.to_text());
println!("{}", nova3d::diagnostics::ascii_art(&fb, 80));
```

### Physics + Character Controller
```rust
app.add_system(character_move_system);
app.add_system(physics_integrate);
app.add_system(physics_collide);
```

### Pathfinding + RTS Commands
```rust
let path = astar(&grid, start, goal)?;
select_in_box(&mut world, min, max);
command_move(&mut world, target, speed);
```

## Debugging Tips
- `--mode depth` / `--mode normals` for visual debugging.
- `Profile` resource for per-stage timings.
- Golden hash regression test catches unintended visual changes.
- `world_summary()` for ECS population.
