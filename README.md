# Nova 3D

**Nova 3D** is a from-scratch **software** (CPU) 3D rendering engine written in Rust.
The entire core graphics pipeline runs on the CPU and is parallelized across
cores with [`rayon`](https://docs.rs/rayon) — no OpenGL, no Vulkan required.

An **optional GPU backend** (`gpu` feature) built on [wgpu](https://wgpu.rs) 22
(Vulkan/DX12/Metal) is also available for the same scenes; see
[`GPU_TESTING.md`](docs/GPU_TESTING.md).

It is a **pure library** — the engine ships no binary. The playable demo lives
in a separate `nova3d-demo` crate and is **not** part of the engine product.

> **Texture API change:** textures now use shared copy-on-write pixels and
> content revisions. See [`INFORME-RECURSOS-Y-VENTANA.md`](docs/informes/INFORME-RECURSOS-Y-VENTANA.md)
> for migration, measurements, the experimental GPU-window example, and test limits.
> Optional GPU mipmaps, tradeoffs, and measured limits: [`INFORME-MIPMAPS-CPU-GPU.md`](docs/informes/INFORME-MIPMAPS.md).
> CPU-first legacy profile and performance results: [`INFORME-PERFIL-LEGACY.md`](docs/informes/INFORME-PERFIL-LEGACY.md).

---

## Features

| Area | What's implemented |
|------|--------------------|
| **Math** | `Vec2/3/4`, `Mat4` (with Gauss–Jordan inverse), unit quaternions |
| **Pipeline** | Model → View → Projection, frustum clipping (Sutherland–Hodgman, all 6 planes), perspective divide, viewport transform |
| **Rasterization** | Edge-function coverage, **perspective-correct** attribute interpolation, incremental edge stepping, Z-buffer, multi-core band parallelism |
| **Texturing** | Nearest & bilinear sampling, repeat wrapping, procedural generators (checker, gradient, solid) + PNG/JPEG loading |
| **Lighting** | Ambient + directional + point lights, **Blinn-Phong** shading |
| **Shading modes** | `Flat`, `Gouraud`, and `Phong` (per-fragment) |
| **Assets** | Built-in procedural meshes (cube, sphere, plane, torus) and a Wavefront **OBJ** importer |
| **Output** | Renders to an in-memory framebuffer and saves PNGs |

---

## Workspace

The engine is a **Cargo workspace of 8 crates** behind a compatibility
facade (`nova3d`, in `src/`, which only re-exports — public paths are
unchanged):

| Crate | Contents |
|---|---|
| `nova3d-math` | vectors, matrices, quaternions, dual quats, curves, easing, geometry |
| `nova3d-core` | color, meshes, textures, materials, primitives, noise, `mesh_binary` |
| `nova3d-scene` | `Scene`/`Object`/`Transform`, cameras, lights |
| `nova3d-render` | the whole CPU pipeline: rasterizer, framebuffer, clip, shadows, fog, retro style, postprocess, batching |
| `nova3d-assets` | GLTF/GLB (static + animated via feature), OBJ, atlases, VFS |
| `nova3d-ecs` | world, queries, systems, scheduling, events |
| `nova3d-gpu` | the wgpu backend (kept out of `default-members`: daily builds skip ash) |
| `nova3d-audio` | channels, WAV, cpal output (feature) |

A ninth crate, **`nova3d-demo`** (`crates/nova3d-demo/`), hosts the game layer —
gameplay, AI, physics, pathfinding, particles, editor, strategy, UI, i18n,
the flat controller, the showcase world and the `nova-demo` binary. It is
outside `default-members`: building or testing the engine by default never
compiles demo code. The compatibility facade (`src/lib.rs`) keeps the general
utility modules (`showcase`, `world_render`, `multi_camera`, `serialize`,
`diagnostics`, `hierarchy`, `perf_ci`, `hardening`, `errors`, `logging`,
`macros`, `gizmo`) and re-exports the crates' public APIs; public paths are
unchanged.
See [`docs/ARQUITECTURA.md`](docs/ARQUITECTURA.md) and
[`docs/CRATES.md`](docs/CRATES.md).

## ECS migration note

Entity lifecycle is now managed only through `World`. `World::entities` is
private: use `world.spawn_empty()` to create an empty entity,
`world.despawn(entity)` to remove it and `world.entities()` to iterate.
Use `world.is_alive(entity)` to check a generational handle. This is a breaking
change to the pre-1.0 API. `Arena::alloc_bytes` now accepts only nonzero
power-of-two alignment values and can consume padding to align the address.

## Build the engine

Requirements: a stable Rust toolchain (MSRV **1.88**; tested with 1.100.1), a C
compiler, and on Linux the window libraries used by `minifb` (`libx11-dev`;
Wayland dev packages if applicable). On modest machines or CI, limiting
parallelism with `-j1` keeps memory usage low.

Building or testing the workspace from the repository root compiles **only the
8 engine crates** (`default-members` excludes the demo and the GPU crate):

```bash
cd nova3d

# Build the engine library (no binary — it is a library)
cargo build --release

# Engine test suite
cargo test --release                 # 255 tests, a few seconds
cargo test --release -- --ignored    # heavy stress / benchmarks
```

Optional engine features: `gpu` (wgpu backend), `audio` (cpal output),
`animated-gltf`, `image-formats`, `network`, `editor`.

```bash
# GPU backend (wgpu 22, requires the `gpu` feature) — see GPU_TESTING.md
cargo run --release --features gpu --example gpu_demo

# CPU window (interactive scene)
cargo run --release --example window_demo

# Real audio output (cpal, requires the `audio` feature)
cargo run --release --features audio --example audio_demo

# GPU shader validation without a GPU
cargo run -p nova3d-gpu --example wgsl_check
```

## Build the demo (optional)

The demo is the playable game layer. It is **not** built by default; opt in
per command with `-p nova3d-demo`:

```bash
# Headless render of the showcase world (writes render.png by default)
cargo run --release -p nova3d-demo --bin nova-demo

# Custom resolution / output path
cargo run --release -p nova3d-demo --bin nova-demo -- --size 1280x720 --out scene.png

# Render a 36-frame orbiting turntable into frames/
cargo run --release -p nova3d-demo --bin nova-demo -- --frames 36

# Render your own model
cargo run --release -p nova3d-demo --bin nova-demo -- path/to/model.obj --frames 24

# Interactive technical demo (window, WASD + mouse look)
cargo run --release -p nova3d-demo --example demo_tecnica_mvp
# …or with the GPU backend
cargo run --release -p nova3d-demo --features gpu --example demo_tecnica_mvp -- --gpu

# Demo test suite (107 tests)
cargo test --release -p nova3d-demo
```

The demo's `gpu`/`audio` features forward to the engine's; the demo examples
(`demo_tecnica_mvp`, `pathfinding_ascii`, `generar_sonidos_demo`) compile with
their crate.

> The default image formats are PNG and JPEG. Enable `image-formats` to restore the additional formats provided by the `image` crate.
> The archive does not include the earlier `gpu_window`, `procgen_demo`, or `horror_playground` examples.

> Use `--release`. The software rasterizer needs all the optimization the
> compiler can give it; a debug build is many times slower.

---

## Use it as a library

```rust
use nova3d::*;
use nova3d::math::Vec3;
use nova3d::primitives;

fn main() {
    let aspect = 1024.0 / 640.0;
    let camera = Camera::orbital(Vec3::ZERO, 5.0, 0.6, 0.4, 60.0_f32.to_radians(), aspect);

    let mut scene = Scene::new();
    scene.background = Color::rgb(0.1, 0.1, 0.12);
    scene.add_object(
        Object::new(primitives::sphere(1.5, 48, 32), Material::shiny(Color::RED, 64.0))
            .with_transform(&Transform::at(Vec3::new(0.0, 1.5, 0.0))),
    );
    scene.add_light(Light::ambient(Color::WHITE, 0.3));
    scene.add_light(Light::directional(Vec3::new(0.0, -1.0, -0.3), Color::WHITE, 1.0));

    let renderer = Renderer::new(1024, 640);
    let frame = renderer.render(&scene, &camera);
    frame.save_png("ball.png").unwrap();
}
```

---

## How it works

### Pipeline

```
 for each object / triangle
   world_pos  = Model · pos          normal = transpose(inverse(Model)) · n
   clip_pos   = (Projection · View) · world_pos
   polygon    = clip_triangle(clip_pos, all 6 frustum planes)   <-- CPU clipping
   for each resulting triangle: perspective divide -> screen space
 for each screen-space triangle (parallel, per horizontal band)
   edge functions + barycentric -> coverage
   perspective-correct interp of uv / normal / world_pos
   Z-test  ->  fragment shader (Blinn-Phong)  ->  color buffer
```

### Why bands?

The framebuffer is sliced into horizontal bands (default 32 px tall). Each band
is handed to exactly one `rayon` task, so threads never contend on the same
pixels and no locking is needed. The vertex/clip setup runs once, serially, then
the (expensive) per-pixel work is distributed.

### Perspective correctness

Because attributes don't interpolate linearly after projection, Nova divides by
`w` at each vertex, interpolates `attribute/w` and `1/w` in screen space, then
divides back. Depth (NDC z) *is* linear in screen space, so it is interpolated
directly.

---

## Performance notes

* All hot code is plain `f32`; the inner raster loop uses **incremental** edge
  functions (one add per pixel per edge).
* Set `Renderer::band_height` larger to reduce per-band overhead, smaller for
  better load balancing. 32 is a good default.
* Enable `Renderer::cull_backfaces = true` for closed meshes with consistent
  winding (CCW front faces) to roughly halve the rasterized triangles.
* `panic = "abort"` and `lto = "thin"` are set in the release profile.

---

## Project layout

```
nova3d/
├── Cargo.toml
└── src/
    ├── lib.rs            # public API
    ├── main.rs           # demo binary + CLI
    ├── math/             # vec, mat4, quat
    ├── color.rs          # linear RGBA color
    ├── texture.rs        # sampling + procedural textures + image loading
    ├── mesh.rs           # vertex/index mesh container
    ├── obj.rs            # Wavefront OBJ importer
    ├── primitives.rs     # cube / sphere / plane / torus
    ├── material.rs       # materials + shade modes
    ├── light.rs          # ambient / directional / point lights
    ├── camera.rs         # perspective camera (incl. orbital helper)
    ├── clip.rs           # frustum clipping in clip space
    ├── rasterizer.rs     # triangle rasterization + Z-buffer
    ├── shader.rs         # Blinn-Phong fragment lighting
    ├── framebuffer.rs    # color + depth target, PNG export
    ├── scene.rs          # objects, lights, transforms
    └── renderer.rs       # orchestrates the whole pipeline
```

## Testing

Nova 3D is guarded by five layers: **unit**, **property** (`proptest`),
**integration/stress**, **performance budgets**, and **visual regression +
determinism** (golden FNV hash of the showcase frame). See
[`TESTING.md`](docs/TESTING.md) for the full strategy.

```bash
cargo test --release                 # 255 tests, a few seconds
cargo test --release -- --ignored    # heavy stress / benchmarks
```

CI (`.github/workflows/ci.yml`) runs fmt + clippy (`-D warnings`) + all tests on
every push/PR.

## Headless observability (no display needed)

You can **see what the engine renders from the terminal**, which is how we
verify it is built correctly in CI/SSH/headless:

```bash
cargo run --release -p nova3d-demo --bin nova-demo -- --ascii --size 200x120   # ASCII preview + frame report
```

- `FrameReport` — coverage, content bbox, depth range, color variety.
- `ascii_art()` — frame → text preview (` .:-=+*#%@`).
- `world_summary()` — ECS population (entities / component types / totals).
- `Profile` — per-stage timings, headless (M8-115).

Programmatic: `nova3d::diagnostics::{analyze, ascii_art, world_summary, Profile}`.

## Possible next steps

* Perspective-correct mipmapping / texture atlas support
* Shadow mapping (a second depth pass) or soft shadows
* Normal & roughness/metallic maps (move toward PBR)
* SIMD (wide `f32x8`) triangle setup and a tiled rasterizer
* Scene/transform hierarchy and frustum culling per object
* A WASM + `<canvas>` viewer for in-browser playback

### Mipmaps opcionales (CPU / GPU)

Los mipmaps están **desactivados por defecto**, sin cambios a los renderizados
anteriores. Reducen el aliasing en texturas minificadas, a costa de memoria,
tiempo de preparación y posible pérdida de detalle pixelado. Seleccione el
mismo ajuste en cada backend y el filtro en cada material:

```rust
use nova3d::texture::{FilterMode, TextureSettings};
use nova3d::{fog::FogSettings, retro_style::RetroSettings};

// material.filter = FilterMode::Nearest; // o FilterMode::Bilinear
let texturas = TextureSettings { mipmaps: true };
let imagen_cpu = cpu.render_scene_with_texture_settings(
    &escena, &camara, RetroSettings::default(), FogSettings::default(), texturas,
);
// Con la feature `gpu` y un GpuBackend ya construido:
// gpu.set_texture_settings(texturas);
// let imagen_gpu = gpu.render_with_effects(&escena, &camara,
//     RetroSettings::default(), FogSettings::default());
```

`Nearest` elige el nivel más cercano y conserva muestreo pixelado; `Bilinear`
interpola texels y mezcla niveles contiguos. CPU aproxima derivadas en cuadros
2×2 de UV con perspectiva; la GPU emplea derivadas implícitas, por lo que no se
promete igualdad exacta. CPU con MSAA calcula LOD a resolución supersampleada;
la GPU actual no tiene esa misma ruta MSAA. Los niveles se generan al primer uso,
se comparten entre clones sin modificar y se invalidan al llamar `pixels_mut`.
En GPU cambiar el ajuste invalida su caché de texturas, causando nueva carga.
Usa memoria adicional (aproximadamente un tercio del nivel base en una textura
cuadrada grande; más con dimensiones especiales) y las medias son de bytes RGBA
sin conversión sRGB ni alpha premultiplicado. Texturas transparentes pueden
mostrar bordes no deseados. Véase `INFORME-MIPMAPS-CPU-GPU.md` para pruebas y límites.

El filtro de cuatro muestras para superficies oblicuas es opcional y más caro:
`TextureQuality { mipmaps: true, anisotropic_4x: true }`, aplicado con
`SoftwareBackend::render_scene_with_texture_quality` y
`GpuBackend::set_texture_quality`. Sin mipmaps no se activa; la configuración
original permanece intacta. Es una aproximación limitada, no anisotropía de
hardware. Detalles, pruebas y costes: `INFORME-SUELO-PULIDO.md`.

### Sombras por luz (opcional)

`light_shadows::LightShadow` asocia un mapa CPU con el índice de una luz
no ambiental. `SoftwareBackend::render_scene_with_light_shadows` acepta hasta
2 mapas, validados; `GpuBackend::set_per_light_shadows` sube esos mapas. Si se
prefiere generarlos en GPU, `LightShadow::spec()` produce un
`LightShadowSpec`, o se puede construir uno directamente, y
`GpuBackend::render_per_light_shadow_maps_on_gpu` realiza dos pasadas depth
independientes sin generar mapas CPU. Para apagar solo este modo GPU y volver
al mapa antiguo use `clear_per_light_shadows()`; `clear_shadows()` apaga ambos.

Cada mapa atenúa solo la contribución de su luz, dejando el ambiente intacto.
Hay que actualizar los mapas cuando cambian luces, orden de las luces o escena;
serializar configuración y render en el mismo backend. Con lista vacía en CPU
se conserva el comportamiento legado si este estaba configurado. La ruta GPU
recrea los mapas en cada actualización y no se ha optimizado; el máximo es 2
mapas para hasta 8 luces de escena. Un único mapa en perspectiva no cubre una
luz puntual 360°. El modo antiguo sigue disponible y sigue oscureciendo la
iluminación combinada. Consulte `INFORME-SOMBRAS-POR-LUZ.md` para más límites,
pruebas y costes. La estructura pública `GpuUniforms` cambió para añadir los
campos de sombras; quienes la construyan manualmente deben actualizarla.

### Caché opcional de mapas de sombra

`light_shadows::CpuShadowCache` conserva hasta dos mapas CPU; llame a `update`
con la escena y pares `(LightShadowSpec, Camera)` actuales, y pase `maps()` a
`render_scene_with_light_shadows`. GPU ofrece
`GpuBackend::update_per_light_shadow_maps_cached(&scene, &specs)` y reutiliza
sus texturas incluso cuando debe regenerar profundidad. Ambas devuelven
`ShadowUpdateStats` con mapas renderizados, reutilizados y recursos de mapa
creados; no cuenta todas las asignaciones del proceso.

Es una **opción**, no un cambio automático. Hay que llamar a `update` antes de
renderizar tras cambios y actualizar la cámara/matriz de luz cuando esta se
mueva: la caché no deduce una cámara a partir de la posición de una luz.
Compara exactamente posiciones, índices y transformaciones, a costo lineal en
geometría y con una copia retenida; cambios geométricos regeneran ambos mapas.
El lote estático GPU sigue congelado: reconstruirlo al modificar esos objetos.
Serializar todas las operaciones GPU. Consulte `INFORME-CACHE-SOMBRAS.md` para
limitaciones, pruebas y mediciones; no siempre mejora el tiempo de cuadro.

### Diagnóstico automático para equipos reales

`examples/diagnostico_equipo.rs` abre una escena con cámara fija, mide CPU y
GPU automáticamente, y guarda un único ZIP con informe y capturas en la misma
carpeta del ejecutable. La carpeta se intenta abrir al terminar. Controles
opcionales B/N/S/C/F y Escape después de medir; no se necesitan para generar
el informe. Consulta `INFORME-DIAGNOSTICO-EQUIPO.md` para metodología, datos
recogidos y límites. Los ejecutables distribuidos están fuera del repositorio.


La versión 2 del diagnóstico enumera adaptadores disponibles por API sin
cambiar la selección, y mide niebla, sombras, filtro y caché por separado
en cuatro parejas alternadas. Consulte `INFORME-DIAGNOSTICO-V2.md` para
metodología y limitaciones; un adaptador enumerado no está probado por ello.
