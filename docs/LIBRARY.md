# Nova 3D — Guía de la Biblioteca

> Motor de simulación y render 3D en Rust puro. Renderer CPU (software) y
> GPU (wgpu) con paridad exacta. Todo determinista por semilla.

---

## Instalación

```toml
[dependencies]
nova3d = { path = "ruta/a/nova3d" }
```

O copia el directorio `nova3d/` a tu proyecto y añádelo como dependencia.

### Features

| Feature | Qué activa | Default |
|---|---|---|
| (ninguno) | Renderer CPU + todo el motor | ✓ |
| `gpu` | Backend wgpu (Vulkan/DX12/Metal) | — |
| `audio` | Salida de audio real (cpal) | — |

```toml
[dependencies]
nova3d = { path = "../nova3d", features = ["gpu", "audio"] }
```

---

## 1. Matemáticas (`nova3d::math`)

```rust
use nova3d::math::{Vec3, Mat4, Quat, Vec2};

// Vectores
let a = Vec3::new(1.0, 2.0, 3.0);
let b = Vec3::new(4.0, 5.0, 6.0);
let c = a + b;              // adición
let d = a.dot(b);           // producto punto
let e = a.cross(b);         // producto cruz
let n = a.normalize();      // normalizado
let len = a.length();       // magnitud

// Matrices (row-major, M·v)
let ident = Mat4::identity();
let persp = Mat4::perspective(std::f32::consts::PI / 4.0, 16.0 / 9.0, 0.1, 100.0);
let ortho = Mat4::orthographic(-10.0, 10.0, -7.5, 7.5, 1.0, 100.0);
let punto = persp.transform_point(Vec3::new(0.0, 0.0, -5.0));

// Quaternions
let rot = Quat::from_axis_angle(Vec3::UP, std::f32::consts::PI / 2.0);
let rot2 = Quat::from_euler(0.1, 0.5, 0.0);
let matriz = rot.to_mat4();
```

---

## 2. Escena y objetos (`nova3d::scene`)

```rust
use nova3d::{Scene, Object, Material, Color, Light, Camera, Transform};
use nova3d::primitives;
use nova3d::math::Vec3;

let mut scene = Scene::new();
scene.background = Color::rgb(0.05, 0.05, 0.08);

// Crear un cubo rojo en (0, 1, 0)
let mat = Material::shiny(Color::rgb(0.8, 0.2, 0.2), 32.0);
let obj = Object::new(primitives::cube(1.0), mat)
    .with_transform(&Transform::at(Vec3::new(0.0, 1.0, 0.0)));
scene.add_object(obj);

// Esfera con textura de tablero
let tex = nova3d::Texture::checker(64, 8, Color::rgb(0.2, 0.2, 0.2), Color::rgb(0.8, 0.8, 0.8));
let mat_tex = Material::textured(tex);
scene.add_object(
    Object::new(primitives::sphere(1.5, 32, 24), mat_tex)
        .with_transform(&Transform::at(Vec3::new(3.0, 1.5, 0.0)))
);

// Plano del suelo
let suelo = Object::new(
    primitives::plane(20.0, 20.0, 1, 1),
    Material::matte(Color::rgb(0.3, 0.3, 0.35)),
);
scene.add_object(suelo);

// Luces
scene.add_light(Light::ambient(Color::rgb(0.2, 0.2, 0.25), 0.5));
scene.add_light(Light::directional(Vec3::new(0.3, -1.0, 0.2), Color::WHITE, 1.0));
scene.add_light(Light::point(Vec3::new(2.0, 4.0, 2.0), Color::rgb(1.0, 0.8, 0.6), 2.5, 12.0));
scene.add_light(Light::spot(
    Vec3::new(0.0, 5.0, 0.0),
    Vec3::new(0.0, -1.0, 0.0),
    Color::WHITE, 3.0, 15.0,
    15f32.to_radians(), 30f32.to_radians(),
));
```

### Materiales disponibles

```rust
Material::matte(albedo)                         // sin especular
Material::shiny(albedo, shininess)              // Blinn-Phong
Material::textured(Texture)                     // con textura difusa
Material { albedo, specular, shininess, diffuse_texture, .. } // personalizado
```

### Primitivas

