//! CPU textures: an RGBA byte buffer with nearest / bilinear sampling and
//! repeat wrapping. Procedural generators are provided so the demo renders
//! without any external assets, and real images can be loaded from disk.

use crate::color::Color;
use nova3d_math::Vec2;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

/// Texture minification/magnification filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FilterMode {
    Nearest,
    Bilinear,
}

/// Opt-in mipmap selection for textured rendering; defaults to off.
/// Apply the same value to each backend used by the application.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextureSettings {
    pub mipmaps: bool,
}

/// Optional quality mode for oblique surfaces. Four taps along the dominant
/// screen-space UV derivative; requires mipmaps. This is a bounded approximation,
/// not a promise of hardware anisotropic filtering.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextureQuality {
    pub mipmaps: bool,
    pub anisotropic_4x: bool,
}

// Globally unique content-version tokens. Never wrap or reuse a token.
static NEXT_TEXTURE_REVISION: AtomicU64 = AtomicU64::new(1);
fn next_texture_revision() -> u64 {
    let mut current = NEXT_TEXTURE_REVISION.load(Ordering::Relaxed);
    loop {
        let next = current
            .checked_add(1)
            .expect("texture version identifier space exhausted");
        match NEXT_TEXTURE_REVISION.compare_exchange_weak(
            current,
            next,
            Ordering::Relaxed,
            Ordering::Relaxed,
        ) {
            Ok(_) => return current,
            Err(actual) => current = actual,
        }
    }
}

/// Copy-on-write RGBA pixels. Clones share one immutable version until edited.
/// Mutation changes the version even if no pixels are actually changed.
#[derive(Clone, Debug)]
pub struct Texture {
    width: u32,
    height: u32,
    data: Arc<Vec<[u8; 4]>>,
    revision: u64,
    // Shared by unmodified clones. Mutation forks pixels and invalidates only
    // that clone's mip chain; dropped when the last reference is dropped.
    mip_cache: Arc<OnceLock<Vec<Texture>>>,
}

