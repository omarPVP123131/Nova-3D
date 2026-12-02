# Nova 3D — Cookbook

Common recipes, copy-paste ready.

## Spawn a player entity
```rust
world.spawn((
    KinematicBody::default(),
    BoxCollider { half: Vec3::new(0.4, 0.9, 0.4) },
    Velocity3D::default(),
    CharacterController::default(),
    FpsController::default(),
    Transform::at(Vec3::new(0.0, 1.0, 0.0)),
));
```

## Make a unit patrol with behavior trees
```rust
let bt = BehaviorTree::new(Box::new(Selector::new(vec![
    action(|w, e| { /* chase if close */ BtStatus::Failure }),
    action(|w, e| { /* patrol waypoints */ BtStatus::Running }),
])));
bt.tick(&mut world, entity);
```

## Apply postprocess chain
```rust
render_extras::ssao(&mut fb, 2, 8.0);
postprocess::bloom(&mut fb, 0.7, 0.5);
postprocess::vignette(&mut fb, 0.5);
color_space::tonemap_aces(&mut fb);
```

## Save and load a game
```rust
let bytes = serialize_world(&world);
std::fs::write("save.nova", &bytes)?;
let data = std::fs::read("save.nova")?;
load_into_world(&mut world, &data)?;
```

## Render shadows
```rust
let shadow_fb = renderer.render(&scene, &light_camera);
let depths: Vec<f32> = shadow_fb.pixels.iter().map(|p| p.depth).collect();
shadow::apply_shadows(&mut fb, &depths, w, h, &light_vp, &cam_inv_vp, 0.005, 3, 0.5);
```

## Create a procedural texture
```rust
let tex = procedural::noise_texture(128, 42, Color::BLACK, Color::WHITE);
```

## Use the framegraph
```rust
let mut fg: FrameGraph<Vec<&str>> = FrameGraph::new();
fg.pass("geometry", |ctx| ctx.push("geo"));
fg.pass("shadow", |ctx| ctx.push("shadow"));
fg.pass("postfx", |ctx| ctx.push("post"));
fg.execute(&mut ctx);
```