```rust
primitives::cube(size)                    // cubo centrado
primitives::sphere(radius, seg_u, seg_v)  // esfera UV
primitives::plane(width, depth, seg_x, seg_z) // plano horizontal
primitives::torus(major, minor, seg_major, seg_minor)
```

### Cargar mallas OBJ

```rust
let mesh = nova3d::gltf::load_obj("modelo.obj")?;
scene.add_object(Object::new(mesh, Material::matte(Color::WHITE)));
```

---

## 3. Cámara

```rust
use nova3d::Camera;

// Perspectiva (para vista en 1ª persona)
let cam = Camera::new(
    Vec3::new(0.0, 2.0, 10.0),   // posición
    Vec3::new(0.0, 1.0, 0.0),    // objetivo (mira hacia)
    std::f32::consts::PI / 3.0,   // FOV vertical (radianes)
    16.0 / 9.0,                   // aspect ratio
);

// Ortográfica (para vistas técnicas / debug)
let cam2 = Camera::orthographic(
    Vec3::new(20.0, 20.0, 20.0),
    Vec3::ZERO,
    15.0, 10.0,   // half_width, half_height
    1.0, 100.0,   // near, far
);

// Cámara orbital (para inspección)
let cam3 = Camera::orbital(
    Vec3::ZERO,        // objetivo
    15.0,              // distancia
    0.5,               // elevación (radianes)
    0.8,               // azimuth (radianes)
    std::f32::consts::PI / 3.0,
    16.0 / 9.0,
);
```

---

## 4. Render CPU (software — sin GPU necesaria)

```rust
use nova3d::Renderer;

// Renderizar a un framebuffer en memoria
let renderer = Renderer::new(800, 600);
let framebuffer = renderer.render(&scene, &camera);

// Guardar como PNG
framebuffer.save_png("salida.png")?;

// Acceder a los píxeles directamente
for pixel in &framebuffer.pixels {
    let (r, g, b, a) = (pixel.color[0], pixel.color[1], pixel.color[2], pixel.color[3]);
    let depth = pixel.depth;
}
```

### Modos de render

```rust
use nova3d::{Renderer, RenderMode};

// Shaded (default): Blinn-Phong completo
let fb = Renderer::new(800, 600).render(&scene, &cam);

// Depth: visualizar el buffer de profundidad
let fb = Renderer::with_mode(800, 600, RenderMode::Depth).render(&scene, &cam);

// Normals: visualizar normales del mundo (debug)
let fb = Renderer::with_mode(800, 600, RenderMode::Normals).render(&scene, &cam);
```

### Sombras (CPU)

```rust
use nova3d::{Renderer, SoftwareBackend, RenderMode};

// 1) Generar shadow map desde la luz
let shadow_cam = Camera::orthographic(
    light_pos, Vec3::ZERO, 10.0, 7.5, 1.0, 50.0,
);
let shadow_renderer = Renderer::with_mode(1024, 768, RenderMode::Depth);
let shadow_fb = shadow_renderer.render(&scene, &shadow_cam);
let shadow_map: Vec<f32> = shadow_fb.pixels.iter().map(|p| p.depth).collect();
let light_vp = shadow_cam.view_projection();

// 2) Renderizar con sombras inline
let backend = SoftwareBackend {
    shadow_map: Some(shadow_map),
    shadow_width: 1024,
    shadow_height: 768,
    shadow_vp: Some(light_vp),
    shadow_bias: 0.008,
    shadow_pcf: 3,
    shadow_darkness: 0.5,
    ..SoftwareBackend::new(800, 600)
};
let fb = Renderer::with_backend(800, 600, Box::new(backend)).render(&scene, &cam);
```

---

## 5. Render GPU (wgpu — requiere feature `gpu`)

```rust
use nova3d::gpu_backend::{GpuBackend, GpuCullMode, GpuFxParams};

// Inicializar
let backend = GpuBackend::new(800, 600)?;

// Renderizar (incluye readback a CPU)
let framebuffer = backend.render_scene(&scene, &camera);

// Renderizar con efectos de postproceso
let fx = GpuFxParams {
    vignette: 0.4,
    grain: -15.0,
    chroma_shift: 2,
    scanlines: true,
};
let fb = backend.render_with_fx(&scene, &camera, &fx);

// Culling de back faces (validado: CCW es correcto)
backend.set_backface_culling(GpuCullMode::BackCcw);

// Optimización: geometría estática subida UNA vez
backend.set_static_scene(&scene, 50); // primeros 50 objetos son estáticos

// Información del adaptador
println!("GPU: {}", backend.adapter_info);
println!("Draw calls: {}", backend.draw_calls());
```

