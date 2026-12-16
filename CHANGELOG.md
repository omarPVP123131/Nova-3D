# Changelog

All notable changes to Nova 3D are documented here.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Workspace de crates: `nova3d-math` (math, dual_quat, curves, easing, geom)
  y `nova3d-audio` (audio, audio_wav, audio_out bajo feature `output`).
  La API pública del crate `nova3d` se preserva con reexportaciones
  (`pub use nova3d_math as math`), verificada con la batería completa
  (362 tests) y el type-check de la demo con feature `gpu,audio`.
- `LICENSE` (MIT, exigida por el manifiesto), `docs/` con arquitectura,
  plan de crates, mejoras e índice; los 49 INFORME-*.md archivados en
  `docs/informes/`.

### Performance
- Vertex stage deduplicado en el renderizador CPU: en mallas indexadas,
  posición de mundo, normal, clip y color Gouraud se calculan una vez por
  vértice único en vez de por esquina de triángulo. Bit-exacto (hashes de
  píxeles idénticos); gouraud −19 %, geometry −7 %, showcase neutro
  (`benchmarks/cpu-vertex-stage.log`).
- Buffer de triángulos de la pasada pre-dimensionado con un conteo barato:
  elimina los realojos por duplicación de varios MB por frame.
- Sincronización con GitHub: los dos historiales (local paralelo y
  remoto con preparación de distribución pública) se reconciliaron con
  un merge sin ancestro común, preservando ambos lados, y se empujó a
  `main` (`6a553d5..807420a`).
- Etapa 2 del workspace: `nova3d-core` (color/mesh/texture/material) y
  `nova3d-assets` (gltf/obj/animated_gltf/animation_pose/ik/joints/atlas/
  vfs) extraídos con reexportaciones que preservan la API; feature
  `animated-gltf` ahora vive en el crate de assets. Paridad de píxeles
