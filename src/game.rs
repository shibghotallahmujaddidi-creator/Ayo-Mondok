//! Aturan permainan: gerak pemain, misi, sholat berjamaah, penalti, voli, badminton, warga pesantren.
use crate::{math::*, mesh::*, people::*, story::*, world::*};
use mat::*;

#[derive(Default, Clone, Copy)]
pub struct Input { pub mx: f32, pub mz: f32, pub lx: f32, pub ly: f32, pub held: bool, pub edge: bool, pub rel: bool }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode { Title, Walk, Talk, Tidy, Wudu, Pray, Penalty, Rally, End }

struct Walker { p: V3, prev: usize, next: usize, off: V3, yaw: f32, ph: f32, sp: f32, wait: f32, kind: u8 }
struct Kid { p: V3, yaw: f32, ph: f32, sp: f32 }
struct Pen { shot: u32, goals: u32, ball: V3, vel: V3, kz: f32, tz: f32, react: f32, t: f32, state: u8, power: f32, saved: bool }
struct Ral { bad: bool, from: V3, to: V3, t: f32, dur: f32, apex: f32, mine: bool, live: bool, wait: f32, me: u32, opp: u32, op: V3, oy: f32, cd: f32, swing: f32, streak: u32, foe_miss: bool }

const NODES: [(f32, f32); 16] = [(0., 52.), (0., 28.), (0., 3.), (0., -15.), (-26.5, 51.), (-26.5, 8.), (26.5, 51.), (26.5, 8.), (-28.6, 3.), (-28.6, -18.), (-31.6, -31.), (26.5, -4.), (29., -27.5), (50., -28.), (20., -18.), (0., 40.)];
const EDGES: [(usize, usize); 19] = [(0, 15), (15, 1), (1, 2), (2, 3), (0, 4), (0, 6), (4, 5), (6, 7), (5, 2), (7, 2), (5, 8), (8, 9), (9, 10), (9, 3), (3, 14), (14, 11), (7, 11), (12, 13), (14, 12)];
const PRAY: [(&str, &str, Pose); 9] = [
    ("Allahu Akbar", "Takbiratul ihram", Pose::Takbir), ("Allahu Akbar", "Rukuk", Pose::Ruku), ("Sami'allahu liman hamidah", "I'tidal", Pose::Stand),
    ("Allahu Akbar", "Sujud", Pose::Sujud), ("Allahu Akbar", "Duduk di antara dua sujud", Pose::Duduk), ("Allahu Akbar", "Sujud kedua", Pose::Sujud),
    ("Allahu Akbar", "Tasyahud akhir (rakaat lain dipersingkat)", Pose::Duduk), ("Assalamu'alaikum warahmatullah", "Salam ke kanan", Pose::SalamR), ("Assalamu'alaikum warahmatullah", "Salam ke kiri", Pose::SalamL)];
pub const PLACES: [(&str, f32, f32, f32); 9] = [("Gerbang", 0., 67., 0.), ("Asrama", -31.2, 23., -1.2), ("Ruang Kelas", 31.2, 25.3, 1.3), ("Kantin", -31.5, -9.8, -1.5708), ("Masjid", 0., -13., 0.), ("Tempat Wudu", 20., -37.5, 1.5708), ("Lapangan Olahraga", 50., -27.7, 0.9), ("Taman Jejak Sejarah", -32., -28., -0.7), ("Panggung Plaza", -11., -6.5, -1.5708)];

pub struct Game {
    pub w: World, pub inst: Inst, pub u: Vec<f32>, pub inp: Input, pub ui: Vec<String>, pub sfx: Vec<u32>,
    pub mode: Mode, p: V3, vel: V3, yaw: f32, pitch: f32, eye: V3, bob: f32, stepd: f32, time: f32, hour: f32, hour_to: f32, asp: f32,
    pub free: bool, pub mission: usize, step: usize, stars: [u8; 7], good: u32, tot: u32, boards: u8, sport: [bool; 3],
    q: Vec<Dlg>, qi: usize, react: bool, after: u8, prompt: String, target: Option<V3>, tidy: f32,
    me: Pose, imam: Pose, crowd: Pose, pi: usize, pt: f32, called: bool, early: u32,
    pen: Pen, ral: Ral, walkers: Vec<Walker>, kids: Vec<Kid>, fb: V3, fv: V3, fcd: f32,
    hums: Vec<Hum>, rng: Rng, cheer: f32, cat: (V3, f32, f32, V3), hudt: f32, tip: f32, face: Option<V3>,
}

fn hour_dir(h: f32) -> V3 { let a = (h - 5.7) / 12.4 * 3.1416; if h > 18.3 { v(0.45, 0.8, 0.35).norm() } else { v(a.cos(), a.sin().max(0.12), 0.38).norm() } }

impl Game {
    pub fn new() -> Game {
        let w = World::build();
        let mut r = Rng(4242);
        let walkers = (0..15).map(|k| { let e = EDGES[(k * 5 + 1) % 17]; let (a, b) = (NODES[e.0], NODES[e.1]); let t = r.next();
            Walker { p: v(lerp(a.0, b.0, t), 0., lerp(a.1, b.1, t)), prev: e.0, next: e.1, off: v(r.range(-1.3, 1.3), 0., r.range(-1., 1.)), yaw: 0., ph: r.range(0., 6.), sp: r.range(1.05, 1.5), wait: 0., kind: [1, 0, 0, 1, 4][k % 5] } }).collect();
        let kids = (0..8).map(|k| Kid { p: v(41. + k as f32 * 2.4, 0., -20. + (k * 5 % 8) as f32), yaw: 0., ph: k as f32, sp: 0. }).collect();
        Game { w, inst: Inst::default(), u: vec![0.; 160], inp: Input::default(), ui: vec![], sfx: vec![], mode: Mode::Title, p: v(0., 0., 68.), vel: v(0., 0., 0.), yaw: 0., pitch: 0., eye: v(0., 1.42, 0.1), bob: 0., stepd: 0., time: 0., hour: 6.9, hour_to: 6.9, asp: 1.6,
            free: false, mission: 0, step: 0, stars: [0; 7], good: 0, tot: 0, boards: 0, sport: [false; 3], q: vec![], qi: 0, react: false, after: 0, prompt: String::new(), target: None, tidy: 0.,
            me: Pose::Stand, imam: Pose::Stand, crowd: Pose::Stand, pi: 0, pt: 0., called: false, early: 0,
            pen: Pen { shot: 0, goals: 0, ball: v(55.7, 0.12, -16.), vel: v(0., 0., 0.), kz: -16., tz: -16., react: 0., t: 0., state: 0, power: 0., saved: false },
            ral: Ral { bad: false, from: v(0., 0., 0.), to: v(0., 0., 0.), t: 0., dur: 1., apex: 2., mine: true, live: false, wait: 1., me: 0, opp: 0, op: v(42., 0., -45.), oy: 0., cd: 0., swing: 0., streak: 0, foe_miss: false },
            walkers, kids, fb: v(50., 0.12, -16.), fv: v(3., 0., 1.), fcd: 0., hums: vec![], rng: r, cheer: 0., cat: (v(-8., 0., 12.), 0., 3., v(-8., 0., 12.)), hudt: 0., tip: 0., face: None }
    }
    fn say(&mut self, s: String) { self.ui.push(s) }
    fn toast(&mut self, s: &str) { self.ui.push(format!("toast|{s}")) }
    fn snd(&mut self, i: u32) { self.sfx.push(i) }
    pub fn set_star(&mut self, i: usize, n: u8) { if i < 7 { self.stars[i] = n.min(3) } }
    pub fn aspect(&mut self, a: f32) { self.asp = a }

