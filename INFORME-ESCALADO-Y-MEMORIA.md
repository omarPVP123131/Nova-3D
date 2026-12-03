# Escalado de objetos, descarte y memoria

## Qué se hizo

La ruta CPU **ya tenía** descarte de objetos por frustum de cámara, activo por defecto; no se añadió como función nueva. Se creó un banco de pruebas reproducible y una prueba de regresión que compara descarte activado/desactivado con 15, 79 y 271 objetos, en un corredor o claramente fuera de cámara; RGBA y profundidad CPU coinciden exactamente en estos casos tanto sin sombras como con dos mapas ya generados. Esto no demuestra corrección para todas las escenas, modos retro, frustums o formas de generar sombras. La ruta GPU sigue activa, no se alteró y no aplica este descarte CPU. La generación de sombras usa su propia cámara de luz, no se filtran sus casters con la cámara principal en este trabajo.

Se probó y **rechazó** un candidato que extraía los planos del frustum una sola vez por render en vez de por objeto: en estas escenas no mostró mejora estable. Se restauró la implementación original, sin modificación de rendimiento en el motor. El parche exacto, conservado solo como evidencia en `nova/documentacion/evidencias-escalado/candidato-rechazado.patch`, permite reconstruirlo. No hay dependencias nuevas ni reducción de calidad.

## Entorno

VM Debian x86-64, 2 CPU lógicas disponibles, procesador virtual Intel Xeon anunciado a 2,60 GHz, 1,9 GiB de RAM total visible y sin swap. Vulkan seleccionó **llvmpipe LLVM 19.1.7, tipo CPU**; no hay GPU física medida en este entorno. Menos RAM o menos CPU lógicas que el i3 del usuario no implica que el rendimiento por núcleo, la virtualización o los controladores sean equivalentes. No se puede garantizar que los resultados se repitan en Mint, Windows, macOS o una GPU real.

## Escalado y descarte existente

Release, cámara fija, 384×288, dos hilos Rayon, bilineal nivel 0, sin niebla ni sombras. Escena base 15 objetos/150 triángulos; se agregan cubos: 271/3.222 o 1.039/12.438. En la variante «fuera» están a x≈1000; en «corredor» pueden quedar visibles, ocluidos o alejados. Son escenas sintéticas y el total de objetos no equivale a objetos visibles.

Cuatro pares de procesos, orden sin/con, con/sin, sin/con, con/sin; cuatro calentamientos y 64 cuadros temporizados por proceso. Las cifras en la última columna son la mediana de las diferencias pareadas (activado − desactivado), no la diferencia de medianas de columna. Se mide render a memoria, sin presentación ni generación de sombras:

| Escena | Descarte apagado, ms | Descarte activo, ms | Diferencia pareada mediana |
|---|---:|---:|---:|
| 15 objetos, base | 5,247 | 5,241 | −0,022 ms |
| 271, 256 fuera de cámara | 5,626 | 5,257 | −0,361 ms |
| 1.039, 1.024 fuera de cámara | 6,859 | 5,397 | −1,476 ms |
| 271, corredor | 7,569 | 7,580 | +0,006 ms |

Las 32 capturas correspondientes son idénticas dentro de cada escena. Para corredor, la diferencia no permite afirmar ni mejora ni regresión. El descarte no elimina el trabajo de calcular la caja de cada objeto; el coste depende de la geometría, posición y render. No generalizar a una escena de juego.

## Ruta GPU en software

Dos procesos por caso, 32 cuadros cada uno; Vulkan/llvmpipe con lectura síncrona a CPU, por lo que no es el coste de una GPU física ni FPS de presentación. Medianas de los dos procesos: 15 objetos 3,773 ms; 79 en corredor 4,607 ms; 271 en corredor 5,315 ms; 271 con 256 fuera 3,868 ms. El descarte de cámara CPU no se aplica a esta ruta. Estas pruebas no aíslan cada coste ni sustituyen una comparación en hardware real. Capturas de los dos procesos coinciden por caso; entre CPU y GPU no se exige igualdad exacta.

## Memoria y repetición

En procesos independientes con la escena de 79 objetos, sin sombras/niebla, se renderizaron **12.000 cuadros** tras cuatro de calentamiento: CPU 88,8 s, llvmpipe 63,9 s de ejecución total incluyendo preparación. Se lee `VmRSS` de `/proc/self/status` cada 100 cuadros, por tanto se reporta memoria residente del proceso completo, no VRAM. Tras calentamiento/100 cuadros/12.000 cuadros: CPU 4.736/5.844/5.844 KiB; llvmpipe 119.408/120.368/120.368 KiB. Las 120 muestras tomadas desde el cuadro 100 fueron constantes para cada proceso. Esto no prueba ausencia de fugas, estabilidad durante horas, carga/descarga de escenas, crecimiento entre muestras, VRAM ni el consumo de un juego completo. Medianas CPU 6,817 ms y llvmpipe 4,827 ms; p90 7,936 y 6,521 ms respectivamente. Sin presentación, sincronización de pantalla ni actividad de juego.

## Candidato rechazado

Cuatro pares A/B/ B/A para seis escenas, 32 cuadros por proceso; cambio B en CPU únicamente. Mediana de las cuatro diferencias B−A: 15 base −0,338 ms, 79 fuera +0,033, 271 fuera +0,027, 1.039 fuera +0,031, 79 corredor −0,006 y 271 corredor −0,056 ms. Hubo ruido y signos mixtos; la diferencia en base 15 no muestra el patrón esperado al aumentar el número de objetos. Las capturas A/B son idénticas en cada caso. Se descartó el cambio en vez de declararlo una mejora. La prueba de larga duración final usa la implementación original, no el candidato.

## Reproducción y validación

- `cargo build --release --features gpu --example medir_escalado`; también compila y funciona para CPU sin `gpu`.
- `RAYON_NUM_THREADS=2 python3 examples/comparar_descarte.py RUTA_BINARIO DIRECTORIO_VACIO` ejecuta 32 procesos secuenciales. `examples/comparar_escalado.py BASE CANDIDATO DIRECTORIO_VACIO` reproduce los pares y la comparación GPU; reconstruir el candidato a partir del parche archivado sobre `5cb2850` y el mismo ejemplo, sin modificar el historial.
- Larga duración: `medir_escalado cpu on visible 64 12000 cpu.png` y `medir_escalado gpu on visible 64 12000 gpu.png`; el segundo requiere el feature `gpu` y un adaptador compatible. En Linux se empleó `VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json`, `XDG_RUNTIME_DIR=/tmp` y `RAYON_NUM_THREADS=2`. Otros sistemas no exponen `VmRSS`; el ejemplo informa `None` sin fallar.
- Suite CPU: 312 aprobadas, 0 fallidas, 4 ignoradas; suite GPU 317 aprobadas, 0 fallidas, 37 ignoradas. Se ejecutaron aparte 3 pruebas GPU de sombras dinámicas PCF1/3/5 sobre llvmpipe. Las suites se ejecutaron antes de ampliar únicamente el límite de cuadros del ejemplo de 3.000 a 15.000; después se compiló y ejecutó el ejemplo final en ambas rutas.
- Evidencia y registros: `nova/documentacion/evidencias-escalado/`. Imagen CPU de 271 objetos, sin sombras ni niebla: `nova/visualizaciones/escalado-271-objetos-cpu.png`. No hay demo nueva para el usuario; la V3 sigue sin las optimizaciones posteriores. El juego permanece en pausa.
