# Nova 3D — mipmaps opcionales

> Informe histórico de la etapa GPU. La selección automática en CPU se añadió después: véase `INFORME-MIPMAPS-CPU-GPU.md` para el estado actual.

Esta etapa parte de `Nova3D-recursos-ventana.zip`, conserva sus correcciones y mantiene el juego en pausa. No se añadieron dependencias ni cambiaron `Cargo.toml` o `Cargo.lock`.

## Qué cambia

- `Texture::generate_mipmaps()` ya maneja correctamente dimensiones de una sola fila o columna y tamaños impares. Antes se reprodujeron tres fallos: `1×8` producía anchos cero, `3×3` ignoraba el borde, y ciertas imágenes vacías generaban niveles inválidos.
- El filtro CPU usa un promedio de caja ponderado por área, incluyendo los bordes impares; dimensiones pares tienen una ruta de promedio 2×2. Una textura con ancho o alto cero no produce niveles. Esto **no** convierte a las texturas vacías en válidas para cargar en GPU o muestrear: esos casos siguen sin validación general.
- El backend GPU puede generar y subir la cadena completa de mipmaps al cargar una textura. Está **desactivado por defecto**, así que el comportamiento y coste habitual se mantienen. Al activarlo, bilinear utiliza interpolación entre niveles (trilineal); nearest elige el nivel más cercano y conserva nearest dentro de él. El fallback sin textura sigue siendo blanco.
- Las versiones compartidas se suben una vez por backend y se reutilizan, incluso con filtros distintos. Si se editan píxeles, la nueva versión regenera sus mipmaps. Cambiar el ajuste descarta la caché y provoca nuevas subidas al siguiente render; usarlo entre frames, no concurrentemente con el render. `clear_texture_cache()` mantiene el ajuste. No hay selección de mipmaps por material.

## Uso

```rust
use nova3d::gpu_backend::GpuBackend;
let gpu = GpuBackend::new(800, 600)?;
gpu.set_mipmaps_enabled(true); // opcional; por defecto false
// renderizar normalmente
# Ok::<(), String>(())
```

Ejemplo de ventana experimental, usando mipmaps:

```sh
cargo run --locked --features gpu --example gpu_window -- --mipmaps
```

El ejemplo también acepta `--frames=10`. El rasterizador CPU no selecciona automáticamente mipmaps: sigue muestreando el nivel base. `generate_mipmaps()` se ofrece para uso manual en CPU.

## Qué se midió

En un render offscreen de un tablero de 128×128 reducido a un cubo pequeño, la desviación absoluta media del canal rojo respecto del gris 128 en una zona central de 10×10 fue **30,94 sin mipmaps y 0,00 con mipmaps**. Es una prueba sintética de minificación concreta, no una medida universal de calidad; en otras texturas los mipmaps pueden verse demasiado suaves.

Además, en Linux con Rust 1.100.1 y Vulkan **software** llvmpipe (adaptador CPU), compilación `dev` sin símbolos, se midió una escena offscreen 64×64 con 16 cubos y texturas 512×512. Hay tres procesos independientes por caso; cada proceso mide el primer frame y 25 frames posteriores. Tabla: mediana entre las tres ejecuciones. El primer frame incluye la creación/subida de recursos, el render y el readback; RSS es el pico del proceso completo, no VRAM.

| Escena | Mipmaps | Primer frame | Mediana de frames posteriores | Pico RSS |
|---|---|---:|---:|---:|
| 16 clones, una textura compartida | No | 8,531 ms | 0,643 ms | 98.736 KiB |
| 16 clones, una textura compartida | Sí | 26,170 ms | 0,665 ms | 99.288 KiB |
| 16 texturas diferentes | No | 27,654 ms | 0,913 ms | 146.424 KiB |
| 16 texturas diferentes | Sí | 313,904 ms | 0,950 ms | 157.740 KiB |

El coste de la primera carga puede ser significativo: la cadena se genera **sincrónicamente en CPU**. Estos números no son de una GPU física, no son de una compilación release, ni predicen FPS del juego. Para una imagen cuadrada potencia de dos, la cadena completa tiene aproximadamente un 33 % más de texels que el nivel base; en texturas estrechas la proporción puede acercarse al 100 %. Eso no equivale necesariamente al uso de memoria real del driver. Los temporales de generación también consumen memoria.

Logs: `benchmarks/mipmaps-llvmpipe.log` y `benchmarks/mipmaps-regresion.log`. Para repetir:

```sh
NOVA_BENCH_CASE=distinct NOVA_BENCH_MIPS=1 cargo test --locked --features gpu --test gpu_resource_bench -- --ignored --nocapture --test-threads=1
cargo test --locked --features gpu --test gpu_mipmap_regression -- --ignored --nocapture --test-threads=1
```

## Pruebas y límites

- `cargo test --locked -j1`: **287 aprobadas**, 3 ignoradas, incluidos doctests.
- `cargo test --locked --features gpu -j1`: **292 aprobadas**, 13 ignoradas. De las ignoradas, se ejecutaron aparte las **7/7** pruebas de texturas GPU anteriores y las **2/2** nuevas de mipmaps con llvmpipe. El benchmark y 3 pruebas pesadas permanecen ignorados en la suite general.
- Las pruebas comprueban dimensiones 1×N y N×1, bordes impares, colores, 289 tamaños pequeños, caché, modo activado/desactivado, mutación y reutilización entre filtros. Una prueba GPU verifica una mejora concreta de minificación.
- En Xvfb/X11 y llvmpipe se presentaron 10 frames del ejemplo de ventana con mipmaps. No hubo escritorio ni GPU físicos.
- Comprobación cruzada desde Linux: `cargo check` del ejemplo para `x86_64-pc-windows-gnu` y de la biblioteca para `aarch64-apple-darwin` pasaron, sin enlazar ni ejecutar en esos sistemas. La ventana macOS no se pudo comprobar en cruzado en la etapa anterior por falta del SDK Apple. Metal, DX12, Wayland, hardware real y CI de GitHub siguen sin probarse; la dependencia `block 0.1.6` emite advertencia de incompatibilidad futura para Rust.
- El filtrado promedia bytes RGBA como lineales y canales independientes: **no** hace conversión sRGB, alpha premultiplicado, preservación de cobertura alpha ni normal-map filtering. Sin anisotropía ni streaming de mipmaps. No está validado para producción.

Próximos pasos recomendados: medir en hardware real y release, mover o preparar la generación fuera del primer frame cuando sea necesario, y diseñar gestión de color/alpha antes de ofrecer resultados físicamente coherentes.
