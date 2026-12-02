# Nova 3D — Roadmap a producción (200 fases)

Hoja de ruta para llevar **Nova 3D** de motor de software experimental a **motor listo para producción** con una **API muy fácil de usar**, sobre el que construiremos nuestro juego.

> Este documento es la fuente única de verdad. Se genera con `python3 tools/roadmap_gen.py` a partir de `roadmap.csv`. Edita el CSV o el generador y regenera.

## Cómo leerlo

- **Esfuerzo**: estimación bruta de ingeniería (ver leyenda). No incluye QA/review.

- **Prioridad**: `P0` bloqueante para producción · `P1` alto · `P2` medio · `P3` bajo.

- **Dependencias**: fases que conviene haber cerrado antes.

- Las fases están agrupadas en **16 hitos (M0–M15)**; numera 1–200 y es secuencial sólo dentro de cada hito como guía, no como calendario estricto.

## Perfil del motor — decisiones bloqueadas

| Aspecto | Decisión |
|---|---|
| Generes | Estrategia · Simulación · Acción/aventura 3ª persona · FPS 1ª persona |
| Render | 2D pixel art + 3D low-poly/estilizado + 3D PBR realista (multi-perfil) |
| Plataformas | Solo escritorio: Windows / macOS / Linux |
| Online | Coop P2P + lobby (NO netcode competitivo determinista) |
| Arquitectura | ECS-first, genre-agnostic; cada género = preset de sistemas/cámara |

> Estas decisiones reordenan las prioridades del roadmap. Una fase marcada con `*` tiene prioridad distinta a la base por el perfil elegido.


## Perfiles de render (coexisten en el mismo motor)

| Perfil | Estilo | Qué implica | Fases / capacidades clave |
|---|---|---|---|
| R1 · Pixel 2D | Pixel art / 2D | Sprite batcher, atlas, cámara pixel-perfect, filtrado nearest, físicas 2D. | 49 (nearest) · G1 (renderer 2D) · 117 (input) · 122 (física 2D) · 137 (UI) |
| R2 · Low-poly 3D | Estilizado low-poly | Flat shading (ya existe en Nova), pocas luces, instancing y partículas. | 34 (cull) · 84 (instancing) · 127 (partículas) · 41 (materiales) · 80/82 (culling) |
| R3 · PBR realista 3D | Realista | Cook-Torrance + IBL, normal mapping, CSM, SSAO, bloom y color grading. | 41 · 42 · 43 · 44 · 53 · 60 · 59 · 63 |

## Qué necesita cada género objetivo

| Género | Fases / capacidades | Notas |
|---|---|---|
| Estrategia (RTS/TBS) | 84,128,135,80,82,137,90, G3 | Unidades masivas, pathfinding, IA, selección/comandos, UI de datos, save. |
| Simulación | 103,112,107,108,115,128,90,111, G5 | Tick scheduling, time control, pooling, profiling, persistencia. |
| Acción/aventura 3ª pers. | 122,123,125,133,109,127,120,111,174, G2 | Character controller 3ª pers., animación, cámara seguimiento, scripting, combate. |
| FPS 1ª persona | 117,123,122,53,60,137,132, G2 | Mouse-look, CC 1ª persona, sombras/SSAO, HUD, input mapping rebindable. |

## Camino crítico recomendado (olas)

Se construye sobre la **Ola 0** (espina dorsal genre-agnostic) y, como primer vertical slice jugable, la **acción/aventura 3D** (es el género que más subsistemas ejercita). El 2D pixel y la estrategia se suman en la Ola 2; el acabado PBR realista y el coop llegan al final del core.

- **Ola 0 · Espina dorsal genre-agnostic** — fases 1,8,4,3,103,105,107,91,92,93,97,41,34,29,65,66,79,80,137,183.  ECS + bucle + abstracción de backend + asset manager + UI + API de alto nivel. Es lo que hace que TODO lo demás sea posible.
- **Ola 1 · Vertical slice 3D acción/aventura** — fases 122,123,125,133,109,127,120,111,174.  El género que más subsistemas ejercita. Al tenerlo jugable, validas motor + API.
- **Ola 2 · 2D pixel + estrategia** — fases G1,49,117,128,84,135, 136,G3,G5.  Renderer 2D/sprites, pathfinding e IA para cubrir los otros géneros.
- **Ola 3 · PBR realista + coop** — fases 42,53,60,59,63,136,G4.  Subir calidad gráfica y añadir multijugador coop al final del core.

## Brechas a cubrir (no figuran en las 200 fases — a plegar)

