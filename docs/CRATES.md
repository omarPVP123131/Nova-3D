# Plan de crates de Nova 3D

## Estado actual (etapas 1–6 — hechas)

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
| 3 | ✅ HECHA (hierarchy se queda en el facade: puente con `scene::Transform`) | — | — |
| 4 | ✅ HECHA (+ `nova3d-scene` nuevo; world_render/multi_camera quedan en facade por ecs/showcase) | — | — |
| 5 | ✅ HECHA (extraído ÍNTEGRO; la división interna en shaders/types/batch/backend quedó pendiente — ver MEJORAS #3) | — | — |
| 6 | ✅ HECHA — `nova3d-demo` | la capa de juego COMPLETA (30 módulos + bin `nova-demo`), no `nova3d-gameplay`: decisión de producto «el repo es del motor; el juego es una demo» | alto resuelto |

**Etapa 6 (2026-12-16).** `git mv` de los 29 módulos de juego (`actions ai
blend character config cvars editor final_systems flat_controller
fx_script game gameplay i18n menu_nav more_systems particles
pathfinding physics prefab procgen scaffold scene_fsm scripting
spatial strategy text town ui undo`), `main.rs` (bin `nova-demo`), sus
tests (10 archivos) y sus examples (`demo_tecnica_mvp`,
`pathfinding_ascii`, `generar_sonidos_demo` + `demo_tecnica_shared/`)
a `crates/nova3d-demo/`. `pathfinding` y `physics` viajaron juntos
(acoplados por `Velocity3D`). El crate declara `publish = false`, deps
path, y NO está en `default-members`: compilar el workspace = compilar
solo el motor. `[[bin]]` eliminado de la raíz. `gizmo` (solo
math+render) volvió al facade al detectar que es utilidad de motor. Espejo plano en `demo/src/lib.rs` para preservar `nova3d::`
histórico en la capa de juego. Verificación: 255 motor + 107 demo =
362 (inventario exacto), hashes píxel idénticos.

Criterio de corte de cada etapa: batería completa en verde **más** el
type-check de la demo con `gpu,audio` contra el workspace parcheado.

## Evidencia de la etapa 1

- `git mv` preserva historial por módulo.
- 362 tests del workspace en verde; check con `gpu,audio` verde;
  demo contra `[patch]` de ruta: verde.
- Reescrituras mecanizadas: `crate::math` → `nova3d_math` (55 archivos),
  `crate::audio*` → resuelto dentro del crate; cero referencias viejas
  restantes (grep verificado).
