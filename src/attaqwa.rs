//! Masjid Jami Attaqwa dan gapura Yayasan Attaqwa.
//! Bentuknya mengikuti video "FPV Masjid Jami Attaqwa" dan ilustrasi gapura milik pengguna.
use crate::{math::*, mesh::*, world::World};
use mat::*;

const CREAM: C = [234, 224, 202];
const STONE: C = [222, 212, 190];
const MINT: C = [190, 222, 188];
const BLACK: C = [40, 37, 47];
const DOMEG: C = [14, 98, 60];
const GOLD: C = [214, 178, 92];
const JATI: C = [128, 66, 38];
const GLS: C = [96, 150, 132];
const FRAME: C = [34, 92, 66];
const BROWN: C = [146, 84, 56];
const DARK: C = [58, 54, 56];
const LEMON: C = [242, 233, 178];

impl World {
    /// Kubah berpola emas. h = tinggi
    fn kubah(&mut self, c: V3, r: f32, h: f32, m: u8, seg: usize) {
        let p: Vec<(f32, f32)> = (0..=18).map(|k| { let a = k as f32 / 18. * 1.5708; ((a.cos().powf(0.9) * r).max(0.02), a.sin() * h) }).collect();
        let i = self.m.v.len();
        self.m.lathe(c, &p, seg, DOMEG, m);
        for q in &mut self.m.v[i..] { q.uv[1] = (q.p[1] - c.y) / h; }
        let t = c + v(0., h, 0.); let s = r.powf(0.6) * 0.55;
        self.m.lathe(t - v(0., 0.05, 0.), &[(0.3 * s, 0.), (0.16 * s, 0.14 * s), (0.06 * s, 0.3 * s), (0.16 * s, 0.5 * s), (0.05 * s, 0.68 * s), (0.11 * s, 0.86 * s), (0.03 * s, 1.0 * s), (0.02 * s, 1.35 * s)], 10, GOLD, METAL);
        for k in 0..10 { let q = |a: f32| t + v(a.sin() * 0.2 * s, 1.55 * s - a.cos() * 0.2 * s, 0.); let f = |k: i32| k as f32 / 10. * 4.4 - 2.2; self.m.rod(q(f(k)), q(f(k + 1)), 0.035 * s, 0.035 * s, 5, GOLD, METAL); }
    }
    /// Jendela lengkung tempel: kaca, bingkai, kisi. n = arah luar (+1/-1)
    fn jendela(&mut self, along_x: bool, c: f32, fix: f32, n: f32, h: f32, y0: f32, ys: f32, fr: C) {
        let o = fix + n * 0.03;
        self.m.panel(along_x, c, o, y0, ys, h, n, GLS, GLASS);
        let q = |x: f32, y: f32| if along_x { v(c + x, y, o + n * 0.02) } else { v(o + n * 0.02, y, c + x) };
        let a = Mesh::outline(h, y0, ys);
        let e = a.len() - 1; let mut pts = vec![a[0]]; pts.extend((1..e).step_by(3).map(|k| a[k])); pts.push(a[e - 1]); pts.push(a[e]);
        for k in 0..pts.len() - 1 { self.m.rod(q(pts[k].0, pts[k].1), q(pts[k + 1].0, pts[k + 1].1), 0.055, 0.055, 4, fr, PLAIN); }
        self.m.rod(q(-h, y0), q(h, y0), 0.07, 0.07, 4, fr, PLAIN);
        self.m.rod(q(0., y0), q(0., ys + h), 0.03, 0.03, 4, fr, PLAIN);
        let mut y = y0 + 0.75; while y < ys + 0.1 { self.m.rod(q(-h, y), q(h, y), 0.025, 0.025, 4, fr, PLAIN); y += 0.75; }
    }
    /// Tiang bulat dengan umpak dan kepala
    fn tiang(&mut self, x: f32, z: f32, y0: f32, y1: f32, r: f32, c: C) {
        self.m.cbx(v(x, y0, z), r * 3., 0.75, r * 3., c, WALL);
        self.m.lathe(v(x, y0 + 0.75, z), &[(r * 1.35, 0.), (r * 1.3, 0.12), (r, 0.22), (r * 0.9, y1 - y0 - 1.25), (r * 1.25, y1 - y0 - 1.1), (r * 1.4, y1 - y0 - 0.95)], 14, c, WALL);
        self.m.cbx(v(x, y1 - 0.22, z), r * 3.1, 0.22, r * 3.1, c, WALL);
    }
    fn pagar_balkon(&mut self, a: V3, b: V3) {
        let d = b - a; let n = (d.len() / 0.32) as i32;
        for k in 0..=n { let p = a + d * (k as f32 / n as f32); self.m.rod(p, p + v(0., 0.85, 0.), 0.05, 0.045, 6, CREAM, PLAIN); }
        self.m.rod(a + v(0., 0.9, 0.), b + v(0., 0.9, 0.), 0.06, 0.06, 6, JATI, WOOD);
    }

