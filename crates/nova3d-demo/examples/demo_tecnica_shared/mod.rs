//! Technical demo state, not general-purpose physics or game rules.
#[allow(dead_code)] // The demo also compiles without the optional audio feature.
pub mod sonido;
use nova3d::math::Vec3;
use nova3d::{primitives, Camera, Color, Light, Material, Object, Scene, Texture, Transform};
use nova3d_demo::flat_controller::{walk_delta, FlatWorld};

const RADIUS: f32 = 0.28;
const SPEED: f32 = 2.4;
const TARGET: Vec3 = Vec3::new(0.0, 1.4, -3.72);
// Crates in the room. Rectangle bounds match the rendered crate meshes.
const BOXES: [[f32; 4]; 2] = [[-2.15, -1.05, -0.8, 0.3], [1.05, 2.15, -1.8, -0.7]];
const CENTER_BOUNDS: [f32; 4] = [-3.72 + 1.0, 3.72 - 1.0, -3.72, 3.72];

#[derive(Default, Clone, Copy)]
pub struct Controls {
    pub forward: f32,
    pub right: f32,
    pub yaw_delta: f32,
    pub pitch_delta: f32,
    pub interact: bool,
}

#[derive(Clone, Debug)]
pub struct Demo {
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub enabled: bool,
}
impl Default for Demo {
    fn default() -> Self {
        Self {
            pos: Vec3::new(0., 1.55, 3.0),
            yaw: 0.,
            pitch: 0.,
            enabled: false,
        }
    }
}
impl Demo {
    pub fn forward(&self) -> Vec3 {
        nova3d_demo::forward_dir(self.yaw, self.pitch)
    }
    pub fn camera(&self, aspect: f32) -> Camera {
        let mut cam = Camera::new(
            self.pos,
            self.pos + self.forward(),
            65f32.to_radians(),
            aspect,
        );
        cam.near = 0.1;
        cam.far = 40.;
        cam
    }
    pub fn can_interact(&self) -> bool {
        let diff = TARGET - self.pos;
        let len = diff.length();
        len <= 1.65 && len > 0.0001 && self.forward().dot(diff * (1. / len)) >= 0.80
    }
    pub fn step(&mut self, input: Controls, dt: f32) -> bool {
        self.yaw -= input.yaw_delta;
        self.pitch = (self.pitch + input.pitch_delta).clamp(-1.2, 1.2);
        let dt = if dt.is_finite() {
            dt.clamp(0., 0.1)
        } else {
            0.
        };
        let world = FlatWorld::new(CENTER_BOUNDS, &BOXES, RADIUS).expect("valid demo world");
        let motion = walk_delta(self.yaw, input.forward, input.right, SPEED, dt)
            .expect("finite demo controls");
        self.pos = world
            .move_center(self.pos, motion)
            .expect("valid demo position");
        if input.interact && self.can_interact() {
            self.enabled = !self.enabled;
            return true;
        }
        false
    }
}
fn block(scene: &mut Scene, pos: Vec3, size: Vec3, color: Color) -> usize {
    let i = scene.objects.len();
    scene.add_object(
        Object::new(primitives::cube(1.), Material::matte(color))
            .with_transform(&Transform::at(pos).with_scale(size)),
    );
    i
}
pub fn scene(enabled: bool) -> Scene {
    let mut scene = Scene::new();
    scene.background = Color::rgb(0.08, 0.10, 0.13);
    let tex = Texture::checker(
        64,
        8,
        Color::rgb(0.20, 0.23, 0.22),
        Color::rgb(0.38, 0.40, 0.36),
    );
    scene.add_object(Object::new(
        primitives::plane(6., 8., 1, 1),
        Material::pixel_art(tex),
    ));
    let wall = Color::rgb(0.37, 0.43, 0.43);
    block(
        &mut scene,
        Vec3::new(-3.1, 1.5, 0.),
        Vec3::new(0.2, 3., 8.2),
        wall,
    );
    block(
        &mut scene,
        Vec3::new(3.1, 1.5, 0.),
        Vec3::new(0.2, 3., 8.2),
        wall,
    );
    block(
        &mut scene,
        Vec3::new(0., 1.5, -4.1),
        Vec3::new(6.2, 3., 0.2),
        wall,
    );
    block(
        &mut scene,
        Vec3::new(0., 1.5, 4.1),
        Vec3::new(6.2, 3., 0.2),
        wall,
    );
    for b in BOXES {
        block(
            &mut scene,
            Vec3::new((b[0] + b[1]) * 0.5, 0.55, (b[2] + b[3]) * 0.5),
            Vec3::new(b[1] - b[0], 1.1, b[3] - b[2]),
            Color::rgb(0.52, 0.31, 0.17),
        );
    }
    let light = if enabled {
        Color::rgb(0.1, 0.95, 0.75)
    } else {
        Color::rgb(1.0, 0.66, 0.10)
    };
    block(&mut scene, TARGET, Vec3::new(0.48, 0.48, 0.18), light);
    scene.add_light(Light::ambient(Color::WHITE, 0.52));
    scene.add_light(Light::point(
        Vec3::new(0., 2.6, -1.),
        Color::rgb(1., 0.91, 0.77),
        1.2,
        12.,
    ));
    scene
}
