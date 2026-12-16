# Optimización de muestreo de sombras CPU y escena con más objetos

## Cambio

En el muestreo CPU del mapa de sombras, para PCF 1×1 y para las regiones interiores de PCF 3×3 y 5×5, se evita aplicar clamp por separado a cada muestra y se especializa el bucle. Los bordes y tamaños inusuales mantienen el algoritmo previo. Se conservan cantidad, orden y comparaciones de muestras, bias, oscuridad y fórmula; no cambia la calidad ni las opciones. El mismo camino sirve tanto a sombras legacy como por luz. La generación, caché e invalidación de mapas no cambian. No se ha optimizado ni modificado el shader GPU.

## Corrección

Se contrastó cada resultado como bits f32 contra el espejo del algoritmo previo/WGSL, con cinco tamaños de mapa, PCF 0, 1, 2, 3, 5 y 7, bordes, esquinas, fuera del frustum y 150.000 posiciones pseudoaleatorias. Esas comparaciones incluyen las rutas especializadas y el fallback. Para las dos escenas temporizadas, las 80 capturas PNG de 5 casos, 4 pares y 2 versiones fueron idénticas por caso. La prueba GPU explícita comparó sombras dinámicas PCF 1, 3 y 5, tanto mapas GPU generados como mapas CPU subidos, en tres posiciones, sobre Vulkan llvmpipe; la diferencia RGB media fue entre 0 y 0,0030/255 en mapas generados. No garantiza paridad general ni ausencia de errores locales.

## Rendimiento local

VM Debian x86-64, 2 hilos Rayon; dos ejecutables release independientes, cámara fija 384×288, mipmaps bilineales, niebla apagada; dos mapas de profundidad 192×192 ya calculados. Se mide render completo **sin generar ni actualizar mapas**, no FPS de presentación. Cuatro pares de procesos en orden AB BA AB BA, cuatro calentamientos y 24 muestras por caso. Datos de una ejecución corta y con ruido: cada cifra es la mediana de cuatro diferencias pareadas entre medianas B−A.

| Escena | Dos sombras PCF3 | Dos sombras PCF5 |
|---|---:|---:|
| 15 objetos / 150 triángulos | −0,373 ms (−3,2 %) | −1,142 ms (−8,8 %) |
| 79 objetos / 918 triángulos | −0,821 ms (−5,5 %) | −2,539 ms (−14,1 %) |

Algunos pares individuales mostraron una regresión; por ejemplo PCF3 con 15 objetos varió de −3,046 a +0,108 ms, y el control sin sombras también varió. No se garantiza aceleración universal, estabilidad sostenida ni predicción para el i3. En la versión nueva, la mediana entre medianas de 4 procesos con dos sombras PCF3 fue 11,161 ms para 15 objetos y 14,479 ms para 79; cambia también la visibilidad y oclusión, por lo que no aísla el costo de cada objeto. Los 64 objetos adicionales son copias pequeñas situadas en el corredor; no representan todas las cargas de un juego.

## Memoria

En los mismos procesos CPU, `getrusage(RUSAGE_CHILDREN).ru_maxrss` informó picos residentes totales entre 11.128 y 11.276 KiB. Es el máximo del proceso completo, incluye aplicación, dos mapas, generación inicial de recursos y escritura PNG; no es memoria por objeto, VRAM, consumo en Windows ni un máximo de un juego. En esta escena la diferencia entre 15 y 79 objetos queda dentro de esa dispersión/granularidad; no demuestra que añadir objetos sea gratis. No se midió memoria de GPU ni cargas sostenidas.

## Pruebas y límites

- Suite CPU 311 aprobadas, 0 fallidas, 4 ignoradas; suite GPU 316 aprobadas, 0 fallidas, 37 ignoradas. La extensión del test dinámico para PCF5 se ejecutó después de las suites.
- Se ejecutaron explícitamente 3 pruebas GPU por luz, 3 de sombras dinámicas y 1 de caché en llvmpipe software. No hubo GPU física ni pruebas nuevas en los equipos del usuario, Windows nativo o macOS.
- El motor conserva ambos modos de sombras; sombras puntuales con mapa de perspectiva no cubren 360 grados. El juego sigue pausado. Informes y capturas están en `nova/documentacion/evidencias-opt-sombras-cpu/`; la imagen de 79 objetos es `nova/visualizaciones/sombras-79-objetos-cpu.png`.
- No se creó una nueva demo para el usuario: se espera acumular más avances antes de una medición conjunta en sus equipos.
