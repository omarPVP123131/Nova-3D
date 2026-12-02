//! Row-major 4×4 matrix. Index layout: `m[row * 4 + col]`.
//!
//! Vectors are treated as columns, so a point is transformed as `M * p`.

use super::vec::Vec3;
use super::vec::Vec4;
use std::ops::Mul;

#[derive(Clone, Copy, Debug)]
pub struct Mat4 {
    pub m: [f32; 16],
}

impl Default for Mat4 {
    fn default() -> Self {
        Self::identity()
    }
}

impl PartialEq for Mat4 {
    fn eq(&self, o: &Self) -> bool {
        self.m
            .iter()
            .zip(o.m.iter())
            .all(|(a, b)| (*a - *b).abs() < 1e-5)
    }
}

impl Mat4 {
    pub const fn identity() -> Self {
        Self {
            m: [
                1.0, 0.0, 0.0, 0.0, //
                0.0, 1.0, 0.0, 0.0, //
                0.0, 0.0, 1.0, 0.0, //
                0.0, 0.0, 0.0, 1.0,
            ],
        }
    }

    pub fn translation(t: Vec3) -> Self {
        let mut m = Self::identity();
        m.m[3] = t.x;
        m.m[7] = t.y;
        m.m[11] = t.z;
        m
    }

    pub fn scaling(s: f32) -> Self {
        Self::scaling_vec(Vec3::new(s, s, s))
    }

    pub fn scaling_vec(s: Vec3) -> Self {
        let mut m = Self::identity();
        m.m[0] = s.x;
        m.m[5] = s.y;
        m.m[10] = s.z;
        m
    }

    pub fn rotation_x(rad: f32) -> Self {
        let (s, c) = rad.sin_cos();
        Self {
            m: [
                1.0, 0.0, 0.0, 0.0, //
                0.0, c, -s, 0.0, //
                0.0, s, c, 0.0, //
                0.0, 0.0, 0.0, 1.0,
            ],
        }
    }

    pub fn rotation_y(rad: f32) -> Self {
        let (s, c) = rad.sin_cos();
        Self {
            m: [
                c, 0.0, s, 0.0, //
                0.0, 1.0, 0.0, 0.0, //
                -s, 0.0, c, 0.0, //
                0.0, 0.0, 0.0, 1.0,
            ],
        }
    }

    pub fn rotation_z(rad: f32) -> Self {
        let (s, c) = rad.sin_cos();
        Self {
            m: [
                c, -s, 0.0, 0.0, //
                s, c, 0.0, 0.0, //
                0.0, 0.0, 1.0, 0.0, //
                0.0, 0.0, 0.0, 1.0,
            ],
        }
    }

    /// Build a right-handed view matrix (camera at `eye`, looking at `target`).
    pub fn look_at(eye: Vec3, target: Vec3, up: Vec3) -> Self {
        let f = (target - eye).normalize(); // forward
        let s = f.cross(up).normalize(); // right
        let u = s.cross(f); // true up

        Self {
            m: [
                s.x,
                s.y,
                s.z,
                -s.dot(eye), //
                u.x,
                u.y,
                u.z,
                -u.dot(eye), //
                -f.x,
                -f.y,
                -f.z,
                f.dot(eye), //
                0.0,
                0.0,
                0.0,
                1.0,
            ],
        }
    }

    /// Right-handed perspective projection. NDC z maps to `[-1, 1]`
    /// (near plane -> -1, far plane -> +1). `fovy` is in radians.
    pub fn perspective(fovy: f32, aspect: f32, near: f32, far: f32) -> Self {
        let f = 1.0 / (fovy * 0.5).tan();
        let nf = 1.0 / (near - far);
        Self {
            m: [
                f / aspect,
                0.0,
                0.0,
                0.0, //
                0.0,
                f,
                0.0,
                0.0, //
                0.0,
                0.0,
                (far + near) * nf,
                (2.0 * far * near) * nf, //
                0.0,
                0.0,
                -1.0,
                0.0,
            ],
        }
    }

