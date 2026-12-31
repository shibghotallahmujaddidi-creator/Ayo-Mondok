//! Pembuat bentuk 3D: kotak, tabung, kubah, atap, lengkung, papan tulisan, daun.
use crate::math::*;

pub type C = [u8; 3];
/// Nomor bahan. Teksturnya dihitung di shader (web/index.html).
pub mod mat {
    pub const PLAIN: u8 = 0; pub const GRASS: u8 = 1; pub const PAVING: u8 = 2; pub const WALL: u8 = 3;
    pub const ROOF: u8 = 4; pub const WOOD: u8 = 5; pub const TILE: u8 = 6; pub const LEAF: u8 = 7;
    pub const WATER: u8 = 8; pub const LAMP: u8 = 9; pub const GLASS: u8 = 10; pub const CLOTH: u8 = 11;
    pub const SKIN: u8 = 12; pub const METAL: u8 = 13; pub const COURT: u8 = 14; pub const ASPHALT: u8 = 15;
    pub const SIGN: u8 = 16; pub const CARPET: u8 = 17; pub const DOME: u8 = 18; pub const BALL: u8 = 19;
    pub const NET: u8 = 20; pub const GLOW: u8 = 21; pub const BARK: u8 = 22;
    pub const DOME2: u8 = 24; pub const GRANITE: u8 = 25; pub const LETTER: u8 = 26;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vtx { pub p: [f32; 3], pub n: [i8; 4], pub c: [u8; 4], pub uv: [f32; 2] }

#[derive(Default)]
pub struct Mesh { pub v: Vec<Vtx>, pub i: Vec<u32> }

impl Mesh {
    pub fn vert(&mut self, p: V3, n: V3, c: C, m: u8, uv: [f32; 2]) -> u32 {
        self.v.push(Vtx { p: [p.x, p.y, p.z], n: [(n.x * 127.) as i8, (n.y * 127.) as i8, (n.z * 127.) as i8, 0], c: [c[0], c[1], c[2], m], uv });
        self.v.len() as u32 - 1
    }
    /// a,b,c,d berlawanan arah jarum jam dilihat dari luar
    pub fn quad(&mut self, a: V3, b: V3, c: V3, d: V3, col: C, m: u8) {
        let n = (b - a).cross(c - a).norm();
        self.quad_uv(a, b, c, d, n, col, m, [0., 0., 1., 1.]);
    }
    pub fn quad_uv(&mut self, a: V3, b: V3, c: V3, d: V3, n: V3, col: C, m: u8, u: [f32; 4]) {
        let i = self.vert(a, n, col, m, [u[0], u[3]]);
        self.vert(b, n, col, m, [u[2], u[3]]); self.vert(c, n, col, m, [u[2], u[1]]); self.vert(d, n, col, m, [u[0], u[1]]);
        self.i.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }
    pub fn bx(&mut self, a: V3, b: V3, col: C, m: u8) {
        let (l, h) = (v(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z)), v(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z)));
        let p = |x: u8, y: u8, z: u8| v(if x == 0 { l.x } else { h.x }, if y == 0 { l.y } else { h.y }, if z == 0 { l.z } else { h.z });
        self.quad(p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1), col, m);
        self.quad(p(1, 0, 0), p(0, 0, 0), p(0, 1, 0), p(1, 1, 0), col, m);
        self.quad(p(1, 0, 1), p(1, 0, 0), p(1, 1, 0), p(1, 1, 1), col, m);
        self.quad(p(0, 0, 0), p(0, 0, 1), p(0, 1, 1), p(0, 1, 0), col, m);
        self.quad(p(0, 1, 1), p(1, 1, 1), p(1, 1, 0), p(0, 1, 0), col, m);
        self.quad(p(0, 0, 0), p(1, 0, 0), p(1, 0, 1), p(0, 0, 1), col, m);
    }
    /// Kotak dari titik tengah alas
    pub fn cbx(&mut self, c: V3, w: f32, h: f32, d: f32, col: C, m: u8) { self.bx(c - v(w / 2., 0., d / 2.), c + v(w / 2., h, d / 2.), col, m) }
    /// Benda putar dari profil (jari-jari, tinggi)
    pub fn lathe(&mut self, c: V3, prof: &[(f32, f32)], seg: usize, col: C, m: u8) {
        let base = self.v.len() as u32;
        for (k, &(r, y)) in prof.iter().enumerate() {
            let (a, b) = (prof[k.saturating_sub(1)], prof[(k + 1).min(prof.len() - 1)]);
            let (dr, dy) = (b.0 - a.0, b.1 - a.1);
            for s in 0..=seg {
                let t = s as f32 / seg as f32 * 6.2831853;
                let n = v(t.cos() * dy, -dr, t.sin() * dy).norm();
                self.vert(c + v(t.cos() * r, y, t.sin() * r), n, col, m, [s as f32 / seg as f32, y]);
            }
        }
        let w = seg as u32 + 1;
        for k in 0..prof.len() as u32 - 1 { for s in 0..seg as u32 {
            let a = base + k * w + s;
            self.i.extend([a, a + w, a + w + 1, a, a + w + 1, a + 1]);
        } }
    }
    pub fn cyl(&mut self, c: V3, r: f32, h: f32, seg: usize, col: C, m: u8) {
        self.lathe(c, &[(r, 0.), (r, h)], seg, col, m);
        self.lathe(c, &[(r, h), (0.001, h)], seg, col, m);
    }
    /// Batang miring dari a ke b
    pub fn rod(&mut self, a: V3, b: V3, ra: f32, rb: f32, seg: usize, col: C, m: u8) {
        let d = (b - a).norm();
        let s = if d.y.abs() > 0.9 { v(1., 0., 0.) } else { v(0., 1., 0.) }.cross(d).norm();
        let t = d.cross(s);
        let base = self.v.len() as u32;
        for (p, r) in [(a, ra), (b, rb)] { for k in 0..=seg {
            let q = k as f32 / seg as f32 * 6.2831853;
            let n = s * q.cos() + t * q.sin();
            self.vert(p + n * r, n, col, m, [q, 0.]);
        } }
        let w = seg as u32 + 1;
        for k in 0..seg as u32 { let i = base + k; self.i.extend([i, i + 1, i + w + 1, i, i + w + 1, i + w]); }
    }
    pub fn hip_roof(&mut self, x0: f32, z0: f32, x1: f32, z1: f32, y: f32, h: f32, over: f32, col: C) {
        let (x0, z0, x1, z1) = (x0 - over, z0 - over, x1 + over, z1 + over);
        let (w, d) = (x1 - x0, z1 - z0);
        let (r0, r1) = if w > d { (v(x0 + d / 2., y + h, (z0 + z1) / 2.), v(x1 - d / 2., y + h, (z0 + z1) / 2.)) }
            else { (v((x0 + x1) / 2., y + h, z0 + w / 2.), v((x0 + x1) / 2., y + h, z1 - w / 2.)) };
        let (a, b, c, e) = (v(x0, y, z1), v(x1, y, z1), v(x1, y, z0), v(x0, y, z0));
        let m = mat::ROOF;
        if w > d { self.quad(a, b, r1, r0, col, m); self.quad(c, e, r0, r1, col, m); self.quad(b, c, r1, r1 + v(0., 0.001, 0.), col, m); self.quad(e, a, r0, r0 + v(0., 0.001, 0.), col, m); }
        else { self.quad(b, c, r0, r1, col, m); self.quad(e, a, r1, r0, col, m); self.quad(a, b, r1, r1 + v(0., 0.001, 0.), col, m); self.quad(c, e, r0, r0 + v(0., 0.001, 0.), col, m); }
        for (p, q) in [(a, r0), (e, r0), (b, r1), (c, r1)] {
            let q = if w > d { q } else if p.z > (z0 + z1) / 2. { r1 } else { r0 };
            self.rod(p, q, 0.12, 0.12, 5, [120, 58, 40], mat::PLAIN);
        }
        self.rod(r0, r1, 0.14, 0.14, 5, [120, 58, 40], mat::PLAIN);
        self.bx(v(x0, y - 0.18, z0), v(x1, y, z1), [236, 232, 220], mat::PLAIN);
    }
    /// Dinding berlubang lengkung (gaya masjid). along_x: memanjang sumbu x
    pub fn arch(&mut self, along_x: bool, a: f32, b: f32, fix: f32, y0: f32, spring: f32, rise: f32, y1: f32, half: f32, th: f32, col: C) {
        self.arch_g(along_x, a, b, fix, y0, spring, rise, y1, half, th, col, mat::WALL, false, Some([28, 110, 74]))
    }
    pub fn arch_g(&mut self, along_x: bool, a: f32, b: f32, fix: f32, y0: f32, spring: f32, rise: f32, y1: f32, half: f32, th: f32, col: C, m: u8, round: bool, trim: Option<C>) {
        let p = |s: f32, y: f32, o: f32| if along_x { v(s, y, fix + o) } else { v(fix + o, y, s) };
        let c = (a + b) / 2.;
        self.bx(p(a, y0, -th / 2.), p(c - half, y1, th / 2.), col, m);
        self.bx(p(c + half, y0, -th / 2.), p(b, y1, th / 2.), col, m);
        let f = |t: f32| if round { spring + half * (1. - t * t).max(0.).sqrt() } else { spring + rise * (1. - t.abs().powf(1.7)).max(0.).powf(0.75) };
        let n = 14;
        let flip = !along_x;
        for k in 0..n {
            let w = |k: i32| { let u = k as f32 / n as f32; if round { -(u * 3.1415927).cos() } else { u * 2. - 1. } };
            let (t0, t1) = (w(k), w(k + 1));
            let (s0, s1, h0, h1) = (c + t0 * half, c + t1 * half, f(t0), f(t1));
            let mut q = |a: V3, b: V3, c: V3, d: V3, col: C, m: u8| if flip { self.quad(d, c, b, a, col, m) } else { self.quad(a, b, c, d, col, m) };
            let e = th / 2.;
            q(p(s0, h0, e), p(s1, h1, e), p(s1, y1, e), p(s0, y1, e), col, m);
            q(p(s1, h1, -e), p(s0, h0, -e), p(s0, y1, -e), p(s1, y1, -e), col, m);
            q(p(s0, h0, -e), p(s1, h1, -e), p(s1, h1, e), p(s0, h0, e), col, m);
            // bingkai lengkung hijau
            if let Some(g) = trim { for o in [e + 0.03, -e - 0.03] { let r = 0.07;
                self.rod(p(s0, h0, o), p(s1, h1, o), r, r, 4, g, mat::PLAIN); } }
        }
        self.bx(p(a, y1 - 0.01, -th / 2.), p(b, y1, th / 2.), col, m);
    }
    /// Garis tepi lengkung setengah lingkaran bertiang: (x, y)
    pub fn outline(h: f32, y0: f32, ys: f32) -> Vec<(f32, f32)> {
        let mut o = vec![(-h, y0)];
        for k in 0..=24 { let a = 3.1415927 * (1. - k as f32 / 24.); o.push((a.cos() * h, ys + a.sin() * h)); }
        o.push((h, y0)); o
    }
    /// Bidang di antara dua lengkung, menghadap +z, ditambah sisi dalamnya sampai zb
    pub fn ring(&mut self, cx: f32, y0: f32, ys: f32, ho: f32, hi: f32, zf: f32, zb: f32, col: C, m: u8) {
        let (a, b) = (Self::outline(ho, y0, ys), Self::outline(hi, y0, ys));
        for k in 0..a.len() - 1 {
            let q = |p: (f32, f32), z: f32| v(cx + p.0, p.1, z);
            self.quad(q(b[k], zf), q(b[k + 1], zf), q(a[k + 1], zf), q(a[k], zf), col, m);
            self.quad(q(b[k], zb), q(b[k + 1], zb), q(b[k + 1], zf), q(b[k], zf), col, m);
        }
    }
    /// Atap/lorong lengkung. along_z: memanjang sumbu z, bila tidak memanjang sumbu x
    pub fn vault(&mut self, along_z: bool, c: f32, y0: f32, ys: f32, h: f32, s0: f32, s1: f32, col: C, m: u8) {
        let a = Self::outline(h, y0, ys);
        for k in 0..a.len() - 1 {
            let q = |p: (f32, f32), s: f32| if along_z { v(c + p.0, p.1, s) } else { v(s, p.1, c + p.0) };
            self.quad(q(a[k], s0), q(a[k + 1], s0), q(a[k + 1], s1), q(a[k], s1), col, m);
        }
    }
    /// Bidang terisi berbentuk lengkung (kaca, panel). n: arah hadap sepanjang sumbu
    pub fn panel(&mut self, along_x: bool, c: f32, fix: f32, y0: f32, ys: f32, h: f32, n: f32, col: C, m: u8) {
        let a = Self::outline(h, y0, ys);
        let q = |x: f32, y: f32| if along_x { v(c + x, y, fix) } else { v(fix, y, c + x) };
        let nn = if along_x { v(0., 0., n) } else { v(n, 0., 0.) };
        for k in 0..a.len() - 1 { let (p, r) = (a[k], a[k + 1]); self.quad_uv(q(p.0, y0), q(r.0, y0), q(r.0, r.1), q(p.0, p.1), nn, col, m, [0., 0., 1., 1.]); }
    }
    /// Cakram bertulisan (medali). Sel atlas dipakai penuh
    pub fn disc(&mut self, c: V3, n: V3, r: f32, cell: usize) {
        let x = v(0., 1., 0.).cross(n).norm(); let u = cell_uv(cell);
        let i = self.vert(c, n, [255; 3], mat::SIGN, [(u[0] + u[2]) / 2., (u[1] + u[3]) / 2.]);
        for k in 0..=32 { let (s, q) = (k as f32 / 32. * 6.2831853).sin_cos(); let w = if k % 2 == 0 { 1. } else { 0.95 };
            self.vert(c + x * (q * r * w) + v(0., s * r * w, 0.), n, [255; 3], mat::SIGN, [lerp(u[0], u[2], 0.5 + q * 0.5), lerp(u[1], u[3], 0.5 - s * 0.5)]);
            if k < 32 { self.i.extend([i, i + 1 + k, i + 2 + k]); } }
    }
    /// Papan tulisan. n = arah hadap mendatar, cell = nomor sel atlas (0..31 kecil, 32..39 besar)
    pub fn sign(&mut self, c: V3, n: V3, w: f32, h: f32, cell: usize) {
        let r = v(0., 1., 0.).cross(n).norm() * (w / 2.);
        let u = v(0., h / 2., 0.);
        self.quad_uv(c - r - u, c + r - u, c + r + u, c - r + u, n, [255, 255, 255], mat::SIGN, cell_uv(cell));
    }
    pub fn tree(&mut self, p: V3, h: f32, rad: f32, r: &mut Rng) {
        let bark = [112, 88, 66];
        let top = p + v(r.range(-0.3, 0.3), h * 0.62, r.range(-0.3, 0.3));
        self.rod(p - v(0., 0.1, 0.), p.lerp(top, 0.5), 0.05 * h, 0.035 * h, 8, bark, mat::BARK);
        self.rod(p.lerp(top, 0.5), top, 0.035 * h, 0.022 * h, 7, bark, mat::BARK);
        let tint = r.range(-14., 14.);
        let nb = 6;
        for k in 0..nb {
            let a = k as f32 / nb as f32 * 6.283 + r.next();
            let c = if k == 0 { p + v(0., h * 0.95, 0.) } else { p + v(a.cos() * rad * 0.6, h * r.range(0.62, 0.86), a.sin() * rad * 0.6) };
            self.rod(p.lerp(top, 0.75), c, 0.016 * h, 0.006 * h, 5, bark, mat::BARK);
            let br = rad * r.range(0.5, 0.68);
            for _ in 0..34 {
                let d = v(r.range(-1., 1.), r.range(-0.7, 1.), r.range(-1., 1.)).norm();
                let q = c + v(d.x * br, d.y * br * 0.75, d.z * br) * r.range(0.55, 1.);
                let s = r.range(0.45, 0.8) * (0.55 + rad * 0.17);
                let t = v(r.range(-1., 1.), r.range(-0.5, 0.5), r.range(-1., 1.)).norm();
                let u = t.cross(d + v(0.1, 0.4, 0.2)).norm();
                let sh = 0.72 + 0.28 * (d.y * 0.5 + 0.5) + r.range(-0.07, 0.07);
                let col = [((78. + tint) * sh) as u8, ((122. + tint * 0.5) * sh) as u8, (46. * sh) as u8];
                self.quad_uv(q - t * s - u * s, q + t * s - u * s, q + t * s + u * s, q - t * s + u * s, (d + v(0., 0.35, 0.)).norm(), col, mat::LEAF, cell_uv(38));
            }
        }
    }
    pub fn palm(&mut self, p: V3, h: f32, r: &mut Rng) {
        let bend = v(r.range(-1.2, 1.2), 0., r.range(-1.2, 1.2));
        let f = |t: f32| p + bend * (t * t) + v(0., h * t, 0.);
        for k in 0..7 { let (a, b) = (k as f32 / 7., (k + 1) as f32 / 7.); self.rod(f(a), f(b), lerp(0.2, 0.12, a), lerp(0.2, 0.12, b), 7, [138, 120, 96], mat::BARK); }
        let c = f(1.);
        for k in 0..13 {
            let a = k as f32 / 13. * 6.283 + r.range(-0.15, 0.15);
            let (d, up, l) = (v(a.cos(), 0., a.sin()), r.range(0.1, 0.9), r.range(2.3, 3.));
            let side = v(-a.sin(), 0., a.cos()) * 0.55;
            let g = |t: f32| c + d * (l * t) + v(0., up * t * 1.6 - t * t * 2.2, 0.);
            for s in 0..5 {
                let (t0, t1) = (s as f32 / 5., (s + 1) as f32 / 5.);
                let u = cell_uv(39);
                let (u0, u1) = (lerp(u[0], u[2], t0), lerp(u[0], u[2], t1));
                self.quad_uv(g(t0) - side, g(t1) - side, g(t1) + side, g(t0) + side, v(d.x * 0.3, 0.95, d.z * 0.3), [92, 134, 52], mat::LEAF, [u0, u[1], u1, u[3]]);
            }
        }
        for k in 0..5 { let a = k as f32 * 1.256; self.lathe(c + v(a.cos() * 0.24, -0.42, a.sin() * 0.24), &[(0.01, -0.17), (0.13, -0.08), (0.15, 0.03), (0.01, 0.17)], 7, [128, 142, 58], mat::PLAIN); }
    }
    pub fn bush(&mut self, p: V3, s: f32, col: C, r: &mut Rng) {
        for _ in 0..12 {
            let d = v(r.range(-1., 1.), r.range(0.1, 1.), r.range(-1., 1.)).norm();
            let q = p + v(d.x * s, d.y * s * 0.9, d.z * s) * 0.55;
            let t = v(r.range(-1., 1.), r.range(-0.3, 0.3), r.range(-1., 1.)).norm() * (s * 0.6);
            let u = t.cross(d).norm() * (s * 0.6);
            self.quad_uv(q - t - u, q + t - u, q + t + u, q - t + u, (d + v(0., 0.4, 0.)).norm(), col, mat::LEAF, cell_uv(38));
        }
    }
}

