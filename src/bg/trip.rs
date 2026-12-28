//! Tet Road Trip: find the right seat for everybody, then drive on.
use super::*;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Rule {
    Next(usize, usize),
    Apart(usize, usize),
    Window(usize),
    Middle(usize),
    Front(usize),
    Back(usize),
    /// not beside the food
    NoFood(usize),
}
/// Seats: 0 1 2 behind the people, 3 4 5 at the back. 5 dogs and a basket of food.
pub const FOOD: usize = 5;
#[derive(Clone)]
pub struct Sim {
    pub n: usize,
    pub rules: Vec<Rule>,
    /// who sits where (dog number, or FOOD)
    pub seat: [usize; 6],
    pub fixed: [bool; 6],
    pub sol: [usize; 6],
    pub moves: usize,
    pub hints: usize,
}
pub fn beside(a: usize, b: usize) -> bool {
    let (x, y) = ((a % 3) as i32, (a / 3) as i32);
    let (u, v) = ((b % 3) as i32, (b / 3) as i32);
    (x - u).abs() + (y - v).abs() == 1
}
pub fn ok(r: Rule, s: &[usize; 6]) -> bool {
    let at = |d: usize| s.iter().position(|q| *q == d).unwrap();
    match r {
        Rule::Next(a, b) => beside(at(a), at(b)),
        Rule::Apart(a, b) => !beside(at(a), at(b)),
        Rule::Window(a) => at(a) % 3 != 1,
        Rule::Middle(a) => at(a) % 3 == 1,
        Rule::Front(a) => at(a) < 3,
        Rule::Back(a) => at(a) >= 3,
        Rule::NoFood(a) => !beside(at(a), at(FOOD)),
    }
}
fn perms() -> Vec<[usize; 6]> {
    let mut o = vec![];
    fn go(v: &mut [usize; 6], k: usize, o: &mut Vec<[usize; 6]>) {
        if k == 6 {
            o.push(*v);
            return;
        }
        for i in k..6 {
            v.swap(k, i);
            go(v, k + 1, o);
            v.swap(k, i);
        }
    }
    go(&mut [0, 1, 2, 3, 4, 5], 0, &mut o);
    o
}
impl Sim {
    pub fn new(n: usize) -> Sim {
        (0..).map(|k| Sim::with(n, n as u32 * 11 + 5 + k * 1000)).find(|s| s.ways() == 1).unwrap()
    }
    pub fn with(n: usize, seed: u32) -> Sim {
        let mut r = Rng::new(seed);
        let all = perms();
        let base = Rule::NoFood(WINNIE);
        let sol = loop {
            let s = all[r.i(all.len())];
            if ok(base, &s) {
                break s;
            }
        };
        // food always has its place; in the first levels some dogs are already in the car
        let known = [3, 3, 2, 2, 2, 1, 1, 1, 1, 1].get(n).copied().unwrap_or(0);
        let mut fixed = [false; 6];
        let mut o: Vec<usize> = (0..6).collect();
        r.shuffle(&mut o);
        for i in 0..6 {
            fixed[i] = sol[i] == FOOD;
        }
        for i in o.iter().filter(|i| sol[**i] != FOOD && sol[**i] != WINNIE).take(known) {
            fixed[*i] = true;
        }
        let mut pool = vec![];
        for a in 0..5 {
            pool.extend([Rule::Window(a), Rule::Middle(a), Rule::Front(a), Rule::Back(a)]);
            if a != WINNIE {
                pool.push(Rule::NoFood(a));
            }
            for b in a + 1..5 {
                pool.extend([Rule::Next(a, b), Rule::Apart(a, b)]);
            }
        }
        pool.retain(|q| ok(*q, &sol));
        // Puppy wants to be with her mum whenever it is true
        r.shuffle(&mut pool);
        if let Some(i) = pool.iter().position(|q| *q == Rule::Next(JENNY, PUPPY)) {
            pool.swap(0, i);
        }
        let fits = |rs: &[Rule]| all.iter().filter(|s| (0..6).all(|i| !fixed[i] || s[i] == sol[i]) && rs.iter().all(|q| ok(*q, s))).count();
        let mut rules = vec![base];
        let mut left = fits(&rules);
        for q in pool {
            if left == 1 {
                break;
            }
            rules.push(q);
            let k = fits(&rules);
            if k < left {
                left = k;
            } else {
                rules.pop();
            }
        }
        // take away what is not needed
        let mut i = 1;
        while i < rules.len() {
            let q = rules.remove(i);
            if fits(&rules) > 1 {
                rules.insert(i, q);
                i += 1;
            }
        }
        let mut seat = sol;
        for _ in 0..50 {
            let mut f: Vec<usize> = (0..6).filter(|i| !fixed[*i]).collect();
            let v: Vec<usize> = f.iter().map(|i| sol[*i]).collect();
            r.shuffle(&mut f);
            for (i, d) in f.iter().zip(v) {
                seat[*i] = d;
            }
            if !rules.iter().all(|q| ok(*q, &seat)) {
                break;
            }
        }
        Sim { n, rules, seat, fixed, sol, moves: 0, hints: 0 }
    }
    pub fn swap(&mut self, a: usize, b: usize) -> bool {
        if a == b || self.fixed[a] || self.fixed[b] || self.won() {
            return false;
        }
        self.seat.swap(a, b);
        self.moves += 1;
        true
    }
    pub fn hint(&mut self) -> Option<(usize, usize)> {
        let a = (0..6).find(|i| self.seat[*i] != self.sol[*i])?;
        let b = self.seat.iter().position(|d| *d == self.sol[a])?;
        Some((a, b))
    }
    pub fn won(&self) -> bool {
        self.rules.iter().all(|q| ok(*q, &self.seat))
    }
    pub fn ways(&self) -> usize {
        perms().iter().filter(|s| (0..6).all(|i| !self.fixed[i] || s[i] == self.sol[i]) && self.rules.iter().all(|q| ok(*q, s))).count()
    }
}
