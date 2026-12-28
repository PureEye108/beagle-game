//! Snoopy's game: father guards the family's nap in the garden and brings lonely friends home.
use super::*;
use macroquad::math::{vec2, Vec2};

pub const MID: Vec2 = Vec2 { x: 640., y: 410. };
pub const RX: f32 = 150.;
pub const RY: f32 = 92.;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Crow,
    Monkey,
    Goose,
    /// a lonely animal that needs a friend (which one)
    Friend(u8),
    /// little Puppy walks away from the blanket
    Puppy,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum St {
    Come,
    Flee,
    Wait,
    Follow,
    Home,
}
#[derive(Clone, Copy)]
pub struct Vis {
    pub kind: Kind,
    pub st: St,
    pub p: Vec2,
    pub from: Vec2,
    pub fx: f32,
    pub t: f32,
    pub hp: i32,
    pub walk: f32,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ev {
    Woof(Vec2),
    Steal(Vec2),
    Meet(Vec2),
    Home(Vec2),
    Scared(Vec2),
    Warn,
    Boom(bool),
    Win,
    Lose,
}
#[derive(Clone)]
pub struct Sim {
    pub n: usize,
    pub p: Vec2,
    pub fx: f32,
    pub sp: f32,
    pub walk: f32,
    pub vis: Vec<Vis>,
    plan: Vec<(f32, Kind, Vec2)>,
    pub storm: Vec<f32>,
    pub warn: f32,
    pub flash: f32,
    pub hearts: i32,
    pub friends: usize,
    pub home: usize,
    pub time: f32,
    pub len: f32,
    pub grace: f32,
    pub over: bool,
    pub ev: Vec<Ev>,
}
pub fn inside(p: Vec2, g: f32) -> bool {
    let d = p - MID;
    (d.x / (RX + g)).powi(2) + (d.y / (RY + g)).powi(2) < 1.
}
impl Sim {
    pub fn new(n: usize) -> Sim {
        Sim::with(n, seeds::GUARD[n])
    }
    pub fn with(n: usize, seed: u32) -> Sim {
        let mut r = Rng::new(seed * 97 + n as u32);
        let f = n as f32;
        let len = 24. + f * 0.9;
        let mut plan = vec![];
        let mut t = 2.;
        while t < len {
            let q = r.i(100);
            let kind = if n >= 9 && q < 18 { Kind::Goose } else if n >= 3 && q < 48 { Kind::Monkey } else { Kind::Crow };
            let a = r.f(0., 6.283);
            let e = MID + vec2(a.cos() * 760., a.sin() * 470.);
            let e = vec2(e.x.clamp(-40., 1320.), e.y.clamp(110., 760.));
            plan.push((t, kind, e));
            if n > 17 && r.i(4) == 0 {
                plan.push((t + 0.3, Kind::Crow, vec2(1280. - e.x, e.y)));
            }
            t += r.f(3.3, 4.7) - f * 0.05;
        }
        let friends = 1 + (n >= 5) as usize + (n >= 14) as usize + (n >= 23) as usize;
        for i in 0..friends {
            let a = r.f(0., 6.283);
            let e = vec2((MID.x + a.cos() * 520.).clamp(70., 1210.), (MID.y + a.sin() * 300.).clamp(190., 670.));
            plan.push((3. + i as f32 * len / friends as f32 * 0.85, Kind::Friend(((n + i) % 5) as u8), e));
        }
        if n >= 6 {
            for i in 0..1 + n / 12 {
                let a = r.f(0., 6.283);
                plan.push((8. + i as f32 * 14. + r.f(0., 3.), Kind::Puppy, vec2(a.cos(), a.sin())));
            }
        }
        plan.sort_by(|a, b| a.0.total_cmp(&b.0));
        let storm = if n >= 12 { (0..1 + (n - 12) / 7).map(|i| 13. + i as f32 * 14. + r.f(0., 3.)).collect() } else { vec![] };
        Sim { n, p: MID + vec2(0., 60.), fx: 1., sp: 0., walk: 0., vis: vec![], plan, storm, warn: 0., flash: 0., hearts: 5, friends, home: 0, time: 0., len, grace: 0., over: false, ev: vec![] }
    }
    pub fn smooth(&self, old: &Sim, t: f32) -> Sim {
        let mut s = self.clone();
        s.p = between(old.p, s.p, t);
        s.walk = old.walk + (s.walk - old.walk) * t;
        if s.vis.len() == old.vis.len() {
            for (d, o) in s.vis.iter_mut().zip(&old.vis) {
                d.p = between(o.p, d.p, t);
                d.walk = o.walk + (d.walk - o.walk) * t;
            }
        }
        s
    }
    pub fn stars(&self) -> i32 {
        1 + (self.hearts >= 4) as i32 + (self.home == self.friends) as i32
    }
    fn speed(&self, k: Kind) -> f32 {
        let f = self.n as f32;
        match k {
            Kind::Crow => 98. + f * 1.5,
            Kind::Monkey => 88. + f * 1.4,
            Kind::Goose => 58. + f * 0.6,
            _ => 60.,
        }
    }
    pub fn step(&mut self, dir: Vec2) {
        self.ev.clear();
        if self.over {
            return;
        }
        self.time += DT;
        self.flash = (self.flash - DT).max(0.);
        let v = dir.clamp_length_max(1.) * 320.;
        let old = self.p;
        self.p = vec2((self.p.x + v.x * DT).clamp(40., 1240.), (self.p.y + v.y * DT).clamp(130., 690.));
        self.sp = self.p.distance(old) / DT;
        self.walk += self.sp * DT;
        if v.x.abs() > 20. {
            self.fx = v.x.signum();
        }
        while self.plan.first().map(|q| q.0 <= self.time).unwrap_or(false) {
            let (_, kind, p) = self.plan.remove(0);
            let (st, p, from) = match kind {
                Kind::Friend(_) => (St::Wait, p, p),
                Kind::Puppy => (St::Come, MID + p * vec2(90., 50.), p),
                _ => (St::Come, p, p),
            };
            self.vis.push(Vis { kind, st, p, from, fx: if p.x < MID.x { 1. } else { -1. }, t: 0., hp: if kind == Kind::Goose { 2 } else { 1 }, walk: 0. });
        }
        // thunder: father should be with the family
        if self.warn > 0. {
            self.warn -= DT;
            if self.warn <= 0. {
                let ok = inside(self.p, 30.);
                self.flash = 0.5;
                self.ev.push(Ev::Boom(ok));
                if !ok {
                    self.hearts -= 1;
                }
            }
        } else if self.storm.first().map(|t| *t <= self.time).unwrap_or(false) {
            self.storm.remove(0);
            self.warn = 3.4;
            self.ev.push(Ev::Warn);
        }
        let me = self.p;
        let bad: Vec<Vec2> = self.vis.iter().filter(|q| q.st == St::Come && !matches!(q.kind, Kind::Puppy | Kind::Friend(_))).map(|q| q.p).collect();
        let mut nth = 0;
        for i in 0..self.vis.len() {
            let mut q = self.vis[i];
            q.t += DT;
            let was = q.p;
            let sp = self.speed(q.kind);
            match (q.kind, q.st) {
                (Kind::Friend(_), St::Wait) => {
                    if q.p.distance(q.from) > 3. {
                        q.p += (q.from - q.p).normalize() * 150. * DT;
                    } else if me.distance(q.p) < 58. {
                        q.st = St::Follow;
                        self.ev.push(Ev::Meet(q.p));
                    }
                }
                (Kind::Friend(_), St::Follow) => {
                    nth += 1;
                    let d = me - q.p;
                    if d.length() > 40. + nth as f32 * 18. {
                        q.p += d.normalize() * 205. * DT;
                    }
                    if inside(q.p, -10.) {
                        q.st = St::Home;
                        self.home += 1;
                        self.ev.push(Ev::Home(q.p));
                    } else if bad.iter().any(|b| b.distance(q.p) < 44.) {
                        q.st = St::Wait;
                        self.ev.push(Ev::Scared(q.p));
                    }
                }
                (Kind::Puppy, St::Come) => {
                    q.p += q.from * vec2(1., 0.62) * 62. * DT;
                    if me.distance(q.p) < 56. && !inside(q.p, 0.) {
                        q.st = St::Flee;
                        self.ev.push(Ev::Meet(q.p));
                    } else if (q.p - MID).length() > 440. || q.p.y > 690. || q.p.y < 150. {
                        q.st = St::Flee;
                        self.hearts -= 1;
                        self.ev.push(Ev::Scared(q.p));
                    }
                }
                (Kind::Puppy, St::Flee) => {
                    q.p += (MID - q.p).normalize_or_zero() * 230. * DT;
                    if inside(q.p, -40.) {
                        q.st = St::Home;
                        q.t = 1e3;
                    }
                }
                (_, St::Come) => {
                    let mut d = (MID - q.p).normalize_or_zero();
                    if q.kind == Kind::Monkey {
                        let s = (q.t * 3.1).sin() * 0.95;
                        d = vec2(d.x - d.y * s, d.y + d.x * s);
                    }
                    q.p += d * sp * DT;
                    if me.distance(q.p) < 66. {
                        q.hp -= 1;
                        self.ev.push(Ev::Woof(q.p));
                        if q.hp <= 0 {
                            q.st = St::Flee;
                        } else {
                            q.p += (q.p - MID).normalize_or_zero() * 110.;
                        }
                    } else if inside(q.p, -30.) {
                        q.st = St::Flee;
                        q.hp = -9;
                        self.hearts -= 1;
                        self.ev.push(Ev::Steal(q.p));
                    }
                }
                (_, St::Flee) => {
                    q.p += (q.p - MID).normalize_or_zero() * 300. * DT;
                }
                _ => {}
            }
            let m = q.p.distance(was);
            q.walk += m;
            if (q.p.x - was.x).abs() > 0.15 {
                q.fx = (q.p.x - was.x).signum();
            }
            self.vis[i] = q;
        }
        self.vis.retain(|q| !(q.st == St::Flee && !matches!(q.kind, Kind::Puppy) && (q.p.x < -60. || q.p.x > 1340. || q.p.y < 40. || q.p.y > 790.)) && q.t < 999.);
        if self.hearts <= 0 {
            self.over = true;
            self.ev.push(Ev::Lose);
            return;
        }
        let busy = self.vis.iter().any(|q| !matches!(q.kind, Kind::Friend(_)) && q.st == St::Come);
        if self.plan.is_empty() && self.storm.is_empty() && self.warn <= 0. && !busy {
            self.grace += DT;
            if self.home == self.friends || self.grace > 14. {
                self.over = true;
                self.ev.push(Ev::Win);
            }
        }
    }
    pub fn bot(&self) -> Vec2 {
        let to = |q: Vec2| (q - self.p).normalize_or_zero() * ((q - self.p).length() / 12.).min(1.);
        if self.warn > 0. && self.warn < 0.5 + self.p.distance(MID) / 300. {
            return to(MID);
        }
        // the most urgent visitor
        let mut best: Option<(f32, Vec2)> = None;
        for q in &self.vis {
            if q.st == St::Come {
                let (eta, aim) = if q.kind == Kind::Puppy {
                    if inside(q.p, 0.) {
                        continue;
                    }
                    ((440. - (q.p - MID).length()) / 60. - q.p.distance(self.p) / 320., q.p)
                } else {
                    ((q.p - MID).length() / self.speed(q.kind) - 1.4 - q.p.distance(self.p) / 320., q.p + (MID - q.p).normalize_or_zero() * 40.)
                };
                if best.map(|b| eta < b.0).unwrap_or(true) {
                    best = Some((eta, aim));
                }
            }
        }
        if let Some((eta, aim)) = best {
            if eta < 1.7 {
                return to(aim);
            }
        }
        if self.vis.iter().any(|q| q.st == St::Follow) {
            return to(MID) * 0.62;
        }
        if let Some(q) = self.vis.iter().find(|q| q.st == St::Wait) {
            return to(q.p);
        }
        best.map(|b| to(b.1)).unwrap_or(Vec2::ZERO)
    }
}
pub fn trial(n: usize, seed: u32) -> (bool, i32, f32) {
    let mut s = Sim::with(n, seed);
    while !s.over && s.time < 200. {
        let d = s.bot();
        s.step(d);
    }
    (s.over && s.hearts > 0, s.stars(), s.time)
}
