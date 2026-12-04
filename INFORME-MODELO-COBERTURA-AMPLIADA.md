# Evaluación ampliada de un modelo aislado de cobertura

## Resultado y decisión

La hipótesis de cobertura **top-left con vértices de pantalla redondeados a 1/256 de píxel, empate al par**, encaja con las muestras adicionales de llvmpipe y mejora la predicción de los eventos anteriores. Es un **modelo auxiliar** de máscaras/profundidad, no un rasterizador completo ni un cambio en producción. Sus resultados no prueban que la GPU implemente internamente ese modelo ni predicen otras GPU. Por ahora no se modifica el motor: falta probar un prototipo que genere imágenes completas, medirlo frente al CPU real y ampliar adaptadores y escenas.

## Triángulos individuales

Se realizaron 280 configuraciones: dos resoluciones (64×64 y 97×73), proyección ortográfica y perspectiva, siete formas (oblicua, diagonal, pequeña, delgada, horizontal, recortada lateralmente y cruzando el plano cercano), cinco desplazamientos horizontales (−1/1024, 0, +1/1024, +1/256 y +0,25 píxel) y dos sentidos de índices. La cámara no se mueve. En perspectiva los vértices tienen profundidades distintas; en el caso de plano cercano un vértice cruza ese plano. Sin niebla, retro, snapping, textura ni MSAA.

Las máscaras se obtienen de `depth < 1` en las salidas reales de CPU y de la captura real de profundidad GPU; no se utiliza el depth ficticio de la API GPU convencional. Sumando las 280 máscaras, CPU y GPU discrepan en 14 decisiones de píxel, repartidas en 14 configuraciones (máximo 1 por configuración). El modelo top-left sin cuantización también discrepa en 14 decisiones; el cuantizado discrepa en **0** de estos casos. Ambas orientaciones se cuentan como casos separados. El mayor error de depth CPU/GPU en píxeles comunes fue `1,0728836e-6` en este conjunto; el modelo no se usó para ese cálculo.

Ejemplo visual: en el recorte lateral de perspectiva 97×73, desplazamiento −1/1024, píxel (57,29), la captura CPU no lo cubre, la GPU sí, y el modelo también. `visualizaciones/cobertura-ampliada.png` muestra las dos capturas reales y, rotulada aparte, la máscara calculada. Adaptador: `llvmpipe (LLVM 19.1.7, 256 bits) | Vulkan | Cpu`, software, no GPU física.

## Mallas de dos triángulos

Se probaron 96 configuraciones: dos tamaños, ortográfica/perspectiva, tres cuadriláteros (diagonal 45°, inclinada y recorte lateral), cuatro desplazamientos y ambos sentidos de índices. Se capturaron los triángulos por separado, para ver solapamientos y posibles huecos en la unión. La zona interior excluye muestras a distancia ≤1 píxel de cualquier borde exterior continuo del cuadrilátero; así no se cuentan como grietas los cambios legítimos de cobertura del perímetro. En las **233.068 muestras interiores sumadas**, CPU, GPU y modelo cubrieron al menos uno de los dos triángulos: 0 huecos interiores observados para los tres. No se investigó el plano cercano en esta matriz de mallas.

El modelo cuantizado coincidió con las **192 máscaras GPU** de esa matriz. Sumando configuraciones, las máscaras CPU y GPU tuvieron 940 decisiones distintas; las dos máscaras CPU se solaparon en 192 píxeles sumados, GPU y modelo en 0. Estas cifras no son píxeles únicos: se repiten escenas y sentidos. Se añadieron regresiones CPU y GPU para una malla en perspectiva recortada lateralmente y cuatro desplazamientos; examinan una región interior segura. Tres pruebas matemáticas verifican la propiedad del borde compartido, la degeneración por cuantización y el mínimo de profundidad en el modelo aislado.

## Revisión de los 22 eventos de profundidad anteriores

A partir del `events.csv` respaldado en la etapa `a0478ca`, se recrearon los 22 píxeles en sus tres resoluciones y 24 estados originales. Profundidades CPU/GPU se reprodujeron dentro de `1e-7` en todos. Para el triángulo más cercano se volvió a capturar su máscara aislada en ambas rutas y se calculó el modelo: el modelo cuantizado acertó su cobertura GPU en **22/22** eventos; el modelo continuo en 2/22. CPU y GPU seguían discrepan en ese triángulo en los 22.