    pub(crate) fn masjid(&mut self, rng: &mut Rng) {
        let (f, top) = (0.6f32, 9.4f32);
        // ---- alas dan tangga
        self.m.bx(v(-16.4, 0., -54.4), v(16.4, f, -21.8), STONE, TILE); self.m.bx(v(-4.8, 0., -21.8), v(4.8, f, -19.2), STONE, TILE);
        for k in 0..3 { let k = k as f32; let h = 0.45 - k * 0.15;
            self.m.bx(v(-4.8, 0., -19.2), v(4.8, h, -18.8 + k * 0.4), STONE, TILE);
            for s in [-1f32, 1.] { self.m.bx(v(s * 5.2, 0., -21.8), v(s * 15.8, h, -21.4 + k * 0.4), STONE, TILE); } }
        self.floor([-16.4, -54.4, 16.4, -21.8], f); self.floor([-4.8, -21.8, 4.8, -19.2], f); self.floor([-4.8, -19.2, 4.8, -18.4], 0.3); self.floor([-15.8, -21.8, 15.8, -21.], 0.3);
        self.floors.push(([-15.2, -52., 15.2, -27.], 0.62));
        self.m.quad(v(-15.2, 0.615, -27.2), v(15.2, 0.615, -27.2), v(15.2, 0.615, -51.9), v(-15.2, 0.615, -51.9), [226, 220, 206], TILE);
        self.m.quad(v(-14.4, 0.625, -40.4), v(14.4, 0.625, -40.4), v(14.4, 0.625, -51.), v(-14.4, 0.625, -51.), [150, 22, 36], CARPET);
        // ---- muka: lengkung bawah, jendela tinggi, tiang ganda
        for s in [-1f32, 1.] {
            for k in 0..4 { let a = s * 4. + s * k as f32 * 2.95; let b = a + s * 2.95; let (a, b) = (a.min(b), a.max(b)); let c = (a + b) / 2.;
                self.m.arch_g(true, a, b, -22.6, f, 2.75, 0., 4.55, 1.02, 0.4, MINT, WALL, true, Some(CREAM));
                self.block(a, -22.8, c - 1.02, -22.4); self.block(c + 1.02, -22.8, b, -22.4);
                if k < 3 { for o in [-0.62f32, 0.62] { self.jendela(true, c + o, -22.4, 1., 0.42, 5.3, 8., FRAME); } } else { self.jendela(true, c, -22.4, 1., 1.02, 5.3, 7.5, FRAME); }
            }
            let (x0, x1) = ((s * 4.).min(s * 15.8), (s * 4.).max(s * 15.8));
            self.m.bx(v(x0, 4.55, -22.8), v(x1, top, -22.4), MINT, WALL);
            self.m.bx(v(x0, 4.5, -22.42), v(x1, 4.72, -22.28), CREAM, PLAIN);
            for x in [4.75f32, 6.95, 9.9, 12.85, 15.5] { for o in if x > 5. && x < 15. { [-0.32f32, 0.32] } else { [0f32, 0.] } { self.tiang(s * (x + o), -22.05, f, top, 0.21, CREAM); } self.block(s * x - 0.6, -22.35, s * x + 0.6, -21.75); }
            // sisi serambi dan dinding samping
            self.m.arch_g(false, -27., -22.6, s * 15.6, f, 2.9, 0., top, 1.4, 0.4, MINT, WALL, true, Some(CREAM));
            for k in 0..5 { let a = -52.2 + k as f32 * 5.04; let c = a + 2.52;
                self.m.bx(v(s * 15.4, f, a), v(s * 15.8, top, a + 5.04), if k % 2 == 0 { MINT } else { MINT }, WALL);
                for n in [-1f32, 1.] { let x = s * 15.6 + n * 0.2; self.jendela(false, c, x, n, 1.0, 1.3, 3., if n * s > 0. { FRAME } else { [120, 78, 54] }); for o in [-1.2f32, 0., 1.2] { self.jendela(false, c + o, x, n, 0.4, 5.6, 8., FRAME); } }
                self.tiang(s * 16.05, a, f, top, 0.24, CREAM); }
            self.block(s * 15.6 - 0.25, -52.2, s * 15.6 + 0.25, -27.); self.block(s * 15.6 - 0.25, -27., s * 15.6 + 0.25, -26.2); self.block(s * 15.6 - 0.25, -23.4, s * 15.6 + 0.25, -22.4);
        }
        // ---- dinding pintu: pintu jati utama di tengah, dua pintu samping
        for (a, b, hw, sp) in [(-15.4f32, -4.4f32, 1.15f32, 2.6f32), (-4.4, 4.4, 2.3, 3.0), (4.4, 15.4, 1.15, 2.6)] { let c = (a + b) / 2.;
            self.m.arch_g(true, a, b, -27., f, sp, 0., top, hw, 0.4, CREAM, WALL, true, None);
            self.block(a, -27.2, c - hw, -26.8); self.block(c + hw, -27.2, b, -26.8);
            self.m.ring(c, f, sp, hw + 0.34, hw, -26.76, -26.8, [26, 128, 82], TILE); self.m.ring(c, f, sp, hw + 0.42, hw + 0.34, -26.74, -26.8, GOLD, METAL);
            self.m.ring(c, f, sp, hw + 0.02, hw - 0.2, -26.72, -27.3, JATI, WOOD);
            for s in [-1f32, 1.] { let x = c + s * (hw - 0.22); self.m.bx(v(x, f, -27.25), v(x - s * 0.1, sp + hw * 0.55, -27.2 - hw * 0.95), JATI, WOOD);
                for i in 0..3 { let y = f + 0.35 + i as f32 * (sp + hw * 0.4) / 3.; self.m.bx(v(x - s * 0.1, y, -27.42), v(x - s * 0.14, y + (sp + hw * 0.4) / 3. - 0.25, -27.05 - hw * 0.95), [104, 50, 30], WOOD); } self.block(x - 0.12, -27.2 - hw * 0.95, x + 0.12, -27.2); } }
        // ---- atap serambi, atap ruang utama berlubang untuk kubah
        self.m.bx(v(-15.8, 4.35, -27.), v(15.8, 4.6, -22.6), CREAM, PLAIN);
        for (a, b) in [(v(-15.6, 9.2, -52.4), v(-9.6, top, -22.6)), (v(9.6, 9.2, -52.4), v(15.6, top, -22.6)), (v(-9.6, 9.2, -30.), v(9.6, top, -22.6)), (v(-9.6, 9.2, -52.4), v(9.6, top, -49.))] { self.m.bx(a, b, CREAM, PLAIN); }
        for (e, y0, y1) in [(0.5f32, 9.4f32, 9.62f32), (0.85, 9.62, 9.86), (1.15, 9.86, 10.1)] { let (x, z0, z1) = (15.8 + e, -54.4 - e, -22.4 + e);
            self.m.bx(v(-x, y0, z1 - 1.2), v(-3.4, y1, z1), CREAM, PLAIN); self.m.bx(v(3.4, y0, z1 - 1.2), v(x, y1, z1), CREAM, PLAIN); self.m.bx(v(-x, y0, z0), v(x, y1, z0 + 2.2), CREAM, PLAIN);
            for s in [-1f32, 1.] { self.m.bx(v(s * (x - 1.6), y0, z0), v(s * x, y1, z1), CREAM, PLAIN); } }
        for (a, b) in [(v(-16.4, 9.9, -54.8), v(-9.9, 10.02, -22.)), (v(9.9, 9.9, -54.8), v(16.4, 10.02, -22.)), (v(-9.9, 9.9, -29.6), v(9.9, 10.02, -22.)), (v(-9.9, 9.9, -54.8), v(9.9, 10.02, -49.4))] { self.m.bx(a, b, [206, 202, 192], PLAIN); }
        // badan atas segi empat
        for s in [-1f32, 1.] {
            self.m.bx(v(s * 9.6, 9.3, -49.4), v(s * 10., 12.7, -29.6), CREAM, WALL); let z = -39.5 + s * 9.7; self.m.bx(v(-10., 9.3, z - 0.2), v(10., 12.7, z + 0.2), CREAM, WALL);
            for o in [-7.6f32, -6.2, 6.2, 7.6] { for n in [-1f32, 1.] { self.jendela(false, -39.5 + o, s * 9.8 + n * 0.2, n, 0.45, 10.5, 11.6, FRAME); self.jendela(true, o, z + n * 0.2, n, 0.45, 10.5, 11.6, FRAME); } } }
        for (e, y0, y1) in [(0.4f32, 12.6f32, 12.8f32), (0.75, 12.8, 13.05)] { for s in [-1f32, 1.] { self.m.bx(v(s * 9.5, y0, -49.5 - e), v(s * (10. + e), y1, -29.5 + e), CREAM, PLAIN); let z = -39.5 + s * (10. + e); self.m.bx(v(-10. - e, y0, z), v(10. + e, y1, z - s * (e + 0.7)), CREAM, PLAIN); } }
        let dc = v(0., 0., -39.5);
        for k in 0..64 { let (a, b) = (k as f32 / 64. * 6.2831853, (k + 1) as f32 / 64. * 6.2831853); let sq = |a: f32| { let (s, c) = a.sin_cos(); let m = 9.8 / s.abs().max(c.abs()); v(c * m, 0., s * m) }; let ci = |a: f32, r: f32| v(a.cos() * r, 0., a.sin() * r);
            for (y, c) in [(12.62f32, [240, 234, 218]), (13.04, [206, 202, 192])] { let u = dc + v(0., y, 0.); self.m.quad(u + ci(a, 7.6), u + ci(b, 7.6), u + sq(b), u + sq(a), c, PLAIN); } }
        // tambur dan kubah utama
        self.m.lathe(dc + v(0., 13.0, 0.), &[(8.75, 0.), (8.75, 0.25), (8.3, 0.3), (8.3, 1.35), (8.75, 1.45), (8.75, 1.7), (8.2, 1.75)], 64, CREAM, WALL);
        self.m.lathe(dc + v(0., 12.62, 0.), &[(7.6, 0.), (7.6, 0.18), (7.5, 0.2), (7.5, 2.1)], 64, [240, 234, 218], PLAIN); self.m.lathe(dc + v(0., 12.6, 0.), &[(7.62, 0.), (7.45, 0.02), (7.45, 0.2), (7.62, 0.22)], 64, GOLD, METAL);
        let inr: Vec<(f32, f32)> = (0..=14).map(|k| { let a = k as f32 / 14. * 1.5708; ((a.cos() * 7.5).max(0.02), 2.1 + a.sin() * 6.2) }).collect(); self.m.lathe(dc + v(0., 12.62, 0.), &inr, 48, [246, 240, 226], PLAIN);
        for k in 0..44 { let a = (k as f32 + 0.5) / 44. * 6.2831853; let (s, c) = a.sin_cos(); for (r, col, w, m) in [(8.34f32, [66, 72, 70], 0.3f32, PLAIN), (7.46, [150, 190, 226], 0.27, LAMP)] { let o = dc + v(c * r, if m == LAMP { 13.2 } else { 13.45 }, s * r); let x = v(-s, 0., c) * w; let h = v(0., 0.8, 0.);
            self.m.quad(o - x, o + x, o + x + h * 0.75, o - x + h * 0.75, col, m); self.m.quad(o - x + h * 0.75, o + x + h * 0.75, o + x * 0.5 + h, o - x * 0.5 + h, col, m); } }
        self.kubah(dc + v(0., 14.7, 0.), 8.35, 8.7, DOME, 80);
        // dua kubah sisi di atas muka
        for s in [-1f32, 1.] { let c = v(s * 12.6, 10., -25.6);
            self.m.lathe(c, &[(2.75, 0.), (2.75, 0.25), (2.4, 0.3), (2.4, 1.5), (2.75, 1.6), (2.75, 1.85), (2.4, 1.9)], 32, CREAM, WALL);
            for k in 0..14 { let a = k as f32 / 14. * 6.2831853; let (sn, cs) = a.sin_cos(); let o = c + v(cs * 2.43, 0.5, sn * 2.43); let x = v(-sn, 0., cs) * 0.24; let h = v(0., 0.9, 0.); self.m.quad(o - x, o + x, o + x + h * 0.7, o - x + h * 0.7, [62, 70, 66], PLAIN); self.m.quad(o - x + h * 0.7, o + x + h * 0.7, o + x * 0.4 + h, o - x * 0.4 + h, [62, 70, 66], PLAIN); }
            self.kubah(c + v(0., 1.85, 0.), 2.45, 2.5, DOME2, 40);
            // atap lengkung samping
            self.m.vault(false, -39.5, 10., 10.4, 3.1, s * 10., s * 16.3, [236, 234, 226], WALL); self.m.panel(false, -39.5, s * 16.3, 10., 10.4, 3.1, s, MINT, WALL); self.jendela(false, -39.5, s * 16.32, s, 1.5, 10.2, 10.9, FRAME); }
        // ---- gapura granit hitam
        let (zf, ys) = (-20.2f32, 9.9f32);
        for s in [-1f32, 1.] { self.m.bx(v(s * 1.95, f, -22.8), v(s * 4., 6.4, zf), BLACK, GRANITE); self.block((s * 1.95).min(s * 4.), -22.8, (s * 1.95).max(s * 4.), zf); }
        self.m.arch_g(true, -1.96, 1.96, (zf - 22.8) / 2., 3.1, 3.1, 0., 6.4, 1.955, 2.6, BLACK, GRANITE, true, None);
        self.m.ring(0., 6.4, ys, 4., 3., zf, zf - 0.4, BLACK, GRANITE); self.m.ring(0., 6.4, ys, 3., 2.72, zf - 0.4, zf - 0.75, BLACK, GRANITE); self.m.ring(0., 6.4, ys, 2.72, 2.44, zf - 0.75, zf - 1.1, BLACK, GRANITE); self.m.ring(0., 6.4, ys, 2.44, 2.16, zf - 1.1, zf - 1.5, BLACK, GRANITE);
        self.m.bx(v(-3., 6.38, zf - 1.5), v(3., 6.42, zf), BLACK, GRANITE);
        self.m.vault(true, 0., 6.4, ys, 4., zf, -23.8, BLACK, GRANITE); self.m.ring(0., 6.4, ys, 4., 3.6, -23.8, -23.85, BLACK, GRANITE);
        self.m.vault(true, 0., 9.8, ys, 3.7, -23.8, -29.8, [238, 236, 228], WALL); for k in 0..7 { let z = -24.4 - k as f32 * 0.8; self.m.ring(0., 9.9, ys, 3.76, 3.7, z, z - 0.08, [206, 206, 200], PLAIN); }
        // kaca patri: kisi putih dan medali lafaz Allah
        let zg = zf - 1.45; self.m.panel(true, 0., zg, 6.4, ys, 2.2, 1., [70, 96, 88], GLASS);
        let wt: C = [246, 246, 242]; let mut bar = |x0: f32, y0: f32, x1: f32, y1: f32, t: f32| self.m.rod(v(x0, y0, zg + 0.07), v(x1, y1, zg + 0.07), t, t, 4, wt, PLAIN);
        for x in [-1.45f32, 1.45] { bar(x, 6.4, x, 11.5, 0.05); } for y in [6.5f32, 7.2, 7.7, 10.6] { let h = if y > 9.9 { 2.03 } else { 2.14 }; bar(-h, y, h, y, 0.05); }
        for s in [-1f32, 1.] { bar(0., 11.6, s * 2.1, 9.3, 0.05); bar(0., 6.45, s * 2.1, 8.4, 0.05); bar(s * 1.45, 7.7, s * 1.45, 10.6, 0.06); bar(0., 11.0, s * 1.45, 9.7, 0.05); bar(0., 7.1, s * 1.45, 8.1, 0.05); bar(s * 2.14, 8.2, s * 1.45, 9., 0.045); bar(s * 2.14, 9.8, s * 1.45, 9., 0.045); }
        for k in 0..20 { let q = |k: i32| { let a = k as f32 / 20. * 6.2831853; (a.cos() * 0.8, 11.1 + a.sin() * 0.8) }; let (a, b) = (q(k), q(k + 1)); bar(a.0, a.1, b.0, b.1, 0.045); }
        let mc = v(0., 9.05, zg + 0.16); for k in 0..14 { let a = k as f32 / 14. * 6.2831853; self.m.lathe(mc + v(a.cos() * 0.98, a.sin() * 0.98 - 0.2, -0.06), &[(0.01, 0.), (0.2, 0.2), (0.01, 0.4)], 8, GOLD, METAL); }
        self.m.disc(mc + v(0., 0., 0.05), v(0., 0., 1.), 1.02, 29); self.text(29, "-", "", "medali");
        // bahu krem di kiri kanan gapura
        for s in [-1f32, 1.] { for (i, y) in [8.7f32, 9.05, 9.4].iter().enumerate() { let e = i as f32 * 0.12; self.m.bx(v(s * 3.3, *y, zf - 1.), v(s * (5.4 + e), y + 0.36, zf + 0.35 + e), CREAM, PLAIN); } }
        // teras lengkung krem di depan pintu
        self.m.ring(0., 4.35, 4.35, 2.75, 1.95, zf + 0.75, zf - 0.1, CREAM, PLAIN); self.m.ring(0., 4.35, 4.35, 2.95, 2.75, zf + 0.6, zf, CREAM, PLAIN); self.m.vault(true, 0., 4.35, 4.35, 2.95, zf + 0.6, zf, CREAM, PLAIN);
        for s in [-1f32, 1.] { self.m.bx(v(s * 1.75, 3.95, zf - 0.1), v(s * 3.9, 4.35, zf + 0.85), CREAM, PLAIN); self.m.bx(v(s * 1.65, 4.2, zf - 0.1), v(s * 4.05, 4.42, zf + 0.95), CREAM, PLAIN); self.tiang(s * 2.4, zf + 0.42, f, 3.97, 0.25, CREAM); self.block(s * 2.4 - 0.4, zf, s * 2.4 + 0.4, zf + 0.82); }
        // ---- belakang
        for s in [-1f32, 1.] { self.solid(v(s * 0.95, f, -54.2), v(s * 15.8, top, -52.15), CREAM, WALL); } self.m.bx(v(-0.95, 3.9, -54.2), v(0.95, top, -52.15), CREAM, WALL); self.solid(v(-0.95, f, -54.2), v(0.95, 3.9, -53.6), [30, 34, 34], GRANITE);
        // ---- dalam: dinding kiblat granit, mihrab, mimbar
        let zq = -52.08; for s in [-1f32, 1.] { self.m.quad(v(s * 0.95, f, zq), v(s * 15.4, f, zq), v(s * 15.4, 9.2, zq), v(s * 0.95, 9.2, zq), [34, 42, 40], GRANITE); } self.m.quad(v(-0.95, 3.4, zq), v(0.95, 3.4, zq), v(0.95, 9.2, zq), v(-0.95, 9.2, zq), [34, 42, 40], GRANITE);
        for s in [-1f32, 1.] { self.m.quad(v(s * 0.94, f, zq), v(s * 0.94, f, -53.6), v(s * 0.94, 3.9, -53.6), v(s * 0.94, 3.9, zq), [34, 42, 40], GRANITE); }
        self.m.bx(v(-2.3, f, zq), v(-0.95, 5.9, zq + 0.22), [150, 62, 42], WOOD); self.m.bx(v(0.95, f, zq), v(2.3, 5.9, zq + 0.22), [150, 62, 42], WOOD); self.m.bx(v(-0.96, 3.05, zq), v(0.96, 5.9, zq + 0.22), [150, 62, 42], WOOD); self.m.bx(v(-2.45, 5.9, zq), v(2.45, 6.12, zq + 0.34), JATI, WOOD);
        self.m.ring(0., f, 3.5, 1.85, 0.96, zq + 0.27, zq + 0.2, [122, 18, 30], CLOTH); self.m.ring(0., f, 3.5, 1.95, 1.85, zq + 0.3, zq + 0.2, GOLD, METAL); self.m.panel(true, 0., zq + 0.262, 3., 3.5, 0.97, 1., [122, 18, 30], CLOTH);
        self.m.ring(0., f, 2.1, 1.02, 0.92, zq + 0.31, zq, GOLD, METAL); self.m.disc(v(0., 4.35, zq + 0.31), v(0., 0., 1.), 0.72, 31); self.text(31, "-", "", "mihrab");
        for k in 0..34 { let a = Mesh::outline(1.62, 0.9, 3.5); let i = k as f32 / 33. * (a.len() - 1) as f32; let p = a[i as usize].0; let q = a[(i as usize + 1).min(a.len() - 1)]; let t = i.fract(); self.m.cbx(v(lerp(p, q.0, t), lerp(a[i as usize].1, q.1, t), zq + 0.29), 0.09, 0.09, 0.04, GOLD, METAL); }
        // hiasan lengkung hijau di atas mihrab
        for k in 0..16 { let u = |k: i32| k as f32 / 16.; let q = |t: f32, y: f32| { let a = (t - 0.5) * 2.2; v(a.sin() * 3.7, y, zq + 0.1 + (a.cos() - 0.45) * 1.5) }; let (a, b) = (u(k), u(k + 1)); let c = cell_uv(30); let (u0, u1) = (lerp(c[0], c[2], a), lerp(c[0], c[2], b));
            self.m.quad_uv(q(a, 6.75), q(b, 6.75), q(b, 8.3), q(a, 8.3), (q((a + b) / 2., 0.) - v(0., 0., zq - 1.)).flat().norm(), [255; 3], SIGN, [u0, c[1], u1, c[3]]); self.m.quad(q(a, 6.4), q(b, 6.4), q(b, 6.7), q(a, 6.7), [255, 250, 236], LAMP); self.m.quad(q(a, 6.4), q(b, 6.4), v(q(b, 0.).x, 6.4, zq), v(q(a, 0.).x, 6.4, zq), CREAM, PLAIN); self.m.quad(q(a, 8.35), q(b, 8.35), v(q(b, 0.).x, 8.35, zq), v(q(a, 0.).x, 8.35, zq), CREAM, PLAIN); }
        self.text(30, "-", "", "ornamen"); for s in [-1f32, 1.] { for i in 0..3 { let i = i as f32; self.m.bx(v(s * (3.2 + i * 0.3), 6.4, zq), v(s * (3.5 + i * 0.3), 8.5, zq + 0.9 - i * 0.22), CREAM, PLAIN); } }
        let m = v(3.6, 0.62, -50.7); self.solid(m + v(-0.6, 0., -0.7), m + v(0.6, 1.1, 0.4), JATI, WOOD); for (x, z) in [(-0.55f32, -0.65f32), (0.55, -0.65), (-0.55, 0.35), (0.55, 0.35)] { self.m.cbx(m + v(x, 1.1, z), 0.09, 1.7, 0.09, JATI, WOOD); } self.m.bx(m + v(-0.7, 2.8, -0.8), m + v(0.7, 3., 0.5), JATI, WOOD); self.m.lathe(m + v(0., 3., -0.15), &[(0.5, 0.), (0.52, 0.15), (0.4, 0.4), (0.15, 0.56), (0.02, 0.8)], 14, JATI, WOOD); for k in 0..3 { self.m.bx(m + v(-0.45, 0., 0.4 + k as f32 * 0.28), m + v(0.45, 0.8 - k as f32 * 0.27, 0.68 + k as f32 * 0.28), JATI, WOOD); } self.block(m.x - 0.5, m.z + 0.4, m.x + 0.5, m.z + 1.3);
        // ---- balkon lantai dua dan tiang persegi
        for s in [-1f32, 1.] { self.m.bx(v(s * 11.3, 4.4, -52.1), v(s * 15.4, 4.7, -27.2), CREAM, PLAIN); self.pagar_balkon(v(s * 11.4, 4.7, -51.9), v(s * 11.4, 4.7, -30.4)); self.m.bx(v(s * 7.6, 4.4, -52.1), v(s * 11.3, 4.7, -50.2), CREAM, PLAIN); self.pagar_balkon(v(s * 7.7, 4.7, -50.3), v(s * 11.4, 4.7, -50.3));
            for z in [-48f32, -43., -38., -33.] { self.m.cbx(v(s * 13.2, 4.36, z), 0.5, 0.04, 0.5, [255, 246, 226], LAMP); self.lamps.push([s * 13., 3.9, z, 0.8]); }
            for z in [-31.4f32, -47.6] { let x = s * 9.55; self.m.cbx(v(x, f, z), 0.86, 8.7, 0.86, CREAM, WALL); self.m.cbx(v(x, f, z), 1.1, 0.95, 1.1, [240, 236, 226], PLAIN); for y in [1.55f32, 4.3] { self.m.cbx(v(x, y, z), 0.94, 0.1, 0.94, GOLD, METAL); } for (i, y) in [8.4f32, 8.65, 8.9].iter().enumerate() { self.m.cbx(v(x, *y, z), 1. + i as f32 * 0.16, 0.3, 1. + i as f32 * 0.16, CREAM, PLAIN); } self.block(x - 0.55, z - 0.55, x + 0.55, z + 0.55); } }
        self.m.bx(v(-11.3, 4.4, -30.3), v(11.3, 4.7, -27.2), CREAM, PLAIN); self.pagar_balkon(v(-11.4, 4.7, -30.4), v(11.4, 4.7, -30.4)); for x in [-8f32, 0., 8.] { self.m.cbx(v(x, 4.36, -28.7), 0.5, 0.04, 0.5, [255, 246, 226], LAMP); self.lamps.push([x, 3.9, -28.7, 0.8]); }
        // lampu gantung besar di bawah kubah, lampu lain
        self.m.rod(v(0., 20., -39.5), v(0., 8.6, -39.5), 0.03, 0.03, 5, GOLD, METAL); for (r, y) in [(1.7f32, 7.4f32), (1.1, 7.9), (0.55, 8.4)] { for k in 0..24 { let q = |k: i32| { let a = k as f32 / 24. * 6.2831853; v(a.cos() * r, y, a.sin() * r - 39.5) }; self.m.rod(q(k), q(k + 1), 0.04, 0.04, 5, GOLD, METAL); if k % 3 == 0 { self.m.lathe(q(k), &[(0.02, -0.05), (0.09, 0.08), (0.02, 0.26)], 7, [255, 244, 214], LAMP); } } }
        for l in [[0., 6.9, -39.5, 2.6], [0., 5.6, -48., 1.5], [-6.5, 6.5, -45., 1.2], [6.5, 6.5, -45., 1.2], [0., 3.9, -24.8, 1.], [-10., 3.9, -24.8, 0.8], [10., 3.9, -24.8, 0.8], [0., 5.2, -18.6, 1.4]] { self.lamps.push(l); }
        for x in [-10f32, 0., 10.] { self.m.cbx(v(x, 4.28, -24.8), 0.5, 0.06, 0.5, [255, 244, 214], LAMP); }
        for s in [-1f32, 1.] { let c = v(s * 8.4, 0., -19.4); self.m.cbx(c, 2.6, 0.6, 1.2, BLACK, GRANITE); self.block(c.x - 1.3, c.z - 0.6, c.x + 1.3, c.z + 0.6); for o in [-0.7f32, 0.7] { self.m.bush(c + v(o, 0.55, 0.), 0.75, [70, 120, 52], rng); } }
        self.ao.push([-15.6, -52., 15.6, -22.6]); self.map.push(([-16., -54., 16., -20.], 3));
    }

