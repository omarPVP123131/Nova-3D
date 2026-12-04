# Captura conjunta opcional de color y profundidad GPU

## Qué cambió

Se añadió, con feature `gpu`, `GpuBackend::render_effects_with_depth(&scene, &camera, settings, fog) -> Result<Framebuffer, String>`. Una sola pasada principal genera simultáneamente color y profundidad; luego se aplica la cuantización/dither de color y se copian ambos planos en un buffer de lectura alineado. Se envía todo en una sola secuencia y se espera el mapeo síncrono. La profundidad es la de la geometría de esa misma pasada, no la salida de un segundo render. La niebla cambia el color pero no el depth; clipping, snapping, culling y sesgo de material sí pueden cambiar profundidad o cobertura.

La CPU ya entrega color y profundidad en `SoftwareBackend::render_scene_with_effects`. El nuevo método GPU es **opcional**: `render_with_effects`, `render_scene` y demás APIs GPU convencionales conservan la profundidad ficticia; `render_depth_readback` sigue disponible y hace su propio render. No cambia la firma ni el comportamiento intencional de esas APIs ni las dependencias. GPU sigue siendo opaca y el alpha retornado es 255. La profundidad está normalizada `[0,1]`, con 0 cercano y 1 lejano/fondo; en perspectiva no es distancia lineal, y la geometría en el límite lejano puede confundirse con el fondo.

Uso:

```rust,ignore
let frame = gpu.render_effects_with_depth(&scene, &camera, settings, fog)?;
let p = frame.get(x, y); // p.color y p.depth proceden del mismo render principal
```

No captura targets de ventana externos ni la pasada de FX de terror/aberración cromática; esos efectos pueden desplazar muestras y desalinear el color con la profundidad geométrica. La cuantización y dithering de esta API son por píxel, no desplazan las muestras. Serialize renders y mutaciones de backend: los targets de color y uniforms son compartidos. Los errores de canal/mapeo se devuelven; la validación y pérdida de dispositivo siguen las reglas habituales de wgpu. Cada llamada crea un attachment de profundidad temporal y un buffer staging; este tiene `2 × align256(width × 4) × height` bytes, además del framebuffer CPU y recursos del backend. No mide ni asegura uso real de RAM/VRAM. El render y readback siguen siendo bloqueantes: no es una solución para todas las necesidades en tiempo real.

## Pruebas y evidencia visual

En Linux y `llvmpipe (LLVM 19.1.7, 256 bits) | Vulkan | Cpu`, **software, no tarjeta física**:

- En 96 combinaciones de 257×193 y 64×48, perspectiva/ortográfica, cercano/lejano, sesgo −0,001/0/+0,001, niebla on/off y dos ajustes retro, el color conjunto fue idéntico al color de la API GPU convencional y la profundidad fue idéntica a la lectura GPU separada para las mismas escenas y estado. Esto no es una garantía de igualdad universal entre ejecuciones o adaptadores.
- Contra CPU, máximo desacuerdo de cobertura de profundidad: 1 píxel por caso; máxima diferencia absoluta de profundidad en píxeles visibles en ambas rutas: `1,1920929e-7`; máxima media de error RGB de cuadro completo: `0,23275/255`. Los tests usan tolerancias más amplias para otros adaptadores.
- El test verificó niebla visible en 6.113 píxeles sin cambiar depth; cambios de estado geométrico y limpieza del fondo; una escena con mapa de sombra no vacío, estáticos validados y culling, donde las sombras cambiaron 1.019 píxeles de color. Se compararon los dos métodos GPU para color y profundidad incluso con sombras. El test de 24 estados móviles compara además la salida conjunta con el camino separado GPU y mide profundidad CPU/GPU.
- En las 24 capturas de movimiento de la animación —cámara fija, suelo, dos cubos, niebla y dithering, 320×240— la cobertura global coincidió en todos los cuadros. Sin embargo, en **6 de 24** cuadros hubo un píxel de diferencia de profundidad >`1e-5` entre CPU y GPU, sobre 49.514 píxeles cubiertos por ambas; máximo `0,0031836033`. Se observaron en cambios abruptos del mapa de profundidad, compatibles con bordes de oclusión, pero no se estableció el mecanismo. No ocultar esta discrepancia ni confundir una cobertura global igual con visibilidad idéntica por superficie. Los demás valores por cuadro están en `resultados.csv`.

`visualizaciones/captura-conjunta/` contiene GIF de paleta limitada y APNG RGB verificado cuadro por cuadro. Color y profundidad salen del mismo render de cada backend; las imágenes de profundidad son representaciones en grises remapeadas con ventana fija `[0,97,1]`, no profundidad lineal ni imagen en color. El cubo se mueve y la cámara permanece fija. Las 96 capturas originales (4 por cuadro), CSV y logs están en la evidencia.

## Coste: camino anterior frente a captura conjunta

Dos tandas release, cámara fija, 384×288, Vulkan llvmpipe, dos luces, sin sombras ni niebla, retro 5 bits con dither. Escenas de 3 y 75 objetos. Se comparó `render_with_effects` + `render_depth_readback` (dos renders y dos lecturas) frente a `render_effects_with_depth` (un render, dos copias, una lectura). Para cada carga se comprobaron color y profundidad iguales en el adaptador, se calentaron ambos caminos 8 veces y se hicieron seis parejas alternando orden, con 32 muestras por bloque. Las cifras son medianas de medianas y mediana de diferencias pareadas del tiempo de pared completo, en ms:

| Objetos | Tanda | Dos renders | Captura conjunta | Diferencia pareada conjunta − dos renders |
|---:|---:|---:|---:|---:|
| 3 | 1 | 4,0685 | 3,5555 | −0,5151 |
| 3 | 2 | 4,7457 | 3,7703 | −1,0212 |
| 75 | 1 | 5,9144 | 4,4341 | −1,4471 |
| 75 | 2 | 5,8894 | 4,4663 | −1,4258 |

Un par de 3 objetos en la primera tanda fue más lento con la captura conjunta (+0,2800 ms); hay variabilidad. Las diferencias no son tiempos GPU puros ni FPS, y no predicen el desempeño en hardware físico ni en otra resolución. No se midieron RAM, VRAM o energía. La comparación no demuestra costo cero frente al render de color solo.

## Suites y límites

`cargo test -j1`: 327 aprobadas / 0 fallos / 4 ignoradas. `cargo test -j1 --features gpu`: 332 / 0 / 55. `cargo test -j1 --no-default-features`: 327 / 0 / 4. Se ejecutaron 21 pruebas GPU ignoradas seleccionadas, incluidas 4 nuevas, todas aprobadas en llvmpipe; no se ejecutaron todas las ignoradas. Persiste la advertencia preexistente de importación en `visualizar_materiales_retro`.

Reproducción: `cargo run --features gpu --example visualizar_captura_conjunta -- DIR`, después `python3 examples/armar_captura_conjunta.py DIR SALIDA`. Benchmark: `cargo run --release --features gpu --example medir_captura_conjunta`. No hay pruebas de GPU física, ventanas, DX12, Metal ni máquinas del usuario; no se afirma paridad general. Textura móvil y coplanaridad general continúan pendientes. Juego pausado; sin push.
