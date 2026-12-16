# Arquitectura de Nova 3D

Motor 3D en Rust organizado como **workspace de 8 crates** con un crate
facade (`nova3d`) que preserva la API pública histórica. Las direcciones
de dependencia son acíclicas y de una sola vía.

```
                    nova3d-math (hoja: vec, mat4, quat, dual_quat,
                                  curves, easing, geom)
                         ▲            ▲            ▲
        ┌────────────────┘            │            └──────────┐
  nova3d-core ── color, mesh, texture,│material, primitives,   │
        ▲       mesh_binary, noise,   │              ┌─────────┤
        │       normal_map, dedup,    │              │         │
        │       procedural            │              │         │
        │                             │              │         │
  nova3d-scene ─ scene, camera, light, scene_extras, subscene
        ▲
        │
  nova3d-render ── rasterizer, framebuffer, clip, renderer, backend,
        ▲          shader, fog, retro_style, postprocess, culling,
        │          instancing, sorting, static_batching, pool, budget,
        │          quality, light_shadows, shadow, picking, r2t, lod,
        │          anisotropic, debug_lines, arena, framegraph,
        │          skeletal, render_extras, pipeline_extras, hdr,
        │          color_space          (rayon + image propios)
        │
  nova3d-assets ── gltf, obj, animated_gltf (feature), animation_pose,
        ▲           ik, joints, atlas, vfs, assets, asset_extras,
        │           asset_validation
        │
  nova3d-ecs ── ecs/{world,entity,query,storage,system,bundle},
        ▲        dep_graph, dirty_transform, events, plugins, scheduler
        │
  nova3d-gpu ── backend wgpu completo (wgpu/bytemuck/pollster solo aquí;
                 FUERA del default-members del workspace)
        │
  nova3d-audio ── audio, audio_wav, audio_out (feature output → cpal)

  nova3d (facade, src/) ── reexportaciones con la forma pública exacta
        + capas de juego/herramientas aún no extraídas (etapa 6)
        + gpu_backend reexportado de nova3d-gpu
```

## Qué vive en `src/` y por qué

`src/` **no es el motor**: es (1) el crate facade `nova3d` — `lib.rs`
solo reexporta (`pub use nova3d_X as …`) manteniendo intactos los
espacios de nombres históricos (`nova3d::gpu_backend`, `nova3d::ecs`,
`nova3d::math`…) para que demo y usuarios externos no cambien ni una
línea; y (2) la **capa de juego** pendiente de la etapa 6 (game,
gameplay, ai, physics, character, editor, ui, town, showcase, main.rs…)
cuya extracción es una decisión de producto (¿motor o juego?), no
técnica. El plan completo está en `docs/CRATES.md`.

## Capas funcionales (vista por dominio)

- **Matemática** — `nova3d-math`: 55+ consumidores; `geom` para
  intersecciones; tipos planos reexportados (`nova3d_math::Vec3`).
- **Tipos de escena** — `nova3d-core` + `nova3d-scene`: el grafo que
  consumen los backends (`Scene`/`Object`/`Transform` + `Material`/
  `Texture` + `Light` + `Camera`); formatos de malla (`mesh_binary`),
  ruido y texturas procedurales.
- **Render CPU** — `nova3d-render`: rasterizador por bandas paralelo
  (rayon), framebuffer, clip, sombras, niebla, estilo retro,
  postproceso, batching; paridad bit-exacta verificada con hashes
  (`tests/cpu_bench_legacy.rs`).
- **Render GPU** — `nova3d-gpu`: wgpu 22, mismos escenas/contrato de
  framebuffer; puentes de convención (profundidad OpenGL→WebGPU,
  V de texturas, transposición) documentados en su `lib.rs`; WGSL
  validado con naga sin GPU (`tests` internos + `examples/wgsl_check`).
- **Assets** — `nova3d-assets`: GLTF/GLB estático y animado (feature),
  OBJ, atlas, VFS, validación; IK de dos huesos para poses.
- **ECS** — `nova3d-ecs`: mundo/consultas/sistemas/scheduler/eventos.
- **Audio** — `nova3d-audio`: canales, WAV, salida cpal (feature).
- **Juego/herramientas (facade)** — `game`, `gameplay`, `ai`,
  `physics`, `editor`, `ui`… y el binario `nova3d` (`main.rs`,
  showcase y demos).

## Features

| Feature | Activa | Vive en |
|---|---|---|
| `software-render` (default) | rasterizador CPU | facade → render |
| `gpu` | backend wgpu | facade → `dep:nova3d-gpu` |
| `audio` | audio_out (cpal) | facade → `nova3d-audio/output` |
| `animated-gltf` | GLB animado | facade → `nova3d-assets/animated-gltf` |
| `image-formats` | códecs extra | facade → `nova3d-core/image-formats` |
| `editor` / `network` | experimentales | facade |

## Verificación de esta arquitectura

- `cargo test --release`: 362 tests (default, sin ash) en verde.
- `cargo check --features gpu,audio`: verde (en CI con RAM; el crate
  gpu tiene además su job propio con tests WGSL).
- Paridad CPU/GPU: hashes de píxeles del arnés canónico idénticos en
  cada extracción (`benchmarks/*.log`).
- La demo (espacio liminal) type-chequea contra el workspace y contra
  GitHub fijado por revisión.
