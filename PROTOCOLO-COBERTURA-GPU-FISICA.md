# Protocolo: cobertura aislada en GPU física

**Estado:** preparado y ejercitado con Vulkan llvmpipe, no ejecutado en hardware físico. Es una investigación, no una instalación de producción. No se cambian golden ni código original; el parche se aplica temporalmente en una copia de trabajo de diagnóstico, después se revierte. No ejecutar si hay cambios propios sin respaldar. El bundle Git de este hito contiene historia, fuente y parche; no incluye credenciales ni sincroniza con Drive.

## Qué registrar

Sistema y versión, CPU, RAM, modelo de GPU y VRAM, driver y backend, energía (corriente/batería), y versión de `rustc -V`/`cargo -V`. La primera línea `adapter=` de **ambas** pasadas debe identificar la misma GPU física, backend y tipo `DiscreteGpu` o `IntegratedGpu`. Si dice `Cpu`, llvmpipe, SwiftShader, Microsoft Basic Render Driver o WARP, es software y no es validación física. En equipos híbridos comprobar qué GPU fue elegida; `WGPU_BACKEND` selecciona API, no necesariamente la tarjeta. Ejecución offscreen: no prueba ventanas ni redimensionado. No enviar datos personales, claves, configuración Git o rutas privadas.

El protocolo usa una caja móvil, cámara fija, pasillo procedural texturizado, dos luces puntuales y mapas 192² opcionales; 320×240, ocho estados y cuatro combinaciones (efectos apagados/retro+niebla; sombras apagadas/encendidas), 32 capturas por ruta. No es un juego ni representa todas las escenas. GPU captura color y profundidad real en la misma pasada; no usar el depth ficticio del readback normal. CPU y GPU generan sus propios mapas de sombra. Las dos variantes deben ejecutarse en el mismo adaptador y condiciones; comparar hashes solo entre pasadas del mismo equipo, no exigirlos entre GPUs distintas.

## Preparación y comandos para Linux/macOS (bash)

Instalar Git, Python 3 con Pillow y NumPy, Rust/Cargo compatible con el lockfile y el driver de Vulkan (Linux) o Metal (macOS). Se requiere compilación inicial de dependencias y un C toolchain/librerías de ventana apropiadas al sistema; con 4 GB usar `-j1`, cerrar programas y no compilar variantes simultáneamente. El tamaño `target` es regenerable. Descarga el ZIP del hito de Drive y extrae **solo** `motor-cobertura-visual.bundle` a una carpeta de trabajo. Esta clonación crea una copia nueva de diagnóstico; no ejecutar el parche sobre el repositorio principal.

```bash
git clone --branch diag/cobertura-visual-hardware motor-cobertura-visual.bundle nova-validacion
cd nova-validacion
git status --short --branch             # debe estar limpio
git bundle verify ../motor-cobertura-visual.bundle
rustc -V; cargo -V
export RAYON_NUM_THREADS=2
# En Linux Vulkan: export WGPU_BACKEND=vulkan
# En macOS Metal: export WGPU_BACKEND=metal
mkdir -p evidencia-fisica
cargo run --locked -j1 --features gpu --example auditar_pasillo_cobertura -- evidencia-fisica/base
cargo run --locked -j1 --features gpu --example comparar_showcase_subpixel -- evidencia-fisica/showcase-base
```

Conservar la salida de terminal (o redirigir cada comando a su propio log). Verificar `adapter=` antes de seguir. Después:

```bash
git apply --check experimentos/rasterizador-top-left-1_256.patch
git apply experimentos/rasterizador-top-left-1_256.patch
cargo run --locked -j1 --features gpu,experimental-coverage --example auditar_pasillo_cobertura -- evidencia-fisica/cobertura
cargo run --locked -j1 --features gpu,experimental-coverage --example comparar_showcase_subpixel -- evidencia-fisica/showcase-cobertura
python3 examples/analizar_pasillo_cobertura.py evidencia-fisica/base evidencia-fisica/cobertura
# El analizador debe terminar sin excepción; si los hashes GPU difieren, no emparejar las métricas.
git apply -R --check experimentos/rasterizador-top-left-1_256.patch
git apply -R experimentos/rasterizador-top-left-1_256.patch
git status --short --branch
```

