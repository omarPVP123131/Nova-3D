# Alternativas de selección de mipmaps y costo

## Decisión

Se probó un segundo candidato: en lugar de pedir un nivel de detalle (LOD) explícito, usar `textureSampleGrad` con dos gradientes sintéticos ortogonales cuyo tamaño en texeles equivale a la huella isotrópica máxima de la CPU. En llvmpipe produjo las mismas imágenes que el LOD explícito en las escenas aquí evaluadas, pero **no demostró una ventaja de rendimiento estable**. Ninguno de los candidatos queda aplicado; el código de producción sigue igual que en `0d20b6c`. Se conservan herramientas, resultados y los bloques WGSL para continuar. No se añade API ni dependencias.

Esto no invalida la discrepancia CPU/GPU encontrada anteriormente: sigue pendiente una solución con buena evidencia de calidad y costo. Tampoco indica que todas las GPU usen el mismo algoritmo implícito o que los gradientes sintéticos conserven calidad en cualquier proyección o filtro anisotrópico.

## Comparación visual

La misma batería del informe `INFORME-TEXTURA-MOVIMIENTO.md`: cámara fija a 256×192, un triángulo, 24 posiciones, cuatro movimientos (traslación, giro, distancia y UV repetidas), nearest/bilineal y mipmaps on/off. Un render blanco separado genera máscaras de cobertura y define interior mediante una vecindad de 3×3 en ambas rutas. El adaptador fue **Vulkan llvmpipe software**, no una GPU física. Se capturaron 384 cuadros por alternativa y los mismos 384 cuadros CPU; las imágenes CPU fueron idénticas entre compilaciones. Los 384 PNG GPU de LOD y gradientes fueron idénticos entre sí; frente al muestreo implícito 56 cambiaron y ninguno de los 192 sin mipmaps cambió. Son comparaciones de estas escenas, no igualdad universal.

En el caso UV repetidas bilineal con mipmaps, la mediana de diferencia media RGB interior CPU/GPU fue **1,1461/255** con el método actual y **0,2498/255** con cada candidato. Al cambiar distancia con nearest y mipmaps, el máximo de píxeles interiores con algún canal >24/255 fue **70** con el método actual y **2** con cada candidato. En la misma escena, las discrepancias de cobertura alcanzaron como máximo 2 píxeles de borde por cuadro. Las animaciones en `visualizaciones/variantes-lod/` muestran las cuatro imágenes reales y diferencias contra CPU multiplicadas 16×; estas últimas son visualizaciones artificialmente amplificadas. APNG RGB comprobado cuadro por cuadro, GIF de paleta limitada.

## Comparaciones de tiempo

Release en Linux, 384×288, 79 o 271 objetos (8 móviles), dos luces y mapas de sombra 192×192, niebla y mipmaps activados, GPU con sufijo dinámico. Dos tandas independientes por comparación, seis parejas/tanda alternando orden (tres ejecuciones de cada orden), 8 cuadros de calentamiento y 48 medidos por ejecución; dos hilos Rayon. Las tablas muestran **medianas de diferencias pareadas de medianas de render**, en ms. El render incluye espera/readback y puede incluir trabajo GPU pendiente: no mide instrucciones ni tiempo GPU aislado, y no incluye presentación. No hubo compilaciones durante las tandas. Cada ejecución es un proceso nuevo, con ruido; sin intervalos de confianza ni medición de memoria/energía, no extrapolar a equipos del usuario.

| Comparación (derecha − izquierda) | 79 objetos: tandas 1 / 2 | 271 objetos: tandas 1 / 2 |
|---|---:|---:|
| LOD explícito − implícito | +0,4175 / −0,1980 | +1,0176 / +0,1104 |
| Gradientes − implícito | +1,2770 / +0,2442 | −0,0253 / +0,0867 |
| Gradientes − LOD explícito, comparación directa | −0,1064 / +0,2528 | −0,0145 / −0,0330 |

En la comparación directa las imágenes finales de las 24 parejas fueron RGB idénticas, solo para esos cuadros. Los signos individuales fueron mixtos. Las nuevas tandas matizan la sospecha previa de +0,5 ms estable en 79 objetos: **no es una conclusión estable**. Tampoco respaldan que gradientes sea una opción más barata. Las tandas previas siguen registradas en el informe anterior y Drive.

## Ablaciones: qué se puede y no se puede separar

Para aproximar componentes, se generaron cuatro variantes solo de diagnóstico, todas sin la rama anisotrópica: `iso_implicit` muestrea con LOD implícito; `iso_level0` muestrea la textura en nivel 0; `iso_white` reemplaza el muestreo por blanco constante; `iso_lod_color` calcula derivadas y LOD, lo codifica en el color y no muestrea textura. El valor calculado llega a la imagen para dificultar que el compilador lo elimine. Estas variantes **cambian la imagen**, el patrón de acceso, el trabajo del compilador y posiblemente otras rutas; son renderizaciones completas alternativas, no tiempos aditivos ni una medición directa de hardware.

| Comparación (derecha − izquierda) | 79 objetos: tandas 1 / 2 | 271 objetos: tandas 1 / 2 |
|---|---:|---:|
| Color con cálculo LOD − blanco sin muestreo | +0,2803 / +0,4183 | +0,5662 / −0,2271 |
| Muestreo en nivel 0 − blanco sin muestreo | +0,2994 / +0,2502 | +0,5160 / +0,7749 |
| Blanco sin muestreo − muestreo implícito | −0,6377 / −0,4457 | −0,4316 / −0,6142 |

Estos contrastes sugieren que tanto cálculo como acceso pueden influir en el render de esta escena, pero **no permiten asignar un costo exacto a cada operación**, ni sumarlos ni separar trabajo CPU/readback. El rendimiento depende del driver, caché, optimización y cobertura de fragmentos. Sin timestamps adecuados o perfilador de GPU física queda abierto el desglose fino.

## Validación y reproducción

Después de los experimentos se restauró y comprobó el shader base. `cargo test -j1`: 323 aprobadas, 0 fallos, 4 ignoradas; `cargo test -j1 --features gpu`: 328/0/45; `cargo test -j1 --no-default-features`: 323/0/4. Se ejecutaron por separado 15 ignoradas GPU relevantes de texturas y profundidad, todas aprobadas en llvmpipe; no se ejecutaron todas las ignoradas. Estas suites validan el estado final **sin candidatos**, no certifican las variantes descartadas.

`examples/construir_variantes_lod.py` recompila siete shaders temporales y restaura el archivo original en salida normal o error Python; exige que `src/gpu_backend.rs` esté limpio. No interrumpir ni compilar simultáneamente: una interrupción forzada puede impedir la restauración. Los SHA-256 del código de cada variante, bloques WGSL, binarios y logs se registraron como evidencia; los binarios temporales no se distribuyen. `examples/medir_variantes_lod.py` mide parejas e informa imágenes diferentes; `examples/resumir_variantes_lod.py` resume capturas; `examples/armar_variantes_lod.py` compone las animaciones. Consultar encabezados para argumentos. El ZIP de evidencias incluye capturas, CSV, logs, manifiesto y bloques de shader; no claves ni directorio de compilación.

Pendiente: examinar opciones diferentes y pruebas más extensas, GPU física, Windows/macOS nativos y equipos del usuario cuando corresponda. Juego pausado; sin push.
