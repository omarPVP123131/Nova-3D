# Niebla CPU por bloques independientes

## Cambio

La niebla se sigue calculando después de la geometría y antes del posprocesado retro y del resolve MSAA. Para buffers de al menos 65.536 píxeles y más de un trabajador Rayon, divide los píxeles en bloques independientes de 4.096 y los procesa en paralelo. En imágenes más pequeñas o con un solo trabajador mantiene la ruta serial. La fórmula de mezcla y profundidad no cambia; tampoco ajustes de escena, perfil predeterminado ni shader GPU. No hay dependencia nueva: Rayon ya era dependencia del motor. Los bloques requieren una barrera al terminar: no se garantiza aceleración en todas las máquinas, escenas o cargas, ni se ha ajustado este umbral al i3.

## Corrección

`tests/fog_parallel_reference.rs` compara exactamente RGBA y bits de profundidad con el algoritmo serial anterior en 32×16, 256×256 y 384×288, con 1 y 2 hilos, perspectivas y ortográfica, niebla activa, desactivada e inválida; incluye profundidades negativas, fondo, NaN, infinito, valores variados y alpha. Pasa. 96 capturas generadas durante las mediciones (3 resoluciones × niebla activada/desactivada × 4 pares × 2 versiones × 2 cantidades de hilos) coinciden exactamente para cada escena. Equivalencia sólo en los casos probados. Las tres pruebas de niebla GPU se ejecutaron en llvmpipe; no se modificó el código GPU ni se demuestra paridad general.

## Medición interna

Linux Debian en VM, ejecutables release separados para cada versión, escena fija, sin sombras, bilineal/mipmaps activos, 4 calentamientos y 24 cuadros medidos por bloque. Cuatro pares de procesos AB BA AB BA con la misma configuración de hilos. Se mide render completo, no solo el paso de niebla; pueden intervenir fluctuaciones del sistema. Las cifras son la mediana de las cuatro diferencias pareadas B−A, no FPS:

| Resolución, niebla activa | 2 hilos: Δ tiempo | 1 hilo: Δ tiempo |
|---|---:|---:|
| 128×96 (ruta serial) | −0,018 ms | −0,038 ms |
| 384×288 | −1,867 ms | −0,235 ms |
| 768×576 | −2,466 ms | −1,075 ms |

Con 2 hilos, los deltas individuales en 384×288 fueron −0,465, −2,922, −1,868 y −1,865 ms; 768×576: −3,087, −1,845, −0,776 y −3,285 ms. Los controles con niebla apagada y la ruta de 1 hilo, que no usa el camino paralelo, también variaron; son indicación de ruido y posibles diferencias de compilación. No interpretar las cifras como promesa para el i3, como efecto aislado exacto, ni como rendimiento sostenido. Los logs y capturas están en `nova/documentacion/evidencias-niebla-cpu/`.

## Pruebas

Suite CPU 310 aprobadas, 0 fallidas, 4 ignoradas; suite con GPU 315 aprobadas, 0 fallidas, 37 ignoradas. Tres pruebas GPU de niebla ejecutadas explícitamente en Vulkan llvmpipe software, sin GPU física. Sin prueba en i3, RTX, Windows nativo o macOS después del cambio. En el futuro se deben medir los equipos reales con una sola prueba acumulada, no por cada mejora.
