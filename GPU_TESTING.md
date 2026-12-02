# GPU Backend — Protocolo de Pruebas (wgpu 22)

> **Estado**: 
> - **Ronda 1 (sandbox)**: compilación verificada (0 errores, 0 warnings en ambas
>   configuraciones) y shader WGSL validado con naga.
> - **Ronda 1 (hardware real)**: ✅ **APROBADA** — RTX 3070 Ti vía Vulkan,
>   similitud pipeline **100.0%** (diff media 0.0/255 — píxeles idénticos al CPU),
>   392 FPS @ 800x600 con readback. Ambos PNG generados sin errores.
> - **Ronda 2 (hardware real)**: ✅ **APROBADA** (una prueba queda pendiente):
>   - Prueba A (visual): ✅ — suelo blanco plano y esfera monocroma en GPU eran
>     lo esperado en v1 (sin texturas GPU). El "brillo especular desplazado" y la
>     "muesca en el borde del suelo" se analizaron píxel a píxel: el brillo está
>     en el MISMO píxel con la MISMA intensidad en ambas imágenes, y el borde del
>     suelo es IDÉNTICO columna por columna — la "muesca" es el flanco de la
>     esfera cruzando la línea del borde lejano del plano, camuflado por el
>     tablero en la versión CPU (ver `tools/round2_analysis.py`).
>   - Prueba B (estabilidad): ✅ — 392/424 FPS (±8%), similitud determinista.
>   - Prueba C (DX12): ⚠️ **inconclusa** — se corrió con los archivos viejos
>     (sin la línea "Tip:" en el encabezado; compiló en 0.31s sin recompilar).
>     Se repite en la Ronda 3.
>   - Prueba D (suite): ✅ — 168 passed, 0 failed en MSVC.
> - **Ronda 3 (hardware real)**: ✅ **APROBADA** — texturas GPU con similitud
  **100.0%** (diff media 0.1/255) en **ambos backends** (Vulkan 380 FPS,
  Dx12 656 FPS — el readback por DX12 es más rápido en la RTX 3070 Ti).
  M7-94 (texturas) cerrada; matriz de backends Vulkan+DX12 validada.
- **Ronda 4 (hardware real)**: ✅ **APROBADA** — sombras inline con similitud
  **96.8%** (diff media 2.0/255) en ambos backends (Vulkan 383 FPS, Dx12 609
  FPS); el muestreo de sombras cuesta ~0 FPS. M7-95 cerrada.
- **Ronda 5 (hardware real)**: ✅ **APROBADA** — shadow pass 100% GPU: paridad
  de mapas **100.00%** (diff 0.000001), mapa generado en **4.4x/2.6x menos
  tiempo** (Vulkan/DX12), y muestrear el mapa GPU da **la misma imagen** que el
  mapa CPU (96.8% ambos). Benchmark dinámico: 321 FPS (Vulkan) / 517 FPS (DX12).
  M7-96 cerrada.
- **Ronda 6 (hardware real)**: ✅ **APROBADA** — winding validado: **CCW**
  (cull CCW 96.7% vs control 96.0%; el incorrecto CW dio 34.3% — borró el
  suelo tal como se predijo). Culling dio +18% FPS (380 vs 321). M7-97 cerrada.
- **Ronda 7 (hardware real)**: en curso — **ventana GPU en tiempo real**
  (winit 0.30 + superficie wgpu, SIN readback).
- **Ronda 8 (hardware real)**: ✅ **APROBADA** — pack de terror con **96.6%**
  de paridad (2.3/255); regresión completa idéntica; **ventana validada:
  165 FPS (vsync) con 0.13 ms de render** (~7.700 FPS de capacidad, 20x el
  camino offscreen con readback). Rondas 7 y 8 cerradas.
- **Ronda 9 (hardware real)**: en curso — **terror FX EN LA VENTANA**
  (`render_fx_to_views`: escena → textura intermedia → pass de efectos →
  superficie, con grain animado en vivo y tecla F para alternar).
  vignette + scanlines + grain + aberración cromática en UN fullscreen pass,
  con paridad contra la cadena CPU (`cargo run --example wgsl_check` valida
  los 3 shaders con naga sin GPU).

---

## Ronda 5 — Shadow pass 100% GPU (M7-96)

