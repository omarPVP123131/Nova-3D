# Prototipo de render completo con cobertura subpíxel

## Decisión

Se probó un prototipo CPU de render completo que usa una regla de cobertura top-left y vértices de pantalla cuantizados a 1/256 de píxel, comparándolo con la CPU original y Vulkan llvmpipe. **No se ha adoptado para producción**: se conservó únicamente como parche reproducible `experimentos/rasterizador-top-left-1_256.patch`. El `Cargo.toml`, el rasterizador y las pruebas originales quedaron restaurados. El parche añade una feature opt-in solo mientras está aplicado; sin él no existe esa feature. La ruta CPU predeterminada y la GPU no cambian.

La prueba experimental de regresión visual del showcase **falló**: cambió un píxel respecto al hash de referencia. Se investigó, no se actualizó el hash ni se ocultó el fallo. Aunque la comparación local es prometedora, todavía faltan validación independiente de adaptadores y revisión de otros efectos, así como decisiones sobre compatibilidad visual y pequeños triángulos.

## Prototipo

Al aplicar el parche y activar `experimental-coverage`, la CPU hace el test de cobertura con funciones de borde enteras sobre posiciones redondeadas a 1/256, con empate al par y regla top-left. El orden de los vértices se normaliza solo para el test de cobertura; la interpolación de depth, atributos y derivadas sigue utilizando los cálculos f32 originales sin cuantizar. No es el modelo independiente f64 del hito anterior ni una implementación demostrada de la GPU. Triángulos que colapsan en esa cuadrícula se descartan; coordenadas no finitas o mayores a un límite conservador de un millón de píxeles usan la regla CPU original para evitar desbordamientos. La ruta experimental también afecta a pasadas CPU de solo profundidad y mapas de sombras: son riesgos, no una garantía de equivalencia. La caja de límites y el descarte inicial de triángulos siguen siendo los originales.

El parche altera los archivos de producción **solo mientras se aplica para el experimento**; no cambia el comportamiento predeterminado de una compilación sin esa feature. No añade dependencias ni APIs. Tras las mediciones se revirtió íntegramente y se comprobó que vuelve a aplicarse; el motor entregado conserva sus archivos originales. El parche no debe tratarse como una opción soportada o activarse en producción.

## Escena móvil: framebuffers completos

Escena anterior: suelo, cubo móvil y cubo secundario, cámara fija, luz ambiental/puntual, niebla y retro de color (5 bits y dithering), snapping desactivado. 24 estados por resolución: 320×240, 257×193 y 640×480, 72 cuadros por variante. La GPU es `llvmpipe (LLVM 19.1.7, 256 bits) | Vulkan | Cpu` **software**, no GPU física. Las dos ejecuciones dieron hashes idénticos de color y profundidad GPU en los 72 estados; la profundidad GPU se capturó de la pasada real.

| Resolución | Píxeles de cobertura distintos CPU/GPU, suma de 24 cuadros | Píxeles comunes con error depth >1e-5, suma | Máximo error depth común base → prototipo |
|---|---:|---:|---:|
| 320×240 | 0 → 0 | 6 → 0 | 0,0031836033 → 2,3841858e-7 |
| 257×193 | 24 → 0 | 4 → 0 | 0,0034131408 → 2,3841858e-7 |
| 640×480 | 0 → 0 | 12 → 0 | 0,0033553243 → 2,3841858e-7 |

Los 22 eventos previamente identificados tuvieron error >1e-5 en la CPU base y ninguno lo tuvo con el prototipo; el mayor error en esos 22 fue `1,1920929e-7`. No son garantía de que otras escenas mejoren: se contaron píxeles comunes en estos cuadros y se comparó la cobertura separadamente. La suma de diferencias absolutas RGB por componente en los 24 cuadros fue 368 → 123, 1.577 → 0 y 4.266 → 3.386, respectivamente; no es una diferencia perceptual ni implica igualdad de color. Las sumas cuentan píxeles por cuadro, no píxeles únicos.

La lámina `visualizaciones/render-subpixel-completo.png` muestra capturas completas y un recorte real del estado 11/24, píxel (175,79): CPU base depth 0,9965441, CPU experimental 0,99336064 y GPU software 0,9933606. Depth es normalizado y no lineal. Se muestra un ejemplo, no una prueba visual exhaustiva.

## Triángulos, uniones y regresión visual