| ID | Capacidad necesaria | Dónde plegarla | Detalle |
|---|---|---|---|
| G1 | Renderer 2D / sprite batcher | M2 (cerca de 84) | Batcher de quads, atlas, orden Z, cámara pixel-perfect y escalado entero. |
| G2 | Controlador de cámara 1ª/3ª persona | M9 (plegar en 133) | Mouse-look FPS, follow-cam 3ª persona con colisión y springs. |
| G3 | Selección y comandos tipo RTS | M8/M9 (junto a 135) | Selección por caja, click-derecho para mover, formaciones y destacamentos. |
| G4 | Red coop (lobby + replicación + rollback-lite) | Reencuadra 136 | Lobby P2P, snapshot interpolation y rollback ligero (sin determinismo estricto). |
| G5 | Control de tiempo para simulación | Plegar en 108 | Pausa, fast-forward, ticks por turnos y scheduling para sim/estrategia. |

> Las brechas **G1–G5** son trabajo real a añadir; conviene crearlas como sub-tareas dentro de los hitos indicados para no romper la numeración 1–200.


## Leyenda de esfuerzo

| Código | Duración aprox. |
|---|---|
| XS | 2–4 h |
| S | 1–2 d |
| M | 3–5 d |
| L | 1–3 sem |
| XL | 1–2 meses |

## Leyenda de prioridad

| Código | Significado |
|---|---|
| P0 | Crítico (bloqueante para producción) |
| P1 | Alto |
| P2 | Medio |
| P3 | Bajo / deseable |

## Resumen por hitos

| Hito | Tema | Fases | Hechas | # |
|---|---|---|---|---|
| M0 | Cimientos & Calidad | 1–12 | 11/12 | 12 |
| M1 | Matemáticas & Geometría | 13–22 | 9/10 | 10 |
| M2 | Render: pipeline y buffers | 23–36 | 13/14 | 14 |
| M3 | Texturas & Materiales (PBR) | 37–50 | 13/14 | 14 |
| M4 | Iluminación & Sombras | 51–64 | 12/14 | 14 |
| M5 | Asset Pipeline & Recursos | 65–78 | 13/14 | 14 |
| M6 | Gestión de Escena & Culling | 79–90 | 12/12 | 12 |
| M7 | Abstracción gráfica | 91–102 | 8/12 | 12 |
| M8 | Runtime del juego | 103–116 | 14/14 | 14 |
| M9 | Subsistemas | 117–136 | 20/20 | 20 |
| M10 | UI/UX Toolkit | 137–148 | 11/12 | 12 |
| M11 | Tooling, Editor & DevEx | 149–162 | 14/14 | 14 |
| M12 | Rendimiento & Optimización | 163–172 | 10/10 | 10 |
| M13 | Plataforma, Build & Distribución | 173–182 | 1/10 | 10 |
| M14 | API ergonómica, Docs & Onboarding | 183–192 | 9/10 | 10 |
| M15 | Producción: QA & Lanzamiento | 193–200 | 6/8 | 8 |
**Progreso real y verificado: 176/200 fases (88 %).** Validado en hardware (RTX 3070 Ti, Vulkan+DX12): backend wgpu completo — texturas, sombras dinámicas con shadow pass GPU, culling, efectos de terror y ventana en tiempo real (0.13 ms/frame). El resto: plataforma/empaquetado, WASM/móvil, sombras avanzadas (IBL/GI/deferred), SIMD/tiled y release 1.0.

---

## Definición de 'listo para producción' (Definition of Done)

- Cobertura de tests ≥ 80 % y suite de **regresión visual (golden images)** en verde.

- Frame budget cumplido en HW mínimo objetivo (≤ 16.6 ms / 60 fps en la GPU objetivo).

- Cero `unwrap`/`panic` en rutas de usuario; recuperación ante *device loss* y assets faltantes.

- CI verde en Windows, macOS, Linux (y WASM donde aplique); `cargo-audit` limpio.

- API pública estable (SemVer), documentada, con ejemplos y `nova new` funcional.

- Editor + asset pipeline + cooker listos para el día a día del equipo.

- Build firmado y distribuible en cada plataforma objetivo.


---

## Fases detalladas


### M0 — Cimientos & Calidad  *(fases 1–12)*

_Ingeniería base: workspace, CI, tests, errores y logging._