impl Texture {
    pub fn new(width: u32, height: u32, data: Vec<[u8; 4]>) -> Self {
        let expected = (width as usize)
            .checked_mul(height as usize)
            .expect("texture dimensions overflow");
        assert_eq!(data.len(), expected);
        Self {
            width,
            height,
            data: Arc::new(data),
            revision: next_texture_revision(),
            mip_cache: Arc::new(OnceLock::new()),
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }
    pub fn height(&self) -> u32 {
        self.height
    }
    pub fn pixels(&self) -> &[[u8; 4]] {
        self.data.as_slice()
    }

    /// Unique token for this content version, shared by unedited clones.
    /// Tokens are process-local and must not be persisted across runs.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Mutable pixel access forks shared data and invalidates the GPU version.
    /// The returned slice cannot change the length or dimensions.
    pub fn pixels_mut(&mut self) -> &mut [[u8; 4]] {
        self.revision = next_texture_revision();
        self.mip_cache = Arc::new(OnceLock::new());
        Arc::make_mut(&mut self.data).as_mut_slice()
    }

    /// A single solid color.
    pub fn solid(color: Color, width: u32, height: u32) -> Self {
        let c = color.clamp().to_rgba_bytes();
        Self::new(width, height, vec![c; (width * height) as usize])
    }

    /// Classic checkerboard pattern (good for showing UV correctness).
    pub fn checker(size: u32, cells: u32, a: Color, b: Color) -> Self {
        let ca = a.clamp().to_rgba_bytes();
        let cb = b.clamp().to_rgba_bytes();
        let mut data = vec![[0u8; 4]; (size * size) as usize];
        let cell = (size / cells.max(1)).max(1);
        for y in 0..size {
            for x in 0..size {
                let on = ((x / cell) + (y / cell)).is_multiple_of(2);
                data[(y * size + x) as usize] = if on { ca } else { cb };
            }
        }
        Self::new(size, size, data)
    }

    /// Vertical sky gradient (top -> bottom).
    pub fn sky_gradient(width: u32, height: u32, top: Color, bottom: Color) -> Self {
        let mut data = vec![[0u8; 4]; (width * height) as usize];
        for y in 0..height {
            let t = y as f32 / (height as f32).max(1.0);
            let c = top.lerp(bottom, t).to_rgba_bytes();
            for x in 0..width {
                data[(y * width + x) as usize] = c;
            }
        }
        Self::new(width, height, data)
    }

    /// Load a PNG or JPEG texture. Enable `image-formats` for additional formats.
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let img = image::open(path).map_err(|e| e.to_string())?;
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        let data = rgba
            .into_raw()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| [c[0], c[1], c[2], c[3]])
            .collect();
        Ok(Self::new(w, h, data))
    }

    #[inline]
    fn texel(&self, x: i32, y: i32) -> [f32; 4] {
        // Repeat wrap on both axes.
        let mut x = x % self.width as i32;
        if x < 0 {
            x += self.width as i32;
        }
        let mut y = y % self.height as i32;
        if y < 0 {
            y += self.height as i32;
        }
        let p = self.data[(y as u32 * self.width + x as u32) as usize];
        [
            p[0] as f32 / 255.0,
            p[1] as f32 / 255.0,
            p[2] as f32 / 255.0,
            p[3] as f32 / 255.0,
        ]
    }

    /// Sample with `(u, v)` in `[0, 1]`, repeat-wrapped.
    pub fn sample(&self, u: f32, v: f32, filter: FilterMode) -> Color {
        // Map v so that v=0 is the bottom row (image row 0 is top), i.e. flip V
        // to match the common OpenGL texture convention.
        let u = u - u.floor();
        let v = v - v.floor();
        let fx = u * self.width as f32 - 0.5;
        let fy = (1.0 - v) * self.height as f32 - 0.5;

        match filter {
            FilterMode::Nearest => {
                let x = fx.round() as i32;
                let y = fy.round() as i32;
                let c = self.texel(x, y);
                Color::new(c[0], c[1], c[2], c[3])
            }
            FilterMode::Bilinear => {
                let x0 = fx.floor() as i32;
                let y0 = fy.floor() as i32;
                let tx = fx - x0 as f32;
                let ty = fy - y0 as f32;
                // After wrapping UVs, most coordinates are already in range.
                // Wrap each axis once, rather than applying integer remainder
                // separately for all four texels. The fallback preserves repeat
                // behavior at boundaries and unusual finite coordinates.
                #[inline]
                fn wrap(x: i32, n: i32) -> i32 {
                    if x >= 0 && x < n {
                        x
                    } else if x == -1 && n > 0 {
                        n - 1
                    } else {
                        x.rem_euclid(n)
                    }
                }
                let w = self.width as i32;
                let h = self.height as i32;
                let x = wrap(x0, w);
                let y = wrap(y0, h);
                let x1 = if x + 1 == w { 0 } else { x + 1 };
                let y1 = if y + 1 == h { 0 } else { y + 1 };
                let pixel = |x: i32, y: i32| {
                    let p = self.data[(y as u32 * self.width + x as u32) as usize];
                    [
                        p[0] as f32 / 255.0,
                        p[1] as f32 / 255.0,
                        p[2] as f32 / 255.0,
                        p[3] as f32 / 255.0,
                    ]
                };
                let c00 = pixel(x, y);
                let c10 = pixel(x1, y);
                let c01 = pixel(x, y1);
                let c11 = pixel(x1, y1);
                let mut acc = [0.0f32; 4];
                for i in 0..4 {
                    let top = c00[i] * (1.0 - tx) + c10[i] * tx;
                    let bot = c01[i] * (1.0 - tx) + c11[i] * tx;
                    acc[i] = top * (1.0 - ty) + bot * ty;
                }
                Color::new(acc[0], acc[1], acc[2], acc[3])
            }
        }
    }

    /// Sample with an explicit wrap mode (roadmap M3-49).
    pub fn sample_wrap(&self, u: f32, v: f32, filter: FilterMode, wrap: WrapMode) -> Color {
        let wu = wrap_one(u, wrap);
        let wv = wrap_one(v, wrap);
        if matches!(wrap, WrapMode::Border) && (wu < 0.0 || wu > 1.0 || wv < 0.0 || wv > 1.0) {
            return Color::new(0.0, 0.0, 0.0, 0.0);
        }
        self.sample(wu, wv, filter)
    }

    /// Lazily cached lower levels shared by unmodified texture clones.
    /// A `pixels_mut` call invalidates this texture's chain. The cache is
    /// thread-safe and its memory is released with the last owning texture.
    pub fn cached_mipmaps(&self) -> &[Texture] {
        self.mip_cache.get_or_init(|| self.generate_mipmaps())
    }

    /// Sample precomputed levels at a finite lod. Nearest selects the closest
    /// level; bilinear blends adjacent levels, matching the GPU sampler modes.
    /// Muestreo bilineal de un nivel de mip. `pub` porque el
    /// rasterizador del crate facade lo usa a través de la frontera
    /// (antes `pub(crate)` en el monolito).
    pub fn sample_mip(
        &self,
        levels: &[Texture],
        u: f32,
        v: f32,
        filter: FilterMode,
        lod: f32,
    ) -> Color {
        let lod = if lod.is_finite() {
            lod.clamp(0.0, levels.len() as f32)
        } else {
            0.0
        };
        let get = |level: usize| if level == 0 { self } else { &levels[level - 1] };
        match filter {
            FilterMode::Nearest => get((lod + 0.5).floor() as usize).sample(u, v, filter),
            FilterMode::Bilinear => {
                // Magnification clamps LOD to zero: the trilinear weight of the
                // second level is zero. With finite coordinates all texels are
                // finite, so sampling that level cannot affect the result.
                if lod == 0.0 && u.is_finite() && v.is_finite() {
                    return self.sample(u, v, filter);
                }
                let a = lod.floor() as usize;
                let b = (a + 1).min(levels.len());
                get(a)
                    .sample(u, v, filter)
                    .lerp(get(b).sample(u, v, filter), lod - a as f32)
            }
        }
    }

    /// Generate all lower levels down to 1×1 using area-weighted box filtering.
    /// Non-power-of-two edges contribute proportionally; channels (including
    /// alpha) are averaged independently as linear bytes, not premultiplied.
    /// Returns levels excluding the base; a zero-sized image yields no levels.
    pub fn generate_mipmaps(&self) -> Vec<Texture> {
        let mut levels: Vec<Texture> = Vec::new();
        if self.width == 0 || self.height == 0 {
            return levels;
        }
        loop {
            let prev = levels.last().unwrap_or(self);
            let (pw, ph) = (prev.width as u64, prev.height as u64);
            if pw == 1 && ph == 1 {
                break;
            }
            let (nw, nh) = ((pw / 2).max(1), (ph / 2).max(1));
            let mut data = vec![[0u8; 4]; (nw * nh) as usize];
            if (pw == 1 || pw % 2 == 0) && (ph == 1 || ph % 2 == 0) {
                // Exact 2x2 box average, duplicating an axis that is already 1.
                for y in 0..nh {
                    for x in 0..nw {
                        let sx = (2 * x).min(pw - 1);
                        let sy = (2 * y).min(ph - 1);
                        let sx1 = (sx + 1).min(pw - 1);
                        let sy1 = (sy + 1).min(ph - 1);
                        let pixels = [
                            prev.data[(sy * pw + sx) as usize],
                            prev.data[(sy * pw + sx1) as usize],
                            prev.data[(sy1 * pw + sx) as usize],
                            prev.data[(sy1 * pw + sx1) as usize],
                        ];
                        let mut pixel = [0; 4];
                        for c in 0..4 {
                            let sum = pixels.iter().map(|p| u32::from(p[c])).sum::<u32>();
                            pixel[c] = ((sum + 2) / 4) as u8;
                        }
                        data[(y * nw + x) as usize] = pixel;
                    }
                }
            } else {
                // Coordinates are integral in a scaled grid: each output column
                // covers pw units, each source column nw units (likewise for Y).
                for y in 0..nh {
                    let (top, bottom) = (y * ph, (y + 1) * ph);
                    for x in 0..nw {
                        let (left, right) = (x * pw, (x + 1) * pw);
                        let mut sums = [0u128; 4];
                        for sy in (top / nh)..((bottom + nh - 1) / nh) {
                            let wy = bottom.min((sy + 1) * nh) - top.max(sy * nh);
                            for sx in (left / nw)..((right + nw - 1) / nw) {
                                let wx = right.min((sx + 1) * nw) - left.max(sx * nw);
                                let weight = (wx as u128) * (wy as u128);
                                let pixel = prev.data[(sy * pw + sx) as usize];
                                for c in 0..4 {
                                    sums[c] += (pixel[c] as u128) * weight;
                                }
                            }
                        }
                        let area = (pw as u128) * (ph as u128);
                        let mut pixel = [0; 4];
                        for c in 0..4 {
                            pixel[c] = ((sums[c] + area / 2) / area) as u8;
                        }
                        data[(y * nw + x) as usize] = pixel;
                    }
                }
            }
            levels.push(Texture::new(nw as u32, nh as u32, data));
        }
        levels
    }
}

