# Arquitectura de Nova 3D

Mapa del motor por capas. Las descripciones de una línea son orientativas
(el nombre y las dependencias medidas mandan); el uso real verificado por
la demo está en `docs/CRATES.md` y en el repositorio de la demo.

## Capas y módulos

### 1. Núcleo matemático — crate `nova3d-math`
`math/{vec,mat4,quat}` · `dual_quat` · `curves` · `easing` · `geom`
Cero dependencias internas. Consumido por 55+ módulos del motor.
Tipos planos reexportados (`nova3d_math::Vec3`).

### 2. Escena y materiales (crate facade `nova3d`)
`scene` · `scene_extras` · `subscene` · `mesh` · `mesh_binary` ·
`primitives` · `procedural` · `material` · `texture` · `atlas` ·
`color` · `color_space` · `normal_map` · `noise` · `shader` · `obj` ·
`hdr` · `fog` · `retro_style` · `light` · `camera` · `multi_camera` ·
`transform` (en scene) · `prefab` · `serialize`
El grafo que consumen los backends: `Scene` → `Object`/`Transform` +
`Material`/`Texture` + `Light` + `Camera`.

### 3. Render CPU (`backend` = SoftwareBackend)
`rasterizer` (605 líneas: rasterización software) · `renderer` ·
`render_extras` · `pipeline_extras` · `world_render` · `framebuffer` ·
`sorting` · `culling` · `instancing` · `static_batching` · `pool` ·
`budget` · `quality` · `postprocess` · `r2t` (render-to-texture) ·
`shadow` · `light_shadows` · `picking` · `debug_lines` · `lod` ·
`anisotropic` · `skeletal` (poses software)
Camino por defecto (`feature software-render`): sin GPU, base de la
paridad CPU/GPU que la demo verifica por capturas.

### 4. Render GPU
`gpu_backend` — **3.349 líneas**, único archivo grande del motor
(wgpu 22 + bytemuck + pollster → ash/vulkan). Feature `gpu`.
Candidato declarado a dividirse (ver `docs/MEJORAS.md`).

### 5. Assets / GLTF
`gltf` · `animated_gltf` (feature `animated-gltf`) · `animation_pose` ·
`joints` · `assets` · `asset_extras` · `asset_validation` · `vfs`
Carga de GLB estático y animado (la demo de manos lo ejercita).

### 6. Audio — crate `nova3d-audio`
`audio` (canales/mezcla) · `audio_wav` (WAV) · `audio_out`
(feature `output` → cpal). La demo lo usa con `audio::Channel` y
`AudioOutput`.

### 7. ECS
`ecs/{world,entity,query,storage,system,bundle}` · `hierarchy` ·
`dirty_transform` · `dep_graph` · `scheduler` · `events` · `plugins`
Nota de migración ECS en el README raíz.

### 8. Juego y herramientas
`game` · `gameplay` · `character` · `physics` · `ai` · `pathfinding` ·
`spatial` · `ik` · `flat_controller` · `actions` · `final_systems` ·
`more_systems` · `scene_fsm` · `scripting` · `fx_script` · `cvars` ·
`config` · `editor` · `gizmo` · `undo` · `menu_nav` · `ui` · `text` ·
`i18n` · `town` · `scaffold` · `procgen` · `particles` · `blend` ·
`clip` · `strategy` · `showcase` (binario de ejemplo)

### 9. Plataforma
`errors` (NovaError: Display + std::error::Error) · `logging` ·
`diagnostics` · `perf_ci` · `hardening` · `macros`

## Flujo de render

```
Scene ──culling/sorting/batching──► backend CPU (rasterizer → framebuffer
      │                             └─ postprocess · fog · retro_style)
      └─feature gpu──► gpu_backend (wgpu) ── swapchain
Assets (GLB/WAV/JPEG) alimentan la escena; ECS mueve transforms.
```

## Features

| Feature | Activa | Dependencia |
|---|---|---|
| `software-render` (default) | rasterizador CPU | — |
| `gpu` | gpu_backend | wgpu 22, bytemuck, pollster (ash) |
| `audio` | audio_out | `nova3d-audio/output` → cpal |
| `animated-gltf` | GLB animado | gltf 1.4 |
| `editor` / `network` / `image-formats` | experimentales / códecs extra | image |

## Verificación de esta arquitectura

- `cargo test --release --workspace`: **362 tests, 0 fallos**.
- `cargo check --release --features gpu,audio -p nova3d`: verde.
- La demo (espacio liminal) type-chequea contra el workspace con
  `[patch]` a ruta local: API pública preservada.
