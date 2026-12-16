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

/// An explicit, opt-in candidate for a lighter per-light shadow setup.
/// Keeps only the first caller-prioritized map, at 128×128 with a single
/// comparison sample (PCF 1). Other lights remain lit but cast no map-based
/// shadow. This does not choose a backend, change texture quality, or guarantee
/// a speedup. Original descriptors are not modified. The usual validation and
/// cache invalidation requirements still apply. Not a 360° point-light shadow.
pub fn lightweight_shadow_specs(specs: &[LightShadowSpec]) -> Vec<LightShadowSpec> {
    specs
        .iter()
        .take(1)
        .map(|s| LightShadowSpec {
            width: 128,
            height: 128,
            pcf: 1,
            ..*s
        })
        .collect()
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

/// Exact per-update accounting; a regenerated CPU map has a new depth vector,
/// whereas GPU maps can be regenerated into an existing texture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShadowUpdateStats {
    pub rendered: usize,
    pub reused: usize,
    pub allocated: usize,
}

// Exact snapshots, not probabilistic hashes. Normals, UVs, materials and light
// colors do not change the depth-only geometry. Public mesh vectors can be
// edited without revision notifications, so checking costs O(vertices+indices)
// and retains a copy; this is an intentional correctness/space tradeoff.
#[derive(Clone, Debug, PartialEq, Eq)]
/// `pub` porque el backend GPU (en el facade hasta su división) lo
/// consume a través de la frontera del crate.
pub struct GeometrySnapshot(Vec<ObjectGeometry>);
#[derive(Clone, Debug, PartialEq, Eq)]
struct ObjectGeometry {
    transform: [u32; 16],
    vertices: Vec<[u32; 3]>,
    indices: Vec<u32>,
}
impl GeometrySnapshot {
    /// Compare without allocating a new copy on unchanged frames.
    pub fn matches(&self, scene: &Scene) -> bool {
        self.0.len() == scene.objects.len()
            && self.0.iter().zip(&scene.objects).all(|(saved, obj)| {
                saved
                    .transform
                    .iter()
                    .zip(obj.transform.m.iter())
                    .all(|(a, b)| *a == b.to_bits())
                    && saved.indices == obj.mesh.indices
                    && saved.vertices.len() == obj.mesh.vertices.len()
                    && saved.vertices.iter().zip(&obj.mesh.vertices).all(|(a, b)| {
                        *a == [
                            b.position.x.to_bits(),
                            b.position.y.to_bits(),
                            b.position.z.to_bits(),
                        ]
                    })
            })
    }
    pub fn capture(scene: &Scene) -> Self {
        Self(
            scene
                .objects
                .iter()
                .map(|obj| ObjectGeometry {
                    transform: obj.transform.m.map(f32::to_bits),
                    vertices: obj
                        .mesh
                        .vertices
                        .iter()
                        .map(|v| {
                            [
                                v.position.x.to_bits(),
                                v.position.y.to_bits(),
                                v.position.z.to_bits(),
                            ]
                        })
                        .collect(),
                    indices: obj.mesh.indices.clone(),
                })
                .collect(),
        )
    }
}
pub fn same_projection(a: Mat4, b: Mat4) -> bool {
    a.m.iter()
        .zip(b.m.iter())
        .all(|(a, b)| a.to_bits() == b.to_bits())
}

/// Optional exact-invalidation cache of CPU depth maps. Reuses unchanged maps;
/// geometry edits invalidate all maps, while changing one projection or size
/// refreshes only that light. Sampling parameters do not regenerate depth.
/// Call `update` again before rendering after any relevant scene change. The
/// caller must supply the current camera and recompute it when lights move.
#[derive(Default)]
pub struct CpuShadowCache {
    geometry: Option<GeometrySnapshot>,
    maps: Vec<LightShadow>,
}
impl CpuShadowCache {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn maps(&self) -> &[LightShadow] {
        &self.maps
    }
    /// Drop cached geometry and maps; legacy shadows are unaffected.
    pub fn clear(&mut self) {
        self.geometry = None;
        self.maps.clear();
    }
    /// Validate all inputs before modifying the cache. `views` consists of a
    /// descriptor and its exact camera; regenerate after a light moves.
    pub fn update(
        &mut self,
        scene: &Scene,
        views: &[(LightShadowSpec, crate::Camera)],
    ) -> Result<ShadowUpdateStats, &'static str> {
        use crate::{Backend, RenderMode, SoftwareBackend};
        let specs: Vec<_> = views.iter().map(|(s, _)| *s).collect();
        validate_specs(scene, &specs)?;
        if views
            .iter()
            .any(|(s, c)| !same_projection(s.light_vp, c.view_projection()))
        {
            return Err("shadow camera and light projection differ");
        }
        if views.is_empty() {
            self.clear();
            return Ok(ShadowUpdateStats::default());
        }
        let same_geometry = self.geometry.as_ref().is_some_and(|g| g.matches(scene));
        let replacement_geometry = if same_geometry {
            None
        } else {
            Some(GeometrySnapshot::capture(scene))
        };
        let mut old = std::mem::take(&mut self.maps);
        let mut updated = Vec::with_capacity(views.len());
        let mut stats = ShadowUpdateStats::default();
        for (spec, camera) in views {
            let position = old.iter().position(|m| m.light_index == spec.light_index);
            let previous = position.map(|i| old.swap_remove(i));
            let mut map = if let Some(mut m) = previous {
                if same_geometry
                    && m.width == spec.width
                    && m.height == spec.height
                    && same_projection(m.light_vp, spec.light_vp)
                {
                    stats.reused += 1;
                    m.bias = spec.bias;
                    m.pcf = spec.pcf;
                    m.darkness = spec.darkness;
                    m
                } else {
                    stats.rendered += 1;
                    stats.allocated += 1;
                    let mut r = SoftwareBackend::new(spec.width, spec.height);
                    r.mode = RenderMode::Depth;
                    m.depth = r
                        .render_scene(scene, camera)
                        .pixels
                        .iter()
                        .map(|p| p.depth)
                        .collect();
                    m.width = spec.width;
                    m.height = spec.height;
                    m.light_vp = spec.light_vp;
                    m.bias = spec.bias;
                    m.pcf = spec.pcf;
                    m.darkness = spec.darkness;
                    m
                }
            } else {
                stats.rendered += 1;
                stats.allocated += 1;
                let mut r = SoftwareBackend::new(spec.width, spec.height);
                r.mode = RenderMode::Depth;
                LightShadow {
                    light_index: spec.light_index,
                    depth: r
                        .render_scene(scene, camera)
                        .pixels
                        .iter()
                        .map(|p| p.depth)
                        .collect(),
                    width: spec.width,
                    height: spec.height,
                    light_vp: spec.light_vp,
                    bias: spec.bias,
                    pcf: spec.pcf,
                    darkness: spec.darkness,
                }
            };
            // In particular, keep the caller's current light index after reorder.
            map.light_index = spec.light_index;
            updated.push(map);
        }
        if let Some(geometry) = replacement_geometry {
            self.geometry = Some(geometry);
        }
        self.maps = updated;
        Ok(stats)
    }
}
