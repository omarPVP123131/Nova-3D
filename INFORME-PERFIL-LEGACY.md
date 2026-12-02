# Nova 3D — ruta CPU ligera y perfil Legacy

Objetivo: preparar Nova para dos clases de equipo: Linux Mint en un Intel i3 de primera generación con 4 GB de RAM y gráficos Intel integrados, y Windows 11 con una GPU moderna. No se probó en ninguna de esas dos máquinas, por lo que la estabilidad y el rendimiento en ellas siguen pendientes. Esta entrega incluye las etapas anteriores; el juego de zombis sigue en pausa.

## Qué se hizo

1. El renderizador CPU evita crear y descartar polígonos temporales al recortar triángulos enteramente dentro del frustum; los que cruzan los límites siguen usando el recorte existente.
2. Si un material usa Gouraud y no hay sombras, se evita interpolar la posición y calcular la dirección a cámara para cada píxel. Con sombras se conserva la posición interpolada. La iluminación Gouraud cambia el aspecto si se elige frente a Phong; esta optimización no cambia la fórmula existente de Gouraud.
3. El framebuffer principal se inicializa con el color de fondo directamente, en vez de llenarse y limpiarse en dos pasos.
4. Se añadió `QualitySettings::legacy()` y un modo **legacy** al ejemplo de ventana CPU: 320×240, sin sombras ni MSAA extra, texturas más pequeñas con filtro nearest, Gouraud, esfera/toroide de menos polígonos, culling y un límite solicitado de 60 FPS. Es un punto de partida, no una garantía de 60 FPS. La ventana se amplía a 640×480 mediante minifb; la imagen es menos detallada.

El modo legacy afecta **ese ejemplo**, no configura automáticamente todos los juegos ni sus escenas. El renderizador CPU no requiere OpenGL; minifb sí necesita una sesión gráfica compatible X11/Wayland u otra implementación de ventana según la plataforma. La vía GPU moderna permanece opcional, independiente y pensada para dispositivos compatibles; no hay selección automática ni fallback automático entre ambos ejemplos. Si el driver solo presenta OpenGL 1.x, no debe asumirse que el backend wgpu pueda usarlo: usar la ruta CPU y comprobar capacidades reales. Una instalación incorrecta o genérica del driver también puede hacer que la versión informada sea menor a la soportada; no se asumió el modelo exacto.

## Ejecutar en Linux Mint con equipo antiguo

Desde la carpeta extraída `nova3d`, con Rust, Cargo y librerías de desarrollo de X11/Wayland instalados:

```sh
RAYON_NUM_THREADS=2 cargo run --locked --release -j1 --example window_demo -- legacy
```

`-j1` limita compilaciones simultáneas, no el número de hilos del juego. `RAYON_NUM_THREADS=2` es un punto de partida configurable para el renderizado CPU; probar 1, 2 y 4 si el procesador y la carga lo permiten. Compilar en 4 GB puede tardar y consumir memoria y espacio; no es una medida de la memoria al jugar. El ejemplo abre una ventana; Escape sale, WASD mueve y clic izquierdo arrastrando cambia la vista. La velocidad de movimiento de este ejemplo depende de los frames y todavía debe mejorarse. No incluye un juego.

Para una ejecución corta de prueba:

```sh
RAYON_NUM_THREADS=2 cargo run --locked --release -j1 --example window_demo -- legacy --frames=120
```

Compara, si quieres, con `-- low`, que usa 480×320. En Mint, `glxinfo -B` (paquete `mesa-utils` si falta) ayuda a identificar renderer, driver y OpenGL; copia la salida para evaluar si hay una ruta de aceleración viable. La ruta CPU no necesita ese comando para funcionar. Wayland/X11 y drivers reales deben comprobarse en tu instalación.

## Ejecutar en Windows 11 con GPU moderna

Con Rust/Cargo y herramientas nativas de compilación instaladas, en PowerShell:

