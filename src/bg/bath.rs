//! Bath Day: cross the bathroom, one dog after the other, and get out into the mud.
use super::*;
use macroquad::math::{vec2, Vec2};
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hz {
    Man,
    Woman,
    Bucket,
    Bubble,
}
#[derive(Clone)]
pub struct Lane {
    pub y: f32,
    pub kind: Hz,
    pub v: f32,
    pub gap: f32,
    pub off: f32,
    pub r: f32,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ev {
    Caught(Vec2),
    Bump(Vec2),
    Out(Vec2),
    Duck(Vec2),
    Win,
    Lose,
}
pub const ORDER: [usize; 5] = [WINNIE, JOY, SNOOPY, JENNY, PUPPY];
#[derive(Clone)]
pub struct Sim {
    pub n: usize,
    pub lanes: Vec<Lane>,
    /// how far each lane has moved
    pub run: Vec<f32>,
    pub who: usize,
    pub p: Vec2,
    pub fx: f32,
    pub walk: f32,
    pub moving: bool,
    pub shield: bool,
    pub inv: f32,
    /// 0 waiting, 1 outside, 2 in the bath
    pub st: [u8; 5],
    pub duck: Option<Vec2>,
    pub got: bool,
    pub time: f32,
    pub over: bool,
    pub ev: Vec<Ev>,
}
pub const BOTTOM: f32 = 640.;
pub const TOP: f32 = 200.;
const SPAN: f32 = 1500.;
impl Sim {
    pub fn new(n: usize) -> Sim {
        Sim::with(n, seeds2::BATH[n])
    }
    pub fn with(n: usize, seed: u32) -> Sim {
        let mut r = Rng::new(seed * 29 + n as u32 * 17);
        let f = n as f32 / 29.;
        let k = 3 + (n >= 6) as usize + (n >= 14) as usize + (n >= 22) as usize;
        let mut lanes = vec![];
        // one man, one woman, and things that roll and float
        let mut kinds = vec![[Hz::Man, Hz::Woman][n % 2], Hz::Bucket, Hz::Bubble];
        if n >= 3 {
            kinds[2] = [Hz::Woman, Hz::Man][n % 2];
        }
        while kinds.len() < k {
            kinds.push([Hz::Bubble, Hz::Bucket][kinds.len() % 2]);
        }
        r.shuffle(&mut kinds);
        for i in 0..k {
            let y = TOP + 62. + (BOTTOM - TOP - 122.) * i as f32 / (k - 1) as f32;
            let kind = kinds[i];
            let sg = if r.i(2) == 0 { 1. } else { -1. };
            let (v, rr) = match kind {
                Hz::Man | Hz::Woman => (88. + f * 62., 34.),
                Hz::Bucket => (r.f(120., 160.) + f * 80., 27.),
                Hz::Bubble => (r.f(60., 90.) + f * 40., 32.),
            };
            if matches!(kind, Hz::Man | Hz::Woman) {
                lanes.push(Lane { y, kind, v, gap: SPAN, off: r.f(200., 1080.), r: rr });
                continue;
            }
            let per = 3 + r.i(2) + (n > 17) as usize;
            lanes.push(Lane { y, kind, v: v * sg, gap: SPAN / per as f32, off: r.f(0., SPAN), r: rr });
        }
        let q = r.i(k - 1);
        let duck = vec2(r.f(180., 1100.), (lanes[q].y + lanes[q + 1].y) / 2.);
        Sim { n, run: vec![0.; k], lanes, who: 0, p: vec2(640., BOTTOM), fx: 1., walk: 0., moving: false, shield: false, inv: 0., st: [0; 5], duck: Some(duck), got: false, time: 0., over: false, ev: vec![] }
    }
    pub fn dog(&self) -> usize {
        ORDER[self.who.min(4)]
    }
    pub fn out(&self) -> usize {
        self.st.iter().filter(|s| **s == 1).count()
    }
    pub fn stars3(&self) -> [bool; 3] {
        [true, self.out() == 5, self.got]
    }
    pub fn things(&self, i: usize) -> impl Iterator<Item = Vec2> + '_ {
        let l = &self.lanes[i];
        let walks = matches!(l.kind, Hz::Man | Hz::Woman);
        (0..(SPAN / l.gap).round() as i32).map(move |j| vec2(if walks { l.off + self.run[i] } else { (l.off + self.run[i] + j as f32 * l.gap).rem_euclid(SPAN) - 110. }, l.y))
    }
    pub fn speed(id: usize) -> f32 {
        [185., 200., 200., 230., 265.][id]
    }
    pub fn smooth(&self, old: &Sim, t: f32) -> Sim {
        let mut s = self.clone();
        s.p = between(old.p, s.p, t);
        for (a, b) in s.run.iter_mut().zip(&old.run) {
            *a = b + (*a - b) * t;
        }
        s
    }
    fn next(&mut self, how: u8) {
        self.st[self.dog()] = how;
        self.who += 1;
        self.shield = self.who < 5 && self.dog() == SNOOPY;
        self.p = vec2(640., BOTTOM);
        self.inv = 0.;
        if self.who == 5 {
            self.over = true;
            self.ev.push(if self.out() >= 3 { Ev::Win } else { Ev::Lose });
        }
    }
    pub fn step(&mut self, dir: Vec2) {
        self.ev.clear();
        if self.over {
            return;
        }
        self.time += DT;
        self.inv = (self.inv - DT).max(0.);
        let id = self.dog();
        for (i, l) in self.lanes.iter().enumerate() {
            // nobody can run after sweet Joy
            let slow = id == JOY && matches!(l.kind, Hz::Man | Hz::Woman);
            if matches!(l.kind, Hz::Man | Hz::Woman) {
                // they walk after the dog, quicker when it is near
                let d = self.p.x - l.off - self.run[i];
                let near = (self.p.y - l.y).abs() < 130.;
                self.run[i] += d.clamp(-1., 1.) * l.v * DT * if slow { 0.4 } else { 1. } * if near { 1. } else { 0.55 };
            } else {
                self.run[i] += l.v * DT;
            }
        }
        let d = dir.clamp_length_max(1.) * Sim::speed(id) * DT;
        self.p = vec2((self.p.x + d.x).clamp(40., 1240.), (self.p.y + d.y).min(BOTTOM + 20.));
        self.moving = d.length() > 0.1;
        self.walk += d.length();
        if d.x.abs() > 0.3 {
            self.fx = d.x.signum();
        }
        if let Some(q) = self.duck {
            if q.distance(self.p) < 40. {
                self.duck = None;
                self.got = true;
                self.ev.push(Ev::Duck(q));
            }
        }
        if self.p.y < TOP {
            let p = self.p;
            self.ev.push(Ev::Out(p));
            self.next(1);
            return;
        }
        if self.inv > 0. {
            return;
        }
        let rad = [20., 15., 17., 15., 11.][id];
        for i in 0..self.lanes.len() {
            if id == JENNY && self.lanes[i].kind == Hz::Bubble {
                continue;
            }
            let r = self.lanes[i].r;
            let me = self.p;
            if self.things(i).any(|q| ((q.x - me.x) / (r + rad)).powi(2) + ((q.y - me.y) / (20. + rad * 0.5)).powi(2) < 1.) {
                if self.shield {
                    self.shield = false;
                    self.inv = 1.4;
                    self.ev.push(Ev::Bump(me));
                } else {
                    self.ev.push(Ev::Caught(me));
                    self.next(2);
                }
                return;
            }
        }
    }
    /// Tries small plans in a copy of the game.
    pub fn bot(&self) -> Vec2 {
        let goal = match self.duck {
            Some(q) if self.who < 4 => q,
            _ => vec2(self.p.x, TOP - 30.),
        };
        let mut best = (-1e9, Vec2::ZERO);
        for a in 0..9 {
            let d = if a == 8 { Vec2::ZERO } else { vec2((a as f32 * 0.7854).cos(), (a as f32 * 0.7854).sin()) };
            let mut c = self.clone();
            let mut sc = 0.;
            for i in 0..14 {
                c.step(d);
                if c.who != self.who || c.shield != self.shield {
                    sc = if c.st[self.dog()] == 1 { 1e4 } else { -1e4 + i as f32 };
                    break;
                }
            }
            if sc == 0. {
                // from there, is there any way to stay safe?
                let ok = [Vec2::ZERO, vec2(0., -1.), vec2(0., 1.), vec2(-1., 0.), vec2(1., 0.)].iter().any(|e| {
                    let mut b = c.clone();
                    (0..34).all(|_| {
                        b.step(*e);
                        (b.who == c.who && b.shield == c.shield) || b.st[self.dog()] == 1
                    })
                });
                sc = if ok { 0. } else { -5e3 } - c.p.distance(goal) - if a == 8 { 2. } else { 0. };
            }
            if sc > best.0 {
                best = (sc, d);
            }
        }
        best.1
    }
}
pub fn trial(n: usize, seed: u32) -> (bool, i32, f32) {
    let mut s = Sim::with(n, seed);
    let mut d = Vec2::ZERO;
    let mut k = 0;
    while !s.over && s.time < 120. {
        if k % 5 == 0 {
            d = s.bot();
        }
        k += 1;
        s.step(d);
    }
    (s.over && s.out() >= 3, s.stars3().iter().filter(|q| **q).count() as i32, s.time)
}
