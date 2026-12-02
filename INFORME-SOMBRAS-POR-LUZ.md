# Sombras asociadas a dos luces

> Se incorporó después una caché opcional de mapas; su uso y mediciones están en `INFORME-CACHE-SOMBRAS.md`. La ruta de generación forzada aquí descrita sigue disponible.

## Alcance y API

Modo opcional nuevo con hasta **dos mapas de sombra**, uno por luz no ambiental; hasta ocho luces de escena. Se valida índice, duplicados, dimensiones, datos, parámetros finitos, PCF 1/3/5 y límites de textura GPU. La sombra reduce difuso y especular de esa luz antes de sumar y limitar, sin oscurecer ambiente ni la otra luz. Es distinto del modo legado, que sigue operando sin cambios y oscurece la suma completa con suelo del 30 %.

CPU: renderizar mapas depth con cámaras de luz, empaquetar `light_shadows::LightShadow` con su índice y llamar `render_scene_with_light_shadows`. GPU: `set_per_light_shadows` sube mapas CPU; o `render_per_light_shadow_maps_on_gpu` recibe solo `LightShadowSpec` y renderiza mapas GPU independientes, sin profundidad CPU. Configurar y renderizar secuencialmente: backend GPU compartido no admite estas operaciones concurrentes. No se detectan cambios de orden/posición: regenerar mapas tras mover luces/objetos o reordenar luces. Lista vacía CPU usa legado si estaba activo; `clear_per_light_shadows` en GPU restaura legado, `clear_shadows` apaga ambos. El modo de dos mapas sustituye temporalmente al legado, no se combinan.

La API valida máximo dos mapas, pero **no** implementa sombras 360° para luces puntuales: cada mapa cubre solamente su frustum; fuera de él no proyecta. No hay cascadas, sombras transparentes ni filtrado volumétrico. Resolución/bias/PCF pueden generar acné, aliasing o separación. La generación GPU recrea texturas cada actualización, sin caché/atlas; primera carga y VRAM no se midieron. CPU Gouraud pasa a Phong por fragmento en este modo; Flat no se certifica como equivalente al shader GPU. Render CPU con MSAA no tiene equivalente GPU 1×. Cambió la estructura pública `GpuUniforms` (añadió campos), por lo que código externo que la construya manualmente necesitará adaptarse. CPU usa todas las luces en el modo tradicional; GPU ahora limita con seguridad el número efectivo a 8.

## Escena y validación

Cámara fija 384×288, dos luces de colores, una móvil suavemente, niebla, material de baldosas y mipmaps bilineales; dos mapas 192×192 PCF3 generados independientemente por cada backend. Comparativas sin/con sombras y control CPU con luz 1, luz 2 y ambas; animación de 20 cuadros sin bucle. No equivale a un entorno real ni a todas las luces o cámaras. Para 20 imágenes reales el error medio RGB CPU/GPU con sombras es 0,1761–0,1901/255; media global puede ocultar errores locales.

La prueba con mapas sintéticos comprueba individualmente que una sombra cálida no oscurece la contribución azul, que una azul no oscurece la cálida y que permanece la ambiental; incluye errores de parámetros, restaurar modo legado y apagado. Con mapas calculados separadamente por CPU y GPU, la escena a 128×96 mostró error medio 0,1163–0,1225/255 y demostró que ambas sombras aportan y la móvil cambia. Suites finales CPU: 306 aprobadas y 4 ignoradas; GPU: 311 aprobadas y 35 ignoradas. Se ejecutaron aparte 15 pruebas GPU y de regresión (algunas ya contadas en las suites); el juego pasó 5 pruebas. Se mantienen pruebas anteriores de mapas únicos, mipmaps, materiales y niebla. GPU usada: Vulkan llvmpipe, **CPU software**, no GPU física. No hay ejecución en Windows/macOS ni en los equipos objetivo.

## Rendimiento medido

Release Linux, 2 hilos Rayon, 384×288, mapa 192 PCF3, dos luces, niebla y mipmaps, 3 calentamientos y 20 mediciones, mediana. Con sombras se generan **los dos mapas cada cuadro**, en CPU o GPU respectivamente; GPU incluye lectura de imagen. Sin sombras no se genera mapa. Lotes secuenciales, sin RAM/VRAM ni consumo, con posible ruido:

| Ruta | Sin sombras | 2 mapas |
|---|---:|---:|
| CPU | 14,155 ms | 19,416 ms |
| GPU llvmpipe software | 6,085 ms | 13,402 ms |

No predice rendimiento en GPU física. No hay promesa de FPS y el costo debe revisarse antes de usarlo en modo ligero.

```sh
cargo test --features gpu --test per_light_shadows -- --include-ignored --nocapture
cargo run --release --features gpu --example visualizar_sombras_multiples -- frames
python tools/componer_sombras_multiples.py frames visualizaciones
cargo run --release --features gpu --example visualizar_sombras_multiples -- bench
```
Logs y capturas: `nova/documentacion/evidencias-sombras-multiples/` y `nova/visualizaciones/`.
