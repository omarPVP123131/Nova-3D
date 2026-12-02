# Niebla por profundidad — CPU y GPU

La niebla lineal es opcional, configurable y compartida (`fog::FogSettings`); no añade dependencias ni modifica el comportamiento de las APIs anteriores. Por defecto está apagada. La distancia es axial en unidades de mundo desde la cámara, no distancia radial: `t=clamp((d-start)/(end-start),0,1)*opacity`; se mezcla RGB con el color indicado. El fondo despejado no recibe niebla; para evitar una línea de horizonte, se puede elegir un fondo cercano al color de niebla. El alfa no participa en la mezcla.

```rust
use nova3d::{Color, SoftwareBackend};
use nova3d::fog::FogSettings;
use nova3d::retro_style::RetroSettings;
let fog = FogSettings { enabled: true, color: Color::rgb(0.35, 0.41, 0.44),
    start: 3.0, end: 13.0, opacity: 0.75 };
// CPU: cpu.render_scene_with_effects(&scene, &camera, RetroSettings::classic(), fog);
// GPU: gpu.render_with_effects(&scene, &camera, RetroSettings::classic(), fog);
// Salida a vistas: gpu.render_effects_to_views(..., retro, fog).
```

Perspectiva y ortográfica usan la misma profundidad de ventana 0..1; perspectiva se lineariza con near/far de cámara y ortográfica se interpola linealmente. GPU usa directamente `@builtin(position).z` del fragmento real, no el readback ficticio. Fog sigue la iluminación y el primer redondeo a RGBA8, y antecede a la cuantización/dithering retro. CPU aplica niebla antes de resolver MSAA; GPU usa una muestra. El fondo pasa después por la cuantización retro. Color/opacity fuera de rango se acotan; rango de distancia inválido, no finitos y near/far inválidos desactivan la niebla; el alfa de `color` no se usa.

## Pruebas y límites

Linux, Rust 1.100.1, wgpu Vulkan llvmpipe (CPU), sin GPU física. `cargo test -j1`: 299 aprobadas, 4 ignoradas; `cargo test --features gpu -j1`: 304 aprobadas, 23 ignoradas. Adicionales con adaptador: ver logs `nova/documentacion/evidencias-niebla/gpu-adicional.log`; incluyen niebla, retro, texturas, mipmaps y vistas redimensionadas, con y sin niebla. El juego dependiente pasó su suite sin cambios. Las pruebas ignoran explícitamente hardware donde no hay adaptador.

Para 24 configuraciones escena 96×72 (3 distancias, 2 luces, 2 proyecciones y retro on/off) error medio RGB CPU/GPU 0,0063–0,0172 sobre 255 (límite de regresión <3). Verificación analítica adicional de miles de píxeles interiores con distancias variadas, tolerancia de 2 niveles de color; una comparación media sola no garantiza precisión por píxel. Los 24 fotogramas de cámara/luz fijas tienen niebla variable, resolución real 320×240, clásica 5 bits/Bayer, snap apagado. Se pueden regenerar con `visualizar_niebla_cpu_gpu` y `tools/crear_visualizacion_niebla.py` (Pillow es solo para composición visual).

La salida framebuffer GPU aún entrega profundidad ficticia 0,5 y alfa opaco: NO usar su profundidad con `fog::apply_fog` u otros efectos; esta etapa no implementa readback de profundidad real. La ruta MSAA de CPU existente no conserva profundidad en el framebuffer final resuelto, por lo que tampoco debe reutilizarse para postprocesos de profundidad; la niebla integrada se aplica antes de resolver. Las vistas GPU de retro/niebla necesitan targets separados y formatos lineales RGBA8/BGRA8; el backend compartido debe usarse serializadamente. Sin pruebas en Windows/macOS ni en los equipos físicos objetivo en esta etapa; sin afirmación de paridad global. Los postprocesos de niebla antiguos permanecen disponibles y usan otras convenciones.

## Medición local orientativa

`cargo run --release --features gpu --example medir_niebla`, 320×240, retro clásico, dos hilos Rayon, 3 warmup y 30 mediciones por caso. CPU mediana apagada 7,617 ms / encendida 8,891 ms; GPU llvmpipe con lectura síncrona incluida 5,726 / 5,740 ms. P90 en log. Son mediciones en un entorno compartido, por bloques secuenciales, sin réplicas ni control de ruido: no predicen FPS o coste en tus equipos, ni comparan GPU física. No se midió consumo ni RAM/VRAM. Comandos y salida completos en `nova/documentacion/evidencias-niebla/`.
