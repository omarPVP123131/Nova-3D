# Caché opcional para sombras de dos luces

## Qué cambia

Se mantiene la ruta anterior que regenera todos los mapas. Nueva ruta opcional con invalidación exacta en CPU y GPU:

- `light_shadows::CpuShadowCache::update(scene, views)` recibe pares `(LightShadowSpec, Camera)` y verifica que cada matriz coincida bit a bit con su cámara; `maps()` se pasa a `render_scene_with_light_shadows`.
- `GpuBackend::update_per_light_shadow_maps_cached(scene, specs)` genera profundidad en GPU y activa el resultado. Retiene una textura por mapa y la reutiliza aunque deba actualizarlo, siempre que tamaño coincida. `clear_per_light_shadows` y `clear_shadows` liberan esta caché.
- `ShadowUpdateStats` cuenta mapas regenerados/reutilizados y recursos de profundidad nuevos: vectores CPU o texturas GPU. **No** cuenta todos los buffers, asignaciones, RAM ni VRAM.

Si la geometría no cambia y ambos VP y tamaños son iguales, se reutilizan los dos mapas. Si cambia un VP o tamaño, se actualiza ese mapa. Si cambian posiciones, índices, cantidad/orden de objetos o sus matrices de transformación se invalidan ambos mapas conservadoramente, sin evaluar si el objeto está en el frustum. Los ajustes bias, PCF y oscuridad se actualizan sin regenerar profundidad. Materiales, normales, UV y color de luz no cambian profundidad. La caché guarda copia exacta de las coordenadas, índices y matrices, comparando sus bits —no un hash probabilístico— en tiempo O(vértices + índices); sin cambios no construye una segunda copia. Con geometría muy grande o muy dinámica el coste puede superar el beneficio.

La aplicación debe llamar a `update` después de los cambios y antes de renderizar. **Debe construir cámaras/matrices actualizadas al mover las luces**: la caché no deriva proyecciones de la posición de la luz ni detecta que una matriz suministrada sea obsoleta. Al reordenar luces se deben reasignar índices y cámaras. GPU conserva la regla previa del lote estático: la geometría está congelada y se debe llamar `set_static_scene` nuevamente cuando cambian objetos estáticos; reconstruir o limpiar el lote invalida mapas. Serializar render y operaciones de caché en un backend GPU; no hay garantía de uso concurrente. La ruta forzada y el modo legado siguen disponibles. Máximo dos mapas; cada proyección puntual cubre solo su frustum, no 360°.

No se añadieron dependencias. Memoria adicional: una copia de posiciones (aprox. 12 bytes por vértice), índices (4 por índice) y 64 bytes de matriz por objeto, más estructuras/capacidad; aparte, cada mapa 192×192 ocupa al menos 147.456 bytes de datos depth, sin incluir alineación del controlador, buffers ni estructuras. RAM/VRAM reales no se midieron. La caché CPU almacena hasta dos vectores; la GPU hasta dos texturas. Un mapa CPU que debe regenerarse aún crea un vector nuevo; otros buffers pueden asignarse incluso con `allocated=0`.

## Pruebas y visuales

En 20 cuadros reales 384×288, cámara fija, una luz se mueve suavemente, niebla, mipmaps bilineales y dos sombras 192 PCF3. Se comparan ruta forzada y caché en el mismo backend: **idénticas por píxel en los 20 cuadros** tanto CPU como GPU llvmpipe en este entorno; no es garantía en otros adaptadores. El error medio CPU/GPU fue 0,1761–0,1901/255, que puede ocultar diferencias locales.

Pruebas específicas verifican dos mapas iniciales, reutilización estática, movimiento de una luz (el otro mapa queda idéntico), cambios visibles de profundidad al mover geometría, vértices/índices, añadir/quitar, redimensionar, reordenar o quitar/reponer mapas, parámetros de muestreo, validación sin perder el estado, reconstrucción/desactivación del lote estático GPU y vaciado. Se compara GPU cacheada con GPU forzada y CPU con regeneración para esas escenas. Las pruebas anteriores de sombras, niebla y materiales se mantienen. Linux: suite CPU **307 pasadas / 4 ignoradas**, suite GPU **312 / 36**, 17 pruebas explícitas adicionales pasaron (varias ya contadas) y juego 5 pasaron. Las GPU son Vulkan llvmpipe software, no tarjeta física. No se ha ejecutado en Windows, macOS ni equipos objetivo.

## Rendimiento reproducible, no promesa de FPS

Release Linux, 2 hilos Rayon; misma escena 384×288, dos mapas 192×192 PCF3, niebla, mipmaps bilineales, cámara fija. Tiempo incluye actualizar mapas y renderizar; GPU incluye readback síncrono. Cada caso en bloques de 3 calentamientos y 20 cuadros, repetido en tres procesos; tabla muestra la **mediana de las tres medianas** en ms. `Estática`: no cambia nada; `una luz`: cambia su VP cada cuadro; `objeto`: se mueve un objeto cada cuadro y cambia la geometría. Orden fijo de los bloques, pocas muestras, variación considerable: números orientativos, no una prueba estadística definitiva.

| Caso | CPU forzada | CPU caché | GPU llvmpipe forzada | GPU llvmpipe caché |
|---|---:|---:|---:|---:|
| Estática | 18,141 | 17,030 | 10,007 | 9,965 |
| Una luz móvil | 16,671 | 16,237 | 10,465 | 9,949 |
| Objeto móvil | 16,599 | 16,630 | 9,735 | 9,644 |

En los 20 cuadros medidos, se regeneraron 40 mapas en la ruta forzada; con caché fueron **0** en estática, **20** con una luz móvil y **40** con objeto móvil. En GPU la caché creó **0 texturas de mapa** después del calentamiento para los tres casos, frente a 40 de la ruta forzada; no implica cero asignaciones ni demuestra beneficio temporal garantizado. Por ejemplo, en estática GPU la mediana cacheada de cada ejecución osciló entre 8,498 y 11,196 ms: prácticamente no puede afirmarse una mejora consistente. No predice una RTX, i3, FPS ni estabilidad en hardware real.

```sh
cargo test --features gpu --test shadow_cache -- --include-ignored --nocapture
cargo run --release --features gpu --example optimizar_sombras -- frames
python tools/componer_cache_sombras.py frames visualizaciones
cargo run --release --features gpu --example optimizar_sombras -- bench
```
Los registros están en `nova/documentacion/evidencias-cache-sombras/`.
