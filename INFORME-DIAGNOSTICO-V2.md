# Diagnóstico automático v2: adaptadores y efectos

## Objetivo y uso

La aplicación `examples/diagnostico_equipo.rs` se ejecuta sin configuración y produce, junto al ejecutable, `INFORME-NOVA-<segundos Unix>.zip`, con texto y capturas sintéticas. Intenta abrir la carpeta al terminar. Los controles interactivos anteriores siguen siendo opcionales; no afectan al informe. Sin acceso a carpeta escribible no puede guardar; si no se abre la ventana intenta operar sin ella. No envía datos por red. Cambios solo en demo/documentación; no se tocó el juego ni el renderizador. Está basada en `24966cd` y conserva las pruebas originales.

## Inventario de adaptadores

Enumera wgpu para Vulkan y GL en Linux, Vulkan/DX12/GL en Windows y Vulkan/Metal/GL en macOS, registrando nombre, clase, IDs, driver y cantidad, o fallo de enumeración capturable por API. Cada API se inspecciona por separado y el mismo hardware puede aparecer más de una vez. El inventario ignora filtros de entorno para ofrecer más contexto, pero informa únicamente si existen WGPU_BACKEND, WGPU_ADAPTER_NAME y WGPU_POWER_PREF, sin copiar sus valores. La selección del adaptador que se mide usa el método previo y respeta las variables existentes; **no cambia automáticamente** ni prueba render en cada adaptador. Lista incompleta, controlador inaccesible, selección de software, fallo nativo/abort del driver o caída del proceso son posibles; no garantiza encontrar todos los dispositivos ni recuperar un informe ante terminación abrupta.

Añade versión de Windows consultando RtlGetVersion, o PRETTY_NAME de `/etc/os-release` en Linux; registra RAM total, CPU, número de hilos disponibles y driver. No recoge archivos personales ni credenciales. Windows puede ofrecer una identificación genérica de CPU. Puede contener detalles de equipo que el usuario puede revisar antes de compartir.

## Medición por efecto

Además de conservar los escenarios estático, luz móvil y objeto móvil del diagnóstico v1, realiza cuatro pares por efecto, con orden AB BA AB BA. En cada bloque se efectúan tres calentamientos y 12 cuadros medidos, guardando todas las muestras ordenadas, mediana, p90, recuentos de mapas y la mediana de las cuatro diferencias pareadas B−A. Todos los bloques usan cámara y escena fijas, 384×288, texturas bilineales con mipmaps activos. La medida GPU incluye readback síncrono; no mide presentación ni FPS reales. Capturas visuales siguen siendo las de la prueba anterior.

- Niebla: A sin niebla ni sombras ni filtro de suelo; B añade solo niebla.
- Sombras cacheadas: A sin niebla ni sombras ni filtro; B añade dos mapas 192×192 PCF3 cacheados, estáticos y precalentados. No mide aquí el costo de mover objetos o luces; para ello están los escenarios previos.
- Filtro de suelo: A sin niebla ni sombras ni filtro; B activa anisotrópico aproximado 4 muestras con mipmaps para la escena, no solo el suelo.
- Caché de sombras: A regenera ambos mapas; B habilita caché; ambos sin niebla ni filtro, con dos sombras y escena estática.

Los deltas son dependientes del entorno y no suman necesariamente el coste del perfil completo. Cuatro pares son una muestra limitada en una sola ejecución; los bloques compensan parcialmente efectos del orden pero no garantizan significancia, estabilidad ni rendimiento sostenido. No se mide por separado el coste de mipmaps. El programa no asigna aún un perfil de calidad automáticamente.

## Validación realizada

Suites con el mismo motor: CPU 307 aprobadas / 0 fallidas / 4 ignoradas; GPU 312 / 0 / 36; prueba GPU de caché ejecutada explícitamente 2/0/0; juego 5/0/0. La modificación posterior a las suites solo añadió consulta de versión de SO; binarios definitivos sí se compilaron y ejecutaron incluyendo esa consulta.

Linux x86-64: build release enlazado a ABI glibc máxima 2.34; ejecución con Xvfb y Vulkan llvmpipe software, ZIP íntegro, 14 capturas, 64 bloques de efecto (32 por ruta), 12 muestras y orden de bloques validados. También probadas la ventana con B/N/S/C/F/Escape, recuperación sin adaptador seleccionado y fallback sin ventana. La apertura automática de carpeta falló en Xvfb por ausencia de gestor de archivos, pero se creó el ZIP al lado del ejecutable. No se certifica compatibilidad con todas las distribuciones o controladores.

Windows x86-64: compilado cruzado y ejecutado bajo Wine con Xvfb; ZIP válido, información de versión y 64 bloques revisados. En Wine DX12 puede anunciar una NVIDIA emulada; no es evidencia de tarjeta física. Paquete y controles Windows no probados en Windows nativo para esta versión. En la v1, el informe del usuario sí identificó una RTX 3070 Ti física en Windows; en Linux i3 se seleccionó llvmpipe. No se extrapolan los resultados de v1 a los efectos aislados de v2.

Las pruebas de dispositivo para cada adaptador, medición de uso real de memoria/VRAM, test de presentación de GPU a ventana nativa, estabilidad prolongada y binario macOS siguen pendientes. Registros en `nova/documentacion/evidencias-diagnostico-v2/`; no se envió ninguna información automáticamente.
