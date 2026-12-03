# Revisión: profundidad y texturas en movimiento

## Problema detectado y corrección

La escena original de `e02c83c` insertaba una caja desplazada 1 unidad junto a una caja de ancho 1,4: las dos se intersectaban y sus caras frontales eran coplanares. Había diferencias notorias en la unión en CPU frente a Vulkan/llvmpipe. El resultado de mapas cacheados idénticos a mapas regenerados no demostraba que esa imagen fuera correcta: esa conclusión anterior fue insuficiente.

Independientemente se encontró un error en profundidad de CPU: con tres profundidades idénticas, la interpolación `b0*z0+b1*z1+b2*z2` producía valores ligeramente diferentes porque las coordenadas baricéntricas de f32 no sumaban exactamente 1. Con dos triángulos coplanares sintéticos de profundidad constante, **7.660 píxeles del segundo reemplazaban incorrectamente al primero**. Se interpoló la profundidad con un plano afín anclado en el primer vértice. La prueba pasa ahora con cero píxeles reemplazados en ese caso y comprueba además que un objeto realmente más cercano gana en cualquier orden. No se añadió un epsilon de profundidad que podría ocultar objetos cercanos.

En la escena original, sin cambiar geometría, el error local CPU-vs-llvmpipe del recorte x=60..174 y=145..234 bajó de 1,3115 a 0,3381/255; los píxeles con una diferencia de canal mayor a 12 bajaron de 437 a 67. Todavía se observan algunas marcas en caras coplanares inclinadas; esta corrección **no elimina universalmente el z-fighting**. Diferentes triángulos que representan el mismo plano inclinado pueden producir profundidades ligeramente distintas por redondeo. Igual profundidad exacta no tiene una prioridad general garantizada entre backends; evitar geometría coplanar, separar superficies o emplear un mecanismo explícito de orden/bias adecuado. No se implementó ni se promete tal mecanismo aquí.

La nueva escena de inserción conserva solapamiento en pantalla pero separa las cajas 0,2 unidades en profundidad entre sus superficies: no se intersecan. La caja insertada está detrás y debe quedar parcialmente oculta en ambas rutas. La caja en movimiento se acerca al observador (z=0,3 en lugar de -4) para que se aprecie su textura; recorre 1,2 unidades. Esto cambia la escena de demostración; no es una comparación de rendimiento antes/después ni un intento de ocultar el caso original, que se conserva con sus dos versiones en la imagen de diagnóstico y en el respaldo.

## Movimiento y textura

Con un patrón de textura propio de alto contraste, una caja de delante se desplaza en 24 posiciones con y sin mipmaps, y otra permanece detrás. En CPU y llvmpipe se invirtió el orden de dibujo en cada caso: las imágenes por ruta fueron idénticas a su inversión, y ambas cajas fueron visibles. Para 48 casos, el peor error promedio RGB de un recorte central fue 1,2347/255; el test también limita los píxeles con errores altos y exige un número mínimo de píxeles de cada objeto. Los mipmaps estaban activos en las nuevas capturas del pasillo. Otra prueba existente comparó los filtros nearest y bilineal con y sin mipmaps en dos posiciones de cámara.

La prueba no confirma que *todas* las texturas en movimiento estén corregidas: por ahora no se ha aislado una falla de interpolación UV distinta del problema de profundidad ni demostrado estabilidad temporal universal. Para descartar pérdida de colores de GIF se generó un APNG RGB: sus 46 recortes fueron comparados píxel por píxel con los PNG originales ampliados por vecino más cercano; todos coincidieron. El GIF sigue usando una paleta limitada y puede alterar colores. Las animaciones son fotogramas renderizados, 120 ms por imagen; no son una medición de FPS ni una grabación en vivo.

## Evidencia nueva

En `nova/visualizaciones/pulido-dinamico/`:
- `objeto-detalle-apng.png`: APNG sin pérdida, recorte fijo 3x de CPU y llvmpipe; `objeto-detalle.gif` es alternativa con paleta limitada.
- `objeto.gif` y `objeto-antes-despues.png`: movimiento en la escena de pasillo.
- `insertar.gif` y `insertar-antes-despues.png`: oclusión con cajas separadas en profundidad.
- `profundidad-antes-despues.png`: misma geometría coplanar original, antes y después de cambiar el rasterizador, con marcas remanentes visibles. No confundir con escena corregida de inserción.
- `luz.gif`, `luz-antes-despues.png` y `resultados.csv`: prueba con luz; 72 estados por ruta comparados con regeneración de mapas de sombras, sin diferencias RGB dentro de cada ruta en esta ejecución.

Todas las capturas son 384×288 (el detalle es un recorte ampliado); niebla, dos sombras 192×192 PCF3, mipmaps bilineales y cámara fija. GPU es llvmpipe, Vulkan software en Debian, no GPU física.

## Pruebas y regresiones

- `cargo test -j1 --lib --tests`: 313 aprobadas, 0 fallos, 4 ignoradas.
- `cargo test -j1 --features gpu --lib --tests`: 318 aprobadas, 0 fallos, 38 ignoradas.
- Pruebas GPU ignoradas ejecutadas explícitamente en llvmpipe: movimiento/oclusiones 1, mipmaps 1 y sombras dinámicas 3, todas aprobadas.
- En la prueba visual de referencia `showcase` a 256×192, 9 píxeles RGB cambiaron (máximo 50/255, media global 0,00296/255); se revisaron antes de actualizar su hash. La suite inicial falló por el hash anterior, se revisó antes/después y se actualizó deliberadamente.
- El caso sintético de profundidad constante falló antes de la corrección (7.660 píxeles), y pasó después.

Sin pruebas en GPU física ni ejecución en Windows o macOS en este hito. No se midió impacto de rendimiento antes/después; los FPS anteriores no deben extrapolarse. No se cambió el readback ficticio de profundidad GPU. No se modificó el juego.

## Reproducir

```sh
cargo test --test profundidad_dinamica
cargo test --features gpu --test gpu_movimiento_occlusion -- --ignored --test-threads=1 --nocapture
cargo run --release --features gpu --example visualizar_acciones -- /tmp/nova-pulido
python3 examples/armar_acciones.py /tmp/nova-pulido /tmp/nova-visuales
```

El comparador histórico `examples/revisar_profundidad.py` requiere dos carpetas generadas con la geometría de `e02c83c`, antes y después del cambio de rasterizador. Los originales, registros y bundle del hito se respaldan por separado; no incluyen claves privadas. Pillow solo se usa para las visualizaciones, no añade dependencia al motor.
