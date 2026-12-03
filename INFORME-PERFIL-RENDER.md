# Perfil de render y optimización de mipmaps CPU

## Resultado

Se conservó un cambio pequeño de producción en `src/texture.rs`: cuando el LOD bilineal queda exactamente en cero y las coordenadas son finitas, se evita muestrear el segundo nivel de mipmap, pues su peso es cero. El nivel base, filtro, mipmaps y demás ajustes siguen activos; la ruta GPU no cambia. No se afirma una mejora universal: las medidas son locales y algunas diferencias por pareja cambian de signo.

Una prueba de referencia compara bits RGBA con la expresión anterior de dos muestreos y mezcla de peso cero en 35.000 coordenadas, siete tamaños, alpha variable y LOD cero/negativo/NaN. En la escena dinámica se compararon los 24 cuadros capturados antes y después: idénticos byte por byte RGBA. Además se comparó la imagen final de cada proceso de rendimiento. Estas pruebas no demuestran equivalencia visual para todas las escenas ni hardware.

Un primer candidato, que omitía cálculos de visibilidad de luces sin contribución, se descartó tras mostrar tiempos variables y sin mejora clara; su parche, resultados y capturas se conservan en el respaldo de evidencias. No forma parte del motor.

## Perfil de la escena

Desde `5d6e745`, se instrumentaron **temporalmente** los backends con relojes de pared, sin cronometrar cada píxel. Escena 384×288, cámara fija, 8 objetos y 2 luces móviles, niebla, mipmaps y dos mapas PCF3 de 192×192. Una carga tiene 79 objetos, otra 271. Tres procesos por configuración, 8 cuadros de calentamiento y 48 medidos por proceso, release, dos hilos; medianas de medianas, ms. La CPU ejecuta dos pasadas de sombra más el render principal; se separaron las tres llamadas antes de resumir.

| Objetos | CPU: inicialización | CPU: geometría y clipping | CPU: preparar contexto | CPU: raster, textura, iluminación y sombras | CPU: niebla |
|---:|---:|---:|---:|---:|---:|
| 79 | 0,0576 | 0,0743 | 0,0006 | 10,3093 | 0,7803 |
| 271 | 0,1108 | 0,4553 | 0,0012 | 10,4602 | 0,7787 |

El rasterizado agrupa cobertura, profundidad, UV, texturas, iluminación y muestreo de sombras; la instrumentación **no** mide separadamente cada una. No incluye todas las tareas alrededor del render ni la regeneración de mapas. Las medianas de etapas no se suman como si fueran una medición del mismo cuadro. La instrumentación y el registro agregan algo de costo.

| Objetos | GPU: preparar/codificar en host | GPU: preparar copia | GPU: enviar y esperar | GPU: convertir framebuffer |
|---:|---:|---:|---:|---:|
| 79 | 0,1067 | 0,0067 | 7,5925 | 0,1633 |
| 271 | 0,1368 | 0,0064 | 8,0680 | 0,1602 |

GPU aquí es Vulkan **llvmpipe por software**. La espera es de reloj de pared en host: incluye ejecución pendiente, sincronización y copia/mapeo; no es una medición separada de rasterizado, texturas o transferencia mediante timestamps GPU. La ruta de ventana sin readback no paga necesariamente ese costo. No se midieron presentación ni GPU física.

### Ablaciones CPU: guía, no desglose aditivo

Cuatro procesos por variante y carga, orden rotado, misma secuencia. Se modifica una característica por vez y se compara la mediana del render con la modalidad completa de la misma ronda. En milisegundos, mediana de las cuatro diferencias pareadas:

| Objetos | Sin texturas | Sin mipmaps | Sin usar mapas de sombra en el render |
|---:|---:|---:|---:|
| 79 | −4,4687 | −3,4375 | −1,7819 |
| 271 | −4,7289 | −3,6663 | −1,6541 |

Cada variante cambia la imagen y el trabajo; las diferencias interactúan y no se pueden sumar ni interpretar como el costo exacto de una sola función. La variante sin sombras sigue regenerando los mapas fuera del render para mantener ese paso y también puede cambiar cómo se sombrea Gouraud. No se desactivó ninguna calidad en la mejora final.

## Medición del candidato conservado

Antes y después: binarios release separados, misma máquina y escena, 6 parejas por carga en orden AB/BA alternado; se repitió en una segunda tanda independiente. Se reportan medianas de las medianas por proceso; total = sombra + render por cuadro. La columna de diferencia es la mediana de diferencias pareadas, no la resta de las otras dos columnas. Se actualizaron los mapas en cada cuadro y se incluyó la lectura de la imagen cuando corresponde. El ejemplo posterior contiene además controles diagnósticos de ablación apagados por defecto.

| Tanda | Objetos | Render antes → después (ms) | Diferencia pareada render (ms) | Total antes → después (ms) | Diferencia pareada total (ms) |
|---|---:|---:|---:|---:|---:|
| 1 | 79 | 11,8509 → 10,7895 | −1,3363 | 13,6705 → 12,5815 | −1,5820 |
| 1 | 271 | 13,0254 → 12,2613 | −0,4908 | 16,1535 → 15,5828 | −0,2720 |
| 2 | 79 | 11,0577 → 10,4851 | −0,3147 | 12,9139 → 12,2078 | −0,3959 |
| 2 | 271 | 12,2004 → 11,8187 | −0,7240 | 15,2104 → 14,8004 | −0,7484 |