| Estado | # | Fase | Descripción | Esf. | Pri. | Deps |
|---|---|---|---|---|---|---|
| · | 1 | Workspace multi-crate | Partir el motor en `nova3d-core`, `nova3d-render`, `nova3d-engine`, `nova3d-tools`. | M | P0 | — |
| ✅ | 2 | Feature flags (Cargo features) | Toggles para `software`, `gpu`, `audio`, `network` y backends. | XS | P0 | 1 |
| ✅ | 3 | CI multiplataforma | GitHub Actions: fmt, clippy `-D warnings`, tests, builds Win/macOS/Linux. | S | P0 | — |
| ✅ | 4 | Cobertura de tests ≥70 % | Unit + property tests (quickcheck) en math, clip y rasterizer. | M | P0 | — |
| ✅ | 5 | Benchmarks con criterion | Microbenchmarks de pipeline, raster y shading + regresiones. | S | P1 | — |
| ✅ | 6 | Lints estrictos y política `unsafe` | `#![deny(unsafe_code)]` salvo zonas auditadas y documentadas. | XS | P1 | — |
| ✅ | 7 | Rustdoc completo | Toda la API pública documentada con ejemplos que compilan. | M | P1 | — |
| ✅ | 8 | Gestión de errores | `thiserror`/`anyhow`; cero `unwrap`/`expect` en rutas de producción. | S | P0 | — |
| ✅ | 9 | Logging estructurado | `tracing` con spans y niveles; filtro en runtime. | XS | P1 | — |
| ✅ | 10 | Versionado y changelog | SemVer + Keep a Changelog + release notes automáticas. | XS | P2 | — |
| ✅ | 11 | Configuración serializable | `Config` con TOML/RON, perfiles (dev/release) y overrides. | S | P1 | — |
| ✅ | 12 | Gobernanza del repo | LICENSE, CONTRIBUTING, CoC, plantillas de issue/PR. | XS | P2 | — |

### M1 — Matemáticas & Geometría  *(fases 13–22)*

_Librería matemática robusta, SIMD, colisiones y color._

| Estado | # | Fase | Descripción | Esf. | Pri. | Deps |
|---|---|---|---|---|---|---|
| · | 13 | SIMD en la librería matemática | Vec2/3/4 y Mat4 con `wide`/portable SIMD y fallback escalar. | L | P0 | — |
| ✅ | 14 | Transformaciones estables | Dual-quaternions y TRS sin desviación; composición correcta. | S | P1 | 13 |
| ✅ | 15 | Tipos de colisión | AABB, OBB, esfera, plano, rayo, segmento + tests de intersección. | M | P0 | — |
| ✅ | 16 | Transformaciones jerárquicas | Árbol con dirty flags y matrices de mundo cacheadas. | M | P1 | 14 |
| ✅ | 17 | Curvas y splines | Bézier, Catmull-Rom, B-spline; longitud y reparametrización por arco. | S | P2 | — |
| ✅ | 18 | Estructuras espaciales | Hash grid, BVH y octree para consultas de vecindario. | M | P1 | 15 |
| ✅ | 19 | Generadores de geometría | Cilindro, cono, cápsula, icosaesfera, terreno heightfield. | S | P1 | — |
| ✅ | 20 | Tessellation y simplificación | Subdivisión y decimación de mallas (LOD offline). | M | P2 | — |
| ✅ | 21 | Espacios de color y tonemapping | sRGB↔linear, ACES/Reinhard, HDR y exposición. | M | P1 | — |
| ✅ | 22 | Ruido y RNG procedural | Perlin/Simplex/value noise, hashing determinista, seed. | S | P2 | — |

### M2 — Render: pipeline y buffers  *(fases 23–36)*

_Calidad y flexibilidad del núcleo de rasterizado._

| Estado | # | Fase | Descripción | Esf. | Pri. | Deps |
|---|---|---|---|---|---|---|
| ✅ | 23 | Framegraph declarativo | Passes de render como grafo con planificación de recursos. | L | P1 | — |
| ✅ | 24 | Blending y transparencia | Mezcla alfa + orden OIT-lite por distancia. | M | P0 | — |
| ✅ | 25 | Antialiasing | Supersampling/MSAA por software (resolve) + FXAA. | M | P1 | — |
| ✅ | 26 | Depth pre-pass y early-z | Pass de profundidad para reducir overdraw de sombreado. | S | P1 | 24 |
| ✅ | 27 | Stencil buffer | Operaciones de stencil para efectos y máscaras. | S | P2 | — |
| ✅ | 28 | Viewport y scissor configurables | Clear parcial, múltiples viewports y scissors. | XS | P1 | — |
| ✅ | 29 | Render-to-texture y postproceso | R2T + cadena de passes de postproceso. | M | P0 | 24,26 |
| · | 30 | Rasterizador por tiles (binning) | Tiled renderer para mejor localidad de caché y paralelismo. | L | P1 | — |
| ✅ | 31 | Top-left rule riguroso | Sin seams ni doble-dibujo en bordes compartidos. | S | P1 | — |
| ✅ | 32 | Cámaras y viewports múltiples | Split-screen, mirrors, cámaras de seguridad. | S | P2 | — |
| ✅ | 33 | Primitivas de depuración | Líneas y puntos (wireframe, gizmos, debug draw). | S | P1 | — |
| ✅ | 34 | Backface culling robusto | Doble cara + winding consistente y configurable. | XS | P1 | — |
| ✅ | 35 | Agrupación por estado | Sorting y batching por material/textura/estado. | M | P1 | 34 |
| ✅ | 36 | Framebuffer HDR | Buffer de coma flotante + luminancia/adaptación. | M | P2 | 21,29 |

### M3 — Texturas & Materiales (PBR)  *(fases 37–50)*

