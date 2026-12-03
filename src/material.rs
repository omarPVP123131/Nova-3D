//! Surface materials: albedo, optional diffuse texture, specular highlight.

use crate::color::Color;
use crate::math::Vec2;
use crate::texture::{FilterMode, Texture};

/// When lighting is evaluated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShadeMode {
    /// One flat normal per triangle — faceted, retro look.
    Flat,
    /// Lighting computed per vertex, then interpolated. Cheap but blurry.
    Gouraud,
    /// Lighting computed per fragment with interpolated normals. Best quality.
    Phong,
}

#[derive(Clone, Debug)]
pub struct Material {
    /// Base / diffuse tint multiplied with the texture (if any).
    pub albedo: Color,
    pub diffuse_texture: Option<Texture>,
    /// Specular color (highlight tint).
    pub specular: Color,
    /// Phong exponent. 0 disables specular.
    pub shininess: f32,
    pub shade_mode: ShadeMode,
    pub filter: FilterMode,
    /// Optional camera depth offset in normalized [0,1] depth units. Negative
    /// pulls toward the camera; positive pushes away. Default zero. Intended
    /// for intentionally overlapping surfaces; it can override real depth
    /// ordering and affects camera clipping/fog. It does not affect shadow maps.
    /// Finite values clamp to ±0.001; non-finite values disable the offset.
    pub depth_bias: f32,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            albedo: Color::rgb(0.8, 0.8, 0.8),
            diffuse_texture: None,
            specular: Color::rgb(0.1, 0.1, 0.1),
            shininess: 16.0,
            shade_mode: ShadeMode::Phong,
            filter: FilterMode::Bilinear,
            depth_bias: 0.0,
        }
    }
}

impl Material {
    /// Effective bounded camera-depth offset. Non-finite values disable it.
    pub fn normalized_depth_bias(&self) -> f32 {
        if self.depth_bias.is_finite() {
            self.depth_bias.clamp(-0.001, 0.001)
        } else {
            0.0
        }
    }

    /// Texture sample (white if there is no texture) — used for Gouraud tinting.
    pub fn texture_sample(&self, uv: Vec2) -> Color {
        match &self.diffuse_texture {
            Some(t) => t.sample(uv.x, uv.y, self.filter),
            None => Color::WHITE,
        }
    }

    /// Final diffuse base color at a UV: `texture * albedo` (or just albedo).
    pub fn base_color(&self, uv: Vec2) -> Color {
        self.texture_sample(uv) * self.albedo
    }

    /// A purely diffuse (matte) material.
    pub fn matte(albedo: Color) -> Self {
        Self {
            albedo,
            specular: Color::BLACK,
            shininess: 0.0,
            ..Default::default()
        }
    }

    /// A shiny material with a strong specular highlight.
    pub fn shiny(albedo: Color, shininess: f32) -> Self {
        Self {
            albedo,
            specular: Color::WHITE,
            shininess,
            ..Default::default()
        }
    }

    /// Pixel-art diffuse material: nearest filtering and no specular highlight.
    /// UVs remain perspective-correct; this is not PS1 hardware emulation.
    /// Existing materials and renderer-wide settings are unaffected.
    pub fn pixel_art(texture: Texture) -> Self {
        Self {
            albedo: Color::WHITE,
            diffuse_texture: Some(texture),
            specular: Color::BLACK,
            shininess: 0.0,
            shade_mode: ShadeMode::Phong,
            filter: FilterMode::Nearest,
            depth_bias: 0.0,
        }
    }

    /// Matte material driven by a diffuse texture.
    pub fn textured(texture: Texture) -> Self {
        Self {
            albedo: Color::WHITE,
            diffuse_texture: Some(texture),
            specular: Color::rgb(0.15, 0.15, 0.15),
            shininess: 16.0,
            shade_mode: ShadeMode::Phong,
            filter: FilterMode::Bilinear,
            depth_bias: 0.0,
        }
    }
}
