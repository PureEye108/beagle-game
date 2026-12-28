//! Joy's game: walk over every cold tile once, cuddle the friends in order, and end at the last one.
use super::*;
type P = (i32, i32);
#[derive(Clone)]
pub struct Sim {
    pub w: i32,
    pub h: i32,
    /// None = furniture, Some(0) = floor, Some(k) = friend k (1, 2, 3...)
    pub g: Vec<Option<u8>>,
    pub path: Vec<P>,
    pub friends: u8,
    pub cells: usize,
    pub backs: u32,
    pub hints: u32,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Step {
    No,
    Walk,
    Cuddle(u8),
    Back,
    Early(u8),
    Win,
}
impl Sim {
    pub fn parse(s: &str) -> Sim {
        let rows: Vec<&str> = s.split('|').collect();
        let (w, h) = (rows[0].len() as i32, rows.len() as i32);
        let mut g = vec![];
        let mut st = (0, 0);
        let mut friends = 0;
        for (y, r) in rows.iter().enumerate() {
            for (x, c) in r.chars().enumerate() {
                g.push(match c {
                    '#' => None,
                    '.' => Some(0),
                    'S' => {
                        st = (x as i32, y as i32);
                        Some(0)
                    }
                    c => {
                        let k = c as u8 - b'0';
                        friends = friends.max(k);
                        Some(k)
                    }
                });
            }
        }
        let cells = g.iter().filter(|c| c.is_some()).count();
        Sim { w, h, g, path: vec![st], friends, cells, backs: 0, hints: 0 }
    }
    pub fn new(n: usize) -> Sim {
        Sim::parse(quilt_levels::Q[n % quilt_levels::Q.len()])
    }
    pub fn at(&self, p: P) -> Option<u8> {
        if p.0 < 0 || p.1 < 0 || p.0 >= self.w || p.1 >= self.h { None } else { self.g[(p.1 * self.w + p.0) as usize] }
    }
    pub fn done(&self) -> u8 {
        self.path.iter().filter_map(|p| self.at(*p)).max().unwrap_or(0)
    }
    pub fn won(&self) -> bool {
        self.path.len() == self.cells
    }
    pub fn stars(&self) -> i32 {
        if self.hints > 0 { 1 } else if self.backs <= self.cells as u32 { 3 } else { 2 }
    }
    pub fn back(&mut self) -> Step {
        if self.path.len() > 1 && !self.won() {
            self.path.pop();
            self.backs += 1;
            Step::Back
        } else {
            Step::No
        }
    }
    pub fn go(&mut self, to: P) -> Step {
        let me = *self.path.last().unwrap();
        if self.won() || (me.0 - to.0).abs() + (me.1 - to.1).abs() != 1 {
            return Step::No;
        }
        if self.path.len() > 1 && self.path[self.path.len() - 2] == to {
            return self.back();
        }
        let Some(k) = self.at(to) else { return Step::No };
        if self.path.contains(&to) {
            return Step::No;
        }
        if k > 0 && k != self.done() + 1 {
            return Step::Early(self.done() + 1);
        }
        if k > 0 && k == self.friends && self.path.len() + 1 != self.cells {
            return Step::Early(k);
        }
        self.path.push(to);
        if self.won() {
            Step::Win
        } else if k > 0 {
            Step::Cuddle(k)
        } else {
            Step::Walk
        }
    }
    /// Counts ways to finish from here (up to `cap`); the first one goes to `sol`.
    fn search(&self, p: &mut Vec<P>, seen: &mut Vec<bool>, k: u8, cap: u32, left: &mut u64, sol: &mut Vec<P>) -> u32 {
        if *left == 0 {
            return 0;
        }
        *left -= 1;
        if p.len() == self.cells {
            if sol.is_empty() {
                *sol = p.clone();
            }
            return 1;
        }
        let me = *p.last().unwrap();
        // every empty tile must still be reachable, and at most one may be a dead end
        {
            let mut st = vec![me];
            let mut got = vec![false; seen.len()];
            let mut n = 0;
            let mut dead = 0;
            while let Some(c) = st.pop() {
                let mut open = 0;
                for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                    let q = (c.0 + dx, c.1 + dy);
                    if q == me {
                        open += 1;
                    }
                    if self.at(q).is_none() {
                        continue;
                    }
                    let i = (q.1 * self.w + q.0) as usize;
                    if seen[i] {
                        continue;
                    }
                    open += 1;
                    if !got[i] {
                        got[i] = true;
                        n += 1;
                        st.push(q);
                    }
                }
                if c != me && open < 2 && self.at(c) != Some(self.friends) {
                    dead += 1;
                }
            }
            if n != self.cells - p.len() || dead > 0 {
                return 0;
            }
        }
        let mut n = 0;
        for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
            let q = (me.0 + dx, me.1 + dy);
            let Some(c) = self.at(q) else { continue };
            let i = (q.1 * self.w + q.0) as usize;
            if seen[i] || (c > 0 && c != k + 1) || (c == self.friends && p.len() + 1 != self.cells) {
                continue;
            }
            seen[i] = true;
            p.push(q);
            n += self.search(p, seen, k.max(c), cap - n, left, sol);
            p.pop();
            seen[i] = false;
            if n >= cap {
                break;
            }
        }
        n
    }
    pub fn solve(&self, cap: u32, budget: u64) -> (u32, Vec<P>, bool) {
        let mut seen = vec![false; self.g.len()];
        for p in &self.path {
            seen[(p.1 * self.w + p.0) as usize] = true;
        }
        let mut sol = vec![];
        let mut left = budget;
        let n = self.search(&mut self.path.clone(), &mut seen, self.done(), cap, &mut left, &mut sol);
        (n, sol, left == 0)
    }
}
/// Makes one random puzzle.
pub fn make(w: i32, h: i32, holes: usize, friends: usize, r: &mut Rng) -> Option<(String, u32)> {
    let mut g = vec![Some(0u8); (w * h) as usize];
    for _ in 0..holes {
        let i = r.i(g.len());
        g[i] = None;
    }
    let cells = g.iter().filter(|c| c.is_some()).count();
    let free: Vec<usize> = (0..g.len()).filter(|i| g[*i].is_some()).collect();
    let st = free[r.i(free.len())];
    // random walk that prefers tight corners
    let mut path = vec![st];
    let mut seen = vec![false; g.len()];
    seen[st] = true;
    let near = |i: usize| {
        let (x, y) = (i as i32 % w, i as i32 / w);
        [(1, 0), (0, 1), (-1, 0), (0, -1)].into_iter().map(move |(a, b)| (x + a, y + b)).filter(move |(a, b)| *a >= 0 && *b >= 0 && *a < w && *b < h).map(move |(a, b)| (b * w + a) as usize)
    };
    while path.len() < cells {
        let me = *path.last().unwrap();
        let mut o: Vec<(usize, usize)> = near(me).filter(|q| g[*q].is_some() && !seen[*q]).map(|q| (near(q).filter(|z| g[*z].is_some() && !seen[*z]).count() * 2 + r.i(3), q)).collect();
        if o.is_empty() {
            return None;
        }
        o.sort();
        path.push(o[0].1);
        seen[o[0].1] = true;
    }
    for k in 1..=friends {
        let at = if k == friends { cells - 1 } else { (cells * k / friends).saturating_sub(1 + r.i(2)).max(k) };
        if g[path[at]] != Some(0) {
            return None;
        }
        g[path[at]] = Some(k as u8);
    }
    let s: Vec<String> = (0..h).map(|y| (0..w).map(|x| { let i = (y * w + x) as usize; if i == st { 'S' } else { match g[i] { None => '#', Some(0) => '.', Some(k) => (b'0' + k) as char } } }).collect()).collect();
    let s = s.join("|");
    let (n, _, out) = Sim::parse(&s).solve(40, 400_000);
    if n == 0 || out { None } else { Some((s, n)) }
}
