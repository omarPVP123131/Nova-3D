//! Direct-view output and resize comparison: requires a wgpu adapter.
#![cfg(feature = "gpu")]
use nova3d::fog::FogSettings;
use nova3d::gpu_backend::GpuBackend;
use nova3d::retro_style::RetroSettings;
use nova3d::Color;

fn rendered_bytes(
    gpu: &GpuBackend,
    w: u32,
    h: u32,
    cfg: RetroSettings,
    fog: FogSettings,
    checked: bool,
) -> Vec<[u8; 4]> {
    let (mut scene, cam) = nova3d::showcase::showcase_scene(w as f32 / h as f32);
    gpu.clear_static_batch();
    if checked {
        gpu.set_validated_static_scene(&scene, scene.objects.len());
        scene.objects[0].transform.m[3] += 0.2;
    }
    let intermediate = gpu.create_intermediate_color(w, h);
    let output = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("test surface"),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let depth = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("resized depth"),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    gpu.render_effects_to_views(
        &scene,
        &cam,
        &intermediate,
        &depth.create_view(&Default::default()),
        &output.create_view(&Default::default()),
        wgpu::TextureFormat::Rgba8Unorm,
        w,
        h,
        cfg,
        fog,
    )
    .unwrap();
    let stride = (w * 4 + 255) & !255;
    let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (stride * h) as u64,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        wgpu::ImageCopyTexture {
            texture: &output,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::ImageCopyBuffer {
            buffer: &buffer,
            layout: wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(stride),
                rows_per_image: None,
            },
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    gpu.queue.submit(Some(encoder.finish()));
    let slice = buffer.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |r| tx.send(r).unwrap());
    gpu.device.poll(wgpu::Maintain::Wait);
    rx.recv().unwrap().unwrap();
    let data = slice.get_mapped_range();
    let mut pixels = Vec::new();
    for y in 0..h as usize {
        for x in 0..w as usize {
            let i = y * stride as usize + x * 4;
            pixels.push([data[i], data[i + 1], data[i + 2], data[i + 3]]);
        }
    }
    drop(data);
    buffer.unmap();
    pixels
}

#[test]
#[ignore = "requires wgpu adapter"]
fn direct_view_matches_offscreen_after_target_resize() {
    let gpu = GpuBackend::new(96, 72).unwrap();
    let cfg = RetroSettings {
        vertex_snap: 1.0,
        ..RetroSettings::classic()
    };
    for (w, h) in [(96, 72), (73, 55)] {
        for fog in [
            FogSettings::default(),
            FogSettings {
                enabled: true,
                color: Color::rgb(0.5, 0.6, 0.7),
                start: 2.,
                end: 14.,
                opacity: 0.8,
            },
        ] {
            for checked in [false, true] {
                let before = gpu.static_batch_build_count();
                let via_view = rendered_bytes(&gpu, w, h, cfg, fog, checked);
                if checked {
                    assert_eq!(gpu.static_batch_build_count(), before + 2);
                }
                let reference_gpu = GpuBackend::new(w, h).unwrap();
                let (mut scene, cam) = nova3d::showcase::showcase_scene(w as f32 / h as f32);
                if checked {
                    scene.objects[0].transform.m[3] += 0.2;
                }
                let reference = reference_gpu.render_with_effects(&scene, &cam, cfg, fog);
                let expected: Vec<_> = reference.pixels.iter().map(|p| p.color).collect();
                assert_eq!(
                    via_view, expected,
                    "direct-view / offscreen differ at {w}x{h}, checked={checked}"
                );
            }
        }
    }
}
