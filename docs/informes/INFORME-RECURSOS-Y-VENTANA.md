# Nova 3D: recursos de textura y ventana GPU

> Informe de la etapa anterior. La etapa de mipmaps amplió posteriormente el benchmark y el ejemplo de ventana; consulta `INFORME-MIPMAPS.md` para el estado más reciente.

Incluye la base ligera y las correcciones ECS/Arena y GPU anteriores. El juego de zombis no se modificó. Esta etapa introduce un cambio de API de texturas; no es compatible a nivel de código fuente con el acceso directo anterior.

## Recursos compartidos y versionados

`Texture` guarda los píxeles RGBA en memoria compartida con `Arc`; los clones comparten el mismo contenido y su token de versión. `pixels_mut()` aplica copy-on-write: si los datos están compartidos, copia solo cuando se solicita una edición; el clon editado obtiene un nuevo token y los demás siguen intactos. Si el acceso mutable no cambia ningún píxel, igualmente genera una versión nueva. Los tokens son únicos durante el proceso, no deben serializarse ni interpretarse como un identificador estable de asset.

La caché GPU usa ese token y el filtro, sin escanear ni duplicar los píxeles cada frame. Comparte la misma vista de textura entre filtros distintos y crea un bind group por combinación de versión/filtro. Recursos no usados por la escena actual se descartan al renderizar el siguiente frame. Este barrido aún recorre todos los objetos y crea conjuntos temporales cada frame. Volver a una escena o versión que ya se haya descartado implica una nueva subida. Las texturas independientemente construidas con píxeles iguales son recursos diferentes; para compartir hay que clonarlas. El backend puede agrupar draw calls contiguos que usen la misma versión y filtro. El fallback sin textura es distinto de una textura blanca explícita.

Observabilidad: `texture_upload_count()` cuenta las subidas desde que se creó el backend, `texture_resource_count()` cuenta vistas cacheadas y `texture_cache_count()` cuenta bind groups, no objetos ni bytes de VRAM. `clear_texture_cache()` fuerza la recarga cuando se utilice de nuevo una textura.

**Alcance:** no es todavía un registro de assets con handles persistentes ni una tabla de referencias entre escenas. Al editar un clon, los demás NO se actualizan solos: hay que reemplazar explícitamente los materiales que deban usar la nueva versión. Las geometrías de `set_static_scene` siguen congeladas; reordenar, retirar o cambiar atributos de objetos estáticos exige reconstruir/desactivar ese lote, aunque los cambios de píxeles de textura sí se detectan.

## Migración necesaria

```rust
// Antes: textura.width / textura.height / textura.data
// Ahora:
let ancho = textura.width();
let alto = textura.height();
let datos = textura.pixels(); // &[ [u8; 4] ]

// Antes: textura.data[0] = [255, 0, 0, 255];
textura.pixels_mut()[0] = [255, 0, 0, 255];

// Para compartir sin copiar píxeles:
let material_a = nova3d::Material::textured(textura.clone());
let material_b = nova3d::Material::textured(textura.clone());
```

Dimensiones y datos son privados para impedir que un cambio eluda la revisión. Para cambiar dimensiones se construye una `Texture::new(...)` nueva. La estructura ya no admite literales públicos; usa sus constructores. La API anterior del mundo ECS también cambió en una etapa previa: ver `INFORME-CORRECCION-CORE.md`.

## Medición antes/después

Linux x86-64; Rust 1.100.1; wgpu 22, Vulkan **software** llvmpipe LLVM 19.1.7 (adaptador `Cpu`). Compilación `dev` sin símbolos de depuración; no es benchmark release. Escena offscreen 64×64, 16 cubos, texturas RGBA de 512×512. Se midieron por caso 3 ejecuciones de proceso separadas; cada una calculó la mediana de 25 frames calientes con readback síncrono. Tabla: mediana de esas tres medianas y mediana del máximo RSS por proceso (`/usr/bin/time`). Los logs de las tres ejecuciones están en `benchmarks/`.

| Caso | Mediana frame antes | Después | Pico RSS antes | Después |
|---|---:|---:|---:|---:|
| 16 clones del mismo contenido | 1,676 ms | 0,695 ms | 116.248 KiB | 98.764 KiB |
| 16 texturas diferentes | 2,888 ms | 1,000 ms | 163.196 KiB | 146.884 KiB |

