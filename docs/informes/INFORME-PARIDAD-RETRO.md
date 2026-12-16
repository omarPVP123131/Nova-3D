# Nova 3D — primera etapa de paridad retro CPU/GPU

## Qué se hizo

Se trabajó sobre una copia de `nova3d-retro-animado`, sin modificar la copia anterior y sin publicar en GitHub. Esta etapa cubre solo la configuración de vértices y color; no garantiza paridad general de motor ni el mismo comportamiento en todo hardware.

- `retro_style::RetroSettings`: configuración compartida de `vertex_snap`, `color_bits` y `dither`, con validación común. Por defecto no se aplica nada. `RetroSettings::classic()` usa 5 bits y tramado 4×4, pero **snap desactivado** para evitar movimiento excesivo. La intensidad se puede activar explícitamente.
- `SoftwareBackend::render_scene_with_retro` renderiza con esa configuración; `apply_color_settings` permite controlar el orden de postprocesado CPU. El antiguo `render_scene_with_vertex_snap` conserva su comportamiento de snapping después del recorte y `apply_color_look` conserva el tratamiento clásico anterior.
- GPU: `GpuBackend::render_with_retro` (offscreen, lectura a CPU) y `GpuBackend::render_retro_to_views` (ventana/vistas, sin readback). El snap se ejecuta en el vertex shader y el color en una pasada fullscreen, también sobre el fondo; la configuración se pasa explícitamente por llamada. No se añadieron dependencias.
- En la nueva API compartida, CPU y GPU ajustan vértices **antes del recorte**. La API CPU antigua conserva su comportamiento después del recorte para no alterar las demos existentes. Esto es deliberado y puede producir resultados diferentes entre las dos APIs cuando se activa snap.
- El filtrado sigue siendo una propiedad del material (`FilterMode::Nearest` o `Bilinear`) común a ambos backends; la resolución se define al crear o configurar cada destino, no forma parte de `RetroSettings`. El ejemplo selecciona nearest para todos sus objetos.
- Se añadió una demo de ventana GPU, una comparativa headless, una medición local y pruebas. `.gitignore` es solo defensa adicional contra secretos; no sustituye revisar cada commit.

## Resultado reproducible en este entorno

Linux x86_64, Rust 1.100.1, adaptador `llvmpipe (LLVM 19.1.7, 256 bits) | Vulkan | Cpu`: la API GPU se ejecutó **por software**, no en una tarjeta física. No se validó la RTX ni la gráfica Intel del usuario.

- Suite completa CPU: **296 aprobadas, 4 ignoradas**.
- Suite con feature GPU: **301 aprobadas, 20 ignoradas**. Las ignoradas requieren hardware/adaptador o ejecución explícita.
- Ejecución explícita en llvmpipe: **15/15**: 5 pruebas retro, 1 vistas/redimensionado, 7 texturas y 2 mipmaps. Son ejecución adicional de algunas pruebas ignoradas de la suite.
- Naga validó los shaders principal, sombras y FX. Pruebas de configuración CPU: 3/3 incluidas en las suites.
- En una escena de 96×72, 5 posiciones de cámara y snapping 0/1/2 px, diferencia media absoluta RGB CPU/GPU: entre **0,019 y 0,647 sobre 255**, según el caso. El test fija tolerancia <3/255; es un promedio global, no garantiza que todos los píxeles ni todas las escenas coincidan. La misma escena a 320×240 produjo diferencias medias de 0,021/255 sin snap y 0,061/255 con snap=1 (con nearest), en esta única configuración.
- La cuantización 1/3/5/7 bits con y sin Bayer se comparó píxel a píxel contra el algoritmo CPU **sobre la misma imagen generada por GPU**; coincidió en la prueba. Eso valida el postprocesado, no hace a los dos rasterizadores idénticos.
- Comparación de salida `render_retro_to_views` con el render offscreen a 96×72 y 73×55: coincidencia exacta en llvmpipe; ambas vistas y profundidad se recrearon para el tamaño nuevo.
- Ventana GPU retro mediante Xvfb + llvmpipe: **180 frames presentados**, cambio de tamaño de 800×600 a 640×480, formato `Bgra8Unorm`. Es una ventana virtual Linux, no prueba de escritorio o GPU física del usuario.
- `cargo check` cruzado: biblioteca con GPU para `x86_64-pc-windows-gnu` y `aarch64-apple-darwin`; ejemplo de ventana GPU para Windows GNU. **No implica enlazar ni ejecutar en esos sistemas.** La CI del repositorio tampoco se ejecutó.
- La demo CPU previa produjo sus hashes anteriores: clásica `604143da53feabe6`, limpia `4c330bc43655e1b9`.

