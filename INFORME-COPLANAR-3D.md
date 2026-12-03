# Profundidad: planos inclinados 3D

## Decisión

Se investigó el defecto de superposición informado por el usuario en una escena 3D real con cámara fija, movimiento y dos rutas; se probó un cálculo alternativo de profundidad. **La coplanaridad inclinada no quedó corregida.** El candidato f64 se descartó porque no arregla de forma robusta el caso real y una métrica de dependencia del orden empeoró. No hay cambios de producción en este hito: se conservan escena, diagnóstico y nuevas regresiones, y el candidato se archiva solo como evidencia.

El mismo plano ideal puede llegar al rasterizador como valores `f32` redondeados diferentes según sus vértices y las transformaciones. Sin información adicional sobre la intención del contenido, dos valores cercanos no permiten distinguir de manera general un empate de dos superficies realmente distintas. Un epsilon global podría ocultar geometría cercana. Los backends y el hardware tampoco garantizan un orden visual universal para superficies coplanares, y no se debe afirmar que un cambio CPU resolvería GPU.

## Escena y resultados

Dos triángulos distintos en el plano `z = 0,30 x + 0,18 y`; el segundo se mueve lateralmente en 24 posiciones. En las variantes separadas se suma al z del segundo 0,01; 0,001; 0,0001 o 0,00001 unidades de mundo. Cámara perspectiva fija, 320×240, luz ambiental, sin sombras ni niebla. Se renderizaron cada triángulo solo y ambos en los dos órdenes, CPU y GPU Vulkan **llvmpipe por software**. El área común se calcula con profundidades CPU reales de las imágenes individuales; el framebuffer GPU tiene profundidad ficticia y no se usa para evaluar oclusión. El conteo GPU en esa máscara puede diferir en bordes por cobertura.

| Variante | Píxeles que cambian al invertir orden CPU, mediana (rango) | GPU llvmpipe, mediana (rango) | Diferencia CPU/GPU RGB media del cuadro, mediana (máx), sobre 255 |
|---|---:|---:|---:|
| Coplanar | 5.058 (3.354–6.045) | 3.431 (0–5.809) | 8,3114 (19,1949) |
| Separación z 0,01 | 0 | 0 | 0,0013 (0,0057) |
| Separación z 0,001 | 0 | 0 | 0,0013 (0,0035) |
| Separación z 0,0001 | 0 | 0 | 0,0013 (0,0057) |
| Separación z 0,00001 | 4.398,5 (1.478–5.976) | 2.397 (779–4.929) | 9,0248 (14,1060) |

En las separaciones 0,01 y 0,001 el plano azul más cercano ganó en **todos** los píxeles comunes de esta prueba CPU y GPU llvmpipe, en los 24 cuadros. Las diferencias altas aisladas CPU/GPU en cuadros separados se limitaron a 3 píxeles (máximo >24/255) y ocurren en bordes de cobertura. En la prueba sintética de 0,0001 el CPU también ganó en la máscara común; un píxel de borde GPU quedó fuera de su cobertura propia. No inferir que 0,0001 sea un umbral seguro en otras distancias, cámaras, escenas o equipos. Separar físicamente superficies cuando sea apropiado es una medida de diseño para esta clase de conflicto, no una corrección general del motor.

## Candidato experimental descartado

El candidato calcula un plano afín de profundidad en `f64`, evaluándolo por píxel y convirtiendo el resultado a `f32` antes de la comparación de profundidad normal, sin epsilon. En el caso sintético anterior, las sustituciones del segundo triángulo bajaron de 7.536 a 1.325 entre 24.727 píxeles comunes; discrepancia máxima calculada 0,000000477 → 0,000000060. La superficie realmente más cercana ganó en los 24.727 en ambos casos. La mejora parcial en el sintético no significa que fueran exactamente iguales los valores redondeados de entrada.

En la escena 3D coplanar, mediana de píxeles azules del segundo triángulo en la zona común CPU: 2.087 → 1.323,5; mediana de píxeles afectados por invertir el orden CPU: **5.058 → 6.374**. La diferencia media CPU/GPU por cuadro fue 8,3114 → 8,2721/255 de mediana, todavía grande; GPU no se modificó. No se juzga una diferencia en color coplanar como prueba de que un backend sea el correcto. Al no resolver el problema y empeorar dependencia del orden, no se incorpora.

