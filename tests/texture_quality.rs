#[path="../examples/materiales_shared/mod.rs"] mod fixture;
use nova3d::SoftwareBackend;
use nova3d::texture::{FilterMode,TextureQuality};
use nova3d::retro_style::RetroSettings;
fn changed(a:&nova3d::Framebuffer,b:&nova3d::Framebuffer)->usize {a.pixels.iter().zip(&b.pixels).filter(|(x,y)|(0..3).any(|i|x.color[i].abs_diff(y.color[i])>=3)).count()}
#[test]
fn quality_requires_mipmaps_and_changes_oblique_floor() {
 let (s,c)=fixture::scene(FilterMode::Bilinear);let cpu=SoftwareBackend::new(128,96);let r=RetroSettings::default();let fog=fixture::fog();
 let base=cpu.render_scene_with_effects(&s,&c,r,fog);
 let off=cpu.render_scene_with_texture_quality(&s,&c,r,fog,TextureQuality{mipmaps:false,anisotropic_4x:true});assert_eq!(changed(&base,&off),0);
 let a=cpu.render_scene_with_texture_quality(&s,&c,r,fog,TextureQuality{mipmaps:true,anisotropic_4x:false});let b=cpu.render_scene_with_texture_quality(&s,&c,r,fog,TextureQuality{mipmaps:true,anisotropic_4x:true});
 assert!(changed(&a,&b)>100);
}
#[cfg(feature="gpu")]
#[test]
#[ignore="requires wgpu adapter"]
fn quality_cpu_gpu_moving_textures_and_toggle() {
 use nova3d::gpu_backend::GpuBackend;
 let gpu=GpuBackend::new(128,96).unwrap(); let mut cpu=SoftwareBackend::new(128,96); eprintln!("adapter {}",gpu.adapter_info);
 for filter in [FilterMode::Nearest,FilterMode::Bilinear] { let (mut s,mut c)=fixture::scene(filter);let lc=fixture::light_camera(&mut s,0.);fixture::configure_cpu(&mut cpu,fixture::cpu_map(&s,&lc),&lc);gpu.render_shadow_map_on_gpu(&s,lc.view_projection(),fixture::MAP,fixture::MAP,fixture::BIAS,fixture::PCF,fixture::DARKNESS);
  for dz in [0.,-0.07] {c.position.z=6.+dz;c.target.z=-8.+dz;for aniso in [false,true]{let q=TextureQuality{mipmaps:true,anisotropic_4x:aniso};gpu.set_texture_quality(q);let a=cpu.render_scene_with_texture_quality(&s,&c,RetroSettings::default(),fixture::fog(),q);let b=gpu.render_with_effects(&s,&c,RetroSettings::default(),fixture::fog());let sum:u64=a.pixels.iter().zip(&b.pixels).map(|(x,y)|(0..3).map(|i|x.color[i].abs_diff(y.color[i]) as u64).sum::<u64>()).sum();let e=sum as f64/(128.*96.*3.); eprintln!("{filter:?} aniso={aniso} dz={dz} mean={e:.4}");assert!(e<3.0);}}
 }
}
