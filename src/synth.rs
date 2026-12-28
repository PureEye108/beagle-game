//! All sounds and music are made here in code; there are no audio files.
const SR: f32 = 44100.;

/// Mono samples to a 16-bit stereo WAV file in memory.
pub fn wav(m: &[f32]) -> Vec<u8> {
    // the browser gets mono (half the memory)
    let ch: u32 = if cfg!(target_arch = "wasm32") { 1 } else { 2 };
    let n = m.len() as u32 * 2 * ch;
    let mut o = Vec::with_capacity(44 + n as usize);
    o.extend(b"RIFF");
    o.extend((36 + n).to_le_bytes());
    o.extend(b"WAVEfmt ");
    o.extend(16u32.to_le_bytes());
    o.extend(1u16.to_le_bytes());
    o.extend((ch as u16).to_le_bytes());
    o.extend((SR as u32).to_le_bytes());
    o.extend((SR as u32 * 2 * ch).to_le_bytes());
    o.extend((2 * ch as u16).to_le_bytes());
    o.extend(16u16.to_le_bytes());
    o.extend(b"data");
    o.extend(n.to_le_bytes());
    for s in m {
        let v = ((s.tanh()) * 30000.) as i16;
        for _ in 0..ch {
            o.extend(v.to_le_bytes());
        }
    }
    o
}
fn tri(p: f32) -> f32 {
    4. * (p.fract() - 0.5).abs() - 1.
}
fn sin(p: f32) -> f32 {
    (p.fract() * std::f32::consts::TAU).sin()
}
fn hz(m: f32) -> f32 {
    440. * 2f32.powf((m - 69.) / 12.)
}
struct Rng(u32);
impl Rng {
    fn n(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2. - 1.
    }
}
/// Sweep: frequency path f(t 0..1), volume path a(t 0..1)
fn sweep(len: f32, f: impl Fn(f32) -> f32, a: impl Fn(f32) -> f32, wave: impl Fn(f32) -> f32) -> Vec<f32> {
    let n = (len * SR) as usize;
    let mut p = 0.;
    (0..n)
        .map(|i| {
            let t = i as f32 / n as f32;
            p += f(t) / SR;
            wave(p) * a(t) * (t * 60.).min(1.) * ((1. - t) * 25.).min(1.)
        })
        .collect()
}
fn noise(len: f32, cut: impl Fn(f32) -> f32, a: impl Fn(f32) -> f32) -> Vec<f32> {
    let n = (len * SR) as usize;
    let mut r = Rng(77);
    let (mut l, mut l2) = (0., 0.);
    (0..n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let c = cut(t);
            l += (r.n() - l) * c;
            l2 += (l - l2) * c;
            l2 * a(t) * (t * 30.).min(1.) * ((1. - t) * 12.).min(1.)
        })
        .collect()
}
fn join(v: &[Vec<f32>], gap: f32) -> Vec<f32> {
    let mut o = vec![];
    for (i, x) in v.iter().enumerate() {
        let st = (i as f32 * gap * SR) as usize;
        if o.len() < st + x.len() {
            o.resize(st + x.len(), 0.);
        }
        for (j, s) in x.iter().enumerate() {
            o[st + j] += s;
        }
    }
    o
}
fn bell(m: f32, len: f32, v: f32) -> Vec<f32> {
    sweep(len, |_| hz(m), move |t| v * (-5. * t).exp(), |p| sin(p) + 0.35 * sin(p * 2.76) + 0.2 * sin(p * 4.))
}

