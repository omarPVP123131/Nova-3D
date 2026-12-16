# Índice de documentación de Nova 3D

## Empieza aquí
- `README.md` — qué es el motor, features, construcción, ejemplos.
- `docs/ARQUITECTURA.md` — capas, módulos, flujo de render, features.
- `docs/CRATES.md` — workspace actual y plan de extracción por etapas.
- `docs/MEJORAS.md` — áreas de mejora con evidencia y estado.

## Operación
- `RUNBOOK.md` — procedimientos operativos.
- `TESTING.md` · `STABILITY.md` · `GPU_TESTING.md` — pruebas, estabilidad,
  backend GPU (validación WGSL con naga sin GPU física).
- `PROTOCOLO-COBERTURA-GPU-FISICA.md` — cobertura con GPU real.
- `ci.yml` (`.github/workflows/`) y `deny.toml` — CI y política de deps.

## Producto y comunidad
- `ROADMAP.md` + `roadmap.csv` · `CHANGELOG.md` · `CONTRIBUTING.md` ·
  `FLUJO-DE-TRABAJO.md` · `GUIDES.md` · `LIBRARY.md` · `COOKBOOK.md` ·
  `CONTROLADOR-PLANO.md` · `DEMO-PS1.md` · `DEMO-TECNICA-MVP.md`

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
- Fundadores y correcciones: `INFORME-PRIMERA-ETAPA.md`,
  `INFORME-CORRECCION-*.md`, `INFORME-ILUMINACION-SOMBRAS.md`,
  `INFORME-ACCIONES-VISUALES.md`, `INFORME-CAPTURA-COLOR-PROFUNDIDAD.md`,
  `INFORME-MOVIMIENTO-MULTIPLE.md`, `INFORME-MODELO-COBERTURA-AMPLIADA.md`,
  `INFORME-SOMBRAS-COMPLEJAS-SUBPIXEL.md`, `INFORME-SUELO-PULIDO.md`.
