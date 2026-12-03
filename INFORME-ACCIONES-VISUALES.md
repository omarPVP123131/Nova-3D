# Evidencia visual: movimiento, carga y controles

**Nota histórica:** este informe describe las capturas originales del commit `e02c83c`. Posteriormente se detectó competencia de profundidad en la caja insertada; los scripts se actualizaron. Para el diagnóstico, la corrección, las limitaciones y las nuevas imágenes, ver `INFORME-PROFUNDIDAD-Y-MOVIMIENTO.md`. Para reproducir exactamente esta versión histórica de los scripts, consultar el commit `e02c83c` sin sobrescribir el trabajo actual.

## Qué muestra cada archivo

Las visualizaciones son fotogramas nuevos renderizados para inspección, no grabaciones reconstruidas de los cronómetros del informe anterior. Cámara fija, resolución interna 384×288, niebla activada, mipmaps bilineales y dos sombras por luz de 192×192 PCF3. Panel izquierdo: rasterizador CPU; panel derecho: ruta wgpu con **Vulkan llvmpipe, software en CPU**, no una GPU física.

- `visualizaciones/luz.gif`: desplazamiento suave de una luz; vuelve hacia atrás con los mismos fotogramas. `luz-antes-despues.png`: estados inicial y final.
- `visualizaciones/objeto.gif`: desplazamiento horizontal de una caja (1,2 unidades para que se aprecie); vuelve hacia atrás con los mismos fotogramas. El experimento V4 cronometrado usó un recorrido menor de 0,48 unidades. `objeto-antes-despues.png`: extremos.
- `visualizaciones/insertar.gif`: aparece y desaparece una copia de caja que se inserta o quita del vector de objetos de la escena. `insertar-antes-despues.png`: sin/con copia. No es carga de un archivo desde disco ni una acción de gameplay.
- `visualizaciones/contador-ventana.png`: captura del framebuffer de la ventana más una cabecera agregada con el título real que devolvió X11, donde aparece el contador de FPS de render. El administrador de ventanas de Xvfb no proporciona decoración de título, por eso el texto se reproduce aparte; no está pintado dentro del framebuffer.
- `visualizaciones/controles-ventana.gif`: presentación de ocho capturas reales tras pulsar las teclas N, S, C, F, S, L y B; no es una grabación continua ni debe usarse para medir FPS. Se verificó que el título reflejara los cambios esperados, incluido el cambio real de CPU a GPU, y que Escape cerrara el programa con código 0. La luz también se mueve entre capturas; el GIF no aísla visualmente cada efecto y un cambio de etiqueta por sí solo no prueba todos los detalles internos.

Los GIF de movimiento contienen 24 estados reales por ruta; el de luz y el de objeto reutilizan 22 estados en orden inverso para crear un ciclo suave, a 120 ms por imagen, no a velocidad medida. Las imágenes originales se muestran sin recortes ni cambios en los PNG; las etiquetas están fuera de ellas. La paleta limitada de los GIF puede alterar los colores. `resultados-acciones.csv` conserva métricas por estado; las capturas sin componer y el registro de la ventana se archivaron en Drive, no se conservaron localmente para ahorrar espacio.

## Comprobaciones

Para cada uno de los **72 estados**, la escena se renderizó con caché y con mapas regenerados en cada ruta. En esta ejecución los 72 pares CPU y 72 pares llvmpipe fueron idénticos en RGB dentro de su ruta. CPU vs llvmpipe no fue idéntico: diferencias medias RGB por estado de 0,1767 a 0,2879/255, con un máximo individual de 58/255. No extrapolar a otras cámaras, escenas, hardware o GPU física. Se verificó que las imágenes PNG compuestas contienen exactamente los fotogramas originales y que los cuatro GIF se abren con el número esperado de cuadros.

La prueba de ventana se ejecutó en Linux Xvfb, GPU en llvmpipe; no prueba presentación en monitor real, Windows nativo ni macOS. Las secuencias no prueban videojuegos, físicas, audio, redes ni estabilidad extensa. El contador mostrado es FPS equivalente del render de un cuadro, no la frecuencia efectiva de pantalla. Para rendimiento y valores promedio/mínimo/máximo ver `INFORME-FPS-Y-DINAMICA.md`.

## Reproducción

```sh
cargo run --release --features gpu --example visualizar_acciones -- /tmp/nova-frames
python3 examples/armar_acciones.py /tmp/nova-frames /tmp/nova-visuales
# Requiere Xvfb, xdotool, ImageMagick y Pillow; test para desarrollo en Linux/X11
cargo build --release --features gpu --example diagnostico_equipo
xvfb-run -a python3 examples/verificar_controles_x11.py target/release/examples/diagnostico_equipo /tmp/nova-gui /tmp/nova-visuales
```

Pillow, Xvfb, xdotool e ImageMagick solo se usan para generar/validar las visualizaciones de desarrollo; no son nuevas dependencias del motor. La selección GPU depende del sistema; para repetir llvmpipe en Linux se usó `VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json` y `RAYON_NUM_THREADS=2`. Las visualizaciones históricas retiradas al limpiar están resguardadas en Drive y no fueron eliminadas de allí.
