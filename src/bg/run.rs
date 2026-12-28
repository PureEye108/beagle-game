//! Puppy's game: she runs by herself; jump, slide, collect biscuits and share them at the end.
use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ob {
    /// jump over it
    Low,
    /// puddle: jump far
    Puddle,
    /// slide under it
    Bar,
    /// needs a long press
    Tall,
    /// a ball that rolls towards her
    Ball,
}
impl Ob {
    /// width, bottom, top (above the ground)
    pub fn size(self) -> (f32, f32, f32) {
        match self {
            Ob::Low => (46., 0., 40.),
            Ob::Puddle => (130., -5., 5.),
            Ob::Bar => (60., 42., 200.),
            Ob::Tall => (44., 0., 88.),
            Ob::Ball => (40., 0., 40.),
        }
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ev {
    Jump,
    Slide,
    Eat(f32, f32),
    Trip,
    Win,
    Lose,
}
#[derive(Clone)]
pub struct Sim {
    pub n: usize,
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub slide: f32,
    pub speed: f32,
    pub slow: f32,
    pub inv: f32,
    pub hearts: i32,
    pub obs: Vec<(f32, Ob)>,
    pub food: Vec<(f32, f32, bool)>,
    pub ate: usize,
    pub need: usize,
    pub end: f32,
    pub time: f32,
    pub over: bool,
    was: bool,
    pub ev: Vec<Ev>,
}
impl Sim {
    pub fn new(n: usize) -> Sim {
        Sim::with(n, seeds::RUN[n])
    }
    pub fn with(n: usize, seed: u32) -> Sim {
        let mut r = Rng::new(seed * 71 + n as u32 * 5);
        let f = n as f32;
        let speed = 330. + f * 6.2;
        let end = speed * (21. + f * 0.85);
        let mut obs = vec![];
        let mut food = vec![];
        let mut x = speed * 2.4;
        while x < end - speed * 1.6 {
            let q = r.i(100);
            let k = if n >= 9 && q < 16 {
                Ob::Tall
            } else if n >= 14 && q < 30 {
                Ob::Ball
            } else if n >= 1 && q < 55 {
                Ob::Bar
            } else if n >= 3 && q < 73 {
                Ob::Puddle
            } else {
                Ob::Low
            };
            obs.push((x, k));
            let w = k.size().0;
            match k {
                Ob::Bar => food.extend((0..3).map(|i| (x + w / 2. + (i as f32 - 1.) * 46., 18., false))),
                Ob::Ball => {}
                _ => {
                    let top = if k == Ob::Tall { 138. } else { 100. };
                    food.extend((0..3).map(|i| (x + w / 2. + (i as f32 - 1.) * 52., top - if i == 1 { 0. } else { 22. }, false)));
                }
            }
            let gap = speed * (r.f(1.25, 1.9) - f * 0.011);
            if gap > speed * 1.35 {
                food.extend((0..2).map(|i| (x + gap * 0.5 + i as f32 * 44., 20., false)));
            }
            x += gap + w;
        }
        let need = food.len() * 6 / 10;
        Sim { n, x: 0., y: 0., vy: 0., slide: 0., speed, slow: 0., inv: 0., hearts: 3, obs, food, ate: 0, need, end, time: 0., over: false, was: false, ev: vec![] }
    }
    pub fn ob_x(&self, i: usize) -> f32 {
        let (x, k) = self.obs[i];
        if k == Ob::Ball { x + ((x - self.x) * 0.3).min(500.) } else { x }
    }
    pub fn smooth(&self, old: &Sim, t: f32) -> Sim {
        let mut s = self.clone();
        s.x = old.x + (s.x - old.x) * t;
        s.y = old.y + (s.y - old.y) * t;
        s
    }
    pub fn stars(&self) -> i32 {
        1 + (self.hearts == 3) as i32 + (self.ate >= self.need) as i32
    }
    pub fn step(&mut self, jump: bool, duck: bool) {
        self.ev.clear();
        if self.over {
            return;
        }
        self.time += DT;
        self.inv = (self.inv - DT).max(0.);
        self.slow = (self.slow - DT).max(0.);
        self.slide = (self.slide - DT).max(0.);
        let ground = self.y <= 0.;
        if jump && !self.was && ground {
            self.vy = 610.;
            self.slide = 0.;
            self.ev.push(Ev::Jump);
        }
        self.was = jump && (self.was || ground);
        if duck {
            if ground && self.slide <= 0.05 && self.vy <= 0. {
                if self.slide <= 0. {
                    self.ev.push(Ev::Slide);
                }
                self.slide = 0.3;
            }
            if !ground {
                self.vy -= 2600. * DT;
            }
        }
        self.vy -= if jump && self.vy > 0. { 1350. } else { 2300. } * DT;
        self.y += self.vy * DT;
        if self.y <= 0. {
            self.y = 0.;
            self.vy = 0.;
        }
        self.x += self.speed * if self.slow > 0. { 0.55 } else { 1. } * DT;
        let top = self.y + if self.slide > 0. { 32. } else { 58. };
        if self.inv <= 0. {
            for i in 0..self.obs.len() {
                let (w, b, t) = self.obs[i].1.size();
                let x = self.ob_x(i);
                if self.x + 20. > x && self.x - 20. < x + w && self.y < t - 3. && top > b {
                    self.hearts -= 1;
                    self.inv = 1.5;
                    self.slow = 0.6;
                    self.ev.push(Ev::Trip);
                    if self.hearts <= 0 {
                        self.over = true;
                        self.ev.push(Ev::Lose);
                        return;
                    }
                    break;
                }
            }
        }
        for f in &mut self.food {
            if !f.2 && (f.0 - self.x).abs() < 36. && f.1 > self.y - 16. && f.1 < top + 18. {
                f.2 = true;
                self.ate += 1;
                self.ev.push(Ev::Eat(f.0, f.1));
            }
        }
        if self.x >= self.end {
            self.over = true;
            self.ev.push(Ev::Win);
        }
    }
}
#[derive(Default)]
pub struct Bot {
    plan: (u8, i32),
}
impl Bot {
    pub fn act(&mut self, s: &Sim) -> (bool, bool) {
        if self.plan.1 <= 0 {
            let mut best = (-1e9, 0u8, 1);
            for (a, len) in [(0u8, 1), (1, 5), (1, 14), (1, 28), (2, 10), (2, 26)] {
                let mut c = s.clone();
                let mut sc = 0.;
                for i in 0..70 {
                    let on = i < len;
                    c.step(on && a == 1, on && a == 2);
                    if c.ev.contains(&Ev::Trip) {
                        sc = -1e6;
                        break;
                    }
                }
                if sc == 0. {
                    sc += (c.ate - s.ate) as f32 * 1.5 - len as f32 * 0.02;
                }
                if sc > best.0 {
                    best = (sc, a, len);
                }
            }
            self.plan = (best.1, best.2);
            if best.1 == 1 && s.y > 0. {
                self.plan = (0, 1);
            }
        }
        self.plan.1 -= 1;
        (self.plan.0 == 1, self.plan.0 == 2)
    }
}
pub fn trial(n: usize, seed: u32) -> (bool, i32, f32) {
    let mut s = Sim::with(n, seed);
    let mut b = Bot::default();
    while !s.over {
        let (j, d) = b.act(&s);
        s.step(j, d);
    }
    (s.hearts > 0, s.stars(), s.time)
}
