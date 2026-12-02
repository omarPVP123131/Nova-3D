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
    use nova3d::light_shadows::{CpuShadowCache, LightShadowSpec};
    use nova3d::math::{radians, Vec3};
    use nova3d::retro_style::RetroSettings;
    use nova3d::texture::TextureQuality;
    use nova3d::{Camera, Framebuffer, Light, Scene, SoftwareBackend};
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
    }
    impl Default for Settings {
        fn default() -> Self {
            Self {
                gpu: false,
                fog: true,
                shadows: true,
                cache: true,
                filter: false,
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
            let specs = fixture::specs(&mut self.scene, phase);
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
                    if s.cache {
                        let views: Vec<(LightShadowSpec, Camera)> = specs
                            .iter()
                            .map(|spec| {
                                let p = match self.scene.lights[spec.light_index] {
                                    Light::Point { position, .. } => position,
                                    _ => unreachable!(),
                                };
                                let mut c =
                                    Camera::new(p, Vec3::new(0., 0.5, 0.), radians(112.), 1.);
                                c.near = 0.4;
                                c.far = 32.;
                                (*spec, c)
                            })
                            .collect();
                        let st = self.cache.update(&self.scene, &views)?;
                        rendered = st.rendered;
                        reused = st.reused;
                    } else {
                        rendered = specs.len();
                        forced_maps = fixture::maps(&mut self.scene, phase);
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
            "sistema={} arquitectura={} procesador={} hilos_logicos_disponibles={} memoria={}\n",
            std::env::consts::OS,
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
                report.push_str(&format!("caso={case} cache={cache} mediana_ms={median:.3} p90_ms={p90:.3} mapas_renderizados={rendered} mapas_reutilizados={reused} muestras_ms={times:?}\n"));
            }
        }
        Ok(())
    }
    fn worker(tx: Sender<Msg>, rx: mpsc::Receiver<char>, headless: bool) -> Result<(), String> {
        let mut report = format!(
            "NOVA 3D - INFORME DE DIAGNOSTICO v1\nVersion motor: {} (base 54c4a8b, diagnostico v1)\n{}",
            env!("CARGO_PKG_VERSION"),
            fingerprint()
        );
        report.push_str("Escena sintetica con camara fija, 384x288, dos mapas 192x192 PCF3, mipmaps bilineales y niebla. 3 calentamientos y 12 mediciones por caso. Tiempo por cuadro incluye actualizar sombras, renderizar y en GPU lectura de vuelta; no mide presentacion en pantalla ni FPS real. Muestras con orden fijo, sujetas a ruido. No se prueba una ventana GPU nativa ni VRAM. No se recopilan archivos personales, nombres de usuario ni claves.\n");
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
                _ => {}
            }
            phase += previous.elapsed().as_secs_f32() * 0.35;
            previous = Instant::now();
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                e.render(settings, phase)
            }));
            match result {
                Ok(Ok((f, _, _))) => {
                    let t=format!("LISTO - {} | N niebla {} | S sombras {} | C cache {} | F filtro {} | B cambia CPU/GPU | ESC salir",if settings.gpu{"GPU"}else{"CPU"},settings.fog,settings.shadows,settings.cache,settings.filter);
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
