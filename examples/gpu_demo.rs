//! GPU demo — renders the showcase scene using wgpu (Vulkan/DX12/Metal),
//! con texturas, sombras inline (M7-95), shadow pass GPU (M7-96) y
//! CULLING + validación de winding (M7-97).
//! Requires the `gpu` feature.
//!
//!   cargo run --release --features gpu --example gpu_demo
//!
//! Fuerza un backend concreto sin recompilar (PowerShell):
//!   $env:WGPU_BACKEND="dx12"      # o "vulkan", "gl"
//!   cargo run --release --features gpu --example gpu_demo
//!   $env:WGPU_BACKEND=$null       # limpiar

#[cfg(feature = "gpu")]
fn main() {
    use nova3d::gpu_backend::{GpuBackend, GpuCullMode, GpuFxParams};
    use nova3d::math::Vec3;
    use nova3d::showcase::showcase_scene;
    use nova3d::{Backend, Camera, RenderMode, Renderer, SoftwareBackend};

    const W: u32 = 800;
    const H: u32 = 600;
    const SHADOW_SIZE: u32 = 1024;
    const SHADOW_H: u32 = SHADOW_SIZE * 3 / 4;
    const SHADOW_BIAS: f32 = 0.008;
    const SHADOW_PCF: u32 = 3;
    const SHADOW_DARKNESS: f32 = 0.45;

    println!("=== Nova 3D — GPU Backend (wgpu 22: texturas + sombras + shadow pass + culling) ===");
    println!("Inicializando GPU...\n");

    let backend = match GpuBackend::new(W, H) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("ERROR: No se pudo inicializar la GPU: {e}");
            eprintln!("\nPosibles causas:");
            eprintln!("  1. Drivers de GPU desactualizados (necesitas Vulkan / DX12)");
            eprintln!("  2. GPU muy antigua sin soporte Vulkan/DX12");
            eprintln!("  3. Entorno virtualizado sin acceso a la GPU");
            return;
        }
    };

    println!("GPU detectada : {}", backend.adapter_info);
    println!("Backend       : {}", backend.name());
    println!("Resolución    : {W}x{H} (RGBA8 + Depth32F, texturas, sombras)");
    println!("Tip           : fuerza backend con  $env:WGPU_BACKEND='dx12'  (o 'vulkan', 'gl') y re-ejecuta\n");

    let (scene, camera) = showcase_scene(4.0 / 3.0);

    // ══════════ 1) Shadow maps: CPU (referencia) y GPU + timing ══════════
    let sun_dir = Vec3::new(0.4, -1.0, 0.35).normalize();
    let light_pos = Vec3::new(0.0, 5.0, 0.0) - sun_dir * 12.0;
    let up = if sun_dir.y.abs() > 0.85 {
        Vec3::new(0.0, 0.0, 1.0)
    } else {
        Vec3::UP
    };
    let mut lc = Camera::orthographic(light_pos, Vec3::new(0.0, 1.0, 0.0), 8.0, 6.0, 1.0, 30.0);
    lc.up = up;
    let lvp = lc.view_projection();

    let t0 = std::time::Instant::now();
    let shadow_renderer = Renderer::with_mode(SHADOW_SIZE, SHADOW_H, RenderMode::Depth);
    let sfb = shadow_renderer.render(&scene, &lc);
    let cpu_map: Vec<f32> = sfb.pixels.iter().map(|p| p.depth).collect();
    let cpu_map_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let t1 = std::time::Instant::now();
    backend.render_shadow_map_on_gpu(
        &scene,
        lvp,
        SHADOW_SIZE,
        SHADOW_H,
        SHADOW_BIAS,
        SHADOW_PCF,
        SHADOW_DARKNESS,
    );
    backend.wait_idle();
    let gpu_map_ms = t1.elapsed().as_secs_f64() * 1000.0;

    println!(
        "Shadow map CPU: {cpu_map_ms:.2} ms · GPU: {gpu_map_ms:.2} ms ({:.1}x más rápido)",
        cpu_map_ms / gpu_map_ms.max(0.0001)
    );
    let gpu_map = backend.read_current_shadow_map().unwrap_or_default();
    if gpu_map.len() == cpu_map.len() && !gpu_map.is_empty() {
        let (same, mean) = map_similarity(&gpu_map, &cpu_map, 0.0005);
        println!("Paridad de mapas: {same:.2}% dentro de tol (diff media {mean:.6})");
    }

    // ══════════ 2) Referencia CPU (config showcase_live: culling ON) ══════════
    println!("\nRenderizando referencia CPU (cull_backfaces=true, como showcase_live)...");
    let cpu_backend = SoftwareBackend {
        cull_backfaces: true,
        shadow_map: Some(cpu_map.clone()),
        shadow_width: SHADOW_SIZE,
        shadow_height: SHADOW_H,
        shadow_vp: Some(lvp),
        shadow_bias: SHADOW_BIAS,
        shadow_pcf: SHADOW_PCF,
        shadow_darkness: SHADOW_DARKNESS,
        ..SoftwareBackend::new(W, H)
    };
    let cpu_fb = Renderer::with_backend(W, H, Box::new(cpu_backend)).render(&scene, &camera);
    match cpu_fb.save_png("cpu_render.png") {
        Ok(_) => println!("✅ Imagen CPU guardada : cpu_render.png"),
        Err(e) => eprintln!("❌ Error guardando cpu_render.png: {e}"),
    }

    // ══════════ 3) Comparación de mapas (culling OFF, aisla variables) ══════════
    backend.set_backface_culling(GpuCullMode::Off);
    backend.set_shadow_map(
        &cpu_map,
        SHADOW_SIZE,
        SHADOW_H,
        lvp,
        SHADOW_BIAS,
        SHADOW_PCF,
        SHADOW_DARKNESS,
    );
    let (sim_cpu_map, _) = similarity(&backend.render_scene(&scene, &camera), &cpu_fb);

    backend.render_shadow_map_on_gpu(
        &scene,
        lvp,
        SHADOW_SIZE,
        SHADOW_H,
        SHADOW_BIAS,
        SHADOW_PCF,
        SHADOW_DARKNESS,
    );
    let (sim_gpu_map, _) = similarity(&backend.render_scene(&scene, &camera), &cpu_fb);

    println!("\n=== Verificación CPU vs GPU (culling off) ===");
    println!(
        "Similitud (GPU muestreando mapa CPU): {:.1}%",
        sim_cpu_map * 100.0
    );
    println!(
        "Similitud (GPU muestreando mapa GPU): {:.1}%",
        sim_gpu_map * 100.0
    );

    // ══════════ 4) Validación de winding (M7-97) ══════════
    // El mapa es GPU en los tres; solo cambia el culling. El modo correcto
    // debe coincidir con el control (sin culling): cull Back solo elimina
    // caras traseras OCULTAS. El winding incorrecto borra el suelo (plano de
    // una cara) y oscurece los objetos (back faces con normales invertidas).
    println!("\n=== Validación de culling + winding (mapa GPU) ===");
    backend.set_backface_culling(GpuCullMode::Off);
    let (sim_off, _) = similarity(&backend.render_scene(&scene, &camera), &cpu_fb);
    backend.set_backface_culling(GpuCullMode::BackCcw);
    let fb_ccw = backend.render_scene(&scene, &camera);
    let (sim_ccw, _) = similarity(&fb_ccw, &cpu_fb);
    backend.set_backface_culling(GpuCullMode::BackCw);
    let fb_cw = backend.render_scene(&scene, &camera);
    let (sim_cw, _) = similarity(&fb_cw, &cpu_fb);

    println!("Sin culling (control)     : {:.1}%", sim_off * 100.0);
    println!("Cull Back · front CCW     : {:.1}%", sim_ccw * 100.0);
    println!("Cull Back · front CW      : {:.1}%", sim_cw * 100.0);

    let (best_mode, best_label, best_fb) = if sim_ccw >= sim_cw {
        (GpuCullMode::BackCcw, "CCW", fb_ccw)
    } else {
        (GpuCullMode::BackCw, "CW", fb_cw)
    };
    let best_sim = sim_ccw.max(sim_cw);
    backend.set_backface_culling(best_mode);
    println!("→ WINDING VALIDADO: front = {best_label}");
    if best_sim > 0.9 {
        println!("  ✅ el culling no cambia la imagen (solo elimina caras ocultas)");
    } else {
        println!("  ⚠️ NINGÚN modo coincide con el control — repórtalo (sería bug de");
        println!("     geometría o de normales, no de winding)");
    }
    match best_fb.save_png("gpu_render.png") {
        Ok(_) => {
            println!("✅ Imagen GPU guardada : gpu_render.png (culling {best_label} + mapa GPU)")
        }
        Err(e) => eprintln!("❌ Error guardando gpu_render.png: {e}"),
    }

    // ══════════ 4.5) Pack de terror en GPU (M7-98) ══════════
    println!("\n=== Pack de terror en GPU (vignette + scanlines + grain + chroma) ===");
    let fx = GpuFxParams {
        vignette: 0.35,
        grain: -18.0, // valor fijo determinista para poder comparar
        chroma_shift: 2,
        scanlines: true,
    };
    let gpu_fx = backend.render_with_fx(&scene, &camera, &fx);
    match gpu_fx.save_png("gpu_fx.png") {
        Ok(_) => println!("✅ Imagen GPU guardada : gpu_fx.png"),
        Err(e) => eprintln!("❌ Error guardando gpu_fx.png: {e}"),
    }
    // Referencia CPU: la MISMA cadena de efectos sobre la referencia CPU.
    let mut cpu_fx = nova3d::Framebuffer::new(W, H);
    cpu_fx.pixels = cpu_fb.pixels.clone();
    apply_fx_cpu(&mut cpu_fx, &fx);
    match cpu_fx.save_png("cpu_fx.png") {
        Ok(_) => println!("✅ Imagen CPU guardada : cpu_fx.png"),
        Err(e) => eprintln!("❌ Error guardando cpu_fx.png: {e}"),
    }
    let (sim_fx, mean_fx) = similarity(&gpu_fx, &cpu_fx);
    println!(
        "Similitud terror GPU vs CPU: {:.1}%  (diff media {:.1}/255)",
        sim_fx * 100.0,
        mean_fx
    );
    println!("Lectura esperada:");
    println!("  · ≈96%: los mismos píxeles que ya diferían por las sombras;");
    println!("    los efectos en sí son deterministas y deben coincidir");
    println!("  · En AMBAS imágenes: bordes oscurecidos (vignette), líneas CRT,");
    println!("    imagen ligeramente más oscura (grain -18) y rojo/azul desplazados");

    // ══════════ 5) Benchmark dinámico: shadow pass + render + readback ══════════
    println!(
        "\n=== Benchmark dinámico GPU (shadow pass + render cull-{best_label} + readback) ==="
    );
    let frames = 300;
    let start = std::time::Instant::now();
    for _ in 0..frames {
        backend.render_shadow_map_on_gpu(
            &scene,
            lvp,
            SHADOW_SIZE,
            SHADOW_H,
            SHADOW_BIAS,
            SHADOW_PCF,
            SHADOW_DARKNESS,
        );
        let _ = backend.render_scene(&scene, &camera);
    }
    backend.wait_idle();
    let elapsed = start.elapsed();
    let fps = frames as f64 / elapsed.as_secs_f64();
    let ms_per_frame = elapsed.as_secs_f64() * 1000.0 / frames as f64;

    println!("Frames renderizados : {frames} (cada uno con shadow pass propio)");
    println!("Tiempo total        : {:.3} s", elapsed.as_secs_f64());
    println!("Por frame           : {:.3} ms", ms_per_frame);
    println!("FPS                 : {:.0}", fps);
    println!("\nReferencia: software renderer ≈ 160 FPS @ 480x320 · GPU ≈ 321/517 FPS");
    println!("en Ronda 5 sin culling. Con culling el render elimina ~la mitad de");
    println!("fragmentos ocultos. El readback sigue dominando el costo por frame.");
}