    /// Gapura depan sesuai ilustrasi: badan krem, kaki gelap, dua kubah kecil, tulisan Yayasan Attaqwa
    pub(crate) fn gapura(&mut self) {
        let (z0, z1) = (60.8f32, 63.1f32); let zm = (z0 + z1) / 2.; let th = z1 - z0;
        // badan tengah dan lengkung
        self.m.arch_g(true, -5.7, 5.7, zm, 4.7, 4.7, 2.7, 9.2, 3.9, th, LEMON, WALL, false, Some(BROWN));
        for s in [-1f32, 1.] {
            self.m.bx(v(s * 3.9, 0., z0), v(s * 5.7, 4.7, z1), DARK, GRANITE); self.block((s * 3.9).min(s * 9.2), z0, (s * 3.9).max(s * 9.2), z1);
            self.m.bx(v(s * 3.75, 4.6, z0 - 0.12), v(s * 5.85, 4.95, z1 + 0.12), BROWN, PLAIN);
            for z in [z1 + 0.02, z0 - 0.02] { let n = if z > zm { 1. } else { -1. }; self.m.panel(true, s * 4.8, z, 1., 3.2, 0.42, n, LEMON, PLAIN); let a = Mesh::outline(0.42, 1., 3.2); for k in 0..a.len() - 1 { self.m.rod(v(s * 4.8 + a[k].0, a[k].1, z), v(s * 4.8 + a[k + 1].0, a[k + 1].1, z), 0.05, 0.05, 4, BROWN, PLAIN); }
                // ceruk pintu di menara
                let c = s * 7.45; self.m.arch_g(true, c - 1.15, c + 1.15, z + n * 0.05, 0.9, 3., 0.95, 4.3, 0.62, 0.16, LEMON, WALL, false, Some(BROWN)); self.m.bx(v(c - 0.6, 0., z), v(c + 0.6, 2.95, z + n * 0.06), BROWN, WOOD); for (a, b) in [(0.35f32, 1.35f32), (1.55, 2.6)] { self.m.bx(v(c - 0.38, a, z), v(c + 0.38, b, z + n * 0.1), [176, 104, 70], WOOD); }
                for o in [-1.35f32, -0.98, 0.98, 1.35] { self.m.rod(v(c + o, 0.35, z + n * 0.3), v(c + o, 3.0, z + n * 0.3), 0.11, 0.1, 9, LEMON, WALL); } for q in [-1.17f32, 1.17] { self.m.bx(v(c + q - 0.4, 0., z), v(c + q + 0.4, 0.35, z + n * 0.5), BROWN, PLAIN); self.m.bx(v(c + q - 0.4, 3., z), v(c + q + 0.4, 3.25, z + n * 0.5), LEMON, PLAIN); } }
            // menara
            self.m.bx(v(s * 5.7, 0., z0), v(s * 9.2, 5.5, z1), DARK, GRANITE); self.m.bx(v(s * 5.6, 5.5, z0 - 0.3), v(s * 9.5, 5.75, z1 + 0.3), BROWN, PLAIN); self.m.bx(v(s * 5.6, 5.75, z0 - 0.15), v(s * 9.35, 5.95, z1 + 0.15), LEMON, PLAIN);
            let c = s * 7.6; self.m.cbx(v(c, 5.95, zm), 2.5, 1.0, th - 0.1, LEMON, WALL); self.m.cbx(v(c, 6.95, zm), 2.75, 0.16, th + 0.12, BROWN, PLAIN); self.m.cbx(v(c, 7.11, zm), 2.3, 0.9, th - 0.25, LEMON, WALL); self.m.cbx(v(c, 8.01, zm), 2.6, 0.18, th + 0.05, BROWN, PLAIN);
            self.kubah(v(c, 8.19, zm), 1.08, 1.35, DOME2, 30);
            self.lamps.push([s * 3.4, 4., 63.8, 1.]); self.m.lathe(v(s * 3.8, 3.8, 63.35), &[(0.02, 0.), (0.16, 0.1), (0.16, 0.34), (0.02, 0.45)], 8, [255, 240, 205], LAMP);
            for k in 0..3 { let zz = 60.7 - k as f32; self.m.bx(v(s * 4.6, 0.1, zz), v(s * 4.65, 1.9, zz - 0.95), [110, 72, 52], METAL); } }
        self.m.bx(v(-6., 9.2, z0 - 0.25), v(6., 9.5, z1 + 0.25), BROWN, PLAIN); self.m.bx(v(-6.35, 9.5, z0 - 0.5), v(6.35, 9.85, z1 + 0.5), BROWN, PLAIN); self.m.bx(v(-6.35, 9.85, z0 - 0.5), v(6.35, 9.95, z1 + 0.5), LEMON, PLAIN);
        // huruf berdiri di atas, tulisan di badan
        for (z, n) in [(z1 + 0.2, 1f32), (z0 - 0.2, -1.)] { self.sign_m(v(0., 11.0, z), n, 9.6, 1.6, 17); self.sign_m(v(0., 12.45, z), n, 7.6, 1.8, 0); }
        self.m.bx(v(-4.9, 9.95, z1 + 0.1), v(4.9, 10.25, z1 + 0.26), [28, 120, 70], METAL);
        self.text(0, "مُؤَسَّسَةُ التَّقْوَى", "", "huruf"); self.text(17, "YAYASAN ATTAQWA", "", "huruf");
        self.m.sign(v(0., 8.35, z1 + 0.03), v(0., 0., 1.), 8.6, 1.35, 18); self.text(18, "PONDOK PESANTREN ATTAQWA PUTRA", "Ujungharapan, Babelan, Bekasi", "krem");
        self.m.sign(v(0., 8.35, z0 - 0.03), v(0., 0., -1.), 8.6, 1.35, 1); self.text(1, "FI AMANILLAH", "Sampai jumpa lagi, santri!", "krem");
    }
    fn sign_m(&mut self, c: V3, n: f32, w: f32, h: f32, cell: usize) { let r = v(n * w / 2., 0., 0.); let u = v(0., h / 2., 0.); self.m.quad_uv(c - r - u, c + r - u, c + r + u, c - r + u, v(0., 0., n), [255; 3], LETTER, cell_uv(cell)); }

