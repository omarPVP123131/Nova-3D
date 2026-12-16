# Cobertura y profundidad por bloques: pruebas combinadas

Base `5b8a522`, rama `experimento/cobertura-bloques`. No se cambia el motor de producción ni el golden. Los dos candidatos se integraron temporalmente con *features* independientes: `experimental-coverage` y `experimental-depth-blocks`. Se probaron original, cobertura sola, bloques solos y ambos juntos. El diff reproducible está en `experimentos/cobertura-y-profundidad-bloques.patch`, **revertido al final**; no sustituye los parches originales individuales. No se modificó GPU. No se aplicó epsilon global ni se hizo push; juego pausado.

## Bordes adyacentes, recorte y movimiento

Nueva prueba: 156 configuraciones con una malla planar de dos triángulos, cámara perspectiva fija 97×73, tres cruces del plano near, 13 desplazamientos en x/y que incluyen pasos pequeños de subpíxel y desplazamientos más amplios, dos diagonales y dos sentidos de índices. Cada triángulo se renderiza también aislado y en ambos órdenes. Los 301.712 puntos interiores seguros sumados evitan bordes y una franja de seguridad cerca del recorte; son muestras acumuladas, no necesariamente distintas.

| Métrica sumada | Original | Cobertura | Bloques | Combinado | GPU llvmpipe |
|---|---:|---:|---:|---:|---:|
| Huecos en interior seguro | 0 | 0 | 0 | 0 | 0 |
| Solapamientos entre máscaras aisladas | 56 | 0 | 56 | 0 | 0 |
| Diferencias de máscara CPU/GPU (dos triángulos) | 2940 | 0 | 2940 | 0 | — |
| Píxeles CPU dependientes del orden | 9 | 0 | 10 | 0 | 0 |

Las máscaras incluyen contornos y no son un conteo de grietas. Se comprobaron los hashes de color y profundidad real GPU de las cuatro pasadas de cada caso entre todas las variantes. En la prueba previa adicional de 80 recortes y 140 triángulos diminutos, combinado mantuvo cero huecos interiores, cambió la suma de discrepancias de máscara de 4728→0 y 42→0 respectivamente, e igualó todos los hashes GPU de referencia. No prueba ausencia de grietas en todos los tamaños o escenas.

## Superficies casi coplanares 3D

Nueva auditoría de 528 configuraciones: 3 inclinaciones, cámara fija perspectiva u ortográfica, 8 posiciones de movimiento lateral y separaciones de z solicitadas de ±0.01, ±0.001, ±0.0001, ±0.00001, ±0.000001 y 0. Cada superficie se captura por separado y los dos órdenes se capturan en CPU y GPU con profundidad real conjunta. Los hashes GPU de las cuatro pasadas coinciden entre los cuatro ensayos; 528 capturas GPU AB también se verificaron por SHA-256 para cada comparación. Se comparan colores de ambos órdenes y, para superficies separadas, el color de la superficie teóricamente más cercana en las muestras cubiertas por *ambas* superficies de *ambas* rutas. El conjunto común puede variar ligeramente con la cobertura; al comparar conteos absolutos, no es exactamente el mismo denominador. En empate 0, la API no promete ganador u orden, por lo que no se marca como error.

- En estas geometrías y con separaciones solicitadas ±0.0001, ±0.001 y ±0.01, ambas rutas y los cuatro ensayos conservaron el color de la superficie teóricamente cercana en las muestras comunes y ambos órdenes. Esto no establece un umbral universal.
- A ±0.00001 y ±0.000001 aparecieron resultados dependientes del orden en CPU **y GPU llvmpipe**; son separaciones extremas susceptibles a redondeo y cuantización de profundidad. No se presupone que un empate numérico entre superficies tenga ganador universal.
- Diferencias de máscara de los objetos aislados CPU/GPU sumadas 40→0 con cobertura o combinado; bloques solos permanecen 40. Píxeles de orden CPU en todos los casos, incluido empate: 273.368 original, 273.376 cobertura, 274.592 bloques, 274.600 combinado; sumas con cuadros y opciones repetidos, no fallos independientes.
- Frente al original, en las 528 capturas AB el combinado cambió 11.089 píxeles acumulados: 4.925 más cerca y 6.164 más lejos de la misma GPU usando distancia L1 RGB. Cobertura sola cambió 23, todos más cerca en esta muestra; bloques solos cambió 11.066, de ellos 4.902 más cerca y 6.164 más lejos. Un acercamiento a llvmpipe no demuestra corrección física.
- Ejemplo desfavorable: ortográfica, inclinación 2, separación solicitada +0.000001, fase 1/8: combinado cambió 376 píxeles, 16 más cerca y 360 más lejos de GPU. La lámina muestra capturas reales de este caso, no una prueba de calidad perceptual general.

## Sombras y showcase