/// Cadena CPU espejo del pack de terror GPU (M7-98): vignette → scanlines →
/// grain → aberración cromática, en el MISMO orden que el shader FX_SHADER.
#[cfg(feature = "gpu")]
fn apply_fx_cpu(fb: &mut nova3d::Framebuffer, fx: &nova3d::gpu_backend::GpuFxParams) {
    let w = fb.width;
    let h = fb.height;
    // 1) vignette (réplica de postprocess::vignette)
    for y in 0..h {
        for x in 0..w {
            let dx = x as f32 / w as f32 * 2.0 - 1.0;
            let dy = y as f32 / h as f32 * 2.0 - 1.0;
            let f = (1.0 - fx.vignette * (dx * dx + dy * dy)).max(0.0);
            let p = &mut fb.pixels[(y * w + x) as usize];
            for c in 0..3 {
                p.color[c] = (p.color[c] as f32 * f).clamp(0.0, 255.0) as u8;
            }
        }
    }
    // 2) scanlines (filas pares * 0.7)
    if fx.scanlines {
        for (i, p) in fb.pixels.iter_mut().enumerate() {
            if (i / w as usize) % 2 == 0 {
                for c in 0..3 {
                    p.color[c] = (p.color[c] as f32 * 0.7) as u8;
                }
            }
        }
    }
    // 3) grain uniforme (offset fijo por frame)
    if fx.grain != 0.0 {
        let g = fx.grain as i32;
        for p in fb.pixels.iter_mut() {
            for c in 0..3 {
                p.color[c] = ((p.color[c] as i32) + g).clamp(0, 255) as u8;
            }
        }
    }
    // 4) aberración cromática: R de x-shift, B de x+shift (con clamp)
    if fx.chroma_shift > 0 {
        let shift = fx.chroma_shift;
        let orig: Vec<[u8; 4]> = fb.pixels.iter().map(|p| p.color).collect();
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                let idx = (y * w as i32 + x) as usize;
                let rx = (x - shift).max(0) as usize;
                let bx = (x + shift).min(w as i32 - 1) as usize;
                fb.pixels[idx].color[0] = orig[y as usize * w as usize + rx][0];
                fb.pixels[idx].color[2] = orig[y as usize * w as usize + bx][2];
            }
        }
    }
}

