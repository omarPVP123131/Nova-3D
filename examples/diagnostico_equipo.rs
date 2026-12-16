//! Interactive fixed-camera diagnostics. Automated report first; controls optional.
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("This diagnostic requires --features gpu");
}

#[cfg(feature = "gpu")]
mod app {
    use super::sombras_multiples_shared as fixture;
    use image::{codecs::png::PngEncoder, ColorType, ImageEncoder};
    use minifb::{Key, KeyRepeat, Scale, Window, WindowOptions};
    use nova3d::gpu_backend::GpuBackend;
    use nova3d::light_shadows::{
        lightweight_shadow_specs, CpuShadowCache, LightShadow, LightShadowSpec,
    };
    use nova3d::math::{radians, Vec3};
    use nova3d::retro_style::RetroSettings;
    use nova3d::texture::TextureQuality;
    use nova3d::{Backend, Camera, Framebuffer, Light, RenderMode, Scene, SoftwareBackend};
    use std::io::Write;
    use std::path::PathBuf;
    use std::sync::mpsc::{self, Sender};
    use std::time::{Instant, SystemTime, UNIX_EPOCH};
    use zip::{write::SimpleFileOptions, ZipWriter};
    const W: u32 = 384;
    const H: u32 = 288;
    const WARM: usize = 3;
    const SAMPLES: usize = 12;
    #[derive(Clone, Copy)]
    struct Settings {
        gpu: bool,
        fog: bool,
        shadows: bool,
        cache: bool,
        filter: bool,
        shadow_variant: u8,
    }
    impl Default for Settings {
        fn default() -> Self {
            Self {
                gpu: false,
                fog: true,
                shadows: true,
                cache: true,
                filter: false,
                shadow_variant: 0,
            }
        }
    }
    struct Engine {
        scene: Scene,
        camera: Camera,
        cpu: SoftwareBackend,
        cache: CpuShadowCache,
        gpu: Option<GpuBackend>,
        adapter: String,
    }
    impl Engine {
        fn cpu() -> Self {
            let (scene, camera) = fixture::scene();
            Self {
                scene,
                camera,
                cpu: SoftwareBackend::new(W, H),
                cache: CpuShadowCache::new(),
                gpu: None,
                adapter: "no inicializado".into(),
            }
        }
        fn init_gpu(&mut self) -> Result<(), String> {
            let gpu = GpuBackend::new(W, H)?;
            let info = gpu.adapter.get_info();
            self.adapter = format!(
                "{} | vendor={:04x} | device={:04x} | driver={} | driver_info={}",
                gpu.adapter_info, info.vendor, info.device, info.driver, info.driver_info
            );
            self.gpu = Some(gpu);
            Ok(())
        }
        fn render(
            &mut self,
            s: Settings,
            phase: f32,
        ) -> Result<(Framebuffer, usize, usize), String> {
            let mut specs = fixture::specs(&mut self.scene, phase);
            match s.shadow_variant {
                1 => specs.iter_mut().for_each(|x| x.pcf = 1),
                2 => specs.iter_mut().for_each(|x| {
                    x.width = 96;
                    x.height = 96;
                }),
                3 => specs = lightweight_shadow_specs(&specs),
                _ => (),
            }
            let quality = TextureQuality {
                mipmaps: true,
                anisotropic_4x: s.filter,
            };
            let fog = if s.fog {
                fixture::fog()
            } else {
                nova3d::fog::FogSettings::default()
            };
            let (mut rendered, mut reused) = (0, 0);
            let frame = if s.gpu {
                let g = self.gpu.as_ref().ok_or("GPU no disponible")?;
                g.set_texture_quality(quality);
                if s.shadows {
                    if s.cache {
                        let st = g.update_per_light_shadow_maps_cached(&self.scene, &specs)?;
                        rendered = st.rendered;
                        reused = st.reused;
                    } else {
                        g.render_per_light_shadow_maps_on_gpu(&self.scene, &specs)?;
                        rendered = specs.len();
                    }
                } else {
                    g.clear_shadows();
                }
                g.render_with_effects(&self.scene, &self.camera, RetroSettings::default(), fog)
            } else {
                let mut forced_maps = Vec::new();
                if s.shadows {
                    let views: Vec<(LightShadowSpec, Camera)> = specs
                        .iter()
                        .map(|spec| {
                            let p = match self.scene.lights[spec.light_index] {
                                Light::Point { position, .. } => position,
                                _ => unreachable!(),
                            };
                            let mut c = Camera::new(p, Vec3::new(0., 0.5, 0.), radians(112.), 1.);
                            c.near = 0.4;
                            c.far = 32.;
                            (*spec, c)
                        })
                        .collect();
                    if s.cache {
                        let st = self.cache.update(&self.scene, &views)?;
                        rendered = st.rendered;
                        reused = st.reused;
                    } else {
                        rendered = specs.len();
                        for (spec, camera) in views {
                            let mut r = SoftwareBackend::new(spec.width, spec.height);
                            r.mode = RenderMode::Depth;
                            let depth = r
                                .render_scene(&self.scene, &camera)
                                .pixels
                                .iter()
                                .map(|p| p.depth)
                                .collect();
                            forced_maps.push(LightShadow {
                                light_index: spec.light_index,
                                depth,
                                width: spec.width,
                                height: spec.height,
                                light_vp: spec.light_vp,
                                bias: spec.bias,
                                pcf: spec.pcf,
                                darkness: spec.darkness,
                            });
                        }
                    }
                }
                let maps = if s.shadows && s.cache {
                    self.cache.maps()
                } else {
                    forced_maps.as_slice()
                };
                self.cpu.render_scene_with_light_shadows(
                    &self.scene,
                    &self.camera,
                    RetroSettings::default(),
                    fog,
                    quality,
                    maps,
                )?
            };
            Ok((frame, rendered, reused))
        }
    }
    enum Msg {
        Status(String),
        Frame(Vec<u32>, String),
        Done(PathBuf),
    }
    fn pixels(f: &Framebuffer) -> Vec<u32> {
        f.pixels
            .iter()
            .map(|p| ((p.color[0] as u32) << 16) | ((p.color[1] as u32) << 8) | p.color[2] as u32)
            .collect()
    }
    fn png(f: &Framebuffer) -> Result<Vec<u8>, String> {
        let mut output = Vec::new();
        let raw: Vec<u8> = f.pixels.iter().flat_map(|p| p.color).collect();
        PngEncoder::new(&mut output)
            .write_image(&raw, W, H, ColorType::Rgba8.into())
            .map_err(|e| e.to_string())?;
        Ok(output)
    }
    fn send(tx: &Sender<Msg>, s: String) {
        let _ = tx.send(Msg::Status(s));
    }
    #[cfg(target_os = "windows")]
    fn total_ram() -> Option<u64> {
        #[repr(C)]
        struct MemoryStatus {
            length: u32,
            load: u32,
            total_phys: u64,
            avail_phys: u64,
            total_page: u64,
            avail_page: u64,
            total_virtual: u64,
            avail_virtual: u64,
            avail_extended: u64,
        }
        #[link(name = "kernel32")]
        extern "system" {
            fn GlobalMemoryStatusEx(status: *mut MemoryStatus) -> i32;
        }
        let mut m = MemoryStatus {
            length: std::mem::size_of::<MemoryStatus>() as u32,
            load: 0,
            total_phys: 0,
            avail_phys: 0,
            total_page: 0,
            avail_page: 0,
            total_virtual: 0,
            avail_virtual: 0,
            avail_extended: 0,
        };
        // Windows fills the initialized MEMORYSTATUSEX structure only.
        if unsafe { GlobalMemoryStatusEx(&mut m) } != 0 {
            Some(m.total_phys)
        } else {
            None
        }
    }
    #[cfg(target_os = "windows")]
    fn system_version() -> String {
        #[repr(C)]
        struct OsVersion {
            size: u32,
            major: u32,
            minor: u32,
            build: u32,
            platform: u32,
            service: [u16; 128],
        }
        #[link(name = "ntdll")]
        extern "system" {
            fn RtlGetVersion(info: *mut OsVersion) -> i32;
        }
        let mut info = OsVersion {
            size: std::mem::size_of::<OsVersion>() as u32,
            major: 0,
            minor: 0,
            build: 0,
            platform: 0,
            service: [0; 128],
        };
        if unsafe { RtlGetVersion(&mut info) } == 0 {
            format!("Windows {}.{} build {}", info.major, info.minor, info.build)
        } else {
            "no disponible".into()
        }
    }
    #[cfg(target_os = "linux")]
    fn system_version() -> String {
        std::fs::read_to_string("/etc/os-release")
            .ok()
            .and_then(|s| {
                s.lines().find_map(|line| {
                    line.strip_prefix("PRETTY_NAME=")
                        .map(|v| v.trim_matches('"').chars().take(150).collect())
                })
            })
            .unwrap_or_else(|| "no disponible".into())
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    fn system_version() -> String {
        "no disponible".into()
    }
    fn fingerprint() -> String {
        let mut cpu = String::new();
        #[cfg(target_os = "linux")]
        {
            if let Ok(s) = std::fs::read_to_string("/proc/cpuinfo") {
                cpu = s
                    .lines()
                    .find_map(|l| {
                        l.strip_prefix("model name")
                            .and_then(|x| x.split_once(':').map(|(_, v)| v.trim().to_string()))
                    })
                    .unwrap_or_default();
            }
        }
        #[cfg(target_os = "windows")]
        {
            cpu = std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_default();
        }
        let logical = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(0);
        let mut memory = String::from("no recogida");
        #[cfg(target_os = "linux")]
        {
            if let Ok(s) = std::fs::read_to_string("/proc/meminfo") {
                memory = s
                    .lines()
                    .find(|l| l.starts_with("MemTotal:"))
                    .unwrap_or("no disponible")
                    .to_string();
            }
        }
        #[cfg(target_os = "windows")]
        {
            if let Some(n) = total_ram() {
                memory = format!("RAM total: {n} bytes");
            }
        }
        format!(
            "sistema={} version_sistema={:?} arquitectura={} procesador={} hilos_logicos_disponibles={} memoria={}\n",
            std::env::consts::OS,
            system_version(),
            std::env::consts::ARCH,
            if cpu.is_empty() {
                "no disponible"
            } else {
                &cpu
            },
            logical,
            memory
        )
    }
    /// Probe each API independently. Enumeration is not a rendering test and
    /// may miss unavailable drivers or devices hidden by the OS/sandbox.
    fn adapter_inventory(report: &mut String) {
        report.push_str("\n=== INVENTARIO WGPU (no cambia el adaptador seleccionado) ===\n");
        report.push_str(&format!(
            "variables_presentes: WGPU_BACKEND={} WGPU_ADAPTER_NAME={} WGPU_POWER_PREF={}\n",
            std::env::var_os("WGPU_BACKEND").is_some(),
            std::env::var_os("WGPU_ADAPTER_NAME").is_some(),
            std::env::var_os("WGPU_POWER_PREF").is_some()
        ));
        let mut apis = vec![("Vulkan", wgpu::Backends::VULKAN)];
        #[cfg(target_os = "windows")]
        apis.push(("DX12", wgpu::Backends::DX12));
        #[cfg(target_os = "macos")]
        apis.push(("Metal", wgpu::Backends::METAL));
        apis.push(("GL", wgpu::Backends::GL));
        for (name, backend) in apis {
            let result = std::panic::catch_unwind(|| {
                let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
                    backends: backend,
                    ..Default::default()
                });
                let adapters = instance.enumerate_adapters(backend);
                adapters.iter().map(|a| a.get_info()).collect::<Vec<_>>()
            });
            match result {
                Ok(infos) => {
                    report.push_str(&format!(
                        "api={name} adaptadores_enumerados={}\n",
                        infos.len()
                    ));
                    for (i, a) in infos.iter().enumerate() {
                        report.push_str(&format!("api={name} indice={i} nombre={:?} tipo={:?} vendor={:04x} device={:04x} driver={:?} detalle_driver={:?}\n",a.name,a.device_type,a.vendor,a.device,a.driver,a.driver_info));
                    }
                }
                Err(_) => report.push_str(&format!("api={name} error=fallo_al_enumerar\n")),
            }
        }
        report.push_str("Un mismo dispositivo puede aparecer en varias APIs. No se crea ni mide un device por cada entrada; listar no garantiza que pueda renderizar. Ausencia en lista no prueba ausencia fisica. Seleccion automatica para medicion sin cambios.\n");
    }
    fn effect_bench(
        engine: &mut Engine,
        gpu: bool,
        tx: &Sender<Msg>,
        report: &mut String,
    ) -> Result<(), String> {
        let name = if gpu { "GPU" } else { "CPU" };
        report.push_str("\n--- EFECTOS AISLADOS: 4 pares AB BA AB BA ---\n");
        let base = Settings {
            gpu,
            fog: false,
            shadows: false,
            cache: true,
            filter: false,
            shadow_variant: 0,
        };
        let mut fog = base;
        fog.fog = true;
        let mut shadows = base;
        shadows.shadows = true;
        let mut floor = base;
        floor.filter = true;
        let mut uncached = shadows;
        uncached.cache = false;
        for (label, a, b) in [
            ("niebla", base, fog),
            ("sombras_cacheadas", base, shadows),
            ("filtro_suelo", base, floor),
            ("cache_sombras", uncached, shadows),
        ] {
            send(tx, format!("Midiendo {name}: efecto {label}"));
            let mut all_a = Vec::new();
            let mut all_b = Vec::new();
            for rep in 0..4 {
                let order = if rep % 2 == 0 {
                    [("A", a), ("B", b)]
                } else {
                    [("B", b), ("A", a)]
                };
                for (side, settings) in order {
                    let mut times = Vec::new();
                    let (mut rendered, mut reused) = (0, 0);
                    for i in 0..(WARM + SAMPLES) {
                        let start = Instant::now();
                        let (frame, r, u) = engine.render(settings, 0.)?;
                        let ms = start.elapsed().as_secs_f64() * 1000.;
                        std::hint::black_box(frame);
                        if i >= WARM {
                            times.push(ms);
                            rendered += r;
                            reused += u;
                        }
                    }
                    times.sort_by(f64::total_cmp);
                    let median = (times[SAMPLES / 2 - 1] + times[SAMPLES / 2]) / 2.;
                    let p90 = times[(SAMPLES * 9).div_ceil(10) - 1];
                    report.push_str(&format!("efecto={label} rep={} lado={side} mediana_ms={median:.3} p90_ms={p90:.3} mapas_renderizados={rendered} mapas_reutilizados={reused} {} muestras_ms={times:?}\n",rep+1, fps_fields(&times)));
                    if side == "A" {
                        all_a.push(median)
                    } else {
                        all_b.push(median)
                    }
                }
            }
            let diffs: Vec<f64> = all_a.iter().zip(&all_b).map(|(a, b)| b - a).collect();
            let mut sorted = diffs.clone();
            sorted.sort_by(f64::total_cmp);
            let paired = (sorted[1] + sorted[2]) / 2.;
            report.push_str(&format!("efecto_resumen={label} A=base B=efecto delta_b_menos_a_mediana_pareada_ms={paired:.3} deltas_por_pareja_ms={diffs:?}\n"));
        }
        Ok(())
    }
    /// Same scene and lighting: only shadow settings differ. Warm after every switch.
    fn shadow_bench(
        engine: &mut Engine,
        gpu: bool,
        tx: &Sender<Msg>,
        report: &mut String,
        images: &mut Vec<(String, Vec<u8>)>,
    ) -> Result<(), String> {
        let name = if gpu { "gpu" } else { "cpu" };
        report.push_str("\n--- SOMBRAS: variantes cacheadas, 4 pares AB BA AB BA ---\n");
        let base = Settings {
            gpu,
            fog: false,
            shadows: true,
            cache: true,
            filter: false,
            shadow_variant: 0,
        };
        let base_frame = engine.render(base, 0.)?.0;
        images.push((format!("{name}-sombras-base"), png(&base_frame)?));
        for (variant, label) in [
            (1, "dos_192_pcf1"),
            (2, "dos_96_pcf3"),
            (3, "ligero_una_128_pcf1"),
        ] {
            let b = Settings {
                shadow_variant: variant,
                ..base
            };
            let image = engine.render(b, 0.)?.0;
            let (mean, max, n) = compare(&base_frame, &image);
            images.push((format!("{name}-sombras-{label}"), png(&image)?));
            let forced = engine.render(Settings { cache: false, ..b }, 0.)?.0;
            let (cm, cx, cn) = compare(&image, &forced);
            report.push_str(&format!("sombra_imagen={label} vs_base_rgb_media={mean:.4}/255 maximo={max}/255 pixeles_distintos={n}/{} cache_vs_forzada_media={cm:.4}/255 maximo={cx}/255 pixeles_distintos={cn}\n", W*H));
            let mut a_medians = Vec::new();
            let mut b_medians = Vec::new();
            for rep in 0..4 {
                let order = if rep % 2 == 0 {
                    [("A", base), ("B", b)]
                } else {
                    [("B", b), ("A", base)]
                };
                for (side, config) in order {
                    send(
                        tx,
                        format!("Comparando {name}: {label} {side} {} de 4", rep + 1),
                    );
                    let mut times = Vec::new();
                    let (mut rendered, mut reused) = (0, 0);
                    for i in 0..(WARM + SAMPLES) {
                        let start = Instant::now();
                        let (frame, r, u) = engine.render(config, 0.)?;
                        let elapsed = start.elapsed().as_secs_f64() * 1000.;
                        std::hint::black_box(frame);
                        if i >= WARM {
                            times.push(elapsed);
                            rendered += r;
                            reused += u;
                        }
                    }
                    times.sort_by(f64::total_cmp);
                    let median = (times[SAMPLES / 2 - 1] + times[SAMPLES / 2]) / 2.;
                    let p90 = times[(SAMPLES * 9).div_ceil(10) - 1];
                    report.push_str(&format!("sombra={label} rep={} lado={side} mediana_ms={median:.3} p90_ms={p90:.3} mapas_renderizados={rendered} mapas_reutilizados={reused} {} muestras_ms={times:?}\n",rep+1, fps_fields(&times)));
                    if side == "A" {
                        a_medians.push(median);
                    } else {
                        b_medians.push(median);
                    }
                }
            }
            let diffs: Vec<f64> = a_medians
                .iter()
                .zip(&b_medians)
                .map(|(a, b)| b - a)
                .collect();
            let mut sorted = diffs.clone();
            sorted.sort_by(f64::total_cmp);
            report.push_str(&format!("sombra_resumen={label} A=dos_192_pcf3 B={label} delta_b_menos_a_mediana_pareada_ms={:.3} deltas_por_pareja_ms={diffs:?}\n",(sorted[1]+sorted[2])/2.));
        }
        Ok(())
    }
    fn out_path() -> Result<PathBuf, String> {
        if let Some(dir) =
            std::env::args().find_map(|a| a.strip_prefix("--output=").map(PathBuf::from))
        {
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            return Ok(dir.join(filename()));
        }
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let dir = exe.parent().ok_or("no existe directorio del ejecutable")?;
        Ok(dir.join(filename()))
    }
    fn filename() -> String {
        format!(
            "INFORME-NOVA-{}.zip",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs()
        )
    }
    fn archive(path: &PathBuf, report: &str, images: &[(String, Vec<u8>)]) -> Result<(), String> {
        // Create only once, without overwriting a user's previous file.
        let file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .map_err(|e| format!("No se pudo crear {}: {e}", path.display()))?;
        let mut zip = ZipWriter::new(file);
        let opt = SimpleFileOptions::default();
        zip.start_file("INFORME.txt", opt)
            .map_err(|e| e.to_string())?;
        zip.write_all(report.as_bytes())
            .map_err(|e| e.to_string())?;
        for (name, data) in images {
            zip.start_file(format!("capturas/{name}.png"), opt)
                .map_err(|e| e.to_string())?;
            zip.write_all(data).map_err(|e| e.to_string())?;
        }
        zip.finish().map_err(|e| e.to_string())?;
        Ok(())
    }
    // Rates here cover only the timed Engine::render calls. GPU readback is
    // synchronous; display presentation, window pacing and gameplay are absent.
    fn fps_fields(times: &[f64]) -> String {
        match nova3d::diagnostics::FrameRateStats::from_frame_times_ms(times) {
            Some(s) => format!(
                "fps_render_avg={:.3} fps_render_min={:.3} fps_render_max={:.3} fps_muestras={}",
                s.avg_fps, s.min_fps, s.max_fps, s.frames
            ),
            None => "fps_render=no_disponible".into(),
        }
    }
    fn rss_kib() -> Option<u64> {
        let text = std::fs::read_to_string("/proc/self/status").ok()?;
        text.lines()
            .find(|s| s.starts_with("VmRSS:"))?
            .split_whitespace()
            .nth(1)?
            .parse()
            .ok()
    }
    fn dynamic_probe(
        engine: &mut Engine,
        gpu: bool,
        tx: &Sender<Msg>,
        report: &mut String,
    ) -> Result<(), String> {
        let name = if gpu { "GPU" } else { "CPU" };
        send(tx, format!("Probando {name}: luz, objeto y carga/descarga"));
        let samples_per_phase = if std::env::args().any(|a| a == "--estres") {
            400usize
        } else {
            40usize
        };
        report.push_str(&format!(
            "\n--- SECUENCIA DINAMICA: {} renders, {} por fase ---\n",
            samples_per_phase * 3,
            samples_per_phase
        ));
        let settings = Settings {
            gpu,
            cache: true,
            ..Settings::default()
        };
        let base = engine.scene.objects[13].transform.m[3];
        let initial_count = engine.scene.objects.len();
        let mut added = engine.scene.objects[11].clone();
        added.transform.m[3] += 1.0;
        let mut present = false;
        for _ in 0..3 {
            std::hint::black_box(engine.render(settings, 0.0)?);
        }
        let rss_start = rss_kib();
        let mut times: [Vec<f64>; 3] = Default::default();
        let mut stats = [(0usize, 0usize); 3];
        for i in 0..(samples_per_phase * 3) {
            let phase_index = i / samples_per_phase;
            let local = i % samples_per_phase;
            let position = local as f32 / samples_per_phase as f32;
            let phase = if phase_index == 0 {
                position * 1.6
            } else {
                0.0
            };
            engine.scene.objects[13].transform.m[3] = base
                + if phase_index == 1 {
                    position * 0.48
                } else {
                    0.0
                };
            if phase_index == 2 {
                let want_present = local % 20 < 10;
                if want_present && !present {
                    engine.scene.objects.push(added.clone());
                    present = true;
                } else if !want_present && present {
                    engine.scene.objects.pop();
                    present = false;
                }
            }
            let start = Instant::now();
            let (cached, rendered, reused) = engine.render(settings, phase)?;
            times[phase_index].push(start.elapsed().as_secs_f64() * 1000.0);
            stats[phase_index].0 += rendered;
            stats[phase_index].1 += reused;
            // Correctness checkpoints are excluded from timing, including forced regeneration.
            if (phase_index < 2 && local == 5)
                || (phase_index == 2 && [5usize, 15, samples_per_phase - 5].contains(&local))
            {
                let forced = engine
                    .render(
                        Settings {
                            cache: false,
                            ..settings
                        },
                        phase,
                    )?
                    .0;
                let (mean, max, different) = compare(&cached, &forced);
                report.push_str(&format!("dinamico_control={i} objetos={} cache_vs_forzada_media={mean:.4}/255 maximo={max}/255 pixeles_distintos={different}\n", engine.scene.objects.len()));
            }
            std::hint::black_box(cached);
            if (i + 1) % 100 == 0 || (i + 1) % samples_per_phase == 0 {
                report.push_str(&format!(
                    "dinamico_rss_cuadro={} rss_kib={:?}\n",
                    i + 1,
                    rss_kib()
                ));
            }
        }
        if present {
            engine.scene.objects.pop();
        }
        engine.scene.objects[13].transform.m[3] = base;
        debug_assert_eq!(engine.scene.objects.len(), initial_count);
        for (i, label) in ["luz-movil", "objeto-movil", "carga-descarga"]
            .iter()
            .enumerate()
        {
            report.push_str(&format!("dinamico={label} {} mapas_renderizados={} mapas_reutilizados={} muestras_ms={:?}\n", fps_fields(&times[i]), stats[i].0, stats[i].1, times[i]));
        }
        report.push_str(&format!("rss_proceso_dinamico_inicio_kib={rss_start:?} fin_kib={:?} (Linux, no VRAM; no prueba de fugas)\n", rss_kib()));
        Ok(())
    }
    fn compare(a: &Framebuffer, b: &Framebuffer) -> (f64, u8, usize) {
        let mut sum = 0u64;
        let mut max = 0;
        let mut different = 0;
        for (x, y) in a.pixels.iter().zip(&b.pixels) {
            if x.color[..3] != y.color[..3] {
                different += 1;
            }
            for c in 0..3 {
                let d = x.color[c].abs_diff(y.color[c]);
                sum += d as u64;
                max = max.max(d);
            }
        }
        (sum as f64 / (W as f64 * H as f64 * 3.), max, different)
    }
    fn test_backend(
        engine: &mut Engine,
        gpu: bool,
        tx: &Sender<Msg>,
        report: &mut String,
        images: &mut Vec<(String, Vec<u8>)>,
    ) -> Result<(), String> {
        let name = if gpu { "GPU" } else { "CPU" };
        report.push_str(&format!("\n=== {name} ===\n"));
        let mut saved_default = None;
        for (label, settings) in [
            (
                "normal",
                Settings {
                    gpu,
                    ..Settings::default()
                },
            ),
            (
                "sin-niebla",
                Settings {
                    gpu,
                    fog: false,
                    ..Settings::default()
                },
            ),
            (
                "sin-sombras",
                Settings {
                    gpu,
                    shadows: false,
                    ..Settings::default()
                },
            ),
            (
                "filtro-suelo",
                Settings {
                    gpu,
                    filter: true,
                    ..Settings::default()
                },
            ),
            (
                "sin-cache",
                Settings {
                    gpu,
                    cache: false,
                    ..Settings::default()
                },
            ),
        ] {
            send(tx, format!("Capturando {name}: {label}"));
            let (f, _, _) = engine.render(settings, 0.)?;
            if label == "normal" {
                saved_default = Some(f.pixels.iter().map(|p| p.color).collect::<Vec<_>>());
            }
            if label == "sin-cache" {
                let same = saved_default
                    .as_ref()
                    .is_some_and(|x| x.iter().zip(&f.pixels).all(|(a, b)| *a == b.color));
                report.push_str(&format!("cache_igual_forzada_en_esta_escena={same}\n"));
            }
            images.push((format!("{}-{label}", name.to_lowercase()), png(&f)?));
            let _ = tx.send(Msg::Frame(
                pixels(&f),
                format!("Capturando {name}: {label}"),
            ));
        }
        // Real motion validation: compare cached and forced output in the same backend.
        for (label, phase, moved) in [("luz", 0.7, false), ("objeto", 0.7, true)] {
            let base = engine.scene.objects[13].transform.m[3];
            if moved {
                engine.scene.objects[13].transform.m[3] = base + 0.45;
            }
            let cached = engine
                .render(
                    Settings {
                        gpu,
                        cache: true,
                        ..Settings::default()
                    },
                    phase,
                )?
                .0;
            let forced = engine
                .render(
                    Settings {
                        gpu,
                        cache: false,
                        ..Settings::default()
                    },
                    phase,
                )?
                .0;
            let (mean, max, n) = compare(&cached, &forced);
            report.push_str(&format!("movimiento={label} cache_vs_forzada_media={mean:.4}/255 maximo={max}/255 pixeles_distintos={n}\n"));
            images.push((
                format!("{}-{label}-movil", name.to_lowercase()),
                png(&cached)?,
            ));
            engine.scene.objects[13].transform.m[3] = base;
        }
        for case in ["estatico", "luz-movil", "objeto-movil"] {
            for cache in [false, true] {
                send(
                    tx,
                    format!(
                        "Midiendo {name}: {case}, cache {}",
                        if cache { "si" } else { "no" }
                    ),
                );
                let mut times = Vec::new();
                let (mut rendered, mut reused) = (0, 0);
                let base = engine.scene.objects[13].transform.m[3];
                for i in 0..(WARM + SAMPLES) {
                    let start = Instant::now();
                    let phase = if case == "luz-movil" {
                        -0.8 + i as f32 * 0.05
                    } else {
                        0.
                    };
                    engine.scene.objects[13].transform.m[3] = base
                        + if case == "objeto-movil" {
                            i as f32 * 0.012
                        } else {
                            0.
                        };
                    let (frame, r, u) = engine.render(
                        Settings {
                            gpu,
                            cache,
                            ..Settings::default()
                        },
                        phase,
                    )?;
                    let ms = start.elapsed().as_secs_f64() * 1000.;
                    std::hint::black_box(frame);
                    if i >= WARM {
                        times.push(ms);
                        rendered += r;
                        reused += u;
                    }
                }
                engine.scene.objects[13].transform.m[3] = base;
                times.sort_by(f64::total_cmp);
                let median = (times[SAMPLES / 2 - 1] + times[SAMPLES / 2]) / 2.;
                let p90 = times[(SAMPLES * 9).div_ceil(10) - 1];
                report.push_str(&format!("caso={case} cache={cache} mediana_ms={median:.3} p90_ms={p90:.3} mapas_renderizados={rendered} mapas_reutilizados={reused} {} muestras_ms={times:?}\n", fps_fields(&times)));
            }
        }
        effect_bench(engine, gpu, tx, report)?;
        shadow_bench(engine, gpu, tx, report, images)?;
        dynamic_probe(engine, gpu, tx, report)?;
        Ok(())
    }
    fn worker(tx: Sender<Msg>, rx: mpsc::Receiver<char>, headless: bool) -> Result<(), String> {
        let mut report = format!(
            "NOVA 3D - INFORME DE DIAGNOSTICO v4\nVersion motor: {} (base 71ccc98, diagnostico v4)\n{}",
            env!("CARGO_PKG_VERSION"),
            fingerprint()
        );
        report.push_str("Comparacion adicional de sombras: A dos mapas 192 PCF3; B dos mapas 192 PCF1, dos mapas 96 PCF3, o una sombra 128 PCF1. Niebla y filtro apagados, cache activa. No se selecciona perfil automaticamente. 4 pares por variante.\n");
        report.push_str("Escena sintetica con camara fija, 384x288, dos mapas 192x192 PCF3 y mipmaps bilineales. 3 calentamientos y 12 muestras por bloque. Tiempo incluye actualizar sombras, renderizar y en GPU lectura de vuelta; no mide presentacion en pantalla ni FPS real. Escenarios movilidad con orden fijo; efectos aislados en 4 pares AB BA AB BA, camara y luces fijas: A sin efecto y B con efecto, salvo cache A forzada y B cache. Las otras opciones se desactivan (mipmaps siempre activos; para cache las sombras estan activas). Repeticiones dentro de una ejecucion, sujetas a ruido. No se prueba ventana GPU nativa, VRAM ni todos los adaptadores. No se recopilan archivos personales, nombres de usuario ni claves.\n");
        report.push_str("FPS de render equivalente: promedio = cuadros / suma de tiempos de render, minimo = 1000 / cuadro mas lento en ms, maximo = 1000 / cuadro mas rapido; extremos individuales son sensibles al ruido. Incluyen sombras y lectura GPU cuando corresponda, no incluyen presentacion, vsync, espera de ventana ni gameplay; no son FPS reales en pantalla. La secuencia dinamica incluye movimiento de luz/objeto y cargas/descargas por fases; las comprobaciones forzadas no se cronometran.\n");
        let mut images = Vec::new();
        let mut e = Engine::cpu();
        let cpu_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            test_backend(&mut e, false, &tx, &mut report, &mut images)
        }));
        match cpu_result {
            Ok(Ok(())) => report.push_str("estado_cpu=correcto\n"),
            Ok(Err(x)) => report.push_str(&format!("estado_cpu=error: {x}\n")),
            Err(_) => report.push_str("estado_cpu=error: panic\n"),
        }
        send(&tx, "Buscando adaptadores graficos...".into());
        adapter_inventory(&mut report);
        send(&tx, "Inicializando GPU...".into());
        let gpu_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
            || -> Result<(), String> {
                e.init_gpu()?;
                report.push_str(&format!("\nadaptador={}\n", e.adapter));
                test_backend(&mut e, true, &tx, &mut report, &mut images)?;
                let a = e
                    .render(
                        Settings {
                            gpu: false,
                            ..Settings::default()
                        },
                        0.,
                    )?
                    .0;
                let b = e
                    .render(
                        Settings {
                            gpu: true,
                            ..Settings::default()
                        },
                        0.,
                    )?
                    .0;
                let (mean, max, n) = compare(&a, &b);
                report.push_str(&format!("\ncomparacion_cpu_gpu_rgb_media={mean:.4}/255 maximo={max}/255 pixeles_distintos={n}/{}\n",W*H));
                Ok(())
            },
        ));
        match gpu_result {
            Ok(Ok(())) => report.push_str("estado_gpu=correcto\n"),
            Ok(Err(err)) => {
                report.push_str(&format!("estado_gpu=error: {err}\n"));
                e.gpu = None;
            }
            Err(_) => {
                report.push_str("estado_gpu=error: el backend GPU genero panic\n");
                e.gpu = None;
            }
        }
        report.push_str("\nNOTA: ausencia de GPU, fallback o diferencias visuales no se consideran exito automatico. El informe no valida hardware distinto del seleccionado.\n");
        let path = out_path()?;
        archive(&path, &report, &images)?;
        let _ = tx.send(Msg::Done(path.clone()));
        if headless {
            return Ok(());
        }
        let mut settings = Settings::default();
        let mut phase = 0.0f32;
        let mut previous = Instant::now();
        loop {
            match rx.recv_timeout(std::time::Duration::from_millis(180)) {
                Ok('q') | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Ok('b') => {
                    if e.gpu.is_some() {
                        settings.gpu = !settings.gpu;
                    }
                }
                Ok('n') => settings.fog = !settings.fog,
                Ok('s') => settings.shadows = !settings.shadows,
                Ok('c') => settings.cache = !settings.cache,
                Ok('f') => settings.filter = !settings.filter,
                Ok('l') => {
                    settings.shadow_variant = if settings.shadow_variant == 3 { 0 } else { 3 }
                }
                _ => {}
            }
            phase += previous.elapsed().as_secs_f32() * 0.35;
            previous = Instant::now();
            let frame_start = Instant::now();
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                e.render(settings, phase)
            }));
            let render_ms = frame_start.elapsed().as_secs_f64() * 1000.0;
            let render_fps = nova3d::diagnostics::FrameRateStats::from_frame_times_ms(&[render_ms]);
            match result {
                Ok(Ok((f, _, _))) => {
                    let fps = render_fps
                        .map(|s| format!("{:.1}", s.avg_fps))
                        .unwrap_or_else(|| "N/D".into());
                    let t=format!("LISTO - {} | FPS render aprox {} (no pantalla) | N niebla {} | S sombras {} | C cache {} | F filtro {} | L ligero {} | B cambia CPU/GPU | ESC salir",if settings.gpu{"GPU"}else{"CPU"},fps,settings.fog,settings.shadows,settings.cache,settings.filter,settings.shadow_variant == 3);
                    let _ = tx.send(Msg::Frame(pixels(&f), t));
                }
                _ => {
                    settings.gpu = false;
                    e.gpu = None;
                    send(&tx, "Error en modo interactivo; volviendo a CPU".into());
                }
            }
        }
        Ok(())
    }
    pub fn main() -> Result<(), Box<dyn std::error::Error>> {
        let headless = std::env::args().any(|a| a == "--headless");
        let (tx, rx) = mpsc::channel();
        let (ctrl, cmd) = mpsc::channel();
        if headless {
            worker(tx, cmd, true).map_err(std::io::Error::other)?;
            for m in rx {
                match m {
                    Msg::Status(s) => println!("{s}"),
                    Msg::Done(p) => println!("INFORME={}", p.display()),
                    _ => {}
                }
            }
            return Ok(());
        }
        let mut window = match Window::new(
            "Nova 3D - Preparando diagnostico automatico",
            W as usize,
            H as usize,
            WindowOptions {
                scale: Scale::X2,
                ..WindowOptions::default()
            },
        ) {
            Ok(w) => w,
            Err(err) => {
                eprintln!("No se pudo abrir la ventana ({err}); intentando informe sin ventana.");
                worker(tx, cmd, true).map_err(std::io::Error::other)?;
                for msg in rx {
                    if let Msg::Done(path) = msg {
                        println!("INFORME={}", path.display());
                    }
                }
                return Ok(());
            }
        };
        window.set_target_fps(30);
        let h = std::thread::spawn(move || {
            let tx2 = tx.clone();
            if let Err(e) = worker(tx, cmd, false) {
                send(&tx2, format!("ERROR: {e}. Revisa permisos de la carpeta."));
            }
        });
        let mut buffer = vec![0u32; (W * H) as usize];
        let mut done = false;
        while window.is_open() && !window.is_key_down(Key::Escape) {
            while let Ok(m) = rx.try_recv() {
                match m {
                    Msg::Status(s) => window.set_title(&format!("Nova 3D - {s}")),
                    Msg::Frame(p, s) => {
                        buffer = p;
                        window.set_title(&format!("Nova 3D - {s}"));
                    }
                    Msg::Done(p) => {
                        done = true;
                        println!("INFORME={}", p.display());
                        window.set_title(&format!("LISTO - informe en {}", p.display()));
                        #[cfg(target_os = "windows")]
                        {
                            let _ = std::process::Command::new("explorer")
                                .arg(format!("/select,{}", p.display()))
                                .spawn();
                        }
                        #[cfg(target_os = "linux")]
                        {
                            if let Some(dir) = p.parent() {
                                let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
                            }
                        }
                    }
                }
            }
            if done {
                for (key, c) in [
                    (Key::B, 'b'),
                    (Key::N, 'n'),
                    (Key::S, 's'),
                    (Key::C, 'c'),
                    (Key::F, 'f'),
                    (Key::L, 'l'),
                ] {
                    if window.is_key_pressed(key, KeyRepeat::No) {
                        let _ = ctrl.send(c);
                    }
                }
            }
            window.update_with_buffer(&buffer, W as usize, H as usize)?;
        }
        let _ = ctrl.send('q');
        drop(ctrl);
        let _ = h.join();
        Ok(())
    }
}
#[cfg(feature = "gpu")]
mod sombras_multiples_shared;
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    app::main()
}
