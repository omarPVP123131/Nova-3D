# Contador de FPS de render y prueba dinámica

## Qué se incorporó

El diagnóstico V4 escribe `fps_render_avg`, `fps_render_min` y `fps_render_max`, además de los tiempos por cuadro en milisegundos, para cada bloque de CPU y del backend gráfico disponible. Las tres fases de la secuencia dinámica también tienen sus estadísticas y muestras. La ventana interactiva muestra en su título el **FPS de render aproximado del último cuadro**; el informe automático se crea antes de la interacción y recoge las pruebas automatizadas, no una sesión interactiva posterior.

Definiciones: promedio = número de cuadros / suma de sus tiempos de render; mínimo = inverso del tiempo del cuadro más lento; máximo = inverso del más rápido. Un tiempo de cero, no finito o una lista vacía producen `no_disponible`, no infinito. Los extremos de un solo cuadro son sensibles a ruido; conservar ms y p90 para interpretar. Las muestras existentes de efectos/sombras constan de solo 12 cuadros por bloque. Los números son **FPS equivalentes de capacidad de render**, no FPS presentados en pantalla: no incluyen espera de ventana, vsync, simulación de juego ni presentación. La GPU incluye lectura síncrona y actualización de sombras. La demo interactiva limita por diseño la producción de imágenes con una espera y la ventana a 30 actualizaciones/s; no confundir el contador de render con la frecuencia visual efectiva.

Se añadió una secuencia reproducible por cada ruta: luz móvil, objeto móvil y agregados/remociones de una copia de objeto en RAM. Cámara fija 384×288, niebla, mipmaps bilineales y dos mapas 192 PCF3 con caché. La carga/descarga es inserción/remoción de un objeto ya construido; **no** prueba carga de archivos ni liberación de texturas de disco. Transformar y modificar la lista se hace antes del tiempo medido; FPS incluye actualización de caché y render, no esas operaciones. Cinco controles por ruta comparan imagen cacheada con regeneración forzada; se ejecutan fuera de las muestras cronometradas. `--estres` amplía la secuencia de 40 a 400 cuadros por fase y recopila memoria residente en Linux cada 100 cuadros. El modo normal también anota al cierre de cada fase. No depende de red ni transmite informes.

`examples/verificar_informe_fps.py INFORME-NOVA.zip` verifica de manera independiente las fórmulas contra las muestras guardadas y muestra el estado de cada backend. El informe puede contener datos de hardware y errores de driver: revisar antes de compartir.

## Resultado local, una ejecución

Debian 13 x86-64 virtual, 2 hilos Rayon; **llvmpipe Vulkan/CPU**, sin GPU física. `--headless --estres`, 1.200 renders por ruta, 400 por fase, prueba sintética de 15 o 16 objetos. Números FPS equivalentes, no presentación:

| Fase | CPU promedio / mínimo / máximo | wgpu llvmpipe promedio / mínimo / máximo |
|---|---:|---:|
| Luz móvil | 74,72 / 34,28 / 84,46 | 108,06 / 46,49 / 119,23 |
| Objeto móvil | 69,34 / 33,30 / 76,73 | 102,81 / 54,95 / 114,03 |
| Agregar/quitar objeto | 75,69 / 37,90 / 85,98 | 106,75 / 48,28 / 124,63 |

Por fase y por ruta: luz móvil regeneró 399 mapas y reutilizó 401; objeto móvil regeneró 799 y reutilizó 1; agregar/quitar 20 veces cada operación regeneró 80 y reutilizó 720. Cada cuadro usa dos mapas; los controles forzados no cuentan en esos totales. Los cinco controles por ruta fueron idénticos en RGB en esta ejecución; no garantiza paridad general ni todas las escenas. No se diseñó un experimento pareado de rendimiento de caché aquí, así que no se infiere ahorro en movimiento.

RSS de todo el proceso: CPU 11.840 KiB antes de la secuencia y 12.364 KiB al final; wgpu en el **mismo proceso después de CPU** 139.856 KiB al principio y al final. Cada una de las 12 muestras cada 100 cuadros fue constante desde el cuadro 100 (12.364 y 139.856 KiB respectivamente). No es VRAM ni un experimento de muchas horas; no prueba ausencia de fugas. No es válido comparar ambas cifras como si fueran procesos aislados.

## Validación y limitaciones

- Pruebas de fórmulas y valores inválidos: 2 aprobadas. Suites finales CPU 314/0/4, GPU 319/0/37. Tres pruebas de sombras GPU ejecutadas explícitamente en llvmpipe: 3/0/0.
- Informe final, modo de estrés: integridad ZIP verificada y 130 registros de FPS comprobados contra sus muestras. Fallback sin adaptador GPU: informe CPU correcto y estado GPU de error explícito; 65 registros verificados.
- Ventana Linux en Xvfb/llvmpipe: se observó el título con FPS de render y Escape cerró con estado 0. No se probó una ventana GPU nativa, Windows ni macOS. La compilación de este hito no se distribuye como paquete final; V3 anterior no tiene estos cambios.
- Se preservan CPU/GPU y ajustes existentes; no se agregó dependencia. No se ha medido FPS de presentación, estabilidad de juego ni VRAM. No extrapolar números al i3 ni a la RTX.

## Ejecución

```sh
cargo run --release --features gpu --example diagnostico_equipo -- --headless --output=SALIDA
# Opcional: 400 muestras por fase en vez de 40
cargo run --release --features gpu --example diagnostico_equipo -- --headless --estres --output=SALIDA
python3 examples/verificar_informe_fps.py SALIDA/INFORME-NOVA-...zip
```

Sin `--headless` se intenta mostrar la ventana y, si no puede abrirse, se genera el informe sin ventana. El paquete redistribuible para Windows/Linux se preparará al acumular más avances; estas instrucciones son para desarrollo, no se solicita que el usuario compile o ejecute ahora.
