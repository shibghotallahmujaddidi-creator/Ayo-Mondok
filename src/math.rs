//! Vektor, matriks, dan angka acak. Tanpa pustaka luar.
use std::ops::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct V3 { pub x: f32, pub y: f32, pub z: f32 }
pub const fn v(x: f32, y: f32, z: f32) -> V3 { V3 { x, y, z } }
impl Add for V3 { type Output = V3; fn add(self, o: V3) -> V3 { v(self.x + o.x, self.y + o.y, self.z + o.z) } }
impl Sub for V3 { type Output = V3; fn sub(self, o: V3) -> V3 { v(self.x - o.x, self.y - o.y, self.z - o.z) } }
impl Mul<f32> for V3 { type Output = V3; fn mul(self, k: f32) -> V3 { v(self.x * k, self.y * k, self.z * k) } }
impl V3 {
    pub fn dot(self, o: V3) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z }
    pub fn cross(self, o: V3) -> V3 { v(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x) }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn norm(self) -> V3 { let l = self.len(); if l < 1e-6 { v(0., 1., 0.) } else { self * (1. / l) } }
    pub fn lerp(self, o: V3, t: f32) -> V3 { self + (o - self) * t }
    pub fn flat(self) -> V3 { v(self.x, 0., self.z) }
}
pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn smooth(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0., 1.); t * t * (3. - 2. * t) }
/// Arah hadap: yaw 0 = ke kiblat (-z), PI/2 = +x
pub fn dir(yaw: f32) -> V3 { v(yaw.sin(), 0., -yaw.cos()) }
pub fn yaw_to(a: V3, b: V3) -> f32 { (b.x - a.x).atan2(-(b.z - a.z)) }
pub fn ang(a: f32) -> f32 { let mut a = a % 6.2831853; if a > 3.1415927 { a -= 6.2831853 } if a < -3.1415927 { a += 6.2831853 } a }

pub type M4 = [f32; 16];
pub fn mul(a: &M4, b: &M4) -> M4 {
    let mut r = [0.; 16];
    for c in 0..4 { for i in 0..4 { for k in 0..4 { r[c * 4 + i] += a[k * 4 + i] * b[c * 4 + k]; } } }
    r
}
pub fn persp(tan_half: f32, asp: f32, n: f32, f: f32) -> M4 {
    let mut m = [0.; 16];
    m[0] = 1. / (tan_half * asp); m[5] = 1. / tan_half; m[10] = (f + n) / (n - f); m[11] = -1.; m[14] = 2. * f * n / (n - f);
    m
}
pub fn ortho(h: f32, n: f32, f: f32) -> M4 {
    let mut m = [0.; 16];
    m[0] = 1. / h; m[5] = 1. / h; m[10] = -2. / (f - n); m[14] = -(f + n) / (f - n); m[15] = 1.;
    m
}
pub fn view(e: V3, r: V3, u: V3, f: V3) -> M4 {
    [r.x, u.x, -f.x, 0., r.y, u.y, -f.y, 0., r.z, u.z, -f.z, 0., -r.dot(e), -u.dot(e), f.dot(e), 1.]
}

pub struct Rng(pub u32);
impl Rng {
    pub fn next(&mut self) -> f32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5; (self.0 >> 8) as f32 / 16777216. }
    pub fn range(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.next() }
    pub fn pick(&mut self, n: usize) -> usize { ((self.next() * n as f32) as usize).min(n - 1) }
}
