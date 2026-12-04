# Texturas y sombras en movimiento con el prototipo subpíxel

## Decisión y alcance

El prototipo **continúa aislado y no adoptado**. Aplicamos temporalmente `experimentos/rasterizador-top-left-1_256.patch`, medimos frente a la CPU original y a Vulkan llvmpipe, y revertimos íntegramente el parche. No se modificó el golden del showcase, que sigue fallando al activar el prototipo. Mantener ambas rutas de producción como estaban. No se añadió ninguna dependencia Rust ni se modificó ninguna API.

Entorno: Linux x86_64, `llvmpipe (LLVM 19.1.7, 256 bits) | Vulkan | Cpu`, `RAYON_NUM_THREADS=2`. Las capturas se hicieron en release con opt-level=2, LTO desactivado y 16 codegen units; no se midió rendimiento. Las comparaciones se realizan con GPU **software**, no GPU física. Las capturas GPU y los mapas GPU de las dos ejecuciones se comprobaron por SHA-256 de los archivos, no se infiere igualdad entre adaptadores.

## Textura móvil

Reutilizamos `diagnosticar_textura_movimiento`: una superficie triangular con textura, luz ambiente, sin sombras ni niebla, cámara fija, 256×192. Cuatro movimientos (traslación, giro, alejamiento y desplazamiento/repetición UV), 24 estados cada uno, filtro nearest o bilineal, mipmaps encendidos/apagados: **384 pares CPU/GPU por variante**. El interior está definido por cobertura CPU y GPU de la vecindad 3×3, con máscaras blancas; el resto de la unión se clasifica como borde. Se compara color, no el depth ficticio de `render_with_effects`. Las 384 capturas GPU coinciden en ambas ejecuciones según SHA-256 del PNG.

- La suma de diferencias de cobertura CPU/GPU sobre los 384 cuadros bajó de **48 a 0**; es una suma por cuadro y configuración, no píxeles únicos. Cada diferencia original se observó en giro o alejamiento.
- Comparando CPU original y experimental, cambiaron **39 píxeles-cuadro RGB** en 30 de 384 imágenes; máximo 2 en un cuadro. En los 39, el error absoluto RGB sumado frente a la GPU fue menor con el prototipo; no significa que todo el framebuffer coincida.
- La discrepancia interior de mipmaps ya documentada **permanece**. En alejamiento con nearest y mipmaps, cuadro 10/24, 70 de 4.514 píxeles interiores superaron 24/255 en al menos un canal, tanto antes como después; media interior 1,976739/255 en ambas. En bilineal+mips, la mediana de las medias interiores de los 24 cuadros fue 1,035236/255 antes y después. Con UV repetida y bilineal+mips fue 1,146141/255 en ambos. No se activó el parche LOD anterior. El interior se recalcula por variante, por lo que las muestras pueden diferir cuando cambian las máscaras.
- La anterior hipótesis de selección/cálculo de LOD es consistente con estos datos, pero **no queda demostrada una causa universal ni resuelto todo problema de textura móvil**. Un solo triángulo y texturas sintéticas no cubren iluminación compleja, transparencias ni escenas reales.

## Sombra móvil y mapas de profundidad reales

Escena existente `shadow_shared`: suelo y dos cubos, luz ambiente y una luz puntual con un **solo mapa de perspectiva** (no cubemap 360°). Cámara fija, imagen 192×144, mapas 128×128 y 256×256, PCF 1 o 3, bias 0,003, darkness 0,85, sin retro ni niebla. Dos movimientos separados: luz móvil con geometría fija y cubo móvil con luz fija. Cada uno tiene 12 estados, dos tamaños y dos PCF: **96 configuraciones**. La GPU calcula su propio mapa depth y se lee mediante `read_current_shadow_map`; la CPU calcula el suyo en modo Depth. Ambos se vuelven a generar por estado. Para aislar de forma aproximada el efecto de sombra se comparan imágenes con y sin sombra: `(color_sin_sombra − color_con_sombra)` por canal. No es una separación perfecta si cambia la geometría visible o el sombreado.

Los 96 mapas GPU crudos f32 y las 192 capturas GPU on/off coincidieron por SHA-256 entre ambas ejecuciones. Para mapas, cobertura es depth < 1; error depth se mide solo en texels cubiertos por ambas rutas. Los totales siguientes **recuentan las variantes PCF**, aunque el mapa no depende del tamaño del filtro PCF:

| Indicador, suma de 96 configuraciones | CPU original frente a GPU | CPU experimental frente a GPU |
|---|---:|---:|
| Texels de cobertura distinta | 2 | 0 |
| Texels comunes con diferencia depth > 1e-5 | 14 | 6 |
| Píxeles con diferencia >16/255 en algún canal del efecto on/off | 6 | 0 |

Los 6 texels comunes restantes son los mismos tres texels del cuadro de luz móvil 6/12 con mapa 256, contados en PCF 1 y 3; la diferencia depth ronda 1,4e-5. No se ha identificado su causa. El valor de depth normalizado no es una distancia lineal y no debe confundirse con error geométrico en unidades del mundo.

Al comparar CPU experimental contra CPU original, 73 píxeles-cuadro cambiaron con sombras y 8 sin sombras. La diferencia de efecto on/off cambió en 65 píxeles-cuadro, de ellos 6 con más de 16/255 en un canal; en la mayoría de configuraciones no cambió. Ejemplo ilustrado: luz móvil, mapa 128, PCF 1, cuadro 5/12. Un texel común (63,43) cambió su depth CPU de 0,965721607 a 0,914486349; GPU 0,914486229. Cuatro píxeles de pantalla pasaron a quedar más oscuros; con sombras desactivadas no cambió ningún píxel de esa imagen. La evidencia es compatible con una selección de superficie distinta en ese texel de sombra; no demuestra el mecanismo interno de la GPU ni garantiza que el cambio sea deseable en otras escenas.

Una prueba nueva comprueba mapas no vacíos y que el efecto de sombra se mueve para luz y cubo, tanto en CPU como en GPU. No prueba todos los emisores, mapas por luz independientes con este experimento específico, PCF 5, niebla, retro, MSAA ni escenas con muchas mallas. Las pruebas ignoradas seleccionadas incluyen otras pruebas existentes de esas rutas, pero no equivalen a una validación visual exhaustiva de su combinación con el parche.

## Validación

- Estado final, parche revertido: `cargo test -j1` **336 aprobadas / 0 fallos / 4 ignoradas**; `cargo test -j1 --features gpu` **341/0/61**; `cargo test -j1 --no-default-features` **336/0/4**.
- Con parche, `cargo test -j1 --features gpu,experimental-coverage --no-fail-fast`: **341 aprobadas / 1 fallo / 61 ignoradas**. Único fallo: `showcase_visual_regression`, cambio de un píxel conocido y conservado. La nueva prueba CPU pasó.
- En ambas variantes se ejecutaron **18 pruebas ignoradas seleccionadas**, de textura, mipmaps y sombras, incluida la prueba GPU nueva; las 18 pasaron en cada variante. La prueba CPU nueva se ejecutó en las suites normales. Las otras pruebas ignoradas no se ejecutaron en esta etapa. Las GPU aquí usadas son llvmpipe software.
- Una primera compilación de pruebas paralela a otra compilación terminó con `ash` SIGKILL por presión de memoria. Se separaron las compilaciones y se repitieron las pruebas completas con `-j1`; los resultados arriba son los de las repeticiones exitosas, salvo el fallo visual experimental descrito.

## Reproducción y evidencias

`examples/diagnosticar_textura_movimiento.rs` y `examples/diagnosticar_sombras_subpixel.rs` generan capturas y CSV en directorios separados para base y prototipo. Para sombras se guardan también los mapas f32 little-endian, uno por ruta/estado. `examples/analizar_movimiento_subpixel.py TEXTURA_BASE TEXTURA_CANDIDATO SOMBRA_BASE SOMBRA_CANDIDATO CSV_PAREADO` exige igualdad de GPU en los archivos guardados y resume diferencias; requiere numpy y Pillow. `examples/armar_texturas_sombras_subpixel.py` compone la lámina a partir de capturas reales, con recortes ampliados sin interpolación; requiere Pillow y DejaVu. Los mapas/capturas originales, CSV y logs están en el ZIP de evidencias.

Para repetir el prototipo en un árbol limpio: `git apply --check experimentos/rasterizador-top-left-1_256.patch`, aplicar el parche, compilar con `--features gpu,experimental-coverage` y después revertirlo con `git apply --reverse` solo si no se editaron sus archivos. En el árbol entregado, `Cargo.toml`, `src/rasterizer.rs` y `tests/bordes_compartidos.rs` están restaurados. No se hizo push y el juego permanece pausado. Antes de adoptar se necesita resolver la política de compatibilidad visual y probar hardware físico, más escenarios de sombras, mipmaps, sistemas y equipos objetivo.