- Etapa 3 del workspace: `nova3d-ecs` (ecs/*, dep_graph,
  dirty_transform, events, plugins, scheduler) con reexportaciones de
  módulos enteros — cero cambios en consumidores. `hierarchy` permanece
  en el facade (puente con `scene::Transform`); doctest de ecs corregido
  a su propio crate; test de plugins con recurso local. 362 tests,
  paridad de hashes, demo verde.
- Etapa 5 del workspace: `nova3d-gpu` — el backend wgpu extraído a su
  propio crate (reexportado como `nova3d::gpu_backend`, superficie
  intacta). wgpu/bytemuck/pollster viven solo allí y quedan fuera del
  default-members del workspace. La división interna del archivo queda
  documentada como pendiente (ver docs/MEJORAS.md #3).
- Etapa 4 del workspace: `nova3d-scene` (scene/camera/light) y
  `nova3d-render` (26 módulos: backend/framebuffer/clip/rasterizer/
  shader/fog/retro_style/postprocess/culling/instancing/sorting/pool/
  budget/quality/renderer/light_shadows/shadow/picking/r2t/lod/
  anisotropic/debug_lines/render_extras/pipeline_extras/hdr/color_space)
  con preludios raíz que espejan la superficie plana histórica y
  reexportaciones de módulos enteros. `primitives` pasó a core;
  visibilidades `pub(crate)`→`pub` documentadas para cruzar fronteras
  (sample_mip, GeometrySnapshot/capture/matches/same_projection).
  gpu_backend permanece en el facade hasta su división. 362 tests,
  gpu+audio verde, hashes idénticos, demo verde.
- Saneamiento integral del repositorio: los 11 módulos rezagados del
  facade se integraron en sus crates (core: dedup/mesh_binary/noise/
  normal_map/procedural; scene: scene_extras/subscene; assets:
  assets/asset_extras/asset_validation; render: arena/framegraph/
  skeletal/static_batching) — `src/` queda como facade + capa de juego
  + binario. Toda la documentación operativa se reorganizó bajo `docs/`
  (dedup de TESTING y CONTROLADOR-PLANO conservando la versión rica;
  experimentos/*.patch archivados en docs/informes/experimentos/), el
  gitignore exime expresamente benchmarks/*.log (evidencia trackeada),
  README gana la sección Workspace, ARQUITECTURA se reescribe al
  workspace de 8 crates, y tools/check_docs.py (linter de Markdown)
  entra al CI.
- Experimento medido y RECHAZADO con registro (benchmarks/cpu-band-
  distrib.log): repartir los triángulos por banda paralela es bit-exacto
  pero sale negativo (+65 % en la escena densa) — el descarte repetido
  por banda era cache-hot y casi gratis. Frontera real identificada: el
  inner loop por píxel.
- Etapa 6 — separación de la capa de juego: los 29 módulos de juego,
  `main.rs` (bin `nova-demo`), sus 10 tests y sus 3 examples se mudaron
  con `git mv` al crate nuevo `crates/nova3d-demo` (`publish = false`,
  deps path, espejo plano de la API antigua). La raíz pierde su
  `[[bin]]`: **el motor queda como librería pura** y `default-members`
  excluye la demo — compilar el workspace = compilar solo el motor
  (8 crates). `gizmo` (math+render) se queda en el facade por ser
  utilidad de depuración del motor. Verificación: 255 tests de motor +
  107 de demo = 362 (inventario exacto preservado), hashes de píxeles
  del arnés idénticos, smoke del binario demo offline OK.
  verificada (hashes del arnés idénticos) y demo type-check verde.

### Core fixes — ECS and Arena
- Fixed stale-entity `has`/`remove` operations incorrectly affecting components of recycled IDs.
- Made `World::entities` private to ensure that component cleanup cannot be bypassed. Use `World::spawn_empty`, `World::spawn`, `World::despawn`, `World::entities()` and `World::is_alive` instead. **Breaking API change.**
- Replaced the unsafe ECS two-component mutable join with standard-library checked disjoint borrows.
- Fixed Arena to align absolute returned addresses, check overflow, and reject zero/non-power-of-two alignment. This changes previous `align=0` behavior.
- Added regression tests for entity lifecycle, ID reuse, allocator alignment and arithmetic failures.

### Added
- Software 3D rasterizer: Z-buffer, frustum clipping, perspective-correct texturing.
- Blinn-Phong + Cook-Torrance PBR shading; flat/Gouraud/Phong modes.
- Render modes: shaded, depth, normals.
- MSAA supersampling, alpha blending, render-to-texture, multi-camera.
- Postprocess: fog, bloom, color grading (LUT), vignette, ACES tonemapping.
- Textures: mipmaps, anisotropic approximation, wrap modes, UV transforms, atlas packer.
- ECS: sparse-set storage, generational entities, queries, mutable joins, resources, systems, schedule, plugins, events.
- Physics: kinematic AABB collision, gravity, character controller, distance constraints.
- Pathfinding: A* on grids with 8-connected movement + no corner-cutting.
- Strategy: box selection, move commands, navgrid navigation.
- AI: behavior trees (sequence/selector/invert/action), steering (seek/arrive/flee).
- Skeletal animation: bone hierarchy, skin matrices, vertex skinning.
- Inverse kinematics: 2-bone IK with pole vector.
- Particles: CPU emit/integrate/despawn.
- Save/load: binary serialization of (Name, Transform) entities.
- Input: keyboard/mouse/touch with action mapping.
- Audio: headless mixer with channels and volume.
- UI: immediate-mode rects/labels, bitmap text renderer (3x5 font).
- Observability: ASCII art preview, frame analysis (coverage/bbox/depth), world summary, profiler.
- Debug: line renderer (Bresenham), gizmos (AABB/axes), cvars, scripting evaluator.
- Rendering infra: Backend trait, SoftwareBackend, framegraph, frustum culling, render sorting.
- Math: Mat4 (Gauss-Jordan inverse), quaternions, dual-quaternion transforms, curves (Bézier/Catmull-Rom), noise (value/fBm), spatial hash.
- Engine: object pool, arena allocator, frame budget, LOD selector, instancing, static batching, mesh dedup, asset validation, asset store (LRU), prefab system.
- Testing: 170+ unit/integration/property/perf/regression tests. Golden hash visual regression. CI config (fmt+clippy+tests).
- Docs: README, TESTING, CONTRIBUTING, ROADMAP (200 phases, 97 done).
- GPU backend (`gpu` feature, wgpu 22): offscreen renderer with Blinn-Phong WGSL shader that mirrors `shader.rs` 1:1 (ambient/directional/point with range attenuation + per-material specular), depth buffer, RGBA8 render target, GPU→RAM readback into the CPU `Framebuffer`, adapter info reporting. `gpu_demo` renders the showcase scene on GPU, saves `gpu_render.png` + `cpu_render.png`, computes a CPU-vs-GPU pixel similarity metric, and benchmarks 300 frames. Env-var overrides for backend-matrix testing (`WGPU_BACKEND`, `WGPU_POWER_PREF`, `WGPU_ADAPTER_NAME`) — implemented engine-side because wgpu 22 doesn't apply them on its own. See `GPU_TESTING.md`.
  - **Validated on hardware**: NVIDIA RTX 3070 Ti via Vulkan — pixel-perfect CPU match (100.0% similarity, 0.0 mean diff) at 392-424 FPS @ 800x600 including GPU→RAM readback; 168 tests pass on MSVC.
- GPU diffuse texturing (roadmap M7-94): per-object texture bind groups with an `RwLock` cache (fingerprint = dimensions + filter), 1x1 white fallback texture, nearest/bilinear repeat samplers matching `FilterMode`, and a shader base of `texture(uv with V flipped) * albedo` — exact parity with `Material::base_color` and the OpenGL V convention of `Texture::sample`.
  - **Validated on hardware (Round 3)**: 100.0% pixel similarity (0.1/255 mean diff) on BOTH Vulkan (380 FPS) and Dx12 (656 FPS) — backend matrix validated on the RTX 3070 Ti.
- GPU inline shadows (roadmap M7-95): the CPU-generated shadow map (same `RenderMode::Depth` pass + orthographic light camera with the up-vector fix as `showcase_live`) is uploaded as an R32Float texture and sampled per-fragment in WGSL, replicating `rasterizer::shadow_factor` exactly — NDC bounds check ("giant square" fix), Y flip, clamped PCF, `1 - (shadowed/total) * darkness`, and the `lit * sh + lit * (1-sh) * 0.3` attenuation. `set_shadow_map` / `clear_shadows` API; dummy 1x1 map (value 1.0 = fully lit) when disabled. Guarded by a permanent WGSL-mirror unit test in `rasterizer.rs` and an end-to-end recipe check (`examples/shadow_check.rs`).
  - **Validated on hardware (Round 4)**: 96.8% pixel similarity (2.0/255 mean diff) on both Vulkan (383 FPS) and Dx12 (609 FPS) — shadow sampling costs ~0 FPS.
- GPU shadow pass (roadmap M7-96): `render_shadow_map_on_gpu` generates the shadow map ENTIRELY on the GPU with a dedicated depth-only pipeline (no fragment shader, depth attachment only) — dynamic lights no longer pay the CPU map render. The shadow map is now a Depth32Float texture (the standard shadow-map format): rendered by the GPU pipeline and sampled as `texture_depth_2d` via `textureLoad`; CPU maps upload to the same format through `set_shadow_map`. `vs_shadow` applies the depth-range bridge in-shader (`z' = (z+w)·0.5`) so GPU-generated map values land on the SAME scale as CPU maps (`ndc_z·0.5+0.5`) and the sampling code is origin-agnostic. The GPU map texture is reused across frames when dimensions match; `read_current_shadow_map()` reads the active map back for verification; `wait_idle()` for timing. Pending hardware validation (Round 5).
  - **Validated on hardware (Round 5)**: map parity 100.00% (mean diff 1e-6), map generation 4.4x/2.6x faster (Vulkan/DX12), and sampling the GPU map yields the same image as the CPU map (96.8% both). Dynamic benchmark (shadow pass + render + readback per frame): 321 FPS Vulkan / 517 FPS Dx12.
- GPU backface culling with hardware-validated winding (roadmap M7-97): three main pipelines (no culling by default, cull Back with front CCW, cull Back with front CW) switchable at runtime via `set_backface_culling` / `GpuCullMode`. The demo A/B/C-tests all three against the CPU reference (which now culls, matching `showcase_live`) — the mode matching the no-culling control is the correct winding; the wrong one deletes the single-sided floor and darkens objects. The shadow pass never culls (parity with the CPU depth pass). Pending hardware validation (Round 6).
  - **Validated on hardware (Round 6)**: winding is CCW — cull-Back/CCW matches the control (96.7% vs 96.0%) while the wrong winding collapses to 34.3% (floor deleted + dark objects, as predicted). Culling adds +18% FPS (380 vs 321). 
- GPU window with presentation surface (Round 7): `new_with_surface` constructs the backend from a winit surface (same instance, adapter filtered by surface support); main pipelines are now cached per color-target format so the same scene renders to the offscreen Rgba8Unorm target AND to whatever format the window's swapchain reports (linear preferred via `choose_surface_format`); `render_to_views` renders directly to arbitrary views — the window path pays NO readback. `render_to_framebuffer` is now a thin wrapper (encode + readback) over the shared `encode_frame` core. `examples/gpu_window.rs`: winit 0.30 + wgpu real-time window with WASD/mouse-look, day-night cycle with per-frame GPU shadow pass, resize handling, and FPS + render-time in the title. Pending hardware validation (Round 7).
- GPU terror FX pack (roadmap M7-98): `render_with_fx` + `GpuFxParams` apply vignette (exact `postprocess::vignette` math), CRT scanlines, per-frame uniform grain, and chromatic aberration (±2 px channel shift, edge-clamped) in ONE fullscreen pass (fullscreen-triangle vertex shader, no vertex buffers) over the offscreen scene texture, with byte-comparable parity against the CPU chain (same order: vignette → scanlines → grain → chroma). New `examples/wgsl_check.rs` extracts all three WGSL shaders from source and validates them with naga WITHOUT a GPU (CI-friendly; `naga` dev-dep now enables `wgsl-in`). Pending hardware validation (Round 8).
  - **Validated on hardware (Round 8)**: 96.6% fx parity (2.3/255 mean diff), full regression identical to Round 6, and the window runs at 165 FPS (vsync) with **0.13 ms render** — ~7,700 FPS of capacity, 20x the readback path.
- Real-time terror FX in the window (Round 9): `render_fx_to_views` chains scene → intermediate texture (`create_intermediate_color`) → fx pass → surface, with fx pipelines cached per output format (`Arc`-wrapped, like all non-Clone wgpu resources) and per-view bind groups. `gpu_window` starts with the terror pack ON, film grain animated per frame with showcase_live's LCG, and an **F** key to toggle effects live. Roadmap: phases 93 (wgpu backend) and 94 (backend selection) marked done — **176/200 (88%)**.

### Added (ECO — diseño)
- `GDD.md` v0.3 — design bible with TUNABLE NUMBERS: need decay rates (hunger 4.2/h, thirst 6.3/h...), zombie stats table (speeds, HP, 70°/30m vision cone), the NOISE PHYSICS table (sneak 2m → shotgun 200m), wound/infection probabilities (scratch 7% / laceration 25% / bite 100%) with the H0→H48 infection timeline, item catalog v1 (weight/kcal), loot probability tables per container with week-based scarcity curve, and the §10 months-long difficulty curve. Plus `ROADMAP_ECO.md`: the GAME's roadmap (separate from the engine's) — F0 M1-M6 (M1 done), F1 "La calle" in 5 verifiable milestones, F2-F6 through NPC factions, with the round-based verification protocol baked into every milestone.

### Added (ECO — F0/M1)
- **Static batch caching** (`GpuBackend::set_static_scene(scene, count)`): the first N scene objects (walls/floor — geometry that never moves) upload their vertex/index buffers to the GPU ONCE instead of every frame; the rest (characters, doors) remain dynamic. Both the main pass AND the GPU shadow pass reuse the batch. `GpuMesh::draw_ranges` now carries the global object index so batches can start at any scene offset; `draw_groups` merges by texture across the static/dynamic split. The horror playground opts in (also on `G` regenerate) — expected: render-ms drop + unchanged draw counts.
- Project definition: `GDD.md` v0.2 — ECO (working title), a PZ-inspired zombie survival in modern Mexico, 100% procedural infinite world (hierarchical chunks: terrain→roads→towns→barrios→blocks→interiors→loot), 1st/3rd person, permadeath, months-long games, configurable retro-horror look. Closed decisions: character creation F2, progressive firearms, persistent corpse (no reanimation), single-player-first, vehicles F4/F5, NPC factions via incremental path (F3 traces → F6). Roadmap F0 (engine: M1-M6) → F1 "La calle" → F5.

### Added (game-readiness)
- Flashlight shadows: the horror playground's shadow map now renders FROM the lantern (perspective camera at the eye, fov = 2× outer cone angle) — the beam casts shadows, walls block the light, and the "lights up as you approach" feel is gone. Cone tightened (9°→22°), glow point light reduced to a minimum, ambient dimmed to near-zero: the lantern is the protagonist.
- Stereo audio with directional panning: `Channel::pan` (equal-power law) + `AudioMixer::mix_stereo`; the audio output callback uses it on 2-channel devices. Playground footsteps now pan left/right from the source's lateral angle relative to the view — you HEAR which corridor they come from. Footstep synthesis upgraded (thump + body + filtered-noise grit) with deterministic per-step pitch/volume variation.
- Draw-call batching: consecutive scene objects sharing a texture now render in ONE draw call (pure `draw_groups()` fn, unit-tested without GPU) — the dungeon's ~118 walls collapse to 1 draw and each 13-part mannequin to 1. `GpuBackend::draw_calls()` exposes the count (shown in the playground title). 187 tests.
- Procedural map generation (`procgen`, fase "motor listo"): `dungeon(config)` builds a seed-deterministic BSP dungeon (rooms + L-corridors carved into a `pathfinding::Grid`) — A* and AI work on it immediately. `dungeon_scene()` meshes it with floor/ceiling + GREEDY-MERGED wall rects (1187 wall cells → 77 objects, 15x fewer draw calls). `Dungeon::ascii()` for classic observability, `connected()` flood-fill validation, `spawn()` in the largest room. 6 tests: determinism, seed variety, connectivity across 8 seeds, room bounds, greedy-meshing savings, A* pathing.
- Procedural character (`character`): `ProceduralCharacter` — a 13-part mannequin (pelvis, torso, head, eyes, 2-segment arms/legs) generated in code, no assets. Mathematical walk cycle: counter-phase hips/shoulders, knees that flex on recovery swing, vertical bob + idle breathing, forward lean. `spawn` adds parts to a Scene; `animate(scene, t, walk)` writes poses per frame — plugs straight into the GPU window loop. 5 tests: part count, grounding, cycle motion, determinism, placement. Tests also caught two real bugs before release (translation column of the engine's row-major Mat4; FNV hash overflow).
- `examples/procgen_demo.rs`: generates a dungeon, prints the ASCII map + connectivity + A* stats, spawns 3 mannequins (one idle, two walking) and renders the whole thing with shadows to `procgen_render.png` — 103 ms CPU render, runs anywhere including CI.
- Real audio output (fase "motor listo"): `audio_out::AudioOutput` (feature `audio`, cpal 0.15) streams the existing headless `AudioMixer` to the default output device — the engine finally MAKES SOUND. Thread-safe API from the game thread (`play`, `set_master`, `stop_all`); the cpal callback drains a command channel and mixes mono frames duplicated to all channels. f32 devices only (WASAPI shared/PulseAudio/CoreAudio standard). Known v1 limits: no resampling yet (WAVs should match the device rate), mono channels. `examples/audio_demo.rs`: 440 Hz tone, frequency sweep, generated melody, optional `test.wav`. Type-checked in sandbox against a faithful cpal-0.15 API stub (ALSA unavailable there); hardware validation pending on the user's machine.

### Added (game-readiness)
- Spot light (`Light::Spot`): cone flashlight with smooth inner→outer falloff and range attenuation — implemented with exact parity in BOTH renderers (CPU `shader.rs` + GPU WGSL, type 3 in the light uniforms with a new `light_params2` array for the cone cosines). The WGSL loop restructured to `if/else if/else` — validated by naga. 2 tests: illuminates inside the cone / dark outside, distance attenuation.
- Spatial audio in the playground: mannequin footsteps synthesized (72 Hz thump + click, 90 ms) with volume from `spatial_volume` (distance to the player), synced to the walk cycle; a two-thump synthesized heartbeat that gets louder as the A* hunter closes within 7 units. The lantern is now a real `Light::Spot` following the view direction (14°→30° cone, flicker) plus a soft player-glow point light.
- **Horror playground** (`examples/horror_playground.rs`, fase 192 — dogfooding): first-person GPU window inside a procedural dungeon. Player with grid-based slide collision, a flickering lantern (point light following the player), 4 wandering mannequins + 1 A\* hunter that paths to the player every 3.5 s, dynamic GPU shadows, terror FX with animated grain, `G` regenerates the whole dungeon live with a new seed, and an optional generated ambient drone (with `--features gpu,audio`). Everything the engine built so far, working together.

### Fixed
- GPU FX crash (Round 8): the offscreen render-target texture lacked `TEXTURE_BINDING` usage — the terror-FX pass samples it as input, so `create_bind_group('FX Bind Group')` panicked at startup ("Usage flags ... do not contain required usage flags TextureUsages(TEXTURE_BINDING)"). Added the flag.
- GPU shadow map crash (Round 5): `Queue::write_texture` to a **Depth32Float** texture is **forbidden** in wgpu 22 ("Copying to textures with format Depth32Float and aspect All is forbidden") — `set_shadow_map` panicked. Fix: CPU maps upload as **R32Float** (write_texture-friendly) while GPU-rendered maps stay **Depth32Float**; both bind to the SAME layout because wgpu accepts Depth32Float where `Float { filterable: false }` is declared (verified in wgpu-core 22 `device/resource.rs`: `(Float{filterable:false}, Depth) => {}`). The shadow shader samples `texture_2d<f32>` via `textureLoad` regardless of the source format.
- `gpu_backend` was written against the wgpu 24/25 API but the project pins wgpu 22 (19 compile errors). Rewritten for the wgpu 22 API: `request_adapter` returns `Option` (not `Result`), `DeviceDescriptor::memory_hints`, `entry_point` is `&str` (not `Option`), `VertexState`/`FragmentState::compilation_options`, `RenderPipelineDescriptor::cache`, `create_buffer_init` via the `DeviceExt` trait, `Buffer::slice(..)` with explicit range, `ImageCopyTexture`/`ImageCopyBuffer`/`ImageDataLayout` (the `TexelCopy*` names are wgpu 24+), and `get_mapped_range()` returns a `BufferView` directly.
- GPU convention bridges, verified against the engine source: engine projection uses OpenGL NDC z ∈ [-1,1] but WebGPU clips z ∈ [0,1] → the view-projection matrix is remapped at upload time (row 2' = (row2 + row3) * 0.5); Mat4 is row-major so the uniform upload transposes it for WGSL; the CPU rasterizer already uses a top-left framebuffer origin so no Y flip is needed; backface culling is disabled in GPU v1 (winding parity is validated on real hardware before enabling it).
- Unused-import warnings in `gpu_backend` when building without the `gpu` feature.

### Known Limitations
- GPU backend v3 (`gpu` feature): no mipmaps/anisotropic on the GPU path, no backface culling yet, texture changes with unchanged dimensions need `clear_texture_cache()`, `set_shadow_map` (CPU map upload) needs the DEPTH_TEXTURE_AND_BUFFER_COPIES downlevel flag (universal on modern Vulkan/DX12/Metal; `render_shadow_map_on_gpu` does not), and every frame pays a GPU→RAM readback (the offscreen bottleneck). Software renderer remains the default and the source of truth for visuals.
- Audio output requires the `audio` feature (cpal); no resampling yet — WAVs should match the device sample rate.
- No networking; single-player only.