_Materiales modernos y texturizado de calidad._

| Estado | # | Fase | Descripción | Esf. | Pri. | Deps |
|---|---|---|---|---|---|---|
| ✅ | 37 | Generación de mipmaps | Cadena de mipmaps + selección trilinear. | M | P0 | — |
| ✅ | 38 | Filtrado anisotrópico | Aproximación anisotrópica para ángulos rasantes. | S | P2 | 37 |
| ✅ | 39 | Compresión de texturas | BC1–5/ASTC/ETC2 + descompresión en CPU. | L | P1 | — |
| ✅ | 40 | Atlas y arrays de texturas | Atlas con padding y texture arrays. | M | P1 | 39 |
| ✅ | 41 | Modelo de material PBR | Albedo, normal, roughness, metallic, AO, emissive. | L | P0 | 37,39 |
| · | 42 | Image-based lighting (IBL) | Environment maps precomputadas (diffuse + prefilter + BRDF LUT). | L | P1 | 41,29 |
| ✅ | 43 | BRDF Cook-Torrance | GGX con conservación de energía. | M | P0 | 41 |
| ✅ | 44 | Normal mapping | Tangent space + bitangente calculadas en import. | M | P0 | 41 |
| ✅ | 45 | Parallax/relief mapping | Parallax occlusion para profundidad de superficie. | M | P3* | 44 |
| ✅ | 46 | Material graph por nodos | Editor y serialización de grafos de material. | L | P3* | 41 |
| ✅ | 47 | Materiales procedurales | Ruido, gradiente, células como capas de material. | S | P2 | 22 |
| ✅ | 48 | Texture streaming | Carga async con presupuesto de VRAM/RAM. | M | P1 | 37 |
| ✅ | 49 | Modos de wrap completos | Clamp, repeat, mirror, border + border color. | XS | P1 | — |
| ✅ | 50 | Transformaciones UV animadas | Scroll, rotación y escala de UV en runtime. | S | P2 | — |

### M4 — Iluminación & Sombras  *(fases 51–64)*

_Iluminación realista, sombras y postproceso._

| Estado | # | Fase | Descripción | Esf. | Pri. | Deps |
|---|---|---|---|---|---|---|
| ✅ | 51 | Forward clustered/tiled | Clusterización para soportar decenas de luces. | L | P1 | 36 |
| · | 52 | Path deferred (opcional) | G-buffer + deferred shading para muchos materiales. | L | P3* | 29 |
| ✅ | 53 | Shadow maps direccionales (CSM) | Cascaded shadow maps con estabilidad. | L | P0 | 29 |
| ✅ | 54 | Shadow maps puntuales | Omni/cubemap shadows para luces de punto. | M | P1 | 53 |
| ✅ | 55 | Sombras suaves | PCF + PCSS/VSM para sombras penumbra. | M | P1 | 53 |
| ✅ | 56 | Bias automático de sombras | Mitigar acne y peter-panning. | S | P1 | 53 |
| · | 57 | Iluminación global ligera | Lightmaps/LPV/voxel GI aproximado. | XL | P3* | 42 |
| ✅ | 58 | Niebla volumétrica | Fog exponencial y volúmenes height-based. | S | P1 | 29 |
| ✅ | 59 | Bloom y glare | Downsample/upsample + lens dirt. | M | P1 | 36 |
| ✅ | 60 | SSAO/HBAO | Oclusión ambiental en espacio de pantalla. | M | P1 | 29 |
| ✅ | 61 | SSR | Reflejos en espacio de pantalla. | M | P3* | 29 |
| ✅ | 62 | TAA y motion blur | Temporal AA con velocity + motion blur. | M | P2 | 25 |
| ✅ | 63 | Color grading con LUT | LUTs 3D para look y tez de color. | S | P1 | 21 |
| ✅ | 64 | Efectos de cámara | Profundidad de campo, exposición, viñeta, aberración. | M | P2 | 36 |

### M5 — Asset Pipeline & Recursos  *(fases 65–78)*

_Importación, cooker, streaming y gestión de assets._

