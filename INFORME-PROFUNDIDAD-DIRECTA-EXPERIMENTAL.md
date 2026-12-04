# Experimento de profundidad f32 directa

Base `3e4f864`, rama de trabajo `experimento/interpolacion-profundidad`. En esta etapa se resolvió el respaldo pendiente de la etapa anterior en Drive. Se probó la opción de calcular de nuevo dos aristas para profundidad en cada muestra cubierta, conservando las aristas incrementales para cobertura y atributos. Es un experimento independiente del parche top-left subpíxel, que NO se aplicó. Se mantiene el plano anclado para profundidad constante y no se añade epsilon. El cambio y sus dos pruebas se conservaron como `experimentos/profundidad-directa-f32.patch`; **se revirtió el motor normal**. El parche es material de investigación, no una recomendación de activación.

## Resultado de tres texels

Luz índice 5/12, mapa 256², plano del suelo. Los tres valores del rasterizador experimental reproducen el cálculo independiente y se acercan a la lectura nativa del mapa Vulkan llvmpipe:

| Texel | Original | Directo f32 | GPU software | Error abs original → directo |
|---|---:|---:|---:|---:|
| (162,94) | 0.959170818 | 0.959156930 | 0.959156632 | 0.000014186 → 0.000000298 |
| (161,95) | 0.958482683 | 0.958469093 | 0.958468378 | 0.000014305 → 0.000000715 |
| (160,96) | 0.957794249 | 0.957780480 | 0.957780123 | 0.000014126 → 0.000000358 |

El mapa GPU SHA-256 `10089b805e65e43b3d237e1521cebcbc90f65b625636dc3f7cb7492398bf6a2c` coincide entre ejecuciones. El test CPU comprueba valores aproximados y el test GPU ignorado comprueba error <1e-6 en estos tres puntos; está validado aquí con llvmpipe, no es garantía para otros adaptadores.

## 192 configuraciones, comparaciones pareadas

Los dos barridos son los mismos usados en la etapa anterior, ahora *sin parche de cobertura*: 96 casos de luz o proyector en movimiento, 128/256² y PCF 1/3; y 96 del corredor texturizado con 1/2 luces, PCF 1/3/5, niebla y retro on/off. Para todos se cotejaron byte a byte mapas GPU separados e imágenes GPU on/off; coincidieron entre original y directo. Los mapas de luz del segundo barrido se capturan individualmente vía API legacy, no leyendo el estado interno multiluz. Cámara 192×144 fija. Las variantes repiten geometría y mapas; las sumas no son número de errores independientes.

| Métrica agregada | Barrido móvil original → directo | Corredor original → directo |
|---|---:|---:|
| Muestras de cobertura de mapa CPU/GPU distintas | 2 → 2 | 24 → 24 |
| Muestras comunes profundidad abs > 1e-5 | 14 → 8 | 24 → 0 |
| Píxeles de diferencia efecto sombra on/off >16/255 | 6 → 6 | 0 → 0 |
| Píxeles de color CPU on cambiados | 0 | 24, de ellos 16 más cerca y 8 más lejos de GPU (L1 RGB) |

En mapas del barrido móvil las muestras comunes con menor/mayor/error idéntico frente a GPU suman 858090/511476/1287196, incluyendo duplicados entre configuraciones y cambios pequeños de redondeo: no son escenas independientes. Muestras comunes de mapas CPU con diferencia >1e-5 entre variantes: 6 en móvil y 48 en corredor, también con repeticiones. En corredor hubo 12 cambios de píxel CPU con sombras desactivadas; su efecto sombra cambió en 20 píxeles sumados, ninguno por más de 16/255 en un canal. Se observan mejoras y empeoramientos individuales en imagen, no una mejora universal.

En particular, en el mapa móvil de 128² fase 4, texel (63,43), CPU original y directa = 0.9657216, GPU = 0.9144862; diferencia máxima 0.051235378 permanece intacta. No se ha aislado si ese caso se debe a cobertura/selección o algo distinto. Recálculo directo no soluciona todo ni elimina el problema top-left.

## Coste local

Build release, Intel Xeon 2.60 GHz, 2 hilos Rayon, Linux x86_64; 8 calentamientos + 24 renders × 6 pares alternando orden; se reporta la mediana de diferencias de las medianas de cada pareja. No hay aislamiento del sistema ni intervalos de confianza y hay ruido. Mapa de profundidad CPU con escena de tres objetos, incluye creación del backend y extracción del mapa: 256² **+0.1370 ms** (deltas -0.3196 a +0.8677 ms); 512² **+0.5457 ms** (deltas +0.0663 a +1.0702 ms). En render completo 384×288 con retro y niebla, sin generación ni aplicación de sombras: 3 objetos +0.1351 ms (deltas -0.0594 a +0.2650); 75 objetos +0.2298 ms (+0.1053 a +1.4511). Los crudos `tiempos.csv` y `tiempos-mapa.csv` están en el ZIP. No extrapolar a FPS, equipos de destino ni GPU física. No se midió memoria.

## Pruebas y límites

- Motor original tras revertir: `cargo test -j1` 337/0/4; `cargo test -j1 --features gpu` 342/0/62; `cargo test -j1 --no-default-features` 337/0/4. GPU adicional: 16 pruebas ignoradas seleccionadas, 16/0. Formato aprobadas/fallidas/ignoradas.
- Con el parche: `cargo test -j1 --features gpu,experimental-direct-depth --no-fail-fast` 342/0/62, antes de añadir las dos pruebas específicas del parche; éstas se ejecutaron después por separado: CPU 1/0 y GPU ignorada 1/0. Se ejecutaron además las mismas 16 ignoradas GPU, 16/0. El resto de ignoradas no se certifica.
- LlvmPipe (LLVM 19.1.7, Vulkan, tipo CPU); ni Windows/macOS ni GPU física ni los equipos objetivo se probaron. El framebuffer de profundidad GPU general no es real; aquí se leyó el mapa de sombras nativo.
- Showcase golden no se cambió. La suite experimental completa lo aprobó, pero no se validó el prototipo de cobertura combinado ni la compatibilidad exhaustiva.

## Reproducción

`git apply experimentos/profundidad-directa-f32.patch`; ejecutar diagnósticos `diagnosticar_texels_sombra`, `diagnosticar_sombras_subpixel`, `auditar_sombras_complejas_subpixel` con `--features gpu,experimental-direct-depth` y salidas separadas; `cargo test -j1 --features gpu,experimental-direct-depth --test profundidad_directa_experimental`, y la misma orden con `-- --ignored` para GPU. Comparar con los ejemplos Python `analizar_profundidad_directa.py` y `analizar_sombras_complejas_subpixel.py` (NumPy/Pillow); generar la lámina con `armar_profundidad_directa.py` (Pillow/DejaVu). Para benchmarks compilar `bench_render_subpixel` y `bench_profundidad_sombras` en release por separado, con y sin feature, copiar cada ejecutable a una ruta distinta y ejecutar los scripts `medir_pares_subpixel.py` y `medir_pares_profundidad.py`. Finalmente `git apply -R experimentos/profundidad-directa-f32.patch`. No usar release concurrente en este entorno por RAM.

**Siguiente paso:** investigar el texel grande (63,43) por objeto/triángulo y, si se explora optimización, medir una variante con reanclaje periódico evitando alterar cobertura y sin tolerancia global; comparar con mapas nativos, imágenes, tests de superficies cercanas y rendimiento. Validar en hardware real antes de adoptar cualquier variante.
