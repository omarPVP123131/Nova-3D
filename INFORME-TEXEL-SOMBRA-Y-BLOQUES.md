# Texel de sombra grande y reanclaje de profundidad por bloques

Base `c32f26e`, rama `diag/texel-sombra-y-bloques`. Ningún candidato está aplicado al final; CPU de producción y GPU se dejan como estaban, golden no actualizado, sin push, juego pausado. Se probaron **por separado** el parche anterior de cobertura y un parche nuevo `experimentos/profundidad-bloques-16.patch` que recalcula las dos aristas utilizadas para profundidad cada 16 muestras desde `xmin` y las incrementa entre reinicios. Cobertura y otros atributos conservan sus pesos incrementales originales. No se aplica epsilon global. No se ensayó aquí la combinación de parches.

## Causa del texel (63,43)

Mapa nativo 128×128, luz móvil fase 4/12 (`t = -0.3`): captura de escena completa y por objetos/triángulos independientes con el mismo mapa y cámara. Valores:

| Captura | CPU original | GPU Vulkan llvmpipe |
|---|---:|---:|
| Escena completa | 0.965721607 | 0.914486229 |
| Suelo objeto 0, triángulo 0 | 0.965721607 | 0.965721607 |
| Cubo objeto 1, triángulo 5 | 1.000000000 (sin cobertura) | 0.914493978 |
| Cubo objeto 1, triángulo 11 | 1.000000000 (sin cobertura) | 0.914486229 |

Por tanto, en este punto CPU muestra el suelo y GPU el cubo más cercano: **la discrepancia grande es de cobertura y selección, no de precisión de interpolación del suelo**. El modelo analítico sin cuantizar excluye el punto en ambos triángulos del cubo; el modelo con redondeo 1/256 los incluye. Esto concuerda con las capturas aquí, no prueba las reglas internas de otras GPU; el modelo usa clipper CPU.

Al probar el parche top-left cuantizado previo, la escena CPU pasó a 0.914486349, frente a GPU 0.914486229: error 0.051235378 → 0.000000119. Es solo una observación focalizada. Este parche conserva el fallo de showcase descrito previamente y fue revertido. El parche de bloques **no** cambia la discrepancia de este texel. Los mapas GPU de las tres ejecuciones tienen idéntico SHA-256 `4a35c02a57bc6d4dbe43be7d628fa4e713977352cda3241081ef4daa3237ac75`.

## Reanclaje cada 16 muestras

En los tres texels del suelo previamente diagnosticados, diferencias absolutas CPU/GPU en el mapa 256²:

| Texel | Original | Bloques |
|---|---:|---:|
| (162,94) | 0.000014186 | 0.000000417 |
| (161,95) | 0.000014305 | 0.000000596 |
| (160,96) | 0.000014126 | 0.000000358 |

Comparaciones pareadas sobre dos barridos de 96 configuraciones cada uno, con GPU llvmpipe; se cotejaron byte a byte los mapas GPU y las imágenes GPU con/sin sombras entre ejecuciones. Barrido móvil: 128/256², luz u objeto móvil y PCF 1/3. Corredor: 192², 1/2 luces, PCF 1/3/5, niebla y retro on/off, 4 fases. Los mapas GPU del corredor se leen individualmente por API legacy, no del estado interno multiluz. Son sumas con geometría, luces y opciones repetidas; no son fallos independientes.

| Métrica | Móvil base → bloques | Corredor base → bloques |
|---|---:|---:|
| Texels cobertura CPU/GPU distinta | 2 → 2 | 24 → 24 |
| Texels comunes, profundidad >1e-5 | 14 → 8 | 24 → 0 |
| Píxeles de discrepancia del efecto sombra >16/255 | 6 → 6 | 0 → 0 |
| Píxeles color CPU con sombra cambiados | 0 | 24: 16 más cerca y 8 más lejos de GPU, L1 RGB |

