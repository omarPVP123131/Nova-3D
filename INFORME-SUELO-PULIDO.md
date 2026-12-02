# Suelo: filtrado para superficies oblicuas

## Qué cambió

La imagen de la etapa anterior usaba intencionadamente un tablero extremo de un texel, que pierde todo detalle al promediarse. El nuevo ejemplo usa la textura procedimental de baldosas de la escena de materiales, con niebla y sombra, filtro bilinear, mipmaps y sin cuantización de color ni Bayer: estos ajustes son independientes y pueden reactivarse. La vista anterior y la nueva no son una comparación directa de algoritmo porque cambian material y ajustes.

Se añadió un modo opcional `TextureQuality { mipmaps: true, anisotropic_4x: true }` con 4 muestras a lo largo de la derivada UV dominante y un LOD calculado con el eje menor y limitado por 4×. Se aplica en CPU (`render_scene_with_texture_quality`) y GPU (`set_texture_quality` más `render_with_effects`). Es una aproximación simple, no hardware anisotrópico exacto ni el eje principal completo de una elipse, y las derivadas pueden diferir por triángulo y adaptador. Nearest y bilinear siguen disponibles. Sin mipmaps el nuevo ajuste no tiene efecto; nada cambia por defecto. `set_texture_settings` vuelve al modo no anisotrópico y cambiar `set_mipmaps_enabled` conserva el estado de calidad. Requiere serializar la configuración y el uso del backend GPU. Mipmaps promedian RGBA sin sRGB ni alpha premultiplicado; no arregla halos de transparencia. CPU MSAA evalúa a resolución interna.

## Pruebas y visuales

20 cuadros 384×288; cámara mueve posición y objetivo en línea recta 0,008 unidades/cuadro, sin balanceo, luz fija y mapas 256 PCF3; niebla, retro desactivado, mipmaps bilineales. El PNG compara filtro habitual con el nuevo bajo condiciones idénticas; el GIF no tiene bucle. Se observa algo más de contraste de juntas a distancia, no una eliminación general del aliasing. Un recorte del suelo x=180..244, y=210..269 tiene desviación de luminancia RGB media 13,49/255 sin y 13,72/255 con nuevo filtro CPU; cambio absoluto entre cuadros 1,54 y 1,55/255 respectivamente: **no se demuestra mejora temporal en esa región**. Son medidas indicativas, incluyen movimiento y niebla.

GPU offscreen Vulkan llvmpipe CPU software: con calidad nueva, la prueba de 128×96 en dos posiciones y efectos da error medio CPU/GPU 0,0001/255 nearest y 0,0970–0,0998/255 bilinear; promedios ocultan errores locales. Suites CPU 304 pasan/4 ignoradas y GPU 309/31; 6 pruebas explícitas GPU/materiales/mipmaps pasan (algunas contadas en suites); juego 5 pasan. Sin ejecución en GPU física, Windows o macOS.

## Costo de prueba local

Release, 2 hilos Rayon, 384×288, mapas precalculados, imagen leída de GPU, 3 warmup y 20 muestras, mediana (no incluye coste inicial ni mapa dinámico). En CPU mipmaps bilineales 13,664 ms, con 4× 23,936 ms; GPU llvmpipe software 6,236 ms y 8,087 ms. Es una opción costosa, especialmente en modo ligero; no activar automáticamente ni extrapolar a los equipos del usuario. RAM/VRAM no medidas.

```sh
cargo test --features gpu --test texture_quality -- --include-ignored --nocapture
cargo run --release --features gpu --example visualizar_suelo_pulido -- frames
python tools/componer_suelo_pulido.py frames visualizaciones
cargo run --release --features gpu --example visualizar_suelo_pulido -- bench
```
