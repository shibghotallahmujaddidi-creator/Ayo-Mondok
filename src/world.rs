//! DENAH PESANTREN. Ubah angka di sini bila foto dan denah asli sudah ada.
//! Satuan meter. x = timur, z = selatan, arah kiblat = -z.
use crate::{math::*, mesh::*};
use mat::*;

const WHITE: C = [240, 238, 230];
const CREAM: C = [232, 224, 200];
const GREEN: C = [30, 116, 78];
const DGREEN: C = [22, 82, 58];
const GOLD: C = [226, 176, 62];
const WOODC: C = [146, 96, 58];
const GREY: C = [150, 150, 148];

#[derive(Default)]
pub struct World {
    pub m: Mesh,
    pub col: Vec<[f32; 4]>,          // penghalang x0,z0,x1,z1
    pub floors: Vec<([f32; 4], f32)>, // lantai yang lebih tinggi
    pub lamps: Vec<[f32; 4]>,
    pub signs: Vec<String>,           // "sel|judul|baris kecil|gaya"
    pub ao: Vec<[f32; 4]>,
    pub map: Vec<([f32; 4], u8)>,     // untuk peta kecil
}

pub const BOARDS: [(f32, f32); 5] = [(-58., -40.), (-54.5, -48.5), (-46., -51.), (-37.5, -48.5), (-34., -40.)];
pub const SEAT: V3 = v(37.1, 0.3, 29.45);
pub const BED: V3 = v(-35.4, 0.3, 29.2);

impl World {
    fn solid(&mut self, a: V3, b: V3, c: C, m: u8) { self.m.bx(a, b, c, m); self.col.push([a.x.min(b.x), a.z.min(b.z), a.x.max(b.x), a.z.max(b.z)]); }
    fn block(&mut self, x0: f32, z0: f32, x1: f32, z1: f32) { self.col.push([x0, z0, x1, z1]) }
    fn floor(&mut self, r: [f32; 4], y: f32) { self.floors.push((r, y)) }
    fn text(&mut self, cell: usize, a: &str, b: &str, style: &str) { self.signs.push(format!("{cell}|{a}|{b}|{style}")) }

    /// Dinding dengan lubang (dari, sampai, bawah, atas). Lubang ber-ambang > 0.3 jadi jendela.
    fn wall(&mut self, along_x: bool, fix: f32, a: f32, b: f32, y: f32, h: f32, ops: &[(f32, f32, f32, f32)], col: C, ground: bool) {
        let t = 0.09;
        let p = |s: f32, yy: f32, o: f32| if along_x { v(s, yy, fix + o) } else { v(fix + o, yy, s) };
        let mut cur = a;
        for &(o0, o1, y0, y1) in ops {
            if o0 > cur { self.m.bx(p(cur, y, -t), p(o0, y + h, t), col, WALL); }
            if y0 > 0. { self.m.bx(p(o0, y, -t), p(o1, y + y0, t), col, WALL); }
            self.m.bx(p(o0, y + y1, -t), p(o1, y + h, t), col, WALL);
            let f = 0.05;
            let fr = |w: &mut World, s0: f32, s1: f32, h0: f32, h1: f32| w.m.bx(p(s0, y + h0, -t - 0.03), p(s1, y + h1, t + 0.03), DGREEN, WOOD);
            fr(self, o0 - f, o0 + f, y0, y1); fr(self, o1 - f, o1 + f, y0, y1); fr(self, o0 - f, o1 + f, y1 - f, y1 + f);
            if y0 > 0.3 {
                fr(self, o0 - f, o1 + f, y0 - f, y0 + f);
                let n = ((o1 - o0) / 1.1).round().max(1.) as i32;
                for k in 1..n { let s = o0 + (o1 - o0) * k as f32 / n as f32; fr(self, s - 0.03, s + 0.03, y0, y1); }
                self.m.bx(p(o0, y + y0, -0.01), p(o1, y + y1, 0.01), [170, 200, 205], GLASS);
            } else if ground {
                let (c0, c1) = (p(cur, 0., -t), p(o0, 0., t));
                self.block(c0.x, c0.z, c1.x, c1.z);
                cur = o1;
                continue;
            }
            if !ground { cur = o1; continue }
            // jendela tetap menghalangi jalan: sambungkan penghalang
            let (c0, c1) = (p(cur, 0., -t), p(o1, 0., t));
            self.block(c0.x, c0.z, c1.x, c1.z);
            cur = o1;
        }
        if b > cur {
            self.m.bx(p(cur, y, -t), p(b, y + h, t), col, WALL);
            if ground { let (c0, c1) = (p(cur, 0., -t), p(b, 0., t)); self.block(c0.x, c0.z, c1.x, c1.z); }
        }
    }