Se repitieron las 280 configuraciones de triángulos del hito anterior y 96 de mallas con dos triángulos. En las primeras, las diferencias de máscara CPU/GPU sumadas bajaron de 14 a 0. En las mallas, las diferencias de las 192 máscaras sumadas bajaron de 940 a 0; en 233.068 muestras interiores sumadas no se observaron huecos en CPU base, CPU experimental ni GPU. Estas muestras no cubren todas las geometrías, no incluyen plano cercano en la matriz de mallas, y no validan GPU física. Los CSV base reprodujeron exactamente los del hito anterior en este entorno.

En el showcase de regresión 256×192 sin efectos, la imagen CPU experimental difiere de la base en un solo píxel RGB, (82,71): (11,26,52) → (128,115,111); GPU software (129,117,111). El hash de CPU cambia de `1082251190421575862` a `2271480441434511125`, por eso falla `showcase_visual_regression`. Aunque en ese píxel el color experimental es más cercano al de GPU, esto no basta para aprobar el cambio; los otros 2.074 píxeles con diferencia CPU/GPU de la captura candidate siguen necesitando contexto. El test de determinismo sí aprobó. No se cambió el golden.

## Rendimiento medido

Render CPU completo, no modelo analítico: Linux x86_64, Xeon virtual 2,60 GHz, dos hilos Rayon, 384×288, misma escena móvil con niebla y retro, 3 objetos y una variante con 75 objetos. Se construyeron dos ejecutables release con `opt-level=2`, LTO desactivado y 16 codegen units; la compilación quedó fuera del cronómetro. Se ejecutaron 6 parejas alternadas por escena; en cada proceso se descartaron 8 renders de calentamiento y se midieron 24 estados. Cada diferencia es la mediana de los 24 renders experimental menos la mediana de los 24 base de la misma pareja:

- **3 objetos:** +0,0262, −0,5427, −0,1906, +0,0146, +0,0612, +0,4279 ms; mediana pareada +0,0204 ms, mediana porcentual +0,33%.
- **75 objetos:** +0,1177, +0,1083, −0,2962, +0,1125, +0,1323, +0,1972 ms; mediana pareada +0,1151 ms, mediana porcentual +1,42%.

La dispersión incluye una pareja favorable al prototipo en ambos casos; no demuestra una mejora ni un coste estable. No se midieron RAM, consumo ni FPS y no se extrapola a los equipos del usuario. Los datos por cuadro se conservan en el ZIP.

## Pruebas finales y reproducción

- Tras revertir el parche, `cargo test -j1`: 333 aprobadas / 0 fallos / 4 ignoradas; `--features gpu`: 338 / 0 / 58; `--no-default-features`: 333 / 0 / 4. Además 25 pruebas GPU ignoradas seleccionadas aprobaron con llvmpipe; no se ejecutaron todas las ignoradas.
- Con parche aplicado y `cargo test -j1 --features gpu,experimental-coverage --no-fail-fast`: 338 aprobadas / **1 fallo** / 58 ignoradas: `showcase_visual_regression`; además 25 pruebas GPU ignoradas seleccionadas aprobaron. El test nuevo de borde compartido experimental pasó. El warning preexistente de importación no usada en `visualizar_materiales_retro` permanece.
- En un árbol limpio, `git apply --check experimentos/rasterizador-top-left-1_256.patch` y `git apply experimentos/rasterizador-top-left-1_256.patch`; se activa con `--features gpu,experimental-coverage`. Para dejarlo como antes, `git apply --reverse experimentos/rasterizador-top-left-1_256.patch` solo si no se han editado esos archivos desde la aplicación.
- `examples/comparar_render_subpixel.rs` genera métricas, capturas y los valores de los eventos pasados (requiere el `events.csv` del ZIP de la etapa de visibilidad); `examples/analizar_render_subpixel.py` comprueba hashes GPU y resume ambos CSV. `examples/comparar_showcase_subpixel.rs` reproduce las capturas del showcase. `examples/bench_render_subpixel.rs` y `examples/medir_pares_subpixel.py` generan datos por cuadro para los binarios base y experimental precompilados. La lámina requiere Pillow y DejaVu.

No se probó GPU física, Windows/macOS nativos, ventanas ni equipos del usuario. Se necesita explorar geometría diminuta, clipping compartido, interpolación, texturas en movimiento y mapas de sombra con el prototipo, más adaptadores y coste en equipos objetivo antes de decidir cambios. Juego pausado; sin push.