    pub fn start(&mut self, free: bool, m: usize) {
        self.free = free; self.stars = [0; 7]; self.vel = v(0., 0., 0.); self.pitch = 0.;
        self.say("close".into()); self.say("hud|".into());
        if free { self.mode = Mode::Walk; self.mission = 99; self.p = v(0., 0., 58.); self.yaw = 0.; self.hour_to = 8.5; self.hour = 8.5; self.toast("Jelajah bebas. Datangi tempat mana saja!"); self.say("mission|0|Jelajah Bebas|Keliling pondok sesukamu. Buka menu untuk pindah tempat.".into()); }
        else { self.p = v(0., 0., 68.); self.yaw = 0.; self.begin(m.min(6)); if m > 0 && m < 7 { let k = [0usize, 0, 1, 2, 3, 4, 5][m]; let _ = k; let s = [(0., 68.), (-26.5, 40.), (-24., 26.), (24., 20.), (-26., -3.), (3., -17.), (26., -4.)][m]; self.p = v(s.0, 0., s.1); self.yaw = yaw_to(self.p, self.goal()); } self.hour = self.hour_to; }
    }
    fn begin(&mut self, m: usize) {
        self.mission = m; self.step = 0; self.good = 0; self.tot = 0; self.mode = Mode::Walk; self.sport = [false; 3]; self.hour_to = HOURS[m];
        self.say(format!("mission|{}|{}|{}", m + 1, MISSIONS[m].0, MISSIONS[m].1));
        if m == 2 { self.snd(4) } if m == 4 { self.snd(8); self.toast("Beduk berbunyi, waktu Dzuhur tiba") }
    }
    fn finish(&mut self) {
        self.mode = Mode::Walk; self.me = Pose::Stand; self.say("hud|".into()); self.say("btn|".into());
        if self.free { self.snd(5); self.toast("Seru, kan? Lanjut jelajah lagi!"); return }
        let r = if self.tot == 0 { 1. } else { self.good as f32 / self.tot as f32 };
        let s = if r > 0.99 { 3 } else if r >= 0.5 { 2 } else { 1 };
        self.stars[self.mission] = s; self.snd(5);
        self.say(format!("star|{}|{}", s, MISSIONS[self.mission].0));
        if self.mission == 6 { self.mode = Mode::End; self.cheer = 8.; let t: u32 = self.stars.iter().map(|x| *x as u32).sum(); self.say(format!("cert|{}|{}", t, self.boards.count_ones())); }
        else { let m = self.mission + 1; self.begin(m); }
    }
    pub fn resume_free(&mut self) { self.mode = Mode::Walk; self.free = true; self.mission = 99; self.say("mission|0|Jelajah Bebas|Keliling pondok sesukamu. Buka menu untuk pindah tempat.".into()); self.hour_to = 19.9; }
    pub fn set_hour(&mut self, h: f32) { if self.free { self.hour_to = h } }
    pub fn teleport(&mut self, i: usize) {
        if !matches!(self.mode, Mode::Walk) { return }
        let (_, x, z, y) = PLACES[i.min(8)]; self.p = v(x, 0., z); self.yaw = y; self.pitch = 0.; self.vel = v(0., 0., 0.); self.p.y = self.ground(self.p); self.snd(10);
    }
    fn talk(&mut self, d: &[Dlg], after: u8) { self.q = d.to_vec(); self.qi = 0; self.after = after; self.react = false; self.mode = Mode::Talk; self.vel = v(0., 0., 0.); self.snd(10); self.show(); }
    fn show(&mut self) {
        let d = self.q[self.qi].clone();
        let mut s = format!("dlg|{}|{}", d.who, d.text);
        for o in d.opts { s.push('|'); s.push_str(o.0); }
        self.say(s);
    }
    pub fn choice(&mut self, i: usize) {
        if self.mode == Mode::Wudu { // i = jumlah salah urutan
            self.tot += 1; if i <= 1 { self.good += 1 } self.step = 1; self.snd(5);
            self.talk(AFTER_WUDU, 5); return }
        if self.mode != Mode::Talk { return }
        let d = self.q[self.qi].clone();
        if !d.opts.is_empty() && !self.react {
            let o = d.opts[i.min(d.opts.len() - 1)];
            self.tot += 1; if o.1 { self.good += 1; self.snd(5) } else { self.snd(11) }
            if self.after == 12 { self.snd(9); self.cheer = 3.; }
            self.react = true; self.say(format!("dlg|{}|{}", d.who, o.2)); return;
        }
        self.react = false; self.qi += 1; self.snd(10);
        if self.qi < self.q.len() { self.show(); return }
        self.say("close".into()); self.mode = Mode::Walk;
        match self.after {
            1 | 3 | 4 | 7 | 11 | 12 => { if self.after == 3 { self.p = v(34.9, 0.3, 28.2); } self.me = Pose::Stand; self.finish() }
            2 => self.finish(),
            5 => { if !self.free { self.say("mission|5|Wudu dan Sholat Dzuhur|Isi shaf kedua di dalam masjid".into()) } }
            6 => { self.mode = Mode::Pray; self.pi = 0; self.pt = 2.2; self.called = false; self.early = 0; self.me = Pose::Stand; self.imam = Pose::Stand; self.crowd = Pose::Stand; self.say("hud|Bersiap. Tunggu imam bertakbir".into()); }
            8 => { self.mode = Mode::Penalty; self.pen.shot = 0; self.pen.goals = 0; self.reset_pen(); self.p = v(54.3, 0., -16.); self.yaw = 1.5708; self.pitch = 0.; self.snd(3); }
            9 | 10 => { let b = self.after == 10; self.mode = Mode::Rally; self.p = if b { v(58., 0., -36.) } else { v(42., 0., -35.) }; self.yaw = 0.; self.pitch = 0.05;
                self.ral.bad = b; self.ral.me = 0; self.ral.opp = 0; self.ral.live = false; self.ral.wait = 1.4; self.ral.op = if b { v(58., 0., -44.) } else { v(42., 0., -45.) }; self.ral.streak = 0; self.snd(3); self.rhud(); }
            _ => {}
        }
    }
    fn reset_pen(&mut self) { self.pen.ball = v(55.7, 0.12, -16.); self.pen.vel = v(0., 0., 0.); self.pen.state = 0; self.pen.power = 0.; self.pen.t = 0.; self.pen.saved = false; self.pen.tz = -16.;
        let s = format!("hud|Tendangan {} dari 5   Gol: {}", self.pen.shot + 1, self.pen.goals); self.say(s); self.say("btn|Tahan lalu lepas".into()); }
    fn rhud(&mut self) { let r = &self.ral; let s = if r.bad { format!("hud|Kamu {} : {} Dimas", r.me, r.opp) } else { format!("hud|Passing: {} dari 6   Lolos: {}", r.me, r.opp) }; self.say(s); self.say(format!("btn|{}", if self.ral.bad { "Pukul" } else { "Passing" })); }
    fn sport_end(&mut self, k: usize, ok: bool) {
        self.sport[k] = true; self.tot += 1; if ok { self.good += 1 } self.mode = Mode::Walk; self.say("btn|".into()); self.say("hud|".into()); self.say("bar|0".into()); self.snd(5);
        if self.free { return }
        let n = self.sport.iter().filter(|x| **x).count();
        if n == 3 { self.talk(SPORT_DONE, 11) } else { self.say(format!("mission|6|Olahraga Sore|{} dari 3 lapangan selesai. Lanjut ke lapangan berikutnya!", n)) }
    }

