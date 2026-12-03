# Lectura opcional de profundidad GPU real

## Cambio

Se añadió `GpuBackend::render_depth_readback(scene, camera, settings) -> Result<Vec<f32>, String>` con la feature `gpu`. Renderiza **de nuevo** la escena offscreen en un attachment de profundidad temporal `Depth32Float` y lee esa profundidad a CPU de forma síncrona. Es un avance concreto respecto a la limitación anterior, pero **no cambia el framebuffer convencional**: `render_scene`, `render_with_effects` y las demás rutas existentes siguen devolviendo la profundidad ficticia `0,5` cuando el readback de color tiene éxito. No sustituirla por este método de manera implícita ni aplicar sobre ella efectos que requieran profundidad real.

El vector tiene `width × height` valores en orden fila superior primero, dentro de `[0,1]`; 0 es el plano cercano y 1 el lejano o el fondo limpiado. En perspectiva no es distancia lineal. Geometría exactamente en el límite lejano puede ser indistinguible del fondo. Es profundidad de la **pasada principal**, no mapa de sombra. Respeta geometría, cámara, culling, `vertex_snap` normalizado y `Material.depth_bias` (que puede modificar recorte y niebla en el render normal). Los ajustes de cuantización y dither no modifican profundidad. La niebla afecta color, no profundidad, y esta pasada adicional se renderiza sin niebla. La GPU conserva sus demás limitaciones, como la opacidad.

Uso explícito:

```rust,ignore
use nova3d::retro_style::RetroSettings;
let depth = gpu.render_depth_readback(&scene, &camera, RetroSettings::default())?;
let d = depth[(y * gpu.width + x) as usize]; // profundidad normalizada, no distancia
```

La lectura devuelve errores de mapeo/canal como `Err`; errores de validación o pérdida de dispositivo quedan sujetos a la gestión habitual de wgpu. No garantiza que todos los fallos de dispositivo sean recuperables. Se crea un attachment nuevo y un buffer de copia con filas alineadas a 256 bytes; el recurso normal conserva sus flags anteriores, y las llamadas que no usan el método no ejecutan una lectura adicional. El método vuelve a dibujar la escena y actualiza estadísticas de draw calls. La imagen en color y esta profundidad **no proceden de una captura atómica conjunta**: para compararlas no cambiar escena, cámara, settings ni estado del backend entre llamadas. Los efectos que desplazan muestras de color, como aberración cromática, pueden desalinearse de la profundidad geométrica. Serializar renders y cambios de estado porque uniforms y target de color son compartidos. No obtiene la profundidad de targets de ventana externos.

## Pruebas visuales y numéricas

En Linux con `llvmpipe (LLVM 19.1.7, 256 bits) | Vulkan | Cpu`, sin GPU física:

- 48 combinaciones: 257×193 (fila no alineada) y 64×48, perspectiva/ortográfica, recorte cercano/lejano, sesgo −0,001/0/+0,001 y snapping 0/3. Se comparó profundidad de la ruta **shaded CPU** contra el nuevo método GPU: diferencia máxima de profundidad en píxeles visibles en ambas rutas `1,1920929e-7`; máximo de desacuerdo de cobertura 1 píxel por caso. Los tests admiten tolerancias mayores para otros adaptadores; no garantizan paridad global.
- Fondo limpiado a 1 tras cuadros con geometría. Dos superficies solapadas con sesgos opuestos: la menor profundidad ganó en ambos órdenes; 1.113 píxeles comunes mostraron diferencia de profundidad de aproximadamente 0,002. Culling descartó una de las orientaciones; snapping cambió 57 píxeles de cobertura, y cuantización/dither no alteraron profundidad. Se comprobó que el color convencional antes y después era igual y que su profundidad seguía siendo ficticia.
- Escena adicional con suelo y dos cubos, cámara perspectiva fija, 320×240, iluminación ambiente y puntual sin mapa de sombras: 49.514 píxeles visibles en ambas rutas, diferencia de cobertura 0 y máximo error absoluto de profundidad `2,3841858e-7`. Rango GPU visible `0,9874869..0,9971668`.

`visualizaciones/profundidad-gpu.png` contiene capturas reales CPU/GPU software: color arriba y profundidad abajo. La profundidad se remapea linealmente con ventana fija `[0,97,1]` a grises para distinguirla: no es el color original ni una distancia lineal. El negro puede ser fondo o lejanía. Las capturas PNG originales están en el ZIP de evidencia.

## Coste local

El método deliberadamente hace trabajo adicional; no debe suponerse barato. Se midieron dos tandas release en el mismo adaptador software, con 3 objetos, 320×240, sin sombras, una cámara fija, 8 calentamientos, 32 muestras por bloque y seis parejas alternadas por tanda. Comparación: render de color con readback frente a render de color **más** render de profundidad y su readback. Se presenta la mediana de diferencias entre medianas de cada pareja, tiempo de pared del proceso:

| Tanda | Color, mediana de medianas | Color + profundidad, mediana de medianas | Diferencia pareada mediana |
|---|---:|---:|---:|
| 1 | 1,0951 ms | 2,1224 ms | +1,0332 ms |
| 2 | 1,0561 ms | 2,1088 ms | +1,0489 ms |

La diferencia incluye otra pasada completa, creación de recursos, copia y espera, no es solo tiempo GPU de copia. No es FPS, ni una comparación con otro hardware. No se midieron consumo, RAM ni VRAM; por llamada hay al menos 4 bytes por píxel para el vector CPU, otros 4 para el attachment de profundidad y un buffer staging de `align256(width×4) × height` bytes, más overhead del backend. No se midió costo a resoluciones mayores ni hardware real.

## Validación y límites

- `cargo test -j1`: 327 aprobadas / 0 fallos / 4 ignoradas.
- `cargo test -j1 --features gpu`: 332 / 0 / 51.
- `cargo test -j1 --no-default-features`: 327 / 0 / 4.
- 17 pruebas GPU ignoradas seleccionadas aprobadas en llvmpipe, incluidas 4 nuevas, recorte, niebla, retro y sombras; no todas las ignoradas. Persiste una advertencia de importación sin usar en el ejemplo previo `visualizar_materiales_retro`.

Reproducción de capturas: `cargo run --features gpu --example visualizar_profundidad_gpu -- DIR`, seguida de `python3 examples/armar_profundidad_gpu.py DIR SALIDA.png`. Medición: `cargo run --release --features gpu --example medir_profundidad_gpu`. No hay dependencias nuevas ni cambios incompatibles de API; el método nuevo requiere la feature GPU. No se probaron tarjetas físicas, Metal, DX12, ventanas reales ni equipos del usuario. El problema de textura móvil y la coplanaridad general siguen abiertos. Juego pausado, sin push.
