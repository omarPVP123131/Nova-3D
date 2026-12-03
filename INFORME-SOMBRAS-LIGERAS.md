# Sombras ligeras y diagnóstico V3

## Objetivo

Evaluar opciones más baratas sin reemplazar las sombras previas, sin eliminar niebla ni modificar el juego. Las pruebas V2 en el i3 con Mint midieron por separado filtro, niebla, sombras y caché; wgpu seleccionó llvmpipe (software en CPU). El inventario no demuestra que no exista GPU física.

## API y comportamiento

`light_shadows::lightweight_shadow_specs(&specs)` devuelve nuevos descriptores: toma **la primera luz priorizada por el llamador**, cambia el mapa a 128×128 y el PCF a 1, y descarta el segundo mapa. Las demás luces permanecen en la escena y siguen iluminando, pero dejan de tener sombra por mapa en este modo. Conserva proyección, índice, bias y oscuridad. No cambia los descriptores originales, ni la selección CPU/GPU, niebla, filtro o caché. Devuelve vacío si no se le dan mapas; las reglas de validación y actualización siguen vigentes. Escoger qué luz priorizar es responsabilidad del llamador. No aumenta la cobertura de sombras puntuales, que no cubren 360°. No se aplica automáticamente: es un candidato optativo, no un perfil general ya decidido.

PCF1 produce bordes más duros; reducir resolución o eliminar un mapa modifica la imagen. La caché debe actualizarse con las vistas correctas tras cambiar geometría, luz, proyección o tamaño; cambiar PCF no exige regenerar profundidad. El filtro de suelo 4 muestras sigue siendo independiente y desactivado en la configuración inicial de la demo. Niebla y ruta de render también siguen siendo independientes.

## Comparación automatizada V3

La demo conserva las pruebas V2 y añade tres comparaciones estáticas, con cámara fija y luz idéntica, niebla y filtro apagados, sombras cacheadas y bilineal con mipmaps activos. Referencia A: dos mapas 192×192 PCF3. Alternativas B, de una en una:

1. Dos mapas 192×192 PCF1 (aislar el muestreo).
2. Dos mapas 96×96 PCF3 (aislar resolución).
3. Una sombra 128×128 PCF1 (candidato ligero combinado).

Cada alternativa se mide con cuatro pares en orden AB BA AB BA, tres calentamientos tras cada cambio y 12 muestras por bloque, con mediana, p90, diferencias por pareja y mapas regenerados/reutilizados. Mide actualización, render y, en wgpu, lectura síncrona: no mide presentación ni FPS de un juego. Los mapas están calientes durante muestras temporizadas; estas comparaciones no miden costo de regeneración en movimiento ni consumo de memoria. Capturas PNG idénticas en cámara, medidas de diferencia RGB y comparación del resultado cacheado contra regeneración forzada por variante. La escena visual interactiva conserva su configuración anterior, y L alterna el candidato con la normal; B, N, S, C y F siguen funcionando por separado. La interacción no modifica el informe ya creado.

El reporte incluye información del equipo; no transmite datos. El inventario solo registra presencia de las variables WGPU, pero **un mensaje de error del backend puede incluir el valor de una variable**, por lo que se debe poder revisar el ZIP antes de compartirlo. Un error capturable en GPU genera informe CPU; no se garantiza recuperación ante abortos nativos o imposibilidad de escribir. El programa no prueba cada adaptador inventariado, ni selecciona automáticamente el perfil.

## Evidencia local

En una VM Debian x86-64 de 2 hilos, con Vulkan llvmpipe Mesa 25.0.7 (software, **no GPU física**), una ejecución de prueba produjo las siguientes medianas pareadas de cambio B−A, en milisegundos por cuadro:

| Variante | CPU motor | wgpu/llvmpipe |
|---|---:|---:|
| Dos 192 PCF1 | −1,080 | −2,731 |
| Dos 96 PCF3 | −0,136 | −0,454 |
| Una 128 PCF1 | −2,118 | −3,295 |

Solo una ejecución corta, en otra máquina: no predice el i3 ni la RTX. La variante 96 mostró variación de signo entre parejas, así que no se demuestra una mejora estable. Con una sombra desaparece la sombra de la segunda luz: diferencia visual claramente apreciable en la pared. PCF1 mantiene ambas sombras pero endurece bordes. La comparación completa fija está en `nova/visualizaciones/comparacion-sombras-v3-llvmpipe.png`; no sustituye revisión en el equipo objetivo. Para las tres variantes, en esta escena las capturas cacheadas y forzadas fueron idénticas en CPU y llvmpipe; no se garantiza paridad general.

## Pruebas y límites

- Suite CPU: 308 aprobadas, 0 fallidas, 4 ignoradas; GPU: 313 aprobadas, 0 fallidas, 37 ignoradas.
- Prueba GPU de caché existente: 1 aprobada; nueva prueba GPU de candidato ligero: 1 aprobada, ambas ejecutadas explícitamente con llvmpipe.
- Paquetes extraídos y ejecutados: Linux con Xvfb/llvmpipe; Windows compilado cruzado y ejecutado bajo Wine, no Windows nativo. ZIP íntegros, 22 capturas y 48 bloques adicionales de sombras con 12 muestras cada uno. En Wine la identificación gráfica anunciada es emulada y no prueba una NVIDIA física.
- Sin adaptador seleccionable se produjo informe CPU y error GPU recuperable. Fallos de driver que abortan no garantizan informe.
- Linux x86-64 usa símbolo glibc máximo 2.34. Windows es x86-64 y no está firmado. No se probó macOS, GPU física, presentación nativa por GPU, VRAM, ni estabilidad prolongada. No afirmar rendimiento del i3 o RTX hasta ejecutar V3 allí.

Los tiempos de V2 son anteriores y no deben combinarse matemáticamente con V3. Se recomienda comparar primero PCF1 con ambas sombras frente a la opción de una sombra y dejar la elección final para el aspecto y mediciones reales.
- En Linux/Xvfb se verificaron los controles L, N, S, C, F, B y Escape; no se pudo abrir la carpeta automáticamente por ausencia de gestor de archivos en el entorno, pero el ZIP se guardó. El primer intento de inyección de teclas X11 fue inconcluso; al mantener cada tecla presionada se observó cada cambio y el cierre correcto.
