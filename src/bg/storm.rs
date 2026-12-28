//! Night of the Storm: Joy looks for her family in the dark house. Every dog she finds makes the light bigger.
use super::*;
use std::collections::VecDeque;
pub type P = (i32, i32);
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ev {
    Found(usize, P),
    Kitten(P),
    Candle(P),
    Flash,
    Scared,
    Win,
}
#[derive(Clone)]
pub struct Sim {
    pub n: usize,
    pub w: i32,
    pub h: i32,
    pub wall: Vec<bool>,
    pub bed: P,
    /// dog number, place, found
    pub lost: Vec<(usize, P, bool)>,
    pub kitten: (P, bool),
    pub candles: Vec<P>,
    pub trail: VecDeque<P>,
    pub order: Vec<usize>,
    pub cd: f32,
    pub courage: f32,
    pub fright: usize,
    pub next: f32,
    pub time: f32,
    pub over: bool,
    pub ev: Vec<Ev>,
}
pub const STEP: f32 = 0.17;
/// The kitten walks in the line as number 9.
pub const KIT: usize = 9;
impl Sim {
    pub fn new(n: usize) -> Sim {
        let mut r = Rng::new(n as u32 * 23 + 9);
        let (w, h) = [(11, 7), (13, 7), (15, 9), (17, 9), (19, 9), (21, 11)][n / 5];
        let mut wall = vec![true; (w * h) as usize];
        let id = |p: P| (p.1 * w + p.0) as usize;
        let start = (1, 1 + 2 * r.i((h as usize - 1) / 2) as i32);
        let mut st = vec![start];
        wall[id(start)] = false;
        while let Some(p) = st.last().copied() {
            let mut o: Vec<P> = [(2, 0), (0, 2), (-2, 0), (0, -2)].iter().map(|d| (p.0 + d.0, p.1 + d.1)).filter(|q| q.0 > 0 && q.1 > 0 && q.0 < w - 1 && q.1 < h - 1 && wall[id(*q)]).collect();
            if o.is_empty() {
                st.pop();
                continue;
            }
            let q = o.swap_remove(r.i(o.len()));
            wall[id(q)] = false;
            wall[id(((p.0 + q.0) / 2, (p.1 + q.1) / 2))] = false;
            st.push(q);
        }
        // open more doors, so there are ways around
        for _ in 0..(w * h) as usize / 7 {
            let p = (1 + r.i(w as usize - 2) as i32, 1 + r.i(h as usize - 2) as i32);
            let a = wall[id(p)] && !wall[id((p.0 - 1, p.1))] && !wall[id((p.0 + 1, p.1))];
            let b = wall[id(p)] && !wall[id((p.0, p.1 - 1))] && !wall[id((p.0, p.1 + 1))];
            if a != b {
                wall[id(p)] = false;
            }
        }
        let mut s = Sim { n, w, h, wall, bed: start, lost: vec![], kitten: ((0, 0), false), candles: vec![], trail: VecDeque::from([start]), order: vec![], cd: 0., courage: 1., fright: 0, next: 3.5, time: 0., over: false, ev: vec![] };
        let f = s.field(start);
        let mut free: Vec<P> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|p| !s.wall[(p.1 * w + p.0) as usize] && f[(p.1 * w + p.0) as usize] > 4).collect();
        r.shuffle(&mut free);
        let mut take = |far: i32| {
            let i = free.iter().position(|p| f[(p.1 * w + p.0) as usize] >= far).unwrap_or(0);
            let p = free.remove(i);
            free.retain(|q| (q.0 - p.0).abs() + (q.1 - p.1).abs() > 2);
            p
        };
        for (i, d) in [PUPPY, JENNY, WINNIE, SNOOPY].iter().enumerate() {
            s.lost.push((*d, take(5 + i as i32 * 2), false));
        }
        s.kitten.0 = take(6);
        for _ in 0..1 + n / 9 {
            s.candles.push(take(4));
        }
        s
    }
    pub fn i(&self, p: P) -> usize {
        (p.1 * self.w + p.0) as usize
    }
    pub fn free(&self, p: P) -> bool {
        p.0 >= 0 && p.1 >= 0 && p.0 < self.w && p.1 < self.h && !self.wall[self.i(p)]
    }
    pub fn field(&self, to: P) -> Vec<i32> {
        let mut f = vec![i32::MAX; self.wall.len()];
        f[self.i(to)] = 0;
        let mut q = VecDeque::from([to]);
        while let Some(p) = q.pop_front() {
            for d in adv::D4 {
                let r = (p.0 + d.0, p.1 + d.1);
                if self.free(r) && f[self.i(r)] == i32::MAX {
                    let v = f[self.i(p)] + 1;
                    let i = self.i(r);
                    f[i] = v;
                    q.push_back(r);
                }
            }
        }
        f
    }
    pub fn me(&self) -> P {
        *self.trail.back().unwrap()
    }
    /// How far she can see, in tiles.
    pub fn light(&self) -> f32 {
        (1.75 + 0.55 * self.order.len() as f32) * (0.55 + 0.45 * self.courage)
    }
    pub fn stars3(&self) -> [bool; 3] {
        [true, self.fright == 0, self.kitten.1]
    }
    pub fn step(&mut self, d: P) {
        self.ev.clear();
        if self.over {
            return;
        }
        self.time += DT;
        self.cd -= DT;
        self.next -= DT;
        if self.next <= 0. {
            self.next = 5.5 + (self.time * 1.7).sin() * 1.5;
            self.ev.push(Ev::Flash);
        }
        let near = self.candles.contains(&self.me()) || self.me() == self.bed;
        self.courage = if near { (self.courage + DT * 0.9).min(1.) } else { self.courage - DT / (26. + 5. * self.order.len() as f32) };
        if self.courage <= 0. {
            // too dark: she runs back to the bed for a moment; who was found stays with her
            self.courage = 0.8;
            self.fright += 1;
            self.trail = VecDeque::from([self.bed]);
            self.ev.push(Ev::Scared);
            self.cd = 0.8;
            return;
        }
        if d == (0, 0) || self.cd > 0. {
            return;
        }
        let p = self.me();
        let q = (p.0 + d.0, p.1 + d.1);
        if !self.free(q) {
            return;
        }
        self.cd = STEP;
        self.trail.push_back(q);
        while self.trail.len() > 8 {
            self.trail.pop_front();
        }
        if self.candles.contains(&q) {
            self.ev.push(Ev::Candle(q));
        }
        for l in &mut self.lost {
            if l.1 == q && !l.2 {
                l.2 = true;
                self.order.push(l.0);
                self.courage = (self.courage + 0.5).min(1.);
                self.ev.push(Ev::Found(l.0, q));
            }
        }
        if self.kitten.0 == q && !self.kitten.1 {
            self.kitten.1 = true;
            self.order.push(KIT);
            self.courage = (self.courage + 0.5).min(1.);
            self.ev.push(Ev::Kitten(q));
        }
        if q == self.bed && self.lost.iter().all(|l| l.2) {
            self.over = true;
            self.ev.push(Ev::Win);
        }
    }
    pub fn bot(&self) -> P {
        let f0 = self.field(self.me());
        let mut goals: Vec<P> = self.lost.iter().filter(|l| !l.2).map(|l| l.1).collect();
        if !self.kitten.1 {
            goals.push(self.kitten.0);
        }
        if goals.is_empty() {
            goals.push(self.bed);
        }
        let lamp = self.candles.iter().chain([&self.bed]).min_by_key(|p| f0[self.i(**p)]).copied().unwrap();
        let mut to = *goals.iter().min_by_key(|p| f0[self.i(**p)]).unwrap();
        let reach = self.courage * (26. + 5. * self.order.len() as f32) / (STEP + 0.02);
        if (f0[self.i(lamp)] as f32 + 12. > reach && f0[self.i(to)] as f32 + 4. > reach) || (f0[self.i(lamp)] == 0 && self.courage < 0.98) {
            to = lamp;
        }
        let f = self.field(to);
        let p = self.me();
        let v = f[self.i(p)];
        adv::D4.iter().copied().find(|d| { let q = (p.0 + d.0, p.1 + d.1); self.free(q) && f[self.i(q)] < v }).unwrap_or((0, 0))
    }
}
pub fn trial(n: usize) -> (bool, i32, f32) {
    let mut s = Sim::new(n);
    while !s.over && s.time < 200. {
        let d = s.bot();
        s.step(d);
    }
    (s.over, s.stars3().iter().filter(|q| **q).count() as i32, s.time)
}
