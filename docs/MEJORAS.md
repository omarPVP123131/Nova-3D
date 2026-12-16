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

## 3. ◐ `gpu_backend.rs` extraído ÍNTEGRO a `nova3d-gpu` (etapa 5) —
la división interna sigue pendiente. Lo intenté con un parser por
balance de llaves consciente de strings/raw-strings: los WGSL inline
(`r#"…"#` multilínea con llaves dentro) y los format! con llaves
desalinearon el corte 4 veces — lección registrada: para dividirlo
conviene extraer los tres consts WGSL a archivos .wgsl reales primero
(el test wgsl_tests y el example wgsl_check ya los leen como texto).
El crate gpu ahora aísla wgpu/ash/pollster (fuera del default-members:
builds y tests diarios no los tocan), y el facade quedó sin el
archivo-dios (`pub use nova3d_gpu as gpu_backend` preserva el espacio
de nombres; 5 tests de integración y gpu_demo sin cambios).

## 4. ✅ Raíz documental caótica
46 archivos `INFORME-*.md` (sombras, niebla, mipmaps, subpíxel,
cobertura…) sueltos en la raíz sin índice ni jerarquía → archivados en
`docs/informes/` con `docs/INDEX.md` como mapa. Referencias del README
corregidas.

## 5. ✅ Perfil ultra opt-in `[profile.release-max]` añadido (LTO fat +
codegen-units 1 + abort) y comentario corregido: el `release` diario se
queda sin LTO para compilar rápido; los binarios finales del motor usan
`cargo build --profile release-max`. Antes:
Dice «los perfiles de compilación viven en la RAÍZ del workspace (fat
LTO + codegen-units 1 + abort)» pero la raíz **no tiene ninguna sección
[profile]** (grep verificado). La demo define los suyos (opt-level 1,
codegen-units 32, LTO off). **Acción**: restaurar los perfiles de
ultrarendimiento en la raíz o corregir el comentario — hoy el binario
que compila el motor solo NO recibe el LTO que la documentación promete.

## 6. ✅ LICENSE faltante
`Cargo.toml` declaraba `license = "MIT"` sin archivo LICENSE → añadido.

## 7. ✅ MSRV fijada: `rust-version = "1.88"` en los 3 crates, justificada
por `slice::as_chunks` (mesh.rs:44, texture.rs:147).

## 8. ✅ Blindado con `#![deny(unsafe_code)]` en los 3 crates (no
`forbid`: bytemuck::derive genera `unsafe impl Pod` dentro del crate en
4 structs de vértices/uniforms de gpu_backend — cada uno lleva
`#[allow(unsafe_code)]` explícito y comentado, auditable). Cero unsafe
escrito a mano sigue siendo verdad.

## 9. ☐ `MAX_LIGHTS = 8` hardcodeado (gpu_backend.rs:96)
Descubierto por la demo: obligó a diseñar crossfade de luces (máx 6
activas). **Acción**: buffer uniforme dinámico o constante configurable
+ test de límite; documentarlo en `GPU_TESTING.md`.

## 10. ☐ Errores manuales en `errors.rs`
`NovaError` implementa Display + std::error::Error a mano y usa `String`
en variantes. Funcional; si crece, `thiserror` y `PathBuf` en
`AssetNotFound` reducen boilerplate y allocationes.

## 11. ✅ CI completado (corrección honesta: clippy YA existía como
compuerta; lo que faltaba era el combo). Añadido `cargo check --locked
--features gpu,audio` al job de GPU (en este sandbox de 2 GB el metadato
de `ash` OOMea; en runners normales pasa).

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

## 14. ✅ Motor = librería pura; la capa de juego es `nova3d-demo` (etapa 6, 2026-12-16)
El workspace queda en 9 crates: 8 de motor + `nova3d-demo` (fuera de
`default-members`, `publish = false`). `cargo build/test --release`
desde la raíz compila SOLO el motor — cero demo, cero ash. El binario
offline del showcase vive ahora como `nova-demo` en el crate demo; la
raíz no declara `[[bin]]`. `gizmo` volvió al facade (solo usa
math+render: es utilidad de depuración del motor, no de juego).
Inventario de tests preservado al exacto: 255 motor + 107 demo = 362;
hashes de píxeles idénticos (`3e0c517efb50aa42`, `17beced5aa0ac874`,
`6d3a5a40e4dec745`). El smoke del CI corre el bin de la demo
(`-p nova3d-demo --bin nova-demo`).

## Directiva de flujo (2026-11-29)
Todo se trabaja y comitea **directamente en `main`** (sin ramas): main
siempre lo más actualizado. El push a GitHub sigue siendo del
propietario.