/// Atlas 2048x2048: 32 sel 512x128 di separuh atas, 8 sel 512x512 di separuh bawah
pub fn cell_uv(c: usize) -> [f32; 4] {
    let e = 0.0012;
    if c < 32 { let (x, y) = ((c % 4) as f32 / 4., (c / 4) as f32 / 16.); [x + e, y + e, x + 0.25 - e, y + 0.0625 - e] }
    else { let k = c - 32; let (x, y) = ((k % 4) as f32 / 4., 0.5 + (k / 4) as f32 / 4.); [x + e, y + e, x + 0.25 - e, y + 0.25 - e] }
}

/// Bentuk satuan untuk benda bergerak (orang, bola, kucing, ...)
pub const CUBE: usize = 0; pub const BALLS: usize = 1; pub const TAPER: usize = 2; pub const TORSO: usize = 3; pub const RING: usize = 4; pub const CONE: usize = 5;
pub fn shapes() -> Vec<Mesh> {
    let w: C = [255; 3];
    let o = v(0., 0., 0.);
    let mut out: Vec<Mesh> = (0..6).map(|_| Mesh::default()).collect();
    out[CUBE].bx(v(-1., -1., -1.), v(1., 1., 1.), w, 0);
    let ball: Vec<(f32, f32)> = (0..=10).map(|k| { let a = k as f32 / 10. * 3.1415927; (a.sin().max(0.001), -a.cos()) }).collect();
    out[BALLS].lathe(o, &ball, 14, w, 0);
    out[TAPER].lathe(o, &[(1., 0.), (0.78, 1.)], 10, w, 0);
    out[TAPER].lathe(o, &[(0.78, 1.), (0.001, 1.)], 10, w, 0);
    out[TAPER].lathe(o, &[(0.001, 0.), (1., 0.)], 10, w, 0);
    // badan: pinggang ke bahu
    out[TORSO].lathe(o, &[(0.001, -0.08), (0.62, -0.06), (0.82, 0.02), (0.80, 0.3), (0.90, 0.6), (1., 0.8), (0.88, 0.94), (0.5, 1.03), (0.001, 1.06)], 14, w, 0);
    out[RING].lathe(o, &[(0.86, 0.), (0.86, 0.03), (1., 0.03), (1., 0.), (0.86, 0.)], 32, w, 0);
    out[CONE].lathe(o, &[(1., 1.), (0.001, 0.)], 12, w, 0);
    out[CONE].lathe(o, &[(0.001, 1.), (1., 1.)], 12, w, 0);
    out
}

