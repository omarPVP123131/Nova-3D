# Flujo del motor

Proyecto activo: `/home/user/nova/motor`. Proyecto de juego independiente en `../juego`, por ahora en pausa. No crear una copia de motor por cambio: usar Git y commits acotados. Para instrucciones generales ver `../README.md` y `/home/user/AGENTS.md`.

Cada etapa visual debe incluir capturas o animaciones reales, explicando qué muestran, escena, parámetros y adaptador. Mantener la cámara estable y evitar movimientos exagerados; no inventar una demostración de algo aún no implementado. No guardar miles de imágenes de pruebas en el repo. `../visualizaciones/` conserva los resultados y `tools/` los scripts para reproducirlos.

Primera comparación: `examples/visualizar_luz_cpu_gpu.rs` genera fotogramas de showcase con cámara fija, luz puntual en movimiento y 5 bits + Bayer; `tools/crear_visualizacion_cpu_gpu.py` compone PNG y GIF. Requiere feature `gpu`, adaptador wgpu y opcionalmente Pillow para montar; no son dependencias nuevas del motor.

```sh
cargo run --locked --features gpu --example visualizar_luz_cpu_gpu -- /tmp/nova-frames 24
python tools/crear_visualizacion_cpu_gpu.py /tmp/nova-frames ../visualizaciones
```

El GIF es una secuencia de renders headless, 24 cuadros a 80 ms. El paso de GPU hace readback para exportar imágenes, no es un benchmark; sin niebla y sin snap. La GPU disponible en la prueba fue llvmpipe Vulkan por CPU.