Las 12 diferencias de render de la primera tanda y 11 de 12 de la segunda fueron negativas, pero para el tiempo total hubo 2 parejas positivas en cada tanda de 271 objetos y 2 positivas en la segunda de 79. Hay variación y cargas donde el atajo quizá casi no se active. No extrapolar a otros equipos.

FPS equivalente = 1000 / (sombra_ms + render_ms), no FPS de presentación. Promedio es la mediana de los promedios por proceso; mínimo/máximo son los extremos de todos los cuadros medidos de esa modalidad y tanda:

| Tanda / objetos | Antes promedio / mín / máx | Después promedio / mín / máx |
|---|---:|---:|
| 1 / 79 | 72,48 / 35,88 / 86,89 | 79,26 / 37,50 / 93,16 |
| 1 / 271 | 59,95 / 31,36 / 75,67 | 63,62 / 27,81 / 78,38 |
| 2 / 79 | 78,65 / 47,18 / 91,72 | 79,70 / 47,50 / 96,65 |
| 2 / 271 | 65,57 / 33,71 / 76,31 | 67,20 / 45,75 / 83,38 |

## Diagnósticos visuales pendientes

`examples/diagnosticar_coplanar_inclinada.rs` aísla en espacio de pantalla dos triángulos que representan el mismo plano inclinado: sobre 24.727 píxeles de superposición, 7.536 píxeles del segundo reemplazaron al primero; la máxima discrepancia entre profundidades calculadas fue 0,000000477. Con el segundo plano realmente más cercano por 0,001, ganó en los 24.727 píxeles. Es un caso sintético CPU con redondeo e interpolación en `f32`, no una demostración de comportamiento en GPU. La lámina `visualizaciones/perfil-render/coplanar-inclinada.png` muestra el defecto. **No está corregido**: no se agregó un epsilon global que podría ocultar superficies realmente cercanas.

`examples/visualizar_textura_oblicua.rs` prueba una textura de alto contraste en una caja que gira, se desplaza lateralmente y cambia de profundidad, con cámara fija. 24 posiciones por cada combinación nearest/bilineal y mipmaps apagados/encendidos, CPU y wgpu llvmpipe, sin niebla ni sombras. Peor error promedio RGB sobre el cuadro completo: 0,0045/255 nearest sin y con mipmaps, 0,0069 bilineal sin mipmaps y 0,0212 bilineal con mipmaps. El máximo puntual llegó a 229/255 y hasta 2 píxeles por cuadro superaron 24/255: la media baja no los oculta ni demuestra paridad universal. No se aisló una falla adicional de textura; continúa pendiente para otras escenas y condiciones. GIF y APNG comparan las 24 posiciones bilineales con mipmaps; el APNG conserva RGB, el GIF limita la paleta.

## Validación

- `cargo test -j1 --lib --tests`: 315 aprobadas, 0 fallos, 4 ignoradas.
- `cargo test -j1 --features gpu --lib --tests`: 320 aprobadas, 0 fallos, 41 ignoradas.
- Se ejecutaron otras 17 pruebas GPU ignoradas de mipmaps, texturas, oclusión/movimiento, lote, retro y sombras en llvmpipe: 17 aprobadas.
- `cargo check -j1 --no-default-features --lib` y los tres ejemplos de diagnóstico seleccionados: correcto, sin añadir dependencias al motor. No se validó el MSRV histórico ni ejecución nativa en Windows/macOS.

## Reproducción

Los comparadores usan Pillow y toman binarios **ya compilados** de antes y después para evitar compilar durante las medidas. Por ejemplo, compilar `medir_movimiento_multiple` en release en cada revisión y copiar cada ejecutable fuera de `target` antes de cambiar de revisión:

```sh
python3 examples/comparar_perfil_cpu.py /ruta/bin-antes /ruta/bin-despues /ruta/salida-nueva
python3 examples/comparar_ablacion_cpu.py /ruta/bin-despues /ruta/ablaciones-nueva
cargo run --release --example diagnosticar_coplanar_inclinada -- /ruta/coplanar
cargo run --release --features gpu --example visualizar_textura_oblicua -- /ruta/textura
python3 examples/armar_diagnostico_render.py /ruta/textura /ruta/coplanar /ruta/visual
```

Los binarios de ablación aceptan `NOVA_CPU_ABLACION=none|no_texture|no_mips|no_shadow`, solo para CPU; este ajuste diagnóstico cambia la salida. No es una opción del motor. Las herramientas exigen directorios de salida nuevos para las comparaciones.

Para repetir la instrumentación, guardar copias de `examples/perfil_render_instrumentacion.patch` y `examples/resumir_perfil_render.py`, usar un árbol limpio basado en `5d6e745` y aplicar el parche con `git apply --unidiff-zero /ruta/perfil_render_instrumentacion.patch`. Compilar `medir_movimiento_multiple` en release con `gpu`. Ejecutar tres procesos por combinación `cpu|suffix` y `64|256`, con 48 cuadros, guardando la salida estándar y error en `perfil-MODO-EXTRA-N.log` (N de 1 a 3); después ejecutar el script de resumen sobre ese directorio. El parche es solo para diagnóstico y debe revertirse antes de una compilación normal con `git apply -R --unidiff-zero /ruta/perfil_render_instrumentacion.patch`. Los resultados dependen del sistema y el adaptador.
