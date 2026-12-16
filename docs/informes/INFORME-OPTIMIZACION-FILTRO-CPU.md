# Optimización del filtro bilineal en CPU

## Cambio

Se eliminó trabajo repetido al aplicar repeat wrapping en el muestreo bilineal CPU: cada eje se envuelve una sola vez para los cuatro texels vecinos, con ruta rápida para coordenadas comunes y fallback de resto euclidiano. Se mantienen el mismo cálculo de coordenadas, interpolación, mipmaps, cuatro muestras y RGBA. No se cambia la calidad ni los valores predeterminados; el filtro anisotrópico aproximado sigue siendo opcional y requiere mipmaps. No se cambió el shader GPU ni el juego. Ningún perfil se activa automáticamente.

## Comprobación de imagen

`tests/texture_sampling_reference.rs` contrasta exactamente los bits de RGBA con el algoritmo previo de forma determinista: 80.000 coordenadas pseudoaleatorias más límites/repeticiones para dimensiones 1×1, 1×N, N×1, pares e impares. Los 24 PNG de la medición (4 pares × antes/después × 3 casos) fueron idénticos entre cada caso y su referencia. Esto cubre las escenas probadas, no prueba equivalencia general con GPU o todos los programas. Las pruebas CPU/GPU de calidad y controles existentes pasaron en llvmpipe; en los escenarios verificados el error RGB promedio CPU/GPU es 0,0014–0,2150/255 según filtro, posición y ajuste; la media no describe diferencias locales.

## Medición local

Equipo virtual Debian, 2 hilos Rayon, build release para x86-64, escena sintética fija 384×288, sin niebla ni sombras, mipmaps activos. Se construyeron binarios independientes antes/después desde el mismo código de benchmark; 4 procesos por variante en orden AB BA AB BA; cada proceso usó 4 calentamientos y 24 muestras por caso. Cada cifra es la mediana de las 4 diferencias entre las medianas de cada pareja B−A; el porcentaje es la mediana de las diferencias porcentuales pareadas, no FPS. Los resultados contienen ruido y no estiman el i3 real.

| Escena | Δ mediana (ms) | Mediana de Δ porcentual |
|---|---:|---:|
| Nearest con 4 muestras | −0,024 | −0,3 % |
| Bilineal con mipmaps | −1,300 | −13,1 % |
| Bilineal + 4 muestras | −4,945 | −25,1 % |

Deltas individuales bilineal+4: −4,713, −5,177, −3,938, −5,873 ms. Nearest no fue modificado; la variación observada es ruido contextual. Bilineal sin 4 muestras también se beneficia en esta escena. No se prueba ni promete aceleración en todas las texturas, resoluciones o máquinas; no se miden memoria o consumo. Los registros y capturas se guardan en `nova/documentacion/evidencias-filtro-cpu/`. Para repetir, compilar el ejemplo `medir_filtro_cpu` tanto antes como después, y ejecutar los binarios separados con igual entorno y `RAYON_NUM_THREADS=2`; pasar un directorio de salida como argumento. No se requieren GPU ni red.

## Pruebas

Suite CPU 309 aprobadas, 0 fallidas, 4 ignoradas; suite GPU 314 aprobadas, 0 fallidas, 37 ignoradas. Además se ejecutaron 2 pruebas GPU de calidad en Vulkan llvmpipe software, sin GPU física. Se comparó nearest y bilineal, filtro activado/desactivado, dos posiciones y sombras en la escena de calidad. Aún no hay prueba de esta optimización en el i3 del usuario, Windows nativo o macOS; no se han medido tiempos sostenidos. Los cambios CPU se probaron junto a la ruta GPU, sin afirmar paridad general.
