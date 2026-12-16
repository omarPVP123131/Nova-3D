# Áreas de mejora de Nova 3D

Hallazgos verificados sobre el código real (no especulación). Cada punto
trae evidencia y acción. ✅ = resuelto en la rama `crates-workspace`.

## 1. ✅ RESUELTO — GitHub sincronizado (2026-11-29, push `807420a`)
El push reveló que las dos historias NO compartían ancestro: la copia
local era un historial paralelo reconstruido (misma raíz con distinto
hash) y GitHub tenía 45 commits propios (preparación de distribución
pública, demo técnica, auditorías). Integración sin destruir nada:
merge `--allow-unrelated-histories` de la línea GitHub dentro de la
local — gana la local en `src/`/manifests (línea avanzada: crates,
optimización, CI evolucionado), se injerta lo valioso del remoto
(THIRD-PARTY.md, tools/check_docs.py, docs/TESTING.md,
docs/CONTROLADOR-PLANO.md, patrones de seguridad del .gitignore,
política de cambios, requisitos de build), y los módulos viejos
re-añadidos (src/math, src/audio*) se retiran porque viven en crates/.
El pin `6a553d5` de la demo quedó como ancestro directo. Verificado:
362 tests, gpu,audio, type-check de la demo. Empujado como
fast-forward `6a553d5..807420a` (sin force-push).

## 2. ✅ Monolito de 112 módulos → workspace en crates
Un solo crate con 123 archivos/19 mil líneas. Etapa 1 hecha
(`nova3d-math`, `nova3d-audio`; 362 tests verdes; demo type-check verde).
Plan completo en `docs/CRATES.md`.

## 3. ☐ `gpu_backend.rs` es un archivo-dios (3.349 líneas)
El 17 % del motor en un archivo, con todo el pipeline GPU junto.
**Acción**: dividir por fases (device/surface, buffers+bytemuck,
pipelines y shaders, pases y sincronización) ANTES de extraerlo a
`nova3d-gpu` (etapa 5).

## 4. ✅ Raíz documental caótica
46 archivos `INFORME-*.md` (sombras, niebla, mipmaps, subpíxel,
cobertura…) sueltos en la raíz sin índice ni jerarquía → archivados en
`docs/informes/` con `docs/INDEX.md` como mapa. Referencias del README
corregidas.

## 5. ☐ El comentario del Cargo.toml raíz promete perfiles que no existen
Dice «los perfiles de compilación viven en la RAÍZ del workspace (fat
LTO + codegen-units 1 + abort)» pero la raíz **no tiene ninguna sección
[profile]** (grep verificado). La demo define los suyos (opt-level 1,
codegen-units 32, LTO off). **Acción**: restaurar los perfiles de
ultrarendimiento en la raíz o corregir el comentario — hoy el binario
que compila el motor solo NO recibe el LTO que la documentación promete.

## 6. ✅ LICENSE faltante
`Cargo.toml` declaraba `license = "MIT"` sin archivo LICENSE → añadido.

## 7. ☐ Sin MSRV (`rust-version`)
Ningún crate declara versión mínima de Rust. **Acción**: fijar
`rust-version` (probar en CI la más baja soportada) en los 3 crates.

## 8. ☐ Blindar `unsafe`: cero usos reales hoy
El único `unsafe` del motor es un **comentario** en `ecs/world.rs:221`
(«returns independent mutable borrows without unsafe»). Fortaleza
excepcional que conviene clavar: `#![forbid(unsafe_code)]` en los tres
crates (ninguno lo necesita; wgpu/cpal se usan vía API segura).

## 9. ☐ `MAX_LIGHTS = 8` hardcodeado (gpu_backend.rs:96)
Descubierto por la demo: obligó a diseñar crossfade de luces (máx 6
activas). **Acción**: buffer uniforme dinámico o constante configurable
+ test de límite; documentarlo en `GPU_TESTING.md`.

## 10. ☐ Errores manuales en `errors.rs`
`NovaError` implementa Display + std::error::Error a mano y usa `String`
en variantes. Funcional; si crece, `thiserror` y `PathBuf` en
`AssetNotFound` reducen boilerplate y allocationes.

## 11. ☐ CI: ampliar la matriz que ya existe
`.github/workflows/ci.yml` y `deny.toml` existen (validación WGSL con
naga, cargo-deny, proptest). **Añadir**: `cargo check --features
gpu,audio` (en este sandbox de 2 GB el metadato de `ash` OOMea; en
runners normales pasa) y `clippy -- -D warnings` como compuerta.

## 12. ☐ Pin de la demo tras el push
La demo fija `rev = 6a553d5` (= origin/main hoy). Cuando se empuje
`crates-workspace` y se fusione, **actualizar el `rev` de la demo es una
decisión explícita** con su etapa de verificación (batería + capturas de
paridad).

## Salud que NO hay que romper (referencia)

- 362 tests, proptest incluido; 0 fallos tras la reorganización.
- unsafe real: 0. TODO/FIXME/HACK: 1. CI con validación de shaders.
- Paridad CPU/GPU verificada por capturas desde la demo.

## 13. ✅ Vertex stage del renderizador CPU (optimización, 2026-11-29)
Deduplicación por índice en `render_scene_with_snap_impl`: el mismo
vértice compartido ya no se transforma/normaliza/proyecta/sombrea por
cada triángulo que lo toca (4,8× redundancia en una esfera). Bit-exacto
por construcción — hashes de píxeles idénticos en 21 corridas del arnés
canónico. Gouraud −19 %, geometry −7 %, showcase neutro. Más el buffer
de setup pre-dimensionado (sin realojos de MB por frame). Siguiente
frontera medida: la preparación por triángulo en `rasterizer.rs`.

## Directiva de flujo (2026-11-29)
Todo se trabaja y comitea **directamente en `main`** (sin ramas): main
siempre lo más actualizado. El push a GitHub sigue siendo del
propietario.

