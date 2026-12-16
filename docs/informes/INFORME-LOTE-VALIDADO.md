# Lote GPU validado para escenas que cambian

## Avance y alcance

Se añadió `GpuBackend::set_validated_static_scene(&scene, n)`, optativo. Guarda una copia exacta de los primeros `n` objetos y reutiliza sus buffers hasta que detecta cambios relevantes. Antes de las pasadas principales y de sombras compara bits de transformaciones, posiciones, normales, UV, índices y los colores/materiales incorporados en vértices; reconstruye el lote cuando corresponda. Filtro y textura se resuelven mediante su caché/bindings existentes, sin forzar reconstrucción del lote. El resto de objetos se reconstruye normalmente. El conteo solicitado se limita a la longitud inicial: si la escena se acorta, se valida el prefijo presente; al crecer otra vez vuelve a aplicarse el límite inicial. `static_batch_build_count()` cuenta construcciones del lote desde que se creó el backend.

La validación cuesta O(vértices + índices) por llamada a la pasada y conserva una copia CPU; las pasadas de dos sombras pueden repetir esta comparación. Un objeto dentro del lote que cambie cada cuadro provoca su reconstrucción completa cada cuadro. Conviene reservar el prefijo validado para geometría que cambia poco y dejar lo móvil después. No es un gestor de assets ni instancing GPU. El cambio no añade dependencias y no altera el rasterizador CPU.

El método previo `set_static_scene` sigue existiendo con semántica congelada: si se cambia, ordena o retira algún objeto de su prefijo hay que reconstruir el lote manualmente, o usar la opción validada. Se corrigió el límite solicitado cuando supera la longitud inicial y, si después la escena es más corta que el lote congelado, se dibuja la escena completa sin él para evitar rangos obsoletos. Esto no convierte el lote congelado en validado: si vuelve a crecer, hay que reconstruirlo antes de usar datos nuevos. El usuario que use cualquiera de las rutas debe serializar mutaciones de escena, actualización de sombras y operaciones del backend. La caché de sombras debe actualizarse al cambiar la escena o proyección; el lote validado se revisa antes de calcular la época de esa caché, evitando invalidar inmediatamente un mapa recién generado. Los cambios de atributos que no afectan profundidad pueden regenerar sombras conservadoramente.

## Evidencia dinámica

`visualizaciones/lote-validado/lote-dinamico.gif` y `lote-dinamico-estados.png`: CPU, GPU con lote validado y GPU reconstruida, cámara fija, 384×288 por panel, niebla, mipmaps bilineales, 2 mapas 192 PCF3. La caja en movimiento forma parte de los 14 objetos inicialmente incluidos en el lote; una caja adicional se inserta y retira del vector de escena en RAM. Esto no es carga desde disco ni gameplay. Los 24 pares de imágenes de GPU validada y GPU reconstruida fueron **idénticos en RGB en esta ejecución**. Las cajas y luces producen sombras. La ruta CPU aparece como referencia; su diferencia global media RGB contra GPU estuvo entre 0,1738 y 0,1763/255, máximo de canal 27/255. No es igualdad bit a bit ni paridad universal.

La caja incluida en el prefijo se mueve a cada paso, por eso el lote se construyó 24 veces contando la inicial, y los dos mapas se regeneraron en cada estado: la secuencia demuestra corrección bajo cambios, **no una ganancia de rendimiento**. El GIF muestra 24 fotogramas a 140 ms cada uno, no velocidad medida; usa paleta limitada. En el PNG compuesto se verificó que los nueve paneles RGB coinciden exactamente con los originales. Adaptador Vulkan llvmpipe (CPU software), no una GPU física.

## Medición local de la opción

Procesos separados release, 384×288, dos hilos Rayon, Vulkan llvmpipe, render a memoria con readback síncrono, sin sombras/niebla; 8 cuadros de calentamiento y 48 medidos por proceso. Escena de corredor, 15 objetos base, 64 o 256 extras y una caja dinámica en el sufijo; los demás no cambian. Cuatro pares en orden directo/validado, validado/directo, directo/validado, validado/directo y dos procesos de lote congelado como referencia. Se compararon las imágenes finales RGB de los 10 procesos por escena: idénticas. No es una prueba en juego ni mide presentación, VRAM o GPU física.

| Escena | Directo sin lote, mediana de 4 medianas | Lote validado, mediana de 4 medianas | Mediana diferencias pareadas validado − directo |
|---|---:|---:|---:|
| 80 objetos, 79 en prefijo | 3,5242 ms | 3,4843 ms | −0,0362 ms |
| 272 objetos, 271 en prefijo | 4,2826 ms | 4,2215 ms | −0,0807 ms |

El ruido entre procesos fue apreciable: no demuestra una mejora de rendimiento estable. En cada proceso validado el lote se construyó una sola vez. RSS final mediano (proceso completo) para 80 objetos directo/validado 118.974/119.144 KiB; 272 objetos 121.068/121.408 KiB. No es pico ni VRAM, ni aísla el tamaño del snapshot. Los dos procesos con lote congelado tuvieron medianas combinadas 3,9276 y 4,4918 ms respectivamente; por la dispersión y solo dos procesos no sirven para concluir que sea más lento. Logs y PNG completos se respaldan en Drive.

## Validación

- Suite `cargo test -j1 --lib --tests`: 313 aprobadas, 0 fallidas, 4 ignoradas. Suite `cargo test -j1 --features gpu --lib --tests`: 318 aprobadas, 0 fallidas, 40 ignoradas. Ambas ejecutadas con símbolos debug desactivados; además `cargo check -j1 --no-default-features --lib` pasó.
- Ejecución explícita de 15 pruebas normalmente ignoradas con Vulkan/llvmpipe: 2 lote validado, 1 caché de sombras, 3 sombras GPU dinámicas, 7 texturas GPU, 1 movimiento/oclusión y 1 vistas GPU. Pruebas cubren cambios de transformaciones, posiciones, normales, UV, índices, parámetros de material, orden, retirar/insertar, textura/filtro, recorte del prefijo, refresco y reutilización de sombras; cada cambio se contrasta con GPU sin lote. La prueba de vistas compara el resultado de un lote modificado con render offscreen tras dos tamaños, niebla y retro; son vistas a texturas, no ventana física.
- Persisten los límites visuales descritos en `INFORME-PROFUNDIDAD-Y-MOVIMIENTO.md`, incluyendo caras coplanares inclinadas y falta de una causa aislada para cualquier otro defecto de textura en movimiento. Sin pruebas nuevas en Windows, macOS ni GPU física. No hay promesa de FPS o ausencia de fugas.

## Reproducción para desarrollo

```sh
cargo test --features gpu --test gpu_lote_validado -- --ignored --test-threads=1
cargo run --release --features gpu --example visualizar_lote_validado -- /tmp/nova-lote-frames
python3 examples/armar_lote.py /tmp/nova-lote-frames /tmp/nova-lote-visuales
cargo build --release --features gpu --example medir_lote_validado
python3 examples/comparar_lote.py target/release/examples/medir_lote_validado /tmp/nova-bench-lote
```

La medición crea 20 procesos consecutivos. Pillow solo es necesario para componer/comparar imágenes de las herramientas de desarrollo. Para reproducir el adaptador de la sesión en Linux: `VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json`, `XDG_RUNTIME_DIR=/tmp`, `RAYON_NUM_THREADS=2`. No se requiere ninguna ejecución por el usuario en esta etapa.
