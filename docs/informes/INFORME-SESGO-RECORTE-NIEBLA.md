# Validación del sesgo de profundidad: recorte y niebla

## Resultado

Se amplió la cobertura del ajuste opcional `Material.depth_bias` existente. **No se modificó código de producción**: en las escenas probadas, CPU y Vulkan/llvmpipe se comportaron de forma comparable. Es una validación localizada, no una garantía general de paridad, ni elimina el z-fighting coplanar cuando el sesgo está desactivado. Los problemas generales de textura móvil siguen abiertos.

El ajuste cambia la profundidad normalizada **antes del recorte de cámara**. Por ello una superficie cerca del plano cercano puede desaparecer si el sesgo es negativo; cerca del plano lejano puede desaparecer si es positivo. No es un defecto de la prueba: es parte del comportamiento documentado y demuestra por qué debe activarse solo intencionalmente. También afecta la niebla calculada a partir de esa profundidad. Los pases de profundidad para mapas de sombra ignoran el sesgo de cámara.

## Escenas y resultados visuales

Escena sintética determinista de 256×192: cámara fija en origen, un triángulo inclinado con textura procedimental, luz ambiente, proyección perspectiva u ortográfica y planos cerca/lejos en 2 y 8 unidades de vista. La geometría cambia en profundidad durante 24 estados (las posiciones horizontales proyectadas se mantienen constantes). Para forzar el cruce se sitúan vértices alrededor del plano cercano o lejano en profundidad normalizada, y se comparan sesgos **−0,001, 0 y +0,001**, límites máximos de la API. Son valores exagerados para hacer visible el efecto, no recomendaciones de uso.

Se renderizaron 2 proyecciones × 2 planos × 3 sesgos × niebla encendida/apagada × 24 estados = **576 pares CPU/GPU**. El adaptador fue `llvmpipe (LLVM 19.1.7, 256 bits) | Vulkan | Cpu`: GPU por software, no física. El fondo es negro y ambas texturas son no negras, de modo que la cobertura se mide mediante color; no se usa la profundidad ficticia del framebuffer devuelto por GPU.

- En los 24 estados de cada proyección y plano, con niebla activada, el área visible aumentó estrictamente con sesgo creciente en el plano cercano, y disminuyó estrictamente en el lejano, en ambas rutas.
- En el estado 13/24, plano lejano de perspectiva, CPU mostró 11.338, 5.976 y 1.110 píxeles visibles para sesgos −0,001, 0 y +0,001; GPU mostró 11.338, 5.976 y 1.109.
- En los 576 pares, la mediana de píxeles con cobertura diferente fue 0 y el máximo 1. La media RGB de cuadro completo tuvo mediana 0 y máximo 0,003323/255; la media sobre píxeles cubiertos por ambas rutas tuvo máximo 0,004547/255. Máximo de píxeles con diferencia de algún canal >24: 1 por cuadro. Pueden quedar diferencias de borde y muestreo.
- En un control CPU de perspectiva, recorte lejano y estado 13/24, 1.110 píxeles visibles en ambos sesgos mantuvieron el mismo color sin niebla; todos cambiaron de color al comparar con niebla, con diferencia máxima de 1/255 entre sesgos. Se verificó que la diferencia entre las profundidades almacenadas es aproximadamente 0,002. Es una comprobación de la influencia del sesgo sobre niebla en ese caso, no un desplazamiento universal en unidades de mundo.

`visualizaciones/sesgo-recorte/` contiene cuatro animaciones: perspectiva/ortográfica, cercano/lejano. Cada una muestra CPU arriba y GPU software abajo, columnas de sesgo, con niebla activada y cámara fija. El APNG RGB fue verificado cuadro por cuadro; el GIF usa paleta limitada. Capturas y CSV originales están en el ZIP de evidencias. Como los planos de recorte se fuerzan deliberadamente cerca de la superficie, ver que partes desaparecen es esperable.

## Pruebas adicionales

- En CPU se comprueba la dirección del cambio de cobertura, que la niebla modifica realmente geometría visible y que `RenderMode::Depth` devuelve el mismo color y valores de profundidad con sesgos de cámara −0,001, 0 y +0,001, incluso al recortar.
- En CPU y GPU se comparan valores NaN, ±infinito y valores fuera de rango contra su valor efectivo normalizado; se verifican los cuadros y en CPU también la profundidad almacenada.
- Se generaron mapas de profundidad GPU usando la matriz de la cámara de esta escena como matriz de luz, con y sin sesgo: los datos fueron idénticos en cada proyección y plano. Se comprobó que los mapas no estaban vacíos: 6.772 píxeles de profundidad para el cercano y 5.976 para el lejano. Es una prueba del pase de profundidad, no de todas las sombras de una escena iluminada. Las regresiones de sombras existentes también se ejecutaron.
- El test GPU de paridad comprueba 168 combinaciones de proyección, plano, sesgo, niebla y estado con umbrales de error de escena. Las 576 parejas mencionadas arriba son capturas medidas, no 576 tests independientes.

## Validación final y límites

`cargo test -j1`: **327 aprobadas, 0 fallos, 4 ignoradas**. `cargo test -j1 --features gpu`: **332 aprobadas, 0 fallos, 47 ignoradas**. `cargo test -j1 --no-default-features`: **327/0/4**. Se ejecutaron 9 pruebas GPU ignoradas seleccionadas (incluidas 2 nuevas), todas aprobadas en llvmpipe. No se ejecutaron todas las ignoradas; el ejemplo preexistente `visualizar_materiales_retro` muestra una advertencia de importación sin usar con la feature GPU.

Reproducción: `cargo run --release --features gpu --example diagnosticar_sesgo_recorte -- DIRECTORIO`, después `python3 examples/armar_sesgo_recorte.py DIRECTORIO SALIDA`. No hay dependencias nuevas ni medición de rendimiento porque no se cambió el renderizador. Sin GPU física, ventanas reales, Windows/macOS nativos ni pruebas en equipos del usuario; no se han cubierto todas las proyecciones, geometrías, transparencias o combinaciones de efectos. Juego pausado, sin push.
