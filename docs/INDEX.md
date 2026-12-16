# Índice de documentación de Nova 3D

## Empieza aquí
- `README.md` — qué es el motor, features, workspace de 9 crates
  (8 de motor + la demo), construcción de motor y demo por separado.
- `docs/ARQUITECTURA.md` — capas, crates y flujo de render.
- `docs/CRATES.md` — estado del workspace y plan de extracción.
- `docs/MEJORAS.md` — áreas de mejora con evidencia y estado.

## Operación
- `docs/RUNBOOK.md` — procedimientos operativos.
- `docs/TESTING.md` · `docs/STABILITY.md` · `docs/GPU_TESTING.md` —
  pruebas, estabilidad y backend GPU (WGSL validado con naga sin GPU).
- `docs/PROTOCOLO-COBERTURA-GPU-FISICA.md` — cobertura con GPU real.
- `.github/workflows/ci.yml` y `deny.toml` — CI y política de deps.
- `tools/check_docs.py` — linter de Markdown (enlaces, cercas, UTF-8).

## Producto y comunidad
- `docs/ROADMAP.md` + `docs/roadmap.csv` · `CHANGELOG.md` ·
  `CONTRIBUTING.md` · `docs/FLUJO-DE-TRABAJO.md` · `docs/GUIDES.md` ·
  `docs/LIBRARY.md` · `docs/COOKBOOK.md` · `docs/CONTROLADOR-PLANO.md` ·
  `docs/DEMO-PS1.md` · `docs/DEMO-TECNICA-MVP.md` · `THIRD-PARTY.md`

## Histórico de ingeniería (`docs/informes/`, 46 archivos)
Informes de etapas de desarrollo, ordenados por tema — registro de
decisiones y mediciones; no reflejan el estado actual sino el camino:

- Sombras: `INFORME-SOMBRAS-*.md`, `INFORME-TEXEL-SOMBRA-Y-BLOQUES.md`,
  `INFORME-CACHE-SOMBRAS.md`, `INFORME-SOMBRAS-POR-LUZ.md`.
- Niebla: `INFORME-NIEBLA-*.md`, `INFORME-SESGO-RECORTE-NIEBLA.md`,
  `INFORME-OPTIMIZACION-NIEBLA-CPU.md`.
- Profundidad y recorte: `INFORME-PROFUNDIDAD-*.md`,
  `INFORME-SESGO-PROFUNDIDAD.md`, `INFORME-RECORTE-SUBPIXEL.md`,
  `INFORME-BORDES-SUBPIXEL.md`, `INFORME-RENDER-SUBPIXEL-EXPERIMENTAL.md`.
- Texturas y mipmaps: `INFORME-MIPMAPS*.md`, `INFORME-TEXTURA-MOVIMIENTO.md`,
  `INFORME-MATERIALES-RETRO.md`, `INFORME-PARIDAD-RETRO.md`.
- Cobertura y validación: `INFORME-COBERTURA-*.md`,
  `INFORME-LOTE-VALIDADO.md`, `INFORME-COPLANAR-3D.md`,
  `INFORME-VISIBILIDAD-TRIANGULOS.md`, `INFORME-VARIANTES-LOD.md`.
- Rendimiento y recursos: `INFORME-FPS-Y-DINAMICA.md`,
  `INFORME-PERFIL-*.md`, `INFORME-ESCALADO-Y-MEMORIA.md`,
  `INFORME-OPTIMIZACION-*.md`, `INFORME-RECURSOS-Y-VENTANA.md`,
  `INFORME-DIAGNOSTICO-*.md`.
- Fundadores y correcciones: el resto.
- Parches de experimentos no adoptados: `docs/informes/experimentos/`.

## Evidencia de rendimiento
- `benchmarks/*.log` — corridas A/B con hashes de píxeles (trackeadas:
  el gitignore las exime expresamente).
