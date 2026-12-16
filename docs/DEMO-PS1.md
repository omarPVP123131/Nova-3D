# Dos propuestas retro para Nova 3D

Este paquete conserva la base del motor anterior y añade una **escena técnica estática**, no el juego de zombis. Ambas imágenes se renderizaron con el backend CPU real de Nova a 320×240; la comparativa las amplía al doble con nearest para que se aprecien los píxeles. La escena, cámara, luces, niebla y geometría son las mismas.

## Estilos

- **01 PS1 clásica:** filtro nearest en texturas, ajuste de vértices a una cuadrícula de 1 píxel en pantalla y cuantización a 5 bits por canal con tramado ordenado. Los elementos muy pequeños pueden desaparecer o deformarse al ajustarse.
- **02 Retro limpia:** sin tramado ni ajuste de vértices y con filtro bilineal. Mantiene la resolución baja, el bajo número de polígonos y la niebla. Se verá más suave, no más realista.

`../visualizaciones/historicas/muestras-ps1/ps1-clasica.png` y `../visualizaciones/historicas/muestras-ps1/ps1-limpia.png` son los archivos originales a 320×240. `../visualizaciones/historicas/comparativa-ps1.png` contiene esas imágenes ampliadas con rótulos para elegir.

## Reproducir en Windows CMD

Después de extraer el ZIP completo a una carpeta nueva y entrar en su carpeta `nova3d`, donde está `Cargo.toml`:

```cmd
set "RAYON_NUM_THREADS=2"
cargo run --locked --release -j1 --example retro_compare -- muestras-propias
```

El ejemplo guarda ambas imágenes en `muestras-propias`. En Linux se usa `RAYON_NUM_THREADS=2 cargo run ...`. Requiere Rust/Cargo y herramientas de compilación. La primera compilación puede tardar varios minutos. No abre ventana ni genera un ejecutable de juego.

## Qué se implementó y qué no

`SoftwareBackend::render_scene_with_vertex_snap` ofrece el ajuste opcional en coordenadas de pantalla, sin cambiar el render normal cuando se desactiva. `retro_style::apply_color_look` aplica el tramado/cuantización de la clásica; el estilo limpio no modifica colores. El ejemplo configura los materiales y calcula niebla sobre profundidad CPU. No hay dependencias nuevas.

No es una emulación completa de PS1. No se han implementado aquí el mapeo afín de texturas ni las otras particularidades del hardware; el ajuste de vértices solo se muestra en una imagen estática, de modo que su aspecto en movimiento y su coste de animación aún no se han evaluado. Los estilos de esta demo son CPU; no se han implementado en la ruta GPU DX12/Metal/Vulkan. Tampoco se ha medido rendimiento ni probado esta versión en las PC de Omar, ni en una ventana real. La escena y el muñeco son prototipos geométricos, no assets finales.

## Validaciones locales

Linux x86-64, Rust 1.100.1, 2 hilos Rayon. Suite normal 293 aprobadas/4 ignoradas; suite con feature GPU 298 aprobadas/14 ignoradas. 7/7 pruebas offscreen de texturas y 2/2 de mipmaps ejecutadas por separado con Vulkan software llvmpipe (no GPU física). Las imágenes generadas en debug y release coinciden byte a byte en este entorno. No se ejecutaron Windows, Linux Mint, macOS ni GPU física; no se promete rendimiento en ellos.