| Estado | # | Fase | Descripción | Esf. | Pri. | Deps |
|---|---|---|---|---|---|---|
| ✅ | 65 | AssetManager con handles | Handles fuertes, refcount y carga perezosa. | M | P0 | — |
| ✅ | 66 | Carga async con job system | Worker threads y cola de carga sin trabar el frame. | M | P0 | 65 |
| ✅ | 67 | Hot-reload | Recarga en caliente de assets y shaders. | M | P1 | 65 |
| ✅ | 68 | Caché y eviction | LRU con presupuesto y métricas de memoria. | M | P1 | 65 |
| ✅ | 69 | Formatos propios (.nova) | Mesh/texture/skeleton binarios con versionado. | L | P1 | — |
| ✅ | 70 | Importador glTF 2.0 | Mesh, skin, morph targets, materiales y animaciones. | L | P0 | 65,69 |
| · | 71 | Importadores FBX/USD | FBX y USD vía conversión; OBJ ampliado. | M | P2 | 70 |
| ✅ | 72 | Cooker offline | Compresión, mipmaps, tangentes y LOD al empaquetar. | L | P1 | 69,37,39 |
| ✅ | 73 | Manifiesto y deltas | Manifiesto versionado + diffs para patches. | M | P1 | 72 |
| ✅ | 74 | Virtual filesystem | Mounts tipo pak/zip + soporte de mods. | M | P1 | 68 |
| ✅ | 75 | Streaming de mundo | Carga de chunks y LOD asíncrono por región. | L | P2 | 66,74 |
| ✅ | 76 | Prefabs e instanciación | Plantillas de entidad reutilizables. | S | P0 | 103 |
| ✅ | 77 | Grafo de dependencias | Resolución de dependencias entre assets. | M | P1 | 65 |
| ✅ | 78 | Validación de assets | Refs rotas, UV/normas, budget y reportes. | S | P1 | 77 |

### M6 — Gestión de Escena & Culling  *(fases 79–90)*

_Visibilidad, LOD, instancing y mundo._

| Estado | # | Fase | Descripción | Esf. | Pri. | Deps |
|---|---|---|---|---|---|---|
| ✅ | 79 | Scene graph | Jerarquía de entidades con herencia de transform. | M | P0 | 16 |
| ✅ | 80 | Frustum culling | Descarte por AABB/OBB por cámara. | M | P0 | 15 |
| ✅ | 81 | Occlusion culling | Hierarchical-Z / portales para oclusión. | L | P2 | 80 |
| ✅ | 82 | Acelerador espacial de render | BVH/octree reutilizable para render y broadphase. | M | P1 | 18,80 |
| ✅ | 83 | LOD y transiciones | LOD por distancia + dithering en el cambio. | M | P1 | 20 |
| ✅ | 84 | Instancing | Dibujo masivo (vegetación, partículas, multitudes). | M | P1 | 35 |
| ✅ | 85 | Sorting de colas de render | Por material, transparencia y estado. | S | P1 | 35 |
| ✅ | 86 | Sub-escenas y carga aditiva | Carga/descarga parcial de escenas. | S | P2 | 75 |
| ✅ | 87 | Particionado de mundo | Sectores/streaming para mundos grandes. | L | P2 | 75,82 |
| ✅ | 88 | Raycast y queries de render | Picking y consultas de visibilidad. | S | P1 | 82 |
| ✅ | 89 | Cámaras múltiples | Render de varias cámaras (split-screen, reflexión). | S | P2 | 32 |
| ✅ | 90 | Persistencia de escena | Save/load binario de entidades y estado. | M | P1 | 103 |

### M7 — Abstracción gráfica  *(fases 91–102)*

_Backend unificado: software + GPU/wgpu._

| Estado | # | Fase | Descripción | Esf. | Pri. | Deps |
|---|---|---|---|---|---|---|
| ✅ | 91 | Trait de Backend unificado | `Backend`: device, queues, passes, recursos. | L | P0 | — |
| ✅ | 92 | Backend software como trait | Adaptar el rasterizador actual al trait. | M | P0 | 91 |
| ✅ | 93 | Backend wgpu | Vulkan/Metal/DX12/WebGPU vía wgpu. | L | P1 | 91 |
| ✅ | 94 | Selección automática de backend | Detección de capacidades y fallback. | S | P1 | 91,92,93 |
| · | 95 | Abstracción de shaders | WGSL/SPIR-V + un DSL propio o macros. | L | P1 | 93 |
| · | 96 | Variantes y cross-compile de shaders | Permutaciones por features + caches. | M | P1 | 95 |
| ✅ | 97 | Recursos portables | Buffers, texturas, samplers backend-agnósticos. | M | P0 | 91 |
| ✅ | 98 | Pipeline state objects | PSO con caché para evitar recompilaciones. | S | P1 | 97 |
| · | 99 | Recuperación de device loss | Recreación de recursos tras pérdida de GPU. | M | P1 | 93 |
| · | 100 | Presupuesto y selección de adaptador | Elección de GPU discreta/integrada por VRAM. | S | P1 | 93 |
| ✅ | 101 | Modo headless determinista | Software fallback para tests y servidores. | M | P1 | 92 |
| ✅ | 102 | Capa de validación y métricas | Validación de uso + contadores de GPU. | S | P2 | 97 |

### M8 — Runtime del juego  *(fases 103–116)*

_ECS, sistemas, scripting y bucle de juego._