/// Porcentaje de píxeles "iguales" (diff máx por canal ≤ 16) y diferencia
/// media por píxel (0-255) entre dos framebuffers.
#[cfg(feature = "gpu")]
fn similarity(a: &nova3d::Framebuffer, b: &nova3d::Framebuffer) -> (f64, f64) {
    let n = a.pixels.len().min(b.pixels.len());
    if n == 0 {
        return (0.0, 0.0);
    }
    let mut close = 0usize;
    let mut total: u64 = 0;
    for i in 0..n {
        let p = a.pixels[i].color;
        let q = b.pixels[i].color;
        let d = (p[0] as i32 - q[0] as i32)
            .abs()
            .max((p[1] as i32 - q[1] as i32).abs())
            .max((p[2] as i32 - q[2] as i32).abs());
        total += d as u64;
        if d <= 16 {
            close += 1;
        }
    }
    (close as f64 / n as f64, total as f64 / n as f64)
}

/// Igual que `similarity` pero para shadow maps (f32, tolerancia absoluta).
#[cfg(feature = "gpu")]
fn map_similarity(a: &[f32], b: &[f32], tol: f32) -> (f64, f64) {
    let n = a.len().min(b.len());
    if n == 0 {
        return (0.0, 0.0);
    }
    let mut close = 0usize;
    let mut total: f64 = 0.0;
    for i in 0..n {
        let d = (a[i] - b[i]).abs();
        total += d as f64;
        if d <= tol {
            close += 1;
        }
    }
    (100.0 * close as f64 / n as f64, total / n as f64)
}

#[cfg(not(feature = "gpu"))]
fn main() {
    println!("ERROR: Este demo requiere el feature 'gpu'.");
    println!("\nCompila con:");
    println!("  cargo run --release --features gpu --example gpu_demo");
}