/// Texture coordinate wrap mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WrapMode {
    Repeat,
    Clamp,
    Mirror,
    Border,
}

fn wrap_one(c: f32, wrap: WrapMode) -> f32 {
    match wrap {
        WrapMode::Repeat => c - c.floor(),
        WrapMode::Clamp => c.clamp(0.0, 1.0),
        WrapMode::Mirror => {
            let m = ((c % 2.0) + 2.0) % 2.0;
            if m > 1.0 {
                2.0 - m
            } else {
                m
            }
        }
        WrapMode::Border => c,
    }
}

/// Animated UV transform: offset, rotation (radians about 0.5,0.5), scale
/// (roadmap M3-50).
#[derive(Clone, Copy, Debug)]
pub struct UvTransform {
    pub offset: Vec2,
    pub rotation: f32,
    pub scale: Vec2,
}

impl Default for UvTransform {
    fn default() -> Self {
        Self {
            offset: Vec2::ZERO,
            rotation: 0.0,
            scale: Vec2::ONE,
        }
    }
}

impl UvTransform {
    pub fn identity() -> Self {
        Self::default()
    }

    /// Apply the transform to a UV coordinate.
    pub fn apply(&self, u: f32, v: f32) -> (f32, f32) {
        let x = (u - 0.5) * self.scale.x;
        let y = (v - 0.5) * self.scale.y;
        let (s, c) = self.rotation.sin_cos();
        let xr = x * c - y * s;
        let yr = x * s + y * c;
        (xr + 0.5 + self.offset.x, yr + 0.5 + self.offset.y)
    }
}

