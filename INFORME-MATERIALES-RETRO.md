# Materiales de baja resolución: CPU/GPU

## Qué se cambió

Se añadió `Material::pixel_art(texture)` como constructor opcional: textura, tinte blanco, filtrado nearest, Phong, sin especular. Es equivalente a configurar esos campos a mano; no cambia defaults ni añade un rasterizador o modelo de materiales nuevo. `Material::textured` continúa con bilinear y reflejo especular previo. Filtrado y estilo retro siguen siendo independientes y modificables. No es emulación precisa de PS1: las UV siguen siendo corregidas por perspectiva, sin interpolación afín PS1.

Se creó `examples/materiales_shared/mod.rs`: cuatro texturas procedurales originales de 64×64 RGBA (hormigón, paneles de pared, caja y metal) y una escena de prueba con suelo, paredes, cajas y soportes a distintas distancias. No son assets de producción ni una decisión sobre juego/historia. La misma textura se comparte mediante clones Arc; las cuatro texturas base ocupan 64 KiB de píxeles en memoria CPU, sin contar estructuras, duplicados GPU, mipmaps o cualquier otra memoria.

## Escena y capturas reproducibles

`examples/visualizar_materiales_retro.rs`: cámara y geometría fijas; una luz puntual se mueve suavemente. Resolución real 384×288, sombras con mapa de 256×256/PCF3 regenerado por cada backend, niebla lineal, nearest, sin mipmaps GPU, 5 bits/Bayer, sin vertex snap. GIF 24 fotogramas de 120 ms. `tools/componer_materiales_retro.py` (Pillow opcional para composición) produce la comparación CPU/GPU y la comparación con textura ausente; esta última cambia también el color base visible, porque al quitar la textura queda el albedo blanco. No implica que el motor haya añadido un nuevo algoritmo de textura.

```sh
cargo run --features gpu --example visualizar_materiales_retro -- frames-materiales
python tools/componer_materiales_retro.py frames-materiales visualizaciones
```

## Pruebas y límites

Linux Rust 1.100.1, Vulkan llvmpipe (CPU software; no GPU física). Pruebas del motor: 300 aprobadas/4 ignoradas sin feature GPU y 305 aprobadas/29 ignoradas con GPU; además se ejecutaron 23 pruebas GPU offscreen que normalmente están ignoradas, todas pasaron. Prueba de juego sin cambios: 5 aprobadas. Logs en `nova/documentacion/evidencias-materiales/`.

En la escena de pruebas 128×96 se compararon nearest y bilinear con luz/sombras/niebla y retro apagado/encendido: error medio RGB nearest 0,0002/255, bilinear 0,1091–0,1207/255. Se comprobó que textura, niebla y sombra realmente cambian píxeles, no solo que dos imágenes coincidan; también que los filtros son distintos. En 24 imágenes de 384×288 el error medio CPU/GPU fue 0,0085–0,0102/255 con nearest, retro y sombras propias. El error medio oculta errores locales, bordes, aliasing y diferencias en otras escenas: no es paridad universal.

Sin mipmaps, texturas lejanas pueden parpadear o crear aliasing al mover la cámara; la GPU tiene mipmaps opt-in y CPU no los selecciona automáticamente, por lo que activarlos cambia la comparación. La demo no prueba movimiento de cámara. La GPU sigue usando Phong y un máximo de ocho luces; no se certifican Flat/Gouraud CPU como equivalentes. Un único mapa proyecta sombras sobre la iluminación combinada y no cubre 360° de una luz puntual. El buffer GPU leído conserva profundidad ficticia. No se ha ejecutado en Windows/macOS ni en la RTX o la máquina antigua; no se asegura compatibilidad/rendimiento en esos equipos.

## Medición orientativa

`RAYON_NUM_THREADS=2 cargo run --release --features gpu --example medir_materiales`: 384×288, 15 objetos, sombras/niebla/retro activos, mapas ya generados, 3 warmup y 20 frames por caso, 2 hilos Rayon, GPU incluye readback y cache caliente. Medianas: CPU nearest 9,478 ms, bilinear 11,984 ms; GPU llvmpipe nearest 5,570 ms, bilinear 6,113 ms. Es una muestra corta por bloques secuenciales en entorno compartido; no mide generar sombras dinámicamente, carga inicial, RAM/VRAM ni consumo, y no predice FPS en hardware físico. No comparar como benchmark de GPU real.
