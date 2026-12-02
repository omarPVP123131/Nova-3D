//! Procedural noise + hashing RNG (roadmap M1-22). Deterministic value noise,
//! fractal Brownian motion, and a hash-based random — for textures, terrain
//! and gameplay RNG.

/// Hash-based pseudo-random in `[0, 1)` from a seed.
pub fn rand_f32(seed: u32) -> f32 {
    hash_i(seed as i32, 0, seed)
}

fn hash_i(ix: i32, iy: i32, seed: u32) -> f32 {
    let mut h = seed
        .wrapping_add((ix as u32).wrapping_mul(374761393))
        .wrapping_add((iy as u32).wrapping_mul(668265263));
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    let hh = h ^ (h >> 16);
    (hh as f32) / (u32::MAX as f32)
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// 2D value noise in `[0, 1]`.
pub fn value_noise(x: f32, y: f32, seed: u32) -> f32 {
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - x.floor();
    let fy = y - y.floor();
    let v00 = hash_i(ix, iy, seed);
    let v10 = hash_i(ix + 1, iy, seed);
    let v01 = hash_i(ix, iy + 1, seed);
    let v11 = hash_i(ix + 1, iy + 1, seed);
    let sx = smooth(fx);
    let sy = smooth(fy);
    let a = v00 * (1.0 - sx) + v10 * sx;
    let b = v01 * (1.0 - sx) + v11 * sx;
    a * (1.0 - sy) + b * sy
}

/// Fractal Brownian motion (sum of octaves of value noise) in roughly `[0, 1]`.
pub fn fbm(x: f32, y: f32, octaves: u32, seed: u32) -> f32 {
    let mut total = 0.0;
    let mut amp = 0.5;
    let mut freq = 1.0;
    let mut max = 0.0;
    for _ in 0..octaves {
        total += value_noise(x * freq, y * freq, seed) * amp;
        max += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    total / max.max(1e-9)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_is_in_range_and_deterministic() {
        for &(x, y) in &[(0.0, 0.0), (1.5, -2.3), (100.0, 7.0)] {
            let n = value_noise(x, y, 42);
            assert!((0.0..=1.0).contains(&n));
            assert_eq!(value_noise(x, y, 42), n);
        }
    }

    #[test]
    fn fbm_in_range() {
        let v = fbm(3.1, 4.7, 4, 99);
        assert!((0.0..=1.0).contains(&v));
    }
}