    /// Gedung dua lantai berselasar. s = arah kedalaman (-1 ke barat, +1 ke timur)
    fn wing(&mut self, xf: f32, s: f32, z0: f32, z1: f32, n: usize, paint: C, asrama: bool) {
        let x = |d: f32| xf + s * d;
        let (cor, dep, st, base) = (2.4, 10., 3.4, 0.3);
        let w = (z1 - z0) / n as f32;
        for fl in 0..2 {
            let y = base + fl as f32 * st;
            let g = fl == 0;
            self.m.bx(v(x(-0.1), y - 0.3, z0 - 0.1), v(x(dep), y, z1 + 0.1), [214, 210, 200], TILE);
            self.m.bx(v(x(0.), y + st - 0.36, z0), v(x(dep), y + st - 0.3, z1), WHITE, PLAIN);
            let (mut front, mut back) = (vec![], vec![]);
            for k in 0..n {
                let c = z0 + (k as f32 + 0.5) * w;
                front.push((c - 3.2, c - 2.1, 0., 2.25)); front.push((c - 1.3, c + 3.1, 0.95, 2.35));
                back.push((c - 3., c + 3., 1.1, 2.45));
            }
            self.wall(false, x(cor), z0, z1, y, st - 0.3, &front, paint, g);
            self.wall(false, x(dep), z0, z1, y, st - 0.3, &back, paint, g);
            for k in 0..=n { self.wall(true, z0 + k as f32 * w, x(cor).min(x(dep)), x(cor).max(x(dep)), y, st - 0.3, &[], paint, g); }
            for k in 0..=n * 2 {
                let z = z0 + k as f32 * w / 2.;
                self.m.cbx(v(x(0.15), y, z), 0.3, st - 0.3, 0.3, WHITE, WALL);
                self.m.cbx(v(x(0.15), y, z), 0.36, 0.5, 0.36, GREEN, PLAIN);
                if g { self.block(x(0.15) - 0.15, z - 0.15, x(0.15) + 0.15, z + 0.15); }
            }
            if !g {
                self.m.bx(v(x(0.1), y + 0.95, z0), v(x(0.2), y + 1.03, z1), GREEN, METAL);
                let c = ((z1 - z0) / 0.28) as i32;
                for k in 0..c { self.m.cbx(v(x(0.15), y, z0 + k as f32 * 0.28), 0.03, 0.95, 0.03, GREEN, METAL); }
                for k in 0..n { let c = z0 + (k as f32 + 0.5) * w; self.m.bx(v(x(cor) - 0.05, y, c - 3.15), v(x(cor) + 0.05, y + 2.2, c - 2.15), WOODC, WOOD); }
            }
        }
        self.m.hip_roof(x(0.).min(x(dep)), z0, x(0.).max(x(dep)), z1, base + 2. * st, 3.2, 0.9, [176, 82, 52]);
        // tangga samping
        for k in 0..12 { self.m.bx(v(x(0.4), 0., z1 + 0.3 + k as f32 * 0.28), v(x(2.), base + st - k as f32 * 0.29, z1 + 0.6 + k as f32 * 0.28), GREY, PLAIN); }
        self.block(x(0.4).min(x(2.)), z1, x(0.4).max(x(2.)), z1 + 3.8);
        let r = [x(0.).min(x(dep)), z0, x(0.).max(x(dep)), z1];
        self.floor([r[0] - 0.2, r[1], r[2] + 0.2, r[3]], base);
        self.ao.push([r[0], z0, r[2], z1]);
        self.map.push((r, if asrama { 1 } else { 2 }));
        for k in 0..n {
            let c = z0 + (k as f32 + 0.5) * w;
            let zn = c - w / 2.;
            self.lamps.push([x(6.2), 3., c, 1.]); self.lamps.push([x(1.2), 3., c, 0.6]);
            self.m.cbx(v(x(6.2), 3.2, c), 0.2, 0.06, 1.2, [255, 250, 235], LAMP);
            self.m.cbx(v(x(1.2), 3.2, c), 0.3, 0.06, 0.3, [255, 246, 220], LAMP);
            if asrama {
                for (i, &d) in [3.4f32, 5.4, 8.8].iter().enumerate() { let _ = i;
                    self.bunk(x(d), zn + w - 1.2);
                }
                self.bunk(x(8.8), zn + 1.4);
                for d in 0..3 { let xx = x(5.2 + d as f32 * 0.95);
                    self.solid(v(xx - 0.45, 0.3, zn + 0.1), v(xx + 0.45, 2.2, zn + 0.65), [92, 128, 140], METAL);
                    self.m.bx(v(xx - 0.01, 0.35, zn + 0.64), v(xx + 0.01, 2.15, zn + 0.67), [60, 84, 92], PLAIN);
                    self.m.cbx(v(xx + 0.1, 1.2, zn + 0.68), 0.04, 0.16, 0.04, [210, 210, 210], METAL); }
            } else {
                // papan tulis di sisi kiblat, meja kursi 3x3
                self.m.bx(v(x(4.1), 1.2, zn + 0.1), v(x(8.3), 2.7, zn + 0.16), WOODC, WOOD);
                self.m.sign(v(x(6.2), 1.95, zn + 0.18), v(0., 0., 1.), 4., 1.34, 37);
                self.solid(v(x(8.0), 0.3, zn + 1.3), v(x(9.3), 1.06, zn + 1.9), WOODC, WOOD);
                for r in 0..3 { for cc in 0..3 {
                    let (cx, cz) = (x(4.2 + cc as f32 * 2.0 + 0.9), zn + 3.3 + r as f32 * 1.6);
                    self.desk(cx, cz);
                } }
            }
        }
    }
    fn desk(&mut self, x: f32, z: f32) {
        self.m.bx(v(x - 0.6, 0.94, z - 0.25), v(x + 0.6, 0.99, z + 0.25), [188, 134, 84], WOOD);
        for (a, b) in [(-0.55, -0.2), (0.55, -0.2), (-0.55, 0.2), (0.55, 0.2)] { self.m.cbx(v(x + a, 0.3, z + b), 0.05, 0.64, 0.05, [90, 90, 96], METAL); }
        self.m.bx(v(x - 0.5, 0.72, z + 0.42), v(x + 0.5, 0.76, z + 0.8), [188, 134, 84], WOOD);
        for a in [-0.45, 0.45] { self.m.cbx(v(x + a, 0.3, z + 0.61), 0.05, 0.42, 0.3, [90, 90, 96], METAL); }
        self.m.bx(v(x - 0.3, 0.99, z - 0.12), v(x - 0.05, 1.02, z + 0.16), [250, 250, 245], PLAIN);
        self.m.bx(v(x + 0.12, 0.99, z - 0.1), v(x + 0.32, 1.04, z + 0.14), GREEN, PLAIN);
        self.block(x - 0.6, z - 0.25, x + 0.6, z + 0.25);
    }
    fn bunk(&mut self, x: f32, z: f32) {
        for y in [0.7f32, 2.0] {
            self.m.bx(v(x - 0.5, y - 0.08, z - 1.), v(x + 0.5, y, z + 1.), [84, 92, 100], METAL);
            self.m.bx(v(x - 0.46, y, z - 0.96), v(x + 0.46, y + 0.14, z + 0.96), if y < 1. { [84, 142, 176] } else { [208, 146, 84] }, CLOTH);
            self.m.bx(v(x - 0.32, y + 0.14, z + 0.5), v(x + 0.32, y + 0.25, z + 0.9), WHITE, CLOTH);
            self.m.bx(v(x - 0.47, y + 0.14, z - 0.96), v(x + 0.47, y + 0.19, z - 0.2), [230, 226, 214], CLOTH);
        }
        for (a, b) in [(-0.5, -1.), (0.5, -1.), (-0.5, 1.), (0.5, 1.)] { self.m.cbx(v(x + a, 0.3, z + b), 0.06, 2.1, 0.06, [84, 92, 100], METAL); }
        self.block(x - 0.5, z - 1., x + 0.5, z + 1.);
    }
    fn lamp_post(&mut self, x: f32, z: f32) {
        self.m.rod(v(x, 0., z), v(x, 3.6, z), 0.06, 0.045, 7, [38, 60, 52], METAL);
        self.m.cbx(v(x, 0., z), 0.3, 0.35, 0.3, GREY, PLAIN);
        self.m.lathe(v(x, 3.6, z), &[(0.05, 0.), (0.2, 0.12), (0.22, 0.3), (0.05, 0.45)], 9, [255, 240, 205], LAMP);
        self.lamps.push([x, 3.8, z, 1.]);
        self.block(x - 0.12, z - 0.12, x + 0.12, z + 0.12);
    }
    fn bench(&mut self, x: f32, z: f32, along_x: bool) {
        let (w, d) = if along_x { (1.8, 0.45) } else { (0.45, 1.8) };
        self.m.cbx(v(x, 0.42, z), w, 0.07, d, WOODC, WOOD);
        let (a, b) = if along_x { (0.7, 0.) } else { (0., 0.7) };
        for s in [-1., 1.] { self.m.cbx(v(x + a * s, 0., z + b * s), 0.3, 0.42, 0.3, GREY, PLAIN); }
        self.block(x - w / 2., z - d / 2., x + w / 2., z + d / 2.);
    }
    fn dome(&mut self, c: V3, r: f32, col: C) {
        let p: Vec<(f32, f32)> = [(0.94, 0.), (1.02, 0.2), (1.04, 0.42), (0.97, 0.68), (0.82, 0.92), (0.6, 1.12), (0.36, 1.27), (0.15, 1.4), (0.04, 1.56)].iter().map(|&(a, b)| (a * r, b * r)).collect();
        self.m.lathe(c, &p, 32, col, DOME);
        let t = c + v(0., r * 1.52, 0.);
        self.m.rod(t, t + v(0., r * 0.5, 0.), 0.03 * r, 0.015 * r, 6, GOLD, METAL);
        self.m.lathe(t + v(0., r * 0.1, 0.), &[(0.01, 0.), (0.08 * r, 0.08 * r), (0.01, 0.16 * r)], 8, GOLD, METAL);
        // bulan sabit
        for k in 0..10 {
            let (a, b) = (k as f32 / 10. * 4.6 - 0.73, (k + 1) as f32 / 10. * 4.6 - 0.73);
            let q = |a: f32| t + v(a.sin() * 0.13 * r, r * 0.62 - a.cos() * 0.13 * r, 0.);
            self.m.rod(q(a), q(b), 0.02 * r, 0.02 * r, 4, GOLD, METAL);
        }
    }
    fn house(&mut self, x: f32, z: f32, w: f32, d: f32, c: C) {
        self.m.cbx(v(x, 0., z), w, 3., d, c, WALL);
        self.m.hip_roof(x - w / 2., z - d / 2., x + w / 2., z + d / 2., 3., 1.7, 0.6, [158, 78, 52]);
        for o in [-w * 0.27, w * 0.27] { self.m.cbx(v(x + o, 1., z), 1.2, 1.1, d + 0.06, [120, 160, 170], GLASS); }
        self.m.cbx(v(x, 0., z), 0.95, 2.1, d + 0.08, WOODC, WOOD);
    }

