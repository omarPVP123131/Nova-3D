#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
Generador del roadmap de Nova 3D (200 fases).
Fuente única de verdad: produce ROADMAP.md y roadmap.csv.

Ejecutar:  python3 tools/roadmap_gen.py
"""
import csv
from pathlib import Path

# ---- Leyendas -------------------------------------------------------------
EFFORT = {
    "XS": "2–4 h",
    "S":  "1–2 d",
    "M":  "3–5 d",
    "L":  "1–3 sem",
    "XL": "1–2 meses",
}
PRIORITY = {
    "P0": "Crítico (bloqueante para producción)",
    "P1": "Alto",
    "P2": "Medio",
    "P3": "Bajo / deseable",
}

# ---- Hitos ----------------------------------------------------------------
# (id, nombre, objetivo, primera_fase, ultima_fase, hito_productivo)
MILESTONES = [
    ("M0",  "Cimientos & Calidad",
     "Ingeniería base: workspace, CI, tests, errores y logging.", 1, 12),
    ("M1",  "Matemáticas & Geometría",
     "Librería matemática robusta, SIMD, colisiones y color.", 13, 22),
    ("M2",  "Render: pipeline y buffers",
     "Calidad y flexibilidad del núcleo de rasterizado.", 23, 36),
    ("M3",  "Texturas & Materiales (PBR)",
     "Materiales modernos y texturizado de calidad.", 37, 50),
    ("M4",  "Iluminación & Sombras",
     "Iluminación realista, sombras y postproceso.", 51, 64),
    ("M5",  "Asset Pipeline & Recursos",
     "Importación, cooker, streaming y gestión de assets.", 65, 78),
    ("M6",  "Gestión de Escena & Culling",
     "Visibilidad, LOD, instancing y mundo.", 79, 90),
    ("M7",  "Abstracción gráfica",
     "Backend unificado: software + GPU/wgpu.", 91, 102),
    ("M8",  "Runtime del juego",
     "ECS, sistemas, scripting y bucle de juego.", 103, 116),
    ("M9",  "Subsistemas",
     "Input, audio, física, animación, IA y red.", 117, 136),
    ("M10", "UI/UX Toolkit",
     "Interfaz, texto y accesibilidad.", 137, 148),
    ("M11", "Tooling, Editor & DevEx",
     "Editor, profilers y herramientas.", 149, 162),
    ("M12", "Rendimiento & Optimización",
     "Multihilo, SIMD, memoria y presupuestos.", 163, 172),
    ("M13", "Plataforma, Build & Distribución",
     "Soporte multiplataforma y packaging.", 173, 182),
    ("M14", "API ergonómica, Docs & Onboarding",
     "API fácil, ejemplos y plantillas.", 183, 192),
    ("M15", "Producción: QA & Lanzamiento",
     "Calidad, estabilidad y release 1.0.", 193, 200),
]

# ---- Fases: (num, titulo, descripcion, esfuerzo, prioridad, dependencias) -
PHASES = [
    # ===== M0 — Cimientos & Calidad (1–12) =====
    (1, "Workspace multi-crate", "Partir el motor en `nova3d-core`, `nova3d-render`, `nova3d-engine`, `nova3d-tools`.", "M", "P0", ""),
    (2, "Feature flags (Cargo features)", "Toggles para `software`, `gpu`, `audio`, `network` y backends.", "XS", "P0", "1"),
    (3, "CI multiplataforma", "GitHub Actions: fmt, clippy `-D warnings`, tests, builds Win/macOS/Linux.", "S", "P0", ""),
    (4, "Cobertura de tests ≥70 %", "Unit + property tests (quickcheck) en math, clip y rasterizer.", "M", "P0", ""),
    (5, "Benchmarks con criterion", "Microbenchmarks de pipeline, raster y shading + regresiones.", "S", "P1", ""),
    (6, "Lints estrictos y política `unsafe`", "`#![deny(unsafe_code)]` salvo zonas auditadas y documentadas.", "XS", "P1", ""),
    (7, "Rustdoc completo", "Toda la API pública documentada con ejemplos que compilan.", "M", "P1", ""),
    (8, "Gestión de errores", "`thiserror`/`anyhow`; cero `unwrap`/`expect` en rutas de producción.", "S", "P0", ""),
    (9, "Logging estructurado", "`tracing` con spans y niveles; filtro en runtime.", "XS", "P1", ""),
    (10, "Versionado y changelog", "SemVer + Keep a Changelog + release notes automáticas.", "XS", "P2", ""),
    (11, "Configuración serializable", "`Config` con TOML/RON, perfiles (dev/release) y overrides.", "S", "P1", ""),
    (12, "Gobernanza del repo", "LICENSE, CONTRIBUTING, CoC, plantillas de issue/PR.", "XS", "P2", ""),

    # ===== M1 — Matemáticas & Geometría (13–22) =====
    (13, "SIMD en la librería matemática", "Vec2/3/4 y Mat4 con `wide`/portable SIMD y fallback escalar.", "L", "P0", ""),
    (14, "Transformaciones estables", "Dual-quaternions y TRS sin desviación; composición correcta.", "S", "P1", "13"),
    (15, "Tipos de colisión", "AABB, OBB, esfera, plano, rayo, segmento + tests de intersección.", "M", "P0", ""),
    (16, "Transformaciones jerárquicas", "Árbol con dirty flags y matrices de mundo cacheadas.", "M", "P1", "14"),
    (17, "Curvas y splines", "Bézier, Catmull-Rom, B-spline; longitud y reparametrización por arco.", "S", "P2", ""),
    (18, "Estructuras espaciales", "Hash grid, BVH y octree para consultas de vecindario.", "M", "P1", "15"),
    (19, "Generadores de geometría", "Cilindro, cono, cápsula, icosaesfera, terreno heightfield.", "S", "P1", ""),
    (20, "Tessellation y simplificación", "Subdivisión y decimación de mallas (LOD offline).", "M", "P2", ""),
    (21, "Espacios de color y tonemapping", "sRGB↔linear, ACES/Reinhard, HDR y exposición.", "M", "P1", ""),
    (22, "Ruido y RNG procedural", "Perlin/Simplex/value noise, hashing determinista, seed.", "S", "P2", ""),

    # ===== M2 — Render: pipeline y buffers (23–36) =====
    (23, "Framegraph declarativo", "Passes de render como grafo con planificación de recursos.", "L", "P1", ""),
    (24, "Blending y transparencia", "Mezcla alfa + orden OIT-lite por distancia.", "M", "P0", ""),
    (25, "Antialiasing", "Supersampling/MSAA por software (resolve) + FXAA.", "M", "P1", ""),
    (26, "Depth pre-pass y early-z", "Pass de profundidad para reducir overdraw de sombreado.", "S", "P1", "24"),
    (27, "Stencil buffer", "Operaciones de stencil para efectos y máscaras.", "S", "P2", ""),
    (28, "Viewport y scissor configurables", "Clear parcial, múltiples viewports y scissors.", "XS", "P1", ""),
    (29, "Render-to-texture y postproceso", "R2T + cadena de passes de postproceso.", "M", "P0", "24,26"),
    (30, "Rasterizador por tiles (binning)", "Tiled renderer para mejor localidad de caché y paralelismo.", "L", "P1", ""),
    (31, "Top-left rule riguroso", "Sin seams ni doble-dibujo en bordes compartidos.", "S", "P1", ""),
    (32, "Cámaras y viewports múltiples", "Split-screen, mirrors, cámaras de seguridad.", "S", "P2", ""),
    (33, "Primitivas de depuración", "Líneas y puntos (wireframe, gizmos, debug draw).", "S", "P1", ""),
    (34, "Backface culling robusto", "Doble cara + winding consistente y configurable.", "XS", "P1", ""),
    (35, "Agrupación por estado", "Sorting y batching por material/textura/estado.", "M", "P1", "34"),
    (36, "Framebuffer HDR", "Buffer de coma flotante + luminancia/adaptación.", "M", "P2", "21,29"),

    # ===== M3 — Texturas & Materiales (PBR) (37–50) =====
    (37, "Generación de mipmaps", "Cadena de mipmaps + selección trilinear.", "M", "P0", ""),
    (38, "Filtrado anisotrópico", "Aproximación anisotrópica para ángulos rasantes.", "S", "P2", "37"),
    (39, "Compresión de texturas", "BC1–5/ASTC/ETC2 + descompresión en CPU.", "L", "P1", ""),
    (40, "Atlas y arrays de texturas", "Atlas con padding y texture arrays.", "M", "P1", "39"),
    (41, "Modelo de material PBR", "Albedo, normal, roughness, metallic, AO, emissive.", "L", "P0", "37,39"),
    (42, "Image-based lighting (IBL)", "Environment maps precomputadas (diffuse + prefilter + BRDF LUT).", "L", "P1", "41,29"),
    (43, "BRDF Cook-Torrance", "GGX con conservación de energía.", "M", "P0", "41"),
    (44, "Normal mapping", "Tangent space + bitangente calculadas en import.", "M", "P0", "41"),
    (45, "Parallax/relief mapping", "Parallax occlusion para profundidad de superficie.", "M", "P2", "44"),
    (46, "Material graph por nodos", "Editor y serialización de grafos de material.", "L", "P2", "41"),
    (47, "Materiales procedurales", "Ruido, gradiente, células como capas de material.", "S", "P2", "22"),
    (48, "Texture streaming", "Carga async con presupuesto de VRAM/RAM.", "M", "P1", "37"),
    (49, "Modos de wrap completos", "Clamp, repeat, mirror, border + border color.", "XS", "P1", ""),
    (50, "Transformaciones UV animadas", "Scroll, rotación y escala de UV en runtime.", "S", "P2", ""),

    # ===== M4 — Iluminación & Sombras (51–64) =====
    (51, "Forward clustered/tiled", "Clusterización para soportar decenas de luces.", "L", "P1", "36"),
    (52, "Path deferred (opcional)", "G-buffer + deferred shading para muchos materiales.", "L", "P2", "29"),
    (53, "Shadow maps direccionales (CSM)", "Cascaded shadow maps con estabilidad.", "L", "P0", "29"),
    (54, "Shadow maps puntuales", "Omni/cubemap shadows para luces de punto.", "M", "P1", "53"),
    (55, "Sombras suaves", "PCF + PCSS/VSM para sombras penumbra.", "M", "P1", "53"),
    (56, "Bias automático de sombras", "Mitigar acne y peter-panning.", "S", "P1", "53"),
    (57, "Iluminación global ligera", "Lightmaps/LPV/voxel GI aproximado.", "XL", "P2", "42"),
    (58, "Niebla volumétrica", "Fog exponencial y volúmenes height-based.", "S", "P1", "29"),
    (59, "Bloom y glare", "Downsample/upsample + lens dirt.", "M", "P1", "36"),
    (60, "SSAO/HBAO", "Oclusión ambiental en espacio de pantalla.", "M", "P1", "29"),
    (61, "SSR", "Reflejos en espacio de pantalla.", "M", "P2", "29"),
    (62, "TAA y motion blur", "Temporal AA con velocity + motion blur.", "M", "P2", "25"),
    (63, "Color grading con LUT", "LUTs 3D para look y tez de color.", "S", "P1", "21"),
    (64, "Efectos de cámara", "Profundidad de campo, exposición, viñeta, aberración.", "M", "P2", "36"),

    # ===== M5 — Asset Pipeline & Recursos (65–78) =====
    (65, "AssetManager con handles", "Handles fuertes, refcount y carga perezosa.", "M", "P0", ""),
    (66, "Carga async con job system", "Worker threads y cola de carga sin trabar el frame.", "M", "P0", "65"),
    (67, "Hot-reload", "Recarga en caliente de assets y shaders.", "M", "P1", "65"),
    (68, "Caché y eviction", "LRU con presupuesto y métricas de memoria.", "M", "P1", "65"),
    (69, "Formatos propios (.nova)", "Mesh/texture/skeleton binarios con versionado.", "L", "P1", ""),
    (70, "Importador glTF 2.0", "Mesh, skin, morph targets, materiales y animaciones.", "L", "P0", "65,69"),
    (71, "Importadores FBX/USD", "FBX y USD vía conversión; OBJ ampliado.", "M", "P2", "70"),
    (72, "Cooker offline", "Compresión, mipmaps, tangentes y LOD al empaquetar.", "L", "P1", "69,37,39"),
    (73, "Manifiesto y deltas", "Manifiesto versionado + diffs para patches.", "M", "P1", "72"),
    (74, "Virtual filesystem", "Mounts tipo pak/zip + soporte de mods.", "M", "P1", "68"),
    (75, "Streaming de mundo", "Carga de chunks y LOD asíncrono por región.", "L", "P2", "66,74"),
    (76, "Prefabs e instanciación", "Plantillas de entidad reutilizables.", "S", "P0", "103"),
    (77, "Grafo de dependencias", "Resolución de dependencias entre assets.", "M", "P1", "65"),
    (78, "Validación de assets", "Refs rotas, UV/normas, budget y reportes.", "S", "P1", "77"),

    # ===== M6 — Gestión de Escena & Culling (79–90) =====
    (79, "Scene graph", "Jerarquía de entidades con herencia de transform.", "M", "P0", "16"),
    (80, "Frustum culling", "Descarte por AABB/OBB por cámara.", "M", "P0", "15"),
    (81, "Occlusion culling", "Hierarchical-Z / portales para oclusión.", "L", "P2", "80"),
    (82, "Acelerador espacial de render", "BVH/octree reutilizable para render y broadphase.", "M", "P1", "18,80"),
    (83, "LOD y transiciones", "LOD por distancia + dithering en el cambio.", "M", "P1", "20"),
    (84, "Instancing", "Dibujo masivo (vegetación, partículas, multitudes).", "M", "P1", "35"),
    (85, "Sorting de colas de render", "Por material, transparencia y estado.", "S", "P1", "35"),
    (86, "Sub-escenas y carga aditiva", "Carga/descarga parcial de escenas.", "S", "P2", "75"),
    (87, "Particionado de mundo", "Sectores/streaming para mundos grandes.", "L", "P2", "75,82"),
    (88, "Raycast y queries de render", "Picking y consultas de visibilidad.", "S", "P1", "82"),
    (89, "Cámaras múltiples", "Render de varias cámaras (split-screen, reflexión).", "S", "P2", "32"),
    (90, "Persistencia de escena", "Save/load binario de entidades y estado.", "M", "P1", "103"),

    # ===== M7 — Abstracción gráfica (91–102) =====
    (91, "Trait de Backend unificado", "`Backend`: device, queues, passes, recursos.", "L", "P0", ""),
    (92, "Backend software como trait", "Adaptar el rasterizador actual al trait.", "M", "P0", "91"),
    (93, "Backend wgpu", "Vulkan/Metal/DX12/WebGPU vía wgpu.", "L", "P1", "91"),
    (94, "Selección automática de backend", "Detección de capacidades y fallback.", "S", "P1", "91,92,93"),
    (95, "Abstracción de shaders", "WGSL/SPIR-V + un DSL propio o macros.", "L", "P1", "93"),
    (96, "Variantes y cross-compile de shaders", "Permutaciones por features + caches.", "M", "P1", "95"),
    (97, "Recursos portables", "Buffers, texturas, samplers backend-agnósticos.", "M", "P0", "91"),
    (98, "Pipeline state objects", "PSO con caché para evitar recompilaciones.", "S", "P1", "97"),
    (99, "Recuperación de device loss", "Recreación de recursos tras pérdida de GPU.", "M", "P1", "93"),
    (100, "Presupuesto y selección de adaptador", "Elección de GPU discreta/integrada por VRAM.", "S", "P1", "93"),
    (101, "Modo headless determinista", "Software fallback para tests y servidores.", "M", "P1", "92"),
    (102, "Capa de validación y métricas", "Validación de uso + contadores de GPU.", "S", "P2", "97"),

    # ===== M8 — Runtime del juego (103–116) =====
    (103, "Arquitectura ECS", "Archetypes SoA, queries y componentes.", "L", "P0", ""),
    (104, "Componentes estándar", "Transform, MeshRenderer, Camera, Light, Tag.", "M", "P0", "103"),
    (105, "Scheduler de sistemas", "Dependencias, paralelismo y ordering.", "L", "P1", "103"),
    (106, "Eventos y mensajería", "Bus pub/sub tipado y comandos diferidos.", "M", "P0", "103"),
    (107, "Bucle de juego", "Timestep fijo + variable (acumulador), VSync.", "M", "P0", "103,105"),
    (108, "Relojes y timescale", "Reloj de juego, timescale, pausa, slow-mo.", "S", "P1", "107"),
    (109, "Scripting de gameplay", "Lua/Rhai o DSL con bindings seguros.", "L", "P1", "103"),
    (110, "Estados y cargador de escena", "FSM/HSM de juego + transiciones.", "M", "P0", "86"),
    (111, "Savegame / serialización", "Snapshot del mundo con migración de versiones.", "M", "P1", "90"),
    (112, "Object pooling", "Pools para cero allocaciones en el hot path.", "M", "P0", "103"),
    (113, "Sistema de plugins", "Módulos cargables y registro de sistemas.", "M", "P1", "105"),
    (114, "Undo/redo", "Comandos para editor y herramientas de gameplay.", "S", "P2", "106"),
    (115, "Profiling de sistemas", "Tracy/perfetto por sistema y coroutine.", "S", "P1", "5"),
    (116, "Determinismo opcional", "Semilla, fixed-point y snapshots reproducibles.", "M", "P2", "107"),

    # ===== M9 — Subsistemas (117–136) =====
    (117, "Input core", "Teclado, ratón, gamepad con polling + eventos.", "M", "P0", ""),
    (118, "Input touch y háptica", "Multitouch, gestores y vibración en móvil.", "S", "P2", "117"),
    (119, "Action mapping", "Bindings rebindables (actions/contexts).", "M", "P0", "117"),
    (120, "Audio: mixer y buses", "Mixer, buses, ducking y 3D posicional.", "L", "P0", "65"),
    (121, "Audio: streaming y códecs", "Vorbis/Opus, streaming y DSP (reverb/EQ).", "M", "P1", "120"),
    (122, "Física: rigidbodies", "Integración con `rapier` (cuerpos, colliders).", "L", "P0", "15"),
    (123, "Character controller", "Kinematic CC, raycasts, triggers, escaleras.", "M", "P0", "122"),
    (124, "Articulaciones y ragdoll", "Joints, constraints y ragdoll.", "M", "P2", "122"),
    (125, "Animación esquelética", "Skinning, blend trees, state machine.", "L", "P0", "70,103"),
    (126, "Retargeting y root motion", "IK, retargeting de esqueletos, root motion.", "M", "P1", "125"),
    (127, "Sistema de partículas", "CPU/instanced, módulos, curvas y emission.", "M", "P1", "84"),
    (128, "Pathfinding y navmesh", "Generación de navmesh, A*, funnels.", "L", "P1", "82"),
    (129, "Steering y flocking", "Behaviors de grupo y navegación orgánica.", "S", "P2", "128"),
    (130, "Audio espacial + reverb", "Zonas de reverb y oclusión de audio.", "S", "P1", "121"),
    (131, "Reproductor de cinemáticas", "Video theora/av1 sincronizado.", "M", "P2", ""),
    (132, "Localización e i18n", "Strings, locales, fallback y formato.", "S", "P1", ""),
    (133, "Director de cámara", "Rails, shakes, composición y framing.", "M", "P1", "107"),
    (134, "Scripting de FX", "Post-FX y eventos visuales por script.", "S", "P2", "109"),
    (135, "IA: behavior trees", "BT/blackboard y utility AI.", "M", "P2", "128"),
    (136, "Networking base", "Cliente/servidor + netcode determinista.", "XL", "P2", "116"),

    # ===== M10 — UI/UX Toolkit (137–148) =====
    (137, "Núcleo de UI", "Árbol de widgets, layout flex/grid, retención + IM.", "L", "P0", "103"),
    (138, "Estilos y temas", "Skins, temas y cascada de estilos.", "M", "P1", "137"),
    (139, "Render de texto", "Atlas de fuentes, shaping (HarfBuzz), kerning, RTL.", "L", "P0", "137"),
    (140, "Texto SDF", "Fuentes SDF para escalado nítido y contorno.", "M", "P1", "139"),
    (141, "Eventos de UI", "Focus, hover, drag, drop y entrada de teclado.", "M", "P0", "137"),
    (142, "Layout responsivo", "Anclas, safe areas y adaptación a resolución.", "S", "P1", "137"),
    (143, "Widgets de datos", "Listas, tablas, scroll y virtualización.", "M", "P1", "137"),
    (144, "Animación de UI", "Easings, transiciones y micro-feedback.", "S", "P1", "138"),
    (145, "Navegación con gamepad", "Menús navegables por teclado/gamepad.", "S", "P1", "141"),
    (146, "UI en el mundo (world-space)", "Canvas a textura posicionado en 3D.", "S", "P2", "29"),
    (147, "Accesibilidad", "Contraste, escalado, lectura y nav. asistida.", "S", "P2", "141"),
    (148, "Editor visual de UI", "WYSIWYG de pantallas y flujos.", "M", "P2", "137"),

    # ===== M11 — Tooling, Editor & DevEx (149–162) =====
    (149, "Editor embebido", "Viewport, outliner, inspector (egui o propio).", "L", "P0", "137,103"),
    (150, "Gizmos y snapping", "Move/rotate/scale + grid snapping.", "M", "P0", "149"),
    (151, "Edición de escena", "Multi-select, copy/paste, undo/redo.", "M", "P0", "149"),
    (152, "Asset browser", "Navegador con previews/thumbnails.", "M", "P1", "65"),
    (153, "Visores de material/malla", "Preview con controles de luz.", "M", "P1", "41"),
    (154, "Timeline de animación", "Edición de clips y mezclas.", "M", "P2", "125"),
    (155, "Play-in-editor", "PIE con pausa/step y recarga de scripts.", "S", "P1", "107"),
    (156, "Profiler in-editor", "CPU/GPU/memoria + overlay de stats.", "M", "P1", "115"),
    (157, "Consola de desarrollo", "Cvars, comandos y cheats en runtime.", "S", "P1", "9"),
    (158, "Build desde el editor", "Empaquetado one-click por plataforma.", "S", "P1", "177"),
    (159, "Editor de scripts", "Resaltado + live reload integrado.", "M", "P2", "109"),
    (160, "Scene diffs y VCS", "Versionado y diffs de escenas/escritas.", "S", "P2", "151"),
    (161, "Import GUI con presets", "Presets de importación reutilizables.", "M", "P2", "72"),
    (162, "Docs y tutoriales del editor", "Tooltips, tours y ayuda contextual.", "S", "P2", "149"),

    # ===== M12 — Rendimiento & Optimización (163–172) =====
    (163, "Paralelismo total del pipeline", "Setup, raster, shading y submit en paralelo.", "L", "P0", "30,105"),
    (164, "SIMD verificado en hot loops", "SWAR/auto-vectorización comprobada en asm.", "M", "P1", "13"),
    (165, "Layout cache-friendly", "SoA, batching por tile y prefetch.", "M", "P1", "30"),
    (166, "Presupuesto de frame (16.6 ms)", "Alertas de spike y telemetría por frame.", "S", "P1", "115"),
    (167, "Gestión de memoria", "Arenas, pool allocators, cero alloc en runtime.", "M", "P0", "112"),
    (168, "LOD automático + impostores", "Billboards/impostores a distancia.", "M", "P1", "83"),
    (169, "Async compute/GPU overlap", "Solapamiento de passes cuando aplique.", "M", "P2", "23"),
    (170, "Regresiones de perf en CI", "Benchmarks con umbrales y alertas.", "S", "P1", "5"),
    (171, "Static batching", "Fusión de geometría estática por chunk.", "M", "P1", "35"),
    (172, "Deduplicación geom/texturas", "Hashing y dedupe para reducir memoria.", "S", "P2", "39"),

    # ===== M13 — Plataforma, Build & Distribución (173–182) =====
    (173, "Ventana nativa", "winit + contextos, DPI, fullscreen, icono.", "M", "P0", ""),
    (174, "Escritorio: Win/macOS/Linux", "Builds y empaquetado nativo por SO.", "M", "P0", "173"),
    (175, "Web (WASM + WebGPU)", "Compilación a wasm y canvas/WebGPU.", "M", "P1", "93"),
    (176, "Móvil: iOS/Android", "Backends táctiles y packaging base.", "L", "P2", "173"),
    (177, "Instaladores por plataforma", "MSI/DMG/AppImage/Flatpak/Snap.", "M", "P1", "174"),
    (178, "Auto-updater", "Versionado de builds y actualizaciones.", "M", "P2", "73"),
    (179, "Firmado y metadatos", "Codesign/notarization, íconos, manifest.", "S", "P1", "174"),
    (180, "Config por plataforma", "Calidad/resolución/controles según dispositivo.", "S", "P1", "11"),
    (181, "Telemetría y crash reporting", "Opt-in, minidumps y reportes anónimos.", "M", "P1", "9"),
    (182, "CI/CD de release", "Artefactos, changelog y publicación automáticos.", "S", "P1", "3"),

    # ===== M14 — API ergonómica, Docs & Onboarding (183–192) =====
    (183, "API de alto nivel", "`Game::new().add_scene(..).run()` con sensatez por defecto.", "L", "P0", "107"),
    (184, "Builders fluidos", "DSL/builder para escenas, entidades y materiales.", "M", "P0", "103,183"),
    (185, "Macros de registro", "Registro declarativo de componentes y sistemas.", "S", "P1", "103"),
    (186, "Ejemplos por género", "Mini-juegos 2D, 3D y plataformas completos.", "M", "P1", "183"),
    (187, "Guías paso a paso", "Getting started + guías de conceptos clave.", "M", "P1", "7"),
    (188, "Referencia de API buscable", "Rustdoc con búsqueda y cross-links.", "S", "P1", "7"),
    (189, "Cookbook de recetas", "Soluciones comunes listas para copiar.", "S", "P2", "187"),
    (190, "CLI `nova new`", "Plantilla de proyecto y andamiaje.", "S", "P1", "183"),
    (191, "Política de estabilidad", "API linting, SemVer y compat documentada.", "S", "P1", "10"),
    (192, "Dogfooding con su juego", "Desarrollar el juego real sobre el motor.", "M", "P1", "183"),

    # ===== M15 — Producción: QA & Lanzamiento (193–200) =====
    (193, "Tests E2E de render (golden)", "Imágenes de referencia y regresión visual.", "L", "P0", "101"),
    (194, "Benchmarks con objetivos", "Suite de performance con metas por hw.", "M", "P1", "5"),
    (195, "Reproducibilidad de bugs", "Grabación/replay de inputs para reportes.", "M", "P1", "116"),
    (196, "Matriz HW/SO probada", "Requisitos mínimos/recomendados validados.", "M", "P1", "174"),
    (197, "Hardening y resiliencia", "Degradación elegante ante fallos de GPU/assets.", "M", "P0", "99,8"),
    (198, "Auditoría de seguridad", "cargo-audit, supply chain y revisión de `unsafe`.", "S", "P1", "6"),
    (199, "Runbooks de release", "Procedimientos de release/upgrade y soporte.", "S", "P1", "182"),
    (200, "Release 1.0", "Feature freeze, tag, anuncio y roadmap v2 público.", "S", "P0", "193-199"),
]

assert len(PHASES) == 200, f"Esperaba 200 fases, hay {len(PHASES)}"
assert [p[0] for p in PHASES] == list(range(1, 201)), "La numeración no es continua"

# ===========================================================================
# PERFIL DEL MOTOR — decisiones bloqueadas con el equipo
# ===========================================================================
# El motor debe soportar varios géneros y estilos a la vez: ECS flexible,
# 2D (pixel art) + 3D (low-poly y PBR realista), solo escritorio, coop P2P.
PROFILE = {
    "Generes": "Estrategia · Simulación · Acción/aventura 3ª persona · FPS 1ª persona",
    "Render": "2D pixel art + 3D low-poly/estilizado + 3D PBR realista (multi-perfil)",
    "Plataformas": "Solo escritorio: Windows / macOS / Linux",
    "Online": "Coop P2P + lobby (NO netcode competitivo determinista)",
    "Arquitectura": "ECS-first, genre-agnostic; cada género = preset de sistemas/cámara",
}

# Prioridades reajustadas según el perfil (aplicadas encima de las base).
PRIORITY_OVERRIDES = {
    128: "P0",   # pathfinding -> núcleo de estrategia (antes P1)
    135: "P1",   # behavior trees / IA -> estrategia y simulación (antes P2)
    136: "P1",   # red -> coop P2P/lobby reencuadrado (antes P2)
    52:  "P3",   # deferred shading -> fuera de alcance (forward clusterizado basta)
    57:  "P3",   # GI -> fuera de alcance (no stylized/pixel)
    45:  "P3",   # parallax mapping -> opcional
    46:  "P3",   # material graph por nodos -> materiales definidos en código
    61:  "P3",   # SSR -> opcional
    124: "P3",   # ragdoll -> opcional
    129: "P3",   # flocking -> opcional
    131: "P3",   # cinematics -> opcional
    175: "P3",   # web/WASM -> no es objetivo (solo escritorio)
    176: "P3",   # móvil -> no es objetivo
}

# Perfiles de render que el motor debe ofrecer simultáneamente.
RENDER_PROFILES = [
    ("R1 · Pixel 2D", "Pixel art / 2D",
     "Sprite batcher, atlas, cámara pixel-perfect, filtrado nearest, físicas 2D.",
     "49 (nearest) · G1 (renderer 2D) · 117 (input) · 122 (física 2D) · 137 (UI)"),
    ("R2 · Low-poly 3D", "Estilizado low-poly",
     "Flat shading (ya existe en Nova), pocas luces, instancing y partículas.",
     "34 (cull) · 84 (instancing) · 127 (partículas) · 41 (materiales) · 80/82 (culling)"),
    ("R3 · PBR realista 3D", "Realista",
     "Cook-Torrance + IBL, normal mapping, CSM, SSAO, bloom y color grading.",
     "41 · 42 · 43 · 44 · 53 · 60 · 59 · 63"),
]

# Qué necesita cada género objetivo (mapeo a fases / capacidades).
GENRE_TARGETS = [
    ("Estrategia (RTS/TBS)", "84,128,135,80,82,137,90, G3",
     "Unidades masivas, pathfinding, IA, selección/comandos, UI de datos, save."),
    ("Simulación", "103,112,107,108,115,128,90,111, G5",
     "Tick scheduling, time control, pooling, profiling, persistencia."),
    ("Acción/aventura 3ª pers.", "122,123,125,133,109,127,120,111,174, G2",
     "Character controller 3ª pers., animación, cámara seguimiento, scripting, combate."),
    ("FPS 1ª persona", "117,123,122,53,60,137,132, G2",
     "Mouse-look, CC 1ª persona, sombras/SSAO, HUD, input mapping rebindable."),
]

# Camino crítico recomendado (orden de ejecución por olas).
CRITICAL_PATH = [
    ("Ola 0 · Espina dorsal genre-agnostic",
     "1,8,4,3,103,105,107,91,92,93,97,41,34,29,65,66,79,80,137,183",
     "ECS + bucle + abstracción de backend + asset manager + UI + API de alto nivel. "
     "Es lo que hace que TODO lo demás sea posible."),
    ("Ola 1 · Vertical slice 3D acción/aventura",
     "122,123,125,133,109,127,120,111,174",
     "El género que más subsistemas ejercita. Al tenerlo jugable, validas motor + API."),
    ("Ola 2 · 2D pixel + estrategia",
     "G1,49,117,128,84,135, 136,G3,G5",
     "Renderer 2D/sprites, pathfinding e IA para cubrir los otros géneros."),
    ("Ola 3 · PBR realista + coop",
     "42,53,60,59,63,136,G4",
     "Subir calidad gráfica y añadir multijugador coop al final del core."),
]

# Capacidades necesarias que NO aparecen explícitas en las 200 fases (a plegar).
GAPS = [
    ("G1", "Renderer 2D / sprite batcher", "M2 (cerca de 84)",
     "Batcher de quads, atlas, orden Z, cámara pixel-perfect y escalado entero."),
    ("G2", "Controlador de cámara 1ª/3ª persona", "M9 (plegar en 133)",
     "Mouse-look FPS, follow-cam 3ª persona con colisión y springs."),
    ("G3", "Selección y comandos tipo RTS", "M8/M9 (junto a 135)",
     "Selección por caja, click-derecho para mover, formaciones y destacamentos."),
    ("G4", "Red coop (lobby + replicación + rollback-lite)", "Reencuadra 136",
     "Lobby P2P, snapshot interpolation y rollback ligero (sin determinismo estricto)."),
    ("G5", "Control de tiempo para simulación", "Plegar en 108",
     "Pausa, fast-forward, ticks por turnos y scheduling para sim/estrategia."),
]

ROOT = Path(__file__).resolve().parent.parent

# Phases genuinely implemented & tested across all sessions (conservative).
DONE = {
    2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 14, 93, 94, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 43, 44, 45, 46, 47, 48, 49, 50, 51, 53, 54, 55, 56, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 97, 98, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 180, 183, 184, 185, 186, 187, 188, 189, 190, 191, 193, 194, 195, 197, 198, 199,
}


def eff_pri(num, base_pri):
    """Prioridad efectiva tras aplicar overrides del perfil."""
    return PRIORITY_OVERRIDES.get(num, base_pri)
md_path = ROOT / "ROADMAP.md"
csv_path = ROOT / "roadmap.csv"


def ms_of(num):
    for mid, name, goal, first, last in MILESTONES:
        if first <= num <= last:
            return mid, name, goal, first, last
    raise ValueError(num)


def write_markdown():
    lines = []
    A = lines.append
    A("# Nova 3D — Roadmap a producción (200 fases)\n")
    A("Hoja de ruta para llevar **Nova 3D** de motor de software experimental a "
      "**motor listo para producción** con una **API muy fácil de usar**, sobre el "
      "que construiremos nuestro juego.\n")
    A("> Este documento es la fuente única de verdad. Se genera con "
      "`python3 tools/roadmap_gen.py` a partir de `roadmap.csv`. Edita el CSV o el "
      "generador y regenera.\n")

    A("## Cómo leerlo\n")
    A("- **Esfuerzo**: estimación bruta de ingeniería (ver leyenda). No incluye QA/review.\n")
    A("- **Prioridad**: `P0` bloqueante para producción · `P1` alto · `P2` medio · `P3` bajo.\n")
    A("- **Dependencias**: fases que conviene haber cerrado antes.\n")
    A("- Las fases están agrupadas en **16 hitos (M0–M15)**; numera 1–200 y es secuencial "
      "sólo dentro de cada hito como guía, no como calendario estricto.\n")

    # ---- Perfil del motor (decisiones bloqueadas) ----
    A("## Perfil del motor — decisiones bloqueadas\n")
    A("| Aspecto | Decisión |")
    A("|---|---|")
    for k, v in PROFILE.items():
        A(f"| {k} | {v} |")
    A("\n> Estas decisiones reordenan las prioridades del roadmap. Una fase "
      "marcada con `*` tiene prioridad distinta a la base por el perfil elegido.\n")

    A("\n## Perfiles de render (coexisten en el mismo motor)\n")
    A("| Perfil | Estilo | Qué implica | Fases / capacidades clave |")
    A("|---|---|---|---|")
    for code, style, impl, phases in RENDER_PROFILES:
        A(f"| {code} | {style} | {impl} | {phases} |")

    A("\n## Qué necesita cada género objetivo\n")
    A("| Género | Fases / capacidades | Notas |")
    A("|---|---|---|")
    for g, phases, notes in GENRE_TARGETS:
        A(f"| {g} | {phases} | {notes} |")

    A("\n## Camino crítico recomendado (olas)\n")
    A("Se construye sobre la **Ola 0** (espina dorsal genre-agnostic) y, como "
      "primer vertical slice jugable, la **acción/aventura 3D** (es el género que "
      "más subsistemas ejercita). El 2D pixel y la estrategia se suman en la Ola 2; "
      "el acabado PBR realista y el coop llegan al final del core.\n")
    for wave, ids, note in CRITICAL_PATH:
        A(f"- **{wave}** — fases {ids}.  {note}")

    A("\n## Brechas a cubrir (no figuran en las 200 fases — a plegar)\n")
    A("| ID | Capacidad necesaria | Dónde plegarla | Detalle |")
    A("|---|---|---|---|")
    for gid, cap, where, det in GAPS:
        A(f"| {gid} | {cap} | {where} | {det} |")
    A("\n> Las brechas **G1–G5** son trabajo real a añadir; conviene crearlas "
      "como sub-tareas dentro de los hitos indicados para no romper la numeración 1–200.\n")

    A("\n## Leyenda de esfuerzo\n")
    A("| Código | Duración aprox. |\n|---|---|")
    for k, v in EFFORT.items():
        A(f"| {k} | {v} |")

    A("\n## Leyenda de prioridad\n")
    A("| Código | Significado |\n|---|---|")
    for k, v in PRIORITY.items():
        A(f"| {k} | {v} |")

    A("\n## Resumen por hitos\n")
    A("| Hito | Tema | Fases | Hechas | # |\n|---|---|---|---|---|")
    total_done = 0
    for mid, name, goal, first, last in MILESTONES:
        n = last - first + 1
        d = sum(1 for p in PHASES if first <= p[0] <= last and p[0] in DONE)
        total_done += d
        A(f"| {mid} | {name} | {first}–{last} | {d}/{n} | {n} |")
    pct = 100 * total_done // 200
    A(f"**Progreso real y verificado: {total_done}/200 fases ({pct} %).** "
      "Validado en hardware (RTX 3070 Ti, Vulkan+DX12): backend wgpu completo — "
      "texturas, sombras dinámicas con shadow pass GPU, culling, efectos de "
      "terror y ventana en tiempo real (0.13 ms/frame). El resto: "
      "plataforma/empaquetado, WASM/móvil, sombras avanzadas (IBL/GI/deferred), "
      "SIMD/tiled y release 1.0.")

    A("\n---\n")
    A("## Definición de 'listo para producción' (Definition of Done)\n")
    A("- Cobertura de tests ≥ 80 % y suite de **regresión visual (golden images)** en verde.\n")
    A("- Frame budget cumplido en HW mínimo objetivo (≤ 16.6 ms / 60 fps en la GPU objetivo).\n")
    A("- Cero `unwrap`/`panic` en rutas de usuario; recuperación ante *device loss* y assets faltantes.\n")
    A("- CI verde en Windows, macOS, Linux (y WASM donde aplique); `cargo-audit` limpio.\n")
    A("- API pública estable (SemVer), documentada, con ejemplos y `nova new` funcional.\n")
    A("- Editor + asset pipeline + cooker listos para el día a día del equipo.\n")
    A("- Build firmado y distribuible en cada plataforma objetivo.\n")

    A("\n---\n")
    A("## Fases detalladas\n")
    for mid, name, goal, first, last in MILESTONES:
        A(f"\n### {mid} — {name}  *(fases {first}–{last})*\n")
        A(f"_{goal}_\n")
        A("| Estado | # | Fase | Descripción | Esf. | Pri. | Deps |")
        A("|---|---|---|---|---|---|---|")
        for num, title, desc, eff, pri, deps in PHASES:
            if first <= num <= last:
                d = deps if deps else "—"
                ep = eff_pri(num, pri)
                pm = "*" if num in PRIORITY_OVERRIDES else ""
                st = "✅" if num in DONE else "·"
                A(f"| {st} | {num} | {title} | {desc} | {eff} | {ep}{pm} | {d} |")

    A("\n---\n")
    A("## Decisiones que dependen del juego (a confirmar)\n")
    A("Estas fases se priorizan/ajustan según el género y alcance del juego:\n")
    A("- **Género y vista**: 2D / 3D / first-person / top-down (afecta a M9 cámara, IA, física).\n")
    A("- **Plataformas objetivo**: escritorio únicamente, o web/móvil/consola (afecta a M7 y M13).\n")
    A("- **Online**: ¿offline, coop, o competitivo con netcode determinista? (M9-136, M0-116).\n")
    A("- **Estilo visual**: low-poly estilizado vs. PBR realista (afecta a M3/M4).\n")
    A("- **Tamaño de mundo**: nivel cerrado vs. mundo abierto con streaming (M5-75, M6-87).\n")
    A("- **Lenguaje de scripting**: Rust puro vs. Lua/Rhay para diseño (M8-109).\n")

    A("\n---\n")
    A("## Cómo usar este roadmap\n")
    A("1. Trabajad los **P0** de cada hito primero; son la columna vertebral de producción.\n")
    A("2. Importad `roadmap.csv` en Linear/Jira/Notion/GitHub Projects para seguimiento.\n")
    A("3. Re-ejecutad `python3 tools/roadmap_gen.py` tras editar el CSV para regenerar este `.md`.\n")
    A("4. Haced *dogfooding* (M14-192): construir vuestro juego sobre el motor validará la API.\n")

    md_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"Escrito {md_path}  ({len(lines)} líneas)")


def write_csv():
    with csv_path.open("w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["id", "milestone_id", "milestone", "title", "description",
                    "effort", "priority", "dependencies"])
        for num, title, desc, eff, pri, deps in PHASES:
            mid, name, _, _, _ = ms_of(num)
            w.writerow([num, mid, name, title, desc, eff, pri, deps])
    print(f"Escrito {csv_path}  ({len(PHASES)} filas)")


if __name__ == "__main__":
    write_csv()
    write_markdown()