### Ventana en tiempo real (winit + wgpu)

```rust
use nova3d::gpu_backend::GpuBackend;
use winit::event_loop::EventLoop;

let event_loop = EventLoop::new()?;
let window = event_loop.create_window(...)?;
let (instance, _) = GpuBackend::instance_from_env();
let surface = instance.create_surface(window.clone())?;
let backend = GpuBackend::new_with_surface(&instance, &surface, 800, 600)?;

// En el loop de render:
let frame = surface.get_current_texture()?;
let view = frame.texture.create_view(&Default::default());
backend.render_to_views(&scene, &camera, &view, &depth_view, surface_format);
frame.present();
```

---

## 6. Física (`nova3d::physics`)

```rust
use nova3d::physics::{Aabb, World as PhysicsWorld};

// AABB (bounding box alineado a ejes)
let a = Aabb { min: Vec3::new(0.0, 0.0, 0.0), max: Vec3::new(1.0, 1.0, 1.0) };
let b = Aabb { min: Vec3::new(0.5, 0.5, 0.5), max: Vec3::new(1.5, 1.5, 1.5) };

if a.intersects(&b) {
    println!("Colisión detectada");
}

// Calcular intersección
let overlap = a.intersection(&b);

// Ray-cast
let hit = a.ray_intersect(
    Vec3::new(-1.0, 0.5, 0.5),  // origen
    Vec3::new(1.0, 0.0, 0.0),    // dirección
);
if let Some(t) = hit {
    println!("Impacto a distancia {t}");
}
```

---

## 7. ECS — Entity Component System

```rust
use nova3d::{World, Entity, Component};

// Definir componentes
#[derive(Clone, Debug)]
struct Position(Vec3);

#[derive(Clone, Debug)]
struct Velocity(Vec3);

#[derive(Clone, Debug)]
struct Mass(f32);

// Crear el mundo ECS
let mut world = World::new();

// Spawnear entidades
let e1 = world.spawn()
    .insert(Position(Vec3::new(0.0, 10.0, 0.0)))
    .insert(Velocity(Vec3::new(0.0, 0.0, 0.0)))
    .insert(Mass(1.0))
    .id();

let e2 = world.spawn()
    .insert(Position(Vec3::new(5.0, 0.0, 0.0)))
    .insert(Mass(100.0))
    .id();

// Query: iterar entidades con Position + Velocity
world.query::<(&mut Position, &Velocity)>().for_each(|(pos, vel)| {
    pos.0 += vel.0 * dt;
});

// Sistema de gravedad
fn gravity_system(world: &mut World, dt: f32) {
    world.query::<(&mut Velocity, &Mass)>().for_each(|(vel, mass)| {
        vel.0.y -= 9.81 * mass.0.min(1.0) * dt;
    });
}
```

---

## 8. Pathfinding (A*)

```rust
use nova3d::{Grid, astar};

// Crear un grid (false = transitable, true = bloqueado)
let mut grid = Grid::new(32, 32);
grid.set_blocked(10, 10, true);
grid.set_blocked(11, 10, true);
grid.set_blocked(12, 10, true);

// Encontrar camino
let path = astar(&grid, (0, 0), (31, 31));
if let Some(cells) = path {
    println!("Camino de {} pasos", cells.len());
    for (x, y) in cells {
        println!("  → ({x}, {y})");
    }
}
```

---

## 9. Texturas

```rust
use nova3d::Texture;

// Procedurales
let checker = Texture::checker(64, 8, Color::rgb(0.1, 0.1, 0.1), Color::rgb(0.9, 0.9, 0.9));
let solid = Texture::solid(Color::rgb(0.5, 0.3, 0.8), 64, 64);
let gradient = Texture::sky_gradient(64, 64, Color::BLUE, Color::WHITE);

// Cargar desde archivo (PNG, JPEG)
let loaded = Texture::load("textura.png")?;

// Muestrear
let color = checker.sample(0.5, 0.5, FilterMode::Bilinear);
```

