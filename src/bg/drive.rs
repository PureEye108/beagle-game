//! The drive of the Tet Road Trip: steer the car, and let every dog use its power.
//! Snoopy barks animals off the road, Joy calms the traffic, Winnie sniffs through fog,
//! Jenny lifts the car over a gap, Puppy makes it race through hay.
use super::*;
use macroquad::math::{vec2, Vec2};
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum It {
    Pot,
    Rock,
    Cone,
    /// motorbike coming towards the car
    Bike,
    /// walks across the road
    Hen,
    Gift(u8),
    /// somebody who is alone at Tet
    Friend,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Block {
    Herd,
    Jam,
    Fog,
    Gap,
    Hay,
}
impl Block {
    pub fn who(self) -> usize {
        match self {
            Block::Herd => SNOOPY,
            Block::Jam => JOY,
            Block::Fog => WINNIE,
            Block::Gap => JENNY,
            Block::Hay => PUPPY,
        }
    }
}
#[derive(Clone, Copy)]
pub struct Thing {
    pub kind: It,
    pub p: Vec2,
    pub v: Vec2,
    /// taken, scared away or knocked over
    pub off: bool,
    pub t: f32,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ev {
    Hit(Vec2),
    Gift(Vec2),
    Friend(Vec2),
    Power(usize),
    Smash(Vec2),
    Clear(Vec2),
    Rest,
    Win,
}
pub const TOP: f32 = 350.;
pub const LOW: f32 = 578.;
const MID: f32 = (TOP + LOW) / 2.;
pub const LANE: f32 = (LOW - TOP) / 3.;
pub const CAR: f32 = 104.;
pub const GAP: f32 = 250.;
pub const FOG: f32 = 1500.;
#[derive(Clone)]
pub struct Sim {
    pub n: usize,
    pub x: f32,
    pub y: f32,
    pub v: f32,
    pub base: f32,
    pub things: Vec<Thing>,
    /// place, kind, solved
    pub blocks: Vec<(f32, Block, bool)>,
    pub len: f32,
    pub cd: [f32; 5],
    pub full: [f32; 5],
    /// time left of each power
    pub on: [f32; 5],
    pub lift: f32,
    pub hearts: i32,
    pub bumps: usize,
    pub inv: f32,
    pub rest: f32,
    pub gifts: usize,
    pub all: usize,
    pub friend: bool,
    /// seconds the car has been waiting in front of something
    pub wait: f32,
    pub time: f32,
    pub over: bool,
    pub ev: Vec<Ev>,
}
impl Sim {
    /// `front` = dogs in the front row: they are ready again sooner.
    pub fn new(n: usize, front: &[usize]) -> Sim {
        let mut r = Rng::new(n as u32 * 53 + 8);
        let base = 300. + n as f32 * 5.;
        let segs = 11 + n / 3;
        let mut things = vec![];
        let mut blocks: Vec<(f32, Block, bool)> = vec![];
        let kinds = [Block::Herd, Block::Gap, Block::Jam, Block::Hay, Block::Fog];
        let count = if n < 5 { 2 } else { 3 + n / 10 };
        let mut bag: Vec<Block> = vec![];
        let every = segs / count;
        let mut x = 900.;
        let mut lane = 1usize;
        let friend_at = 3 + r.i(segs - 5);
        for s in 0..segs {
            if s % every == every - 1 && blocks.len() < count {
                if bag.is_empty() {
                    bag = if n < 5 { vec![kinds[n]] } else { kinds.to_vec() };
                    r.shuffle(&mut bag);
                }
                let k = bag.pop().unwrap();
                blocks.push((x + 200., k, false));
                if k != Block::Fog {
                    x += 760.;
                    continue;
                }
            }
            // two rows of things, always with a free way through
            for q in 0..2 {
                let gx = x + q as f32 * 330.;
                let to = (lane as i32 + r.i(3) as i32 - 1).clamp(0, 3) as usize;
                lane = to;
                let busy = 1 + (n > 6) as usize + (n > 18 && r.i(2) == 0) as usize;
                let mut l: Vec<usize> = (0..4).filter(|i| *i != to).collect();
                r.shuffle(&mut l);
                for i in l.into_iter().take(busy) {
                    let y = TOP + i as f32 * LANE;
                    let k = match r.i(if n < 2 { 6 } else { 9 }) {
                        0 | 1 => It::Pot,
                        2 | 3 => It::Rock,
                        4 | 5 => It::Cone,
                        6 | 7 => It::Bike,
                        _ => It::Hen,
                    };
                    let v = match k {
                        // the farther away it starts, the longer it rides: meet it near its place
                        It::Bike => vec2(-60. - n as f32, 0.),
                        It::Hen => vec2(0., if r.i(2) == 0 { 34. } else { -34. }),
                        _ => Vec2::ZERO,
                    };
                    things.push(Thing { kind: k, p: vec2(gx + r.f(-30., 30.), y), v, off: false, t: 0. });
                }
                if r.i(3) > 0 {
                    things.push(Thing { kind: It::Gift(r.i(3) as u8), p: vec2(gx + 40., TOP + to as f32 * LANE), v: Vec2::ZERO, off: false, t: 0. });
                }
            }
            if s == friend_at {
                things.push(Thing { kind: It::Friend, p: vec2(x + 560., TOP - 34.), v: Vec2::ZERO, off: false, t: 0. });
                x += 260.;
            }
            x += 700. + base * 0.35;
        }
        let all = things.iter().filter(|t| matches!(t.kind, It::Gift(_))).count();
        let full = std::array::from_fn(|i| if front.contains(&i) { 5.5 } else { 8.5 });
        Sim { n, x: 0., y: TOP + LANE, v: 0., base, things, blocks, len: x + 500., cd: [0.; 5], full, on: [0.; 5], lift: 0., hearts: 3, bumps: 0, inv: 0., rest: 0., gifts: 0, all, friend: false, wait: 0., time: 0., over: false, ev: vec![] }
    }
    pub fn stars3(&self) -> [bool; 3] {
        [true, self.bumps <= 1, self.friend]
    }
    pub fn smooth(&self, old: &Sim, t: f32) -> Sim {
        let mut s = self.clone();
        s.x = old.x + (s.x - old.x) * t;
        s.y = old.y + (s.y - old.y) * t;
        s.lift = old.lift + (s.lift - old.lift) * t;
        for (a, b) in s.things.iter_mut().zip(&old.things) {
            a.p = between(b.p, a.p, t);
        }
        s
    }
    /// How thick the fog is here, 0 to 1.
    pub fn fog(&self) -> f32 {
        self.blocks.iter().filter(|b| b.1 == Block::Fog).map(|b| {
            let d = self.x - b.0 + 500.;
            (d / 300.).min((FOG + 300. - d) / 300.).clamp(0., 1.)
        }).fold(0., f32::max)
    }
    /// The next thing that closes the whole road.
    pub fn ahead(&self) -> Option<(f32, Block)> {
        self.blocks.iter().filter(|b| !b.2 && b.1 != Block::Fog).map(|b| (b.0 - self.x, b.1)).find(|b| b.0 > -10.)
    }
    pub fn power(&mut self, id: usize) -> bool {
        if self.cd[id] > 0. || self.over || self.rest > 0. {
            return false;
        }
        self.cd[id] = self.full[id];
        self.on[id] = [0.9, 3., 7., 1.5, 1.8][id];
        self.ev.push(Ev::Power(id));
        let x = self.x;
        match id {
            SNOOPY | JOY => {
                for t in &mut self.things {
                    let mine = if id == SNOOPY { t.kind == It::Hen } else { t.kind == It::Bike };
                    if mine && t.p.x > x - 60. && t.p.x < x + 1000. {
                        t.off = true;
                    }
                }
                let b = if id == SNOOPY { Block::Herd } else { Block::Jam };
                for q in &mut self.blocks {
                    if q.1 == b && !q.2 && q.0 - x < 950. && q.0 > x - 100. {
                        q.2 = true;
                        self.ev.push(Ev::Clear(vec2(q.0, (TOP + LOW) / 2.)));
                    }
                }
            }
            _ => {}
        }
        true
    }
    pub fn step(&mut self, d: Vec2) {
        if self.over {
            return;
        }
        self.time += DT;
        if self.rest > 0. {
            // everybody stretches their legs, then on they go
            self.rest -= DT;
            self.v = 0.;
            if self.rest <= 0. {
                self.hearts = 3;
                self.inv = 2.;
            }
            return;
        }
        for i in 0..5 {
            self.cd[i] = (self.cd[i] - DT).max(0.);
            self.on[i] = (self.on[i] - DT).max(0.);
        }
        self.inv = (self.inv - DT).max(0.);
        let zoom = self.on[PUPPY] > 0.;
        let mut want = self.base * (1. + d.x.clamp(-1., 1.) * if d.x > 0. { 0.3 } else { 0.45 });
        if zoom {
            want = self.base * 1.75;
        }
        if self.inv > 1.2 {
            want *= 0.4;
        }
        // over a gap the fan must hold on
        let nose = self.x + CAR;
        let over_gap = self.blocks.iter().any(|b| b.1 == Block::Gap && nose > b.0 - 10. && self.x - CAR < b.0 + GAP);
        if over_gap && self.lift > 0.3 {
            self.on[JENNY] = self.on[JENNY].max(0.12);
            want = want.max(self.base);
        }
        let up = self.on[JENNY] > 0.;
        self.lift = (self.lift + if up { DT * 3.6 } else { -DT * 3. }).clamp(0., 1.);
        self.v += (want - self.v) * 3. * DT;
        let mut nx = self.x + self.v * DT;
        let mut waits = false;
        for b in &mut self.blocks {
            if b.2 || b.1 == Block::Fog || b.0 < self.x - 40. {
                continue;
            }
            if b.1 == Block::Gap && self.lift > 0.3 {
                if self.x - CAR > b.0 {
                    b.2 = true;
                }
                continue;
            }
            if b.1 == Block::Hay && zoom {
                if nx + CAR > b.0 {
                    b.2 = true;
                    self.ev.push(Ev::Smash(vec2(b.0, self.y)));
                }
                continue;
            }
            // brake softly in front of it
            let room = b.0 - 30. - CAR - self.x;
            if room < 190. {
                self.v = self.v.min((room * 2.2).max(0.));
                nx = self.x + self.v * DT;
                waits = room < 40.;
            }
        }
        self.wait = if waits { self.wait + DT } else { 0. };
        self.x = nx;
        self.y = (self.y + d.y.clamp(-1., 1.) * 330. * DT * if waits { 0.6 } else { 1. }).clamp(TOP - 12., LOW + 8.);
        let me = vec2(self.x, self.y);
        let sniff = self.on[WINNIE] > 0.;
        let mut hit = None;
        for t in &mut self.things {
            if t.p.x < self.x - 500. || t.p.x > self.x + 1300. {
                continue;
            }
            if t.off {
                t.t += DT;
                match t.kind {
                    It::Hen => t.p.y += if t.p.y < MID { -240. } else { 240. } * DT,
                    It::Bike => t.p += vec2(-60., if t.p.y < MID { -110. } else { 110. }) * DT * (1. - t.t).max(0.),
                    _ => {}
                }
                continue;
            }
            t.p += t.v * DT;
            if t.kind == It::Hen && (t.p.y < TOP - 6. || t.p.y > LOW + 4.) {
                t.v.y = -t.v.y;
                t.p.y = t.p.y.clamp(TOP - 6., LOW + 4.);
            }
            let q = (t.p - me).abs();
            match t.kind {
                It::Gift(_) => {
                    if sniff && q.x < 380. && t.p.x > self.x - 60. {
                        t.p += (me - t.p).normalize_or_zero() * 620. * DT;
                    }
                    if q.x < CAR + 16. && q.y < 40. {
                        t.off = true;
                        self.gifts += 1;
                        self.ev.push(Ev::Gift(t.p));
                    }
                }
                It::Friend => {
                    if q.x < CAR + 20. && self.y < TOP + 44. && self.lift < 0.5 {
                        t.off = true;
                        self.friend = true;
                        self.ev.push(Ev::Friend(t.p));
                    }
                }
                k => {
                    let (w, h) = match k {
                        It::Pot => (30., 15.),
                        It::Rock => (24., 18.),
                        It::Cone => (15., 16.),
                        It::Bike => (36., 17.),
                        _ => (14., 14.),
                    };
                    if q.x < CAR - 8. + w && q.y < 15. + h && self.lift < 0.45 {
                        if zoom {
                            t.off = true;
                            t.t = 9.;
                            self.ev.push(Ev::Smash(t.p));
                        } else if self.inv <= 0. {
                            t.off = true;
                            t.t = 9.;
                            hit = Some(t.p);
                        }
                    }
                }
            }
        }
        if let Some(p) = hit {
            self.hearts -= 1;
            self.bumps += 1;
            self.inv = 1.8;
            self.v *= 0.3;
            self.ev.push(Ev::Hit(p));
            if self.hearts <= 0 {
                self.rest = 2.6;
                self.ev.push(Ev::Rest);
            }
        }
        if self.x > self.len {
            self.over = true;
            self.ev.push(Ev::Win);
        }
    }
    pub fn to(&self, y: f32) -> Vec2 {
        vec2(0., ((y - self.y) / 6.).clamp(-1., 1.))
    }
    /// (where to drive, power to use)
    pub fn bot(&self) -> (f32, Option<usize>) {
        let mut pw = None;
        if let Some((d, b)) = self.ahead() {
            let near = match b {
                Block::Gap => 210.,
                Block::Hay => 330.,
                _ => 600.,
            };
            if d < near && self.cd[b.who()] <= 0. {
                pw = Some(b.who());
            }
        }
        if self.fog() > 0.4 && self.cd[WINNIE] <= 0. && self.on[WINNIE] <= 0. {
            pw = Some(WINNIE);
        }
        let mut best = (-1e9, 0.);
        for k in 0..11 {
            let y = TOP - 8. + (LOW - TOP + 12.) * k as f32 / 10.;
            let mut c = self.clone();
            let mut sc = -(y - self.y).abs() * 0.004;
            for i in 0..100 {
                c.ev.clear();
                c.step(c.to(y));
                for e in &c.ev {
                    sc += match e {
                        Ev::Hit(_) => -60. + i as f32 * 0.3,
                        Ev::Gift(_) => 2.,
                        Ev::Friend(_) => 40.,
                        _ => 0.,
                    };
                }
            }
            if sc > best.0 {
                best = (sc, y);
            }
        }
        (best.1, pw)
    }
}
pub fn trial(n: usize) -> (bool, i32, f32) {
    let t = trip::Sim::new(n);
    let mut s = Sim::new(n, &t.sol[..3]);
    let mut y = s.y;
    let mut k = 0;
    while !s.over && s.time < 200. {
        s.ev.clear();
        if k % 8 == 0 {
            let (e, p) = s.bot();
            y = e;
            if let Some(p) = p {
                s.power(p);
            }
        }
        k += 1;
        s.step(s.to(y));
    }
    (s.over, s.stars3().iter().filter(|q| **q).count() as i32, s.time)
}
