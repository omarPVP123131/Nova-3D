# Geometría estable y movimiento múltiple

## Decisión

Se probó un candidato optativo que actualiza rangos de vértices del lote GPU cuando cambian objetos. Pasó dos regresiones específicas y sus imágenes coincidieron con la reconstrucción completa en la escena probada; sin embargo, la mejora de tiempo total no fue estable. **No se incorpora el candidato al motor.** El lote validado existente y su fallback permanecen sin cambios de producción. El parche, sus pruebas y las salidas originales se guardaron en la evidencia del experimento, no son código de producción.

También se midió el patrón ya existente de colocar al final los objetos que se mueven y mantener en el prefijo solo los estables. El resultado varía según la carga y entre procesos: no se declara una mejora general.

## Escena y método

Cámara fija, 384×288, niebla, mipmaps, 8 objetos y 2 luces móviles. Se regeneran por cuadro dos mapas de sombra 192×192 con PCF3. Dos cargas: 79 objetos (64 añadidos) y 271 objetos (256 añadidos). Un proceso por ejecución, compilación release, dos hilos, 8 cuadros de calentamiento y 48 medidos; 4 procesos por variante GPU intercalados y 2 CPU por carga. El backend GPU usa Vulkan **llvmpipe por software**, con lectura síncrona de la imagen. No se midieron GPU física, presentación, vsync ni gameplay.

Se cronometran la actualización de sombras y el render; el total por cuadro es la suma de ambas mediciones. Los valores de la tabla son medianas de las medianas de cada proceso en milisegundos, no suma exacta de columnas. La CPU se muestra como contexto, no como prueba de superioridad o paridad.

### Candidato descartado

| Objetos | Modo | Sombras ms | Render ms | Total ms |
|---:|---|---:|---:|---:|
| 79 | GPU reconstrucción | 1,0858 | 7,5549 | 8,6884 |
| 79 | GPU parcial experimental | 1,0363 | 7,6327 | 8,6840 |
| 79 | CPU | 1,6626 | 10,8246 | 12,5365 |
| 271 | GPU reconstrucción | 1,9609 | 8,4909 | 10,4195 |
| 271 | GPU parcial experimental | 1,7831 | 8,6061 | 10,3871 |
| 271 | CPU | 2,8857 | 12,0309 | 14,8850 |

Mediana de las diferencias pareadas parcial menos reconstrucción: −0,0494 ms y −0,0378 ms, respectivamente; hubo diferencias tanto positivas como negativas en ambos tamaños. El parcial hizo una construcción y 447 actualizaciones de objetos durante calentamiento y medición, frente a 57 construcciones completas. Esto confirma que se ejercitó el mecanismo, **no** que sea una optimización útil en general.

### Lote completo frente a prefijo estable y sufijo móvil

| Objetos | Modo | Sombras ms | Render ms | Total ms | FPS render promedio / mínimo / máximo |
|---:|---|---:|---:|---:|---:|
| 79 | GPU lote completo | 1,0947 | 7,8975 | 9,0069 | 109,42 / 56,27 / 127,13 |
| 79 | GPU sufijo móvil | 1,1091 | 8,2899 | 9,4013 | 105,17 / 55,41 / 124,11 |
| 79 | CPU | 1,6710 | 11,2449 | 12,9032 | 76,69 / 35,15 / 87,64 |
| 271 | GPU lote completo | 1,9496 | 8,5097 | 10,4536 | 93,33 / 52,60 / 111,65 |
| 271 | GPU sufijo móvil | 1,6949 | 8,3226 | 10,0458 | 98,55 / 54,47 / 111,02 |
| 271 | CPU | 2,8953 | 11,9974 | 14,9563 | 66,46 / 37,65 / 79,46 |

FPS instantáneo = 1000 / (sombra_ms + render_ms). El promedio mostrado es la mediana de los promedios por proceso; mínimo y máximo son los extremos de todos los cuadros medidos de esa modalidad. Son FPS de trabajo medido, no FPS presentados ni garantía para otros equipos.

Las diferencias pareadas sufijo menos completo fueron +0,2749 ms y −0,4348 ms; cada tamaño tuvo pares de ambos signos. Sufijo construyó una vez y completo 57 veces. Son mediciones limitadas y ruidosas; no se infiere una aceleración estable. Las mediciones de ambos experimentos se hicieron en tandas distintas y no deben compararse como un solo ensayo.

## Evidencia visual y pruebas

Se capturaron 24 estados por ruta para la carga de 79 objetos: RGB GPU reconstrucción vs sufijo coincidió exactamente en los 24; CPU vs GPU tuvo diferencia media por componente entre 0,1651 y 0,1773 sobre 255, con máximo individual de 72. Esta estadística no demuestra paridad general ni excluye defectos localizados. El GIF compara CPU y GPU con cámara fija; usa paleta limitada, y la lámina PNG mantiene RGB. Se agregó una regresión CPU de sombras cacheadas frente a recién construidas y otra GPU de sufijo frente a reconstrucción con objetos y luces en movimiento.

La suite CPU pasó 314 pruebas (4 ignoradas); con feature GPU pasaron 319 (41 ignoradas). Se ejecutaron explícitamente 9 pruebas GPU ignoradas relevantes en llvmpipe, incluida la nueva regresión. También pasó la comprobación del ejemplo sin features predeterminadas. Las pruebas no cubren todo hardware ni todas las escenas.

Siguen pendientes de aislar la coplanaridad inclinada y un posible defecto de textura móvil. El depth readback GPU actual es ficticio y no sirve para validar profundidad. No se concluye compatibilidad de hardware real ni de plataformas aún no probadas.

## Reproducir

Con Rust y Pillow instalados, y un adaptador wgpu disponible:

```sh
cargo build --release --features gpu --example medir_movimiento_multiple
python3 examples/comparar_movimiento_multiple.py target/release/examples/medir_movimiento_multiple /ruta/salida-nueva
# Capturas: cada modalidad en un directorio distinto
BIN=target/release/examples/medir_movimiento_multiple
"$BIN" cpu 64 24 /ruta/cpu capture
"$BIN" full 64 24 /ruta/full capture
"$BIN" suffix 64 24 /ruta/suffix capture
python3 examples/armar_movimiento_multiple.py /ruta/cpu /ruta/full /ruta/suffix /ruta/visualizaciones
cargo test --test movimiento_multiple
cargo test --features gpu --test movimiento_multiple -- --ignored --test-threads=1
```

El comparador crea un directorio nuevo y guarda metadatos, CSV por cuadro y última imagen de cada proceso. Identificar el adaptador en esos metadatos; no se fuerza llvmpipe en el programa. El ejemplo CPU también se puede compilar sin activar la feature `gpu`. El resultado dependerá del hardware, la carga y el sistema.
