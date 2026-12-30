//! Warga pesantren: tubuh bersendi, gerakan, dan pakaian.
use crate::{math::*, mesh::*};
use mat::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pose { Stand, Walk, Run, Chair, Floor, Takbir, Sedekap, Ruku, Sujud, Duduk, SalamR, SalamL, Wave, Clap, Teach, Eat, Read, Speak, Sweep, Swing, Ready, Dive(f32) }

#[derive(Clone, Copy)]
pub struct Fit { pub shirt: C, pub pants: C, pub sarung: bool, pub short: bool, pub hat: u8, pub skin: C, pub size: f32 }

const SKINS: [C; 4] = [[208, 158, 118], [190, 140, 100], [220, 174, 134], [174, 124, 88]];
const SARUNG: [C; 5] = [[44, 72, 120], [120, 44, 50], [40, 100, 74], [84, 66, 108], [70, 74, 82]];
/// jenis: 0 santri bersarung, 1 seragam sekolah, 2/3 tim olahraga, 4 ustadz, 5 satpam, 6 penjual, 7 kakak pembimbing
pub fn fit(kind: u8, seed: usize) -> Fit {
    let skin = SKINS[seed * 7 % 4];
    let size = 0.96 + (seed * 13 % 10) as f32 * 0.012;
    match kind {
        0 => Fit { shirt: [[240, 240, 236], [226, 234, 238], [238, 232, 214]][seed % 3], pants: SARUNG[seed % 5], sarung: true, short: false, hat: if seed % 5 == 4 { 2 } else { 1 }, skin, size },
        1 => Fit { shirt: [242, 242, 240], pants: [36, 58, 98], sarung: false, short: false, hat: 1, skin, size },
        2 => Fit { shirt: [214, 48, 44], pants: [240, 240, 240], sarung: false, short: true, hat: 0, skin, size },
        3 => Fit { shirt: [36, 112, 196], pants: [28, 34, 52], sarung: false, short: true, hat: 0, skin, size },
        4 => Fit { shirt: [236, 230, 212], pants: [236, 230, 212], sarung: true, short: false, hat: 2, skin, size: 1.14 },
        5 => Fit { shirt: [238, 238, 240], pants: [32, 36, 52], sarung: false, short: false, hat: 3, skin, size: 1.15 },
        6 => Fit { shirt: [196, 84, 52], pants: [60, 60, 66], sarung: false, short: false, hat: 1, skin, size: 1.1 },
        _ => Fit { shirt: [40, 128, 88], pants: [40, 44, 52], sarung: false, short: false, hat: 1, skin, size: 1.09 },
    }
}

