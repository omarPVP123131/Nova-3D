# Diagnóstico: sombras complejas y tres texels residuales

Rama `diag/sombras-complejas-subpixel`, basada en `3eb855e`. El parche de cobertura `experimentos/rasterizador-top-left-1_256.patch` se aplicó solo para medirlo y se revirtió. Ni se adoptó ni se cambió el golden visual; la implementación normal del motor permanece intacta. El juego sigue en pausa y no se hizo push.

## Tres texels

En la escena anterior, mapa de luz índice 5/12 de 256×256, la discrepancia de profundidad aparece en (162,94), (161,95), (160,96). Se reprodujo con el objeto 0 y el triángulo original 1 del suelo renderizado por separado; al recortarse forma un abanico de tres triángulos. No es competencia con otras superficies en estos ejemplos. CPU original y experimental tienen los mismos tres valores:

| Texel | CPU incremental f32 | Cálculo f32 directo diagnóstico | Vulkan llvmpipe |
|---|---:|---:|---:|
| 162,94 | 0.959170818 | 0.959156930 | 0.959156632 |
| 161,95 | 0.958482683 | 0.958469093 | 0.958468378 |
| 160,96 | 0.957794249 | 0.957780480 | 0.957780123 |

La traza reproduce exactamente el valor CPU mediante acumulación f32 de funciones de arista desde `xmin=0` (160–162 pasos); recalcular las mismas funciones en cada muestra reduce mucho el error respecto de llvmpipe. Modelo afín f64 sin cuantización predice 0.959156600, 0.958468338 y 0.957780075. Esto identifica acumulación y precisión de pesos como causa dominante en estos casos; no demuestra equivalencia general ni que el cálculo directo sea una corrección lista para producción. El rasterizador no fue modificado para usarlo. Se necesitarían pruebas de profundidad, cobertura, coste y hardware antes de proponerlo. El mapa GPU se comprobó por SHA-256 idéntico al de la etapa anterior; el mapa CPU experimental también idéntico al histórico.

## Auditoría ampliada

Corredor texturizado, cámara fija 192×144, mapas independientes por luz 192², cuatro fases del movimiento; cruces de 1/2 luces, PCF 1/3/5, niebla on/off y retro clásico (cuantización a 5 bits con dithering) on/off: 96 configuraciones por variante. Se compara CPU original y experimental con la misma GPU software Vulkan llvmpipe. Para cada luz el mapa GPU se captura por separado usando la API legacy; la imagen se renderiza después con la API multiluz. Por tanto, las lecturas de mapas no son una lectura directa del estado interno multiluz. Se verificó igualdad byte a byte de todas las imágenes GPU con/sin sombras y los mapas GPU leídos entre las dos ejecuciones.

| Indicador (suma sobre casos) | Original | Experimental |
|---|---:|---:|
| Texels con cobertura CPU/GPU distinta | 24 | 0 |
| Texels comunes con diferencia de profundidad > 1e-5 | 24 | 24 |
| Píxeles con discrepancia de efecto sombra on/off > 16/255 | 0 | 0 |

Las configuraciones comparten geometría, luces y fases; estas sumas repiten casos, no representan 24 fallos independientes. Solo la fase 3 contiene una discrepancia de cobertura y una de profundidad; se repite por opciones visuales. Máxima profundidad residual experimental: 0.000012457, en texel (188,41), luz 0 de la fase 3 (distinto de los tres del análisis previo); no se ha aislado su mecanismo. La mediana entre casos de error medio de efecto de sombra, en unidades 0–255, fue 0.0439395 → 0.0437765; el error medio de color con sombras 0.2298115 → 0.220715. Los 384 píxeles cambiados al sumar todas las imágenes CPU con sombras (4 por caso) estuvieron más cerca de la GPU en distancia L1 RGB en esta escena; otros escenarios podrían empeorar. Los mapas CPU difirieron en cobertura 24 veces y nunca por más de 1e-5 en texels cubiertos por ambos. Píxeles cuyo efecto CPU on/off cambió: 139 sumados; ninguno cambió por más de 16/255 en un canal. Datos pareados y capturas completas se respaldan en el ZIP de evidencia.

## Regresión y coste

La suite experimental vuelve a fallar `showcase_visual_regression`: en (82,71) cambia la visibilidad de cubo a suelo. La GPU llvmpipe también muestra suelo; esto no elimina la incompatibilidad con el golden ni justifica actualizarlo sin evaluar los equipos objetivo. El benchmark de la etapa anterior, misma escena en release, 24 renders × 6 parejas alternadas, halló medianas +0.0204 ms para 3 objetos y +0.1151 ms para 75 objetos, con ruido. No se midió coste de recálculo directo; los números no predicen equipos reales.

## Pruebas

Linux, Vulkan llvmpipe software, `RAYON_NUM_THREADS=2`, compilación serial `-j1`, debug sin símbolos. Sin el parche: `cargo test -j1` 337/0/4; `cargo test -j1 --features gpu` 342/0/62; `cargo test -j1 --no-default-features` 337/0/4 (aprobadas/fallidas/ignoradas). Se ejecutaron 16 ignoradas GPU seleccionadas en seis suites (`sombras_complejas_subpixel`, `per_light_shadows`, `gpu_dynamic_shadow`, `sombra_movimiento_cobertura`, `gpu_fog_parity`, `gpu_retro_parity`): 16/0, tanto en original como en experimental. Con parche: `cargo test -j1 --features gpu,experimental-coverage --no-fail-fast` 342/1/62; el único fallo es el showcase descrito. Las ignoradas restantes no se certifican. No se ejecutó GPU física ni Windows/macOS.

## Reproducción

`cargo run -j1 --features gpu --example diagnosticar_texels_sombra -- SALIDA_TEXELS` y `cargo run -j1 --features gpu --example auditar_sombras_complejas_subpixel -- SALIDA_BASE`. Aplicar temporalmente el parche y repetir con `--features gpu,experimental-coverage` en otras carpetas; después revertirlo. `python3 examples/analizar_sombras_complejas_subpixel.py SALIDA_BASE SALIDA_CANDIDATO PAREADAS.csv` requiere NumPy y Pillow, solo para análisis, no son dependencias nuevas del motor. La lámina se produce con `examples/armar_sombras_complejas_subpixel.py` y Pillow/DejaVu.

Siguiente acción: construir una prueba más amplia y una variante local de interpolación directa o reinicio por bloques, medir corrección y coste, sin tolerancia global y sin adoptar el parche. Después contrastar en GPU física, Mint/i3/4 GB y Windows/RTX antes de decidir compatibilidad y cambios de golden.
