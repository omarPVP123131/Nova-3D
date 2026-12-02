# Nova 3D — primera etapa: base ligera y verificable

## Objetivo

Mejorar el motor, no el juego. La meta es escritorio multiplataforma, con dependencias mínimas y ruta gráfica moderna. Esta entrega no pretende que el motor ya sea un producto terminado ni incorpora un renderer PBR nuevo.

## Cambios

- `image`: por defecto solo PNG y JPEG; `image-formats` vuelve a activar los demás formatos de `image`. Es un cambio de compatibilidad deliberado: archivos que no sean PNG/JPEG necesitan esa feature.
- Retirado `winit` de dev-dependencies: no se encontraron usos en el paquete entregado. Se conserva `minifb` para el ejemplo de ventana y `naga` para validar WGSL.
- `Texture::checker` ya no divide por cero cuando se solicitan más celdas que píxeles.
- El parser OBJ rechaza índices de posición inválidos en vez de acceder fuera de rango; pruebas cubren 0, positivos y negativos fuera de rango y `i32::MIN`.
- Añadido `assets/test_cube.obj`, ausente en el archivo recibido y requerido por una prueba de integración existente.
- Corregidos comandos README que apuntaban a ejemplos que no se incluyeron en el archivo. Aclarado que el MSRV documentado anteriormente no está verificado.
- Agregada una matriz CI de Linux, Windows y macOS para tests, compilación GPU y validación WGSL. La matriz no ha sido ejecutada en GitHub Actions durante esta entrega.

## Mediciones reproducidas aquí

En Linux, Rust 1.100.1, `cargo tree -e normal --prefix none | sort -u | wc -l`, features por defecto: **105 → 26 entradas únicas del árbol** incluyendo el paquete raíz. Esto no mide binarios GPU ni todas las combinaciones de features.

Con el mismo compilador y `cargo build --release --bin nova3d`, el ejecutable demo Linux pasó de **6,567,472 a 1,164,544 bytes** (aprox. 82 % menos). Esta medición es solo del demo, sin strip manual, no del juego completo ni de RAM o FPS; varía por plataforma y toolchain.

- `cargo test -j1`: pruebas predeterminadas superadas, con 3 pruebas pesadas ignoradas.
- `cargo test --test texture_formats --features image-formats`: 3 aprobadas.
- `cargo run --example wgsl_check`: 3/3 shaders validados con Naga; esto no es un render GPU.
- `cargo run --release -- --size 256x192 --out smoke.png`: render CPU completado.
- `cargo check --features gpu`: sin completar: el proceso `rustc` al compilar `ash` fue terminado con SIGKILL en el entorno. No hay prueba de que el backend GPU compile o funcione aquí.
- No se probó una ventana real ni se ejecutaron las pruebas sobre Windows/macOS; la matriz es una configuración propuesta, no evidencia de esos sistemas.

## Siguientes pasos recomendados

1. Ejecutar la matriz multiplataforma y corregir fallos reales. Verificar MSRV con una versión concreta de Rust.
2. Recuperar o crear una demo de ventana GPU incluida y medible, sin readback en el render normal. Validar resize y device loss.
3. Auditar caché de texturas y buffers GPU y probar cambios en tiempo real; medir cargas, draw calls, memoria y frame time antes de optimizar.
4. Unificar escena/input/ventana en API útil para aplicaciones externas; perfilar una escena representativa con presupuesto explícito.
5. A partir de la base validada, decidir materiales/iluminación y perfiles de calidad según el hardware objetivo, sin equiparar más efectos con mejor rendimiento.
