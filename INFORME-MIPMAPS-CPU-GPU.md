# Mipmaps opcionales CPU/GPU

> Informe histórico de la etapa anterior; para el nuevo filtro oblicuo opcional véase `INFORME-SUELO-PULIDO.md`.

## Implementación

Opción compartida `texture::TextureSettings { mipmaps: true }`; apagada por defecto. CPU: `SoftwareBackend::render_scene_with_texture_settings`; GPU: `GpuBackend::set_texture_settings` y `render_with_effects`. Filtros del material independientes: nearest selecciona nivel nearest y texel nearest; bilinear usa interpolación de texel y entre niveles. LOD CPU aproximado mediante diferencias de UV perspectiva en vecinos de bloques 2×2 y escala en texels; GPU usa derivadas implícitas de su sampler. Puede haber diferencias en los bordes, niveles y dispositivos. Snap se aplica antes del clipping en la API de efectos. Con CPU MSAA LOD usa resolución interna supersampleada, sin equivalente GPU. No se promete paridad exacta ni se ha probado GPU física.

La cadena se genera perezosamente, compartida entre clones por `Arc`/`OnceLock`, se reutiliza por cuadros y es invalidada al mutar píxeles; se libera al perder la última referencia. La GPU sube esa misma cadena; al cambiar el ajuste vacía su caché de texturas y paga una nueva subida. Aproximadamente 1/3 de la memoria del nivel base adicional para textura cuadrada grande (sin overhead), no medido como RAM/VRAM de proceso. El promedio es RGBA en bytes lineales, no sRGB ni alfa premultiplicado, con posible halo en transparencias. No se implementa filtrado anisotrópico, ni se asegura eliminación total de aliasing.

## Evidencia

Escena sintética 384×288: suelo de tablero 128×128 deliberadamente extremo para revelar aliasing, materiales, luz fija, niebla lineal, sombras 256 PCF 3, cuantización 5 bits y Bayer, nearest y sin snap. Captura del primer cuadro con cámara fija; animación de 24 cuadros sin balanceo, cámara avanza 0,0125 unidades por cuadro en línea recta. El GIF se reproduce una vez, pero el tablero **sin** mipmaps parpadea intensamente por diseño: preferir la imagen fija si molesta. No se trata de la textura final de una escena real.

Métrica indicativa: media de diferencia RGB absoluta entre cuadros consecutivos en recorte de suelo (x 185–244, y 210–269, imágenes originales PNG antes del GIF), en escala 0–255: CPU 103,031 sin / 3,256 con, GPU llvmpipe 103,044 sin / 3,318 con. La cámara se mueve, por lo que también se incluyen cambios reales de imagen; no es una medida universal de parpadeo ni el patrón muestra rendimiento en todas las texturas.

Pruebas CPU y GPU sin fallos; GPU offscreen Vulkan llvmpipe (software, no tarjeta física). Se cubren generación de niveles pares/impares, 1D, caché, clones, mutación, selección nearest/bilinear, modo apagado, MSAA y clipping CPU, dos posiciones de cámara y comparación con luz/niebla/sombra, y modificación de textura en GPU. La muestra de 128×96 con efectos tuvo error medio RGB CPU/GPU mipmaps activados de 0,0084–0,0101/255 nearest y 0,0979–0,0986/255 bilinear; promedios esconden errores locales. Sin demostrar paridad general ni Windows/macOS por ejecución real. Suites: CPU 303 aprobadas, 4 ignoradas; GPU 308 aprobadas, 30 ignoradas, más pruebas explícitas `mipmap_regression`, `mipmap_render` y `gpu_materials_scene` (11 aprobadas, algunas ya contadas en suites); juego 5 aprobadas.

## Costo local

Release, Linux, 2 hilos Rayon, 384×288, escena indicada, 3 calentamientos y 20 mediciones por caso, mediana; mapa de sombra precalculado; GPU incluye lectura de vuelta. Las cadenas/subidas calientes, no mide generación inicial, VRAM, RAM ni frame completo de mapa de sombra dinámico. Variación entre ejecuciones, no extrapolar a FPS de usuario.

| Backend | Filtro | Sin mipmaps | Con mipmaps |
|---|---|---:|---:|
| CPU | nearest | 10,064 ms | 11,675 ms |
| CPU | bilinear | 12,348 ms | 14,499 ms |
| GPU llvmpipe software | nearest | 5,732 ms | 6,538 ms |
| GPU llvmpipe software | bilinear | 6,784 ms | 7,020 ms |

## Reproducir

```
RAYON_NUM_THREADS=2 cargo test
RAYON_NUM_THREADS=2 cargo test --features gpu
RAYON_NUM_THREADS=2 cargo test --features gpu --test mipmap_regression --test mipmap_render --test gpu_materials_scene -- --include-ignored --nocapture
RAYON_NUM_THREADS=2 cargo run --release --features gpu --example visualizar_mipmaps -- frames
RAYON_NUM_THREADS=2 cargo run --release --features gpu --example visualizar_mipmaps -- bench
```

Adaptador y entorno deben informarse en resultados; Vulkan llvmpipe se fijó en este entorno con `VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json`. Los logs y visualizaciones están junto al proyecto bajo `nova/documentacion/evidencias-mipmaps` y `nova/visualizaciones`.
