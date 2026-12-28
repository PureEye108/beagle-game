//! The Beagle Game: rules of the five games (no drawing here, so bots can play every level in the tests).
pub mod adv;
pub mod art;
pub mod bath;
pub mod choir;
pub mod dinner;
pub mod drive;
pub mod fly;
pub mod guard;
pub mod pull;
pub mod quilt;
pub mod quilt_levels;
pub mod run;
pub mod seeds;
pub mod seeds2;
pub mod sneak;
pub mod storm;
pub mod trip;

pub const DT: f32 = 1. / 60.;
pub const LEVELS: usize = 30;
pub const SNOOPY: usize = 0;
pub const JOY: usize = 1;
pub const WINNIE: usize = 2;
pub const JENNY: usize = 3;
pub const PUPPY: usize = 4;

/// A place between the last step and this one, so movement is smooth on every screen.
pub fn between(a: macroquad::math::Vec2, b: macroquad::math::Vec2, t: f32) -> macroquad::math::Vec2 {
    if a.distance(b) > 40. { b } else { a.lerp(b, t) }
}
#[derive(Clone)]
pub struct Rng(pub u32);
impl Rng {
    pub fn new(s: u32) -> Rng {
        let mut r = Rng(s.wrapping_mul(2654435761) ^ 0x51f15e | 1);
        for _ in 0..4 {
            r.next();
        }
        r
    }
    pub fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
    pub fn f(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * (self.next() % 10000) as f32 / 10000.
    }
    pub fn i(&mut self, n: usize) -> usize {
        ((self.next() >> 7) as usize) % n.max(1)
    }
    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.i(i + 1);
            v.swap(i, j);
        }
    }
}
#[cfg(test)]
mod tests;
