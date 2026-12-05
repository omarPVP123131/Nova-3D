# Demo técnica de Nova 3D — caminar e interactuar

Ejemplo de integración del **motor**, no un juego terminado ni una dirección creativa aprobada. Sala procedural de prueba 320×240 (ventana 640×480, escala 2×), sin sombras, niebla ni efecto retro especial; el audio de interacción es opcional. Cámara sin balanceo. Objetivo: moverse, verificar paredes/cajas, mirar al panel y activar/desactivar su color. Ruta CPU y ruta GPU con escena y lógica compartidas.

## Ejecutar desde la carpeta del motor

Requisitos: Rust y Cargo compatibles con `Cargo.lock`, compilador C y bibliotecas que requiera `minifb` en el sistema, sesión de escritorio gráfica; la primera compilación descarga dependencias. En equipos de 4 GB cerrar otras aplicaciones y usar compilación serial `-j1`. No requiere copiar ni alterar el repo de juego.

```bash
# CPU software, opción más simple para empezar
cargo run --locked -j1 --release --example demo_tecnica_mvp

# GPU compatible; se muestra el nombre, API y tipo de adaptador en la terminal
cargo run --locked -j1 --release --features gpu --example demo_tecnica_mvp -- --gpu
```

El ejecutable se construye localmente; no se incluye un binario multiplataforma en este paquete. La compilación inicial puede tardar. Si GPU falla por falta de adaptador o driver, iniciar **manualmente** la variante CPU: no hay fallback automático. En GPU la escena se renderiza offscreen y se lee de vuelta a CPU antes de presentarse en `minifb`; esto simplifica la prueba pero puede ser lento y no representa el rendimiento de presentación GPU directa.

Controles: **W/A/S/D** para caminar; **flechas** o **mantener clic izquierdo y arrastrar** para mirar; acercarse al panel y mirar hacia él hasta que la cruz se ponga verde; **E** cambia el panel amarillo/cian; **Escape** cierra. El título de la ventana muestra el estado. El juego sigue pausado: este panel es únicamente un control de prueba.

Para una captura de diagnóstico reproducible, sin teclado físico:

```bash
cargo run --locked -j1 --release --example demo_tecnica_mvp -- --auto --frames=150 --capture-dir=salida-demo-cpu
cargo run --locked -j1 --release --features gpu --example demo_tecnica_mvp -- --gpu --auto --frames=150 --capture-dir=salida-demo-gpu
```

`--auto` simula 1/60 s por paso, no mide velocidad real: camina 130 pasos, pulsa E y guarda cuadros inicial, 129, 130 y 149. Los cuadros 129 y 130 tienen la misma posición, antes y después de activar E. Las carpetas generadas no deben añadirse a Git sin revisión. Se puede reproducir la lámina de diagnóstico (requiere Python, Pillow y fuente DejaVu Sans) con `python3 examples/armar_demo_tecnica.py DIRECTORIO_DE_CAPTURAS SALIDA.png`; dicho directorio debe contener `salida-cpu` y `salida-gpu`.

## Qué hace y qué no

- Movimiento horizontal a 2.4 unidades/segundo, diagonal normalizada, sin salto; delta real limitado a 0.1 s para evitar saltos grandes. Ante pausas o frames muy lentos el tiempo excedente se descarta: no es todavía un bucle físico de paso fijo completo.
- El contacto usa límites rectangulares y colisión 2D barrida por ejes contra dos cajas estáticas; permite deslizarse y no debe atravesar las paredes de esta sala. **La demo usa ahora el módulo plano experimental reutilizable** `flat_controller` (ver [contrato y pruebas](CONTROLADOR-PLANO.md)); no integra ni valida el sistema general de física/ECS del motor, mallas arbitrarias, pendientes, gravedad o objetos móviles.
- E funciona por distancia y orientación, con una tecla de borde para no repetir cuando se mantiene pulsada. El callback acumula pulsaciones breves entre frames; entradas extremadamente rápidas o múltiples pulsaciones en un mismo frame pueden coalescer. Si se pierde el foco no se procesa movimiento ni interacción. El ratón mira mediante arrastre y no captura el cursor.
- Ambas escenas se crean una sola vez; no se aplican los parches experimentales de cobertura ni profundidad. GPU y CPU comparten lógica, pero la demo no prueba todas las opciones gráficas ni exige imágenes bit a bit idénticas.
- No hay selección automática de adaptador, menús, guardado, redimensionado, ni instalador. La experiencia final, la física reutilizable, la validación de audio en dispositivos reales, el sistema de ventana robusto y la validación en los equipos siguen pendientes.

## Evidencia y resultados

Linux x86_64, Rust 1.100.1, `-j1`, 2 hilos Rayon, ventana virtual X11/Xvfb. GPU: `llvmpipe (LLVM 19.1.7) | Vulkan | Cpu`, **software**, no hardware físico. El recorrido automático mostró 150 frames en cada ruta, una interacción en el frame 130 y posición final x=0, z=−2.2. Esta es simulación determinista, no prueba de tiempo real ni de fps.