    fn ground(&self, p: V3) -> f32 { self.w.floors.iter().filter(|(r, _)| p.x > r[0] && p.x < r[2] && p.z > r[1] && p.z < r[3]).fold(0., |a: f32, f| a.max(f.1)) }
    fn push_out(&self, p: &mut V3, r: f32) {
        for _ in 0..2 { for c in &self.w.col {
            let (nx, nz) = (p.x.clamp(c[0], c[2]), p.z.clamp(c[1], c[3]));
            let (dx, dz) = (p.x - nx, p.z - nz);
            let d2 = dx * dx + dz * dz;
            if d2 < r * r { if d2 > 1e-8 { let d = d2.sqrt(); p.x = nx + dx / d * r; p.z = nz + dz / d * r; }
                else { let e = [(p.x - c[0], 0), (c[2] - p.x, 1), (p.z - c[1], 2), (c[3] - p.z, 3)]; let m = e.iter().min_by(|a, b| a.0.partial_cmp(&b.0).unwrap()).unwrap().1;
                    match m { 0 => p.x = c[0] - r, 1 => p.x = c[2] + r, 2 => p.z = c[1] - r, _ => p.z = c[3] + r } } }
        } }
    }
    fn captain(k: usize) -> V3 { [v(47.5, 0., -27.2), v(43.2, 0., -29.9), v(58.8, 0., -30.6)][k] }
    /// Titik tujuan misi saat ini
    fn goal(&self) -> V3 {
        match (self.mission, self.step) {
            (0, _) => v(1.7, 0., 57.), (1, 0) => BED, (1, _) => v(-37.2, 0.3, 28.6), (2, _) => SEAT, (3, _) => v(-42.0, 0.15, -13.), (4, 0) => v(22.4, 0.1, -37.5), (4, _) => v(0., 0.62, -45.9),
            (5, _) => { let mut b = v(50., 0., -27.); let mut d = 1e9; for k in 0..3 { if !self.sport[k] { let c = Self::captain(k); let l = (c - self.p).len(); if l < d { d = l; b = c } } } b }
            (6, _) => v(-23.2, 0.8, -4.1), _ => v(0., 0., 0.) }
    }
    /// (nomor, posisi, jangkauan, tulisan)
    fn spots(&self) -> Vec<(u32, V3, f32, &'static str)> {
        let mut o: Vec<(u32, V3, f32, &'static str)> = vec![];
        let m = self.mission; let fr = self.free;
        if m == 0 { o.push((1, v(1.7, 0., 57.), 2.8, "Salami Kak Farhan")); }
        if m == 1 && self.step == 0 { o.push((2, BED, 1.9, "Rapikan kasur dan koper")); }
        if m == 1 && self.step == 1 { o.push((3, v(-37.2, 0.3, 28.6), 2.6, "Kenalan dengan Zaki")); }
        if m == 2 || fr { o.push((4, SEAT, 1.7, "Duduk dan belajar")); }
        if m == 3 || fr { o.push((5, v(-42., 0.15, -13.), 1.9, "Jajan di sini")); }
        if (m == 4 && self.step == 0) || fr { o.push((6, v(22.4, 0.1, -37.5), 2.2, "Berwudu")); }
        if (m == 4 && self.step == 1) || fr { o.push((7, v(0., 0.62, -45.9), 1.8, "Isi shaf")); }
        for k in 0..3 { if (m == 5 && !self.sport[k]) || fr { o.push((8 + k as u32, Self::captain(k), 2.4, ["Main futsal", "Main voli", "Main badminton"][k])); } }
        if m == 6 || fr { o.push((11, v(-23.2, 0.8, -4.1), 1.7, "Mulai berpidato")); }
        for (k, b) in BOARDS.iter().enumerate() { let c = v(b.0, 0., b.1); let n = (v(-46., 0., -38.) - c).norm(); o.push((20 + k as u32, c + n * 1.3, 2., "Baca papan sejarah")); }
        o.push((30, v(9.3, 0., 59.), 2.2, "Sapa Pak Satpam"));
        o
    }
    fn act(&mut self, id: u32) {
        let far = self.hums.iter().find(|h| h.name == match id { 1 => "Farhan", 3 => "Zaki", 30 => "Satpam", 8 => "Rafi", 9 => "Ilham", 10 => "Dimas", _ => "-" }).map(|h| h.p);
        self.face = match id { 5 => Some(v(-44.7, 0., -13.)), i if i >= 100 => self.hums.get(i as usize - 100).map(|h| h.p), _ => far };
        match id {
            1 => self.talk(GATE, 1),
            2 => { self.mode = Mode::Tidy; self.tidy = 0.; self.say("btn|Tahan".into()); }
            3 => self.talk(ROOM, 2),
            4 => { self.p = SEAT; self.yaw = 0.; self.pitch = 0.05; self.me = Pose::Chair; self.talk(LESSON, 3) }
            5 => self.talk(SHOP, 4),
            6 => { self.mode = Mode::Wudu; self.yaw = 1.5708; self.pitch = -0.35; self.snd(7); self.say(format!("order|Urutkan gerakan wudu|{}", WUDU.join("|"))); }
            7 => { self.p = v(0., 0.62, -45.9); self.yaw = 0.; self.pitch = -0.1; self.talk(BEFORE_SHOLAT, 6) }
            8 => self.talk(FUTSAL, 8), 9 => self.talk(VOLI, 9), 10 => self.talk(BADMINTON, 10),
            11 => { self.p = v(-23.1, 0.8, -4.1); self.yaw = 1.5708; self.pitch = -0.04; self.me = Pose::Speak; self.talk(STAGE, 12) }
            20..=24 => { let k = (id - 20) as usize; let new = self.boards & (1 << k) == 0; self.boards |= 1 << k; self.vel = v(0., 0., 0.); if new { self.snd(5) } let n = self.boards.count_ones(); self.say(format!("board|{}|{}|{}", HISTORY[k].0, HISTORY[k].1, n)); }
            30 => self.talk(GUARD, 0),
            _ => { let k = (id as usize - 100) % GREET.len(); let nm = ["Fahmi", "Akbar", "Yusuf", "Hilmi", "Naufal", "Raihan", "Salman", "Ibnu", "Fikri", "Hamzah"][(id as usize) % 10]; self.q = vec![Dlg { who: nm, text: GREET[k], opts: &[] }]; self.qi = 0; self.after = 0; self.react = false; self.mode = Mode::Talk; self.vel = v(0., 0., 0.); self.snd(10); self.show(); }
        }
    }

    pub fn frame(&mut self, dt: f32) {
        let dt = dt.clamp(0., 0.05); self.time += dt; self.cheer = (self.cheer - dt).max(0.); self.tip -= dt;
        let dh = self.hour_to - self.hour; self.hour += dh.clamp(-dt * 0.55, dt * 0.55);
        let inp = self.inp;
        let t = self.time;
        self.people(dt);
        // melihat
        if self.mode == Mode::Talk { if let Some(f) = self.face { let k = 1. - (-dt * 6.).exp(); self.yaw += ang(yaw_to(self.p, f) - self.yaw) * k; self.pitch = lerp(self.pitch, -0.12, k); let d = (self.p - f).flat(); if d.len() < 1.5 && d.len() > 0.05 { let mut q = self.p + d.norm() * (dt * 1.2); self.push_out(&mut q, 0.28); self.p = v(q.x, self.p.y, q.z); } } }
        if !matches!(self.mode, Mode::Title | Mode::Pray | Mode::End) { self.yaw += inp.lx; self.pitch = (self.pitch - inp.ly).clamp(-1.35, 1.25); }
        let can = matches!(self.mode, Mode::Walk | Mode::Rally);
        if can {
            let (f, r) = (dir(self.yaw), dir(self.yaw + 1.5708));
            let mut want = f * inp.mz + r * inp.mx; let l = want.len(); if l > 1. { want = want * (1. / l) }
            let mut sp = 4.6; if self.mode == Mode::Rally { sp = 4.4 }
            let mut want = want * sp;
            if self.mode == Mode::Rally && self.ral.live && self.ral.mine { let d = (self.ral.to - self.p).flat(); if d.len() > 0.5 { want = want + d.norm() * 1.5 } }
            self.vel = self.vel + (want - self.vel) * (1. - (-dt * 10.).exp());
            self.p = self.p + self.vel * dt;
            let mut q = self.p; self.push_out(&mut q, 0.28);
            for h in &self.hums { let d = (q - h.p).flat(); let l = d.len(); if l < 0.5 && l > 0.01 && (h.p.y - self.p.y).abs() < 0.7 { q = q + d * ((0.5 - l) / l) } }
            q.x = q.x.clamp(-69., 69.); q.z = q.z.clamp(-61., 73.);
            if self.mode == Mode::Rally { if self.ral.bad { q.x = q.x.clamp(55.2, 60.8); q.z = q.z.clamp(-39.4, -33.) } else { q.x = q.x.clamp(38., 46.); q.z = q.z.clamp(-39.4, -31.) } }
            let g = self.ground(q); self.p = v(q.x, lerp(self.p.y, g, 1. - (-dt * 12.).exp()), q.z);
            let s = self.vel.len(); self.bob += s * dt * 1.75; self.stepd += s * dt; if self.stepd > 1.75 { self.stepd = 0.; self.snd(0) }
            self.me = if s > 0.5 { Pose::Walk } else { Pose::Stand };
        }
        // interaksi
        self.target = None;
        let mut pr = String::new();
        if self.mode == Mode::Walk {
            if self.mission < 7 { self.target = Some(self.goal()) }
            let mut best: Option<(u32, &'static str)> = None; let mut bd = 9.;
            for (id, p, r, s) in self.spots() { let d = (p - self.p).flat().len() / r; if d < 1. && d < bd { bd = d; best = Some((id, s)) } }
            if best.is_none() { let f = dir(self.yaw); for (k, h) in self.hums.iter().enumerate() { if h.name != "" || matches!(h.pose, Pose::Run) { continue } let d = (h.p - self.p).flat(); let l = d.len(); if l < 1.9 && l < bd && d.norm().dot(f) > 0.6 && (h.p.y - self.p.y).abs() < 0.8 { bd = l; best = Some((100 + k as u32, "Sapa santri")) } } }
            if let Some((id, s)) = best { pr = s.into(); if inp.edge { self.act(id) } }
        }
        if pr != self.prompt { self.prompt = pr.clone(); self.say(format!("prompt|{pr}")); }
        match self.mode {
            Mode::Tidy => { if inp.held { self.tidy += dt * 0.5 } self.say(format!("bar|{:.2}", self.tidy)); self.pitch = lerp(self.pitch, -0.5, dt * 3.); let y = yaw_to(self.p, v(-35.4, 0., 31.)); self.yaw += ang(y - self.yaw) * dt * 4.;
                if self.tidy >= 1. { self.say("bar|0".into()); self.say("btn|".into()); self.step = 1; self.mode = Mode::Walk; self.snd(5); self.toast("Kasur rapi! Ada teman yang menyapamu"); self.say("mission|2|Kenalan di Asrama|Kenalan dengan Zaki, teman sekamarmu".into()); } }
            Mode::Pray => self.pray(dt), Mode::Penalty => self.penalty(dt), Mode::Rally => self.rally(dt), _ => {}
        }
        if matches!(self.mode, Mode::Walk) && self.ral.bad { self.ral.swing = 0. }
        // jam di layar
        self.hudt -= dt; if self.hudt < 0. { self.hudt = 0.4; let h = self.hour; let (a, b) = (h as u32, ((h.fract() * 60.) as u32 / 5) * 5); self.say(format!("time|{:02}.{:02}", a, b)); }
        self.render(t);
        self.inp.edge = false; self.inp.rel = false; self.inp.lx = 0.; self.inp.ly = 0.;
    }

    fn pray(&mut self, dt: f32) {
        self.pt -= dt;
        if self.pi >= PRAY.len() { if self.pt < 0. { self.tot += 1; if self.early == 0 { self.good += 1 } self.me = Pose::Duduk; self.say("hud|".into()); self.say("btn|".into()); self.imam = Pose::Duduk; self.crowd = Pose::Duduk; self.talk(AFTER_SHOLAT, 7); } return }
        let (call, name, pose) = PRAY[self.pi];
        if !self.called {
            if self.inp.edge { self.early += 1; self.snd(11); self.toast("Sabar, tunggu imam dulu") }
            if self.pi == 1 && self.pt < 2.4 && self.imam == Pose::Takbir { self.imam = Pose::Sedekap; self.crowd = Pose::Sedekap; self.me = Pose::Sedekap; self.say("hud|Imam membaca Al-Fatihah dengan pelan".into()); }
            if self.pt < 0. { self.called = true; self.imam = pose; self.pt = 0.7; self.say(format!("hud|Imam: {call}")); self.say(format!("btn|{}", name.split(" (").next().unwrap())); self.say(format!("prompt|Ikuti imam: {name}")); }
        } else {
            if self.pt < 0. { self.crowd = pose }
            if self.inp.edge { self.me = pose; self.crowd = pose; self.called = false; self.pi += 1; self.snd(0); self.pt = if self.pi == 1 { 3.6 } else { 2.1 }; self.say(format!("hud|{name}")); self.say("btn|".into()); self.say("prompt|".into()); self.prompt.clear(); }
        }
    }

    fn penalty(&mut self, dt: f32) {
        let inp = self.inp; let f = self.look();
        let pn = &mut self.pen; pn.t += dt;
        let (mut ui, mut sf): (Vec<String>, Vec<u32>) = (vec![], vec![]);
        match pn.state {
            0 => { pn.kz = -16. + (pn.t * 1.7).sin() * 0.6; if inp.held { pn.power = (pn.power + dt * 0.8).min(1.) } ui.push(format!("bar|{:.2}", pn.power));
                if inp.rel && pn.power > 0.05 {
                    let sp = 8.5 + 8.5 * pn.power; let e = self.p + v(0., 1.42, 0.);
                    let k = (63.75 - e.x) / f.x.max(0.25); let mut tg = e + f * k; tg.y = tg.y.clamp(0.15, 5.);
                    if pn.power > 0.93 { tg = tg + v(0., self.rng.range(0.1, 1.2), self.rng.range(-0.9, 0.9)) }
                    let d = tg - pn.ball; let t = d.len() / sp; pn.vel = d * (1. / t) + v(0., 4.9 * t, 0.); pn.state = 1; pn.t = 0.; pn.react = self.rng.range(0.2, 0.32); pn.tz = tg.z + self.rng.range(-0.35, 0.35); sf.push(1); ui.push("bar|0".into()); } }
            1 => { pn.vel.y -= 9.8 * dt; pn.ball = pn.ball + pn.vel * dt; if pn.ball.y < 0.12 { pn.ball.y = 0.12; pn.vel.y = pn.vel.y.abs() * 0.5; }
                if pn.t > pn.react { let d = (pn.tz.clamp(-17.9, -14.1) - pn.kz).clamp(-2.7 * dt, 2.7 * dt); pn.kz += d; }
                let b = pn.ball;
                if !pn.saved && b.x > 62.9 && b.x < 63.5 && (b.z - pn.kz).abs() < 0.62 && b.y < 1.95 { pn.saved = true; pn.vel = v(-4., 2.5, (b.z - pn.kz) * 3.); pn.state = 2; pn.t = 0.; sf.push(1); ui.push("toast|Ditangkis kiper!".into()); }
                else if b.x > 63.75 { let ok = b.z > -17.95 && b.z < -14.05 && b.y < 2.05; pn.state = 2; pn.t = 0.; if ok { pn.goals += 1; pn.vel = pn.vel * 0.12; self.cheer = 2.5; sf.push(2); ui.push("toast|GOOOL!".into()); } else { sf.push(11); ui.push("toast|Meleset! Coba lagi".into()); } }
                else if pn.t > 3. { pn.state = 2; pn.t = 0.; ui.push("toast|Kurang tenaga!".into()) } }
            _ => { pn.vel.y -= 9.8 * dt; pn.ball = pn.ball + pn.vel * dt; if pn.ball.y < 0.12 { pn.ball.y = 0.12; pn.vel = v(pn.vel.x * 0.9, pn.vel.y.abs() * 0.4, pn.vel.z * 0.9); } if pn.ball.x > 64.6 { pn.ball.x = 64.6 }
                if pn.t > 1.7 { pn.shot += 1; if pn.shot >= 5 { let g = pn.goals; self.ui.append(&mut ui); self.toast(&format!("Selesai! {} gol dari 5 tendangan", g)); self.pen.ball = v(55.7, 0.12, -16.); self.p = v(50., 0., -27.4); self.sport_end(0, g >= 2); return } self.reset_pen(); } }
        }
        self.ui.append(&mut ui); self.sfx.append(&mut sf);
    }

    fn serve(&mut self) {
        let b = self.ral.bad; let from = self.ral.op + v(0., if b { 2. } else { 1.6 }, 0.3);
        self.fly(from, true);
        let _ = b;
    }
    fn fly(&mut self, from: V3, mine: bool) {
        let b = self.ral.bad; let (cx, w) = if b { (58., 2.4) } else { (42., 3.6) };
        let r = &mut self.rng;
        let to = if mine { let z = if b { r.range(-38., -34.4) } else { r.range(-38.2, -33.5) }; let x = (self.p.x + r.range(-2.4, 2.4)).clamp(cx - w, cx + w); v(x, if b { 1.55 } else { 1.05 }, z) }
            else { v(cx + r.range(-w, w), if b { 1.7 } else { 1.7 }, if b { r.range(-45.5, -41.8) } else { r.range(-47.5, -42.) }) };
        let q = &mut self.ral; q.from = from; q.to = to; q.t = 0.; q.mine = mine; q.live = true; q.dur = if b { if mine { 1.75 - q.streak as f32 * 0.04 } else { 1.25 } } else if mine { 2.15 } else { 1.7 }.max(1.1); q.apex = if b { 2.3 } else { 3. };
        if !mine { let hard = if b { 0.42 } else { 0.0 }; q.foe_miss = self.rng.next() < hard; }
    }
    fn rally(&mut self, dt: f32) {
        self.ral.cd -= dt; self.ral.swing = (self.ral.swing - dt * 3.).max(0.);
        if !self.ral.live { self.ral.wait -= dt; if self.ral.wait < 0. { self.snd(if self.ral.bad { 6 } else { 1 }); self.serve() } return }
        self.ral.t += dt;
        let left = self.ral.dur - self.ral.t; let b = self.ral.bad;
        // lawan mengejar bola
        let tgt = if self.ral.mine { v(if b { 58. } else { 42. }, 0., if b { -43.6 } else { -44.6 }) } else { self.ral.to.flat() };
        let d = (tgt - self.ral.op).flat(); let l = d.len(); if l > 0.15 { let s = (4.2 * dt).min(l); self.ral.op = self.ral.op + d.norm() * s; self.ral.oy += 8. * dt }
        let mut over = false;
        if self.ral.mine {
            if self.inp.edge && self.ral.cd < 0. {
                self.ral.swing = 1.; let near = (self.ral.to - self.p).flat().len() < 1.7;
                if left < 0.42 && near { let perfect = left.abs() < 0.17; self.snd(if b { 6 } else { 1 }); self.toast(if perfect { "Sempurna!" } else { "Bagus!" }); let from = self.ball_pos(); self.ral.streak += 1; if !b { self.ral.me += 1; self.rhud() } self.fly(from, false); if perfect && b { self.ral.foe_miss |= self.rng.next() < 0.3 } }
                else { self.ral.cd = 0.3; let s = if !near { "Dekati lingkaran kuning dulu" } else { "Terlalu cepat" }; if self.tip < 0. { self.tip = 1.; self.toast(s) } }
            } else if left < -0.16 { self.ral.opp += 1; self.snd(11); self.toast("Luput! Ayo coba lagi"); over = true }
        } else if left < 0. {
            if self.ral.foe_miss { self.ral.me += 1; self.snd(2); self.cheer = 1.5; self.toast("Poin untukmu!"); over = true } else { self.snd(if b { 6 } else { 1 }); let f = self.ball_pos(); self.fly(f, true) }
        }
        if over { self.ral.live = false; self.ral.wait = 1.3; self.ral.streak = 0; self.rhud() }
        let (me, op) = (self.ral.me, self.ral.opp);
        let end = if b { me >= 5 || op >= 5 } else { me >= 6 || op >= 5 };
        if end { let ok = if b { me >= 5 } else { me >= 6 }; self.ral.live = false; if ok { self.cheer = 3.; self.snd(2) } self.toast(if ok { if b { "Kamu menang! Salaman dulu, ya" } else { "Target tercapai! Tim kompak!" } } else { "Permainan bagus! Yang penting sportif" }); self.p = if b { v(58., 0., -31.6) } else { v(42., 0., -30.4) }; self.sport_end(if b { 2 } else { 1 }, ok) }
    }
    fn ball_pos(&self) -> V3 { let r = &self.ral; let s = (r.t / r.dur).clamp(0., 1.1); r.from.lerp(r.to, s) + v(0., 4. * r.apex * s * (1. - s), 0.) }
    fn look(&self) -> V3 { let f = dir(self.yaw); f * self.pitch.cos() + v(0., self.pitch.sin(), 0.) }

    // ------------------------------------------------ warga
    fn people(&mut self, dt: f32) {
        let t = self.time; let mut h: Vec<Hum> = Vec::with_capacity(90);
        let m = self.mission; let pl = self.p;
        let night = m == 6 || self.mode == Mode::End || (self.free && self.hour > 18.5);
        let pray = self.mode == Mode::Pray || (m == 4 && self.step == 1) || (self.free && self.mode != Mode::Pray && self.hour > 11.6 && self.hour < 13.);
        let sport = self.mode == Mode::Penalty;
        let mut add = |p: V3, yaw: f32, kind: u8, seed: usize, pose: Pose, name: &'static str| {
            let mut look = 0.; let d = (pl - p).flat(); if d.len() < 5. && matches!(pose, Pose::Stand | Pose::Wave | Pose::Eat | Pose::Floor | Pose::Speak) { let a = ang(yaw_to(p, pl) - yaw); if a.abs() < 1.5 { look = a.clamp(-1., 1.) } }
            h.push(Hum { p, yaw, fit: fit(kind, seed), pose, ph: t * 2. + seed as f32 * 1.7, name, look }) };
        // tokoh utama
        let far = [v(1.7, 0., 57.), v(-29., 0., 21.), v(29.2, 0., 21.), v(-29.2, 0.15, -3.), v(3.4, 0.62, -30.), v(47., 0., -28.8), v(-19.6, 0., -8.6)];
        let fp = if self.free || m > 6 { v(1.7, 0., 57.) } else { far[m] };
        add(fp, yaw_to(fp, pl), 7, 1, if (pl - fp).len() < 14. && (pl - fp).len() > 3. { Pose::Wave } else { Pose::Stand }, "Farhan");
        let zk = match m { 3 => v(-41.6, 0.15, -10.4), 2 => v(0., 0., -90.), _ => v(-37.2, 0.3, 28.6) }; add(zk, yaw_to(zk, pl), if m == 1 { 0 } else { 1 }, 6, if m == 1 && self.step == 1 { Pose::Wave } else { Pose::Stand }, "Zaki");
        add(v(9.3, 0., 59.), if (pl - v(9.3, 0., 59.)).len() < 6. { yaw_to(v(9.3, 0., 59.), pl) } else { 3.5 }, 5, 2, Pose::Stand, "Satpam");
        // kelas
        let class = self.hour > 6.8 && self.hour < 15.2;
        if class { for k in 0..5 { let zn = 8. + k as f32 * 8.; add(v(if k == 2 { 33.6 } else { 35. } + (t * 0.25 + k as f32).sin() * 0.9, 0.3, zn + 1.2), 3.14 + (t * 0.4 + k as f32).sin() * 0.4, 4, k + 3, Pose::Teach, "Ustadz");
            for r in 0..3 { for c in 0..3 { if k == 2 && r < 2 && c == 1 { continue } if (r * 3 + c + k * 2) % 5 == 4 && k != 2 { continue } if k != 2 && r == 2 { continue }
                add(v(35.1 + c as f32 * 2., 0.3, zn + 3.3 + r as f32 * 1.6 + 0.55), 0., 1, r * 3 + c + k, if (r + c + k) % 2 == 0 { Pose::Read } else { Pose::Chair }, "Murid"); } } } }
        // asrama
        add(v(-34.6, 0.3, 12.5), 1.2, 0, 11, Pose::Floor, ""); add(v(-34.2, 0.3, 14.), 2.8, 0, 12, Pose::Floor, ""); add(v(-31., 0.3, 38.), 1.57, 0, 13, Pose::Stand, "");
        let mut add = |p: V3, yaw: f32, kind: u8, seed: usize, pose: Pose, name: &'static str| {
            let mut look = 0.; let d = (pl - p).flat(); if d.len() < 5. && matches!(pose, Pose::Stand | Pose::Eat | Pose::Floor) { let a = ang(yaw_to(p, pl) - yaw); if a.abs() < 1.5 { look = a.clamp(-1., 1.) } }
            h.push(Hum { p, yaw, fit: fit(kind, seed), pose, ph: t * 2. + seed as f32 * 1.7, name, look }) };
        // kantin
        for k in 0..3 { add(v(-44.7, 0.15, -13. + k as f32 * 5.4), 1.57, 6, k + 5, Pose::Stand, "Mang Udin"); }
        if !night && !pray { for (k, (x, z)) in TABLES.iter().enumerate() { for q in 0..2 { if (k + q) % 3 == 2 { continue } let s = if q == 0 { -1. } else { 1. }; add(v(x + s * 0.75, 0.15, z + if k % 2 == 0 { 0.55 } else { -0.55 }), if q == 0 { 1.57 } else { -1.57 }, (k % 2) as u8, k * 2 + q, Pose::Eat, "Makan"); } }
            add(v(-41.9, 0.15, -7.2), -1.57, 1, 22, Pose::Stand, ""); add(v(-41.8, 0.15, -2.6), -1.57, 0, 23, Pose::Stand, ""); }
        // masjid
        if pray { let ip = if self.mode == Mode::Pray { self.imam } else { Pose::Floor }; let cp = if self.mode == Mode::Pray { self.crowd } else { Pose::Floor };
            add(v(0., 0.62, -49.6), 0., 4, 9, ip, "Imam");
            for r in 0..4 { for c in -7i32..=7 { if r == 1 && c == 0 { continue } if r == 3 && c.abs() > 4 { continue } add(v(c as f32 * 0.78, 0.62, -47.6 + r as f32 * 1.7), 0., if (c + r * 3) % 11 == 0 { 4 } else { 0 }, (c + 9) as usize + r as usize * 5, cp, "Jamaah"); } } }
        else { for (k, (x, z)) in [(-4f32, -35f32), (-5.2, -36.2), (-2.8, -36.4), (5., -44.), (8., -36.)].iter().enumerate() { add(v(*x, 0.62, *z), [1.2, 0.3, 5.2, 0., 0.][k], 0, k + 30, Pose::Floor, ""); } }
        // penyapu dan pembaca di taman
        if !night { add(v(12. + (t * 0.1).sin() * 2., 0., 8.), 1.2 + (t * 0.1).sin(), 0, 17, Pose::Sweep, ""); add(v(-9., 0.02, 5.3), 3.14, 1, 19, Pose::Read, "Baca"); add(v(8.4, 0.02, 5.3), 3.14, 0, 20, Pose::Chair, "Duduk"); }
        // lapangan
        let caps = [("Rafi", 2u8), ("Ilham", 3), ("Dimas", 3)];
        for k in 0..3 { if (sport && k == 0) || (self.mode == Mode::Rally && (k == 1) != self.ral.bad && k > 0) { continue } let c = Self::captain(k); add(c, yaw_to(c, pl), caps[k].1, 40 + k, if m == 5 && !self.sport[k] && (pl - c).len() < 16. && (pl - c).len() > 3. { Pose::Wave } else { Pose::Stand }, caps[k].0); }
        if sport { let pn = &self.pen; let dive = if pn.state >= 1 && pn.t > pn.react || pn.state == 2 { let s = (pn.tz - pn.kz).signum(); if (pn.tz + 16.).abs() > 0.5 { s.max(-1.) * if pn.tz > -16. { -1.0 } else { 1.0 } * s.abs() } else { 0. } } else { 0. };
            let dd = if pn.state == 0 { 0. } else { let s = if pn.tz > -16. { 1. } else { -1. }; let _ = dive; if (pn.tz + 16.).abs() > 0.45 { -s * smooth(0.15, 0.6, if pn.state == 2 { 1. } else { pn.t }) } else { 0. } };
            add(v(63.2, 0., pn.kz), -1.5708, 3, 50, if pn.state == 0 { Pose::Ready } else { Pose::Dive(dd) }, "Kiper");
            for k in 0..7 { add(v(56. + (k % 4) as f32 * 1.1, 0., if k < 4 { -22.4 } else { -9.4 }), if k < 4 { 3.14 } else { 0. } + 0.5, 2 + (k % 2) as u8, 60 + k, if self.cheer > 0. { Pose::Clap } else { Pose::Stand }, "Penonton"); } }
        else if !night && !pray { for (k, q) in self.kids.iter().enumerate() { add(q.p, q.yaw, 2 + (k % 2) as u8, 50 + k, if q.sp > 0.6 { Pose::Run } else { Pose::Ready }, "Pemain"); } }
        if self.mode == Mode::Rally { let r = &self.ral; let bp = r.op; let near_hit = r.live && !r.mine && r.dur - r.t < 0.35;
            add(bp, 3.1416, 2, 70, if near_hit { if r.bad { Pose::Swing } else { Pose::Takbir } } else { Pose::Ready }, "Lawan");
            if !r.bad { for (x, z) in [(39.4f32, -42f32), (44.8, -42.2), (39.6, -46.6), (45., -46.5)] { if (v(x, 0., z) - bp).len() > 1.2 { add(v(x, 0., z), 3.1416, 2, (x * 3.) as usize, Pose::Ready, "Lawan"); } } for (x, z) in [(38.9f32, -38.4f32), (45.4, -38.3), (45.6, -32.4)] { if (v(x, 0., z) - pl).len() > 1.1 { add(v(x, 0., z), 0., 3, (x * 3.) as usize, Pose::Ready, "Kawan"); } } }
            for k in 0..4 { add(if r.bad { v(62.2, 0., -44. + k as f32 * 2.6) } else { v(47.4, 0., -46. + k as f32 * 3.4) }, -1.57, k as u8 % 2, 80 + k, if self.cheer > 0. { Pose::Clap } else { Pose::Stand }, "Penonton"); } }
        // hadirin muhadharah
        if night { for r in 0..5 { for c in 0..7 { if (r * 7 + c) % 9 == 8 { continue } add(v(-16.4 + r as f32 * 1.6, 0.05, -11.4 + c as f32 * 1.6 + (r % 2) as f32 * 0.5), -1.5708, if r == 0 && c > 1 && c < 5 { 4 } else { 0 }, r * 7 + c, if self.cheer > 0. { Pose::Clap } else { Pose::Floor }, "Hadirin"); } }
        }
        // pejalan
        if !night { for (k, w) in self.walkers.iter_mut().enumerate() {
            let n = NODES[w.next]; let tg = v(n.0, 0., n.1) + w.off; let d = (tg - w.p).flat(); let near = (pl - w.p).flat().len();
            if near < 1.7 { w.wait = 0.8 }
            if w.wait > 0. { w.wait -= dt; let y = yaw_to(w.p, pl); if near < 2.6 { w.yaw += ang(y - w.yaw) * dt * 5. } }
            else if d.len() < 0.4 { let opts: Vec<usize> = EDGES.iter().filter_map(|e| if e.0 == w.next { Some(e.1) } else if e.1 == w.next { Some(e.0) } else { None }).collect(); let mut c = opts[self.rng.pick(opts.len())]; if c == w.prev && opts.len() > 1 { c = opts[self.rng.pick(opts.len())] } w.prev = w.next; w.next = c; if self.rng.next() < 0.15 { w.wait = 2.5 } }
            else { w.p = w.p + d.norm() * (w.sp * dt); w.yaw += ang(yaw_to(w.p, tg) - w.yaw) * dt * 6.; w.ph += w.sp * dt * 3.6; }
            let pose = if w.wait > 0. { if near < 2.6 { Pose::Wave } else { Pose::Stand } } else { Pose::Walk };
            h.push(Hum { p: w.p, yaw: w.yaw, fit: fit(w.kind, k), pose, ph: w.ph, name: "", look: 0. }); } }
        // pertandingan futsal warga
        for (k, x) in h.iter_mut().enumerate() { let _ = k; if x.name == "Pemain" { x.ph = x.p.x * 2.2 + x.p.z * 2.2 + t * 7. } if x.name == "Lawan" && self.ral.op == x.p { x.ph = self.ral.oy } }
        self.hums = h;
        if !sport { self.fcd -= dt; self.fv = self.fv * (1. - 0.55 * dt); self.fb = self.fb + self.fv * dt; if self.fb.x < 36.6 || self.fb.x > 63.4 { self.fv.x *= -0.8; self.fb.x = self.fb.x.clamp(36.6, 63.4) } if self.fb.z < -23.6 || self.fb.z > -8.4 { self.fv.z *= -0.8; self.fb.z = self.fb.z.clamp(-23.6, -8.4) }
            for tm in 0..2 { let mut bi = tm; let mut bd = 1e9; for k in (tm..8).step_by(2) { let d = (self.kids[k].p - self.fb).len(); if d < bd { bd = d; bi = k } }
                for (j, k) in (tm..8).step_by(2).enumerate() { let home = v(50. + (self.fb.x - 50.) * 0.45 + if tm == 0 { -1. } else { 1. } * [9., 3., 3., -4.][j], 0., -16. + [0., -4.5, 4.5, 0.][j] + (self.fb.z + 16.) * 0.3); let tg = if k == bi { self.fb.flat() } else { home };
                    let q = &mut self.kids[k]; let d = (tg - q.p).flat(); let l = d.len(); let want = if l > 0.5 { 3.3f32.min(l * 2.) } else { 0. }; q.sp = lerp(q.sp, want, dt * 5.); if l > 0.1 { q.p = q.p + d.norm() * (q.sp * dt); } q.yaw += ang(yaw_to(q.p, self.fb) - q.yaw) * dt * 7.; q.ph += dt;
                    if k == bi && l < 0.6 && self.fcd < 0. { self.fcd = 0.6; let g = v(if tm == 0 { 63. } else { 37. }, 0., -16. + self.rng.range(-5., 5.)); let s = self.rng.range(5., 10.); self.fv = (g - self.fb).flat().norm() * s; if (pl - self.fb).len() < 25. { self.sfx.push(1) } } } } }
        // kucing
        let c = &mut self.cat; let d = (c.3 - c.0).flat(); c.2 -= dt; if d.len() > 0.2 { c.0 = c.0 + d.norm() * (0.9 * dt); c.1 = yaw_to(c.0, c.3) } else if c.2 < 0. { c.2 = 5.; c.3 = v(self.rng.range(-10., 10.), 0., self.rng.range(6., 24.)); if c.3.x.abs() > 6.5 { c.3.x = 6. * c.3.x.signum() } }
    }

