//! Original procedural low-resolution test materials, not final game assets.
#![allow(dead_code)]
use nova3d::math::{radians, Vec2, Vec3};
use nova3d::mesh::Vertex;
use nova3d::texture::FilterMode;
use nova3d::{fog::FogSettings, primitives};
use nova3d::{
    Backend, Camera, Color, Light, Material, Mesh, Object, RenderMode, Scene, SoftwareBackend,
    Texture, Transform,
};

pub const MAP: u32 = 256;
pub const BIAS: f32 = 0.004;
pub const PCF: u32 = 3;
pub const DARKNESS: f32 = 0.65;
fn hash(x: u32, y: u32, seed: u32) -> i16 {
    let mut n = x
        .wrapping_mul(374761393)
        .wrapping_add(y.wrapping_mul(668265263))
        .wrapping_add(seed.wrapping_mul(362437));
    n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    ((n ^ (n >> 16)) % 15) as i16 - 7
}
fn rgb(base: [i16; 3], shade: i16) -> [u8; 4] {
    [
        (base[0] + shade).clamp(0, 255) as u8,
        (base[1] + shade).clamp(0, 255) as u8,
        (base[2] + shade).clamp(0, 255) as u8,
        255,
    ]
}
fn generated(kind: u32) -> Texture {
    let n = 64;
    let mut data = Vec::with_capacity(n * n);
    for y in 0..n as u32 {
        for x in 0..n as u32 {
            let noise = hash(x / 2, y / 2, kind);
            let (base, shade) = match kind {
                0 => {
                    // Concrete tiles: two-by-two joints and weathered flecks.
                    let joint = x % 32 < 2 || y % 32 < 2;
                    let v = if joint {
                        -35
                    } else {
                        noise + if hash(x, y, 8) > 5 { -12 } else { 0 }
                    };
                    ([104, 101, 89], v)
                }
                1 => {
                    // Wall panel, broad trim lines and scattered stains.
                    let edge = !(3..=60).contains(&x) || !(3..=60).contains(&y);
                    let rail = (46..50).contains(&y) || (15..17).contains(&y);
                    let stain = if hash(x / 4, y / 5, kind) > 5 { -13 } else { 0 };
                    (
                        [106, 117, 110],
                        noise
                            + stain
                            + if edge {
                                -28
                            } else if rail {
                                -18
                            } else {
                                0
                            },
                    )
                }
                2 => {
                    // Painted equipment crate with reinforcing bands and rivets.
                    let edge = !(4..=59).contains(&x) || !(4..=59).contains(&y);
                    let bar = (27..=34).contains(&x) || (27..=34).contains(&y);
                    let bolt = (x % 28 < 3) && (y % 28 < 3);
                    let v = if bolt {
                        35
                    } else if edge {
                        -32
                    } else if bar {
                        12
                    } else {
                        noise + if x % 13 < 2 { -9 } else { 0 }
                    };
                    ([111, 75, 48], v)
                }
                _ => {
                    // Brushed painted metal with panel borders and rivets.
                    let edge = x < 3 || y < 3 || x > 60 || y > 60;
                    let bolt = !(8..=55).contains(&x) && !(8..=55).contains(&y);
                    (
                        [68, 77, 75],
                        noise
                            + if edge {
                                -24
                            } else if bolt {
                                24
                            } else {
                                0
                            },
                    )
                }
            };
            data.push(rgb(base, shade));
        }
    }
    Texture::new(n as u32, n as u32, data)
}
fn quad(points: [Vec3; 4], n: Vec3, uv: Vec2) -> Mesh {
    Mesh::new(
        vec![
            Vertex::new(points[0], n, Vec2::new(0., 0.)),
            Vertex::new(points[1], n, Vec2::new(uv.x, 0.)),
            Vertex::new(points[2], n, Vec2::new(uv.x, uv.y)),
            Vertex::new(points[3], n, Vec2::new(0., uv.y)),
        ],
        vec![0, 1, 2, 0, 2, 3],
    )
}
fn block(s: &mut Scene, pos: Vec3, size: Vec3, mat: Material) {
    s.add_object(
        Object::new(primitives::cube(1.), mat).with_transform(&Transform::at(pos).with_scale(size)),
    );
}
pub fn scene(filter: FilterMode) -> (Scene, Camera) {
    let mut s = Scene::new();
    s.background = Color::rgb(0.28, 0.32, 0.31);
    let mat = |kind| {
        let mut m = Material::pixel_art(generated(kind));
        m.filter = filter;
        m
    };
    let floor = mat(0);
    let wall = mat(1);
    let wood = mat(2);
    let metal = mat(3);
    // Explicit world-UV tiling, rather than stretching one texture over a corridor.
    s.add_object(Object::new(
        quad(
            [
                Vec3::new(-4., 0., 7.),
                Vec3::new(4., 0., 7.),
                Vec3::new(4., 0., -23.),
                Vec3::new(-4., 0., -23.),
            ],
            Vec3::UP,
            Vec2::new(4., 15.),
        ),
        floor,
    ));
    s.add_object(Object::new(
        quad(
            [
                Vec3::new(-4., 0., 7.),
                Vec3::new(-4., 0., -23.),
                Vec3::new(-4., 4., -23.),
                Vec3::new(-4., 4., 7.),
            ],
            Vec3::new(1., 0., 0.),
            Vec2::new(15., 2.),
        ),
        wall.clone(),
    ));
    s.add_object(Object::new(
        quad(
            [
                Vec3::new(4., 0., -23.),
                Vec3::new(4., 0., 7.),
                Vec3::new(4., 4., 7.),
                Vec3::new(4., 4., -23.),
            ],
            Vec3::new(-1., 0., 0.),
            Vec2::new(15., 2.),
        ),
        wall,
    ));
    // Architectural supports and a few matte textured objects. No camera movement.
    for z in [2., -4., -10., -16.] {
        for x in [-3.85, 3.85] {
            block(
                &mut s,
                Vec3::new(x, 2., z),
                Vec3::new(0.3, 4., 0.32),
                metal.clone(),
            );
        }
    }
    block(
        &mut s,
        Vec3::new(-1.6, 0.7, 1.0),
        Vec3::new(1.4, 1.4, 1.4),
        wood.clone(),
    );
    block(
        &mut s,
        Vec3::new(-1.55, 1.75, 1.0),
        Vec3::new(0.8, 0.7, 0.8),
        wood.clone(),
    );
    block(
        &mut s,
        Vec3::new(1.8, 0.5, -4.0),
        Vec3::new(1., 1., 1.),
        wood,
    );
    block(
        &mut s,
        Vec3::new(3.75, 1.8, -1.5),
        Vec3::new(0.35, 1.6, 1.2),
        metal,
    );
    s.add_light(Light::ambient(Color::rgb(0.78, 0.86, 0.84), 0.37));
    s.add_light(Light::point(
        Vec3::new(1.0, 3.3, 3.2),
        Color::rgb(1.0, 0.85, 0.68),
        1.15,
        14.,
    ));
    let mut cam = Camera::new(
        Vec3::new(0., 1.7, 6.),
        Vec3::new(0., 1.4, -8.),
        radians(68.),
        4. / 3.,
    );
    cam.near = 0.2;
    cam.far = 80.;
    (s, cam)
}
pub fn fog() -> FogSettings {
    FogSettings {
        enabled: true,
        color: Color::rgb(0.28, 0.32, 0.31),
        start: 6.,
        end: 26.,
        opacity: 0.88,
    }
}
pub fn light_camera(s: &mut Scene, t: f32) -> Camera {
    let p = Vec3::new(1.0 + 0.8 * t.sin(), 3.3, 3.2 + 0.25 * t.cos());
    if let Light::Point { position, .. } = &mut s.lights[1] {
        *position = p;
    }
    let mut c = Camera::new(p, Vec3::new(-1., 0.5, 0.), radians(115.), 1.);
    c.near = 0.4;
    c.far = 32.;
    c
}
pub fn cpu_map(s: &Scene, c: &Camera) -> Vec<f32> {
    let mut r = SoftwareBackend::new(MAP, MAP);
    r.mode = RenderMode::Depth;
    r.render_scene(s, c)
        .pixels
        .iter()
        .map(|p| p.depth)
        .collect()
}
pub fn configure_cpu(r: &mut SoftwareBackend, map: Vec<f32>, lc: &Camera) {
    r.shadow_map = Some(map);
    r.shadow_width = MAP;
    r.shadow_height = MAP;
    r.shadow_vp = Some(lc.view_projection());
    r.shadow_bias = BIAS;
    r.shadow_pcf = PCF;
    r.shadow_darkness = DARKNESS;
}