Se inyectaron eventos X11 de teclado en ambas rutas: mantener W 2.4 s, pulsar E rápidamente (1 ms con xdotool) y Escape activó el panel exactamente una vez y cerró; mantener D 2 s terminó contra la pared x=2.72 sin atravesarla. Otra prueba mantuvo E 1.5 s en CPU y obtuvo una sola activación. Son entradas sintéticas en una ventana virtual: no validan teclado/ratón físico, foco/gestor de ventanas real, ni todas las plataformas. Una primera versión perdió una pulsación corta de E en GPU y Escape en CPU; se introdujo el callback de eventos y se repitieron exitosamente las pulsaciones cortas. La versión final se probó en ambas rutas; la prueba de mantener E se hizo antes del último cambio, que solo ajustó el guion de captura automática.

Con fotogramas emparejados CPU/GPU, al inicio 13 de 76800 píxeles RGB difieren, máximo por canal 116/255; en los cuadros 129 y 130, 4 difieren por como máximo 1/255. No es garantía de paridad ni de compatibilidad con otra GPU. La lámina `../visualizaciones/demo-tecnica-mvp.png` contiene los cuadros reales, no imágenes generadas.

Pruebas tras el cambio: CPU `cargo test --locked -j1` 342 aprobadas, 0 fallidas, 4 ignoradas; GPU `cargo test --locked -j1 --features gpu` 347/0/63; sin features por defecto 342/0/4. Tres GPU ignoradas seleccionadas de geometría/recorte pasaron. Cuatro tests nuevos específicos comprueban tiempo/diagonal, colisión y deslizamiento, distancia/orientación/alternancia de E y límite de delta; no hay tests de integración interactiva física. No se ejecutaron todas las ignoradas.

**Conclusión:** paso práctico hacia un MVP, no certificación de motor listo. Falta probar una ventana real, control de entrada físico, salida de sonido física, rendimiento y memoria, uso prolongado y sistemas operativos y hardware objetivo (Mint/i3/4 GB, Windows/RTX y macOS). No se hizo push ni se tocó el repositorio del juego.


## Audio de interacción opcional — siguiente hito

Sin `--audio`, la demo no abre el dispositivo de sonido. Para habilitarlo hacen falta **la feature de compilación y el argumento**:

```bash
# En Debian/Ubuntu/Mint: compilador C, pkg-config y libasound2-dev, además de requisitos de ventana
cargo run --locked -j1 --release --features audio --example demo_tecnica_mvp -- --audio
cargo run --locked -j1 --release --features gpu,audio --example demo_tecnica_mvp -- --gpu --audio
# Ensayo reproducible de dos interacciones (necesita ventana gráfica):
cargo run --locked -j1 --features audio --example demo_tecnica_mvp -- --audio --auto --auto-double --frames=150
# Generar vista previa WAV de ambos tonos sin abrir dispositivo:
cargo run --locked -j1 --example generar_sonidos_demo -- prueba-tonos.wav
```

La salida predeterminada se solicita mediante cpal y el mezclador del motor. Si falta la feature, no hay dispositivo o no se puede abrir, la demo informa y continúa silenciosa. El backend de audio actual solo admite el formato de muestra f32 del dispositivo predeterminado; otros formatos pueden resultar silenciosos. Activar el panel produce tono provisional de 660 Hz y desactivarlo uno de 440 Hz, cada uno 120 ms, con entrada y salida suavizadas. Pulsar E fuera de alcance no emite sonido. No hay ajuste de volumen, audio espacial, música ni recuperación comprobada ante desconexión del dispositivo durante la ejecución. Reducir el volumen del sistema al iniciar las pruebas.

### Validación de este hito

Linux x86_64, Xvfb, CPU y GPU **software** Vulkan llvmpipe; audio por dispositivo ALSA/PulseAudio virtual (salida 44.1 kHz estéreo, monitor 48 kHz estéreo). El recorrido de 150 frames con `--auto --auto-double` cambió el panel en frames 130 y 140, terminó en (0, −2.2) y produjo dos señales de 662.1 y 439.5 Hz aproximadamente, ~119 ms cada una, pico digital 0.08487. Se repitió con teclado X11 sintético W, E, E y Escape: dos cambios y dos señales en ambas rutas. E fuera de alcance produjo cero interacciones y monitor digital silencioso; un dispositivo inválido y una compilación sin feature continuaron en silencio. Las capturas 0, 129, 130, 140 y 149 con y sin audio fueron idénticas por ruta en esta prueba determinista. No se midió latencia ni calidad acústica.

Tres pruebas nuevas (`cargo test --locked -j1 --test demo_audio --test demo_tecnica_mvp` con y sin `--features audio`) verifican tonos acotados y suavizados a varias frecuencias de muestreo, mezclador e interacción, además de las cuatro pruebas de movimiento y colisión previas. Suites completas: CPU 345/0/4, GPU 350/0/63, sin defaults 345/0/4, GPU+audio 351/0/63 (aprobadas/fallidas/ignoradas); no se ejecutaron todas las ignoradas. Se conservaron los logs en el respaldo del hito. El archivo `../audio/interaccion-captura-virtual.wav` contiene una captura digital de la prueba con teclado CPU, recortado solo el silencio inicial/final. `../audio/interaccion-demo.wav` es una vista previa generada directamente. Ninguno prueba altavoces físicos.

Pendiente: audición con dispositivos reales, pruebas de escritorio/teclado físicos y GPU física, plataformas objetivo, rendimiento, memoria y uso prolongado. No se ha aplicado ningún parche de cobertura ni actualizado golden; juego pausado y sin push.
