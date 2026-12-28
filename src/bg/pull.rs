//! The Pack Pulls Together: just enough strength, and nobody gets too tired.
use super::*;
/// Strength of each dog: Snoopy, Joy, Winnie, Jenny, Puppy.
pub const POWER: [i32; 5] = [5, 2, 3, 2, 1];
/// More than this over the weight, and the rope slips.
pub const SLACK: i32 = 2;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ev {
    Slip,
    Tired(usize),
    Win,
    Lose,
}
#[derive(Clone)]
pub struct Sim {
    pub n: usize,
    /// weight on each part of the way
    pub road: Vec<i32>,
    pub on: [bool; 5],
    pub st: [f32; 5],
    pub out: [bool; 5],
    pub pos: f32,
    pub strain: f32,
    pub hearts: i32,
    pub tired: usize,
    pub time: f32,
    pub v: f32,
    pub over: bool,
    pub ev: Vec<Ev>,
}
impl Sim {
    pub fn new(n: usize) -> Sim {
        let mut r = Rng::new(n as u32 * 19 + 3);
        let k = 6 + n / 4;
        let top = 5 + n / 5;
        let mut road = vec![];
        while road.len() < k {
            let w = 2 + r.i(top) as i32;
            if road.last() != Some(&w) {
                road.push(w.min(11));
            }
        }
        Sim { n, road, on: [false; 5], st: [1.; 5], out: [false; 5], pos: 0., strain: 0., hearts: 3, tired: 0, time: 0., v: 0., over: false, ev: vec![] }
    }
    pub fn part(&self) -> usize {
        ((self.pos * self.road.len() as f32) as usize).min(self.road.len() - 1)
    }
    pub fn weight(&self) -> i32 {
        self.road[self.part()]
    }
    pub fn force(&self) -> i32 {
        (0..5).filter(|i| self.on[*i]).map(|i| POWER[i]).sum()
    }
    pub fn stars3(&self) -> [bool; 3] {
        [true, self.hearts == 3, self.tired == 0]
    }
    pub fn toggle(&mut self, i: usize) -> bool {
        if self.out[i] || self.over {
            return false;
        }
        self.on[i] = !self.on[i];
        true
    }
    pub fn step(&mut self) {
        self.ev.clear();
        if self.over {
            return;
        }
        self.time += DT;
        for i in 0..5 {
            if self.on[i] {
                self.st[i] -= DT * 0.105;
                if self.st[i] <= 0. {
                    self.on[i] = false;
                    self.out[i] = true;
                    self.tired += 1;
                    self.ev.push(Ev::Tired(i));
                }
            } else {
                self.st[i] = (self.st[i] + DT * 0.15).min(1.);
                if self.st[i] > 0.55 {
                    self.out[i] = false;
                }
            }
        }
        let (f, w) = (self.force(), self.weight());
        let k = self.road.len() as f32;
        // nobody pulls: Snoopy's rope is tied to a tree, nothing moves
        let want = if f == 0 { 0. } else if f >= w { (0.34 + 0.05 * (f - w) as f32) / k } else { -0.05 * (w - f) as f32 / k };
        self.v += (want - self.v) * 5. * DT;
        self.pos = (self.pos + self.v * DT).max(0.);
        if f > w + SLACK {
            self.strain += DT * (0.25 + 0.12 * (f - w - SLACK) as f32);
        } else {
            self.strain = (self.strain - DT * 0.6).max(0.);
        }
        if self.strain >= 1. {
            self.strain = 0.;
            self.on = [false; 5];
            self.hearts -= 1;
            self.v = -0.2 / k;
            self.ev.push(Ev::Slip);
            if self.hearts <= 0 {
                self.over = true;
                self.ev.push(Ev::Lose);
                return;
            }
        }
        if self.pos >= 1. {
            self.over = true;
            self.ev.push(Ev::Win);
        }
    }
    /// The team a clever player would choose now.
    pub fn bot(&self) -> [bool; 5] {
        let w = self.weight();
        let mut best = (-1e9, [false; 5]);
        for m in 0..32 {
            let t: [bool; 5] = std::array::from_fn(|i| m >> i & 1 == 1);
            let f: i32 = (0..5).filter(|i| t[*i]).map(|i| POWER[i]).sum();
            if f != 0 && (f < w || f > w + SLACK) {
                continue;
            }
            let low = (0..5).filter(|i| t[*i]).map(|i| if self.out[i] { 0. } else { self.st[i] - if self.on[i] { 0. } else { 0.12 } }).fold(1., f32::min);
            let sc = if f == 0 { 0.2 } else if low < 0.1 { -1. } else { low + 0.1 };
            if sc > best.0 {
                best = (sc, t);
            }
        }
        best.1
    }
}
pub fn trial(n: usize) -> (bool, i32, f32) {
    let mut s = Sim::new(n);
    let mut k = 0;
    while !s.over && s.time < 200. {
        if k % 18 == 0 {
            let t = s.bot();
            for i in 0..5 {
                if s.on[i] != t[i] {
                    s.toggle(i);
                }
            }
        }
        k += 1;
        s.step();
    }
    (s.over && s.hearts > 0, s.stars3().iter().filter(|q| **q).count() as i32, s.time)
}
