# Corrección de la demostración de niebla

La primera muestra de niebla se veía como un simple tinte gris sobre una escena colorida; no comunicaba bien la distancia. Esta segunda muestra no se debe presentar como un cambio de algoritmo ni como una solución definitiva: usa la misma niebla lineal por profundidad existente. Mejora solamente la escena, los parámetros y la manera de mostrar el resultado.

`examples/niebla_distancias.rs` genera una escena de prueba sin assets de juego: arcos progresivamente más lejanos, superficie de suelo ancha y material mate. El fondo y la niebla comparten color (0,36; 0,40; 0,40), para que el suelo y los objetos lejanos se desvanezcan hacia él. Niebla: inicio 4 y fin 30 unidades, opacidad 0–1. Cámara, luz y geometría estáticas, sin snapping, sin dithering ni cuantización para aislar el efecto. Las imágenes son 480×270. Comparar imagen estática antes/después de CPU y GIF CPU/GPU; la composición la hace `tools/componer_niebla_distancias.py`, con Pillow como herramienta opcional.

Reproducción:

```sh
cargo run --features gpu --example niebla_distancias -- frames-niebla
python tools/componer_niebla_distancias.py frames-niebla visualizaciones-niebla
```

El GIF alterna gradualmente la opacidad; no mueve cámara ni geometría. Los fotogramas son reales del motor, no generación de imagen. En esta escena, 25 fotogramas de ida GPU Vulkan llvmpipe vs CPU tuvieron error medio RGB de 0,0004–0,0084/255; depende de escena/rasterizador. Las pruebas CPU de niebla, GPU de niebla y vista redimensionada pasaron (detalles en `nova/documentacion/evidencias-niebla-v2/`). No se validó hardware real. `cargo check --example niebla_distancias` sin feature GPU valida el stub; la escena requiere GPU para generar la comparación.

**Límites importantes:** es niebla uniforme calculada por distancia axial, no niebla volumétrica, no tiene nubes, corrientes, dispersión de luz, alturas variables ni sombras volumétricas. El escenario es deliberadamente simple, no representa arte final ni define el juego. La ruta GPU usa depth de fragmento, pero su framebuffer leído sigue teniendo depth ficticio. Debe considerarse una nueva muestra pendiente de aprobación visual, no una promesa de que el aspecto ya está resuelto.