Los resultados generados aparecerán como no rastreados; no hacer `git add` ni borrarlos antes de revisar y respaldar. Si un comando falla, conservar logs e imágenes parciales y revertir el parche manualmente solo si `git apply -R --check` lo permite; no usar reset destructivo. Las imágenes y CSV se pueden comprimir y compartir tras revisar que no contienen información sensible.

## Windows PowerShell

Igual que arriba con Rust/MSVC, drivers actualizados y Python con Pillow/NumPy; extraer el bundle y clonar en una carpeta vacía. Estas instrucciones no se han ejecutado en Windows; errores de dependencias o permisos deben registrarse, no considerarse una aprobación.

```powershell
git clone --branch diag/cobertura-visual-hardware motor-cobertura-visual.bundle nova-validacion
Set-Location nova-validacion
git status --short --branch
rustc -V; cargo -V
$env:RAYON_NUM_THREADS='2'; $env:WGPU_BACKEND='dx12'
New-Item -ItemType Directory -Force evidencia-fisica | Out-Null
cargo run --locked -j1 --features gpu --example auditar_pasillo_cobertura -- evidencia-fisica/base
cargo run --locked -j1 --features gpu --example comparar_showcase_subpixel -- evidencia-fisica/showcase-base
# Antes de continuar, confirmar los códigos de salida y el adaptador físico impreso.
git apply --check experimentos/rasterizador-top-left-1_256.patch
git apply experimentos/rasterizador-top-left-1_256.patch
cargo run --locked -j1 --features gpu,experimental-coverage --example auditar_pasillo_cobertura -- evidencia-fisica/cobertura
cargo run --locked -j1 --features gpu,experimental-coverage --example comparar_showcase_subpixel -- evidencia-fisica/showcase-cobertura
python examples/analizar_pasillo_cobertura.py evidencia-fisica/base evidencia-fisica/cobertura
git apply -R --check experimentos/rasterizador-top-left-1_256.patch
git apply -R experimentos/rasterizador-top-left-1_256.patch
git status --short --branch
```

PowerShell no interrumpe necesariamente tras error de un programa nativo: comprobar `$LASTEXITCODE` tras **cada** comando y detenerse ante cualquier valor distinto de 0. Para Vulkan repetir toda la captura en un directorio distinto con `$env:WGPU_BACKEND='vulkan'`, nunca mezclar con las salidas DX12; igual para otra tarjeta o driver.

## Interpretación y retorno

1. Comparar CPU original y experimental en imágenes reales y CSV. `changed` cuenta píxeles RGB CPU distintos, `closer/farther` si distancia L1 RGB a la misma GPU se reduce/aumenta; no es evaluación perceptual ni prueba de que GPU sea perfecta. Los conteos suman cuadros repetidos. `cpu_gpu_coverage` compara toda la imagen, no máscaras de objetos individuales.
2. El showcase puede cambiar el píxel (82,71), pero el resultado en otro backend puede ser distinto. El golden permanece intacto; el fallo conocido no justifica actualizarlo automáticamente.
3. Guardar resultados, logs `adapter=`, errores y datos de entorno. Pueden utilizarse también `auditar_adyacentes_moviles` y `auditar_geometria_cercana` con ambas pasadas y sus analizadores para investigar bordes y precisión; son pruebas acotadas, no garantía de paridad global.
4. La decisión de adopción necesita revisión visual, compatibilidad de golden, rendimiento pareado en equipos objetivo y pruebas de ventanas. Este protocolo no incluye benchmark, medición de RAM/VRAM ni pruebas interactivas.