## Medición local orientativa

Una ejecución release, `RAYON_NUM_THREADS=2`, escena showcase a 320×240; cinco calentamientos y mediana de 20 frames por caso. GPU incluye readback síncrono y llvmpipe ejecuta la ruta por software. No comparar estas cifras como rendimiento de CPU vs una GPU real, ni extrapolarlas a las PCs del usuario:

| Ruta | Modo | Mediana local |
|---|---|---:|
| CPU | sin efectos | 7,540 ms |
| CPU | 5 bits + Bayer, sin snap | 8,599 ms |
| GPU/llvmpipe + readback | sin efectos | 4,645 ms |
| GPU/llvmpipe + readback | 5 bits + Bayer, sin snap | 6,081 ms |

Esto compara el coste de activar el tratamiento en este proceso/escena; no hay estudio estadístico multiejecución, consumo de RAM/VRAM ni benchmark en las máquinas objetivo. La vía de ventana GPU no realiza el readback incluido en esta medición.

## Cómo probar

Descomprimir el paquete y abrir una terminal en la carpeta que contiene `Cargo.toml`:

```text
cargo run --locked --release --features gpu --example gpu_retro_window
```

La ventana usa su resolución nativa, no 320×240 escalados; trabaja con 5 bits + Bayer y sin snapping por defecto. Esc cierra. Para probar el efecto de vértices deliberadamente:

```text
cargo run --locked --release --features gpu --example gpu_retro_window -- --snap=1
```

Para generar archivos comparables CPU/GPU sin niebla:

```text
cargo run --locked --release --features gpu --example retro_cpu_gpu -- muestras-cpu-gpu
```

En `cmd.exe` de Windows primero entrar a la carpeta con `cd /d "RUTA-DE-LA-CARPETA"`; comprobar `dir Cargo.toml`. No usar la sintaxis de variables de entorno estilo Linux. La compilación de ejemplo de Windows se comprobó de forma cruzada, pero hay que ejecutar y probar el resultado en la máquina real.

## Límites y próximos pasos

- No hay paridad completa de niebla, profundidad de readback, sombras, materiales o toda la iluminación. La niebla de la demo anterior es un tratamiento CPU específico de ejemplo; la profundidad devuelta por readback GPU sigue siendo un marcador 0.5. No debe usarse como profundidad real.
- `render_retro_to_views` necesita vistas de entrada/salida distintas, con color intermedio `Rgba8Unorm` y profundidad coincidente en tamaño. Rechaza salida distinta de `Rgba8Unorm` o `Bgra8Unorm`, incluidas superficies solo sRGB: todavía hace falta conversión explícita y pruebas en tales superficies. El backend no puede comprobar las dimensiones o el aliasing de las vistas que recibe; son responsabilidad del llamador.
- La GPU actual no preserva alpha de escena en el readback; el tratamiento CPU sí conserva alpha y profundidad. La paridad de color se mide en RGB opaco.
- La CPU puede usar supersampling/MSAA y el snap de su raster se aplica en esa resolución interna; la API GPU aquí no implementa equivalente MSAA. Usar `msaa=1` en comparaciones directas.
- El orden CPU de `render_scene_with_retro` es raster → color; si se usa otra operación como niebla, aplicar primero los efectos y `apply_color_settings` al final. En GPU esta nueva API combina la escena con color retro; la composición con el FX de terror o niebla no está integrada.
- Clipping, culling de objetos, rasterizado en bordes, luces, filtrado, color y drivers pueden producir diferencias más grandes en escenas no probadas. Los cambios de cámara probados son movimientos discretos en una escena, no una prueba exhaustiva de animación ni confort humano.
- El perfil legacy sigue siendo CPU; no se garantiza que `wgpu` funcione con OpenGL 1 en la Intel antigua. Investigar capacidades reales; no forzar GPU en hardware incompatible.
- El backend tiene buffers de uniforms compartidos y no se ha demostrado seguro intercalar renders concurrentes del mismo `GpuBackend`; serializar llamadas hasta diseñar y probar concurrencia.
- Siguiente etapa propuesta: niebla y profundidad útiles en ambas rutas, con pruebas específicas, seguido de luces y escenas representativas; comprobar hardware real y corregir las diferencias detectadas.
