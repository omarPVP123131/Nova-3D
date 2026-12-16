# Diagnóstico automático en equipo real

> Documento histórico de la v1. Los resultados de los equipos del usuario se analizaron después; para los cambios v2 y su validación consulte `INFORME-DIAGNOSTICO-V2.md`.

Ejemplo `diagnostico_equipo`, incluido en binarios independientes Windows x86-64 y Linux x86-64. Al ejecutarse, crea una ventana 768×576 con render interno 384×288 y cámara fija. Primero mide sin pedir interacción, crea `INFORME-NOVA-<segundos Unix>.zip` junto al ejecutable (no sobrescribe el archivo si ya existe), intenta abrir la carpeta/seleccionar el informe, y deja la ventana interactiva. Escape termina; B cambia CPU/GPU, N niebla, S sombras, C caché, F filtro de suelo. Los controles no alteran el informe guardado. Si la ventana no puede abrirse, intenta funcionar sin ventana e imprime la ruta en consola. Si el directorio del ejecutable no es escribible, muestra el error: moverlo a una carpeta escribible y reintentar.

Informe contiene metadatos de sistema/arquitectura, cadena de procesador, hilos disponibles, RAM total, adaptador wgpu, IDs y cadenas del driver, tiempos, métricas y capturas PNG sintéticas. No envía nada por red, no recoge archivos personales ni claves; el informe es un ZIP legible y revisable. La memoria GPU, versión concreta de sistema y presentación directa de GPU no se miden. En Windows el identificador CPU puede ser genérico. `estado_gpu=correcto` significa que se completó la ruta del adaptador seleccionado, no que sea físico o que exista paridad general.

Escena fija 384×288, 2 sombras 192×192 PCF3, niebla y mipmaps. Compara CPU/GPU y la ruta cacheada vs forzada al mover una luz y un objeto. En cada backend captura configuración normal, sin niebla, sin sombras, filtro suelo, sin caché y dos movimientos. Mide estático, luz móvil y objeto móvil, con y sin caché, 3 cuadros de calentamiento y 12 medidos; mediana, p90, tiempos individuales ordenados y recuentos de mapas. El tiempo GPU incluye lectura síncrona y no es FPS presentado. Los bloques no son aleatorizados y hay ruido; no equiparar con rendimiento de otro juego. En cualquier falta detectada de GPU se conserva informe CPU e indica error; no se garantiza recuperación frente a terminación abrupta del sistema, driver o proceso.

Pruebas Linux: suite CPU 307/0/4 (pasadas/fallidas/ignoradas), GPU 312/0/36; `shadow_cache` ejecutada explícitamente 2/0/0. Paquete Linux descomprimido: ventana, generación de ZIP al lado del ejecutable y controles B/N/S/C/F/Escape comprobados con Xvfb/llvmpipe; abrir la carpeta mediante `xdg-open` falló en el Xvfb sin gestor de archivos, pero el informe quedó junto al ejecutable. Sin adaptador elegido se guardó informe CPU con error GPU; sin servidor gráfico se produjo informe en consola. Binario Linux enlazado con Zig para ABI glibc: máximo símbolo GLIBC_2.34; no equivale a probar todas las distribuciones ni GPU reales.

Windows: compilación cruzada x86_64-pc-windows-gnu, dependencias PE revisadas. El ejecutable del paquete se ejecutó con Wine en Linux y creó ZIP junto al ejecutable, incluyendo CPU y GPU software. Bajo Wine la capa D3D12 pudo anunciar una cadena NVIDIA emulada: no representa hardware físico. También se vio la ventana y se generó informe bajo Wine, pero el envío de teclas X11 a dicha ventana no fue concluyente; los controles Windows y ejecución en Windows nativo siguen sin probarse. RTX, Mint/i3/4 GB y macOS tampoco se han probado. El binario Windows no está firmado; Windows puede advertir al ejecutarlo.

Dependencia nueva `zip` con funciones predeterminadas desactivadas, solo en dev-dependencies para el ejemplo; no añade dependencia obligatoria al motor consumidor. Las capturas se codifican con `image`, ya existente. No se incluyen telemetría, actualizaciones, descargas, instaladores ni binarios adicionales de terceros.

Compilación fuente:
```
cargo build --release --locked --features gpu --example diagnostico_equipo
```
Para pruebas automatizadas admite `--headless --output=<directorio>`. Registro y capturas de validación: `nova/documentacion/evidencias-diagnostico/`.