#[derive(Clone, Copy)]
pub struct Hum { pub p: V3, pub yaw: f32, pub fit: Fit, pub pose: Pose, pub ph: f32, pub name: &'static str, pub look: f32 }

fn ik(a: V3, b: V3, l1: f32, l2: f32, pole: V3) -> (V3, V3) {
    let d = b - a;
    let l = d.len().clamp(0.05, l1 + l2 - 0.004);
    let n = d.norm();
    let x = (l1 * l1 - l2 * l2 + l * l) / (2. * l);
    let h = (l1 * l1 - x * x).max(0.).sqrt();
    let p = (pole - n * pole.dot(n)).norm();
    (a + n * x + p * h, a + n * l)
}

pub fn draw(o: &mut Inst, h: &Hum, detail: u8) {
    let f = h.fit;
    let s = h.ph;
    let (sn, cs) = (s.sin(), s.cos());
    // ruang lokal: x kanan, y atas, z depan
    let (mut hip, mut lean, mut head, mut hy) = (v(0., 0.79, 0.), 0.03f32, 0.0f32, h.look);
    let mut fl = [v(-0.09, 0.05, 0.), v(0.09, 0.05, 0.)];
    let mut hd = [v(-0.24, 0.74, 0.05), v(0.24, 0.74, 0.05)];
    let mut knee = v(0., 0., 1.);
    let mut elbow = v(0., -0.1, -1.);
    let mut stand = true;
    let breathe = (s * 0.7).sin() * 0.006;
    match h.pose {
        Pose::Stand => { hd[0].y += breathe; hd[1].y += breathe; hip.x = (s * 0.23).sin() * 0.02; }
        Pose::Walk | Pose::Run => {
            let a = if h.pose == Pose::Run { 0.36 } else { 0.24 };
            hip.y -= 0.03 + 0.025 * (2. * s).cos().abs();
            for k in 0..2 { let q = if k == 0 { s } else { s + 3.1416 }; fl[k].z = q.sin() * a; fl[k].y = 0.05 + q.cos().max(0.) * a * 0.55;
                hd[k].z = -q.sin() * a * 0.9 + 0.04; hd[k].y += q.sin().abs() * 0.06; if h.pose == Pose::Run { hd[k] = v(hd[k].x, 0.95, hd[k].z + 0.14); } }
            lean = if h.pose == Pose::Run { 0.2 } else { 0.06 };
        }
        Pose::Chair | Pose::Eat | Pose::Read => { stand = false; hip = v(0., 0.5, 0.); fl = [v(-0.1, 0.05, 0.36), v(0.1, 0.05, 0.36)]; lean = 0.1; hd = [v(-0.16, 0.76, 0.34), v(0.16, 0.76, 0.34)];
            if h.pose == Pose::Eat { let t = (s * 1.1).sin() * 0.5 + 0.5; hd[1] = v(0.14, 0.74, 0.34).lerp(v(0.04, 1.12, 0.2), t * t); }
            if h.pose == Pose::Read { head = 0.35; hd[1].x += (s * 2.).sin() * 0.04; } }
        Pose::Floor => {}
        Pose::Clap => { let q = 0.04 + 0.1 * (s * 5.).sin().abs(); hd = [v(-q, 1.05, 0.26), v(q, 1.05, 0.26)]; hip.y += (s * 5.).sin().abs() * 0.015; }
        Pose::Takbir => { hd = [v(-0.2, 1.36, 0.06), v(0.2, 1.36, 0.06)]; elbow = v(0., -1., -0.2); }
        Pose::Sedekap => { hd = [v(0.05, 1.0, 0.17), v(-0.03, 1.04, 0.2)]; head = 0.35; elbow = v(0., -0.6, -0.4); }
        Pose::Ruku => { hip = v(0., 0.8, -0.14); lean = 1.45; hd = [v(-0.13, 0.45, 0.08), v(0.13, 0.45, 0.08)]; head = -0.25; }
        Pose::Sujud => { stand = false; hip = v(0., 0.42, -0.2); lean = 2.02; fl = [v(-0.1, 0.05, -0.42), v(0.1, 0.05, -0.42)]; hd = [v(-0.22, 0.04, 0.3), v(0.22, 0.04, 0.3)]; knee = v(0., -0.6, 1.); elbow = v(0., 1., -0.6); head = -0.45; }
        Pose::Duduk | Pose::SalamR | Pose::SalamL => { stand = false; hip = v(0., 0.22, -0.12); fl = [v(-0.1, 0.05, -0.2), v(0.12, 0.05, -0.24)]; knee = v(0., 0., 1.); hd = [v(-0.12, 0.27, 0.16), v(0.12, 0.27, 0.16)]; head = 0.25; if h.pose == Pose::SalamR { hy = 1.1; head = 0. } if h.pose == Pose::SalamL { hy = -1.1; head = 0. } }
        Pose::Wave => { hd[1] = v(0.3 + (s * 3.).sin() * 0.1, 1.55, 0.1); elbow = v(0.4, -1., 0.); }
        Pose::Teach => { hd[1] = v(0.32, 1.25 + (s * 1.3).sin() * 0.12, 0.3); hd[0] = v(-0.18, 0.95, 0.24); elbow = v(0.2, -1., 0.); }
        Pose::Speak => { hd[1] = v(0.3, 1.1 + (s * 1.6).sin() * 0.16, 0.3); hd[0] = v(-0.12, 1.0, 0.24); elbow = v(0., -1., 0.); }
        Pose::Sweep => { lean = 0.35; hd = [v(-0.02 + sn * 0.16, 0.95, 0.36), v(0.12 + sn * 0.2, 0.78, 0.4)]; }
        Pose::Swing => { let t = (s * 3.).sin(); hd[1] = v(0.24, 1.2 + t * 0.4, 0.2 + t * 0.1); elbow = v(0.4, -1., 0.); fl = [v(-0.18, 0.05, -0.1), v(0.18, 0.05, 0.16)]; hip.y = 0.74; }
        Pose::Ready => { hip.y = 0.66; lean = 0.35; fl = [v(-0.2, 0.05, 0.), v(0.2, 0.05, 0.)]; hd = [v(-0.3, 0.82, 0.3), v(0.3, 0.82, 0.3)]; }
        Pose::Dive(k) => { hip.y = 0.74; hd = [v(-0.12, 1.6, 0.1), v(0.12, 1.6, 0.1)]; elbow = v(0.3, 0., 0.); lean = 0.05; let _ = k; }
    }
    if h.pose == Pose::Floor { stand = false; hip = v(0., 0.17, 0.); fl = [v(0.16, 0.06, 0.2), v(-0.16, 0.06, 0.26)]; knee = v(0., 0.2, 1.); hd = [v(-0.2, 0.3, 0.2), v(0.2, 0.3, 0.2)]; lean = 0.08 + breathe * 4.; }
    let k = f.size;
    let roll = if let Pose::Dive(d) = h.pose { d } else { 0. };
    let (sy, cy) = (h.yaw.sin(), h.yaw.cos());
    let w = |q: V3| { let (x, y) = (q.x * roll.cos() + q.y * roll.sin(), q.y * roll.cos() - q.x * roll.sin()); let q = v(x, y.max(0.04), q.z) * k; h.p + v(q.x * cy + q.z * sy, q.y, q.x * sy - q.z * cy) };
    let fwd = w(v(0., 1., 1.)) - w(v(0., 1., 0.));
    let up = v(0., lean.cos(), lean.sin());
    let sh = hip + up * 0.46;
    let bent = (lean * 0.55).min(0.9);
    let cl = CLOTH;
    // badan
    o.limb2(TORSO, w(hip - up * 0.03), w(sh + up * 0.05), 0.185 * k, 0.125 * k, fwd, f.shirt, cl);
    if f.sarung && stand && roll == 0. {
        let spread = (fl[0].z - fl[1].z).abs();
        let c = v((fl[0].x + fl[1].x) / 2., 0.12, (fl[0].z + fl[1].z) / 2.);
        o.limb2(TAPER, w(c), w(hip + v(0., 0.1, 0.)), (0.2 + spread * 0.05) * k, (0.16 + spread * 0.36) * k, fwd, f.pants, 23);
    }
    if !f.sarung && !f.short && stand && roll == 0. && lean < 0.5 { o.limb2(TAPER, w(hip - v(0., 0.13, 0.)), w(hip + v(0., 0.2, 0.02)), 0.178 * k, 0.135 * k, fwd, f.shirt, cl); }
    let _ = cs;
    let kp = |x: f32| if h.pose == Pose::Floor { v(x * 9., 0.25, 0.5) } else { v(x * if stand && !matches!(h.pose, Pose::Ready | Pose::Swing) { 0.06 } else { 0.4 }, 0., 0.) + knee };
    for i in 0..2 {
        let sx = if i == 0 { -1. } else { 1. };
        let a = hip + v(sx * 0.085, 0., 0.);
        let (kn, ft) = ik(a, fl[i] + v(0., 0.03, 0.), 0.385, 0.385, kp(sx));
        if !(f.sarung && stand) {
            let r = if f.sarung { 0.115 } else { 0.085 };
            o.limb(w(a), w(kn), r * k, f.pants, cl);
            if detail > 0 { o.ball(w(kn), r * 0.8 * k, f.pants, cl); }
            let (c, m, r2) = if f.short { (f.skin, SKIN, 0.055) } else { (f.pants, cl, if f.sarung { 0.1 } else { 0.07 }) };
            o.limb(w(kn), w(ft), r2 * k, c, m);
        }
        if detail > 0 { let sole = if h.pose == Pose::Sujud || !stand && h.pose != Pose::Chair && h.pose != Pose::Eat && h.pose != Pose::Read || matches!(h.pose, Pose::Takbir | Pose::Sedekap | Pose::Ruku) { f.skin } else if f.short { [240, 240, 240] } else { [52, 40, 34] };
            let q = w(fl[i] + v(0., 0., 0.05)); o.put(BALLS, (w(v(1., 1., 0.)) - w(v(0., 1., 0.))) * 0.048, v(0., 0.04 * k, 0.), fwd * 0.115, q, sole, SKIN); }
        // lengan
        let s0 = sh + v(sx * 0.175, 0., 0.) - up * 0.035;
        let (el, ha) = ik(s0, hd[i], 0.265, 0.25, elbow + v(sx * 0.35, 0., 0.));
        o.limb(w(s0), w(el), 0.056 * k, f.shirt, cl);
        if detail > 0 { o.ball(w(s0), 0.062 * k, f.shirt, cl); o.ball(w(el), 0.045 * k, if f.short { f.skin } else { f.shirt }, if f.short { SKIN } else { cl }); }
        o.limb(w(el), w(ha), 0.044 * k, if f.short { f.skin } else { f.shirt }, if f.short { SKIN } else { cl });
        o.ball(w(ha), 0.045 * k, f.skin, SKIN);
        if i == 1 && h.pose == Pose::Sweep { let d = w(ha + v(0.05 + sn * 0.2, -0.78, 0.35)); let t = w(ha + v(-0.05, 0.45, -0.15)); o.limb(d, t, 0.016, [170, 130, 80], WOOD); o.limb(d + (t - d) * 0.22, d, 0.05, [190, 160, 90], WOOD); }
        if i == 1 && h.pose == Pose::Swing { let d = w(ha + v(0.05, 0.42, 0.2)); o.limb(w(ha), d, 0.013, [60, 60, 66], METAL); o.put(BALLS, (w(v(1., 1., 0.)) - w(v(0., 1., 0.))) * 0.12, v(0., 0.15, 0.), fwd * 0.012, d, [230, 230, 210], CLOTH); }
    }
    if h.name == "__aku" { return; }
    // kepala: menghadap menurut hy (kiri-kanan) dan head (menunduk)
    let hu = v(0., (lean * 0.8 + head - bent * 0.4).cos(), (lean * 0.8 + head - bent * 0.4).sin());
    let hf0 = v(0., -hu.z, hu.y);
    let hr = v(hy.cos(), hf0.y * 0., -hy.sin());
    let hf = (hf0 * hy.cos() + v(1., 0., 0.) * hy.sin()).norm();
    let neck = sh + up * 0.05;
    let c = neck + hu * 0.19;
    let (wr, wu, wf) = (w(c + hr) - w(c), w(c + hu * 0.5) - w(c), w(c + hf) - w(c));
    let wu = if roll == 0. { wu * 2. } else { (w(c + hu * 0.1) - w(c)) * 10. };
    let at = |x: f32, y: f32, z: f32| w(c) + wr * x + wu * y + wf * z;
    o.limb(w(neck - up * 0.03), w(c), 0.055 * k, f.skin, SKIN);
    o.put(BALLS, wr * 0.108, wu * 0.135, wf * 0.122, w(c), f.skin, SKIN);
    let hair = [28, 24, 24];
    let (hs, hy2) = if f.hat > 0 { (0.96, 0.004) } else { (1., 0.022) };
    o.put(BALLS, wr * 0.113 * hs, wu * 0.125 * hs, wf * 0.118 * hs, at(0., hy2, -0.016), hair, PLAIN);
    if f.hat == 1 { o.put(TAPER, wr * 0.124, wu * 0.1, wf * 0.14, at(0., 0.05, -0.004), [22, 22, 26], CLOTH); }
    if f.hat == 2 { o.put(TAPER, wr * 0.127, wu * 0.088, wf * 0.142, at(0., 0.05, -0.004), [246, 246, 242], CLOTH); }
    if f.hat == 3 { o.put(TAPER, wr * 0.128, wu * 0.085, wf * 0.142, at(0., 0.06, 0.0), [30, 34, 50], CLOTH); o.put(BALLS, wr * 0.1, wu * 0.012, wf * 0.08, at(0., 0.07, 0.13), [24, 26, 36], CLOTH); }
    if detail > 1 {
        let blink = if (s * 0.31).sin() > 0.995 { 0.1 } else { 1. };
        for sx in [-1f32, 1.] {
            o.put(BALLS, wr * 0.023, wu * 0.018 * blink, wf * 0.012, at(sx * 0.04, 0.012, 0.108), [250, 250, 248], PLAIN);
            o.put(BALLS, wr * 0.0125, wu * 0.0145 * blink, wf * 0.008, at(sx * 0.039, 0.011, 0.1175), [38, 24, 18], PLAIN);
            o.put(BALLS, wr * 0.026, wu * 0.005, wf * 0.01, at(sx * 0.041, 0.04, 0.108), hair, PLAIN);
            o.put(BALLS, wr * 0.016, wu * 0.03, wf * 0.02, at(sx * 0.108, 0., 0.), f.skin, SKIN);
        }
        o.put(BALLS, wr * 0.014, wu * 0.02, wf * 0.02, at(0., -0.018, 0.12), f.skin, SKIN);
        let talk = if matches!(h.pose, Pose::Speak | Pose::Teach) { 0.006 + (s * 9.).sin().abs() * 0.008 } else { 0.0055 };
        o.put(BALLS, wr * 0.02, wu * talk, wf * 0.01, at(0., -0.064, 0.1035), [158, 82, 74], PLAIN);
        for sx in [-1f32, 1.] { o.put(BALLS, wr * 0.0125 + wu * (0.007 * sx), wu * 0.0045, wf * 0.008, at(sx * 0.026, -0.058, 0.1005), [150, 78, 70], PLAIN); }
    }
}

pub fn cat(o: &mut Inst, p: V3, yaw: f32, ph: f32, moving: bool) {
    let c = [224, 146, 74];
    let (f, r) = (dir(yaw), dir(yaw + 1.5708));
    let a = |x: f32, y: f32, z: f32| p + r * x + v(0., y, 0.) + f * z;
    o.put(BALLS, r * 0.075, v(0., 0.08, 0.), f * 0.2, a(0., 0.24, 0.), c, CLOTH);
    o.ball(a(0., 0.34, 0.21), 0.075, c, CLOTH);
    for s in [-1f32, 1.] { o.put(CONE, r * 0.028, v(0., -0.07, 0.), f * 0.02, a(s * 0.042, 0.46, 0.2), c, CLOTH); o.ball(a(s * 0.03, 0.355, 0.278), 0.012, [40, 60, 30], PLAIN);
        for z in [-0.13f32, 0.13] { let q = if moving { (ph * 9. + z * 20. + s).sin() * 0.06 } else { 0. }; o.limb(a(s * 0.045, 0.02, z + q), a(s * 0.045, 0.2, z), 0.02, [250, 240, 226], CLOTH); } }
    let t = (ph * 2.).sin() * 0.08; o.limb(a(0., 0.28, -0.18), a(t * 0.5, 0.42, -0.3), 0.022, c, CLOTH); o.limb(a(t * 0.5, 0.42, -0.3), a(t, 0.56, -0.28), 0.018, c, CLOTH);
}