pub fn effects() -> Vec<(&'static str, Vec<f32>)> {
    let bark = || sweep(0.13, |t| 520. - 280. * t + 160. * (t * 9.).sin(), |t| 0.8 * (1. - t), |p| tri(p) + 0.5 * tri(p * 2.02));
    vec![
        ("click", sweep(0.07, |t| 500. + 500. * t, |t| 0.5 * (1. - t), sin)),
        ("pop", sweep(0.12, |t| 300. + 900. * t * t, |t| 0.7 * (1. - t), sin)),
        ("bark", join(&[bark(), bark()], 0.17)),
        ("squeak", join(&[sweep(0.16, |t| 1300. + 900. * (t * 3.1).sin(), |_| 0.5, tri), sweep(0.2, |t| 1750. - 800. * t, |t| 0.5 * (1. - t), tri)], 0.17)),
        ("caught", join(&[sweep(0.26, |_| 311., |_| 0.5, tri), sweep(0.26, |_| 293., |_| 0.5, tri), sweep(0.26, |_| 277., |_| 0.5, tri), sweep(0.8, |t| 262. + 9. * (t * 40.).sin() - 30. * t, |t| 0.6 * (1. - t), tri)], 0.28)),
        ("chime", join(&[bell(76., 0.5, 0.35), bell(79., 0.5, 0.35), bell(84., 0.8, 0.4)], 0.08)),
        ("win", join(&[bell(72., 0.6, 0.35), bell(76., 0.6, 0.35), bell(79., 0.6, 0.35), bell(84., 0.6, 0.35), bell(79., 0.5, 0.3), bell(84., 0.7, 0.35), bell(88., 1.4, 0.45)], 0.13)),
        ("star", bell(88., 0.6, 0.35)),
        ("whoosh", noise(0.42, |t| 0.05 + 0.25 * (t * 3.14).sin(), |t| 2.6 * (t * 3.14).sin())),
        ("gust", noise(0.9, |t| 0.03 + 0.07 * (t * 3.14).sin(), |t| 3.4 * (t * 3.14).sin())),
        ("snore", join(&[noise(1.0, |t| 0.02 + 0.05 * t, |t| 2.6 * (t * 3.14).sin() * (0.6 + 0.4 * (t * 190.).sin())), sweep(0.8, |t| 420. - 150. * t, |t| 0.05 * (t * 3.14).sin(), sin)], 1.1)),
        ("hm", sweep(0.34, |t| 150. + 110. * t * t, |t| 0.8 * (t * 3.14).sin(), |p| tri(p) + 0.4 * tri(p * 2.))),
        ("move", sweep(0.09, |t| 210. + 160. * t, |t| 0.55 * (1. - t), sin)),
        ("bump", sweep(0.12, |t| 170. - 90. * t, |t| 0.8 * (1. - t), sin)),
        ("bloom", join(&[bell(83., 0.3, 0.14), bell(88., 0.35, 0.12)], 0.05)),
        ("mail", join(&[noise(0.12, |_| 0.5, |t| 0.7 * (1. - t)), bell(79., 0.5, 0.3), bell(86., 0.7, 0.35)], 0.09)),
        ("back", sweep(0.12, |t| 600. - 300. * t, |t| 0.4 * (1. - t), sin)),
        ("drop", sweep(0.09, |t| 900. + 700. * t, |t| 0.25 * (1. - t), sin)),
    ]
}