Una comparación release de 6 parejas por carga, orden AB/BA y 48 cuadros tras 8 de calentamiento, escena de 8 objetos y 2 luces móviles a 384×288, dos sombras y dos hilos, dio diferencias medianas pareadas candidato−base de render −0,7386 ms en 79 objetos y +0,1546 ms en 271. En ambas cargas los pares tuvieron ambos signos; hay mucho ruido y no hay conclusión estable de rendimiento. Tiempo total mediano base → candidato 13,9132 → 13,7444 ms y 15,4891 → 16,3220 ms, respectivamente; no es resta de medianas pareadas. Los últimos cuadros de la escena de rendimiento difirieron en 3 y 4 píxeles, máximo 1/255 por canal. No se probó GPU física ni se puede inferir el rendimiento en equipos del usuario.

FPS de trabajo (1000/(sombra+render), mediana de promedios por proceso / mínimo y máximo globales): 79 objetos, base 71,13 / 33,66 / 92,60 y candidato 73,45 / 36,27 / 98,20; 271 objetos, base 64,73 / 33,94 / 83,76 y candidato 60,36 / 32,39 / 80,10. No incluye presentación ni vsync.

La primera herramienta de comparación esperaba igualdad RGB estricta y abortó al detectar cambios; se conservó ese registro. La comparación final usa un comparador que informa las diferencias de imagen sin asumir igualdad.

## Validación y archivos

Se agregó `tests/profundidad_inclinada_3d.rs`: 8 posiciones por separación 0,01 y 0,001; CPU comprueba que el plano más cercano gane en todos los píxeles comunes y que invertir el orden no cambie la imagen; GPU comprueba invariancia de orden y comparación CPU/GPU con tolerancia en bordes. No prueba coplanaridad exacta ni otras escenas de profundidad.

- Suite CPU: 316 aprobadas, 0 fallos, 4 ignoradas; suite con feature GPU: 321 aprobadas, 0 fallos, 42 ignoradas. Tras reforzar la aserción CPU de la nueva prueba se repitió esa prueba y la GPU, ambas aprobadas.
- Se ejecutaron 12 pruebas GPU ignoradas de profundidad inclinada, oclusión móvil, texturas, mipmaps y movimiento múltiple: aprobadas en llvmpipe.
- `cargo check --no-default-features --lib --example visualizar_coplanar_3d`: correcto; el ejemplo sin GPU solo avisa de la feature necesaria.
- El GIF principal `visualizaciones/coplanar-3d/planos-separacion.gif` contrasta superficies exactamente coplanares y separadas, CPU/GPU, cámara fija. `planos-separacion.png` es APNG con RGB verificado sin pérdida. `coplanar-3d.gif` identifica explícitamente el candidato rechazado; no se muestra como código instalado. Los GIF usan paleta limitada y 120 ms por cuadro, no representan FPS de presentación.
- El problema de textura en movimiento sigue sin aislarse de forma general, y no queda resuelto por esta investigación. Tampoco se hicieron pruebas en GPU física o en Windows/macOS nativos.

## Reproducción

```sh
cargo run --release --features gpu --example visualizar_coplanar_3d -- /ruta/capturas
python3 examples/armar_separaciones_3d.py /ruta/capturas /ruta/visualizaciones
cargo test --test profundidad_inclinada_3d
cargo test --features gpu --test profundidad_inclinada_3d -- --ignored --test-threads=1 --nocapture
```

Los CSV contienen los 120 estados y las comparaciones por cuadro. Pillow es solo para componer visualizaciones. El parche experimental, binarios no incluidos, capturas de ambas versiones y registros se archivan en el respaldo de evidencia. Para repetir rendimiento, compilar `medir_movimiento_multiple` en release antes y con el parche experimental y pasar los binarios separados a `examples/comparar_profundidad_tiempo.py BASE CANDIDATO SALIDA_NUEVA`; el parche no debe quedar activo en una compilación normal.
