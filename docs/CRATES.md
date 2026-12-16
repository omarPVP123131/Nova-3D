# Plan de crates de Nova 3D

## Estado actual (etapas 1 y 2 — hechas)

```
nova3d (facade, raíz) ──► nova3d-core ──► nova3d-math
        │                     ▲              ▲
        │                     │              │
        ├──► nova3d-assets ───┘──────────────┘
        └──► nova3d-audio ─────────────────────┘
```

- **Etapa 2 (hecha)**: `nova3d-core` (color, mesh, texture, material —
  los tipos nucleares; `Texture::sample_mip` pasó de `pub(crate)` a
  `pub` para cruzar la frontera) y `nova3d-assets` (gltf, obj,
  animated_gltf tras feature, animation_pose, ik, joints, atlas, vfs).
  La feature `animated-gltf` viaja con el crate de assets; el facade la
  mapea (`animated-gltf = ["nova3d-assets/animated-gltf"]`), igual que
  `image-formats` con core. 362 tests verdes, type-check de la demo
  verde, hashes del arnés idénticos.

- **`nova3d-math`**: `math/{vec,mat4,quat}`, `dual_quat`, `curves`,
  `easing`, `geom`. Preludio plano (`pub use math::{Vec3, …}`).
- **`nova3d-audio`**: `audio`, `audio_wav` incondicionales;
  `audio_out` tras feature `output` (cpal).
- **Facade `nova3d`**: reexporta con la forma pública EXACTA de antes
  (`pub use nova3d_math as math;`) — la demo y cualquier usuario no
  cambian ni una línea.

## Reglas de dependencia (clean code)

1. Dirección única: `math` ← todo; nadie depende del facade.
2. El facade solo reexporta y compone; sin lógica propia.
3. Cada feature del facade mapea a features de subcrates
   (`audio → nova3d-audio/output`).
4. La API pública del facade no se rompe en ninguna etapa (los
   consumidores externos no tocan nada).

## Etapas siguientes (por riesgo creciente)

| Etapa | Crate | Módulos | Riesgo |
|---|---|---|---|
| 2 | ✅ HECHA | — | — |
| 3 | `nova3d-ecs` | ecs/*, hierarchy, dirty_transform, dep_graph, scheduler, events, plugins | medio (dep_graph/scheduler tocan muchos sistemas) |
| 4 | `nova3d-render` | rasterizer, renderer, framebuffer, sorting, culling, batching, postprocess, shadow… | medio: API interna entre escena y backend |
| 5 | `nova3d-gpu` | gpu_backend (dividido antes, ver MEJORAS) | alto (wgpu/ash, paridad de píxeles) |
| 6 | `nova3d-gameplay` | game/gameplay/ai/physics/… (opcional) | alto (¿es motor o es juego? decidir) |

Criterio de corte de cada etapa: batería completa en verde **más** el
type-check de la demo con `gpu,audio` contra el workspace parcheado.

## Evidencia de la etapa 1

- `git mv` preserva historial por módulo.
- 362 tests del workspace en verde; check con `gpu,audio` verde;
  demo contra `[patch]` de ruta: verde.
- Reescrituras mecanizadas: `crate::math` → `nova3d_math` (55 archivos),
  `crate::audio*` → resuelto dentro del crate; cero referencias viejas
  restantes (grep verificado).