Calculando el ganador de profundidad del modelo para todos los triángulos de la escena **en esos píxeles**, el modelo cuantizado predijo el mismo objeto ganador que el previamente inferido en GPU en 22/22; la misma identidad de triángulo en 21/22. En el caso restante, los IDs fueron `1:5` frente a `1:11`: mismo cubo, distinto triángulo. La diferencia máxima de la profundidad calculada por el modelo frente a la GPU recreada fue `1,70e-7` en esos 22 puntos. El ID GPU de referencia procede del diagnóstico anterior por triángulos aislados; en esta reproducción se recapturaron la escena completa y el triángulo cercano, no todas las capas GPU. **No se evaluaron todos los píxeles de los cuadros con un render completo modificado**, por lo que no puede afirmarse que se hayan corregido los 22 eventos en el motor ni que el resto de la imagen mejore.

## Qué modela y qué no

El prototipo transforma vértices con la cámara y el clipper CPU existentes, proyecta a pantalla y luego evalúa por píxel en f64 una regla top-left, con o sin redondeo de pantalla a 1/256. Elige el menor depth interpolado de los fragmentos modelados; no modela color, texturas, sombras, niebla, sesgos, MSAA ni las rutinas internas GPU. Usa el **clipper CPU** para los polígonos candidatos, así que la coincidencia en recorte no verifica de forma independiente el algoritmo de clipping GPU. Triángulos minúsculos pueden colapsar al cuantizar y se excluyen del modelo cuando su área se hace cero. Esta posibilidad requiere más pruebas antes de adoptar el algoritmo.

El barrido individual y la repetición de eventos produjeron CSV idénticos en una segunda ejecución en el mismo entorno. La lámina combina capturas de los dos backends con una máscara calculada separada, no una imagen nueva generada por IA.

## Medición limitada

Se midieron solo los dos **modelos auxiliares**, no el renderer de producción: compilación release local con `opt-level=2`, LTO desactivado y 16 codegen units; un calentamiento por variante, cinco parejas alternadas, cuatro posiciones de la escena móvil a 320×240 por muestra. Incluye preparación y consulta de cobertura y depth de todo el cuadro, sin sombreado ni readback GPU. Las diferencias pareadas cuantizado menos continuo fueron −0,390, −0,413, +2,374, +0,042 y −0,147 ms (mediana −0,147 ms por cuatro cuadros). Hay ruido y un valor positivo; no demuestra mejora de velocidad, coste del cambio de rasterizador, FPS ni rendimiento en equipos del usuario. Compilación fuera del cronómetro.

## Pruebas, reproducción y límites

- `cargo test -j1`: 333 aprobadas / 0 fallos / 4 ignoradas. `cargo test -j1 --features gpu`: 338 / 0 / 58. `cargo test -j1 --no-default-features`: 333 / 0 / 4. Se ejecutaron 25 pruebas GPU ignoradas seleccionadas y aprobaron en llvmpipe; no son todas las ignoradas. Permanece la advertencia previa de importación sin usar en `visualizar_materiales_retro`.
- `cargo run --features gpu --example auditar_cobertura_ampliada -- DIR`; `cargo run --features gpu --example auditar_mallas_compartidas -- MALLAS.csv`.
- `cargo run --features gpu --example auditar_eventos_anteriores -- EVENTS.csv SALIDA.csv`: el CSV de entrada está en `capturas-y-datos/events.csv` del respaldo `evidencia-visibilidad-triangulos.zip` del hito anterior. La evidencia de este hito incluye una copia de ese CSV, resultados, registros y PNG.
- `cargo run --release --example medir_modelo_cobertura`; la lámina requiere Pillow y la fuente DejaVu del sistema con `python3 examples/armar_cobertura_ampliada.py DIR SALIDA.png 'ADAPTADOR'` y espera un único píxel RGB distinto en la captura elegida.

Las pruebas no cubren todas las pendientes, tamaños, degradaciones o recortes y el modelo se contrastó con un solo adaptador software. GPU física, ventanas, Windows/macOS nativos y equipos del usuario pendientes. El siguiente paso es construir un prototipo de render completo que no cambie la ruta predeterminada, evaluar imágenes y posibles grietas en todas las escenas, y medir frente al CPU de producción; solo después decidir si procede algún cambio. Juego pausado y sin push.
