//! Dinner Time: food falls from the table; everybody must get enough, the hungry guest too.
use super::*;
/// 0..4 good (sausage, carrot, egg, fish, rice), 5..8 bad for dogs (chocolate, onion, chili, grapes)
#[derive(Clone, Copy)]
pub struct Item {
    pub born: f32,
    pub x: f32,
    pub v: f32,
    pub kind: u8,
    pub done: bool,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ev {
    Yum(usize),
    Full(usize),
    Bad(usize),
    Drop(f32),
    Win,
    Lose,
}
/// Bowls from left to right; 5 is the guest.
pub const ROW: [usize; 6] = [SNOOPY, WINNIE, JOY, JENNY, PUPPY, 5];
pub const GAP: f32 = 104.;
pub const Y: f32 = 560.;
pub const Y0: f32 = 120.;
#[derive(Clone)]
pub struct Sim {
    pub n: usize,
    pub x: f32,
    pub need: [i32; 6],
    pub got: [i32; 6],
    pub items: Vec<Item>,
    next: f32,
    pub hearts: i32,
    pub time: f32,
    pub over: bool,
    pub ev: Vec<Ev>,
    rng: Rng,
}
impl Sim {
    pub fn new(n: usize) -> Sim {
        let k = 2 + n as i32 / 10;
        let need = [k + 1, k, k, k, k, 1 + n as i32 / 12];
        Sim { n, x: 640., need, got: [0; 6], items: vec![], next: 1., hearts: 3, time: 0., over: false, ev: vec![], rng: Rng::new(n as u32 * 7 + 21 + (n == 27) as u32 * 500) }
    }
    pub fn bowl(&self, i: usize) -> f32 {
        self.x + (i as f32 - 2.5) * GAP
    }
    pub fn y(&self, q: &Item) -> f32 {
        Y0 + (self.time - q.born) * q.v
    }
    pub fn fed(&self) -> bool {
        (0..5).all(|i| self.got[i] >= self.need[i])
    }
    pub fn stars3(&self) -> [bool; 3] {
        [true, self.hearts == 3, self.got[5] >= self.need[5]]
    }
    pub fn smooth(&self, old: &Sim, t: f32) -> Sim {
        let mut s = self.clone();
        s.x = old.x + (s.x - old.x) * t;
        s.time = old.time + (s.time - old.time) * t;
        s
    }
    pub fn step(&mut self, to: f32) {
        self.ev.clear();
        if self.over {
            return;
        }
        self.time += DT;
        let f = self.n as f32 / 29.;
        // `to` is a direction from -1 to 1
        self.x = (self.x + to.clamp(-1., 1.) * 660. * DT).clamp(300., 980.);
        self.next -= DT;
        if self.next <= 0. {
            self.next = self.rng.f(1.15, 1.5) - 0.52 * f;
            let bad = self.rng.i(100) < 9 + self.n / 2;
            let kind = if bad { 5 + self.rng.i(4) as u8 } else { self.rng.i(5) as u8 };
            let v = self.rng.f(150., 185.) + 95. * f;
            // above the place of somebody who is still hungry
            let mut hungry: Vec<usize> = (0..6).filter(|i| self.got[*i] < self.need[*i]).collect();
            if hungry.is_empty() {
                hungry.push(2);
            }
            let i = hungry[self.rng.i(hungry.len())];
            let x = (640. + self.rng.f(-300., 300.) + (i as f32 - 2.5) * GAP).clamp(70., 1210.);
            self.items.push(Item { born: self.time, x, v, kind, done: false });
        }
        for k in 0..self.items.len() {
            let q = self.items[k];
            if q.done || self.y(&q) < Y {
                continue;
            }
            self.items[k].done = true;
            match (0..6).find(|i| (self.bowl(*i) - q.x).abs() < 44.) {
                Some(i) if q.kind >= 5 => {
                    self.hearts -= 1;
                    self.ev.push(Ev::Bad(i));
                }
                Some(i) => {
                    if self.got[i] >= self.need[i] {
                        self.ev.push(Ev::Full(i));
                    } else {
                        self.got[i] += 1;
                        self.ev.push(Ev::Yum(i));
                    }
                }
                None if q.kind < 5 => self.ev.push(Ev::Drop(q.x)),
                None => {}
            }
        }
        self.items.retain(|q| !q.done);
        if self.hearts <= 0 {
            self.over = true;
            self.ev.push(Ev::Lose);
        } else if self.fed() && (self.got[5] >= self.need[5] || self.time > 100.) {
            self.over = true;
            self.ev.push(Ev::Win);
        }
    }
    pub fn bot(&self) -> f32 {
        let mut best = (-1e9, self.x);
        for k in 0..69 {
            let x = 300. + k as f32 * 10.;
            let mut sc = -(x - self.x).abs() * 0.004;
            let mut first = true;
            let mut its: Vec<&Item> = self.items.iter().collect();
            its.sort_by(|a, b| self.y(b).total_cmp(&self.y(a)));
            for q in its {
                let eta = (Y - self.y(q)) / q.v;
                if !first && eta > 0.9 {
                    continue;
                }
                first = false;
                if (x - self.x).abs() > eta * 640. + 8. {
                    sc -= 3.;
                }
                let hit = (0..6).find(|i| (x + (*i as f32 - 2.5) * GAP - q.x).abs() < 50.);
                let sure = (0..6).find(|i| (x + (*i as f32 - 2.5) * GAP - q.x).abs() < 34.);
                let w = 1. / (0.3 + eta);
                if q.kind >= 5 {
                    if hit.is_some() {
                        sc -= 9. * w;
                    }
                } else if let Some(i) = sure {
                    if self.got[i] < self.need[i] {
                        sc += (2. + (i == 5) as i32 as f32) * w;
                    }
                }
            }
            if sc > best.0 {
                best = (sc, x);
            }
        }
        ((best.1 - self.x) / 11.).clamp(-1., 1.)
    }
}
pub fn trial(n: usize) -> (bool, i32, f32) {
    let mut s = Sim::new(n);
    while !s.over && s.time < 150. {
        let d = s.bot();
        s.step(d);
    }
    (s.over && s.hearts > 0, s.stars3().iter().filter(|q| **q).count() as i32, s.time)
}