    // ------------------------------------------------ gambar
    fn render(&mut self, t: f32) {
        let (mut e, f, r, u, tanf);
        if self.mode == Mode::Title {
            let shots = [(v(0., 3.4, 84.), v(0., 7.5, 57.), v(0., 1.6, 50.), v(0., 1., 0.)), (v(26., 12., 10.), v(-10., 7., -4.), v(0., 3., -38.), v(0., 3., -38.)), (v(66., 5., -4.), v(44., 2.6, -5.), v(50., -1.4, -16.), v(48., -1.2, -18.)), (v(-20., 2., 10.), v(-20., 3.4, -8.), v(-46., 2., -12.), v(-46., 2., -38.))];
            let k = (t / 10.) as usize % 4; let s = (t / 10.).fract(); let s = s * s * (3. - 2. * s) * 0.6 + s * 0.4; let q = shots[k]; e = q.0.lerp(q.1, s); f = (q.2.lerp(q.3, s) - e).norm(); tanf = 0.56;
        } else {
            let (ey, ef, pt, yo) = match self.me { Pose::Ruku => (0.98, 0.42, Some(-1.15), 0.), Pose::Sujud => (0.24, 0.36, Some(-0.62), 0.), Pose::Duduk => (0.86, 0.08, Some(-0.45), 0.), Pose::SalamR => (0.86, 0.08, Some(-0.1), 1.1), Pose::SalamL => (0.86, 0.08, Some(-0.1), -1.1), Pose::Sedekap => (1.42, 0.1, Some(-0.5), 0.), Pose::Chair => (1.14, 0.08, None, 0.), _ => (1.42, 0.1, None, 0.) };
            if self.mode == Mode::Pray { let pp = pt.unwrap_or(-0.35); self.pitch = lerp(self.pitch, pp, 0.05); self.yaw = lerp(self.yaw, yo, 0.06) }
            self.eye = self.eye.lerp(v(0., ey, ef), 0.09);
            let b = if self.mode == Mode::Walk { (self.bob * 2.).sin() * 0.022 * (self.vel.len() / 4.).min(1.) } else { 0. };
            e = self.p + v(0., self.eye.y + b, 0.) + dir(self.yaw) * self.eye.z; f = self.look(); tanf = if self.asp < 1. { 0.86 } else { 0.7 };
            if self.mode == Mode::End { let a = t * 0.06; e = v(-9. + a.cos() * 13., 6.5, -4. + a.sin() * 13.); }
        }
        let f = if self.mode == Mode::End { (v(-18., 2., -6.) - e).norm() } else { f };
        r = f.cross(v(0., 1., 0.)).norm(); u = r.cross(f);
        // orang & benda
        let o = &mut self.inst; o.clear();
        for h in &self.hums { let d = h.p - e; let l = d.len(); let beh = d.dot(f); if l > 130. || (beh < -2. && l > 22.) { continue } draw(o, h, if l < 16. { 2 } else if l < 45. { 1 } else { 0 }); }
        if !matches!(self.mode, Mode::Title | Mode::End) { let back = if matches!(self.me, Pose::Stand | Pose::Walk | Pose::Chair) { 0.1 } else { 0.02 }; let yw = if self.mode == Mode::Pray { 0. } else { self.yaw };
            draw(o, &Hum { p: self.p - dir(yw) * back, yaw: yw, fit: Fit { size: 1., ..fit(if matches!(self.mode, Mode::Penalty | Mode::Rally) || self.mission == 5 { 3 } else if matches!(self.mission, 4 | 6) { 0 } else { 1 }, 4) }, pose: if self.me == Pose::Walk { Pose::Walk } else { self.me }, ph: self.bob * 2., name: "__aku", look: 0. }, 1);
            if self.mode == Mode::Rally && self.ral.bad { let s = self.ral.swing; let a = s * 1.6; let h = e + f * 0.55 + r * (0.3 - s * 0.1) - u * (0.32 - s * 0.12); let ax = (u * (0.9 - a * 0.3) + f * (0.25 + a * 0.6) - r * 0.25).norm(); o.limb(h - ax * 0.08, h + ax * 0.24, 0.013, [40, 40, 46], METAL); let c = h + ax * 0.38; let n = ax.cross(r).norm(); for k in 0..14 { let (a, b) = (k as f32 * 0.4488, (k + 1) as f32 * 0.4488); let q = |a: f32| c + r * (a.cos() * 0.095) + ax * (a.sin() * 0.13); o.limb(q(a), q(b), 0.006, [214, 60, 50], METAL); } for k in -4i32..=4 { let x = k as f32 * 0.02; let w = (1. - (x / 0.095) * (x / 0.095)).sqrt() * 0.13; o.limb(c + r * x - ax * w, c + r * x + ax * w, 0.0015, [240, 240, 240], PLAIN); let x2 = k as f32 * 0.028; let w = (1. - (x2 / 0.13) * (x2 / 0.13)).sqrt() * 0.095; o.limb(c + ax * x2 - r * w, c + ax * x2 + r * w, 0.0015, [240, 240, 240], PLAIN); } let _ = n; o.ball(h, 0.045, [198, 148, 108], SKIN); o.limb(h - u * 0.25 + r * 0.1 - f * 0.1, h, 0.04, [198, 148, 108], SKIN); }
            if self.mission <= 1 && self.step == 0 && self.mode != Mode::Pray { let c = self.p + dir(self.yaw + 1.5708) * 0.42 + v(0., 0.42, 0.) + dir(self.yaw) * 0.12; let (a, b) = (dir(self.yaw + 1.5708), dir(self.yaw)); o.put(CUBE, a * 0.1, v(0., 0.24, 0.), b * 0.18, c, [36, 100, 160], CLOTH); o.put(CUBE, a * 0.102, v(0., 0.02, 0.), b * 0.182, c + v(0., 0.08, 0.), [240, 180, 50], CLOTH); o.limb(c + v(0., 0.23, 0.) - b * 0.06, c + v(0., 0.32, 0.), 0.012, [30, 30, 34], PLAIN); o.limb(c + v(0., 0.23, 0.) + b * 0.06, c + v(0., 0.32, 0.), 0.012, [30, 30, 34], PLAIN); }
        }
        if self.step == 1 && self.mission == 1 { o.put(CUBE, v(0.1, 0., 0.), v(0., 0.24, 0.), v(0., 0., 0.18), v(-34.75, 0.54, 29.6), [36, 100, 160], CLOTH); }
        cat(o, self.cat.0, self.cat.1, t, (self.cat.3 - self.cat.0).len() > 0.25);
        // bola
        let roll = |o: &mut Inst, p: V3, r: f32, a: f32, c: C, m: u8| { let (s, k) = a.sin_cos(); o.put(BALLS, v(r, 0., 0.), v(0., r * k, r * s), v(0., -r * s, r * k), p, c, m) };
        if self.mode == Mode::Penalty { roll(o, self.pen.ball, 0.12, self.pen.t * if self.pen.state == 1 { 14. } else { 0. }, [250, 250, 248], BALL) } else { roll(o, self.fb, 0.12, (self.fb.x + self.fb.z) * 6., [250, 250, 248], BALL) }
        if self.mode == Mode::Rally && self.ral.live { let b = { let r = &self.ral; let s = (r.t / r.dur).clamp(0., 1.1); r.from.lerp(r.to, s) + v(0., 4. * r.apex * s * (1. - s), 0.) };
            if self.ral.bad { let s = (self.ral.t / self.ral.dur).clamp(0., 1.); let vel = (self.ral.to - self.ral.from + v(0., 4. * self.ral.apex * (1. - 2. * s), 0.)).norm(); o.ball(b, 0.035, [250, 250, 250], PLAIN); o.limb2(CONE, b, b - vel * 0.11, 0.05, 0.05, v(0., 0., 1.), [250, 250, 246], CLOTH) } else { roll(o, b, 0.13, t * 5., [250, 214, 70], CLOTH) }
            if self.ral.mine { let c = self.ral.to.flat() + v(0., 0.27, 0.); let l = (self.ral.dur - self.ral.t).max(0.); let ok = l < 0.42; let col = if ok { [90, 230, 120] } else { [255, 206, 50] }; o.put(RING, v(0.8, 0., 0.), v(0., 1., 0.), v(0., 0., 0.8), c, col, GLOW); let k = 0.8 + l * 1.2; o.put(RING, v(k, 0., 0.), v(0., 1., 0.), v(0., 0., k), c, [255, 255, 255], GLOW); } }
        // penanda tujuan
        if let Some(g) = self.target { let b = (t * 2.5).sin() * 0.12; let y = if matches!((self.mission, self.step), (0, _) | (1, 1) | (5, _)) { 2.35 } else { 1.75 }; o.put(CONE, v(0.17, 0., 0.), v(0., 0.32, 0.), v(0., 0., 0.17), g + v(0., y + b, 0.), [255, 200, 40], GLOW); let k = 0.55 + (t * 1.6).fract() * 0.35; o.put(RING, v(k, 0., 0.), v(0., 1., 0.), v(0., 0., k), g + v(0., 0.08, 0.), [255, 200, 40], GLOW); }
        // bendera merah putih
        for k in 0..12 { let x = k as f32 * 0.17; let w = |x: f32| (x * 3. - t * 5.).sin() * 0.05 * x; let (a, b) = (v(18.05 + x, 0., -2. + w(x)), v(18.05 + x + 0.17, 0., -2. + w(x + 0.17))); let d = (b - a) * 0.52; let n = v(-d.z, 0., d.x).norm() * 0.008; let c = a.lerp(b, 0.5); o.put(CUBE, d, v(0., 0.33, 0.), n, c + v(0., 8.5, 0.), [206, 24, 32], CLOTH); o.put(CUBE, d, v(0., 0.33, 0.), n, c + v(0., 7.84, 0.), [246, 246, 246], CLOTH); }
        // burung, daun gugur
        let dn = self.hour < 18.; if dn { for k in 0..14 { let q = k as f32; let a = t * 0.16 + q * 0.19 + (k / 7) as f32 * 2.6; let c = v(a.cos() * (34. + q) + 4., 24. + (t * 0.5 + q).sin() * 2. + q * 0.4, a.sin() * (30. + q) - 12.); let fd = v(-a.sin(), 0., a.cos()); let sd = v(a.cos(), 0., a.sin()); let fl = (t * 11. + q * 2.).sin() * 0.35; o.put(BALLS, sd * 0.07, v(0., 0.06, 0.), fd * 0.2, c, [50, 48, 52], PLAIN); for s in [-1f32, 1.] { let w = sd * (0.3 * s) + v(0., fl * 0.6, 0.); o.put(BALLS, w, v(0., 0.012, 0.), fd * 0.08, c + w, [62, 58, 62], PLAIN); } } }
        for k in 0..18 { let q = k as f32 * 7.31; let c = (t * 0.45 + q * 0.37).fract(); let bx = ((q * 3.7).sin() * 43.7).fract() * 24.; let bz = ((q * 5.1).sin() * 71.3).fract() * 24.; let x = bx + (e.x / 24.).round() * 24. * 0. + if k % 2 == 0 { -9. } else { 9. } + (t * 0.9 + q).sin() * 0.5; let a = t * 2. + q; o.put(CUBE, v(a.cos() * 0.05, 0.02, a.sin() * 0.05), v(0., 0.003, 0.), v(-a.sin() * 0.03, 0.01, a.cos() * 0.03), v(x, 5. * (1. - c), 28. + bz), [170, 150, 60], CLOTH); }
        // cahaya
        let h = self.hour; let night = smooth(17.7, 18.7, h); let sun = hour_dir(h);
        let low = 1. - smooth(0.12, 0.6, sun.y); let warm = v(1., lerp(0.93, 0.66, low), lerp(0.82, 0.4, low)) * lerp(3.3, 2.5, low);
        let sc = warm.lerp(v(0.16, 0.22, 0.38), night);
        let zen = v(0.16, 0.36, 0.72).lerp(v(0.22, 0.34, 0.58), low).lerp(v(0.008, 0.014, 0.045), night); let hor = v(0.62, 0.74, 0.86).lerp(v(0.95, 0.72, 0.5), low * 0.8).lerp(v(0.035, 0.045, 0.1), night);
        let pj = persp(tanf, self.asp, 0.07, 420.); let vp = mul(&pj, &view(e, r, u, f));
        let half = if self.mode == Mode::Title { 62. } else { 34. }; let c0 = e.flat() + f.flat().norm() * (half * 0.62);
        let lr = sun.cross(v(0., 1., 0.1)).norm(); let lu = lr.cross(sun * -1.).norm(); let tx = half * 2. / 2048.;
        let (a, b) = ((c0.dot(lr) / tx).round() * tx, (c0.dot(lu) / tx).round() * tx); let c1 = lr * a + lu * b + sun * c0.dot(sun);
        let lv = mul(&ortho(half, 1., 190.), &view(c1 + sun * 95., lr, lu, sun * -1.));
        let q = &mut self.u; q[..16].copy_from_slice(&vp); q[16..32].copy_from_slice(&lv);
        let set = |q: &mut Vec<f32>, i: usize, a: V3, w: f32| { q[i] = a.x; q[i + 1] = a.y; q[i + 2] = a.z; q[i + 3] = w };
        set(q, 32, sun, night); set(q, 36, sc, t); set(q, 40, zen, tanf); set(q, 44, hor, self.asp); set(q, 48, e, half); set(q, 52, r, 0.); set(q, 56, u, 0.); set(q, 60, f, 0.);
        // 8 lampu terdekat
        let cc = e + f * 5.; let mut ls: Vec<(f32, [f32; 4])> = self.w.lamps.iter().map(|l| ((v(l[0], l[1], l[2]) - cc).len(), *l)).collect(); ls.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        for k in 0..8 { let l = ls[k].1; let fade = 1. - smooth(16., 24., ls[k].0); for j in 0..3 { q[64 + k * 4 + j] = l[j] } q[67 + k * 4] = l[3] * fade; }
        // titik tujuan di layar
        q[100] = 0.; if let Some(g) = self.target { let g2 = g + v(0., 2.1, 0.); let x = vp[0] * g2.x + vp[4] * g2.y + vp[8] * g2.z + vp[12]; let y = vp[1] * g2.x + vp[5] * g2.y + vp[9] * g2.z + vp[13]; let w = vp[3] * g2.x + vp[7] * g2.y + vp[11] * g2.z + vp[15]; q[100] = if w > 0. { 1. } else { -1. }; q[101] = x / w.abs().max(0.01); q[102] = y / w.abs().max(0.01); q[103] = (g - self.p).flat().len(); q[107] = g.x; q[108] = g.z; }
        q[104] = self.p.x; q[105] = self.p.z; q[106] = self.yaw; q[109] = if self.p.x.abs() < 15.4 && self.p.z < -27. && self.p.z > -52. { 1. } else { 0. }; let _ = &mut e;
    }
    #[allow(dead_code)]
    pub fn debug(&mut self, x: f32, z: f32, yaw: f32, pitch: f32, hour: f32) { self.mode = Mode::Walk; self.p = v(x, 0., z); self.p.y = self.ground(self.p); self.yaw = yaw; self.pitch = pitch; self.hour = hour; self.hour_to = hour; }
}