    /// Orthographic projection. NDC z maps to `[-1, 1]`.
    pub fn orthographic(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> Self {
        let rl = 1.0 / (right - left);
        let tb = 1.0 / (top - bottom);
        let fn_ = 1.0 / (far - near);
        Self {
            m: [
                2.0 * rl,
                0.0,
                0.0,
                -(right + left) * rl,
                0.0,
                2.0 * tb,
                0.0,
                -(top + bottom) * tb,
                0.0,
                0.0,
                -2.0 * fn_,
                -(far + near) * fn_,
                0.0,
                0.0,
                0.0,
                1.0,
            ],
        }
    }

    /// `self * other` (i.e. apply `other` first, then `self`).
    pub fn mul_mat(&self, other: &Mat4) -> Mat4 {
        let mut r = [0.0f32; 16];
        for row in 0..4 {
            for col in 0..4 {
                let mut sum = 0.0;
                for k in 0..4 {
                    sum += self.m[row * 4 + k] * other.m[k * 4 + col];
                }
                r[row * 4 + col] = sum;
            }
        }
        Mat4 { m: r }
    }

    pub fn transpose(&self) -> Mat4 {
        let mut r = [0.0f32; 16];
        for row in 0..4 {
            for col in 0..4 {
                r[row * 4 + col] = self.m[col * 4 + row];
            }
        }
        Mat4 { m: r }
    }

    /// General 4×4 inverse via Gauss-Jordan elimination (done in f64 for
    /// stability). Returns `None` for singular matrices.
    #[allow(clippy::needless_range_loop)]
    pub fn invert(&self) -> Option<Mat4> {
        // Augmented matrix [M | I] in f64.
        let mut a = [[0.0f64; 8]; 4];
        for i in 0..4 {
            for j in 0..4 {
                a[i][j] = self.m[i * 4 + j] as f64;
            }
            a[i][i + 4] = 1.0;
        }

        for col in 0..4 {
            // Partial pivot.
            let mut piv = col;
            for r in (col + 1)..4 {
                if a[r][col].abs() > a[piv][col].abs() {
                    piv = r;
                }
            }
            if a[piv][col].abs() < 1e-14 {
                return None;
            }
            if piv != col {
                a.swap(col, piv);
            }
            let p = a[col][col];
            for j in 0..8 {
                a[col][j] /= p;
            }
            for r in 0..4 {
                if r != col {
                    let f = a[r][col];
                    if f != 0.0 {
                        for j in 0..8 {
                            a[r][j] -= f * a[col][j];
                        }
                    }
                }
            }
        }

        let mut out = [0.0f32; 16];
        for i in 0..4 {
            for j in 0..4 {
                out[i * 4 + j] = a[i][j + 4] as f32;
            }
        }
        Some(Mat4 { m: out })
    }

    /// Transpose of the inverse — the correct matrix for transforming normals.
    /// Falls back to identity for degenerate transforms.
    pub fn normal_matrix(&self) -> Mat4 {
        self.invert()
            .map(|i| i.transpose())
            .unwrap_or_else(Mat4::identity)
    }

    /// Transform a full 4-vector.
    pub fn transform_vec4(&self, v: Vec4) -> Vec4 {
        Vec4::new(
            self.m[0] * v.x + self.m[1] * v.y + self.m[2] * v.z + self.m[3] * v.w,
            self.m[4] * v.x + self.m[5] * v.y + self.m[6] * v.z + self.m[7] * v.w,
            self.m[8] * v.x + self.m[9] * v.y + self.m[10] * v.z + self.m[11] * v.w,
            self.m[12] * v.x + self.m[13] * v.y + self.m[14] * v.z + self.m[15] * v.w,
        )
    }

    /// Transform a point (w = 1) and apply perspective divide.
    pub fn transform_point(&self, p: Vec3) -> Vec3 {
        let r = self.transform_vec4(Vec4::from_vec3(p, 1.0));
        if r.w.abs() > 1e-9 && (r.w - 1.0).abs() > 1e-9 {
            Vec3::new(r.x / r.w, r.y / r.w, r.z / r.w)
        } else {
            r.xyz()
        }
    }

    /// Transform a direction (w = 0). Affected by scaling, not by translation.
    pub fn transform_dir(&self, d: Vec3) -> Vec3 {
        self.transform_vec4(Vec4::from_vec3(d, 0.0)).xyz()
    }
}

impl Mul<Mat4> for Mat4 {
    type Output = Mat4;
    fn mul(self, other: Mat4) -> Mat4 {
        self.mul_mat(&other)
    }
}

impl Mul<&Mat4> for &Mat4 {
    type Output = Mat4;
    fn mul(self, other: &Mat4) -> Mat4 {
        self.mul_mat(other)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverse_roundtrip() {
        let m = Mat4::translation(Vec3::new(1.0, 2.0, 3.0))
            .mul_mat(&Mat4::rotation_y(0.7))
            .mul_mat(&Mat4::scaling_vec(Vec3::new(2.0, 0.5, 1.0)));
        let inv = m.invert().unwrap();
        let id = m.mul_mat(&inv);
        assert!(id == Mat4::identity());
    }

    #[test]
    fn point_transform() {
        let m = Mat4::translation(Vec3::new(10.0, 0.0, 0.0));
        let p = m.transform_point(Vec3::new(1.0, 2.0, 3.0));
        assert!((p.x - 11.0).abs() < 1e-5);
        assert!((p.y - 2.0).abs() < 1e-5);
    }
}
