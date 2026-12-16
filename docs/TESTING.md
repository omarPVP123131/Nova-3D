# Pruebas

Ejecutar en la raíz del repositorio:

```sh
cargo test --locked -j1
cargo test --locked -j1 --no-default-features
cargo test --locked -j1 --features gpu
cargo test --locked -j1 --features gpu,audio
cargo test --locked -j1 --test flat_controller --test demo_tecnica_mvp --test demo_audio
```

La compilación con `audio` en Linux requiere `pkg-config` y `libasound2-dev`. Las pruebas GPU requieren un adaptador compatible. Los tests ignorados no están incluidos en los comandos anteriores; algunos necesitan hardware, una ventana o más tiempo. No se deben actualizar resultados visuales de referencia automáticamente ante un fallo.

## Alcance de la validación local

En Linux x86_64 se probaron las rutas CPU y GPU Vulkan llvmpipe, que es **software**, no una GPU física. También se probó la demo con una ventana X11 virtual, entrada sintética y salida de audio virtual. Estas pruebas no sustituyen una evaluación de GPU, teclado, pantalla y altavoces reales; tampoco establecen rendimiento o compatibilidad en otros sistemas.

Para una secuencia automática de la demo, con una ventana gráfica activa:

```sh
cargo run --locked -j1 --example demo_tecnica_mvp -- --auto --auto-double --frames=150 --capture-dir=salida-demo-cpu
cargo run --locked -j1 --features gpu --example demo_tecnica_mvp -- --gpu --auto --auto-double --frames=150 --capture-dir=salida-demo-gpu
```

El recorrido usa pasos simulados de 1/60 s: no es un benchmark. La cámara no tiene balanceo. Las carpetas de salida son generadas localmente y no forman parte del repositorio.