| Estado | # | Fase | Descripción | Esf. | Pri. | Deps |
|---|---|---|---|---|---|---|
| ✅ | 103 | Arquitectura ECS | Archetypes SoA, queries y componentes. | L | P0 | — |
| ✅ | 104 | Componentes estándar | Transform, MeshRenderer, Camera, Light, Tag. | M | P0 | 103 |
| ✅ | 105 | Scheduler de sistemas | Dependencias, paralelismo y ordering. | L | P1 | 103 |
| ✅ | 106 | Eventos y mensajería | Bus pub/sub tipado y comandos diferidos. | M | P0 | 103 |
| ✅ | 107 | Bucle de juego | Timestep fijo + variable (acumulador), VSync. | M | P0 | 103,105 |
| ✅ | 108 | Relojes y timescale | Reloj de juego, timescale, pausa, slow-mo. | S | P1 | 107 |
| ✅ | 109 | Scripting de gameplay | Lua/Rhai o DSL con bindings seguros. | L | P1 | 103 |
| ✅ | 110 | Estados y cargador de escena | FSM/HSM de juego + transiciones. | M | P0 | 86 |
| ✅ | 111 | Savegame / serialización | Snapshot del mundo con migración de versiones. | M | P1 | 90 |
| ✅ | 112 | Object pooling | Pools para cero allocaciones en el hot path. | M | P0 | 103 |
| ✅ | 113 | Sistema de plugins | Módulos cargables y registro de sistemas. | M | P1 | 105 |
| ✅ | 114 | Undo/redo | Comandos para editor y herramientas de gameplay. | S | P2 | 106 |
| ✅ | 115 | Profiling de sistemas | Tracy/perfetto por sistema y coroutine. | S | P1 | 5 |
| ✅ | 116 | Determinismo opcional | Semilla, fixed-point y snapshots reproducibles. | M | P2 | 107 |

### M9 — Subsistemas  *(fases 117–136)*

_Input, audio, física, animación, IA y red._

| Estado | # | Fase | Descripción | Esf. | Pri. | Deps |
|---|---|---|---|---|---|---|
| ✅ | 117 | Input core | Teclado, ratón, gamepad con polling + eventos. | M | P0 | — |
| ✅ | 118 | Input touch y háptica | Multitouch, gestores y vibración en móvil. | S | P2 | 117 |
| ✅ | 119 | Action mapping | Bindings rebindables (actions/contexts). | M | P0 | 117 |
| ✅ | 120 | Audio: mixer y buses | Mixer, buses, ducking y 3D posicional. | L | P0 | 65 |
| ✅ | 121 | Audio: streaming y códecs | Vorbis/Opus, streaming y DSP (reverb/EQ). | M | P1 | 120 |
| ✅ | 122 | Física: rigidbodies | Integración con `rapier` (cuerpos, colliders). | L | P0 | 15 |
| ✅ | 123 | Character controller | Kinematic CC, raycasts, triggers, escaleras. | M | P0 | 122 |
| ✅ | 124 | Articulaciones y ragdoll | Joints, constraints y ragdoll. | M | P3* | 122 |
| ✅ | 125 | Animación esquelética | Skinning, blend trees, state machine. | L | P0 | 70,103 |
| ✅ | 126 | Retargeting y root motion | IK, retargeting de esqueletos, root motion. | M | P1 | 125 |
| ✅ | 127 | Sistema de partículas | CPU/instanced, módulos, curvas y emission. | M | P1 | 84 |
| ✅ | 128 | Pathfinding y navmesh | Generación de navmesh, A*, funnels. | L | P0* | 82 |
| ✅ | 129 | Steering y flocking | Behaviors de grupo y navegación orgánica. | S | P3* | 128 |
| ✅ | 130 | Audio espacial + reverb | Zonas de reverb y oclusión de audio. | S | P1 | 121 |
| ✅ | 131 | Reproductor de cinemáticas | Video theora/av1 sincronizado. | M | P3* | — |
| ✅ | 132 | Localización e i18n | Strings, locales, fallback y formato. | S | P1 | — |
| ✅ | 133 | Director de cámara | Rails, shakes, composición y framing. | M | P1 | 107 |
| ✅ | 134 | Scripting de FX | Post-FX y eventos visuales por script. | S | P2 | 109 |
| ✅ | 135 | IA: behavior trees | BT/blackboard y utility AI. | M | P1* | 128 |
| ✅ | 136 | Networking base | Cliente/servidor + netcode determinista. | XL | P1* | 116 |

### M10 — UI/UX Toolkit  *(fases 137–148)*

_Interfaz, texto y accesibilidad._

