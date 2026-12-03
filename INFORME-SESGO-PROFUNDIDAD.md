# Sesgo de profundidad por material: evaluación

## Decisión y API

Se conserva como herramienta explícita y limitada para superficies intencionalmente superpuestas; no es una corrección general del z-fighting ni una tolerancia global. Por defecto `Material.depth_bias` es `0.0`. Un valor negativo aproxima a cámara en profundidad normalizada y uno positivo aleja. Ejemplo:

```rust
let mut material = nova3d::Material::matte(nova3d::Color::BLUE);
material.depth_bias = -0.00003; // solo si la escena lo necesita
```

Los valores finitos se limitan a ±0,001; NaN e infinitos equivalen a cero. El desplazamiento opera sobre z/w antes del recorte de cámara; por tanto puede cambiar el recorte de planos cercano/lejano, el valor de profundidad y la niebla que deriva de él. No mueve la geometría ni cambia UV, iluminación o el mapa de sombras: el pase CPU `RenderMode::Depth` y el shader de sombras GPU lo ignoran. El lote estático validado GPU se reconstruye si cambia el valor efectivo. `GpuVertex` aumenta de 76 a 80 bytes; no se midió VRAM. La lectura de profundidad del framebuffer GPU sigue siendo ficticia, no utilizarla para evaluar profundidad.

**Compatibilidad de compilación:** agregar un campo público rompe literales exhaustivos externos de `Material`; agregar `depth_bias: 0.0` o usar `..Material::default()`. Similarmente, quien construya directamente el `GpuVertex` público debe agregar su campo. Los constructores incluidos dan cero. No hay dependencias nuevas.

La distancia normalizada no corresponde a una distancia fija en unidades de mundo: depende de proyección, cámara y distancia. Un ajuste excesivo puede invertir el orden real, hacer desaparecer objetos, afectar niebla o recorte; hay una prueba explícita que lo reproduce con un primer plano 0,00001 unidades por delante. Elegir el valor mínimo suficiente y probar en cada escena; no se garantiza que ±0,001 sea seguro. Sesgos iguales no resuelven coplanaridad entre sí. No se ha probado transparencia, todos los modos/proyecciones ni recorte lejano con este ajuste.

## Prueba visual

Escena 320×240, cámara fija, triángulos inclinados coplanares: uno rojo y otro azul/cian con textura bilineal que se mueve en 24 posiciones; un triángulo verde está 0,08 unidades de mundo más cerca. Se calcula en CPU y GPU Vulkan **llvmpipe software**, no una GPU física. Para cada posición se invierte el orden de objetos. Valores son píxeles del cuadro entero.

| Medida | Sin ajuste | Textura con -0,00003 |
|---|---:|---:|
| Píxeles CPU que cambian al invertir orden, mediana (mín–máx) | 4.562 (3.018–5.530) | 0 (0–0) |
| Píxeles GPU software que cambian al invertir orden, mediana (mín–máx) | 3.078,5 (0–4.994) | 0 (0–0) |
| Diferencia media RGB CPU/GPU, mediana (máx), escala 0–255 | 9,0017 (21,6260) | 0,0037 (0,0070) |
| Píxeles con alguna diferencia RGB >24, mediana (máx) | 3.317,5 (7.903) | 1 (2) |
| Píxeles verdes visibles CPU, mín–máx | 815–815 | 815–815 |

El resultado describe solo esta escena, no paridad general ni la textura móvil en otras condiciones. La regresión también verifica el primer plano contra su máscara aislada, el orden en ambos backends, invalidación del lote validado y mapas de sombra GPU iguales con/sin sesgo. Con niebla y un plano cercano que corta el triángulo, sesgos ±0,001 tuvieron diferencia media RGB 0,00100/0,00101 en este adaptador. Los mapas CPU en modo profundidad son idénticos. La animación APNG RGB sin pérdida y el GIF (paleta limitada) se guardaron en `nova/visualizaciones/sesgo-profundidad/` y se generaron con `examples/armar_sesgo_profundidad.py`; el APNG se verificó cuadro por cuadro contra los originales.

## Costo: comparación limitada

Linux, release, 384×288, dos hilos Rayon, 8 cuadros de calentamiento, 48 muestras/corrida, dos luces con mapas de sombra de 192×192 en cada cuadro, niebla y mipmaps activos. 4 parejas por carga alternando orden; GPU usa llvmpipe Vulkan y lectura síncrona. 79/271 objetos totales; 8 se mueven. Los tiempos son medianas de diferencias pareadas (nuevo menos base o activo menos cero), en milisegundos; no hay presentación y el tiempo GPU incluye espera de trabajo/lectura. Los signos individuales se mezclaron y las dispersiones son apreciables; no concluir mejora ni penalización estable. No se midieron RAM, VRAM ni energía.

| Render principal | CPU 79 | GPU software 79 | CPU 271 | GPU software 271 |
|---|---:|---:|---:|---:|
| Nueva versión por defecto menos base `df97d22` | −0,2598 | −0,1903 | +0,2833 | +0,1774 |
| Sesgo −0,00003 en 8 objetos menos cero, misma versión | +0,2732 | −0,0680 | +0,0960 | −0,0197 |

La última imagen de cada corrida base/nueva con sesgo cero fue idéntica RGBA en ambos backends y cargas; no se comprobaron todos los cuadros de rendimiento. En la comparación activa las imágenes finales también coincidieron: esa escena no fuerza conflicto de profundidad, por lo que mide la ruta activa pero no la sobreescritura de superficies. La evidencia visual de conflictos corresponde a la escena anterior. Cada comparación es por proceso, no un benchmark estadístico concluyente.

## Pruebas y reproducción

- `cargo test -j1`: 322 aprobadas, 0 fallos, 4 ignoradas.
- `cargo test -j1 --features gpu`: 327 aprobadas, 0 fallos, 44 ignoradas (incluye las pruebas de adaptador).
- `cargo test -j1 --no-default-features`: 322 aprobadas, 0 fallos, 4 ignoradas.
- Pruebas GPU ignoradas seleccionadas para sesgo, planos, lote y sombras: ejecutadas por separado en llvmpipe; consultar logs de evidencia para recuentos. No se ejecutaron todas las ignoradas de toda la suite.
- Ejecutar capturas con `cargo run --release --features gpu --example visualizar_sesgo_profundidad -- DIRECTORIO`, y `python3 examples/armar_sesgo_profundidad.py DIRECTORIO SALIDA`. Los comparadores de rendimiento aceptan rutas a ejecutables ya compilados; consultar sus encabezados.

Limitaciones: ninguna GPU física ni Windows/macOS nativo, ventana, dispositivos del usuario o estabilidad prolongada. No se ha descartado de forma general la falla de textura en movimiento. No se modificó el juego ni se realizó push.
