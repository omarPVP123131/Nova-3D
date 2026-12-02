//! Shared procedural scene for still and animated retro previews.
use nova3d::math::Vec3;
use nova3d::{
    primitives, Camera, Color, Light, Material, Object, Scene, ShadeMode, Texture, Transform,
};

fn stone_texture() -> Texture {
    let mut p = vec![[0u8; 4]; 32 * 32];
    for y in 0..32u32 {
        for x in 0..32u32 {
            let mortar = y % 8 == 0 || (x + if (y / 8) % 2 == 0 { 0 } else { 8 }) % 16 == 0;
            let n = ((x * 13 + y * 19 + (x * y * 3)) % 17) as u8;
            p[(y * 32 + x) as usize] = if mortar {
                [51, 48, 44, 255]
            } else {
                [99 + n, 92 + n, 77 + n, 255]
            };
        }
    }
    Texture::new(32, 32, p)
}
fn road_texture() -> Texture {
    let mut p = vec![[0u8; 4]; 32 * 32];
    for y in 0..32u32 {
        for x in 0..32u32 {
            let n = ((x * 31 + y * 19 + x * y * 7) % 22) as u8;
            let line = (x + 2 * y) % 29 == 0 || (x + 32 - y) % 31 == 0;
            p[(y * 32 + x) as usize] = if line {
                [47, 48, 45, 255]
            } else {
                [79 + n, 80 + n, 74 + n, 255]
            };
        }
    }
    Texture::new(32, 32, p)
}
fn matte(c: Color) -> Material {
    let mut m = Material::matte(c);
    m.shade_mode = ShadeMode::Gouraud;
    m
}
fn tex(t: Texture) -> Material {
    let mut m = Material::textured(t);
    m.specular = Color::BLACK;
    m.shade_mode = ShadeMode::Gouraud;
    m
}
fn block(scene: &mut Scene, pos: [f32; 3], size: [f32; 3], material: Material) {
    scene.add_object(
        Object::new(primitives::cube(1.0), material).with_transform(
            &Transform::at(Vec3::new(pos[0], pos[1], pos[2]))
                .with_scale(Vec3::new(size[0], size[1], size[2])),
        ),
    );
}
pub fn build_scene() -> (Scene, Camera) {
    let mut s = Scene::new();
    s.background = Color::rgb(0.075, 0.115, 0.14);
    let road = tex(road_texture());
    s.add_object(
        Object::new(primitives::plane(22.0, 44.0, 1, 1), road)
            .with_transform(&Transform::at(Vec3::new(0.0, 0.0, -6.0))),
    );
    let stone = tex(stone_texture());
    // Close industrial walls, with silhouettes and windows; repeated shared textures.
    for side in [-1.0f32, 1.0] {
        for (z, height) in [(-2.0, 4.6), (-9.0, 5.8), (-16.0, 4.2)] {
            block(
                &mut s,
                [side * 5.1, height / 2.0, z],
                [2.3, height, 6.8],
                stone.clone(),
            );
            for level in 0..2 {
                for dz in [-2.0f32, 0.6] {
                    block(
                        &mut s,
                        [side * 3.92, 1.35 + level as f32 * 1.55, z + dz],
                        [0.09, 0.86, 0.86],
                        matte(Color::rgb(0.035, 0.055, 0.06)),
                    );
                }
            }
        }
        block(
            &mut s,
            [side * 3.55, 0.08, -5.0],
            [0.45, 0.16, 31.0],
            matte(Color::rgb(0.38, 0.36, 0.32)),
        );
        // Fence posts and rails lead the eye down the street.
        for z in [-1.0, -4.5, -8.0, -11.5, -15.0] {
            block(
                &mut s,
                [side * 3.18, 0.85, z],
                [0.10, 1.7, 0.10],
                matte(Color::rgb(0.18, 0.19, 0.18)),
            );
        }
        block(
            &mut s,
            [side * 3.18, 1.40, -8.0],
            [0.07, 0.07, 14.1],
            matte(Color::rgb(0.18, 0.19, 0.18)),
        );
    }
    // Far wall + doorway as a focal point.
    block(&mut s, [0.0, 2.0, -18.4], [8.0, 4.0, 0.6], stone.clone());
    block(
        &mut s,
        [0.0, 1.2, -18.02],
        [2.2, 2.4, 0.08],
        matte(Color::rgb(0.07, 0.10, 0.10)),
    );
    // Lamp post and amber sign.
    block(
        &mut s,
        [-2.65, 2.1, -5.8],
        [0.13, 4.2, 0.13],
        matte(Color::rgb(0.22, 0.20, 0.17)),
    );
    block(
        &mut s,
        [-2.30, 4.1, -5.8],
        [0.85, 0.12, 0.12],
        matte(Color::rgb(0.22, 0.20, 0.17)),
    );
    block(
        &mut s,
        [-1.92, 3.95, -5.8],
        [0.30, 0.18, 0.26],
        matte(Color::rgb(1.0, 0.62, 0.19)),
    );
    // Crates in the foreground.
    let wood = matte(Color::rgb(0.38, 0.25, 0.16));
    block(&mut s, [-2.30, 0.47, 2.7], [0.95, 0.94, 0.95], wood.clone());
    block(&mut s, [-2.30, 1.08, 2.7], [0.64, 0.30, 0.64], wood.clone());
    block(&mut s, [2.50, 0.36, -0.2], [0.73, 0.72, 0.73], wood);
    // Static low-poly mannequin as an aesthetic reference, not gameplay.
    let body = matte(Color::rgb(0.26, 0.32, 0.25));
    let skin = matte(Color::rgb(0.45, 0.51, 0.37));
    let pants = matte(Color::rgb(0.19, 0.22, 0.22));
    let z = 2.3;
    let x = 0.52;
    block(&mut s, [x, 1.23, z], [0.57, 0.70, 0.29], body.clone());
    s.add_object(
        Object::new(primitives::sphere(1.0, 8, 6), skin.clone()).with_transform(
            &Transform::at(Vec3::new(x, 1.78, z)).with_scale(Vec3::new(0.22, 0.23, 0.19)),
        ),
    );
    for dx in [-0.16f32, 0.16] {
        block(&mut s, [x + dx, 0.48, z], [0.22, 0.91, 0.24], pants.clone());
    }
    for dx in [-0.40f32, 0.40] {
        block(&mut s, [x + dx, 1.18, z], [0.18, 0.72, 0.18], body.clone());
    }
    for dx in [-0.10f32, 0.10] {
        block(
            &mut s,
            [x + dx, 1.83, z + 0.20],
            [0.10, 0.09, 0.04],
            matte(Color::rgb(0.78, 0.23, 0.13)),
        );
    }
    // Painted road markers provide scale and show perspective.
    for z in [-12.0, -7.0, -2.0, 3.0] {
        block(
            &mut s,
            [-0.12, 0.015, z],
            [0.18, 0.025, 1.45],
            matte(Color::rgb(0.61, 0.56, 0.38)),
        );
    }
    s.add_light(Light::spot(
        Vec3::new(0.0, 1.7, 8.4),
        Vec3::new(0.0, -0.03, -1.0),
        Color::rgb(1.0, 0.85, 0.68),
        1.1,
        18.0,
        20f32.to_radians(),
        45f32.to_radians(),
    ));
    s.add_light(Light::ambient(Color::rgb(0.67, 0.74, 0.78), 0.90));
    s.add_light(Light::directional(
        Vec3::new(-0.4, -1.0, -0.25),
        Color::rgb(0.50, 0.58, 0.62),
        0.65,
    ));
    s.add_light(Light::point(
        Vec3::new(-1.9, 3.85, -5.4),
        Color::rgb(1.0, 0.62, 0.28),
        1.4,
        7.0,
    ));
    let mut camera = Camera::new(
        Vec3::new(0.0, 1.65, 8.5),
        Vec3::new(0.0, 1.55, -4.0),
        60f32.to_radians(),
        4.0 / 3.0,
    );
    camera.near = 0.1;
    camera.far = 50.0;
    (s, camera)
}
pub fn fog(fb: &mut nova3d::Framebuffer, camera: &Camera) {
    // Linearized perspective depth, then blend toward the scene's sky color.
    let fog = [19.0f32, 29.0, 36.0];
    for p in &mut fb.pixels {
        if p.depth >= 1.0 {
            continue;
        }
        let ndc = 2.0 * p.depth - 1.0;
        let d = (2.0 * camera.near * camera.far)
            / (camera.far + camera.near - ndc * (camera.far - camera.near));
        let amount = ((d - 9.0) / 22.0).clamp(0.0, 0.75);
        for c in 0..3 {
            p.color[c] = ((p.color[c] as f32) * (1.0 - amount) + fog[c] * amount)
                .round()
                .clamp(0.0, 255.0) as u8;
        }
    }
}