#[derive(Clone, Copy, PartialEq)]
enum I {
    Pizz,
    Bass,
    Bell,
    Uke,
    Pad,
    Snap,
}
struct Song {
    b: Vec<f32>,
    beat: f32,
}
impl Song {
    fn new(bpm: f32, beats: f32) -> Song {
        let beat = 60. / bpm;
        Song { b: vec![0.; (beats * beat * SR) as usize], beat }
    }
    fn note(&mut self, at: f32, len: f32, m: f32, i: I, v: f32) {
        let st = (at * self.beat * SR) as usize;
        let (dur, dec) = match i {
            I::Pizz => (0.5, 9.),
            I::Bass => (0.7, 5.),
            I::Bell => (1.6, 3.2),
            I::Uke => (0.9, 5.5),
            I::Pad => (len * self.beat + 0.8, 0.),
            I::Snap => (0.09, 45.),
        };
        let n = (dur * SR) as usize;
        let f = hz(m);
        let mut r = Rng(12345 + st as u32);
        let l = self.b.len();
        for j in 0..n {
            let t = j as f32 / SR;
            let p = t * f;
            let env = (t * 300.).min(1.) * (-dec * t).exp() * ((dur - t) * 40.).min(1.);
            let s = match i {
                I::Pizz => tri(p) * 0.8 + sin(p * 2.) * 0.3 * (-20. * t).exp(),
                I::Bass => sin(p) + 0.35 * tri(p) + 0.2 * sin(p * 3.) * (-18. * t).exp(),
                I::Bell => sin(p) * 0.8 + 0.25 * sin(p * 3.01) * (-6. * t).exp() + 0.1 * sin(p * 5.4) * (-12. * t).exp(),
                I::Uke => tri(p) * 0.6 + 0.3 * tri(p * 2.003) + 0.2 * sin(p * 3.) * (-10. * t).exp(),
                I::Pad => (sin(p) + 0.5 * sin(p * 1.004) + 0.2 * tri(p * 2.)) * (t * 1.4).min(1.) * ((dur - t) * 1.2).min(1.) * 0.6,
                I::Snap => r.n(),
            };
            self.b[(st + j) % l] += s * env * v; // wraps, so the loop has no gap
        }
    }
    /// "A4 1 C5 .5 - 1": note name, length in beats
    fn line(&mut self, mut at: f32, s: &str, i: I, v: f32) {
        let w: Vec<&str> = s.split_whitespace().collect();
        for c in w.chunks(2) {
            let len: f32 = c[1].parse().unwrap();
            if c[0] != "-" {
                self.note(at, len, name(c[0]), i, v);
            }
            at += len;
        }
    }
    fn done(mut self, echo: f32, mixv: f32) -> Vec<f32> {
        let d = (echo * self.beat * SR) as usize;
        let l = self.b.len();
        let dry = self.b.clone();
        for k in 1..4 {
            let g = mixv.powi(k as i32);
            for j in 0..l {
                self.b[j] += dry[(j + l * 4 - d * k) % l] * g;
            }
        }
        self.b
    }
}
fn name(s: &str) -> f32 {
    let b = s.as_bytes();
    let base = [9, 11, 0, 2, 4, 5, 7][(b[0] - b'A') as usize] as f32;
    let (acc, o) = match b[1] {
        b'#' => (1., b[2]),
        b'b' => (-1., b[2]),
        _ => (0., b[1]),
    };
    base + acc + ((o - b'0') as f32 + 1.) * 12.
}