En ambos barridos la cobertura entre los mapas CPU base y bloques fue idéntica; no implica que la selección de profundidad o la cobertura de otras escenas siempre lo sea. En mapas móviles 835626 valores comunes se acercaron, 481100 se alejaron y 1340036 quedaron igual, incluyendo repeticiones y pequeños redondeos; no son errores independientes ni indican paridad global. La corrección directa de la etapa anterior también redujo esos conteos >1e-5 a 8 y 0 respectivamente, con las mismas diferencias agregadas de imagen en el corredor, pero los valores individuales de profundidad no son idénticos. No se ha demostrado que bloques sea superior visualmente o universalmente.

## Rendimiento (local, no predice equipos)

Release, Xeon 2.60 GHz, 2 hilos Rayon, 8 calentamientos + 24 renders × 6 parejas alternadas. Mediana de diferencias entre las medianas de cada pareja. Sin aislamiento del sistema, sin RAM/VRAM; los datos completos están en el respaldo. Mapas CPU incluyen creación del backend y extracción; render completo 384×288 con retro y niebla, sin generar ni aplicar sombras.

| Variante comparada | Mapa 256² | Mapa 512² | Render 3 objetos | Render 75 objetos |
|---|---:|---:|---:|---:|
| Bloques − original | +0.1024 ms | +0.3600 ms | +0.1362 ms | +0.2445 ms |
| Bloques − directo, parejas nuevas | −0.0472 ms | −0.0678 ms | +0.0640 ms | +0.1309 ms |

Dispersión: bloques−original mapa 256² +0.0294 a +0.1480, 512² +0.2026 a +0.6908 ms; directo frente a bloques tuvo un outlier de +1.7897 ms a 512². Comparación bloques−directo en render de 3 objetos osciló entre −0.4665 y +1.0051 ms. Diferencias pequeñas y resultados entre cargas no justifican generalizar ni adoptar bloques. No se dispone de mediciones en i3, RTX, GPU física o macOS.

## Validación y reproducción

Original: `cargo test -j1` 337/0/4; GPU `cargo test -j1 --features gpu` 342/0/62; modo ligero `cargo test -j1 --no-default-features` 337/0/4. Con bloques, suite `cargo test -j1 --features gpu,experimental-depth-blocks --no-fail-fast` 342/0/62, antes de incorporar las 2 pruebas focalizadas del parche. Éstas se ejecutaron por separado: CPU 1 aprobada y GPU ignorada 1 aprobada. En cada variante se ejecutaron además las mismas 16 pruebas GPU ignoradas seleccionadas, todas aprobadas. No se ejecutaron todas las ignoradas. Vulkan llvmpipe (LLVM 19.1.7, CPU), Linux x86_64; la GPU general legacy devuelve depth ficticia, aquí se usan lecturas de mapas reales.

`cargo run -j1 --features gpu --example diagnosticar_texel_sombra_grande -- SALIDA`; repetir con `git apply experimentos/rasterizador-top-left-1_256.patch` y `--features gpu,experimental-coverage`, revertir el parche. Aplicar `experimentos/profundidad-bloques-16.patch` y repetir diagnósticos y barridos con `--features gpu,experimental-depth-blocks`; regresión específica `cargo test -j1 --features gpu,experimental-depth-blocks --test profundidad_bloques_experimental` y `-- --ignored` por separado. Usar `analizar_profundidad_directa.py` y `analizar_sombras_complejas_subpixel.py` (NumPy/Pillow), `bench_profundidad_sombras` / `bench_render_subpixel` y los scripts de medición pareada; guardar ejecutables release separados para cada build. Después `git apply -R experimentos/profundidad-bloques-16.patch`.

Conclusión: la discrepancia grande se explica para este caso por cobertura del cubo y se corrige con el prototipo de cobertura, que aún tiene regresión visual conocida. Los bloques mejoran la deriva de los tres texels pero añaden coste y no resuelven cobertura: **mantener ambas variantes como experimentos**. Priorizar muestras más diversas de geometría casi coplanar/adyacente y evaluación de hardware real antes de cambios generales.