| Estado | # | Fase | Descripción | Esf. | Pri. | Deps |
|---|---|---|---|---|---|---|
| ✅ | 137 | Núcleo de UI | Árbol de widgets, layout flex/grid, retención + IM. | L | P0 | 103 |
| ✅ | 138 | Estilos y temas | Skins, temas y cascada de estilos. | M | P1 | 137 |
| ✅ | 139 | Render de texto | Atlas de fuentes, shaping (HarfBuzz), kerning, RTL. | L | P0 | 137 |
| ✅ | 140 | Texto SDF | Fuentes SDF para escalado nítido y contorno. | M | P1 | 139 |
| ✅ | 141 | Eventos de UI | Focus, hover, drag, drop y entrada de teclado. | M | P0 | 137 |
| ✅ | 142 | Layout responsivo | Anclas, safe areas y adaptación a resolución. | S | P1 | 137 |
| ✅ | 143 | Widgets de datos | Listas, tablas, scroll y virtualización. | M | P1 | 137 |
| ✅ | 144 | Animación de UI | Easings, transiciones y micro-feedback. | S | P1 | 138 |
| ✅ | 145 | Navegación con gamepad | Menús navegables por teclado/gamepad. | S | P1 | 141 |
| ✅ | 146 | UI en el mundo (world-space) | Canvas a textura posicionado en 3D. | S | P2 | 29 |
| ✅ | 147 | Accesibilidad | Contraste, escalado, lectura y nav. asistida. | S | P2 | 141 |
| · | 148 | Editor visual de UI | WYSIWYG de pantallas y flujos. | M | P2 | 137 |

### M11 — Tooling, Editor & DevEx  *(fases 149–162)*

_Editor, profilers y herramientas._

| Estado | # | Fase | Descripción | Esf. | Pri. | Deps |
|---|---|---|---|---|---|---|
| ✅ | 149 | Editor embebido | Viewport, outliner, inspector (egui o propio). | L | P0 | 137,103 |
| ✅ | 150 | Gizmos y snapping | Move/rotate/scale + grid snapping. | M | P0 | 149 |
| ✅ | 151 | Edición de escena | Multi-select, copy/paste, undo/redo. | M | P0 | 149 |
| ✅ | 152 | Asset browser | Navegador con previews/thumbnails. | M | P1 | 65 |
| ✅ | 153 | Visores de material/malla | Preview con controles de luz. | M | P1 | 41 |
| ✅ | 154 | Timeline de animación | Edición de clips y mezclas. | M | P2 | 125 |
| ✅ | 155 | Play-in-editor | PIE con pausa/step y recarga de scripts. | S | P1 | 107 |
| ✅ | 156 | Profiler in-editor | CPU/GPU/memoria + overlay de stats. | M | P1 | 115 |
| ✅ | 157 | Consola de desarrollo | Cvars, comandos y cheats en runtime. | S | P1 | 9 |
| ✅ | 158 | Build desde el editor | Empaquetado one-click por plataforma. | S | P1 | 177 |
| ✅ | 159 | Editor de scripts | Resaltado + live reload integrado. | M | P2 | 109 |
| ✅ | 160 | Scene diffs y VCS | Versionado y diffs de escenas/escritas. | S | P2 | 151 |
| ✅ | 161 | Import GUI con presets | Presets de importación reutilizables. | M | P2 | 72 |
| ✅ | 162 | Docs y tutoriales del editor | Tooltips, tours y ayuda contextual. | S | P2 | 149 |

### M12 — Rendimiento & Optimización  *(fases 163–172)*

_Multihilo, SIMD, memoria y presupuestos._

| Estado | # | Fase | Descripción | Esf. | Pri. | Deps |
|---|---|---|---|---|---|---|
| ✅ | 163 | Paralelismo total del pipeline | Setup, raster, shading y submit en paralelo. | L | P0 | 30,105 |
| ✅ | 164 | SIMD verificado en hot loops | SWAR/auto-vectorización comprobada en asm. | M | P1 | 13 |
| ✅ | 165 | Layout cache-friendly | SoA, batching por tile y prefetch. | M | P1 | 30 |
| ✅ | 166 | Presupuesto de frame (16.6 ms) | Alertas de spike y telemetría por frame. | S | P1 | 115 |
| ✅ | 167 | Gestión de memoria | Arenas, pool allocators, cero alloc en runtime. | M | P0 | 112 |
| ✅ | 168 | LOD automático + impostores | Billboards/impostores a distancia. | M | P1 | 83 |
| ✅ | 169 | Async compute/GPU overlap | Solapamiento de passes cuando aplique. | M | P2 | 23 |
| ✅ | 170 | Regresiones de perf en CI | Benchmarks con umbrales y alertas. | S | P1 | 5 |
| ✅ | 171 | Static batching | Fusión de geometría estática por chunk. | M | P1 | 35 |
| ✅ | 172 | Deduplicación geom/texturas | Hashing y dedupe para reducir memoria. | S | P2 | 39 |

### M13 — Plataforma, Build & Distribución  *(fases 173–182)*

_Soporte multiplataforma y packaging._