---

## 10. Audio (requiere feature `audio`)

```rust
use nova3d::audio::{AudioMixer, Channel};
use nova3d::audio_out::AudioOutput;

// Abrir el dispositivo de audio
let output = AudioOutput::new()?;

// Generar un tono
let sr = output.sample_rate();
let samples: Vec<f32> = (0..sr)
    .map(|i| (i as f32 * 440.0 * 2.0 * std::f32::consts::PI / sr as f32).sin() * 0.3)
    .collect();

// Reproducir
output.play(Channel::new(samples));

// Audio espacial
let vol = nova3d::audio_wav::spatial_volume(
    Vec3::new(0.0, 0.0, 0.0),  // oyente
    Vec3::new(5.0, 0.0, 0.0),  // fuente
    15.0,                        // rango máximo
);
let mut ch = Channel::new(samples);
ch.volume = vol;
ch.pan = 0.5; // 50% derecha
output.play(ch);
```

---

## 11. Postproceso (CPU)

```rust
use nova3d::postprocess;

// Después de renderizar
let mut fb = renderer.render(&scene, &cam);

postprocess::vignette(&mut fb, 0.35);       // oscurecer bordes
postprocess::bloom(&mut fb, 0.65, 0.4);      // resplandor
postprocess::fog(&mut fb, color, near, far); // niebla
```

---

## 12. Generación procedural

```rust
use nova3d::procgen::{self, DungeonConfig};
use nova3d::town::{self, TownConfig};

// Mazmorra BSP
let dungeon = procgen::dungeon(DungeonConfig {
    seed: 42,
    size: 48,
    ..Default::default()
});
println!("{}", dungeon.ascii()); // mapa ASCII

// Pueblo con calles
let town = town::town(TownConfig {
    seed: 42,
    size: 64,
    ..Default::default()
});
println!("{}", town.ascii());
```

---

## 13. Guardar / cargar

```rust
use nova3d::serialize;

// Serializar entidades con Name + Transform
let data = serialize::serialize_world(&world);
std::fs::write("save.bin", data)?;

// Cargar
let data = std::fs::read("save.bin")?;
serialize::load_into_world(&mut world, &data)?;
```

---

## 14. Depuración y observabilidad

```rust
use nova3d::diagnostics;

// Análisis del frame
let report = diagnostics::analyze(&framebuffer);
println!("Cobertura: {:.1}%", report.coverage * 100.0);
println!("Profundidad min/max: {}/{}", report.depth_min, report.depth_max);

// Vista ASCII del framebuffer (8x8 a 80x40)
let art = diagnostics::ascii_art(&framebuffer, 80, 40);
println!("{art}");
```

---

## Ejemplos ejecutables

```bash
# Render de la escena showcase a PNG
cargo run --release

# Simulación ECS con física
cargo run --release --example ecs_sim

# Pathfinding visual en ASCII
cargo run --release --example pathfinding_ascii

# Benchmark del renderer GPU
cargo run --release --features gpu --example gpu_demo

# Ventana interactiva con WASD
cargo run --release --example window_demo

# Validar shaders WGSL (sin GPU)
cargo run --example wgsl_check

# Demo de audio
cargo run --release --features audio --example audio_demo
```

---

## Arquitectura

```
┌─────────────────────────────────────────────────┐
│                  Tu aplicación                   │
├─────────────────────────────────────────────────┤
│  Scene ──► Renderer (CPU) ──► Framebuffer ──► PNG │
│     │                                             │
│     └────► GpuBackend (GPU/wgpu) ──► Framebuffer  │
│                   │           ──► Ventana (winit) │
├─────────────────────────────────────────────────┤
│  ECS World ──► Systems ──► Física/IA/Audio        │
├─────────────────────────────────────────────────┤
│  Math: Vec3 · Mat4 · Quat · Curvas · Ruido       │
└─────────────────────────────────────────────────┘
```

Todos los sistemas son independientes: puedes usar solo el math, solo el
renderer CPU, solo el ECS, o todo junto. Sin dependencias obligatorias
más allá de `image` e `rayon`.
