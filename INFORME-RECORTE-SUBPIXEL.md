# Diagnóstico del showcase y del recorte subpíxel

## Decisión

Se investigó el cambio de un píxel del showcase y se ampliaron las pruebas controladas de geometría junto al plano cercano y de triángulos pequeños. **El prototipo sigue sin adoptarse**: los experimentos se hicieron aplicando temporalmente `experimentos/rasterizador-top-left-1_256.patch`; luego se revirtió y se confirmó que el parche vuelve a aplicar. La ruta CPU predeterminada y la GPU de producción permanecen intactas; no se cambió el hash visual de referencia. Estas pruebas no validan textura en movimiento, sombras ni hardware físico.

## Por qué cambió el píxel del showcase

Showcase existente, cámara fija a 256×192, sin retro ni niebla, con suelo texturizado, esfera, cubo y toroide. En el píxel (82,71), los objetos y triángulos se renderizaron también de manera aislada, con las luces y cámara originales:

| Ruta | Color RGBA | Profundidad normalizada | Objeto observado |
|---|---|---:|---|
| CPU original | (11,26,52,255) | 0,989966393 | cubo, objeto 2, triángulo 0 |
| CPU experimental | (128,115,111,255) | 0,993248701 | suelo, objeto 0, triángulo 0 |
| GPU llvmpipe | (129,117,111,255) | 0,993248820 | suelo; el cubo aislado no cubre el píxel |

Al aislar el cubo, la CPU original cubre ese píxel con los triángulos 0 y 11; cada uno por separado no lo cubre en llvmpipe, ni en la CPU experimental. El suelo por separado sí lo cubre en ambas rutas. Por lo tanto, el color visible cambia porque el cubo deja de tapar ese punto del suelo; no se observó un cambio del sombreado del suelo en CPU en ese píxel.

Como diagnóstico adicional, el modelo de pantalla construido con el clipper y la proyección **CPU** sitúa el centro del píxel aproximadamente 0,000866 píxeles dentro del borde exterior común de ambos triángulos del cubo con sus coordenadas flotantes; al redondear esas coordenadas a 1/256, queda aproximadamente 0,000186 píxeles fuera. La CPU original acepta la cobertura y la experimental no. Esto explica las mediciones aisladas y es consistente con la máscara GPU observada; **no prueba la precisión interna de clipping ni rasterización de todas las GPU**. El hecho de acercarse a llvmpipe en este píxel tampoco aprueba automáticamente un cambio visual en producción.

## Recorte de malla en plano cercano

Quad plano de dos triángulos, perspectiva, cámara fija, near=0,5 y far=30, 97×73, colores rojo/azul, sin niebla ni retro. Los dos vértices de un lado quedan antes del plano cercano. Cuatro pares de distancias izquierda/derecha (0,3/2; 2/0,3; 0,49/0,51; 0,2/3), cinco desplazamientos subpíxel, dos diagonales y dos sentidos de winding: **80 casos**. Se renderizan por separado ambos triángulos y también juntos en ambos órdenes; se compara la profundidad real leída de la GPU y los colores. Los hashes FNV de color y profundidad de las cuatro imágenes GPU fueron iguales entre ejecuciones base y experimental en los 80 casos.

El interior seguro excluye dos píxeles de todos los bordes exteriores y del plano de recorte ideal; la distancia recíproca es lineal en x en esta escena plana. En **139.332 muestras interiores sumadas**, ni CPU original, ni CPU experimental ni GPU registraron huecos. Esa suma recuenta coordenadas entre casos, y no verifica el perímetro ni todas las configuraciones.

| Medida sumada en los 80 casos | CPU original | CPU experimental | GPU |
|---|---:|---:|---:|
| Ambas máscaras de triángulo cubren el mismo píxel | 68 | 0 | 0 |
| Píxeles cuyo color cambia al invertir el orden | 10 | 0 | 0 |
| Decisiones de máscara distintas respecto de GPU, sumando cada triángulo por separado | 4.728 | 0 | referencia |

La última fila incluye el contorno y doble cuenta un píxel si se diferencia en ambas máscaras; no significa 4.728 grietas. Coincidir con este adaptador en estas máscaras no es paridad general. En la captura ilustrada, CPU original frente a GPU difiere en 102 píxeles de color combinados; CPU experimental y GPU coinciden RGB en ese cuadro concreto. Los bordes de la imagen están ampliados sin interpolación.

## Triángulos diminutos

140 casos: 14 semianchos/semialturas de 0,00025 a 2 píxeles proyectados, cinco desplazamientos y dos sentidos; cámara perspectiva, triángulo blanco a distancia 2. Se compara la máscara completa, no solo el centro. Suma de decisiones CPU/GPU distintas: **42 en 24 casos → 0 en 0 casos** con el prototipo; las 140 imágenes GPU tuvieron el mismo hash de color/profundidad entre ejecuciones. Suma de píxeles cubiertos por caso: CPU original 200, experimental 206 y GPU 206; son sumas, no ubicaciones únicas. La regla experimental puede descartar triángulos que colapsan al cuantizar; algunos triángulos extremadamente pequeños pueden dibujarse o no dependiendo de su posición. No se concluye que ese comportamiento sea deseable universalmente.

## Pruebas y límites

- Tras revertir el parche: `cargo test -j2` **335 aprobadas, 0 fallos, 4 ignoradas**; `cargo test -j2 --features gpu` **340/0/60**; `cargo test -j2 --no-default-features` **335/0/4**. Las dos nuevas pruebas GPU ignoradas se ejecutaron aparte y aprobaron con llvmpipe. No se ejecutaron las demás ignoradas en esta etapa.
- Con parche activo: dos pruebas CPU nuevas y las dos GPU nuevas aprobaron. `cargo test -j2 --features gpu,experimental-coverage --test regression` dio **1 aprobada y 1 fallo**: `showcase_visual_regression`, el mismo fallo deliberadamente conservado del hito anterior. No se corrió aquí la suite completa con el parche; el hito anterior la registró con un fallo.
- Linux x86_64; adaptador `llvmpipe (LLVM 19.1.7, 256 bits) | Vulkan | Cpu`; `RAYON_NUM_THREADS=2`, Vulkan software. No hay GPU física, Windows/macOS nativos, ejecución en ventana ni medición de rendimiento nuevos. Texturas móviles y sombras bajo el prototipo siguen pendientes.
- La lámina `visualizaciones/recorte-subpixel-diagnostico.png` reúne capturas reales de la etapa anterior y la actual; el recorte del showcase se amplía 20× y el caso de recorte 3×, sin interpolación. No es una animación.

## Reproducir

Compilar con `--features gpu` y ejecutar `examples/diagnosticar_showcase_pixel.rs` y `examples/auditar_recorte_subpixel.rs` con un directorio de salida. Aplicar el parche y repetir con `--features gpu,experimental-coverage` en otro directorio; después `examples/analizar_recorte_subpixel.py BASE CANDIDATO` verifica la correspondencia de casos y hashes GPU y resume los CSV. La prueba específica es `cargo test --features gpu --test recorte_cercano_compartido`; para sus pruebas GPU usar `-- --ignored --nocapture`. La construcción de la lámina requiere Pillow, DejaVu y el ZIP del hito anterior. Revertir el parche con `git apply --reverse` solo si sus archivos no se modificaron desde la aplicación. Los logs y CSV completos están en el ZIP de evidencias de este hito.

Siguiente paso recomendado: ampliar las pruebas de textura y sombras móviles bajo el parche, luego evaluar GPU física y política de compatibilidad visual antes de decidir si se ofrece como opción soportada. Juego pausado; sin push.
