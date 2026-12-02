# Nova 3D — corrección de texturas GPU

> Informe histórico de la etapa anterior. La copia de píxeles descrita aquí fue sustituida por versiones compartidas; consulta `INFORME-RECURSOS-Y-VENTANA.md` para el estado actual.

Esta entrega incluye las etapas anteriores (base ligera y correcciones ECS/Arena) y un cambio focalizado en el backend opcional `gpu`. El prototipo de zombis sigue sin cambios.

## Problema reproducido

La agrupación y la caché usaban solo ancho, alto y filtro como huella. Dos texturas de igual tamaño pero colores distintos podían compartir un draw y aparecer iguales; una sustitución o mutación de píxeles podía conservar la textura vieja. Antes de la corrección se ejecutaron tres pruebas offscreen: fallaron las de colores distintos y reemplazo (2 fallos); la de reordenamiento pasaba sin detectar el error porque ambas imágenes eran incorrectas. Se reforzó esta última para exigir que ambos colores sean visibles.

## Cambio

- Los draw calls consecutivos se agrupan solo si los rangos son contiguos y coinciden filtro, presencia de textura, dimensiones y todos los píxeles. Texturas clonadas con contenido idéntico aún pueden agruparse; albedo y especular permanecen en los vértices.
- La caché verifica metadatos y una copia exacta de los píxeles, sin depender de un hash ni de la dirección de memoria. Así detecta modificaciones incluso a través del campo público `Texture::data`, cambios de escena y reordenamiento de objetos dinámicos. El fallback blanco sin textura se distingue de una textura explícita.
- Se descartan entradas del caché correspondientes a índices fuera del tamaño actual de la escena al renderizar. `clear_texture_cache()` sigue disponible, pero no es necesario para esos cambios de textura.
- La subida usa los bytes RGBA existentes mediante `bytemuck`, ya presente como dependencia GPU, evitando una conversión temporal. Ni `Cargo.toml` ni `Cargo.lock` cambiaron; no se agregaron dependencias.

### Compensación importante

Esta solución prioriza corrección con la API actual, donde los píxeles son públicos y mutables. Comparar contenidos puede recorrer las texturas en cada frame y conservar una copia CPU por entrada de caché; no es una optimización de rendimiento demostrada. Tampoco se deduplican todos los recursos de manera global. En una siguiente etapa conviene diseñar assets compartidos con handles y versiones de contenido, medir memoria/tiempos y definir una migración de API. No se midieron FPS, VRAM ni memoria máxima.

## Pruebas verificadas

Linux, Rust 1.100.1, Vulkan **software** Mesa llvmpipe (LLVM 19.1.7, 256 bits; adaptador reportado como `Cpu`). No se utilizó una GPU física ni una ventana.

- `cargo test --locked -j1`: 277 aprobadas, 3 ignoradas, incluidos doctests; antes de la última adición, que afecta exclusivamente a la feature GPU.
- `cargo test --locked --features gpu -j1`: 282 aprobadas, 9 ignoradas; entre las ignoradas están las 6 offscreen que se ejecutaron explícitamente por separado.
- `cargo test --locked --features gpu --test gpu_texture_regression -j1 -- --ignored --test-threads=1`: 6/6 aprobadas en llvmpipe. Cubre texturas distintas de igual tamaño, sustitución, mutación in-place, reordenamiento dinámico, textura de geometría estática, fallback blanco, eliminación de objetos en caché y número de draw calls para texturas clonadas/ distintas.
- La suite con GPU incluye una prueba pura de agrupación por contenido, filtro, fallback y rangos no contiguos, más las pruebas WGSL con Naga.

Para repetir las pruebas offscreen se necesita un adaptador wgpu funcional, físico o software:

```sh
cargo test --locked --features gpu --test gpu_texture_regression -- --ignored --test-threads=1
```

Para forzar lavapipe en Linux, la ruta del ICD puede cambiar según la distribución:

```sh
WGPU_BACKEND=vulkan VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json \
  cargo test --locked --features gpu --test gpu_texture_regression -- --ignored --test-threads=1
```

## Límites y próximos pasos

- Windows, macOS, Metal, DX12, GPU física, visualización en ventana y rendimiento no se probaron en esta etapa. La matriz CI preexistente se añadió antes, pero no se ha ejecutado aquí. Los resultados históricos del proyecto no constituyen validación de esta entrega.
- `set_static_scene` congela geometría y atributos por vértice. Si se reordenan, modifican o eliminan objetos estáticos, debe reconstruirse el lote con `set_static_scene` o desactivarse con `clear_static_batch`; de lo contrario puede mostrar geometría obsoleta o fallar. La prueba estática aquí solo cambia píxeles de textura.
- `render_scene` usa readback síncrono y la profundidad del `Framebuffer` devuelto sigue siendo un valor ficticio; `render_to_views` evita ese readback, pero no se validó una ventana en esta sesión.
- No se evaluó el resto del backend, todos los escenarios de concurrencia, recursos malformados, ni se certificó el motor para producción. Siguen pendientes perfiles reales, gestión eficiente de recursos y pruebas multiplataforma.