    /// Pagar depan: panel krem berlengkung, tiang hijau toska berujung bawang
    pub(crate) fn pagar_depan(&mut self) {
        let teal: C = [140, 216, 184];
        for s in [-1f32, 1.] { self.block((s * 9.2).min(s * 70.), 61.8, (s * 9.2).max(s * 70.), 62.1);
            for k in 0..15 { let a = 9.4 + k as f32 * 4.05; let b = (a + 4.05).min(70.);
                for i in 0..8 { let u = |i: f32| i / 8. * 2. - 1.; let h = 1.55 + 0.42 * (1. - u(i as f32 + 0.5).powi(2)); self.m.bx(v(s * lerp(a, b, i as f32 / 8.), 0., 61.83), v(s * lerp(a, b, (i + 1) as f32 / 8.), h, 62.07), LEMON, WALL); self.m.bx(v(s * lerp(a, b, i as f32 / 8.), h, 61.78), v(s * lerp(a, b, (i + 1) as f32 / 8.), h + 0.07, 62.12), BROWN, PLAIN); }
                self.m.bx(v(s * (a + 0.55), 0.55, 62.06), v(s * (b - 0.55), 1.25, 62.1), [206, 190, 140], PLAIN); for i in 0..9 { let x = lerp(a + 0.75, b - 0.75, i as f32 / 8.); self.m.panel(true, s * x, 62.12, 0.62, 1., 0.13, 1., [120, 96, 70], PLAIN); }
                self.m.bx(v(s * a, 0., 61.8), v(s * b, 0.28, 62.14), BROWN, PLAIN);
                self.m.cbx(v(s * a, 0., 61.95), 0.46, 2.15, 0.46, teal, WALL); self.m.cbx(v(s * a, 2.15, 61.95), 0.6, 0.12, 0.6, teal, PLAIN); self.m.lathe(v(s * a, 2.27, 61.95), &[(0.12, 0.), (0.26, 0.16), (0.24, 0.32), (0.08, 0.5), (0.01, 0.72)], 12, teal, PLAIN); } }
    }
}
