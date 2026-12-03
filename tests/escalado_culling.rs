//! Differential rendering checks: disabling CPU camera culling must not change
//! these fixed scenes, including when the shadow maps are generated separately.
#[path = "../examples/sombras_multiples_shared/mod.rs"]
mod fixture;
use nova3d::math::Vec3;
use nova3d::{retro_style::RetroSettings, texture::TextureQuality, SoftwareBackend, Transform};

#[test]
fn cpu_culling_matches_reference_for_fixed_scenes_and_shadow_maps() {
    for extra in [0, 64, 256] {
        for outside in [false, true] {
            let (mut scene, camera) = fixture::scene();
            let template = scene.objects[11].clone();
            for i in 0..extra {
                let mut object = template.clone();
                let x = if outside {
                    1000.0 + (i % 8) as f32
                } else {
                    -3.0 + (i % 8) as f32 * 0.85
                };
                object.transform = Transform::at(Vec3::new(x, 0.3, 2.0 - (i / 8) as f32 * 0.7))
                    .with_scale(Vec3::new(0.4, 0.6, 0.4))
                    .to_matrix();
                scene.objects.push(object);
            }
            let maps = fixture::maps(&mut scene, 0.0);
            let culled = SoftwareBackend::new(384, 288);
            let mut reference = SoftwareBackend::new(384, 288);
            reference.cull_frustum = false;
            for shadows in [&maps[..0], &maps[..]] {
                let draw = |backend: &SoftwareBackend| {
                    backend
                        .render_scene_with_light_shadows(
                            &scene,
                            &camera,
                            RetroSettings::default(),
                            Default::default(),
                            TextureQuality {
                                mipmaps: true,
                                anisotropic_4x: false,
                            },
                            shadows,
                        )
                        .unwrap()
                };
                let a = draw(&culled);
                let b = draw(&reference);
                assert_eq!(a.pixels.len(), b.pixels.len());
                for (i, (a, b)) in a.pixels.iter().zip(&b.pixels).enumerate() {
                    assert_eq!(
                        a.color,
                        b.color,
                        "RGB: extra={extra} outside={outside} shadow_count={} pixel={i}",
                        shadows.len()
                    );
                    assert_eq!(
                        a.depth.to_bits(),
                        b.depth.to_bits(),
                        "depth: extra={extra} outside={outside} shadow_count={} pixel={i}",
                        shadows.len()
                    );
                }
            }
        }
    }
}
