//! Optional per-light shadows (up to two maps), separate from the legacy
//! combined-light shadow. Refresh maps when geometry or lights move.
use crate::{light::Light, math::Mat4, scene::Scene};

/// One camera-frustum projection assigned to a non-ambient scene light.
/// A perspective point-light projection does NOT cover 360 degrees.
#[derive(Clone, Copy, Debug)]
pub struct LightShadowSpec {
    pub light_index: usize,
    pub width: u32,
    pub height: u32,
    pub light_vp: Mat4,
    pub bias: f32,
    pub pcf: u32,
    pub darkness: f32,
}

/// CPU depth map plus its per-light projection.
#[derive(Clone, Debug)]
pub struct LightShadow {
    pub light_index: usize,
    pub depth: Vec<f32>,
    pub width: u32,
    pub height: u32,
    pub light_vp: Mat4,
    pub bias: f32,
    pub pcf: u32,
    pub darkness: f32,
}
impl LightShadow {
    pub fn spec(&self) -> LightShadowSpec {
        LightShadowSpec {
            light_index: self.light_index,
            width: self.width,
            height: self.height,
            light_vp: self.light_vp,
            bias: self.bias,
            pcf: self.pcf,
            darkness: self.darkness,
        }
    }
}

/// Validate before allocating GPU resources or changing an active configuration.
pub fn validate_specs(scene: &Scene, maps: &[LightShadowSpec]) -> Result<(), &'static str> {
    if scene.lights.len() > 8 {
        return Err("per-light shadows support at most 8 scene lights");
    }
    if maps.len() > 2 {
        return Err("at most two per-light shadow maps are supported");
    }
    for (i, m) in maps.iter().enumerate() {
        if m.light_index >= scene.lights.len()
            || matches!(scene.lights[m.light_index], Light::Ambient { .. })
        {
            return Err("shadow light index must reference a non-ambient scene light");
        }
        if maps[..i].iter().any(|x| x.light_index == m.light_index) {
            return Err("duplicate shadow light index");
        }
        if m.width < 2
            || m.height < 2
            || (m.width as usize).checked_mul(m.height as usize).is_none()
        {
            return Err("invalid shadow map dimensions");
        }
        if !m.bias.is_finite()
            || !m.darkness.is_finite()
            || !(0.0..=1.0).contains(&m.darkness)
            || !matches!(m.pcf, 1 | 3 | 5)
            || !m.light_vp.m.iter().all(|x| x.is_finite())
        {
            return Err("invalid shadow map parameters");
        }
    }
    Ok(())
}
pub fn validate(scene: &Scene, maps: &[LightShadow]) -> Result<(), &'static str> {
    let specs: Vec<_> = maps.iter().map(LightShadow::spec).collect();
    validate_specs(scene, &specs)?;
    for m in maps {
        if (m.width as usize).checked_mul(m.height as usize) != Some(m.depth.len())
            || !m
                .depth
                .iter()
                .all(|v| v.is_finite() && (0.0..=1.0).contains(v))
        {
            return Err("invalid shadow depth data");
        }
    }
    Ok(())
}
