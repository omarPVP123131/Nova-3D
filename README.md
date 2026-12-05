# Nova 3D

Nova 3D es una biblioteca y un conjunto de ejemplos de renderizado 3D en Rust. Incluye un rasterizador por CPU y un backend GPU opcional basado en wgpu. El proyecto está en desarrollo: sus API y comportamiento pueden cambiar, y la compatibilidad y el rendimiento dependen del equipo.

## Inicio rápido

Se necesitan Rust y Cargo, un compilador de C y las bibliotecas de ventana requeridas por `minifb`. La versión probada en Linux es Rust 1.100.1; no se ha establecido una versión mínima. En Debian, Ubuntu o Mint pueden instalarse las dependencias de ventana con:

```sh
sudo apt-get install build-essential pkg-config libx11-dev libxkbcommon-dev libwayland-dev
```

```sh
# Desde la raíz del repositorio:
cargo test --locked -j1
cargo run --locked -j1 --release -- --size 320x240 --out render.png

# Demo técnica con ventana y render por CPU
cargo run --locked -j1 --release --example demo_tecnica_mvp
```

La demo usa **W/A/S/D** para caminar, flechas o clic izquierdo y arrastre para mirar, **E** para interactuar cuando la cruz está verde y **Escape** para salir. No hay balanceo de cámara. La ventana requiere una sesión gráfica.

### GPU y sonido opcionales

```sh
# GPU: requiere un adaptador y controladores compatibles con wgpu.
cargo run --locked -j1 --release --features gpu --example demo_tecnica_mvp -- --gpu

# En Linux, para compilar audio se requiere también libasound2-dev.
cargo run --locked -j1 --release --features audio --example demo_tecnica_mvp -- --audio

# Ambas opciones
cargo run --locked -j1 --release --features gpu,audio --example demo_tecnica_mvp -- --gpu --audio
```

Sin `--audio`, no se abre el dispositivo de audio. Si no está disponible o no se compiló la feature, la demo sigue en silencio. El backend actual solicita muestras `f32`; un dispositivo incompatible puede no abrirse. GPU renderiza fuera de pantalla y lee los píxeles a CPU para mostrar la ventana; no hay fallback automático a CPU y el rendimiento no equivale a presentación GPU directa.

## Componentes

- Matemáticas, mallas, texturas, materiales, iluminación y escenas.
- Rasterizador software; backend GPU opcional con interfaces compartidas para varias capacidades.
- ECS, física básica, utilidades de audio y herramientas procedurales.
- `flat_controller`: prototipo de desplazamiento en plano para obstáculos rectangulares estáticos; no es una implementación de física 3D general. Ver [controlador plano](docs/CONTROLADOR-PLANO.md).

La disponibilidad de un módulo no implica que todas sus funciones estén listas para producción o que exista paridad exacta entre CPU y GPU.

## Desarrollo y pruebas

```sh
cargo test --locked -j1
cargo test --locked -j1 --no-default-features
cargo test --locked -j1 --features gpu
cargo test --locked -j1 --features gpu,audio
```

Las pruebas GPU requieren un adaptador funcional; algunas pruebas de hardware o de larga duración están marcadas como ignoradas. Los resultados locales con Vulkan llvmpipe corresponden a renderizado **software**, no validan una GPU física. Ver [pruebas y limitaciones](docs/TESTING.md).

## Licencia

El código de este repositorio se ofrece bajo [MIT](LICENSE). Las dependencias de terceros conservan sus propias licencias; consulta [licencias de terceros](THIRD-PARTY.md). No se incluyen dependencias vendorizadas.