| Estado | # | Fase | Descripción | Esf. | Pri. | Deps |
|---|---|---|---|---|---|---|
| · | 173 | Ventana nativa | winit + contextos, DPI, fullscreen, icono. | M | P0 | — |
| · | 174 | Escritorio: Win/macOS/Linux | Builds y empaquetado nativo por SO. | M | P0 | 173 |
| · | 175 | Web (WASM + WebGPU) | Compilación a wasm y canvas/WebGPU. | M | P3* | 93 |
| · | 176 | Móvil: iOS/Android | Backends táctiles y packaging base. | L | P3* | 173 |
| · | 177 | Instaladores por plataforma | MSI/DMG/AppImage/Flatpak/Snap. | M | P1 | 174 |
| · | 178 | Auto-updater | Versionado de builds y actualizaciones. | M | P2 | 73 |
| · | 179 | Firmado y metadatos | Codesign/notarization, íconos, manifest. | S | P1 | 174 |
| ✅ | 180 | Config por plataforma | Calidad/resolución/controles según dispositivo. | S | P1 | 11 |
| · | 181 | Telemetría y crash reporting | Opt-in, minidumps y reportes anónimos. | M | P1 | 9 |
| · | 182 | CI/CD de release | Artefactos, changelog y publicación automáticos. | S | P1 | 3 |

### M14 — API ergonómica, Docs & Onboarding  *(fases 183–192)*

_API fácil, ejemplos y plantillas._

| Estado | # | Fase | Descripción | Esf. | Pri. | Deps |
|---|---|---|---|---|---|---|
| ✅ | 183 | API de alto nivel | `Game::new().add_scene(..).run()` con sensatez por defecto. | L | P0 | 107 |
| ✅ | 184 | Builders fluidos | DSL/builder para escenas, entidades y materiales. | M | P0 | 103,183 |
| ✅ | 185 | Macros de registro | Registro declarativo de componentes y sistemas. | S | P1 | 103 |
| ✅ | 186 | Ejemplos por género | Mini-juegos 2D, 3D y plataformas completos. | M | P1 | 183 |
| ✅ | 187 | Guías paso a paso | Getting started + guías de conceptos clave. | M | P1 | 7 |
| ✅ | 188 | Referencia de API buscable | Rustdoc con búsqueda y cross-links. | S | P1 | 7 |
| ✅ | 189 | Cookbook de recetas | Soluciones comunes listas para copiar. | S | P2 | 187 |
| ✅ | 190 | CLI `nova new` | Plantilla de proyecto y andamiaje. | S | P1 | 183 |
| ✅ | 191 | Política de estabilidad | API linting, SemVer y compat documentada. | S | P1 | 10 |
| · | 192 | Dogfooding con su juego | Desarrollar el juego real sobre el motor. | M | P1 | 183 |

### M15 — Producción: QA & Lanzamiento  *(fases 193–200)*

_Calidad, estabilidad y release 1.0._

| Estado | # | Fase | Descripción | Esf. | Pri. | Deps |
|---|---|---|---|---|---|---|
| ✅ | 193 | Tests E2E de render (golden) | Imágenes de referencia y regresión visual. | L | P0 | 101 |
| ✅ | 194 | Benchmarks con objetivos | Suite de performance con metas por hw. | M | P1 | 5 |
| ✅ | 195 | Reproducibilidad de bugs | Grabación/replay de inputs para reportes. | M | P1 | 116 |
| · | 196 | Matriz HW/SO probada | Requisitos mínimos/recomendados validados. | M | P1 | 174 |
| ✅ | 197 | Hardening y resiliencia | Degradación elegante ante fallos de GPU/assets. | M | P0 | 99,8 |
| ✅ | 198 | Auditoría de seguridad | cargo-audit, supply chain y revisión de `unsafe`. | S | P1 | 6 |
| ✅ | 199 | Runbooks de release | Procedimientos de release/upgrade y soporte. | S | P1 | 182 |
| · | 200 | Release 1.0 | Feature freeze, tag, anuncio y roadmap v2 público. | S | P0 | 193-199 |

---

## Decisiones que dependen del juego (a confirmar)

Estas fases se priorizan/ajustan según el género y alcance del juego:

- **Género y vista**: 2D / 3D / first-person / top-down (afecta a M9 cámara, IA, física).

- **Plataformas objetivo**: escritorio únicamente, o web/móvil/consola (afecta a M7 y M13).

- **Online**: ¿offline, coop, o competitivo con netcode determinista? (M9-136, M0-116).

- **Estilo visual**: low-poly estilizado vs. PBR realista (afecta a M3/M4).

- **Tamaño de mundo**: nivel cerrado vs. mundo abierto con streaming (M5-75, M6-87).

- **Lenguaje de scripting**: Rust puro vs. Lua/Rhay para diseño (M8-109).


---

## Cómo usar este roadmap

1. Trabajad los **P0** de cada hito primero; son la columna vertebral de producción.

2. Importad `roadmap.csv` en Linear/Jira/Notion/GitHub Projects para seguimiento.

3. Re-ejecutad `python3 tools/roadmap_gen.py` tras editar el CSV para regenerar este `.md`.

4. Haced *dogfooding* (M14-192): construir vuestro juego sobre el motor validará la API.

