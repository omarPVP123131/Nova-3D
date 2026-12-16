# Controlador plano experimental

El módulo `nova3d::flat_controller` extrae del ejemplo técnico un **prototipo reutilizable** independiente del render. No reemplaza `nova3d::physics` ni lo integra con ECS. La demo técnica utiliza este módulo, conserva escena, controles, cámara sin balanceo, interacción y sonido opcional. Ningún juego ni gameplay definitivo.

```rust
use nova3d::{flat_controller::{FlatWorld, walk_delta}, math::Vec3};

fn main() -> Result<(), &'static str> {
    // Rectángulos en X/Z: [mín X, máx X, mín Z, máx Z].
    let cajas = [[-1.0, 1.0, -1.0, 1.0]];
    // Límites admitidos para el CENTRO (incluir la separación de paredes).
    let mundo = FlatWorld::new([-4.7, 4.7, -4.7, 4.7], &cajas, 0.3)?;
    let mut pos = Vec3::new(0.0, 1.55, 3.0);
    let desplazamiento = walk_delta(0.0, 1.0, 0.0, 2.4, 1.0 / 60.0)?;
    pos = mundo.move_center(pos, desplazamiento)?;
    println!("{pos:?}");
    Ok(())
}
```

## Contrato y límites

- Obstáculos rectangulares estáticos de ejes paralelos, en el plano X/Z. El radio representa una **huella cuadrada**, no un círculo: cada obstáculo se expande ese valor en cada eje. Las paredes se representan con límites del centro, que el usuario debe calcular considerando el tamaño de la huella.
- Movimiento barrido por X y luego Z: permite deslizarse y frena cruces de obstáculos por eje, incluso ante un desplazamiento grande. **No es un barrido diagonal continuo**: la trayectoria es primero horizontal y luego vertical en el plano, depende del orden de los ejes y puede diferir de un solver físico. La Y se conserva; `delta.y` no se aplica, aunque debe ser finita. El contacto exacto se acepta.
- Se rechazan valores no finitos, límites degenerados, radio negativo, obstáculos inválidos o expandidos fuera de rango, posición inicial fuera de límites o estrictamente dentro de un obstáculo expandido, y desplazamiento desbordado. El resultado es `Err` y no se modifica la posición del llamador; no hay recuperación de solapamiento ni búsqueda de una posición libre. La demo usa `expect` porque su geometría y entradas son fijas; no copiar ese manejo para entradas no confiables.
- `walk_delta` acota componentes a ±1, normaliza diagonal y conserva entrada parcial; valida datos y no elige una política de tiempo. La demo limita `dt` a 0.1 s y descarta el resto, no usa paso fijo. Sin gravedad, salto, pendientes, muros inclinados, cámaras, reacciones dinámicas, objetos móviles, detección 3D, mapas arbitrarios ni integración física/ECS. La API es experimental y puede cambiar.
- Validación lineal de obstáculos en cada creación y movimiento; la demo recrea el mundo por paso con solo dos cajas. Sin benchmark: no afirmar escalabilidad ni coste despreciable con escenas grandes.

## Comprobaciones

Entorno Linux x86_64, Rust 1.100.1, `-j1`, X11/Xvfb; GPU Vulkan llvmpipe (software). `cargo test --locked -j1 --features gpu,audio --test flat_controller --test demo_tecnica_mvp --test demo_audio`: 5 + 4 + 3 aprobadas. Pruebas nuevas cubren dirección, escala de entrada y diagonal, recorrido grande en ambas direcciones, deslizamiento, pared, altura, orden de obstáculos, entradas inválidas y secuencias aleatorias acotadas (`proptest`). No demuestran corrección universal ni tiempo de ejecución estable.

Se capturó el recorrido automático anterior y posterior al cambio, 150 cuadros, dos interacciones; en CPU y GPU software las imágenes 0, 129, 130, 140 y 149 fueron byte a byte iguales **dentro de cada ruta**. No es paridad universal CPU/GPU. En ventana virtual, teclado sintético W/E/E/Escape generó dos cambios y el monitor de audio digital captó tonos ~662 y ~439 Hz; D por 2.2 s llegó a pared x=2.72, en ambas rutas. GPU se repitió con binario aislado porque una suite concurrente había reemplazado el ejecutable sin feature GPU y el primer intento agotó el tiempo; no se contabiliza como aprobado. No es una prueba de teclado, altavoces o GPU físicos.

Suites: CPU 350 aprobadas, 0 fallidas, 4 ignoradas; GPU 355/0/63; sin features por defecto 350/0/4; GPU+audio 356/0/63. No se ejecutaron todas las ignoradas. Falta validar dispositivos físicos, Mint/i3/4 GB, Windows/RTX, macOS, rendimiento, latencia, memoria, sesiones largas y condiciones de geometría fuera de las pruebas. Ni parches de cobertura ni golden modificados; sin push.
