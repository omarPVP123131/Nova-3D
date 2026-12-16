//! Light sources for the shading pipeline.

use nova3d_core::color::Color;
use nova3d_math::Vec3;

#[derive(Clone, Debug)]
pub enum Light {
    /// Constant fill light. Scaled by the surface base color.
    Ambient { color: Color, intensity: f32 },
    /// Parallel rays from an infinite source. `direction` is the direction the
    /// light *travels* (e.g. straight down = `(0, -1, 0)`).
    Directional {
        direction: Vec3,
        color: Color,
        intensity: f32,
    },
    /// Omnidirectional point light with quadratic falloff out to `range`.
    Point {
        position: Vec3,
        color: Color,
        intensity: f32,
        range: f32,
    },
    /// Spotlight (linterna): cono con caída suave. `direction` apunta hacia
    /// dónde ilumina; el cono va de `inner_angle` (plena) a `outer_angle`
    /// (cero), ambos en radianes medidos desde el eje.
    Spot {
        position: Vec3,
        direction: Vec3,
        color: Color,
        intensity: f32,
        range: f32,
        inner_angle: f32,
        outer_angle: f32,
    },
}

impl Light {
    pub fn ambient(color: Color, intensity: f32) -> Self {
        Self::Ambient { color, intensity }
    }
    pub fn directional(direction: Vec3, color: Color, intensity: f32) -> Self {
        Self::Directional {
            direction: direction.normalize(),
            color,
            intensity,
        }
    }
    pub fn point(position: Vec3, color: Color, intensity: f32, range: f32) -> Self {
        Self::Point {
            position,
            color,
            intensity,
            range,
        }
    }
    pub fn spot(
        position: Vec3,
        direction: Vec3,
        color: Color,
        intensity: f32,
        range: f32,
        inner_angle: f32,
        outer_angle: f32,
    ) -> Self {
        Self::Spot {
            position,
            direction: direction.normalize(),
            color,
            intensity,
            range,
            inner_angle,
            outer_angle,
        }
    }
}