```powershell
$env:WGPU_BACKEND = "dx12"
cargo run --locked --release -j1 --features gpu --example gpu_window
```

Para mipmaps opcionales añade `-- --mipmaps`. El ejemplo reporta adaptador y backend; no se verificaron aquí tu tarjeta, drivers, DX12, FPS ni salida visual en Windows. Puede funcionar de forma distinta según los drivers. El backend CPU también puede ejecutarse en Windows mediante el mismo ejemplo y argumento `legacy`.

## Medición local reproducible

En Linux x86-64, CPU virtual reportada `Intel Xeon @ 2.60 GHz`, 2 hilos Rayon, compilación release, 320×240; cada caso se ejecutó en 3 procesos, con 15 frames medidos por proceso después de un frame de calentamiento. Tabla: mediana de las tres medianas, milisegundos por frame. Antes y después se recompilaron eliminando específicamente los artefactos `release/build/nova3d` entre árboles; una limpieza `cargo clean -p` previa no eliminaba esos artefactos en este entorno, por lo que esa comparación inicial se descartó. Carga y planificación pueden variar.

| Escena | Antes | Después | Comparación |
|---|---:|---:|---:|
| Showcase, Phong | 5,198 ms | 4,491 ms | ≈14 % menos tiempo |
| Showcase, Gouraud | 4,047 ms | 3,463 ms | ≈14 % menos tiempo |
| 48 esferas pequeñas | 6,878 ms | 3,859 ms | ≈44 % menos tiempo |

Los hashes de imagen antes/después coinciden para las tres escenas en esta máquina. También se compararon cinco casos de recorte, sombra, profundidad, normales y supersampling con hashes idénticos antes/después; el caso con sombra sí difiere del caso sin sombra. Logs en `benchmarks/cpu-*.log`. Esto **no** son mediciones del i3 ni de la RTX y no garantizan el mismo beneficio en otra escena o sistema; tiempos de cuadros no equivalen a FPS interactivos. La geometría del perfil legacy cambia deliberadamente frente a los otros perfiles.

Repetir el benchmark en tu PC:

```sh
RAYON_NUM_THREADS=2 cargo test --locked --release -j1 --test cpu_bench_legacy -- --ignored --nocapture --test-threads=1
```

Para comparar contra la entrega anterior, copiar el mismo test a su árbol y usar un `CARGO_TARGET_DIR` distinto para cada versión. El benchmark es sintético y solo mide render de CPU sin ventana ni lógica de juego.

## Validaciones y límites

- `cargo test --locked -j1`: 291 aprobadas, 4 ignoradas, incluidos doctests.
- `cargo test --locked --features gpu -j1`: 296 aprobadas, 14 ignoradas. Las pruebas offscreen se ejecutaron aparte: **7/7 texturas** y **2/2 mipmaps** en Vulkan software llvmpipe, no en una GPU física.
- La ventana CPU legacy dibujó 120 frames en Linux bajo Xvfb/X11. `../visualizaciones/historicas/captura-legacy-xvfb.png` es la captura; no verifica pantalla real, teclado ni ratón físico. El ejemplo se comprobó en cruzado para Windows GNU con `cargo check`; no se enlazó ni ejecutó en Windows.
- Se agregó una prueba virtual de ventana a la configuración CI, pero la CI de GitHub no se ha ejecutado. No se ejecutaron Intel integrada, GPU NVIDIA física, Linux Mint ni Windows 11. No se probó macOS en esta etapa. `Cargo.toml`/`Cargo.lock` no cambiaron ni se añadieron dependencias.
- No se ha demostrado un uso total de memoria ni estabilidad en partidas largas. El renderer sigue creando framebuffers y buffers de geometría por frame; el perfil no implementa LOD automático, carga asíncrona o límites de activos. La gestión de mipmaps sigue siendo síncrona en la ruta GPU si se activan, y el primer frame puede ser costoso. Una migración a carga preparada y pruebas en ambos equipos siguen pendientes.
