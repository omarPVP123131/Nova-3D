# Textura en movimiento: diagnóstico de minificación

## Decisión

Se encontró una discrepancia reproducible entre CPU y Vulkan/llvmpipe al usar mipmaps en escenas aisladas. Un candidato que calcula explícitamente el nivel de detalle (LOD) en GPU redujo la discrepancia, pero **se descartó por ahora**: en la carga de 79 objetos el tiempo de render subió una mediana pareada de 0,5781 y 0,5256 ms en dos tandas independientes. Hay ruido y una carga mayor no mostró el mismo patrón; no demuestra un costo universal. No se ha modificado código de producción. El parche experimental reproducible se conserva en `examples/textura_lod_candidato.patch` y **no está aplicado**.

El candidato reemplaza el `textureSample` implícito por `textureSampleLevel` con `log2(max(max(length(dUV/dx * dimensiones), length(dUV/dy * dimensiones)), 1))`, fórmula isotrópica equivalente a la empleada por la CPU. Se respetaron las rutas anisotrópicas especiales existentes. La mejora es evidencia de que la elección o cálculo implícito del LOD participa en la diferencia en este adaptador; no prueba por sí sola el mecanismo interno del driver ni identifica todas las causas. Con mipmaps desactivados, los 192 cuadros GPU comparados de estas escenas fueron RGB idénticos antes/después; con mipmaps activados sí hubo cambios. No se afirma igualdad universal ni que la candidata sea la solución definitiva.

## Diseño y separación de bordes

Se usó una única superficie triangular sin solapamientos, iluminación ambiente, sin niebla ni sombras y cámara fija de 256×192. Se probaron cuatro secuencias deterministas de 24 estados: traslación, giro, alejamiento/minificación con tablero 128×128 de alta frecuencia, y desplazamiento de coordenadas UV repetidas (incluidas negativas) sobre textura 127×79. Cada una se ejecutó con nearest/bilineal y mipmaps apagados/encendidos: 384 pares CPU/GPU. Son escenas sintéticas: no representan todos los contenidos del motor. Vulkan usa **llvmpipe por software**, no una tarjeta física.

Para clasificar píxeles se renderizó la misma geometría de blanco sobre negro en ambos backends. Interior significa que ambos la cubren en toda una vecindad 3×3; borde significa el resto de la unión de las máscaras. No se usa el framebuffer de profundidad GPU, que es ficticio. El umbral >24 aplica a cualquier canal RGB. El error temporal es la diferencia absoluta media entre cambios consecutivos CPU y GPU en píxeles que fueron interiores en ambos estados: mide desacuerdo temporal a coordenadas de pantalla, **no demuestra por sí solo parpadeo perceptible**, porque la textura se mueve. Valores en escala 0–255.

| Caso con mipmaps | Media RGB interior anterior, mediana / máximo | Candidata, mediana / máximo | Máximo píxeles interiores >24 anterior → candidata |
|---|---:|---:|---:|
| Distancia, bilineal | 1,0352 / 1,4011 | 0,1528 / 0,2720 | 0 → 0 |
| Distancia, nearest | 0 / 1,9767 | 0 / 0,0730 | 70 → 2 |
| UV repetida, bilineal | 1,1461 / 1,1612 | 0,2498 / 0,2560 | 0 → 0 |

La diferencia de cobertura máxima para distancia fue de 2 píxeles por cuadro; en UV repetida fue cero. En distancia bilineal hubo hasta 2 píxeles de borde >24 y cero interiores; la discrepancia media interior existe independientemente de esos bordes. En distancia nearest el máximo de 70 píxeles interiores >24 se dio en el cuadro 9, de 4.514 interiores; la candidata dio cero en ese cuadro. En UV repetida bilineal la mediana del desacuerdo temporal bajó de 1,8488 a 0,4385/255. La traducción sin mipmaps tuvo máximo de media interior 0,0169/255 bilineal y cero nearest; son resultados de estos casos, no una garantía.

`visualizaciones/textura-movimiento/` contiene dos animaciones CPU, GPU anterior y GPU candidata; **esta última no quedó instalada**. La fila de diferencias multiplica por 16 el error RGB para hacerlo visible y no es una captura real. APNG RGB verificados cuadro por cuadro; GIF con paleta limitada. Los cuadros originales y CSV se incluyen en el ZIP de evidencias.

## Tiempo y calidad de la medición

Linux release, llvmpipe Vulkan, Rayon 2 hilos, escena 384×288 con 79 o 271 objetos, 8 móviles, dos luces móviles y dos mapas de sombra 192×192, niebla y mipmaps; GPU con sufijo dinámico. Cada tanda tiene cinco parejas intercalando orden, con 8 cuadros de calentamiento y 48 medidos por ejecución. Cada número es mediana de las diferencias pareadas de medianas de render: candidata menos anterior, en milisegundos. Render incluye readback y trabajo pendiente; no es tiempo GPU aislado ni FPS de pantalla.

| Objetos | Tanda 1 | Tanda 2 sin compilación simultánea |
|---|---:|---:|
| 79 | +0,5781 ms | +0,5256 ms |
| 271 | −0,2815 ms | +0,0410 ms |

En 79 objetos, 4 de 5 parejas fueron más lentas en cada tanda. En 271 los signos fueron mixtos; hay ruido y sin intervalos de confianza no se puede extrapolar a otras escenas o equipos. Ambas últimas capturas de benchmark difieren por un máximo de 2/255 en cualquier canal; no se exigió que fueran iguales porque el candidato cambia el LOD. Una tanda intermedia se descartó porque se solapó con la compilación de pruebas; se conserva identificada en las evidencias y no figura en la tabla. No se midieron RAM, VRAM ni energía.

## Pruebas del estado final

- `cargo test -j1`: 323 aprobadas, 0 fallos, 4 ignoradas.
- `cargo test -j1 --features gpu`: 328 aprobadas, 0 fallos, 45 ignoradas.
- `cargo test -j1 --no-default-features`: 323 aprobadas, 0 fallos, 4 ignoradas.
- 15 pruebas GPU ignoradas relevantes ejecutadas separadamente en llvmpipe, incluidas las nuevas escenas; no se ejecutaron todas las ignoradas. El test nuevo usa umbrales de caracterización de estas escenas y adaptadores, no garantiza paridad global. Se ejecutaron también las pruebas con la candidata antes de retirarla; los logs las distinguen.

Reproducción: `cargo run --release --features gpu --example diagnosticar_textura_movimiento -- DIRECTORIO`; después `python3 examples/armar_textura_movimiento.py CAPTURAS_BASE CAPTURAS_CANDIDATA SALIDA`. El parche debe probarse solo en una rama de experimento con árbol limpio y revertirse después; `git apply --check` comprueba si es aplicable. `examples/medir_textura_lod.py` compara dos ejecutables ya compilados. No se añadieron dependencias ni se cambió la API.

Pendiente: investigar selección de mipmaps y opciones de menor costo en otras texturas, proyecciones, iluminación, sombras y recortes; GPU física y Windows/macOS nativos no probados. Estos datos no establecen la causa de cualquier problema de textura móvil del usuario. Juego pausado, sin push.