    pub fn build() -> World {
        let mut w = World::default();
        let mut r = Rng(77123);
        // ---- tanah, jalan, plaza
        w.m.quad(v(-160., 0., 160.), v(160., 0., 160.), v(160., 0., -160.), v(-160., 0., -160.), [98, 122, 66], GRASS);
        let mut lay = 0.012;
        let mut flat = |w: &mut World, x0: f32, z0: f32, x1: f32, z1: f32, c: C, m: u8, mp: u8| {
            lay += 0.0022;
            w.m.quad(v(x0, lay, z1), v(x1, lay, z1), v(x1, lay, z0), v(x0, lay, z0), c, m);
            if mp > 0 { w.map.push(([x0, z0, x1, z1], mp)); }
        };
        flat(&mut w, -160., 65., 160., 73., [92, 92, 94], ASPHALT, 0);
        for k in 0..40 { let x = -118. + k as f32 * 6.; flat(&mut w, x, 68.93, x + 2.6, 69.07, [230, 230, 220], COURT, 0); }
        let pv: C = [158, 148, 137];
        flat(&mut w, -5., 4., 5., 65., pv, PAVING, 9);
        flat(&mut w, -28.4, -22., 28., 5., pv, PAVING, 9);
        flat(&mut w, -29.9, 4., -24., 54., pv, PAVING, 9);
        flat(&mut w, 24., 4., 29.9, 54., pv, PAVING, 9);
        flat(&mut w, -29., 49., 29., 54.5, pv, PAVING, 9);
        flat(&mut w, 18., -30., 66., -25.5, pv, PAVING, 9);
        flat(&mut w, 16.5, -46., 29., -20., pv, PAVING, 9);
        flat(&mut w, -32., -34., -16.5, -17., pv, PAVING, 9);
        // ---- pagar keliling
        let f = |w: &mut World, a: V3, b: V3| { w.solid(a, b, CREAM, WALL); w.m.bx(v(a.x - 0.08, 2.1, a.z - 0.08), v(b.x + 0.08, 2.2, b.z + 0.08), GREEN, PLAIN); };
        f(&mut w, v(-70., 0., 61.8), v(-7., 2.1, 62.1)); f(&mut w, v(7., 0., 61.8), v(70., 2.1, 62.1));
        f(&mut w, v(-70., 0., -62.), v(70., 2.1, -61.7)); f(&mut w, v(-70., 0., -62.), v(-69.7, 2.1, 62.)); f(&mut w, v(69.7, 0., -62.), v(70., 2.1, 62.));
        for k in 0..36 { let x = -68. + k as f32 * 3.9; if x.abs() > 8. { w.m.cbx(v(x, 0., 61.95), 0.4, 2.5, 0.4, WHITE, WALL); } }
        w.block(-70., 74., 70., 75.); w.block(-41., 60., -40., 75.); w.block(40., 60., 41., 75.);
        // ---- gerbang
        for s in [-1f32, 1.] {
            w.solid(v(s * 5.2, 0., 60.9), v(s * 7.2, 7., 63.), WHITE, WALL);
            w.m.bx(v(s * 5.1, 0., 60.8), v(s * 7.3, 0.9, 63.1), GREEN, PLAIN);
            w.m.bx(v(s * 5., 7., 60.7), v(s * 7.4, 7.3, 63.2), GREEN, PLAIN);
            w.dome(v(s * 6.2, 7.3, 61.95), 0.95, GREEN);
            w.lamps.push([s * 4.6, 3.2, 63.6, 1.]);
            w.m.lathe(v(s * 5., 3., 63.3), &[(0.02, 0.), (0.16, 0.1), (0.16, 0.34), (0.02, 0.45)], 8, [255, 240, 205], LAMP);
            for k in 0..3 { let zz = 60.95 - k as f32 * 1.; w.m.bx(v(s * 5.1, 0.1, zz), v(s * 5.15, 1.9, zz - 0.95), GREEN, METAL); }
        }
        w.m.arch(true, -5.3, 5.3, 61.95, 3.6, 3.9, 1.5, 5.9, 4.4, 1.1, WHITE);
        w.m.bx(v(-5.6, 5.8, 61.1), v(5.6, 7.7, 62.8), DGREEN, PLAIN);
        w.m.bx(v(-5.7, 7.7, 61.), v(5.7, 7.85, 62.9), GOLD, METAL);
        w.m.sign(v(0., 6.75, 62.83), v(0., 0., 1.), 10.4, 1.7, 0);
        w.m.sign(v(0., 6.75, 61.07), v(0., 0., -1.), 10.4, 1.7, 1);
        w.dome(v(0., 7.85, 61.95), 1.5, GOLD);
        w.text(0, "PONDOK PESANTREN ATTAQWA PUTRA", "Ujungharapan, Babelan, Bekasi", "hijau");
        w.text(1, "FI AMANILLAH", "Sampai jumpa lagi, santri!", "hijau");
        // pos satpam
        w.solid(v(8., 0., 55.5), v(10.6, 2.7, 58.1), WHITE, WALL);
        w.m.bx(v(7.95, 1., 56.), v(8.05, 2.1, 57.6), [150, 190, 200], GLASS);
        w.m.hip_roof(8., 55.5, 10.6, 58.1, 2.8, 0.9, 0.4, [60, 120, 90]);
        w.m.sign(v(7.93, 2.4, 56.8), v(-1., 0., 0.), 1.6, 0.4, 2); w.text(2, "POS SATPAM", "", "putih");
        w.map.push(([8., 55.5, 10.6, 58.1], 8));
        // ---- kantor & perpustakaan
        for (x0, x1, cell, name, sub) in [(-22.5f32, -9.5f32, 3usize, "PERPUSTAKAAN", "Baca buku, buka dunia"), (9.5, 22.5, 4, "KANTOR PESANTREN", "Penerimaan Santri Baru")] {
            w.solid(v(x0, 0., 29.), v(x1, 4.2, 45.), CREAM, WALL);
            w.m.bx(v(x0 - 0.08, 0., 28.92), v(x1 + 0.08, 0.7, 45.08), [140, 146, 138], PLAIN);
            w.m.hip_roof(x0, 29., x1, 45., 4.3, 2.8, 0.9, [170, 78, 50]);
            w.ao.push([x0, 29., x1, 45.]); w.map.push(([x0, 29., x1, 45.], 8));
            let s = if x0 < 0. { 1. } else { -1. };
            let xf = if x0 < 0. { x1 } else { x0 };
            for k in 0..5 { let z = 30.8 + k as f32 * 3.1; if k == 2 { continue }
                for (xx, ss) in [(xf, s), (if x0 < 0. { x0 } else { x1 }, -s)] {
                    w.m.bx(v(xx, 1.1, z - 0.9), v(xx + ss * 0.05, 2.9, z + 0.9), [150, 190, 200], GLASS);
                    for o in [-0.93, 0., 0.93] { w.m.cbx(v(xx + ss * 0.05, 1.1, z + o), 0.1, 1.8, 0.07, GREEN, WOOD); }
                    w.m.bx(v(xx, 1., z - 1.), v(xx + ss * 0.16, 1.1, z + 1.), WHITE, PLAIN); } }
            w.m.bx(v(xf, 0., 35.9), v(xf + s * 0.06, 2.7, 38.1), WOODC, WOOD);
            w.m.bx(v(xf, 2.9, 35.), v(xf + s * 1.6, 3.05, 39.), GREEN, PLAIN);
            w.m.sign(v(xf + s * 0.12, 3.6, 37.), v(s, 0., 0.), 5.2, 1., cell);
            w.text(cell, name, sub, "hijau");
        }
        // ---- asrama (barat) dan sekolah (timur)
        w.wing(-30., -1., 8., 48., 5, [214, 226, 206], true);
        w.wing(30., 1., 8., 48., 5, [238, 226, 190], false);
        for (x, s, cell, a, b) in [(-29.6, 1., 5usize, "ASRAMA SANTRI", "Rumah kedua kita"), (29.6, -1., 6, "GEDUNG MADRASAH", "MTs dan MA")] {
            w.m.sign(v(x, 3.85, 28.), v(s, 0., 0.), 6.4, 1.05, cell); w.text(cell, a, b, "hijau");
        }
        for k in 0..5 { let c = 12. + k as f32 * 8.;
            w.m.sign(v(-32.28, 2.75, c - 2.65), v(1., 0., 0.), 1.1, 0.27, 7 + k); w.m.sign(v(32.28, 2.75, c - 2.65), v(-1., 0., 0.), 1.1, 0.27, 12 + k);
            w.text(7 + k, ["KAMAR 1", "KAMAR 2", "KAMAR 3", "KAMAR 4", "KAMAR 5"][k], "", "putih");
            w.text(12 + k, ["KELAS 7A", "KELAS 7B", "KELAS 7C", "KELAS 8A", "KELAS 8B"][k], "", "putih"); }
        w.text(37, "papan", "", "papan");
        // ---- MASJID
        w.m.bx(v(-16., 0., -54.), v(16., 0.6, -22.), [222, 218, 206], TILE);
        for k in 0..3 { let k = k as f32; w.m.bx(v(-15., 0., -22.), v(15., 0.45 - k * 0.15, -21.6 + k * 0.4), [206, 200, 186], TILE); }
        w.floor([-16., -54., 16., -22.], 0.6); w.floor([-15., -22., 15., -21.], 0.3);
        w.floors.push(([-13., -52., 13., -27.], 0.62));
        w.m.quad(v(-12.8, 0.62, -27.3), v(12.8, 0.62, -27.3), v(12.8, 0.62, -51.8), v(-12.8, 0.62, -51.8), [38, 112, 78], CARPET);
        for k in 0..5 { let a = -15. + k as f32 * 6.; w.m.arch(true, a, a + 6., -22.6, 0.6, 3.3, 1.7, 6., 2.3, 0.5, WHITE);
            w.block(a, -22.85, a + 0.7, -22.35); w.block(a + 5.3, -22.85, a + 6., -22.35); }
        for k in 0..5 { let a = -13. + k as f32 * 5.2; w.m.arch(true, a, a + 5.2, -27., 0.6, 2.8, 1.3, 7., if k % 2 == 0 { 1.5 } else { 1.1 }, 0.4, WHITE);
            let hw = if k % 2 == 0 { 1.5 } else { 1.1 };
            w.block(a, -27.2, a + 2.6 - hw, -26.8); w.block(a + 2.6 + hw, -27.2, a + 5.2, -26.8); }
        for s in [-1f32, 1.] {
            for k in 0..5 { let a = -52. + k as f32 * 5.; w.m.arch(false, a, a + 5., s * 13., 1.6, 3.2, 1.3, 7., 1.0, 0.4, WHITE);
                w.m.bx(v(s * 13.2, 0.6, a), v(s * 12.8, 1.6, a + 5.), WHITE, WALL);
                w.m.bx(v(s * 13., 1.6, a + 1.5), v(s * 13.02, 4.4, a + 3.5), [160, 205, 190], GLASS); }
            w.block(s * 13. - 0.25, -52., s * 13. + 0.25, -27.);
            for k in 0..4 { w.m.arch(false, -22.6 - 4.4, -22.6, s * 15., 0.6, 3.3, 1.4, 6., 1.5, 0.4, WHITE); if k == 0 { break } }
        }
        w.solid(v(-13.2, 0.6, -52.2), v(-1.6, 7., -51.8), WHITE, WALL); w.solid(v(1.6, 0.6, -52.2), v(13.2, 7., -51.8), WHITE, WALL);
        w.m.arch(true, -1.7, 1.7, -51.9, 0.6, 3., 1., 7., 1.2, 0.5, WHITE);
        w.solid(v(-1.6, 0.6, -54.), v(1.6, 5., -53.4), DGREEN, WALL);
        w.m.bx(v(-1.7, 0.6, -54.), v(-1.4, 5., -52.), WHITE, WALL); w.m.bx(v(1.4, 0.6, -54.), v(1.7, 5., -52.), WHITE, WALL); w.m.bx(v(-1.7, 4.6, -54.), v(1.7, 5., -52.), WHITE, WALL);
        // kaligrafi, mimbar
        w.m.sign(v(0., 5.75, -51.55), v(0., 0., 1.), 5.6, 1.2, 17); w.text(17, "لَا إِلٰهَ إِلَّا اللهُ مُحَمَّدٌ رَسُولُ اللهِ", "", "arab");
        w.solid(v(2.4, 0.62, -51.5), v(3.8, 1.5, -50.2), WOODC, WOOD); w.m.bx(v(2.4, 1.5, -51.5), v(3.8, 2.4, -51.3), WOODC, WOOD); w.m.bx(v(2.6, 0.62, -50.2), v(3.6, 1.1, -49.7), WOODC, WOOD);
        for x in [-6.5f32, 6.5] { for z in [-34f32, -45.] { w.m.cyl(v(x, 0.62, z), 0.34, 6.3, 16, WHITE, WALL); w.m.cyl(v(x, 0.62, z), 0.42, 0.7, 16, GREEN, TILE); w.m.cyl(v(x, 6.2, z), 0.5, 0.5, 16, GOLD, METAL); w.block(x - 0.35, z - 0.35, x + 0.35, z + 0.35); } }
        // plafon, atap, kubah, menara
        w.m.bx(v(-13.2, 6.9, -52.2), v(13.2, 7.4, -26.8), WHITE, PLAIN); w.m.bx(v(-15.3, 5.95, -27.2), v(15.3, 6.3, -22.2), WHITE, PLAIN);
        w.m.bx(v(-13.5, 7.35, -52.5), v(13.5, 7.55, -26.5), GREEN, PLAIN);
        let mut x = -13.2; while x < 13.3 { for z in [-26.7, -52.3] { w.m.cbx(v(x, 7.5, z), 0.5, 0.6, 0.25, WHITE, WALL); } x += 1.1; }
        let mut z = -51.9; while z < -26.8 { for x in [-13.3, 13.3] { w.m.cbx(v(x, 7.5, z), 0.25, 0.6, 0.5, WHITE, WALL); } z += 1.1; }
        w.m.cyl(v(0., 7.4, -39.5), 6., 2.1, 32, WHITE, WALL);
        for k in 0..16 { let a = k as f32 / 16. * 6.2832; let c = v(a.cos() * 6., 7.9, -39.5 + a.sin() * 6.); w.m.lathe(c, &[(0.01, 0.), (0.35, 0.02), (0.35, 0.9), (0.01, 1.3)], 8, [120, 170, 160], GLASS); }
        w.dome(v(0., 9.5, -39.5), 6., GREEN);
        for s in [-1f32, 1.] { for zz in [-30f32, -49.] { w.m.cyl(v(s * 10.5, 7.4, zz), 1.5, 0.8, 16, WHITE, WALL); w.dome(v(s * 10.5, 8.2, zz), 1.5, GREEN); }
            let b = v(s * 17.6, 0., -24.);
            w.m.cbx(b, 3., 5., 3., WHITE, WALL); w.m.cbx(b, 3.2, 1., 3.2, GREEN, PLAIN); w.block(b.x - 1.6, b.z - 1.6, b.x + 1.6, b.z + 1.6);
            w.m.cyl(b + v(0., 5., 0.), 1.2, 9., 12, WHITE, WALL); w.m.cyl(b + v(0., 14., 0.), 1.8, 0.4, 16, GREEN, PLAIN);
            for k in 0..14 { let a = k as f32 / 14. * 6.2832; w.m.cbx(b + v(a.cos() * 1.7, 14.4, a.sin() * 1.7), 0.08, 0.8, 0.08, WHITE, PLAIN); }
            w.m.cyl(b + v(0., 14.4, 0.), 0.95, 5., 12, WHITE, WALL); w.m.cyl(b + v(0., 19.4, 0.), 1.35, 0.3, 16, GREEN, PLAIN);
            for k in 0..6 { let a = k as f32 / 6. * 6.2832; w.m.cbx(b + v(a.cos() * 0.8, 19.7, a.sin() * 0.8), 0.18, 1.8, 0.18, WHITE, WALL); }
            w.m.cyl(b + v(0., 21.5, 0.), 1.2, 0.2, 16, GREEN, PLAIN); w.dome(b + v(0., 21.7, 0.), 1.1, GOLD);
            w.lamps.push([b.x, 20.5, b.z, 1.]);
        }
        w.m.sign(v(0., 6.6, -26.45), v(0., 0., 1.), 5., 1., 18); w.text(18, "مَسْجِدُ التَّقْوَى", "", "arab");
        for (x, z) in [(0f32, -39.5f32), (-9.5, -32.), (9.5, -32.), (-9.5, -47.), (9.5, -47.), (0., -48.), (0., -31.)] {
            w.lamps.push([x, 5.4, z, 1.6]);
            w.m.rod(v(x, 6.9, z), v(x, 5.8, z), 0.02, 0.02, 4, GOLD, METAL);
            w.m.lathe(v(x, 5.4, z), &[(0.02, 0.), (0.34, 0.12), (0.4, 0.26), (0.05, 0.5)], 12, [255, 244, 214], LAMP); }
        for x in [-10f32, 0., 10.] { w.lamps.push([x, 5.4, -24.8, 0.8]); w.m.cbx(v(x, 5.8, -24.8), 0.5, 0.1, 0.5, [255, 244, 214], LAMP); }
        w.ao.push([-15., -52., 15., -22.6]); w.map.push(([-16., -54., 16., -22.], 3));
        // rak sandal & rak Quran
        w.m.bx(v(-13.8, 0., -20.6), v(-10., 0.7, -20.2), WOODC, WOOD);
        for k in 0..14 { w.m.cbx(v(-13.6 + k as f32 * 0.27, 0.7, -20.4), 0.09, 0.05, 0.25, [[40, 60, 90], [150, 70, 40], [30, 30, 30]][k % 3], PLAIN); }
        for s in [-1f32, 1.] { w.solid(v(s * 12.7, 0.62, -50.), v(s * 12.3, 2., -47.), WOODC, WOOD); for k in 0..16 { w.m.cbx(v(s * 12.28, 1.2, -49.8 + k as f32 * 0.17), 0.12, 0.28, 0.1, [[30, 100, 70], [150, 40, 50], [40, 60, 120]][k % 3], PLAIN); } }
        // ---- tempat wudu
        w.solid(v(24.6, 0., -43.), v(24.9, 2.2, -32.), [120, 176, 176], TILE);
        w.m.bx(v(21., 0.02, -43.), v(26.5, 0.1, -32.), [190, 206, 204], TILE); w.m.bx(v(23.6, 0.1, -43.), v(24.6, 0.35, -32.), [168, 196, 196], TILE); w.block(23.7, -43., 24.6, -32.);
        for k in 0..8 { let z = -42.3 + k as f32 * 1.35; w.m.cbx(v(24.5, 1.1, z), 0.2, 0.06, 0.06, [210, 214, 216], METAL); w.m.cbx(v(24.42, 1., z), 0.05, 0.1, 0.05, [210, 214, 216], METAL); w.m.rod(v(24.42, 1., z), v(24.42, 0.36, z), 0.018, 0.014, 5, [170, 210, 230], WATER);
            w.m.cbx(v(23.1, 0.1, z), 0.4, 0.35, 0.4, [120, 176, 176], TILE); w.block(22.9, z - 0.2, 23.3, z + 0.2); }
        for z in [-42.8f32, -32.2] { for x in [21.2f32, 26.3] { w.m.cbx(v(x, 0., z), 0.25, 3., 0.25, WHITE, WALL); w.block(x - 0.13, z - 0.13, x + 0.13, z + 0.13); } }
        w.m.hip_roof(21., -43., 26.5, -32., 3.1, 1.3, 0.5, [60, 124, 92]);
        w.m.sign(v(20.4, 2.72, -37.5), v(-1., 0., 0.), 2.4, 0.55, 19); w.text(19, "TEMPAT WUDU", "Hemat air, ya!", "biru");
        w.m.bx(v(20.42, 2.44, -38.75), v(20.46, 3., -36.25), DGREEN, PLAIN);
        w.lamps.push([23.5, 2.8, -37.5, 1.]); w.ao.push([21., -43., 26.5, -32.]); w.map.push(([21., -43., 26.5, -32.], 4));
        // ---- kantin
        w.m.bx(v(-46., 0., -16.), v(-30., 0.15, 1.), [206, 190, 166], TILE); w.floor([-46., -16., -30., 1.], 0.15);
        w.solid(v(-46.2, 0., -16.2), v(-46., 3.2, 1.2), [240, 208, 140], WALL);
        w.solid(v(-46., 0., -16.2), v(-42., 3.2, -16.), [240, 208, 140], WALL); w.solid(v(-46., 0., 1.), v(-42., 3.2, 1.2), [240, 208, 140], WALL);
        for x in [-30.3f32, -38.] { for k in 0..4 { let z = -15.8 + k as f32 * 5.53; w.m.cbx(v(x, 0.15, z), 0.28, 3.05, 0.28, WHITE, WALL); w.block(x - 0.14, z - 0.14, x + 0.14, z + 0.14); } }
        w.m.hip_roof(-46., -16., -30., 1., 3.2, 3., 0.9, [190, 92, 54]);
        for (k, (name, sub)) in [("NASI & LAUK", "Hangat tiap pagi"), ("GORENGAN & ES", "Segar dan renyah"), ("ALAT TULIS", "Buku, pena, peci")].iter().enumerate() {
            let z = -13. + k as f32 * 5.4;
            w.solid(v(-43.4, 0.15, z - 2.1), v(-42.7, 1.1, z + 2.1), [[196, 72, 48], [230, 162, 44], [58, 128, 160]][k], PLAIN);
            w.m.bx(v(-43.5, 1.1, z - 2.2), v(-42.6, 1.16, z + 2.2), WOODC, WOOD);
            w.m.bx(v(-42.62, 2.3, z - 2.1), v(-42.7, 2.95, z + 2.1), DGREEN, PLAIN);
            w.m.sign(v(-42.6, 2.63, z), v(1., 0., 0.), 3.6, 0.58, 20 + k); w.text(20 + k, name, sub, "kuning");
            w.m.bx(v(-45.95, 1.3, z - 2.), v(-45.6, 1.35, z + 2.), WOODC, WOOD); w.m.bx(v(-45.95, 2., z - 2.), v(-45.6, 2.05, z + 2.), WOODC, WOOD);
            for i in 0..14 { let zz = z - 1.8 + i as f32 * 0.27; for y in [1.35, 2.05] { let c = [[214, 60, 50], [250, 190, 50], [60, 140, 90], [60, 110, 190], [240, 240, 230]][r.pick(5)]; let h = r.range(0.18, 0.34); w.m.cbx(v(-45.78, y, zz), 0.16, h, 0.16, c, PLAIN); } }
            for i in 0..5 { let zz = z - 1.5 + i as f32 * 0.75; w.m.cyl(v(-43.05, 1.16, zz), 0.24, 0.05, 14, [240, 240, 238], METAL);
                for _ in 0..7 { let c = if k == 0 { [[250, 240, 210], [186, 96, 40], [90, 140, 50]][r.pick(3)] } else if k == 1 { [[214, 148, 60], [196, 120, 44], [240, 120, 90]][r.pick(3)] } else { [[60, 110, 190], [30, 30, 34], [214, 60, 50]][r.pick(3)] };
                    w.m.cbx(v(-43.05 + r.range(-0.13, 0.13), 1.2 + r.range(0., 0.05), zz + r.range(-0.13, 0.13)), 0.1, 0.06, 0.1, c, PLAIN); } }
        }
        for (x, z) in TABLES { w.m.cbx(v(x, 0.83, z), 0.9, 0.06, 2.4, [180, 122, 74], WOOD); for s in [-0.9f32, 0.9] { w.m.cbx(v(x, 0.15, z + s), 0.5, 0.7, 0.1, WOODC, WOOD); }
            for s in [-0.75f32, 0.75] { w.m.cbx(v(x + s, 0.55, z), 0.32, 0.05, 2.3, WOODC, WOOD); for q in [-0.9f32, 0.9] { w.m.cbx(v(x + s, 0.15, z + q), 0.25, 0.4, 0.08, WOODC, WOOD); } }
            w.block(x - 0.95, z - 1.2, x + 0.95, z + 1.2);
            for s in [-0.25f32, 0.25] { for q in [-0.6f32, 0.6] { w.m.cyl(v(x + s, 0.89, z + q), 0.13, 0.03, 12, WHITE, PLAIN); w.m.cyl(v(x + s, 0.92, z + q), 0.09, 0.03, 9, [214, 160, 90], PLAIN); w.m.cyl(v(x + s, 0.89, z + q + 0.24), 0.035, 0.13, 8, [226, 120, 60], GLASS); } } }
        for z in [-12f32, -4.] { w.lamps.push([-34.5, 2.9, z, 1.]); w.m.cbx(v(-34.5, 3.0, z), 0.2, 0.05, 1.2, [255, 250, 235], LAMP); w.lamps.push([-44., 2.7, z, 0.8]); }
        w.m.bx(v(-29.12, 3.3, -11.), v(-29.06, 4.3, -5.), DGREEN, PLAIN); w.m.sign(v(-29.04, 3.8, -8.), v(1., 0., 0.), 5.6, 0.95, 23); w.text(23, "KANTIN SANTRI", "Jajan halal, hati senang", "kuning");
        w.ao.push([-46., -16., -30., 1.]); w.map.push(([-46., -16., -30., 1.], 5));
        // ---- panggung muhadharah
        w.m.bx(v(-27., 0., -12.), v(-21., 0.8, -1.), [120, 76, 48], WOOD); w.floor([-27., -12., -21., -1.], 0.8);
        w.m.bx(v(-21., 0., -7.4), v(-20.4, 0.4, -5.6), [150, 96, 58], WOOD); w.floor([-21., -7.4, -20.4, -5.6], 0.4);
        w.solid(v(-27.2, 0., -12.), v(-26.9, 4.6, -1.), DGREEN, PLAIN); w.m.sign(v(-26.87, 3.2, -6.5), v(1., 0., 0.), 9., 2., 24); w.text(24, "MUHADHARAH SANTRI", "Berani bicara, santun berkata", "hijau");
        for z in [-11.8f32, -1.2] { w.m.cbx(v(-21.2, 0., z), 0.18, 4.6, 0.18, GREY, METAL); w.lamps.push([-22., 4.2, z, 1.5]); w.m.cbx(v(-21.2, 4.4, z), 0.3, 0.3, 0.4, [255, 236, 190], LAMP); }
        w.m.bx(v(-21.3, 4.5, -11.8), v(-21.1, 4.65, -1.2), GREY, METAL); w.m.cbx(v(-22., 0.8, -4.1), 0.5, 1.05, 0.7, WOODC, WOOD); w.block(-22.3, -4.5, -21.7, -3.7);
        w.block(-21.1, -12., -20.9, -7.6); w.block(-21.1, -5.4, -20.9, -1.); w.map.push(([-27., -12., -21., -1.], 6));
        // ---- tiang bendera
        w.m.cyl(v(18., 0., -2.), 1.3, 0.35, 24, GREY, TILE); w.m.rod(v(18., 0.3, -2.), v(18., 9., -2.), 0.06, 0.04, 8, [220, 222, 224], METAL); w.block(16.9, -3.1, 19.1, -0.9);
        // ---- lapangan
        flat(&mut w, 34., -26., 66., -6., [146, 84, 62], COURT, 0); flat(&mut w, 36., -24., 64., -8., [44, 122, 96], COURT, 7);
        flat(&mut w, 36.5, -50.5, 47.5, -29.6, [206, 170, 104], COURT, 0); flat(&mut w, 37.5, -49., 46.5, -31., [196, 104, 58], COURT, 7);
        flat(&mut w, 53.4, -48.5, 62.6, -31.6, [58, 92, 74], COURT, 0); flat(&mut w, 54.95, -46.7, 61.05, -33.3, [36, 128, 88], COURT, 7);
        let ln: C = [244, 244, 236];
        let mut rect = |w: &mut World, x0: f32, z0: f32, x1: f32, z1: f32| { let t = 0.06; for (a, b, c, d) in [(x0, z0, x1, z0), (x0, z1, x1, z1), (x0, z0, x0, z1), (x1, z0, x1, z1)] { flat(w, a - t, b - t, c + t, d + t, ln, COURT, 0); } };
        rect(&mut w, 36.3, -23.7, 63.7, -8.3); rect(&mut w, 36.3, -23.7, 50., -8.3); rect(&mut w, 36.3, -19.5, 40.3, -12.5); rect(&mut w, 59.7, -19.5, 63.7, -12.5);
        rect(&mut w, 37.7, -48.8, 46.3, -31.2); rect(&mut w, 37.7, -43., 46.3, -37.);
        rect(&mut w, 55., -46.6, 61., -33.4); rect(&mut w, 55.45, -46.6, 60.55, -33.4); rect(&mut w, 55., -42., 61., -38.); rect(&mut w, 58., -46.6, 58., -42.); rect(&mut w, 58., -38., 58., -33.4);
        for k in 0..32 { let (a, b) = (k as f32 / 32. * 6.2832, (k + 1) as f32 / 32. * 6.2832); let c = v(50., 0.24, -16.); let q = |a: f32, r: f32| c + v(a.cos() * r, 0., a.sin() * r); w.m.quad(q(a, 2.3), q(b, 2.3), q(b, 2.18), q(a, 2.18), ln, COURT); }
        for s in [-1f32, 1.] { let x = 50. + s * 13.7;
            for z in [-18f32, -14.] { w.m.rod(v(x, 0., z), v(x, 2.1, z), 0.06, 0.06, 8, WHITE, METAL); w.block(x - 0.1, z - 0.1, x + 0.1, z + 0.1); w.m.rod(v(x, 2.1, z), v(x + s * 1.1, 0.1, z), 0.03, 0.03, 5, WHITE, METAL); }
            w.m.rod(v(x, 2.1, -18.), v(x, 2.1, -14.), 0.06, 0.06, 8, WHITE, METAL);
            let nn = v(1., 0., 0.); w.m.quad_uv(v(x + s * 1.1, 0., -18.), v(x + s * 1.1, 0., -14.), v(x, 2.1, -14.), v(x, 2.1, -18.), nn, WHITE, NET, [0., 0., 4., 2.4]);
            for z in [-18f32, -14.] { w.m.quad_uv(v(x, 0., z), v(x + s * 1.1, 0., z), v(x + s * 0.1, 2., z), v(x, 2.1, z), v(0., 0., 1.), WHITE, NET, [0., 0., 1.1, 2.1]); } }
        // jaring voli dan badminton
        for (x0, x1, z, lo, hi, pc) in [(37.3f32, 46.7f32, -40f32, 1.25f32, 2.15f32, [40, 80, 150]), (54.8, 61.2, -40., 0.75, 1.5, [180, 60, 50])] {
            for x in [x0, x1] { w.m.rod(v(x, 0., z), v(x, hi + 0.08, z), 0.06, 0.05, 8, pc, METAL); }
            w.m.quad_uv(v(x0, lo, z), v(x1, lo, z), v(x1, hi, z), v(x0, hi, z), v(0., 0., 1.), WHITE, NET, [0., 0., x1 - x0, hi - lo]); w.m.bx(v(x0, hi - 0.03, z - 0.01), v(x1, hi + 0.05, z + 0.01), WHITE, CLOTH);
            w.block(x0, z - 0.1, x1, z + 0.1); }
        for (x, z, cell, n) in [(50f32, -26.2f32, 25usize, "LAPANGAN FUTSAL"), (42., -29.2, 26, "LAPANGAN VOLI"), (58., -31., 27, "LAPANGAN BADMINTON")] {
            let s = if cell == 25 { -1. } else { 1. }; let x = if cell == 25 { x } else { x - 3.2 };
            for o in [-1.1f32, 1.1] { w.m.cbx(v(x + o, 0., z), 0.1, 1.7, 0.1, GREY, METAL); } w.m.cbx(v(x, 1.2, z), 2.6, 0.7, 0.07, DGREEN, PLAIN); w.m.sign(v(x, 1.55, z + s * 0.05), v(0., 0., s), 2.5, 0.62, cell); w.block(x - 1.3, z - 0.1, x + 1.3, z + 0.1); w.text(cell, n, "Sportif dan jujur", "putih"); }
        for (x, z) in [(35f32, -6.6f32), (65., -6.6), (65., -25.4), (35.2, -25.4), (50., -34.), (50., -46.)] { w.m.rod(v(x, 0., z), v(x, 7., z), 0.1, 0.07, 8, GREY, METAL); w.m.cbx(v(x, 7., z), 0.9, 0.35, 0.3, [255, 246, 226], LAMP); w.lamps.push([x, 6.5, z, 1.8]); w.block(x - 0.12, z - 0.12, x + 0.12, z + 0.12); }
        for x in [40f32, 46., 54., 60.] { w.bench(x, -5.2, true); }
        // ---- taman jejak sejarah
        w.m.cyl(v(-46., -0.1, -38.), 11.6, 0.115, 40, pv, PAVING); w.m.cyl(v(-46., -0.1, -38.), 8.6, 0.13, 40, [96, 120, 64], GRASS);
        w.m.cyl(v(-46., 0., -38.), 4.3, 0.4, 32, GREY, WALL); w.m.cyl(v(-46., 0., -38.), 3.95, 0.43, 32, [70, 130, 140], WATER); w.block(-50.2, -42., -41.8, -34.);
        w.m.cyl(v(-46., 0., -38.), 0.5, 1.1, 14, GREY, WALL); w.m.lathe(v(-46., 1.1, -38.), &[(0.3, 0.), (1.1, 0.25), (1.2, 0.35), (0.01, 0.3)], 20, GREY, WALL);
        for (k, (x, z)) in BOARDS.iter().enumerate() { let c = v(*x, 0., *z); let n = (v(-46., 0., -38.) - c).flat().norm(); let s = v(0., 1., 0.).cross(n);
            for o in [-1.25f32, 1.25] { w.m.rod(c + s * o, c + s * o + v(0., 2.7, 0.), 0.07, 0.07, 7, WOODC, WOOD); }
            let (p, q) = (c + s * -1.2 + v(0., 0.9, 0.), c + s * 1.2 + v(0., 0.9, 0.)); let u = v(0., 1.6, 0.); let b = n * -0.05;
            w.m.quad(q + b, p + b, p + b + u, q + b + u, WOODC, WOOD); w.m.sign(c + v(0., 1.7, 0.), n, 2.35, 1.56, 32 + k);
            let (a, bb) = (c + s * -1.6 + v(0., 2.6, 0.), c + s * 1.6 + v(0., 2.6, 0.)); let t = v(0., 0.45, 0.);
            w.m.quad(a + n * 0.6, bb + n * 0.6, bb + t, a + t, [176, 82, 52], ROOF); w.m.quad(bb - n * 0.6, a - n * 0.6, a + t, bb + t, [176, 82, 52], ROOF);
            w.block(c.x - 0.8, c.z - 0.5, c.x + 0.8, c.z + 0.5); let lp = c + n * 1.4; w.lamps.push([lp.x, 2.5, lp.z, 0.8]);
            w.text(32 + k, &format!("{}", k), "", "sejarah"); }
        w.m.arch(true, -34.5, -29.5, -31., 0., 2.2, 0.9, 3.6, 1.7, 0.4, WHITE); w.block(-34.5, -31.2, -33.7, -30.8); w.block(-30.3, -31.2, -29.5, -30.8);
        w.m.sign(v(-32., 3.35, -30.75), v(0., 0., 1.), 3.6, 0.5, 28); w.text(28, "TAMAN JEJAK SEJARAH", "", "hijau"); w.map.push(([-58., -50., -34., -27.], 10));
        // ---- lampu, bangku, pohon
        for z in [14f32, 26., 48., 57.] { w.lamp_post(-5.8, z); w.lamp_post(5.8, z); }
        for (x, z) in [(-23.2f32, 20f32), (23.2, 20.), (-14., 4.), (14., 4.), (27., -10.), (-18., -20.), (20., -21.), (-28.8, -24.)] { w.lamp_post(x, z); }
        for z in [18f32, 23.] { w.bench(-7.5, z, false); w.bench(7.5, z, false); }
        w.bench(-9., 5.8, true); w.bench(9., 5.8, true); w.bench(26.6, -16., false);
        let mut tr: Vec<(f32, f32, u8)> = vec![];
        for z in [10f32, 21., 52.] { tr.push((-9., z, 0)); tr.push((9., z, 0)); }
        for z in [12f32, 22.] { tr.push((-17., z, 0)); tr.push((17., z, 0)); }
        for (x, z, k) in [(-30f32, 57.5f32, 0u8), (30., 58., 0), (-48., 56., 1), (48., 56., 1), (-24., -27., 1), (-20.5, -40., 1), (-21., -52., 0), (22., -52., 0), (31., -36., 1), (31., -48., 0), (50.4, -53., 0), (-62., -30., 0), (-60., -52., 0), (-38., -56., 1), (-30., -46., 0), (-54., -8., 0), (-56., 8., 1), (-50., 20., 0), (-52., 34., 0), (-50., 46., 1), (50., 14., 0), (54., 28., 1), (50., 40., 0), (62., 10., 0), (62., 44., 0), (-64., 24., 0), (24., 0.8, 1), (-14., 56.8, 1), (16., 57.5, 0), (67., -34., 1), (67., -50., 0), (-62., -14., 1)] { tr.push((x, z, k)); }
        for (x, z, k) in &tr { let p = v(*x, 0., *z); if *k == 0 { let h = r.range(5.2, 7.); let rd = r.range(2., 2.7); w.m.tree(p, h, rd, &mut r); } else { let h = r.range(6., 8.5); w.m.palm(p, h, &mut r); } w.block(x - 0.3, z - 0.3, x + 0.3, z + 0.3); }
        // di luar pagar: kampung dan pepohonan
        for k in 0..13 { let x = -84. + k as f32 * 14.; if k == 6 { continue } let c = [[236, 224, 196], [196, 216, 214], [230, 200, 176], [214, 220, 190]][k % 4]; w.house(x + r.range(-1., 1.), 82., 9., 7., c); let h = r.range(5., 7.5); w.m.tree(v(x + 7., 0., 79. + r.range(0., 6.)), h, 2.4, &mut r); }
        for k in 0..14 { let z = -58. + k as f32 * 9.5; for s in [-1f32, 1.] { let x = s * (78. + r.range(0., 14.)); if k % 3 == 0 { w.house(x + s * 6., z, 9., 8., [226, 216, 196]); } let h = r.range(5.5, 8.); if r.next() < 0.6 { w.m.tree(v(x, 0., z + 4.), h, 2.8, &mut r); } else { w.m.palm(v(x, 0., z + 4.), h + 1., &mut r); } } }
        for k in 0..16 { let x = -76. + k as f32 * 10.; let h = r.range(5.5, 8.); w.m.tree(v(x, 0., -70. - r.range(0., 8.)), h, 3., &mut r); if k % 4 == 1 { w.house(x + 4., -84., 10., 8., [230, 214, 190]); } }
        // semak, bunga, rumput
        let fl: [C; 4] = [[72, 124, 52], [92, 140, 56], [200, 70, 90], [226, 170, 60]];
        for k in 0..52 { let t = k as f32; let s = if k % 2 == 0 { -1. } else { 1. }; w.m.bush(v(s * 8.7, 0., 8. + t * 1.0), 0.5, fl[(k / 2) % 4], &mut r); }
        for k in 0..18 { let x = -15. + k as f32 * 0.7; if x.abs() < 15. { w.m.bush(v(-28.9, 0., -21. + (k % 4) as f32), 0.5, fl[k % 3], &mut r); } w.m.bush(v(12.2 + (k as f32) * 0.62, 0., 26.5), 0.5, fl[k % 2], &mut r); w.m.bush(v(-23. + (k as f32) * 0.62, 0., 26.5), 0.5, fl[k % 2 + 1], &mut r); }
        for k in 0..20 { let a = k as f32 / 20. * 6.283; w.m.bush(v(-46. + a.cos() * 7.6, 0., -38. + a.sin() * 7.6), 0.5, fl[k % 4], &mut r); }
        let mut n = 0; while n < 2600 { let (x, z) = (r.range(-69., 69.), r.range(-61., 61.)); let on = w.map.iter().any(|(m, _)| x > m[0] - 0.4 && x < m[2] + 0.4 && z > m[1] - 0.4 && z < m[3] + 0.4) || (x > 33.5 && z < -5.) || w.col.iter().any(|m| x > m[0] - 0.3 && x < m[2] + 0.3 && z > m[1] - 0.3 && z < m[3] + 0.3); n += 1; if on { continue }
            let a = r.next() * 3.14; let s = r.range(0.09, 0.19); let d = v(a.cos() * s, 0., a.sin() * s); let u = v(0., s * 1.1, 0.); let g = r.range(0.8, 1.15); let c = [(92. * g) as u8, (118. * g) as u8, (54. * g) as u8]; let p = v(x, 0., z);
            w.m.quad_uv(p - d, p + d, p + d + u, p - d + u, v(0., 1., 0.), c, LEAF, cell_uv(38)); }
        // kendaraan di luar gerbang
        for (x, z, c) in [(-13f32, 65.9f32, [188, 40, 44]), (12.5, 65.9, [230, 232, 232])] { w.car(x, z, c); }
        for k in 0..5 { w.motor(12.2 + k as f32 * 1.1, 57.6, [[30, 34, 40], [170, 40, 40], [40, 80, 150], [220, 220, 220], [30, 110, 80]][k]); }
        w
    }
    fn car(&mut self, x: f32, z: f32, c: C) {
        let a = v(x, 0., z);
        self.m.bx(a + v(-2.1, 0.35, -0.85), a + v(2.1, 0.95, 0.85), c, METAL); self.m.bx(a + v(-1.9, 0.95, -0.78), a + v(1.1, 1.65, 0.78), [40, 52, 60], GLASS); self.m.bx(a + v(-1.95, 1.62, -0.8), a + v(1.05, 1.72, 0.8), c, METAL);
        for o in [-1.92f32, -0.5, 1.02] { for s in [-0.79f32, 0.79] { self.m.cbx(a + v(o, 0.95, s), 0.08, 0.7, 0.05, c, METAL); } }
        for o in [-1.3f32, 1.3] { for s in [-0.86f32, 0.7] { self.m.rod(a + v(o, 0.34, s), a + v(o, 0.34, s + 0.16), 0.34, 0.34, 16, [26, 26, 28], PLAIN); let q = if s < 0. { s - 0.01 } else { s + 0.17 }; self.m.rod(a + v(o, 0.34, q - 0.01), a + v(o, 0.34, q + 0.01), 0.18, 0.18, 10, [190, 192, 196], METAL); self.m.cbx(a + v(o, 0.16, q), 0.3, 0.36, 0.02, [170, 172, 176], METAL); } }
        self.m.bx(a + v(2.08, 0.6, -0.75), a + v(2.13, 0.8, -0.4), [255, 250, 230], PLAIN); self.m.bx(a + v(2.08, 0.6, 0.4), a + v(2.13, 0.8, 0.75), [255, 250, 230], PLAIN);
        self.block(x - 2.1, z - 0.9, x + 2.1, z + 0.9);
    }
    fn motor(&mut self, x: f32, z: f32, c: C) {
        let a = v(x, 0., z);
        for o in [-0.6f32, 0.6] { self.m.rod(a + v(-0.05, 0.28, o), a + v(0.05, 0.28, o), 0.28, 0.28, 14, [26, 26, 28], PLAIN); self.m.cbx(a + v(0., 0.2, o), 0.12, 0.16, 0.16, GREY, METAL); }
        self.m.bx(a + v(-0.13, 0.32, -0.3), a + v(0.13, 0.62, 0.62), c, METAL); self.m.bx(a + v(-0.14, 0.62, -0.15), a + v(0.14, 0.74, 0.6), [30, 30, 32], PLAIN); self.m.rod(a + v(0., 0.3, -0.6), a + v(0., 0.98, -0.35), 0.06, 0.07, 7, c, METAL); self.m.rod(a + v(-0.3, 1., -0.33), a + v(0.3, 1., -0.33), 0.022, 0.022, 6, [30, 30, 32], PLAIN); self.m.bx(a + v(-0.1, 0.8, -0.5), a + v(0.1, 0.98, -0.36), c, METAL);
        self.block(x - 0.3, z - 0.85, x + 0.3, z + 0.85);
    }
}
pub const TABLES: [(f32, f32); 6] = [(-33., -12.5), (-33., -7.), (-33., -1.8), (-36., -12.5), (-36., -7.), (-36., -1.8)];