/// Tip-toe jazz in A minor.
pub fn heist_music() -> Vec<f32> {
    let mut s = Song::new(116., 64.);
    let bars = ["A2 C3 E3 G3", "A2 G2 E2 G2", "D3 F3 A3 F3", "D3 C3 B2 A2", "A2 C3 E3 G3", "F2 A2 C3 E3", "B2 D3 F3 D3", "E2 G#2 B2 E2"];
    for r in 0..2 {
        for (i, b) in bars.iter().enumerate() {
            for (j, n) in b.split(' ').enumerate() {
                s.note((r * 32 + i * 4 + j) as f32, 1., name(n), I::Bass, 0.34);
            }
            for b in [1., 3.] {
                s.note((r * 32 + i * 4) as f32 + b, 0.2, 60., I::Snap, 0.09);
            }
        }
    }
    let a = "- .5 A4 .5 C5 .5 - .5 E5 .5 D#5 .5 E5 .5 - .5  - .5 G5 .5 E5 .5 - .5 C5 1 A4 1  - .5 D5 .5 F5 .5 - .5 A5 .5 G#5 .5 A5 .5 - .5  - .5 F5 .5 D5 .5 - .5 B4 1 A4 1
             - .5 A4 .5 C5 .5 - .5 E5 .5 D#5 .5 E5 .5 - .5  - .5 A5 .5 G5 .5 E5 .5 F5 1 C5 1  - .5 D5 .5 B4 .5 D5 .5 F5 .5 - .5 D5 1  E5 .5 - .5 G#4 .5 - .5 E4 1 - 1";
    s.line(0., a, I::Pizz, 0.3);
    s.line(32., a, I::Pizz, 0.22);
    s.line(32., "E6 2 C6 2 D6 2 E6 2 F6 2 D6 2 C6 2 B5 2 E6 2 C6 2 A5 2 C6 2 B5 2 F5 2 G#5 2 B5 2", I::Bell, 0.12);
    s.done(0.75, 0.22)
}
/// Slow, airy, D pentatonic.
pub fn wind_music() -> Vec<f32> {
    let mut s = Song::new(76., 64.);
    let ch = [["D3", "A3", "F#4"], ["B2", "F#3", "D4"], ["G2", "D3", "B3"], ["A2", "E3", "C#4"], ["D3", "A3", "F#4"], ["G2", "B3", "D4"], ["E3", "B3", "G4"], ["A2", "E3", "A3"]];
    for r in 0..2 {
        for (i, c) in ch.iter().enumerate() {
            let at = (r * 32 + i * 4) as f32;
            for n in c {
                s.note(at, 4., name(n), I::Pad, 0.13);
            }
            for (j, q) in [0, 1, 2, 1].iter().enumerate() {
                s.note(at + j as f32, 1., name(c[*q]) + 12., I::Uke, 0.09);
            }
        }
    }
    s.line(0., "F#5 1.5 E5 .5 D5 2 - 1 B4 1 D5 2 E5 1.5 D5 .5 B4 2 A4 3 - 1 F#5 1.5 A5 .5 B5 2 A5 1 F#5 1 D5 2 E5 1.5 F#5 .5 G5 1 E5 1 A5 3 - 1", I::Bell, 0.2);
    s.line(32., "D6 1 B5 1 A5 2 F#5 1 A5 1 B5 2 - 1 B5 1 D6 1 B5 1 A5 3 - 1 F#5 1 E5 1 D5 2 B4 1 D5 1 G5 2 E5 1.5 D5 .5 E5 1 F#5 1 D5 3 - 1", I::Bell, 0.17);
    s.done(1.5, 0.34)
}
/// A small bouncy waltz in F.
pub fn snail_music() -> Vec<f32> {
    let mut s = Song::new(126., 96.);
    let ch = [("F2", ["A3", "C4", "F4"]), ("C2", ["G3", "C4", "E4"]), ("D2", ["A3", "D4", "F4"]), ("A2", ["A3", "C4", "E4"]), ("Bb2", ["Bb3", "D4", "F4"]), ("F2", ["A3", "C4", "F4"]), ("G2", ["B3", "D4", "F4"]), ("C2", ["Bb3", "C4", "E4"])];
    for r in 0..4 {
        for (i, (b, c)) in ch.iter().enumerate() {
            let at = (r * 24 + i * 3) as f32;
            s.note(at, 1., name(b) + 12., I::Bass, 0.3);
            for q in [1., 2.] {
                for (j, n) in c.iter().enumerate() {
                    s.note(at + q + j as f32 * 0.03, 1., name(n), I::Uke, 0.1);
                }
            }
        }
    }
    let a = "C5 1 A4 1 C5 1 E5 2 C5 1 F5 1 E5 1 D5 1 C5 3 D5 1 F5 1 Bb5 1 A5 2 F5 1 G5 1 F5 1 D5 1 C5 2 - 1";
    let b = "A5 1 G5 1 F5 1 G5 2 E5 1 F5 1 E5 1 D5 1 E5 1 C5 2 D5 1.5 E5 .5 F5 1 C5 2 A4 1 B4 1 D5 1 G5 1 E5 2 - 1";
    s.line(0., a, I::Bell, 0.2);
    s.line(24., b, I::Bell, 0.2);
    s.line(48., a, I::Pizz, 0.26);
    s.line(72., b, I::Bell, 0.2);
    s.done(1., 0.2)
}