El shadow map ahora puede generarse ENTERAMENTE en la GPU con un pipeline
depth-only propio (`render_shadow_map_on_gpu`): luces dinámicas sin pagar el
render CPU del mapa. El mapa pasa a textura `Depth32Float` (formato estándar
de shadow maps) y `vs_shadow` aplica el puente de profundidad EN SHADER
(z' = (z+w)·0.5) para que los valores GPU caigan en la MISMA escala que el
mapa CPU — el muestreo no distingue el origen.

Verificado en sandbox: ambos shaders validan con naga; test espejo del
muestreo intacto; receta CPU intacta (`shadow_check`).

```powershell
# 0) Copiar: src/gpu_backend.rs y examples/gpu_demo.rs

# 1) Vulkan (automático)
cargo run --release --features gpu --example gpu_demo

# 2) DX12
$env:WGPU_BACKEND="dx12"
cargo run --release --features gpu --example gpu_demo
$env:WGPU_BACKEND=$null
```

Qué reportar (en orden de importancia):

1. **Shadow map CPU vs GPU (ms)** — la aceleración de generación del mapa
   (esperado: la GPU 10-100x más rápida; es el argumento de las luces dinámicas)
2. **Paridad de mapas** — % de texels dentro de tolerancia 0.0005
   (esperado alto, 95-99%; los bordes de silueta difieren por rasterizado)
3. **Similitud mapa CPU** (~96.8%, como Ronda 4) y **similitud mapa GPU**
   (esperado 94-97%: los bordes de sombra pueden moverse 1 px)
4. **FPS del benchmark dinámico** (shadow pass + render + readback por frame)
5. Si las sombras se ven en la misma posición/forma en `gpu_render.png` y
   `cpu_render.png`

(Histórico — aprobada en hardware.) La GPU muestrea el shadow map en el
fragment shader, replicando `rasterizer::shadow_factor` al detalle:
bounds-check NDC (fix del "cuadrado gigante"), flip de Y, PCF con clamp,
`1 - (sombreados/total) × darkness` y la atenuación `lit × sh + lit × (1-sh) × 0.3`.

Verificado en sandbox: shader valida con naga; **test espejo** (traducción del
WGSL a Rust = `shadow_factor` del CPU, test permanente en `rasterizer.rs`);
receta end-to-end (`examples/shadow_check.rs`: 100% de cobertura del mapa,
8.48% de píxeles oscurecidos).

```powershell
# 0) Copiar: src/gpu_backend.rs y examples/gpu_demo.rs

# 1) Vulkan (automático) — con texturas + SOMBRAS
cargo run --release --features gpu --example gpu_demo
#    → AMBAS imágenes (gpu_render.png y cpu_render.png) deben mostrar las
#      sombras de esfera/cubo/toro en el suelo, con el mismo borde suave
#    → Similitud esperada >90% (los píxeles justo en el borde de la sombra
#      pueden decidir distinto por precisión de la interpolación)

# 2) (opcional) DX12
$env:WGPU_BACKEND="dx12"
cargo run --release --features gpu --example gpu_demo
$env:WGPU_BACKEND=$null

# 3) (opcional, sin GPU) verificación de la receta de sombras en CPU
cargo run --example shadow_check
```

Qué reportar: las salidas de consola (ambas si pruebas DX12), la similitud,
y si las sombras se ven IGUAL en ambas imágenes (posición, suavidad, oscuridad).

Variables de entorno soportadas (implementadas por nosotros; wgpu 22 no
las aplica solo):

| Variable | Valores | Default |
|---|---|---|
| `WGPU_BACKEND` | `vulkan`, `dx12`, `gl`, `metal`, `all` | `all` |
| `WGPU_POWER_PREF` | `low`, `high`, `none` | `high` |
| `WGPU_ADAPTER_NAME` | substring del nombre del adapter | (ninguno) |

---

## Ronda 6 — Culling + validación de winding (M7-97)

Tres pipelines (sin culling / cull Back con front CCW / cull Back con front CW)
seleccionables con `set_backface_culling`. El demo mide la similitud de los
tres contra la referencia CPU (que ahora cullea backfaces, como showcase_live).
**El modo cuya similitud coincida con el control (sin culling) ES el winding
correcto** — el incorrecto borra el suelo (plano de una cara) y oscurece los
objetos (se ven sus back faces con normales invertidas), imposible de confundir.

```powershell
# 0) Copiar: src/gpu_backend.rs y examples/gpu_demo.rs

cargo run --release --features gpu --example gpu_demo
# (opcional con DX12: $env:WGPU_BACKEND="dx12" y re-ejecutar)
```

Qué reportar: las tres similitudes de la sección "Validación de culling", la
línea "→ WINDING VALIDADO", los FPS del benchmark (ahora con culling) y que
`gpu_render.png` siga viéndose igual que `cpu_render.png`.

---

## Ronda 7 — Ventana GPU en tiempo real (sin readback)

La escena se renderiza DIRECTO a la superficie de la ventana (swapchain): el
readback GPU→RAM desaparece del camino crítico. winit 0.30 + wgpu 22, con
culling CCW validado y shadow pass GPU por frame (ciclo día/noche activo).

```powershell
# 0) Copiar: src/gpu_backend.rs, examples/gpu_window.rs, examples/gpu_demo.rs
#    y Cargo.toml (añade winit = "0.30" a dev-dependencies)

# 1) REGRESIÓN primero: el offscreen refactorizado debe dar los mismos números
cargo run --release --features gpu --example gpu_demo
#    → espera: similitudes 96.0/96.0/96.7/34.3% y ~380 FPS (como Ronda 6)

# 2) LA VENTANA:
cargo run --release --features gpu --example gpu_window
```

Qué verificar en la ventana:
1. **Se abre** y muestra la escena del showcase (esfera a cuadros, cubo azul,
   toro dorado, suelo a tablero) renderizada por la GPU
2. **Controles**: WASD mueve, click+arrastrar mira, ESPACIO/SHIFT sube/baja,
   L congela/activa el ciclo día/noche, ESC sale
3. **Ciclo día/noche**: el sol orbita, la luz cambia de color/intensidad y
   LAS SOMBRAS SE MUEVEN en tiempo real (shadow pass GPU por frame)
4. **Título de la ventana**: FPS (limitados por vsync a tu monitor) + el costo
   REAL de render en ms (esperado < 1.5 ms — comparado con los 2.6 ms que
   costaba el readback)
5. **Resize**: redimensionar la ventana no debe truena ni deformar la imagen
6. Sin ghosting/artefactos, movimiento suave

Qué reportar: consola de ambos demos + qué se ve en la ventana + el par
FPS/render-ms del título + si el resize funciona.

---

## Ronda 8 — Pack de terror en GPU (M7-98)

`render_with_fx(scene, camera, &GpuFxParams)`: escena → textura offscreen →
UN fullscreen pass con vignette → scanlines → grain → aberración cromática
(el orden exacto de la cadena CPU) → readback. Todo determinista: el grain es
un offset uniforme por frame (como showcase_live), así que GPU y CPU deben
coincidir salvo en los píxeles que ya diferían por las sombras.

Se puede probar JUNTO con la Ronda 7 en la misma sesión (el demo gpu_demo
incluye la sección fx; gpu_window es independiente).

Qué verificar: `gpu_fx.png` y `cpu_fx.png` con bordes oscuros (vignette),
líneas CRT, imagen ligeramente más oscura (grain -18) y canal rojo/azul
desplazado 2 px. Similitud esperada ≈96%.

---

## Ronda 9 — Terror FX en la ventana (tiempo real)

`render_fx_to_views` encadena escena → textura intermedia → pass de efectos →
superficie, todo en GPU y sin readback. El demo `gpu_window` ahora arranca con
el pack de terror ACTIVO y grain animado (LCG de showcase_live). **Tecla F**
alterna los efectos al vuelo.

```powershell
# 0) Copiar: src/gpu_backend.rs y examples/gpu_window.rs

cargo run --release --features gpu --example gpu_window
```

Qué verificar:
1. La ventana abre CON los efectos: bordes oscuros, líneas CRT, grain vivo
   (ruido que cambia cada frame), rojo/azul desplazados
2. **F** alterna los efectos instantáneamente (sin tronar)
3. El render-ms del título apenas sube vs sin FX (esperado < 0.3 ms)
4. El ciclo día/noche (L) sigue funcionando con los efectos puestos
5. Resize sigue funcionando

---

## 1. Comandos base

```powershell
cd nova3d

# Build con el feature GPU (wgpu 22 ya está en Cargo.lock — no descarga nada nuevo)
cargo run --release --features gpu --example gpu_demo

# (opcional) verificación sin ejecutar: compila lib + bin + ejemplo
cargo check --features gpu --example gpu_demo

# (opcional) tests completos incluyendo la validación del shader WGSL con naga
cargo test --lib --features gpu
```

> Nota: se añadió `naga = "22"` como dev-dependency (solo afecta a `cargo test`;
> wgpu ya lo descarga, así que no es una descarga nueva).

## 2. Qué deberías ver en consola

```
=== Nova 3D — GPU Backend (wgpu 22) ===
Inicializando GPU...

GPU detectada : <nombre de tu GPU> | Dx12 (o Vulkan) | DiscreteGpu
Backend       : wgpu-gpu
Resolución    : 800x600 (RGBA8 + Depth32F, sin culling, sin sombras)

✅ Imagen GPU guardada : gpu_render.png
Renderizando referencia CPU (software renderer)...
✅ Imagen CPU guardada : cpu_render.png

=== Verificación CPU vs GPU ===
Similitud pipeline (CPU sin texturas vs GPU) : XX.X%  (diff media X.X/255)
Similitud visual   (CPU con texturas vs GPU) : XX.X%  (diff media XX.X/255)
...

=== Benchmark GPU (render + readback a RAM) ===
Frames renderizados : 300
Tiempo total        : X.XXX s
Por frame           : X.XXX ms
FPS                 : XXXX
```

### Cómo leer cada número

| Salida | Qué significa | Qué esperar |
|---|---|---|
| `GPU detectada` | Tu adaptador real + backend (Dx12/Vulkan) + tipo | Tu GPU dedicada, `DiscreteGpu` |
| `Similitud pipeline` | % de píxeles casi iguales (±16/255) entre GPU y CPU **sin texturas** | **>85%** = geometría + matrices + iluminación correctas |
| `Similitud visual` | Lo mismo pero contra el CPU **con texturas** | Más baja (60-85%) — normal: el suelo CPU tiene tablero, la GPU aún no samplea texturas |
| `FPS` | Render + readback a RAM por frame | Cientos/miles; el readback domina el tiempo |

## 3. Qué verificar en las imágenes

Abre `gpu_render.png` y `cpu_render.png` lado a lado. En `gpu_render.png`
deberías ver:

- ✅ **La misma escena del showcase** (esfera, cubo, toro, suelo) vista desde el
  mismo ángulo, **sin estar volteada** ni media-rebanada
- ✅ Iluminación igual al CPU: luz direccional + ambiente + puntual con
  atenuación, brillos especulares en el cubo/toro
- ✅ Fondo del mismo color que el CPU (cielo)
- ⚠️ **Suelo de color PLANO** (sin el patrón de tablero) — esperado: la GPU v1
  no samplea texturas todavía
- ⚠️ **Sin sombras** — esperado: las sombras inline del CPU aún no tienen
  contraparte GPU (fase siguiente)

### Señales de alarma (repórtalas si las ves)

| Síntoma | Causa probable |
|---|---|
| Pantalla negra / solo fondo | Pipeline dibuja nada: revisar matrices o buffers |
| Imagen volteada arriba/abajo | Convención Y (no debería pasar — ya está puenteada) |
| Objetos cortados a la mitad por un plano | Rango de profundidad (ya está puenteado, sería bug del puente) |
| Geometría "dentro-fuera" (agujeros) | Culling/winding (v1 no hace culling, no debería pasar) |
| Colores muy distintos (más claros/lavados) | Formato sRGB vs lineal (v1 usa Rgba8Unorm lineal) |
| Pánic de wgpu con "validation error" | Copiar TODO el mensaje — dice exactamente qué validación falló |

## 4. Qué reportar

1. La **salida de consola completa** (copiar/pegar)
2. `gpu_render.png` y `cpu_render.png` (o al menos confirmar que se ven como
   describe la sección 3)
3. Los dos porcentajes de similitud y los FPS
4. Cualquier warning o pánico que aparezca

## 5. Arquitectura de lo que estás probando

```
Scene (CPU)                        GPU (wgpu 22)
─────────────                      ──────────────────────────────
objects ──► GpuVertex[19 floats] ─► vertex/index buffers
camera  ──► view_proj remapeada ──► uniform buffer   (z ∈ [-1,1] → [0,1])
lights  ──► 3 arrays de 8 luces ──► uniform buffer
                                   ▼
                          Render pass (Blinn-Phong WGSL)
                                   ▼
                          RGBA8 texture + Depth32F
                                   ▼
                          copy_texture_to_buffer (filas alineadas a 256)
                                   ▼
                          mapeo + des-relleno → Framebuffer CPU → PNG
```

Puentes de convención aplicados (ver `src/gpu_backend.rs` para el detalle):

1. **Profundidad**: el motor usa NDC z ∈ [-1,1] (convención OpenGL); WebGPU
   recorta z ∈ [0,1]. La matriz se remapea al subirla.
2. **Matrices**: `Mat4` es row-major; WGSL espera column-major → se transpone.
3. **Eje Y**: el rasterizador CPU ya usa origen arriba-izquierda, igual que
   WebGPU → no se voltea nada.
4. **Culling**: desactivado en v1 (se activará cuando el winding se valide en
   hardware real).
5. **Iluminación**: el WGSL replica `shade_lighting()` de `shader.rs` término a
   término (dirección de la direccional = hacia dónde viaja la luz; atenuación
   puntual `1/(1+(d/range)²)`; especular por material).

## 6. Fases siguientes (después de validar la Ronda 7)

1. **Dogfooding** — empezar tu juego de terror sobre la ventana GPU
   (pipeline de render listo: texturas + sombras dinámicas + culling)
2. **Mipmaps GPU** — cadena de mips + filtrado trilinear (opcional: rompe la
   paridad 1:1 con el CPU, que no usa mips por defecto)
3. **Culling en el shadow pass** — front-face culling para reducir acne
   (requiere su propia validación contra el CPU)
4. **Postprocesos GPU** — la cadena de efectos de terror en render-to-texture
5. Marcar las fases 93+ del roadmap como completadas
