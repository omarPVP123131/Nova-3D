# Cobertura aislada: revisión visual y preparación de GPU física

Rama `diag/cobertura-visual-hardware` desde `bd2be81`. No se adoptaron prototipos, no se modificó el golden, no hay push y el juego permanece en pausa. El parche `experimentos/rasterizador-top-left-1_256.patch` se aplicó temporalmente para la medición y se revirtió; el reanclaje por bloques no se activó. El parche experimental modifica cobertura de la ruta CPU, incluso sus mapas de sombra, pero no la ruta GPU.

## Escenas y resultados

- Showcase 256×192 original: solo cambia (82,71), en un borde exterior del cubo. CPU original [11,26,52], cobertura [128,115,111], GPU llvmpipe [129,117,111]. `showcase_visual_regression` sigue fallando con el parche y pasa sin él. Se guardaron las imágenes reales: la lámina `../visualizaciones/zoom-cobertura-showcase-pasillo.png` muestra el píxel y un recorte 17×17 ampliado 12× sin interpolar; los recuadros amarillos son anotaciones.
- Prueba nueva de pasillo procedural 320×240: cámara fija, caja movida en 8 posiciones, dos luces puntuales, texturas bilineales y mipmaps; cuatro combinaciones de efectos (sin efectos / retro+niebla) y sombras (sin / dos mapas 192² PCF3). CPU y GPU generan por separado sus mapas de sombra. GPU: Vulkan llvmpipe (LLVM 19.1.7), tipo `Cpu`, no GPU física. Son **32 estados**, 2.457.600 muestras de pantalla sumadas.
- Las imágenes CPU original/cobertura difirieron en **4 muestras sumadas**, una en cada combinación de efectos y sombras del mismo cuadro, índice 4, coordenada (133,127). En los 28 estados restantes no hubo cambio RGB CPU. Las cuatro quedaron más cerca de la GPU local en distancia L1 RGB; no se considera a llvmpipe verdad universal ni se infiere importancia perceptual. Con retro+niebla y sombras, CPU original [41,33,25] y cobertura [66,74,74], idéntico al GPU [66,74,74] en ese píxel.
- En los 32 estados, la discrepancia de cobertura de imagen completa CPU/GPU es 0 antes y después. Esto **no** mide si cada objeto se cubre igual: el fondo y otros objetos pueden ocultar diferencias. Suma RGB CPU/GPU 1.463.705→1.463.388 y muestras con un canal de diferencia >16: 8→4; datos agregados con estados repetidos. Hashes FNV de color y depth real GPU y matrices de píxeles de sus PNG fueron iguales entre las dos pasadas en cada estado; no se exige igualdad entre equipos distintos.
- Los resultados previos de bordes, recorte, geometría y sombras están en `INFORME-COBERTURA-Y-BLOQUES.md`; no deben confundirse las muestras repetidas con fallos independientes. Estas escenas no prueban ausencia de problemas en otros materiales, resoluciones, equipos o movimiento de cámara.

## Coste CPU local de cobertura por separado

`bench_render_subpixel` en release, Intel Xeon 2.60 GHz, dos hilos Rayon, 384×288, retro+niebla y **sin sombras**, 3 o 75 objetos. Se compararon ejecutables ya compilados en parejas alternadas; por cada ejecutable, 8 calentamientos y 24 renderizados por pareja; 6 parejas por ronda, 2 rondas independientes. Mediana de las diferencias de medianas:

| Ronda | 3 objetos | 75 objetos |
|---|---:|---:|
| 1 | +0.4041 ms (+11.03%) | +0.6789 ms (+14.21%) |
| 2 | +0.4373 ms (+12.03%) | +0.7116 ms (+14.08%) |

La primera ronda de 3 objetos incluyó un outlier de −0.5091 ms (rango −0.5091 a +0.5040 ms); no hay aislamiento de carga. Una medición anterior de este mismo microbenchmark arrojó +0.0204 / +0.1151 ms, por lo que no debe extrapolarse un coste estable a otras sesiones, escenas o máquinas. No se midieron RAM, VRAM, consumo ni GPU física. Los CSV y logs están en el respaldo del hito.

## Pruebas

Rust 1.100.1, `-j1`, llvmpipe Vulkan, dos hilos. Tras revertir: `cargo test --locked -j1` 338/0/4; `cargo test --locked -j1 --features gpu` 343/0/63; `cargo test --locked -j1 --no-default-features` 338/0/4. Se ejecutaron por separado 3 pruebas GPU ignoradas de geometría cercana y recorte, todas aprobadas. Cobertura aplicada: `cargo test -j1 --features gpu,experimental-coverage --no-fail-fast` 343/1/63, único fallo `showcase_visual_regression`. Formato aprobadas/fallidas/ignoradas; no se ejecutaron las demás ignoradas. La herramienta de auditoría guardó 32 PNG por ruta y sus estadísticas CSV para cada variante; el analizador comprobó estados e imágenes emparejadas.

## Reproducibilidad y siguiente paso

La herramienta `examples/auditar_pasillo_cobertura.rs` acepta una carpeta de salida; ejecutar con `--features gpu` para original, aplicar el parche y repetir con `--features gpu,experimental-coverage`. `examples/analizar_pasillo_cobertura.py BASE COBERTURA` necesita NumPy y Pillow y detiene el análisis si la GPU cambia entre pasadas. `examples/armar_zoom_cobertura.py` reconstruye la lámina a partir de las carpetas capturadas de pasillo y showcase (usa DejaVu Sans local). Revertir con `git apply -R` y comprobar estado.

`PROTOCOLO-COBERTURA-GPU-FISICA.md` contiene instrucciones Linux/macOS y PowerShell, verificación del tipo de adaptador y límites; se ejercitaron las rutas de captura y análisis localmente pero **no** se han ejecutado los pasos de Windows/macOS ni una GPU física. No se recomienda adoptar la feature hasta tener compatibilidad visual, coste y pruebas en hardware objetivo, además de una decisión explícita sobre el golden.