Barrido de 96 sombras móviles con mapas 128/256² y PCF1/3: suma de diferencias de cobertura de mapa CPU/GPU 2→0, texels comunes con diferencia >1e-5 14→0, píxeles con discrepancia de efecto sombra >16/255 6→0. El máximo error de profundidad común pasó 0.051235378→0.000000834. Barrido de 96 configuraciones de corredor con 1/2 luces, PCF1/3/5, niebla y retro: cobertura 24→0 y texels comunes >1e-5 24→0; efecto sombra >16/255 0→0. Ambos barridos repiten mapas al cambiar opciones; no son fallos independientes. En corredor se cambiaron 504 píxeles CPU on sumados: 400 más cerca y 104 más lejos del RGB GPU. Se verificó igualdad byte a byte de todos los mapas GPU e imágenes on/off entre original y combinado. Los mapas del corredor se leyeron individualmente por API legacy, no desde el estado interno multiluz.

En los tres texels 256², error original aprox. 1.4e-5 → 0.000000417 / 0.000000596 / 0.000000358. El texel 128² (63,43) cambió de 0.965721607 a 0.914486349 frente a GPU 0.914486229. Las dos mejoras se observan en el mismo experimento; no implican paridad general.

En showcase, original y combinado difieren en **un píxel** (82,71): original ve cubo RGB [11,26,52], combinado suelo [128,115,111], GPU suelo [129,117,111]. La imagen GPU fue idéntica SHA-256 entre pasadas; el combinado está más cerca de esa referencia local, pero la prueba `showcase_visual_regression` falla frente al golden original y no se actualizó. La suma de errores RGB CPU/GPU en showcase fue 4039→3774; las rutas aún difieren en 2075 píxeles. Esto no decide compatibilidad en GPU física.

## Coste local, no generalizable

Release, Xeon 2.60 GHz / 2 hilos Rayon, 8 calentamientos + 24 renders × 6 parejas alternadas; mediana de las diferencias de las medianas por pareja. Mapas incluyen creación del backend y extracción; render completo 384×288, retro y niebla, sin generar ni aplicar sombras. No se midió memoria y no hay aislamiento del sistema.

| Combinado frente a | Mapa 256² | Mapa 512² | Render 3 objetos | Render 75 objetos |
|---|---:|---:|---:|---:|
| Original | +0.1362 ms | +0.5283 ms | +0.5268 ms | +0.8859 ms |
| Cobertura sola | +0.0894 ms | +0.4817 ms | +0.1575 ms | +0.2126 ms |
| Bloques solos | +0.0763 ms | +0.3352 ms | +0.3282 ms | +0.6104 ms |

Ejemplo de dispersión combinado−original mapa 256² +0.1072 a +0.3339 ms; render 3 objetos +0.5019 a +0.6915 ms. Los datos de parejas están en el ZIP; resultados no son FPS y no deben extrapolarse al i3/RTX. No se ha medido el uso de RAM o VRAM ni costo GPU físico.

## Pruebas y límites

Linux x86_64, Vulkan llvmpipe (LLVM 19.1.7, tipo CPU), 2 hilos Rayon, `-j1`. Tras revertir, suite CPU `cargo test -j1` **338/0/4**, GPU `cargo test -j1 --features gpu` **343/0/63**, modo ligero `cargo test -j1 --no-default-features` **338/0/4**. Con ambos parches y `cargo test -j1 --features gpu,experimental-coverage,experimental-depth-blocks --no-fail-fast`: **343/1/63**, único fallo `showcase_visual_regression`. En ambas variantes se ejecutaron **21 pruebas GPU ignoradas seleccionadas**, todas aprobadas, incluyendo la nueva regresión de superficies separadas. Formato aprobadas/fallidas/ignoradas; no se certifican ignoradas restantes. No se probaron hardware físico, Windows ni macOS.

## Reproducción

Ejecutar `auditar_geometria_cercana` y `auditar_adyacentes_moviles` con `--features gpu` en carpeta base; `git apply experimentos/cobertura-y-profundidad-bloques.patch`, repetir con `gpu,experimental-coverage`, `gpu,experimental-depth-blocks` y ambas features. `analizar_geometria_cercana.py` compara CSV, hashes y capturas (NumPy/Pillow); `analizar_adyacentes_moviles.py` compara CSV y hashes. `auditar_recorte_subpixel`, `diagnosticar_sombras_subpixel`, `auditar_sombras_complejas_subpixel`, `diagnosticar_texels_sombra`, `diagnosticar_texel_sombra_grande` y `comparar_showcase_subpixel` reciben carpetas separadas; usar los analizadores de las etapas anteriores. Benchmark: compilar `bench_render_subpixel` y `bench_profundidad_sombras` en release por variante, copiar ejecutables a nombres separados y usar scripts de pares previos. Revertir con `git apply -R experimentos/cobertura-y-profundidad-bloques.patch`. Lámina con `armar_cobertura_bloques.py` (Pillow/DejaVu).

**Decisión actual:** cobertura es prometedora para este conjunto pero cambia el golden; bloques no demuestra ventaja universal y empeora algunas comparaciones de geometría casi coplanar. No adoptar ninguno sin validación de compatibilidad y hardware real; no tratar estas separaciones como tolerancias generales.
