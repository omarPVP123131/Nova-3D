# Auditoría: iluminación y sombras CPU/GPU

> Informe histórico. Para el nuevo modo opcional de dos mapas por luz, véase `INFORME-SOMBRAS-POR-LUZ.md`.

## Resumen

La implementación anterior ya tenía luces ambientales, direccionales, puntuales y focos, un mapa de sombras CPU y un depth pass GPU. Esto no introduce un nuevo sistema completo de sombras. En cambio, se corrigieron dos divergencias reales del shader GPU y se agregaron pruebas y una escena determinista para comparar las rutas:

- **Foco GPU:** el código de spot estaba dentro de una rama de distancia cero del punto y jamás se ejecutaba para focos. Ahora el tipo spot tiene su propia rama. Antes de corregir, el test detectó 0 píxeles iluminados frente a CPU; tras corregir, detecta el cono, su desplazamiento y diferencias medias de 0–0,0003/255 en esta escena. También comprueba que el punto siga iluminando.
- **Luz intensa y sombra:** CPU limita la iluminación a [0,1] antes de oscurecer; GPU lo hacía después, blanqueando algunas sombras bajo luz intensa. Se alineó el orden GPU cuando hay sombra. Test con el mismo mapa: error medio 0,4424 antes y 0,0000/255 después en la escena medida.

No se cambiaron APIs ni dependencias. La corrección de GPU altera deliberadamente la imagen en casos afectados. El `shadow_cull_front` de `SoftwareBackend` **no se usa** en la pasada de mapa mostrada; ambos depth passes de la prueba usan culling apagado. Se corrigió además un comentario que afirmaba conservar ambiental: la fórmula existente oscurece la suma completa, no separa la luz ambiental.

## Uso y límites de configuración actuales

El ejemplo `visualizar_sombras_cpu_gpu` crea cada frame un mapa CPU con `SoftwareBackend` en modo `Depth` desde una cámara de luz, y un mapa GPU independiente mediante `GpuBackend::render_shadow_map_on_gpu`. Se aplica la misma matriz, 256×256, bias 0,003, PCF 3 y darkness 0,85. CPU activa sombras asignando `shadow_map`, `shadow_width/height`, `shadow_vp`, `shadow_bias`, `shadow_pcf` y `shadow_darkness`; se apagan con `shadow_map = None`. GPU las activa con su método y las apaga con `clear_shadows`. Es responsabilidad de la aplicación actualizar el mapa y la matriz cuando se mueven escena/luz y serializar el uso del backend. **No hay un ajuste unificado validado**: los campos/métodos existentes aceptan valores sin validación completa. Usar dimensiones válidas no nulas y mapas del tamaño correcto; PCF pequeño impar, por ejemplo 1 o 3; bias y oscuridad finitos y adecuados. Valores extremos pueden causar fallos, costo excesivo o artefactos.

La escena tiene una luz puntual móvil y una cámara de sombra en perspectiva mirando al área de interés: **un solo mapa no cubre 360°**. No son sombras omnidireccionales de cubemap. Un único shadow map oscurece toda la iluminación combinada, incluida la ambiental y otras luces: no vincula físicamente cada sombra a una luz individual. En los bordes del frustum no se proyecta sombra; el bias, resolución y PCF pueden provocar acné, separación o bordes dentados. La ruta GPU usa sombreado de su shader principal; no se certifican los modos CPU Flat/Gouraud como equivalentes. GPU admite hasta ocho luces, CPU no tiene ese mismo límite. Ni sombras múltiples ni luz/sombra volumétrica se añadieron aquí.

## Evidencia visual

`examples/visualizar_sombras_cpu_gpu.rs` genera 24 fotogramas reales 320×240, cámara y geometría fijas, luz puntual móvil, sin niebla ni snapping; cada ruta genera su propio mapa. `tools/componer_sombras_cpu_gpu.py` crea GIF de comparación CPU/GPU (24 × 120 ms), PNG comparativo y control CPU sombras apagadas/encendidas; Pillow se requiere solo para componer. El render GPU disponible es Vulkan **llvmpipe, CPU software**, no hardware físico. En esos 24 cuadros el error medio RGB es 0,0000–0,0013/255; no implica igualdad general ni elimina diferencias en bordes de sombra.

```sh
cargo run --features gpu --example visualizar_sombras_cpu_gpu -- frames-sombras
python tools/componer_sombras_cpu_gpu.py frames-sombras visualizaciones-sombras
```

## Pruebas

Linux con Rust 1.100.1: `cargo test -j1`: 299 aprobadas, 4 ignoradas; `cargo test --features gpu -j1`: 304 aprobadas, 27 ignoradas. Se ejecutaron 13 pruebas explícitas GPU offscreen: sombras con mapas CPU y GPU propios, movimiento verificado mediante máscara, PCF 1/3, apagar, foco/punto, iluminación intensa, niebla/retro, tamaños de salida, regresiones de niebla y retro; todas pasaron. La prueba de foco mejorada está en `spot-final.log`. Juego en pausa: 5 pruebas pasaron. Logs en `nova/documentacion/evidencias-sombras/`. Pruebas a dos resoluciones no son una prueba de resize de ventana ni de GPU física. Windows/macOS y equipos objetivo no se ejecutaron.

## Medición local limitada

`RAYON_NUM_THREADS=2 cargo run --release --features gpu --example medir_sombras`: escena fija 320×240, mapa 256×256, PCF 3, 3 calentamientos y 30 cuadros/caso, bloques secuenciales. En Vulkan llvmpipe: CPU apagadas mediana 2,593 ms / encendidas 4,265 ms; GPU apagadas 1,305 ms / encendidas 3,030 ms. Los casos con sombras incluyen generar el mapa cada cuadro; GPU incluye readback síncrono de imagen en ambos casos. El ensayo final se repitió después de terminar las otras pruebas; hay ruido, poca muestra, sin uso de RAM/VRAM ni potencia. No representa FPS o costo en PC antiguo ni RTX. Hay que medir en hardware antes de fijar presupuesto.