#[cfg(test)]
mod mip_selection_tests {
    use super::*;

    #[test]
    fn mip_bilinear_zero_lod_matches_previous_two_samples_bitwise() {
        let mut seed = 0x1234_5678u32;
        let mut rnd = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed
        };
        for (w, h) in [(1, 1), (1, 8), (7, 1), (2, 2), (3, 5), (16, 8), (31, 17)] {
            let data = (0..w * h)
                .map(|_| {
                    let r = rnd();
                    [r as u8, (r >> 8) as u8, (r >> 16) as u8, (r >> 24) as u8]
                })
                .collect();
            let tex = Texture::new(w, h, data);
            let levels = tex.generate_mipmaps();
            let next = levels.first().unwrap_or(&tex);
            for i in 0..5000 {
                let u = (rnd() as i32 as f32) / 1_234_567.0;
                let v = (rnd() as i32 as f32) / 987_654.0;
                let lod = match i % 4 {
                    0 => -5.0,
                    1 => -0.0,
                    2 => 0.0,
                    _ => f32::NAN,
                };
                let a = tex.sample(u, v, FilterMode::Bilinear);
                let b = next.sample(u, v, FilterMode::Bilinear);
                let reference = a.lerp(b, 0.0);
                let actual = tex.sample_mip(&levels, u, v, FilterMode::Bilinear, lod);
                let bits = |c: Color| [c.r.to_bits(), c.g.to_bits(), c.b.to_bits(), c.a.to_bits()];
                assert_eq!(
                    bits(reference),
                    bits(actual),
                    "{w}x{h} u={u} v={v} lod={lod}"
                );
            }
        }
    }
    #[test]
    fn selects_and_blends_levels_and_clamps_lod() {
        let t = Texture::solid(Color::BLACK, 4, 4);
        let levels = vec![
            Texture::solid(Color::WHITE, 2, 2),
            Texture::solid(Color::RED, 1, 1),
        ];
        let at = |mode, lod| t.sample_mip(&levels, 0.37, 0.39, mode, lod);
        assert_eq!(
            at(FilterMode::Nearest, -2.0).to_rgba_bytes(),
            [0, 0, 0, 255]
        );
        assert_eq!(
            at(FilterMode::Nearest, 0.6).to_rgba_bytes(),
            [255, 255, 255, 255]
        );
        assert_eq!(
            at(FilterMode::Nearest, 20.0).to_rgba_bytes(),
            [255, 0, 0, 255]
        );
        assert_eq!(
            at(FilterMode::Bilinear, 0.5).to_rgba_bytes(),
            [128, 128, 128, 255]
        );
        assert_eq!(
            at(FilterMode::Bilinear, f32::NAN).to_rgba_bytes(),
            [0, 0, 0, 255]
        );
    }
}