/// Fast and cheerful, in G: Puppy runs.
pub fn run_music() -> Vec<f32> {
    let mut s = Song::new(152., 64.);
    let ch = [("G2", ["B3", "D4", "G4"]), ("E2", ["B3", "E4", "G4"]), ("C3", ["C4", "E4", "G4"]), ("D3", ["C4", "D4", "F#4"])];
    for i in 0..16 {
        let (b, c) = &ch[i % 4];
        let at = i as f32 * 4.;
        for q in 0..4 {
            s.note(at + q as f32, 1., name(b) + if q == 2 { 7. } else { 0. }, I::Bass, if q % 2 == 0 { 0.32 } else { 0.16 });
            for n in c {
                s.note(at + q as f32 + 0.5, 0.5, name(n), I::Uke, 0.08);
            }
            if q % 2 == 1 {
                s.note(at + q as f32, 0.2, 60., I::Snap, 0.08);
            }
        }
    }
    let a = "D5 .5 G5 .5 B5 1 A5 .5 G5 .5 D5 1 E5 .5 G5 .5 B5 1 G5 1 - 1 C6 .5 B5 .5 A5 .5 G5 .5 E5 1 G5 1 A5 1 F#5 1 D5 1 - 1";
    let b = "G5 .5 A5 .5 B5 .5 D6 .5 B5 1 G5 1 E5 .5 F#5 .5 G5 .5 B5 .5 G5 2 C6 1 E6 1 D6 .5 C6 .5 A5 1 B5 .5 A5 .5 F#5 1 G5 1 - 1";
    s.line(0., a, I::Pizz, 0.28);
    s.line(16., b, I::Pizz, 0.28);
    s.line(32., a, I::Bell, 0.17);
    s.line(48., b, I::Bell, 0.17);
    s.done(0.5, 0.18)
}
/// A quiet cradle song in C: Joy cuddles.
pub fn joy_music() -> Vec<f32> {
    let mut s = Song::new(72., 48.);
    let ch = [["C3", "G3", "E4"], ["A2", "E3", "C4"], ["F2", "C3", "A3"], ["G2", "D3", "B3"], ["C3", "G3", "E4"], ["F2", "C3", "A3"], ["D3", "A3", "F4"], ["G2", "D3", "B3"]];
    for r in 0..2 {
        for (i, c) in ch.iter().enumerate() {
            let at = (r * 24 + i * 3) as f32;
            for (j, n) in c.iter().enumerate() {
                s.note(at, 3., name(n), I::Pad, 0.1);
                s.note(at + j as f32, 1., name(n) + 12., I::Uke, 0.12);
            }
        }
    }
    let a = "G4 1 C5 1 E5 1 E5 2 C5 1 A4 1 C5 1 F5 1 D5 3 E5 1 G5 1 E5 1 F5 2 A5 1 F5 1 E5 1 D5 1 D5 2 - 1";
    s.line(0., a, I::Bell, 0.2);
    s.line(24., a, I::Bell, 0.15);
    s.done(1., 0.3)
}

/// A dog sings "awoo" on one note (MIDI number).
pub fn howl(midi: i32) -> Vec<f32> {
    let f = hz(midi as f32);
    let len = 0.62;
    sweep(
        len,
        |t| f * (1. - 0.22 * (-t * 26.).exp()) * (1. + 0.011 * (t * len * 34.).sin() * (t * 4.).min(1.)) * if t > 0.86 { 1. - (t - 0.86) * 0.5 } else { 1. },
        |t| 0.62 * (t * 14.).min(1.) * (1. - t).powf(0.55),
        |p| sin(p) + 0.42 * sin(p * 2.) + 0.2 * sin(p * 3.) + 0.07 * tri(p),
    )
}
