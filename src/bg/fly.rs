//! Jenny's game: her tail spins like a fan, so she can fly fallen baby birds back to their nest.
use super::*;
use macroquad::math::{vec2, Rect, Vec2};
use std::collections::VecDeque;

pub const GROUND: f32 = 640.;
#[derive(Clone)]
pub struct Level {
    /// branches and roofs: she can land on them, and fly up through them
    pub plats: Vec<Rect>,
    pub walls: Vec<Rect>,
    pub nests: Vec<Vec2>,
    pub chicks: Vec<Vec2>,
    pub bees: Vec<(Vec2, Vec2, f32)>,
    pub winds: Vec<(Rect, Vec2)>,
    pub rain: Vec<Rect>,
    pub cap: usize,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ev {
    Pick(Vec2),
    Nest(Vec2, usize),
    Bump(Vec2),
    Tired,
    Win,
}
#[derive(Clone)]
pub struct Sim {
    pub n: usize,
    pub lv: std::rc::Rc<Level>,
    pub p: Vec2,
    pub v: Vec2,
    pub fx: f32,
    pub spin: f32,
    pub energy: f32,
    pub ground: bool,
    pub tired: bool,
    pub wet: bool,
    pub walk: f32,
    /// 0 waiting, 1 carried, 2 in the nest
    pub st: Vec<u8>,
    pub in_nest: Vec<usize>,
    pub inv: f32,
    pub bumps: u32,
    pub time: f32,
    pub over: bool,
    pub ev: Vec<Ev>,
}
pub fn make(n: usize, seed: u32) -> Level {
    let mut r = Rng::new(seed * 57 + n as u32 * 3);
    let mut cols: Vec<usize> = (0..6).collect();
    r.shuffle(&mut cols);
    let x = |c: usize| 120. + c as f32 * 208.;
    let nn = 1 + (n >= 8) as usize + (n >= 20) as usize;
    let mut plats = vec![];
    let mut nests = vec![];
    for (i, c) in cols.iter().take(3 + (n >= 5) as usize).enumerate() {
        let y = if i < nn { r.f(190., 330.) - n as f32 } else { r.f(360., 520.) };
        let w = r.f(140., 185.);
        plats.push(Rect::new(x(*c) - w / 2., y.max(170.), w, 20.));
        if i < nn {
            nests.push(vec2(x(*c), y.max(170.)));
        }
    }
    let mut chicks = vec![];
    let nc = 2 + n / 6 + (n >= 12) as usize;
    let mut walls: Vec<Rect> = vec![];
    if n >= 6 {
        for i in 0..1 + (n >= 16) as usize {
            let c = cols[4 + i];
            let h = r.f(130., 250.);
            walls.push(Rect::new(x(c) - 36., GROUND - h, 72., h));
        }
    }
    let mut tries = 0;
    while chicks.len() < nc && tries < 400 {
        tries += 1;
        let p = if r.i(3) == 0 && plats.len() > nn {
            let q = plats[nn + r.i(plats.len() - nn)];
            vec2(q.x + r.f(30., q.w - 30.), q.y)
        } else {
            vec2(r.f(70., 1210.), GROUND)
        };
        if chicks.iter().all(|c: &Vec2| c.distance(p) > 80.) && walls.iter().all(|w| p.x < w.x - 40. || p.x > w.right() + 40.) && (p.x - 640.).abs() > 60. {
            chicks.push(p);
        }
    }
    let mut bees = vec![];
    if n >= 4 {
        for _ in 0..1 + n / 9 {
            let y = r.f(230., 540.);
            let a = r.f(120., 800.);
            let l = r.f(200., 360.);
            let b = if r.i(3) == 0 { vec2(a, (y + 170.).min(560.)) } else { vec2((a + l).min(1200.), y) };
            bees.push((vec2(a, y), b, r.f(70., 100.) + n as f32));
        }
    }
    let mut winds = vec![];
    if n >= 10 {
        for _ in 0..1 + (n >= 19) as usize {
            let f = if r.i(2) == 0 { 1. } else { -1. };
            winds.push((Rect::new(r.f(150., 750.), r.f(160., 400.), r.f(260., 380.), 130.), vec2(f * (260. + n as f32 * 5.), 0.)));
        }
    }
    let mut rain = vec![];
    if n >= 14 {
        for _ in 0..1 + (n >= 25) as usize {
            rain.push(Rect::new(r.f(120., 1000.), 130., 150., GROUND - 130.));
        }
    }
    Level { plats, walls, nests, chicks, bees, winds, rain, cap: if n >= 11 { 2 } else { 1 } }
}
impl Sim {
    pub fn new(n: usize) -> Sim {
        Sim::with(n, make(n, seeds::FLY[n]))
    }
    pub fn with(n: usize, lv: Level) -> Sim {
        Sim { n, p: vec2(640., GROUND), v: Vec2::ZERO, fx: 1., spin: 0., energy: 1., ground: true, tired: false, wet: false, walk: 0., st: vec![0; lv.chicks.len()], in_nest: vec![0; lv.nests.len()], inv: 0., bumps: 0, time: 0., over: false, ev: vec![], lv: std::rc::Rc::new(lv) }
    }
    pub fn bee(&self, i: usize) -> Vec2 {
        let (a, b, s) = self.lv.bees[i];
        let l = a.distance(b).max(1.);
        let t = (self.time * s / l + i as f32 * 0.37) % 2.;
        a.lerp(b, if t < 1. { t } else { 2. - t }) + vec2(0., (self.time * 5. + i as f32).sin() * 7.)
    }
    pub fn load(&self) -> usize {
        self.st.iter().filter(|s| **s == 1).count()
    }
    pub fn smooth(&self, old: &Sim, t: f32) -> Sim {
        let mut s = self.clone();
        s.p = between(old.p, s.p, t);
        s.walk = old.walk + (s.walk - old.walk) * t;
        s.time = old.time + (s.time - old.time) * t;
        s
    }
    pub fn stars(&self) -> i32 {
        1 + (self.time <= seeds::FLY_PAR[self.n] as f32) as i32 + (self.bumps == 0) as i32
    }
    /// p is where her feet are; her body is the 44 px above.
    pub fn step(&mut self, d: Vec2) {
        self.ev.clear();
        if self.over {
            return;
        }
        let lv = self.lv.clone();
        self.time += DT;
        self.inv = (self.inv - DT).max(0.);
        let up = (-d.y).max(0.).min(1.);
        let fly = up > 0.1 && self.energy > 0. && !self.tired;
        self.wet = lv.rain.iter().any(|r| r.contains(self.p - vec2(0., 22.)));
        if fly {
            self.energy -= DT * if self.wet { 0.42 } else { 0.125 };
            if self.energy <= 0. {
                self.tired = true;
                self.ev.push(Ev::Tired);
            }
        }
        if self.ground {
            self.energy = (self.energy + DT * 0.75).min(1.);
        }
        if self.tired && self.energy > 0.35 {
            self.tired = false;
        }
        let want = if fly { 34. } else if self.ground { 5. } else { 15. };
        self.spin += (want - self.spin) * 5. * DT;
        let mut a = vec2(d.x.clamp(-1., 1.) * 880., if fly { -1180. * up } else { 0. } + 520.);
        for (r, f) in &lv.winds {
            if r.contains(self.p - vec2(0., 22.)) {
                a += *f;
            }
        }
        self.v += a * DT;
        self.v.x *= 1. - 3.3 * DT;
        self.v.y *= 1. - 1.9 * DT;
        self.v.y = self.v.y.min(if d.y > 0.3 { 330. } else { 150. });
        if d.x.abs() > 0.2 {
            self.fx = d.x.signum();
        }
        let old = self.p;
        let hit = |p: Vec2| lv.walls.iter().any(|w| p.x > w.x - 22. && p.x < w.right() + 22. && p.y > w.y + 0.5 && p.y - 44. < w.bottom());
        let nx = vec2((self.p.x + self.v.x * DT).clamp(30., 1250.), self.p.y);
        if hit(nx) {
            self.v.x = 0.;
        } else {
            self.p = nx;
        }
        let mut y = self.p.y + self.v.y * DT;
        self.ground = false;
        if y >= GROUND {
            y = GROUND;
            self.ground = true;
        }
        if self.v.y >= 0. {
            for q in &lv.plats {
                if d.y < 0.5 && self.p.x > q.x - 8. && self.p.x < q.right() + 8. && old.y <= q.y + 1. && y >= q.y {
                    y = q.y;
                    self.ground = true;
                }
            }
            for w in &lv.walls {
                if self.p.x > w.x - 22. && self.p.x < w.right() + 22. && old.y <= w.y + 1. && y >= w.y {
                    y = w.y;
                    self.ground = true;
                }
            }
        }
        if y < 150. {
            y = 150.;
            self.v.y = self.v.y.max(0.);
        }
        if self.ground {
            self.v.y = self.v.y.min(0.);
            self.walk += (self.p.x - old.x).abs();
        }
        self.p.y = y;
        // chicks and nests
        for i in 0..lv.chicks.len() {
            if self.st[i] == 0 && self.load() < lv.cap && (self.p - vec2(0., 14.)).distance(lv.chicks[i] - vec2(0., 10.)) < 42. {
                self.st[i] = 1;
                self.ev.push(Ev::Pick(lv.chicks[i]));
            }
        }
        if self.load() > 0 {
            for j in 0..lv.nests.len() {
                if (self.p - vec2(0., 10.)).distance(lv.nests[j] - vec2(0., 14.)) < 50. {
                    let k = self.load();
                    self.in_nest[j] += k;
                    for s in &mut self.st {
                        if *s == 1 {
                            *s = 2;
                        }
                    }
                    self.ev.push(Ev::Nest(lv.nests[j], k));
                    break;
                }
            }
        }
        if self.inv <= 0. {
            for i in 0..lv.bees.len() {
                let b = self.bee(i);
                let c = self.p - vec2(0., 24.);
                if b.distance(c) < 38. {
                    self.inv = 1.6;
                    self.bumps += 1;
                    self.v = (c - b).normalize_or_zero() * 260.;
                    for s in &mut self.st {
                        if *s == 1 {
                            *s = 0;
                        }
                    }
                    self.ev.push(Ev::Bump(c));
                    break;
                }
            }
        }
        if self.st.iter().all(|s| *s == 2) {
            self.over = true;
            self.ev.push(Ev::Win);
        }
    }
}
#[derive(Default)]
pub struct Bot {
    rest: bool,
}
const C: f32 = 32.;
impl Bot {
    pub fn act(&mut self, s: &Sim) -> Vec2 {
        if s.energy < 0.2 {
            self.rest = true;
        }
        if s.energy > 0.95 {
            self.rest = false;
        }
        let me = s.p - vec2(0., 22.);
        let goal = if s.load() >= s.lv.cap || (s.load() > 0 && !s.st.contains(&0)) {
            *s.lv.nests.iter().min_by(|a, b| a.distance(me).total_cmp(&b.distance(me))).unwrap() - vec2(0., 26.)
        } else {
            let c = (0..s.st.len()).filter(|i| s.st[*i] == 0).map(|i| s.lv.chicks[i]).min_by(|a, b| a.distance(me).total_cmp(&b.distance(me)));
            c.unwrap_or(s.lv.nests[0]) - vec2(0., 20.)
        };
        let (w, h) = (40i32, 21i32);
        let id = |p: Vec2| (((p.x / C) as i32).clamp(0, w - 1), ((p.y / C) as i32).clamp(0, h - 1));
        let cost = |x: i32, y: i32| -> f32 {
            let p = vec2((x as f32 + 0.5) * C, (y as f32 + 0.5) * C);
            if s.lv.walls.iter().any(|q| p.x > q.x - 30. && p.x < q.right() + 30. && p.y > q.y - 26.) {
                return 1e6;
            }
            let mut c = 1.;
            for i in 0..s.lv.bees.len() {
                let d = s.bee(i).distance(p);
                if d < 110. {
                    c += (110. - d) * 0.35;
                }
            }
            if s.lv.rain.iter().any(|r| r.contains(p)) {
                c += 4.;
            }
            if s.lv.winds.iter().any(|r| r.0.contains(p)) {
                c += 1.5;
            }
            if y < 5 {
                c += 5.;
            }
            c
        };
        let g = id(goal);
        let mut f = vec![1e9f32; (w * h) as usize];
        f[(g.1 * w + g.0) as usize] = 0.;
        let mut q = VecDeque::from([g]);
        while let Some((x, y)) = q.pop_front() {
            let v = f[(y * w + x) as usize];
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let (a, b) = (x + dx, y + dy);
                if a < 0 || b < 0 || a >= w || b >= h {
                    continue;
                }
                let c = cost(a, b);
                if c > 1e5 {
                    continue;
                }
                let n = v + c * if dx * dy != 0 { 1.42 } else { 1. };
                if n + 0.01 < f[(b * w + a) as usize] {
                    f[(b * w + a) as usize] = n;
                    q.push_back((a, b));
                }
            }
        }
        let m = id(me);
        let danger = (0..s.lv.bees.len()).any(|i| s.bee(i).distance(me) < 95.);
        if self.rest && !danger {
            return Vec2::ZERO;
        }
        let mut c = m;
        for _ in 0..2 {
            let mut b = (f[(c.1 * w + c.0) as usize], c);
            for dx in -1..=1 {
                for dy in -1..=1 {
                    let (x, y) = (c.0 + dx, c.1 + dy);
                    if x >= 0 && y >= 0 && x < w && y < h && f[(y * w + x) as usize] < b.0 {
                        b = (f[(y * w + x) as usize], (x, y));
                    }
                }
            }
            c = b.1;
        }
        let t = if c == g { goal } else { vec2((c.0 as f32 + 0.5) * C, (c.1 as f32 + 0.5) * C) };
        let e = t - me;
        let dx = (e.x * 0.03 - s.v.x * 0.004).clamp(-1., 1.);
        let up = if e.y * 2.4 < s.v.y + 14. { -1. } else if e.y > 30. { 1. } else { 0. };
        vec2(dx, up)
    }
}
pub fn trial(n: usize, seed: u32) -> (bool, i32, f32) {
    let mut s = Sim::with(n, make(n, seed));
    let mut b = Bot::default();
    while !s.over && s.time < 180. {
        let d = b.act(&s);
        s.step(d);
    }
    (s.over, (s.bumps == 0) as i32, s.time)
}
