//! Gameplay controllers built on the ECS: input, time, and a first-person
//! fly/walk camera + player movement. All deterministic and headless-testable.
//!
//! These are the first real "gameplay" systems of the engine — the same
//! building blocks a 3D action / FPS game uses.

use crate::{Camera, Transform};
use nova3d::ecs::World;
use nova3d_math::{Quat, Vec3};

// ---- Input ---------------------------------------------------------------

/// Per-frame input state. In a windowed app a window event system writes this;
/// in tests you set it directly.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    /// Strafe: -1 (left) .. 1 (right).
    pub move_x: f32,
    /// Vertical: -1 (down) .. 1 (up).
    pub move_y: f32,
    /// Forward/back: -1 (back) .. 1 (forward).
    pub move_z: f32,
    /// (yaw_delta, pitch_delta) accumulated this frame. Positive pitch = up.
    pub look_delta: (f32, f32),
    /// Sprint multiplier.
    pub boost: bool,
    /// Touch/drag position in normalized [0,1] coords when active (roadmap M9-118).
    pub touch_pos: Option<(f32, f32)>,
    /// Pinch/drag delta magnitude for touch gestures.
    pub gesture_delta: f32,
}

// ---- Time ----------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct Time {
    pub fixed_dt: f32,
    pub elapsed: f32,
    pub frame: u64,
    /// Multiplier on real time (1.0 = normal, 2.0 = fast-forward).
    pub scale: f32,
    /// Freeze the simulation when true.
    pub paused: bool,
}

impl Default for Time {
    fn default() -> Self {
        Self {
            fixed_dt: 1.0 / 60.0,
            elapsed: 0.0,
            frame: 0,
            scale: 1.0,
            paused: false,
        }
    }
}

impl Time {
    /// Effective step delta: `0` when paused, else `fixed_dt * scale`.
    pub fn dt(&self) -> f32 {
        if self.paused {
            0.0
        } else {
            self.fixed_dt * self.scale
        }
    }
}

/// Advance the clock by one fixed step. Register first in the schedule.
pub fn time_step_system(world: &mut World) {
    if let Some(t) = world.resource_mut::<Time>() {
        t.elapsed += t.dt();
        t.frame += 1;
    }
}

// ---- First-person controller ---------------------------------------------

/// First-person controller state. Pair with a [`Transform`] on the same entity.
#[derive(Clone, Copy, Debug)]
pub struct FpsController {
    pub yaw: f32,
    pub pitch: f32,
    pub speed: f32,
    pub sensitivity: f32,
    pub pitch_limit: f32,
}

impl Default for FpsController {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: 0.0,
            speed: 5.0,
            sensitivity: 0.0025,
            pitch_limit: 1.55, // ~89°
        }
    }
}

/// Camera projection settings (kept as a resource).
#[derive(Clone, Copy, Debug)]
pub struct CameraSettings {
    pub fov: f32,
    pub aspect: f32,
    pub near: f32,
    pub far: f32,
}

impl Default for CameraSettings {
    fn default() -> Self {
        Self {
            fov: 60.0_f32.to_radians(),
            aspect: 4.0 / 3.0,
            near: 0.1,
            far: 1000.0,
        }
    }
}

/// The camera the renderer should use this frame, updated by the camera system.
#[derive(Clone, Debug)]
pub struct ActiveCamera(pub Camera);

/// Unit look direction from yaw/pitch. yaw=0,pitch=0 -> -Z (into the screen).
pub fn forward_dir(yaw: f32, pitch: f32) -> Vec3 {
    let cp = pitch.cos();
    Vec3::new(-yaw.sin() * cp, pitch.sin(), -yaw.cos() * cp)
}

/// Unit right direction (horizontal) from yaw.
pub fn right_dir(yaw: f32) -> Vec3 {
    Vec3::new(yaw.cos(), 0.0, -yaw.sin())
}

/// Apply look + movement from [`Input`] to every [`FpsController`] + [`Transform`].
pub fn fps_move_system(world: &mut World) {
    let (input, dt) = {
        let input = match world.resource::<Input>() {
            Some(i) => *i,
            None => return,
        };
        let dt = world
            .resource::<Time>()
            .map(|t| t.fixed_dt)
            .unwrap_or(1.0 / 60.0);
        (input, dt)
    };

    world.for_each2_mut::<FpsController, Transform>(move |_, ctrl, tf| {
        // Look (mouse right => turn right => yaw decreases in this convention).
        ctrl.yaw -= input.look_delta.0 * ctrl.sensitivity;
        ctrl.pitch = (ctrl.pitch + input.look_delta.1 * ctrl.sensitivity)
            .clamp(-ctrl.pitch_limit, ctrl.pitch_limit);

        // Move on the horizontal plane (ignore pitch so looking down won't sink).
        let fwd = Vec3::new(-ctrl.yaw.sin(), 0.0, -ctrl.yaw.cos());
        let right = Vec3::new(ctrl.yaw.cos(), 0.0, -ctrl.yaw.sin());
        let s = ctrl.speed * if input.boost { 3.0 } else { 1.0 };
        tf.position += fwd * (input.move_z * s * dt);
        tf.position += right * (input.move_x * s * dt);
        tf.position += Vec3::UP * (input.move_y * s * dt);

        // Orient the entity so a rendered player faces its movement.
        tf.rotation = Quat::from_euler(ctrl.pitch, ctrl.yaw, 0.0);
    });
}

/// Build the [`ActiveCamera`] from the first [`FpsController`] entity.
pub fn fps_camera_system(world: &mut World) {
    let (pos, dir, fov, aspect, near, far) = {
        let settings = match world.resource::<CameraSettings>() {
            Some(s) => *s,
            None => return,
        };
        let (yaw, pitch, pos) = match world.query2::<FpsController, Transform>().next() {
            Some((_, c, t)) => (c.yaw, c.pitch, t.position),
            None => return,
        };
        (
            pos,
            forward_dir(yaw, pitch),
            settings.fov,
            settings.aspect,
            settings.near,
            settings.far,
        )
    };

    let mut cam = Camera::new(pos, pos + dir, fov, aspect);
    cam.near = near;
    cam.far = far;
    if let Some(active) = world.resource_mut::<ActiveCamera>() {
        active.0 = cam;
    }
}
