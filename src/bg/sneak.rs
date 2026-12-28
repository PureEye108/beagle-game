//! Winnie's game: steal sausages while the man and the woman sleep, cook, clean or watch TV.
use super::*;
use crate::room::Solid;
use macroquad::math::{vec2, Rect, Vec2};
use std::collections::{HashMap, VecDeque};
use std::f32::consts::PI;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Tv,
    Cook,
    Clean,
}
#[derive(Clone, Copy)]
pub struct Way {
    pub p: Vec2,
    pub wait: f32,
    /// where they look while they wait (None: as they came)
    pub face: Option<f32>,
}
#[derive(Clone)]
pub struct Person {
    pub woman: bool,
    pub act: Act,
    pub ways: Vec<Way>,
    pub speed: f32,
    pub range: f32,
    pub half: f32,
}
#[derive(Clone)]
pub struct Level {
    /// 0 living room, 1 kitchen, 2 bedroom, 3 courtyard
    pub room: u8,
    /// 0 morning, 1 afternoon, 2 evening, 3 night
    pub time: u8,
    pub dogs: Vec<usize>,
    pub basket: Vec2,
    pub guest: Vec2,
    pub sausages: Vec<Vec2>,
    pub tables: Vec<Rect>,
    pub solids: Vec<(Rect, Solid)>,
    pub toys: Vec<Vec2>,
    /// x of the bed or sofa at the wall, and who sleeps in it
    pub sleeper: Option<(f32, bool)>,
    pub people: Vec<Person>,
    pub sleep: (f32, f32, f32, f32),
}
/// room, time of day, who does what (small letter = man, capital = woman): s sleep, t TV, c cook, l clean
pub const PLAN: [(u8, u8, &str); LEVELS] = [
    (0, 1, "s"), (2, 3, "S"), (0, 2, "s"), (1, 0, "C"), (1, 1, "c"), (1, 2, "C"),
    (0, 2, "t"), (0, 3, "T"), (0, 1, "t"), (3, 0, "L"), (0, 0, "l"), (2, 1, "L"),
    (0, 2, "sL"), (1, 0, "cL"), (0, 3, "Ts"), (3, 1, "sL"), (1, 2, "Cl"), (2, 3, "Sl"),
    (0, 2, "tL"), (3, 0, "lL"), (1, 1, "cL"), (0, 3, "St"), (2, 0, "sL"), (1, 2, "Cl"),
    (0, 1, "tL"), (3, 2, "Sl"), (2, 3, "sL"), (1, 0, "lC"), (0, 2, "Tl"), (0, 3, "sL"),
];
fn cell(c: usize, r: usize) -> Vec2 {
    vec2(164.8 + c as f32 * 237.6, 296. + r as f32 * 156.)
}
pub fn make(n: usize, seed: u32) -> Level {
    let mut r = Rng::new(seed * 131 + n as u32 * 7);
    let (room, time, who) = PLAN[n];
    let mut used = [[false; 3]; 5];
    let dogs = match n {
        0 => vec![WINNIE],
        1..=4 => vec![WINNIE, PUPPY],
        5..=9 => vec![WINNIE, JENNY, PUPPY],
        10..=15 => vec![WINNIE, JOY, JENNY, PUPPY],
        _ => vec![WINNIE, SNOOPY, JOY, JENNY, PUPPY],
    };
    let left = r.i(2) == 0;
    let bc = if left { 0 } else { 4 };
    let basket = cell(bc, 2) + vec2(if left { -30. } else { 30. }, 12.);
    used[bc][2] = true;
    let gc = 4 - bc;
    let gr = r.i(3);
    let guest = vec2(if gc == 0 { 84. } else { 1196. }, cell(gc, gr).y + 14.);
    used[gc][gr] = true;
    let mut sleeper = None;
    let mut people = vec![];
    let mut solids = vec![];
    let mut noroof = [false; 5];
    for ch in who.chars() {
        let woman = ch.is_uppercase();
        match ch.to_ascii_lowercase() {
            's' => {
                let c = 1 + r.i(3);
                sleeper = Some((cell(c, 0).x, woman));
                used[c][0] = true;
            }
            'c' => {
                noroof = [true; 5];
                let a = 1 + r.i(2);
                let b = a + 1 + r.i(3 - a.min(2));
                let mut ways = vec![Way { p: vec2(cell(a, 0).x, 246.), wait: 3.6, face: Some(-PI / 2.) }, Way { p: vec2(cell(b, 0).x, 246.), wait: 2.4, face: Some(-PI / 2.) }];
                if n > 4 {
                    // sometimes the cook brings something to the middle of the room
                    ways.push(Way { p: vec2(521. + 238. * r.i(2) as f32, 374.), wait: 1.2, face: Some(if r.i(2) == 0 { PI * 0.25 } else { PI * 0.75 }) });
                }
                people.push(Person { woman, act: Act::Cook, ways, speed: 78., range: 215., half: 0.44 });
            }
            't' => {
                let mut c = 1 + r.i(3);
                while used[c][0] || used[c][1] {
                    c = 1 + r.i(3);
                }
                used[c][0] = true;
                used[c][1] = true;
                let m = cell(c, 1);
                solids.push((Rect::new(m.x - 85., m.y - 30., 170., 60.), Solid::Sofa));
                let side = [0., PI, PI / 2.];
                let a = r.i(3);
                let mut ways = vec![Way { p: m, wait: 4.8 - n as f32 * 0.04, face: Some(-PI / 2.) }, Way { p: m, wait: 2.1, face: Some(side[a]) }];
                if n > 7 {
                    ways.push(Way { p: m, wait: 3.6, face: Some(-PI / 2.) });
                    ways.push(Way { p: m, wait: 2.1, face: Some(side[(a + 1 + r.i(2)) % 3]) });
                }
                people.push(Person { woman, act: Act::Tv, ways, speed: 60., range: 250., half: 0.5 });
            }
            _ => {
                let xs = [283., 521., 759., 997.];
                let a = r.i(3);
                let b = a + 1 + r.i(3 - a);
                let mut w: Vec<Vec2> = vec![vec2(xs[a], 374.), vec2(xs[b], 374.), vec2(xs[b], 530.), vec2(xs[a], 530.)];
                if r.i(2) == 0 {
                    w.reverse();
                }
                // start far from the basket
                let far = (0..4).max_by(|i, j| w[*i].distance(basket).total_cmp(&w[*j].distance(basket))).unwrap();
                w.rotate_left(far);
                let ways = w.into_iter().map(|p| Way { p, wait: 0.8, face: None }).collect();
                people.push(Person { woman, act: Act::Clean, ways, speed: 66. + n as f32 * 0.5, range: 205., half: 0.42 });
            }
        }
    }
    let mut free: Vec<(usize, usize)> = (0..5).flat_map(|c| (0..3).map(move |q| (c, q))).filter(|(c, q)| !used[*c][*q]).collect();
    r.shuffle(&mut free);
    let nt = if n == 0 { 1 } else if n < 14 { 2 } else { 3 };
    let ns = [1, 1, 2][r.i(3)] + (n > 9) as usize;
    let mut tables = vec![];
    let mut spots = vec![];
    let mut left_s = ns;
    let mut plants = 0;
    for (c, q) in free {
        let m = cell(c, q);
        let near = m.distance(basket) < 200.;
        if tables.len() < nt && !(noroof[c] && q == 0) && !near {
            let w = r.f(150., 185.);
            tables.push(Rect::new(m.x - w / 2. + r.f(-12., 12.), m.y - 34., w, 84.));
        } else if left_s > 0 && !(noroof[c] && q == 0) {
            left_s -= 1;
            let k = match (room, r.i(3)) {
                (1, 0) => Solid::Fridge,
                (1, 1) => Solid::Cupboard,
                (3, _) => Solid::Plant,
                (0, 0) => Solid::Books,
                (2, 0) => Solid::Cupboard,
                (2, 1) => Solid::Books,
                (_, 1) => Solid::Sofa,
                _ => Solid::Plant,
            };
            let w = match k {
                Solid::Plant => 60.,
                Solid::Sofa => 170.,
                Solid::Books => 150.,
                Solid::Fridge => 84.,
                _ => 110.,
            };
            plants += (k == Solid::Plant) as i32;
            // tall furniture not in front of a sleeper's or walker's way; keep it in the back rows
            let y = if matches!(k, Solid::Plant | Solid::Sofa) { m.y - 25. } else { m.y - 14. };
            solids.push((Rect::new(m.x - w / 2., y, w, 52.), k));
        } else {
            spots.push(m);
        }
    }
    let _ = plants;
    let want = 3 + n / 6 + (n > 20) as usize;
    let mut sausages = vec![];
    for round in 0..2 {
        for m in &spots {
            if sausages.len() < want {
                let j = vec2(if round == 0 { -46. } else { 52. }, if round == 0 { r.f(-34., 34.) } else { r.f(-34., 34.) });
                let q = *m + j;
                if q.distance(basket) > 105. && q.distance(guest) > 60. {
                    sausages.push(q);
                }
            }
        }
    }
    let mut toys = vec![];
    if n >= 7 {
        let mut c: Vec<Vec2> = [283., 521., 759., 997.].iter().flat_map(|x| [374., 530.].map(|y| vec2(*x, y))).filter(|p| p.distance(basket) > 190.).collect();
        r.shuffle(&mut c);
        toys = c.into_iter().take(1 + n / 11).collect();
    }
    let f = n as f32 / 29.;
    Level { room, time, dogs, basket, guest, sausages, tables, solids, toys, sleeper, people, sleep: (4.6 - f, 6.2 - 1.2 * f, 1.25 - 0.3 * f, 1.5 + 0.3 * f) }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gp {
    Sleep,
    Stir,
    Look,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ev {
    Pick(Vec2),
    Bank(usize),
    Share(Vec2),
    Squeak(Vec2),
    Hm,
    Look,
    Snore,
    /// None = the sleeper, Some(i) = person i
    Caught(Option<usize>, Vec2),
    Win,
    Lose,
}
#[derive(Clone, Copy)]
pub struct Dog {
    pub id: usize,
    pub p: Vec2,
    pub fx: f32,
    pub sp: f32,
    pub walk: f32,
    pub hid: bool,
    s: f32,
}
#[derive(Clone, Copy)]
pub struct Pos {
    pub p: Vec2,
    pub a: f32,
    pub wait: f32,
    pub walking: bool,
    /// about to turn round
    pub warn: bool,
    i: usize,
}
#[derive(Clone)]
pub struct Sim {
    pub n: usize,
    pub lv: std::rc::Rc<Level>,
    pub dogs: Vec<Dog>,
    trail: VecDeque<(f32, Vec2)>,
    pub gp: Gp,
    pub gt: f32,
    pub gp_max: f32,
    pub left: Vec<bool>,
    pub carry: usize,
    held: Vec<usize>,
    pub bank: usize,
    pub fed: bool,
    pub hearts: i32,
    pub time: f32,
    pub toy_cd: Vec<f32>,
    pub ppl: Vec<Pos>,
    pub alert: Option<Vec2>,
    pub seen: f32,
    pub seen_by: usize,
    pub caught: f32,
    pub over: bool,
    pub ev: Vec<Ev>,
    rng: Rng,
}
pub const AREA: Rect = Rect { x: 46., y: 218., w: 1188., h: 467. };
const R: f32 = 17.;
fn wrap(a: f32) -> f32 {
    (a + 9.42478).rem_euclid(6.28319) - 3.14159
}
impl Sim {
    pub fn new(n: usize, seed: u32) -> Sim {
        Sim::with(n, make(n, seeds::SNEAK[n]), seed)
    }
    pub fn with(n: usize, lv: Level, seed: u32) -> Sim {
        let mut s = Sim { n, dogs: vec![], trail: VecDeque::new(), gp: Gp::Sleep, gt: 5., gp_max: 5., left: vec![true; lv.sausages.len()], carry: 0, held: vec![], bank: 0, fed: false, hearts: 3, time: 0., toy_cd: vec![0.; lv.toys.len()], ppl: vec![], alert: None, seen: 0., seen_by: 0, caught: 0., over: false, ev: vec![], rng: Rng::new(seed), lv: std::rc::Rc::new(lv) };
        s.home();
        s
    }
    fn home(&mut self) {
        let b = self.lv.basket;
        let dir = if b.x < 640. { -1. } else { 1. };
        self.trail.clear();
        for i in 0..=60 {
            self.trail.push_back((i as f32 * 4., b + vec2(dir * (60 - i) as f32 * 0.7, 0.)));
        }
        self.dogs = self.lv.dogs.iter().enumerate().map(|(i, id)| Dog { id: *id, p: b + vec2(dir * i as f32 * 6., 0.), fx: -dir, sp: 0., walk: 0., hid: true, s: 240. - i as f32 * 34. }).collect();
        self.ppl = self.lv.people.iter().map(|q| Pos { p: q.ways[0].p, a: q.ways[0].face.unwrap_or(-PI / 2.), wait: q.ways[0].wait, walking: false, warn: false, i: 0 }).collect();
        self.gp = Gp::Sleep;
        self.gt = 5.;
        self.gp_max = 5.;
        self.seen = 0.;
        self.alert = None;
    }
    pub fn smooth(&self, old: &Sim, t: f32) -> Sim {
        let mut s = self.clone();
        for (d, o) in s.dogs.iter_mut().zip(&old.dogs) {
            d.p = between(o.p, d.p, t);
            d.walk = o.walk + (d.walk - o.walk) * t;
            d.s = o.s + (d.s - o.s) * t;
        }
        for (d, o) in s.ppl.iter_mut().zip(&old.ppl) {
            d.p = between(o.p, d.p, t);
            d.a = o.a + wrap(d.a - o.a) * t;
        }
        s
    }
    pub fn stars(&self) -> i32 {
        1 + (self.hearts == 3) as i32 + self.fed as i32
    }
    pub fn hidden(&self, p: Vec2) -> bool {
        self.lv.tables.iter().any(|t| t.contains(p)) || p.distance(self.lv.basket) < 62.
    }
    fn blocked(&self, p: Vec2) -> bool {
        p.x < AREA.x || p.x > AREA.right() || p.y < AREA.y || p.y > AREA.bottom() || self.lv.solids.iter().any(|(s, _)| p.x > s.x - R && p.x < s.right() + R && p.y > s.y - R * 0.6 && p.y < s.bottom() + R * 0.6)
    }
    fn at(&self, s: f32) -> Vec2 {
        let i = self.trail.partition_point(|t| t.0 < s);
        if i == 0 {
            return self.trail[0].1;
        }
        if i >= self.trail.len() {
            return self.trail.back().unwrap().1;
        }
        let (a, b) = (self.trail[i - 1], self.trail[i]);
        a.1.lerp(b.1, ((s - a.0) / (b.0 - a.0).max(0.001)).clamp(0., 1.))
    }
    pub fn link(&self, i: usize) -> Vec2 {
        self.at(self.dogs.last().unwrap().s - 34. - i as f32 * 24.)
    }
    /// Does furniture stop the look of person i at q?
    pub fn stops(&self, i: usize, q: Vec2) -> bool {
        self.lv.solids.iter().any(|(s, k)| *k != Solid::Plant && s.contains(q) && !s.contains(self.ppl[i].p))
    }
    pub fn lit(&self, i: usize, p: Vec2) -> bool {
        let (o, c) = (&self.ppl[i], &self.lv.people[i]);
        let d = p - o.p;
        let l = d.length();
        if l > c.range {
            return false;
        }
        if l < 30. {
            return true;
        }
        if wrap(d.y.atan2(d.x) - o.a).abs() > c.half {
            return false;
        }
        (1..12).all(|j| !self.stops(i, o.p + d * (j as f32 / 12.)))
    }
    fn noise(&mut self, q: Vec2) {
        if self.lv.sleeper.is_some() {
            if self.gp == Gp::Sleep {
                self.gp = Gp::Stir;
                self.gt = 0.75;
                self.gp_max = 0.75;
                self.ev.push(Ev::Hm);
            } else if self.gp == Gp::Look {
                self.gt = self.gt.max(1.);
            }
        }
        // the others turn their head to the noise
        let mut any = false;
        for o in &mut self.ppl {
            if o.p.distance(q) < 330. {
                o.wait = o.wait.max(1.3);
                any = true;
            }
        }
        if any {
            self.alert = Some(q);
        }
    }
    fn get_caught(&mut self, who: Option<usize>, p: Vec2) {
        self.ev.push(Ev::Caught(who, p));
        self.caught = 2.;
        self.hearts -= 1;
    }
    pub fn step(&mut self, dir: Vec2) {
        self.ev.clear();
        if self.over {
            return;
        }
        if self.caught > 0. {
            self.caught -= DT;
            for d in &mut self.dogs {
                d.sp = 0.;
            }
            if self.caught <= 0. {
                if self.hearts <= 0 {
                    self.over = true;
                    self.ev.push(Ev::Lose);
                    return;
                }
                for i in self.held.drain(..) {
                    self.left[i] = true;
                }
                self.carry = 0;
                self.home();
            }
            return;
        }
        self.time += DT;
        let lv = self.lv.clone();
        let v = dir.clamp_length_max(1.) * (205. - 7. * self.carry as f32).max(150.);
        let mut p = self.dogs[0].p;
        let old = p;
        if !self.blocked(p + vec2(v.x * DT, 0.)) {
            p.x += v.x * DT;
        }
        if !self.blocked(p + vec2(0., v.y * DT)) {
            p.y += v.y * DT;
        }
        let moved = p.distance(old);
        let head = self.trail.back().unwrap().0 + moved;
        if moved > 0.01 {
            self.trail.push_back((head, p));
            while self.trail.len() > 20 && self.trail[1].0 < head - 620. {
                self.trail.pop_front();
            }
        }
        let go = moved > 0.01;
        for i in 0..self.dogs.len() {
            let mut d = self.dogs[i];
            let before = d.p;
            if i == 0 {
                d.s = head;
                d.p = p;
                d.sp = moved / DT;
            } else {
                let gap = if go { 47. } else { 37. };
                let want = head - i as f32 * gap;
                let st = (want - d.s).clamp(0., if go { 300. } else { 125. } * DT);
                d.s += st;
                d.p = self.at(d.s);
                d.sp = st / DT;
            }
            if d.sp > 5. {
                d.walk += d.sp * DT;
                let dx = d.p.x - before.x;
                if dx.abs() > 0.4 {
                    d.fx = dx.signum();
                }
            }
            d.hid = self.hidden(d.p);
            self.dogs[i] = d;
        }
        for (i, q) in lv.sausages.iter().enumerate() {
            if self.left[i] && q.distance(p) < 34. {
                self.left[i] = false;
                self.held.push(i);
                self.carry += 1;
                self.ev.push(Ev::Pick(*q));
            }
        }
        // a hungry guest at the door
        if !self.fed && self.carry > 0 && p.distance(lv.guest) < 52. {
            self.fed = true;
            self.held.pop();
            self.carry -= 1;
            self.ev.push(Ev::Share(lv.guest));
        }
        if self.carry > 0 && p.distance(lv.basket) < 58. {
            self.bank += self.carry;
            self.ev.push(Ev::Bank(self.carry));
            self.held.clear();
            self.carry = 0;
        }
        if self.bank + self.fed as usize == lv.sausages.len() {
            self.over = true;
            self.ev.push(Ev::Win);
            return;
        }
        for (i, q) in lv.toys.iter().enumerate() {
            self.toy_cd[i] = (self.toy_cd[i] - DT).max(0.);
            if self.dogs.iter().any(|d| d.p.distance(*q) < 21. && d.sp > 5.) {
                if self.toy_cd[i] <= 0. {
                    self.ev.push(Ev::Squeak(*q));
                    self.noise(*q);
                }
                self.toy_cd[i] = 0.6;
            }
        }
        // the man and the woman
        let mut waiting = false;
        for (i, c) in lv.people.iter().enumerate() {
            let mut o = self.ppl[i];
            let turn = |o: &mut Pos, want: f32, sp: f32| {
                let da = wrap(want - o.a);
                o.a += da.clamp(-sp * DT, sp * DT);
                da.abs() < sp * DT * 1.5
            };
            o.walking = false;
            if let (Some(q), true) = (self.alert, o.wait > 0.) {
                if o.p.distance(q) < 330. {
                    let d = q - o.p;
                    turn(&mut o, d.y.atan2(d.x), 2.6);
                    waiting = true;
                }
            }
            if o.wait > 0. {
                o.wait -= DT;
                if self.alert.is_none() {
                    if let Some(f) = c.ways[o.i].face {
                        turn(&mut o, f, 3.4);
                    }
                }
                o.warn = o.wait < 0.7 && c.act != Act::Clean;
            } else {
                o.warn = false;
                let k = (o.i + 1) % c.ways.len();
                let d = c.ways[k].p - o.p;
                if d.length() < 2. {
                    o.i = k;
                    o.wait = c.ways[k].wait;
                } else if turn(&mut o, d.y.atan2(d.x), 2.6) {
                    o.p += d.normalize() * (c.speed * DT).min(d.length());
                    o.walking = true;
                }
            }
            self.ppl[i] = o;
        }
        if !waiting {
            self.alert = None;
        }
        let mut hit = None;
        for i in 0..self.ppl.len() {
            if let Some(d) = self.dogs.iter().find(|d| !d.hid && self.lit(i, d.p)) {
                hit = Some((i, d.p));
            }
        }
        if let Some((i, q)) = hit {
            self.seen += DT;
            self.seen_by = i;
            if self.seen > 0.42 {
                self.get_caught(Some(i), q);
                return;
            }
        } else {
            self.seen = (self.seen - DT * 0.7).max(0.);
        }
        if lv.sleeper.is_none() {
            return;
        }
        self.gt -= DT;
        let (a, b, stir, look) = lv.sleep;
        match self.gp {
            Gp::Sleep => {
                let was = ((self.gt + DT) / 2.4) as i32;
                if (self.gt / 2.4) as i32 != was {
                    self.ev.push(Ev::Snore);
                }
                if self.gt <= 0. {
                    self.gp = Gp::Stir;
                    self.gt = stir;
                    self.gp_max = stir;
                    self.ev.push(Ev::Hm);
                }
            }
            Gp::Stir => {
                if self.gt <= 0. {
                    self.gp = Gp::Look;
                    self.gt = look;
                    self.gp_max = look;
                    self.ev.push(Ev::Look);
                }
            }
            Gp::Look => {
                if self.gp_max - self.gt > 0.12 {
                    if let Some(d) = self.dogs.iter().find(|d| d.sp > 25. && !d.hid) {
                        let q = d.p;
                        self.get_caught(None, q);
                        return;
                    }
                }
                if self.gt <= 0. {
                    self.gp = Gp::Sleep;
                    self.gt = self.rng.f(a, b);
                    self.gp_max = self.gt;
                }
            }
        }
    }
}

/// Plays by itself: tries a few plans in a copy of the game and takes the first safe one.
#[derive(Default)]
pub struct Bot {
    fields: HashMap<(i32, i32), Vec<f32>>,
    plan: Option<Vec2>,
    t: f32,
}
const CELL: f32 = 20.;
const CW: i32 = 64;
const CH: i32 = 36;
impl Bot {
    fn field(&mut self, s: &Sim, to: Vec2) -> &Vec<f32> {
        let key = ((to.x / CELL) as i32, (to.y / CELL) as i32);
        self.fields.entry(key).or_insert_with(|| {
            let mut f = vec![1e9f32; (CW * CH) as usize];
            let mut q = VecDeque::from([key]);
            f[(key.1 * CW + key.0) as usize] = 0.;
            while let Some((x, y)) = q.pop_front() {
                let v = f[(y * CW + x) as usize];
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                    let (a, b) = (x + dx, y + dy);
                    if a < 0 || b < 0 || a >= CW || b >= CH {
                        continue;
                    }
                    let c = vec2((a as f32 + 0.5) * CELL, (b as f32 + 0.5) * CELL);
                    if s.blocked(c) || s.lv.solids.iter().any(|(r, _)| c.x > r.x - 30. && c.x < r.right() + 30. && c.y > r.y - 24. && c.y < r.bottom() + 24.) {
                        continue;
                    }
                    let toy = s.lv.toys.iter().any(|t| t.distance(c) < 36.);
                    let w = v + if dx * dy != 0 { 1.42 } else { 1. } + if toy { 30. } else { 0. };
                    let e = &mut f[(b * CW + a) as usize];
                    if w + 0.001 < *e {
                        *e = w;
                        q.push_back((a, b));
                    }
                }
            }
            f
        })
    }
    fn dir(&mut self, s: &Sim, to: Vec2) -> Vec2 {
        let p = s.dogs[0].p;
        if p.distance(to) < 30. {
            return (to - p).normalize_or_zero();
        }
        let f = self.field(s, to);
        let (x, y) = ((p.x / CELL) as i32, (p.y / CELL) as i32);
        let mut best = (1e8, to - p);
        for dx in -1..=1 {
            for dy in -1..=1 {
                let (a, b) = (x + dx, y + dy);
                if (dx, dy) == (0, 0) || a < 0 || b < 0 || a >= CW || b >= CH {
                    continue;
                }
                let v = f[(b * CW + a) as usize] + if dx * dy != 0 { 0.4 } else { 0. };
                if v < best.0 {
                    best = (v, vec2((a as f32 + 0.5) * CELL, (b as f32 + 0.5) * CELL) - p);
                }
            }
        }
        best.1.normalize_or_zero()
    }
    pub fn act(&mut self, s: &Sim) -> Vec2 {
        self.t -= DT;
        if self.t <= 0. {
            self.t = 0.12;
            let p = s.dogs[0].p;
            let mut goals: Vec<Vec2> = s.lv.sausages.iter().enumerate().filter(|(i, _)| s.left[*i]).map(|(_, q)| *q).collect();
            goals.sort_by(|a, b| a.distance(p).total_cmp(&b.distance(p)));
            if s.carry >= 2 || goals.is_empty() {
                goals.insert(0, s.lv.basket);
            }
            if !s.fed && s.carry > 0 {
                goals.insert(0, s.lv.guest);
            }
            goals.truncate(4);
            let mut plans: Vec<Option<Vec2>> = goals.into_iter().map(Some).collect();
            plans.push(None);
            let mut hides: Vec<Vec2> = s.lv.tables.iter().map(|t| t.center()).chain([s.lv.basket]).collect();
            hides.sort_by(|a, b| a.distance(p).total_cmp(&b.distance(p)));
            plans.extend(hides.into_iter().map(Some));
            let mut best = (-1, None);
            for pl in plans {
                let mut c = s.clone();
                let mut ok = 0;
                for i in 0..120 {
                    let d = match pl {
                        Some(g) if i < 50 => self.dir(&c, g),
                        _ => Vec2::ZERO,
                    };
                    c.step(d);
                    if c.ev.iter().any(|e| matches!(e, Ev::Caught(..))) {
                        break;
                    }
                    ok = i;
                    if c.over {
                        ok = 119;
                        break;
                    }
                }
                if ok > best.0 {
                    best = (ok, pl);
                }
                if ok >= 119 {
                    break;
                }
            }
            self.plan = best.1;
        }
        match self.plan {
            Some(g) => self.dir(s, g),
            None => Vec2::ZERO,
        }
    }
}
/// (won, stars, seconds)
pub fn trial(n: usize, lseed: u32, seed: u32) -> (bool, i32, f32) {
    let mut s = Sim::with(n, make(n, lseed), seed);
    let mut b = Bot::default();
    while !s.over && s.time < 200. {
        let d = b.act(&s);
        s.step(d);
    }
    (s.over && s.hearts > 0, s.stars(), s.time)
}
