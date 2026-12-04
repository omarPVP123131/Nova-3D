# Diagnóstico: diferencias puntuales de profundidad en movimiento

## Conclusión

Los píxeles de profundidad divergente detectados en la captura conjunta anterior se explican, **en estas escenas y llvmpipe**, por diferencias de cobertura de un triángulo cercano. Cada backend puede terminar mostrando un objeto diferente en un píxel aunque ambos cubran ese píxel globalmente. No se encontró evidencia de que el readback conjunto haya inventado los valores de profundidad ni de que una tolerancia global de profundidad deba aplicarse. No se modificó código de producción ni se afirma una solución general del rasterizado de bordes.

Las pruebas solo determinan que difieren las máscaras de cobertura de esos triángulos. No determinan si la causa subyacente es redondeo de coordenadas, precisión subpíxel, regla de relleno, la tolerancia de cobertura de CPU u otra etapa. La CPU evalúa funciones de borde en `f32` al centro del píxel y usa `eps = -1e-6` en coordenadas baricéntricas; eso es una observación del código, **no demuestra** que ese epsilon cause las diferencias medidas. Cambiarlo o imponer una regla global sin pruebas adicionales podría alterar grietas, límites compartidos y resultados en otros adaptadores.

## Método

Se reprodujo la escena anterior: plano y dos cubos opacos, 24 posiciones del cubo grande y cámara perspectiva fija, luz ambiente/puntual, niebla y retro de color. Tres tamaños: 320×240, 257×193 y 640×480. Se conserva exactamente la cámara y su relación de aspecto 4:3 en los tres; 257×193 no es exactamente 4:3. Adaptador `llvmpipe (LLVM 19.1.7, 256 bits) | Vulkan | Cpu`, software.

Para cada estado se renderiza primero la escena completa en CPU y con `render_effects_with_depth` GPU; luego cada objeto por separado en ambas rutas. Se infiere el ganador como menor depth normalizado de objetos individuales, sin usar la profundidad ficticia de la API GPU convencional. Para cada píxel **visible en ambas rutas** con diferencia de profundidad >`1e-5`, se vuelven a renderizar todos los triángulos originales uno por uno y se comparan sus máscaras y profundidad. El test de borde observa si hay un vecino no cubierto en la vecindad 3×3 de la máscara del triángulo vencedor. Los triángulos 0:n corresponden al plano, 1:n al cubo móvil y 2:n al cubo pequeño.

La reconstrucción por objetos del depth compuesto coincidió dentro de `1e-6` en todos los píxeles de los 72 cuadros de ambas rutas. En los 22 eventos seleccionados, la reconstrucción del depth a partir de triángulos individuales coincidió exactamente con la salida compuesta observada. Es una comprobación de este método para estas escenas; los empates de profundidad y modificaciones de escena pueden impedir una identificación única en general. El criterio no mide píxeles visibles solo en una ruta ni compara todo el interior de cada triángulo como una prueba general de interpolación.

## Resultados

| Resolución | Eventos de diferencia >1e-5 | Cuadros afectados / 24 | Máximo eventos en un cuadro | Máximo error normalizado | Máximo diferencia de cobertura global / cuadro |
|---|---:|---:|---:|---:|---:|
| 320×240 | 6 | 6 | 1 | 0,0031836033 | 0 |
| 257×193 | 4 | 4 | 1 | 0,0034131408 | 1 |
| 640×480 | 12 | 10 | 2 | 0,0033553243 | 0 |

En los **22 eventos**, el objeto ganador CPU fue distinto del ganador GPU. El triángulo más cercano fue cubierto por una ruta y no por la otra, y el píxel fue de borde según la prueba 3×3 de la máscara que sí lo cubría. El triángulo ganador más lejano estaba cubierto en ambas rutas. En 17 eventos la CPU vio el triángulo cercano y la GPU no; en 5 ocurrió lo contrario. Por tanto, en estos eventos las diferencias de cobertura individual bastan para explicar el cambio de profundidad visible; la tabla no prueba que todos los demás píxeles o escenas se comporten así.

Por ejemplo, en 320×240, estado 9/24, píxel (125,87), la CPU mostró el triángulo `1:9` del cubo (depth 0,99312776); en GPU ese triángulo no cubrió el píxel y apareció el plano (0,9960912). En estado 11/24, píxel (175,79), sucedió lo contrario con el triángulo `1:5`: GPU mostró el cubo (0,9933606), CPU el plano (0,9965441). En el primer caso los colores finales cuantizados de ese píxel coincidieron pese a diferir las profundidades. En 257×193 hubo además hasta un píxel de cobertura global distinta por cuadro: no se incluyen esos píxeles en los 4 eventos de diferencia de depth común.

Se repitió íntegro el diagnóstico: `frames.csv` y `events.csv` fueron idénticos en ambas ejecuciones en este entorno. `visualizaciones/diagnostico-visibilidad.png` muestra recortes nearest ampliados de dos capturas reales de color y las máscaras en blanco de los triángulos aislados; el recuadro rojo marca el mismo píxel. Las máscaras no son capturas de la escena completa. Los CSV y PNG de las seis posiciones afectadas a 320×240 se conservan en el ZIP de evidencia; los eventos de las otras resoluciones se registraron numéricamente.

## Pruebas y límites

Se agregó una regresión CPU que compara la escena completa con la profundidad mínima de objetos independientes, y otra GPU ignorada por defecto que hace lo propio en 24 posiciones, acota diferencias de esta escena e informa diferencias de máscaras; no exige que otros adaptadores reproduzcan exactamente los seis eventos. `cargo test -j1`: 328 aprobadas / 0 fallos / 4 ignoradas; con `--features gpu`: 333 / 0 / 56; con `--no-default-features`: 328 / 0 / 4. Se ejecutaron 23 pruebas GPU ignoradas seleccionadas, incluida la nueva, todas aprobadas en llvmpipe; no se ejecutaron todas las ignoradas. El ejemplo anterior `visualizar_materiales_retro` conserva una advertencia de importación sin usar.

Reproducción: `cargo run --features gpu --example diagnosticar_visibilidad -- DIR`. Después `python3 examples/armar_visibilidad.py DIR SALIDA.png 'NOMBRE ADAPTADOR'` crea la lámina solo si hay eventos adecuados a 320×240; otros adaptadores pueden no reproducir esos eventos. No hay cambios de API, dependencias o rendimiento de producción. No se probó GPU física, ventanas, Metal, DX12 ni equipos del usuario. La coplanaridad inclinada y la textura móvil general siguen pendientes; este diagnóstico no las resuelve. Juego pausado, sin push.