El RSS incluye proceso completo, librerías, llvmpipe, memoria GPU emulada y escena; no es memoria exclusiva de texturas ni VRAM. Las mediciones corresponden a una escena pequeña, en software y configuración de desarrollo; no predicen FPS del juego o de una GPU física. No se midió consumo de un ejecutable final. La primera columna usa la etapa anterior con el mismo archivo de benchmark; se forzó la recompilación de `nova3d` entre versiones para evitar mezclar artefactos.

Para repetir el benchmark con adaptador disponible:

```sh
NOVA_BENCH_CASE=cloned cargo test --locked --features gpu --test gpu_resource_bench -- --ignored --nocapture --test-threads=1
NOVA_BENCH_CASE=distinct cargo test --locked --features gpu --test gpu_resource_bench -- --ignored --nocapture --test-threads=1
```

Para repetir esta comparación histórica, usa la versión de `tests/gpu_resource_bench.rs` incluida en `Nova3D-recursos-ventana.zip` (la versión actual se amplió para mipmaps), cópiala en la etapa anterior y usa directorios `CARGO_TARGET_DIR` separados; para RSS en Linux, mide el ejecutable de prueba directamente con `/usr/bin/time -v`.

## Ventana GPU experimental

Nuevo `examples/gpu_window.rs`: usa `minifb` (ya era dependencia de desarrollo) para ventana/eventos y wgpu para presentar directamente a la superficie, sin leer el frame a CPU. Maneja cierre/Escape, redimensionado, pérdida de superficie, timeout y falta de memoria. Se usa un bloque `unsafe` documentado para crear la superficie a partir de handles nativos: la ventana permanece viva y en el mismo hilo hasta después de destruir la superficie. Es un ejemplo experimental, no una integración de ventanas certificada.

```sh
cargo run --locked --features gpu --example gpu_window
# Para una prueba de duración limitada:
cargo run --locked --features gpu --example gpu_window -- --frames=180
```

En esta sesión se presentó la escena en una ventana X11 de Xvfb, con Vulkan software llvmpipe: 180 frames, redimensionado observado de 800×600 a 640×480, 2 subidas, 2 vistas de textura, 3 bind groups y 3 draws al final. `../visualizaciones/historicas/gpu_window_prueba.png` es una captura de esa ventana virtual. No es una ventana de escritorio físico ni demuestra funcionamiento de Vulkan con hardware. No se validaron Wayland, interacción completa, DPI, suspensión ni recuperación real de dispositivo perdido.

## Pruebas

- `cargo test --locked -j1`: 281 aprobadas, 3 ignoradas, incluidos doctests.
- `cargo test --locked --features gpu -j1`: 286 aprobadas, 11 ignoradas, incluidos doctests. Las 11 incluyen 7 pruebas offscreen, el benchmark y 3 pruebas pesadas preexistentes.
- Las 7 pruebas offscreen se ejecutaron por separado y aprobaron en llvmpipe. Cubren imágenes distintas de igual tamaño, reemplazo, edición, orden dinámico, fallback, geometría estática, agrupación, versiones compartidas, filtros distintos, subida única y descarte.
- Pruebas CPU comprueban copy-on-write, conservación de clones, versiones independientes y unicidad entre hilos.
- Desde Linux, `cargo check --locked --features gpu --example gpu_window --target x86_64-pc-windows-gnu` pasó. Es comprobación cruzada sin enlazar ni ejecutar Windows/DX12.
- Desde Linux, `cargo check --locked --features gpu --lib --target aarch64-apple-darwin` pasó; sin embargo el check cruzado del ejemplo de ventana macOS falló porque falta el compilador/SDK Apple necesario para el código Objective-C de minifb. La dependencia `block 0.1.6` también emitió una advertencia de incompatibilidad futura en Rust. No se enlazó ni ejecutó Metal/macOS.
- Se añadió una tarea CI con Vulkan software/Xvfb y se extendió la matriz para compilar el ejemplo de ventana. La configuración CI **no se ha ejecutado** en GitHub.

Repetir las pruebas de render con un adaptador compatible:

```sh
cargo test --locked --features gpu --test gpu_texture_regression -- --ignored --test-threads=1
```

Sin adaptador, se mantienen ignoradas por defecto. En Windows, Linux y macOS se puede ejecutar el ejemplo anterior para una primera prueba local, conservando el nombre y backend reportados y comprobando redimensionado/cierre. Windows y macOS, DX12, Metal y GPU física **no se han ejecutado aquí**; quedan pendientes antes de afirmar soporte validado. `Cargo.toml` y `Cargo.lock` no cambiaron. El MSRV tampoco se ha validado.
