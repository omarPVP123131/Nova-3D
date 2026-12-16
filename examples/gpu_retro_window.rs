//! Retro GPU window, direct surface presentation without CPU readback.
//! Uses minifb already present as a development dependency; no new runtime dependency.
//! Run: cargo run --locked --features gpu --example gpu_window
//! Escape/close exits. --frames=60 exits after 60 presented frames (smoke test).

#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("Enable the gpu feature: cargo run --features gpu --example gpu_window");
}

#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use minifb::{Key, Window, WindowOptions};
    use nova3d::gpu_backend::GpuBackend;
    use nova3d::retro_style::RetroSettings;
    use nova3d::showcase::showcase_scene;
    use nova3d::texture::FilterMode;

    let limit = std::env::args().find_map(|s| {
        s.strip_prefix("--frames=")
            .and_then(|n| n.parse::<u64>().ok())
    });
    let mut window = Window::new(
        "Nova 3D | GPU Retro",
        800,
        600,
        WindowOptions {
            resize: true,
            ..WindowOptions::default()
        },
    )?;
    window.set_target_fps(60);
    let (instance, _) = GpuBackend::instance_from_env();
    // SAFETY: minifb must be mutable to pump events, so the safe surface API
    // cannot hold an immutable borrow. The native window/display outlive the
    // surface (declared before it); they are never replaced, moved to another
    // thread, or explicitly destroyed while the surface exists. All access is
    // on this thread and the surface is dropped before `window`, even on errors.
    let target = unsafe { wgpu::SurfaceTargetUnsafe::from_window(&window)? };
    let surface = unsafe { instance.create_surface_unsafe(target)? };
    let gpu = GpuBackend::new_with_surface(&instance, &surface, 800, 600)
        .map_err(std::io::Error::other)?;
    if std::env::args().any(|arg| arg == "--mipmaps") {
        gpu.set_mipmaps_enabled(true);
    }
    let mut config = surface
        .get_default_config(&gpu.adapter, 800, 600)
        .ok_or("surface has no supported configuration")?;
    config.format = gpu
        .choose_surface_format(&surface)
        .ok_or("surface has no format")?;
    config.present_mode = wgpu::PresentMode::Fifo;
    surface.configure(&gpu.device, &config);
    let mut depth = make_depth(&gpu.device, config.width, config.height);
    let mut intermediate = gpu.create_intermediate_color(config.width, config.height);
    let (mut scene, mut camera) = showcase_scene(config.width as f32 / config.height as f32);
    for obj in &mut scene.objects {
        obj.material.filter = FilterMode::Nearest;
    }
    let snap = std::env::args()
        .find_map(|arg| {
            arg.strip_prefix("--snap=")
                .and_then(|v| v.parse::<f32>().ok())
        })
        .unwrap_or(0.0);
    let retro = RetroSettings {
        vertex_snap: snap,
        ..RetroSettings::classic()
    };
    println!("retro={retro:?}; --snap=1 enables vertex snapping, default disabled");
    println!(
        "adapter: {} | surface: {:?} | mipmaps: {}",
        gpu.adapter_info,
        config.format,
        gpu.mipmaps_enabled()
    );
    let mut presented = 0u64;
    while window.is_open()
        && !window.is_key_down(Key::Escape)
        && limit.map_or(true, |n| presented < n)
    {
        window.update();
        if !window.is_open() {
            break;
        }
        let (width, height) = window.get_size();
        if width == 0 || height == 0 {
            continue;
        }
        let (width, height) = (u32::try_from(width)?, u32::try_from(height)?);
        if (width, height) != (config.width, config.height) {
            config.width = width;
            config.height = height;
            surface.configure(&gpu.device, &config);
            depth = make_depth(&gpu.device, width, height);
            intermediate = gpu.create_intermediate_color(width, height);
            camera.aspect = width as f32 / height as f32;
            println!("resize={width}x{height}");
        }
        let frame = match surface.get_current_texture() {
            Ok(frame) => frame,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                surface.configure(&gpu.device, &config);
                continue;
            }
            Err(wgpu::SurfaceError::Timeout) => continue,
            Err(wgpu::SurfaceError::OutOfMemory) => return Err("GPU surface out of memory".into()),
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        gpu.render_retro_to_views(
            &scene,
            &camera,
            &intermediate,
            &depth,
            &view,
            config.format,
            width,
            height,
            retro,
        )
        .map_err(std::io::Error::other)?;
        frame.present();
        presented += 1;
    }
    gpu.wait_idle();
    println!(
        "presented={presented} uploads={} resources={} bindings={} draws={}",
        gpu.texture_upload_count(),
        gpu.texture_resource_count(),
        gpu.texture_cache_count(),
        gpu.draw_calls()
    );
    Ok(())
}

#[cfg(feature = "gpu")]
fn make_depth(device: &wgpu::Device, width: u32, height: u32) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("Window depth"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}