/// Kumpulan benda bergerak per bentuk: 16 angka per benda
#[derive(Default)]
pub struct Inst { pub d: [Vec<f32>; 6] }
impl Inst {
    pub fn clear(&mut self) { for d in &mut self.d { d.clear() } }
    pub fn put(&mut self, s: usize, x: V3, y: V3, z: V3, t: V3, c: C, m: u8) {
        let k = 1. / 255.;
        self.d[s].extend([x.x, x.y, x.z, c[0] as f32 * k, y.x, y.y, y.z, c[1] as f32 * k, z.x, z.y, z.z, c[2] as f32 * k, t.x, t.y, t.z, m as f32]);
    }
    pub fn ball(&mut self, p: V3, r: f32, c: C, m: u8) { self.put(BALLS, v(r, 0., 0.), v(0., r, 0.), v(0., 0., r), p, c, m) }
    /// Ruas dari a (jari-jari r) ke b
    pub fn limb(&mut self, a: V3, b: V3, r: f32, c: C, m: u8) { self.limb2(TAPER, a, b, r, r, v(0., 0., 1.), c, m) }
    pub fn limb2(&mut self, s: usize, a: V3, b: V3, rx: f32, rz: f32, fwd: V3, c: C, m: u8) {
        let y = b - a;
        let d = y.norm();
        let mut x = d.cross(fwd);
        if x.len() < 0.05 { x = d.cross(v(1., 0., 0.)); }
        let x = x.norm();
        self.put(s, x * rx, y, x.cross(d) * rz, a, c, m);
    }
}
