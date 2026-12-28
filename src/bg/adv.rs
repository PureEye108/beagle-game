//! The Great Family Adventure: five dogs, five skills, everybody must come home.
//! Joy calms, Winnie digs, Snoopy pushes, Jenny flies over water, Puppy creeps through holes.
use super::*;
use std::collections::VecDeque;
pub type P = (i32, i32);
pub const D4: [P; 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ev {
    Calm(P),
    Dig(P),
    Lever(P),
    Open(P),
    Push,
    Splash(P),
    Eat(P),
    Found(P),
    No,
    Win,
}
#[derive(Clone)]
pub struct Sim {
    pub n: usize,
    pub w: i32,
    pub h: i32,
    /// '#' wall, '.' floor, '~' water, '=' box in the water, 'o' small hole, 'H' home
    pub g: Vec<u8>,
    pub crates: Vec<P>,
    /// places where a box may stand and still be useful
    live: Vec<bool>,
    pub doors: Vec<(P, bool)>,
    /// place, door, used
    pub levers: Vec<(P, usize, bool)>,
    pub digs: Vec<(P, usize, bool)>,
    pub animals: Vec<(P, bool)>,
    pub food: Vec<(P, bool)>,
    pub lost: (P, bool),
    pub dogs: [P; 5],
    cd: [f32; 5],
    pub act: usize,
    pub time: f32,
    pub over: bool,
    pub ev: Vec<Ev>,
}
pub const STEP: f32 = 0.15;
impl Sim {
    pub fn new(n: usize) -> Sim {
        make(n, seeds2::ADV[n]).expect("level")
    }
    pub fn i(&self, p: P) -> usize {
        (p.1 * self.w + p.0) as usize
    }
    pub fn at(&self, p: P) -> u8 {
        if p.0 < 0 || p.1 < 0 || p.0 >= self.w || p.1 >= self.h { b'#' } else { self.g[self.i(p)] }
    }
    pub fn can(&self, id: usize, p: P) -> bool {
        match self.at(p) {
            b'#' => return false,
            b'~' if id != JENNY => return false,
            b'o' if id != PUPPY => return false,
            _ => {}
        }
        !self.crates.contains(&p) && !self.doors.iter().any(|d| d.0 == p && !d.1) && !self.animals.iter().any(|a| a.0 == p && !a.1)
    }
    /// Steps from `to` to every place, for this dog.
    pub fn field(&self, id: usize, to: P) -> Vec<i32> {
        let mut f = vec![i32::MAX; self.g.len()];
        f[self.i(to)] = 0;
        let mut q = VecDeque::from([to]);
        while let Some(p) = q.pop_front() {
            let v = f[self.i(p)];
            for d in D4 {
                let r = (p.0 + d.0, p.1 + d.1);
                if self.can(id, r) && f[self.i(r)] == i32::MAX {
                    let i = self.i(r);
                    f[i] = v + 1;
                    q.push_back(r);
                }
            }
        }
        f
    }
    pub fn stars3(&self) -> [bool; 3] {
        [true, self.lost.1, self.food.iter().all(|f| f.1)]
    }
    pub fn pick(&mut self, id: usize) {
        self.act = id;
    }
    fn touch(&mut self, id: usize) {
        let p = self.dogs[id];
        let act = id == self.act;
        for f in &mut self.food {
            if f.0 == p && !f.1 {
                f.1 = true;
                self.ev.push(Ev::Eat(p));
            }
        }
        if self.lost.0 == p && !self.lost.1 {
            self.lost.1 = true;
            self.ev.push(Ev::Found(p));
        }
        let mut open = None;
        for l in &mut self.levers {
            if l.0 == p && !l.2 {
                l.2 = true;
                self.ev.push(Ev::Lever(p));
                open = Some(l.1);
            }
        }
        if id == WINNIE && act {
            for l in &mut self.digs {
                if l.0 == p && !l.2 {
                    l.2 = true;
                    self.ev.push(Ev::Dig(p));
                    open = Some(l.1);
                }
            }
        }
        if let Some(d) = open {
            self.doors[d].1 = true;
            let q = self.doors[d].0;
            self.ev.push(Ev::Open(q));
        }
        if id == JOY && act {
            for a in &mut self.animals {
                if !a.1 && (a.0 .0 - p.0).abs() + (a.0 .1 - p.1).abs() == 1 {
                    a.1 = true;
                    self.ev.push(Ev::Calm(a.0));
                }
            }
        }
    }
    pub fn step(&mut self, dir: P) {
        self.ev.clear();
        if self.over {
            return;
        }
        self.time += DT;
        for c in &mut self.cd {
            *c -= DT;
        }
        let a = self.act;
        self.touch(a);
        if dir != (0, 0) && self.cd[a] <= 0. {
            let p = self.dogs[a];
            let q = (p.0 + dir.0, p.1 + dir.1);
            if a == SNOOPY {
                if let Some(i) = self.crates.iter().position(|c| *c == q) {
                    let r = (q.0 + dir.0, q.1 + dir.1);
                    let free = matches!(self.at(r), b'.' | b'=' | b'~') && !self.crates.contains(&r) && !self.dogs.contains(&r) && !self.animals.iter().any(|x| x.0 == r) && !self.doors.iter().any(|x| x.0 == r);
                    if free && self.live[self.i(r)] {
                        if self.at(r) == b'~' {
                            self.crates.remove(i);
                            let k = self.i(r);
                            self.g[k] = b'=';
                            self.ev.push(Ev::Splash(r));
                        } else {
                            self.crates[i] = r;
                            self.ev.push(Ev::Push);
                        }
                    } else {
                        self.ev.push(Ev::No);
                        self.cd[a] = 0.4;
                    }
                }
            }
            if self.can(a, q) {
                self.dogs[a] = q;
                self.cd[a] = STEP;
                self.touch(a);
            }
        }
        // the others come along where they can
        let mut k = 0;
        for id in 0..5 {
            if id == a {
                continue;
            }
            k += 1;
            if self.cd[id] > 0. {
                continue;
            }
            let f = self.field(id, self.dogs[a]);
            let v = f[self.i(self.dogs[id])];
            if v == i32::MAX || v <= (k + 1) / 2 {
                continue;
            }
            let p = self.dogs[id];
            if let Some(q) = D4.iter().map(|d| (p.0 + d.0, p.1 + d.1)).find(|q| self.can(id, *q) && f[self.i(*q)] == v - 1 && !self.dogs.contains(q)) {
                self.dogs[id] = q;
                self.cd[id] = STEP * 1.04;
                self.touch(id);
            }
        }
        if self.dogs.iter().all(|p| self.at(*p) == b'H') {
            self.over = true;
            self.ev.push(Ev::Win);
        }
    }
}
pub fn make(n: usize, seed: u32) -> Option<Sim> {
    let mut r = Rng::new(seed * 41 + n as u32 * 13);
    let b = match n {
        0..=4 => 1,
        5..=11 => 2,
        12..=18 => 3,
        19..=24 => 4,
        _ => 5,
    };
    let rw = [0, 7, 6, 4, 4, 3][b];
    let (w, h) = (((b + 1) * rw + b + 2) as i32, 8);
    let mut g = vec![b'.'; (w * h) as usize];
    let at = |p: P| (p.1 * w + p.0) as usize;
    for x in 0..w {
        for y in 0..h {
            if x == 0 || y == 0 || x == w - 1 || y == h - 1 {
                g[at((x, y))] = b'#';
            }
        }
    }
    let x0 = |room: usize| (1 + room * (rw + 1)) as i32;
    for x in x0(b)..w - 1 {
        for y in 1..h - 1 {
            g[at((x, y))] = b'H';
        }
    }
    let mut kinds = vec![];
    if n < 5 {
        kinds.push([JOY, WINNIE, SNOOPY, JENNY, PUPPY][n]);
    } else {
        let mut bag = vec![];
        while kinds.len() < b {
            if bag.is_empty() {
                bag = vec![0, 1, 2, 3, 4];
                r.shuffle(&mut bag);
            }
            kinds.push(bag.pop().unwrap());
        }
    }
    let mut s = Sim { n, w, h, g: vec![], crates: vec![], live: vec![], doors: vec![], levers: vec![], digs: vec![], animals: vec![], food: vec![], lost: ((0, 0), false), dogs: [(0, 0); 5], cd: [0.; 5], act: kinds[0], time: 0., over: false, ev: vec![] };
    let mut corners: Vec<Vec<P>> = (0..b).map(|q| { let (a, z) = (x0(q), x0(q) + rw as i32 - 1); vec![(a, 1), (z, 1), (a, h - 2), (z, h - 2)] }).collect();
    let mut keep: Vec<P> = vec![];
    let mut rows = vec![];
    for i in 0..b {
        let wall = x0(i) + rw as i32;
        for y in 1..h - 1 {
            g[at((wall, y))] = b'#';
        }
        let row = 3 + r.i(2) as i32;
        rows.push(row);
        g[at((wall, row))] = b'.';
        keep.extend([(wall - 1, row), (wall + 1, row)]);
    }
    let mut water = vec![];
    for (i, k) in kinds.iter().enumerate() {
        let wall = x0(i) + rw as i32;
        let door = (wall, rows[i]);
        // later the lever can be in an older room
        let from = if n > 7 && i > 0 && r.i(2) == 0 { r.i(i) } else { i };
        let nook = |g: &mut Vec<u8>, corners: &mut Vec<Vec<P>>, r: &mut Rng, k: usize| -> Option<P> {
            let c = &mut corners[from];
            if c.is_empty() {
                return None;
            }
            let c = c.remove(r.i(c.len()));
            let dx = if c.0 == x0(from) { 1 } else { -1 };
            let dy = if c.1 == 1 { 1 } else { -1 };
            let (a, b) = ((c.0 + dx, c.1), (c.0, c.1 + dy));
            for q in [a, b] {
                if g[at(q)] != b'.' {
                    return None;
                }
            }
            if k == JENNY {
                g[at(a)] = b'~';
                g[at(b)] = b'~';
                if rw > 4 {
                    g[at((c.0 + dx, c.1 + dy))] = b'~';
                }
            } else {
                let q = r.i(2);
                g[at([a, b][q])] = b'o';
                g[at([a, b][1 - q])] = b'#';
            }
            Some(c)
        };
        match *k {
            JOY => s.animals.push((door, false)),
            SNOOPY => {
                g[at(door)] = b'~';
                let off = if rw > 4 && n > 5 { r.i(3) as i32 - 1 } else { 0 };
                let c = (wall - 2 - (rw > 5) as i32 * r.i(2) as i32, door.1 + off);
                s.crates.push(c);
                water.push(door);
                for x in x0(i)..wall {
                    keep.push((x, door.1));
                }
                keep.push(c);
            }
            WINNIE => {
                s.doors.push((door, false));
                let mut p = (0, 0);
                for _ in 0..60 {
                    p = (x0(from) + r.i(rw) as i32, 1 + r.i(6) as i32);
                    if g[at(p)] == b'.' && !keep.contains(&p) && !s.crates.contains(&p) {
                        break;
                    }
                }
                keep.push(p);
                s.digs.push((p, s.doors.len() - 1, false));
            }
            _ => {
                s.doors.push((door, false));
                let p = nook(&mut g, &mut corners, &mut r, *k)?;
                s.levers.push((p, s.doors.len() - 1, false));
            }
        }
    }
    // a few flower beds to walk around
    for q in 0..b {
        if rw > 3 {
            let p = (x0(q) + 1 + r.i(rw - 2) as i32, 2 + r.i(4) as i32);
            if g[at(p)] == b'.' && !keep.contains(&p) && !s.crates.contains(&p) {
                g[at(p)] = b'#';
            }
        }
    }
    let mut free: Vec<P> = (1..x0(b) - 1).flat_map(|x| (1..h - 1).map(move |y| (x, y))).filter(|p| g[at(*p)] == b'.' && !keep.contains(p) && !s.crates.contains(p) && !s.doors.iter().any(|d| d.0 == *p) && !s.animals.iter().any(|d| d.0 == *p) && !s.levers.iter().any(|d| d.0 == *p)).collect();
    r.shuffle(&mut free);
    let st: Vec<P> = free.iter().filter(|p| p.0 < x0(0) + rw as i32).take(5).copied().collect();
    if st.len() < 5 {
        return None;
    }
    s.dogs.copy_from_slice(&st);
    free.retain(|p| !st.contains(p));
    if free.len() < 4 {
        return None;
    }
    s.food = free[..3].iter().map(|p| (*p, false)).collect();
    s.lost = (*free[3..].iter().max_by_key(|p| p.0 + (p.1 * 7) % 5).unwrap(), false);
    s.g = g;
    // a box is useful where it can still be pushed to some water
    s.live = vec![false; s.g.len()];
    let mut q: Vec<P> = water.clone();
    while let Some(p) = q.pop() {
        let i = s.i(p);
        if s.live[i] {
            continue;
        }
        s.live[i] = true;
        for d in D4 {
            let (a, c) = ((p.0 - d.0, p.1 - d.1), (p.0 - 2 * d.0, p.1 - 2 * d.1));
            if s.at(a) == b'.' && matches!(s.at(c), b'.') && !s.doors.iter().any(|x| x.0 == a) && !s.animals.iter().any(|x| x.0 == a) {
                q.push(a);
            }
        }
    }
    Some(s)
}
/// Does the next useful thing.
#[derive(Default)]
pub struct Bot {
    todo: VecDeque<(usize, P)>,
    stuck: bool,
    wait: f32,
}
impl Bot {
    pub fn walk(s: &Sim, id: usize, to: P) -> Option<Vec<P>> {
        let f = s.field(id, to);
        let mut p = s.dogs[id];
        if f[s.i(p)] == i32::MAX || !s.can(id, to) {
            return None;
        }
        let mut v = vec![];
        while p != to {
            let d = *D4.iter().find(|d| { let q = (p.0 + d.0, p.1 + d.1); s.can(id, q) && f[s.i(q)] == f[s.i(p)] - 1 })?;
            v.push(d);
            p = (p.0 + d.0, p.1 + d.1);
        }
        Some(v)
    }
    fn push(s: &Sim) -> Option<Vec<P>> {
        for ci in 0..s.crates.len() {
            let mut seen = std::collections::HashSet::new();
            let mut q = VecDeque::from([(s.crates[ci], s.dogs[SNOOPY], Vec::<P>::new())]);
            while let Some((c, me, path)) = q.pop_front() {
                let mut t = s.clone();
                t.crates[ci] = c;
                t.dogs[SNOOPY] = me;
                for d in D4 {
                    let to = (c.0 + d.0, c.1 + d.1);
                    let from = (c.0 - d.0, c.1 - d.1);
                    if !t.can(SNOOPY, from) || !matches!(t.at(to), b'.' | b'~' | b'=') || !t.live[t.i(to)] || t.crates.contains(&to) || t.doors.iter().any(|x| x.0 == to) || t.animals.iter().any(|x| x.0 == to) {
                        continue;
                    }
                    let Some(mut v) = Bot::walk(&t, SNOOPY, from) else { continue };
                    v.push(d);
                    let mut all = path.clone();
                    all.extend(v);
                    if t.at(to) == b'~' {
                        return Some(all);
                    }
                    if seen.insert((to, d)) {
                        q.push_back((to, c, all));
                    }
                }
            }
        }
        None
    }
    pub fn plan(s: &Sim) -> Option<(usize, Vec<P>)> {
        for f in s.food.iter().filter(|f| !f.1).map(|f| f.0).chain((!s.lost.1).then_some(s.lost.0)) {
            for id in [WINNIE, JOY, SNOOPY, PUPPY, JENNY] {
                if let Some(v) = Bot::walk(s, id, f) {
                    return Some((id, v));
                }
            }
        }
        for a in s.animals.iter().filter(|a| !a.1) {
            for d in D4 {
                if let Some(v) = Bot::walk(s, JOY, (a.0 .0 + d.0, a.0 .1 + d.1)) {
                    return Some((JOY, v));
                }
            }
        }
        for a in s.digs.iter().filter(|a| !a.2) {
            if let Some(v) = Bot::walk(s, WINNIE, a.0) {
                return Some((WINNIE, v));
            }
        }
        for a in s.levers.iter().filter(|a| !a.2) {
            for id in 0..5 {
                if let Some(v) = Bot::walk(s, id, a.0) {
                    return Some((id, v));
                }
            }
        }
        if let Some(v) = Bot::push(s) {
            return Some((SNOOPY, v));
        }
        let homes = (0..s.w).rev().flat_map(|x| (1..s.h).map(move |y| (x, y))).filter(|p| s.at(*p) == b'H');
        for h in homes {
            let far = (0..5).filter(|i| s.at(s.dogs[*i]) != b'H').max_by_key(|i| *i);
            if let Some(v) = Bot::walk(s, far?, h) {
                return Some((far?, v));
            }
        }
        None
    }
    pub fn act(&mut self, s: &mut Sim) -> P {
        self.wait -= DT;
        if self.todo.is_empty() {
            if self.wait > 0. {
                return (0, 0);
            }
            match Bot::plan(s) {
                Some((id, v)) => {
                    if v.is_empty() {
                        s.pick(id);
                    }
                    self.todo = v.into_iter().map(|d| (id, d)).collect();
                    self.wait = 0.1;
                }
                None => {
                    self.stuck = true;
                    return (0, 0);
                }
            }
        }
        let Some((id, d)) = self.todo.front().copied() else { return (0, 0) };
        s.pick(id);
        if s.cd[id] <= 0. {
            // somebody may stand behind the box: wait for them to move on
            let p = s.dogs[id];
            let q = (p.0 + d.0, p.1 + d.1);
            if s.crates.contains(&q) && s.dogs.contains(&(q.0 + d.0, q.1 + d.1)) {
                return (0, 0);
            }
            self.todo.pop_front();
            return d;
        }
        (0, 0)
    }
}
pub fn trial(n: usize, seed: u32) -> (bool, i32, f32) {
    let Some(mut s) = make(n, seed) else { return (false, 0, 0.) };
    let mut b = Bot::default();
    while !s.over && s.time < 150. && !b.stuck {
        let d = b.act(&mut s);
        s.step(d);
    }
    (s.over, s.stars3().iter().filter(|q| **q).count() as i32, s.time)
}
