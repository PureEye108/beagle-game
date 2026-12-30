//! Shared cartoon kit: ink-outlined drawing, text, buttons, sound, saves, screens.
use crate::synth;
use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound};
use macroquad::prelude::*;
use std::collections::{BTreeMap, HashMap};

/// Small bridge to the web page (see web/play.js), or to the iPhone app (see ios/App/Game.swift).
#[cfg(any(target_arch = "wasm32", target_os = "ios"))]
mod web {
    #[cfg(target_arch = "wasm32")]
    #[no_mangle]
    pub extern "C" fn cart_crate_version() -> u32 {
        1
    }
    extern "C" {
        fn cart_load(p: *mut u8, max: u32) -> u32;
        fn cart_save(p: *const u8, n: u32);
        #[cfg(target_arch = "wasm32")]
        fn cart_ask(p: *const u8, n: u32, out: *mut u8, max: u32) -> i32;
        pub fn cart_vi() -> i32;
        fn cart_locale(out: *mut u8, max: u32) -> u32;
        pub fn cart_lang(vi: i32);
        pub fn cart_ready();
        pub fn cart_quit();
    }
    pub fn load() -> String {
        let mut b = vec![0u8; 8192];
        let n = unsafe { cart_load(b.as_mut_ptr(), 8192) } as usize;
        b.truncate(n);
        String::from_utf8(b).unwrap_or_default()
    }
    /// The language of the visitor's browser, like "de-DE".
    pub fn locale() -> String {
        let mut b = vec![0u8; 64];
        let n = unsafe { cart_locale(b.as_mut_ptr(), 64) } as usize;
        b.truncate(n);
        String::from_utf8(b).unwrap_or_default()
    }
    pub fn save(s: &str) {
        unsafe { cart_save(s.as_ptr(), s.len() as u32) }
    }
    #[cfg(target_os = "ios")]
    pub fn ask(_: &str) -> Option<String> {
        None
    }
    #[cfg(target_arch = "wasm32")]
    pub fn ask(s: &str) -> Option<String> {
        let mut b = vec![0u8; 256];
        let n = unsafe { cart_ask(s.as_ptr(), s.len() as u32, b.as_mut_ptr(), 256) };
        if n < 0 {
            return None;
        }
        b.truncate(n as usize);
        String::from_utf8(b).ok()
    }
}
/// The language of the computer, like "de-DE".
fn locale() -> String {
    #[cfg(any(target_arch = "wasm32", target_os = "ios"))]
    return web::locale();
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetUserDefaultUILanguage() -> u16;
            fn LCIDToLocaleName(id: u32, out: *mut u16, n: i32, flags: u32) -> i32;
        }
        let mut b = [0u16; 85];
        // the language Windows itself is shown in
        let n = unsafe { LCIDToLocaleName(GetUserDefaultUILanguage() as u32, b.as_mut_ptr(), 85, 0) };
        return String::from_utf16_lossy(&b[..(n - 1).max(0) as usize]);
    }
    #[cfg(not(any(windows, target_arch = "wasm32", target_os = "ios")))]
    ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty())).unwrap_or_default()
}
/// One language of a game that speaks more than English and Vietnamese.
pub struct Tongue {
    pub code: &'static str,
    /// its own name for itself
    pub name: &'static str,
    /// lines "English<tab>translation"
    pub words: &'static str,
    /// None = the usual font
    pub font: Option<&'static [u8]>,
}
struct Tongues {
    list: &'static [Tongue],
    fonts: Vec<Font>,
    words: HashMap<&'static str, &'static str>,
    lang: usize,
}
/// The page or the app around the game keeps the progress.
pub const WEB: bool = cfg!(any(target_arch = "wasm32", target_os = "ios"));

pub const W: f32 = 1280.;
pub const H: f32 = 720.;
thread_local! {
    static DIM: std::cell::Cell<(f32, f32, bool)> = const { std::cell::Cell::new((W, H, false)) };
}
/// Size of the page the buttons and texts are on, and whether it stands upright (a phone held upright).
/// Wide: always 1280 x 720. Upright: 720 wide and as tall as the phone.
pub fn dim() -> (f32, f32, bool) {
    DIM.with(|d| d.get())
}
pub fn up() -> bool {
    dim().2
}
/// Upright only: a window on the page through which one sees a part of the game world.
#[derive(Clone, Copy)]
pub struct View {
    pub y: f32,
    pub h: f32,
    /// page units for one unit of the world
    pub z: f32,
    pub c: Vec2,
}
impl View {
    fn page(&self, p: Vec2) -> Vec2 {
        (p - self.c) * self.z + vec2(dim().0 / 2., self.y + self.h / 2.)
    }
    fn world(&self, p: Vec2) -> Vec2 {
        (p - vec2(dim().0 / 2., self.y + self.h / 2.)) / self.z + self.c
    }
}
pub const INK: Color = Color::new(0.20, 0.13, 0.19, 1.);
pub const CREAM: Color = Color::new(1.0, 0.97, 0.89, 1.);
/// Outline thickness.
pub const OW: f32 = 3.2;

pub fn rgb(h: u32) -> Color {
    Color::new(((h >> 16) & 255) as f32 / 255., ((h >> 8) & 255) as f32 / 255., (h & 255) as f32 / 255., 1.)
}
pub fn al(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, c.a * a)
}
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0., 1.);
    Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, a.a + (b.a - a.a) * t)
}
pub fn dark(c: Color, t: f32) -> Color {
    mix(c, Color::new(INK.r, INK.g, INK.b, c.a), t)
}
pub fn ease_back(t: f32) -> f32 {
    let t = t.clamp(0., 1.) - 1.;
    1. + 2.7 * t * t * t + 1.7 * t * t
}
/// Stable pseudo-random number 0..1 for decoration.
pub fn h01(i: i32) -> f32 {
    let mut x = (i as u32).wrapping_mul(2654435761) ^ 0x9e3779b9;
    x ^= x >> 15;
    x = x.wrapping_mul(0x85ebca6b);
    x ^= x >> 13;
    (x % 10000) as f32 / 10000.
}

// ---------- raw shapes ----------
pub fn fill(pts: &[Vec2], c: Color) {
    let n = pts.len();
    if n < 3 {
        return;
    }
    let m = pts.iter().fold(Vec2::ZERO, |a, b| a + *b) / n as f32;
    for i in 0..n {
        draw_triangle(m, pts[i], pts[(i + 1) % n], c);
    }
}
pub fn ell(x: f32, y: f32, rx: f32, ry: f32, rot: f32, c: Color) {
    let n = ((rx.max(ry)).sqrt() * 5.).clamp(12., 72.) as usize;
    let (s, co) = rot.sin_cos();
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        let (px, py) = (a.cos() * rx, a.sin() * ry);
        v.push(vec2(x + px * co - py * s, y + px * s + py * co));
    }
    fill(&v, c);
}
pub fn stroke(pts: &[Vec2], r: f32, c: Color) {
    for (i, p) in pts.iter().enumerate() {
        ell(p.x, p.y, r, r, 0., c);
        if i > 0 {
            let q = pts[i - 1];
            draw_line(q.x, q.y, p.x, p.y, r * 2., c);
        }
    }
}
/// See-through line: no dots on the joints, so nothing overlaps.
pub fn ribbon(pts: &[Vec2], r0: f32, r1: f32, c: Color) {
    let n = pts.len();
    if n < 2 {
        return;
    }
    let side = |i: usize| {
        let d = (pts[(i + 1).min(n - 1)] - pts[i.saturating_sub(1)]).normalize_or_zero();
        let f = i as f32 / (n - 1) as f32;
        vec2(-d.y, d.x) * (r0 + (r1 - r0) * f)
    };
    for i in 1..n {
        let (a, b) = (side(i - 1), side(i));
        draw_triangle(pts[i - 1] + a, pts[i - 1] - a, pts[i] + b, c);
        draw_triangle(pts[i - 1] - a, pts[i] - b, pts[i] + b, c);
    }
}
pub fn rr_pts(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<Vec2> {
    let r = r.min(w / 2.).min(h / 2.).max(0.1);
    let mut v = vec![];
    for (cx, cy, a0) in [(x + w - r, y + r, -90f32), (x + w - r, y + h - r, 0.), (x + r, y + h - r, 90.), (x + r, y + r, 180.)] {
        for i in 0..=7 {
            let a = (a0 + i as f32 / 7. * 90.).to_radians();
            v.push(vec2(cx + a.cos() * r, cy + a.sin() * r));
        }
    }
    v
}
pub fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
    fill(&rr_pts(x, y, w, h, r), c);
}
/// Rounded box with ink outline.
pub fn obox(x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
    rrect(x - OW, y - OW, w + OW * 2., h + OW * 2., r + OW, INK);
    rrect(x, y, w, h, r, c);
}
pub fn vgrad(x: f32, y: f32, w: f32, h: f32, a: Color, b: Color) {
    let v = |x: f32, y: f32, c: Color| Vertex::new(x, y, 0., 0., 0., c);
    draw_mesh(&Mesh { vertices: vec![v(x, y, a), v(x + w, y, a), v(x + w, y + h, b), v(x, y + h, b)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
}
/// Soft round light: centre colour fading to nothing.
pub fn glow(x: f32, y: f32, rx: f32, ry: f32, c: Color) {
    let n = 36u16;
    let mut vs = vec![Vertex::new(x, y, 0., 0., 0., c)];
    let mut ix = vec![];
    for i in 0..n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        vs.push(Vertex::new(x + a.cos() * rx, y + a.sin() * ry, 0., 0., 0., al(c, 0.)));
        ix.extend([0, 1 + i, 1 + (i + 1) % n]);
    }
    draw_mesh(&Mesh { vertices: vs, indices: ix, texture: None });
}
pub fn star_pts(x: f32, y: f32, r: f32, rot: f32) -> Vec<Vec2> {
    (0..10)
        .map(|i| {
            let a = rot - 1.5708 + i as f32 * 0.62832;
            let q = if i % 2 == 0 { r } else { r * 0.5 };
            vec2(x + a.cos() * q, y + a.sin() * q)
        })
        .collect()
}
pub fn star(x: f32, y: f32, r: f32, rot: f32, on: bool) {
    let p = star_pts(x, y, r, rot);
    let mut q = p.clone();
    q.push(p[0]);
    stroke(&q, r * 0.17 + 1.5, INK);
    fill(&p, if on { rgb(0xffd23f) } else { rgb(0x8d8398) });
    if on {
        ell(x - r * 0.2, y - r * 0.22, r * 0.17, r * 0.1, -0.6, al(WHITE, 0.8));
    }
}

/// Draws a character twice: once in ink (bigger), once in colour, so all parts share one outline.
pub struct Pen {
    pub at: Vec2,
    pub sc: f32,
    pub fx: f32,
    pub rot: f32,
    pub sq: f32,
    ink: bool,
    pub ow: f32,
}
impl Pen {
    pub fn p(&self, x: f32, y: f32) -> Vec2 {
        let (x, y) = (x * self.fx * self.sc * (2. - self.sq), y * self.sc * self.sq);
        let (s, c) = self.rot.sin_cos();
        self.at + vec2(x * c - y * s, x * s + y * c)
    }
    fn e(&self) -> f32 {
        if self.ink { self.ow } else { 0. }
    }
    pub fn ell(&self, x: f32, y: f32, rx: f32, ry: f32, rot: f32, c: Color) {
        let q = self.p(x, y);
        let e = self.e();
        ell(q.x, q.y, rx * self.sc + e, ry * self.sc + e, rot * self.fx + self.rot, if self.ink { al(INK, c.a) } else { c });
    }
    pub fn limb(&self, pts: &[(f32, f32)], r: f32, c: Color) {
        let v: Vec<_> = pts.iter().map(|a| self.p(a.0, a.1)).collect();
        stroke(&v, r * self.sc + self.e(), if self.ink { INK } else { c });
    }
    pub fn poly(&self, pts: &[(f32, f32)], c: Color) {
        let mut v: Vec<_> = pts.iter().map(|a| self.p(a.0, a.1)).collect();
        if self.ink {
            v.push(v[0]);
            stroke(&v, self.ow, INK);
        } else {
            fill(&v, c);
        }
    }
    // details: colour pass only
    pub fn d_ell(&self, x: f32, y: f32, rx: f32, ry: f32, rot: f32, c: Color) {
        if !self.ink {
            self.ell(x, y, rx, ry, rot, c);
        }
    }
    pub fn d_line(&self, pts: &[(f32, f32)], r: f32, c: Color) {
        if !self.ink {
            self.limb(pts, r, c);
        }
    }
    pub fn d_poly(&self, pts: &[(f32, f32)], c: Color) {
        if !self.ink {
            self.poly(pts, c);
        }
    }
    pub fn eye(&self, x: f32, y: f32, r: f32, shut: bool) {
        if shut {
            self.d_line(&[(x - r, y), (x, y + r * 0.6), (x + r, y)], 1.3, INK);
        } else {
            self.d_ell(x, y, r, r * 1.15, 0., INK);
            self.d_ell(x + r * 0.3, y - r * 0.4, r * 0.36, r * 0.36, 0., WHITE);
        }
    }
}
pub fn toon(at: Vec2, sc: f32, fx: f32, rot: f32, f: impl Fn(&Pen)) {
    toon_sq(at, sc, fx, rot, 1., f)
}
/// Same, with squash and stretch (sq below 1 = flatter and wider).
pub fn toon_sq(at: Vec2, sc: f32, fx: f32, rot: f32, sq: f32, f: impl Fn(&Pen)) {
    for ink in [true, false] {
        f(&Pen { at, sc, fx, rot, sq, ink, ow: OW * sc.clamp(0.55, 1.5) });
    }
}

pub struct Part {
    pub p: Vec2,
    pub v: Vec2,
    pub life: f32,
    pub max: f32,
    pub r: f32,
    pub c: Color,
    pub g: f32,
    /// 0 dot, 1 star, 2 petal, 3 heart
    pub kind: u8,
}
pub struct Test {
    pub scene: i32,
    pub frames: u32,
    pub out: String,
}
pub struct K {
    font: Font,
    pub s: f32,
    pub m: Vec2,
    /// size of the page: 1280 x 720, or 720 x (tall) on an upright phone
    pub w: f32,
    pub h: f32,
    pub up: bool,
    /// this game has an upright layout
    pub tall: bool,
    /// the pointer in the game world, and whether it is on the world (not on a button below it)
    pub wm: Vec2,
    pub inw: bool,
    /// everything that touches the screen now, and what has just touched it (true = the main finger)
    pub pts: Vec<Vec2>,
    taps: Vec<(Vec2, bool)>,
    finger: Option<u64>,
    v: Option<View>,
    vis: std::cell::Cell<Rect>,
    cs: std::cell::Cell<f32>,
    off: Vec2,
    /// drawing goes into the window now
    iv: std::cell::Cell<bool>,
    /// the flying pieces belong to the page, not to the world
    pub page_parts: bool,
    cam: Option<Vec2>,
    padc: Option<(Vec2, f32)>,
    /// thumb pad on upright phones, length 0 to 1
    pub stick: Vec2,
    pub click: bool,
    pub held: bool,
    pub t: f32,
    pub dt: f32,
    snd: HashMap<&'static str, Sound>,
    music: Option<Sound>,
    tunes: Vec<Sound>,
    tune: usize,
    pub sound_on: bool,
    pub vi: bool,
    tongues: Option<Tongues>,
    save: BTreeMap<String, String>,
    file: Option<std::path::PathBuf>,
    pub test: Option<Test>,
    frame: u32,
    pub parts: Vec<Part>,
    trans: Option<(f32, i32, bool)>,
    pub shake: f32,
    pub ui_t: f32,
    full: bool,
    pub quit: bool,
}

pub fn conf(title: &str, icon: Option<miniquad::conf::Icon>) -> Conf {
    let big = if std::env::var("CARTOON_BIG").is_ok() { 2 } else { 1 };
    // CARTOON_SIZE=390x844 tries the shape of a phone
    let (w, h) = std::env::var("CARTOON_SIZE").ok().and_then(|v| v.split_once('x').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))).unwrap_or((1280 * big, 720 * big));
    Conf { window_title: title.into(), window_width: w, window_height: h, high_dpi: true, sample_count: 4, icon, ..Default::default() }
}

impl K {
    pub async fn new(name: &str, music: fn() -> Vec<f32>) -> K {
        // CARTOON_TEST=scene,frames,file.png plays by itself and saves one picture (used to check the games)
        let test = std::env::var("CARTOON_TEST").ok().and_then(|v| {
            let p: Vec<_> = v.split(',').collect();
            Some(Test { scene: p.first()?.parse().ok()?, frames: p.get(1)?.parse().ok()?, out: p.get(2)?.to_string() })
        });
        let dir = std::env::var_os("APPDATA").map(std::path::PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".local/share")));
        let file = dir.map(|d| d.join("CartoonGames")).filter(|_| test.is_none() && !WEB).and_then(|d| {
            std::fs::create_dir_all(&d).ok()?;
            Some(d.join(format!("{name}.txt")))
        });
        let mut save = BTreeMap::new();
        #[cfg(any(target_arch = "wasm32", target_os = "ios"))]
        let text = Some(web::load());
        #[cfg(not(any(target_arch = "wasm32", target_os = "ios")))]
        let text = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok());
        if let Some(s) = text {
            for l in s.lines() {
                if let Some((a, b)) = l.split_once('=') {
                    save.insert(a.to_string(), b.to_string());
                }
            }
        }
        let mut font = load_ttf_font_from_bytes(include_bytes!("../assets/Baloo2.ttf")).unwrap();
        font.set_filter(FilterMode::Linear);
        let mut snd = HashMap::new();
        let mut mus = None;
        if test.is_none() {
            for (n, b) in synth::effects() {
                if let Ok(s) = load_sound_from_bytes(&synth::wav(&b)).await {
                    snd.insert(n, s);
                }
            }
            mus = load_sound_from_bytes(&synth::wav(&music())).await.ok();
        }
        // the web page knows the visitor's language; on a PC the first start is in Vietnamese
        #[cfg(any(target_arch = "wasm32", target_os = "ios"))]
        let vi = unsafe { web::cart_vi() } != 0;
        #[cfg(not(any(target_arch = "wasm32", target_os = "ios")))]
        let vi = if test.is_some() { std::env::var("CARTOON_VI").is_ok() } else { save.get("lang").map(|s| s == "vi").unwrap_or(true) };
        let sound_on = save.get("sound").map(|s| s != "0").unwrap_or(true);
        if let Some(m) = &mus {
            play_sound(m, PlaySoundParams { looped: true, volume: if sound_on { 0.42 } else { 0. } });
        }
        #[cfg(any(target_arch = "wasm32", target_os = "ios"))]
        unsafe {
            web::cart_ready()
        };
        K { font, s: 1., m: Vec2::ZERO, w: W, h: H, up: false, tall: false, wm: Vec2::ZERO, inw: true, pts: vec![], taps: vec![], finger: None, v: None, vis: std::cell::Cell::new(Rect::new(0., 0., W, H)), cs: std::cell::Cell::new(1.), off: Vec2::ZERO, iv: std::cell::Cell::new(false), page_parts: false, cam: None, padc: None, stick: Vec2::ZERO, click: false, held: false, t: 0., dt: 0., snd, music: mus, tunes: vec![], tune: 0, sound_on, vi, tongues: None, save, file, test, frame: 0, parts: vec![], trans: None, shake: 0., ui_t: 0., full: false, quit: false }
    }
    pub async fn add_sound(&mut self, name: &'static str, b: Vec<f32>) {
        if self.test.is_none() {
            if let Ok(s) = load_sound_from_bytes(&synth::wav(&b)).await {
                self.snd.insert(name, s);
            }
        }
    }
    /// More music: number 0 is the first tune, 1 the next one added here.
    pub async fn add_tune(&mut self, m: Vec<f32>) {
        if self.test.is_some() {
            return;
        }
        if self.tunes.is_empty() {
            self.tunes.extend(self.music.clone());
        }
        if let Ok(s) = load_sound_from_bytes(&synth::wav(&m)).await {
            self.tunes.push(s);
        }
    }
    pub fn play_tune(&mut self, i: usize) {
        if i == self.tune || i >= self.tunes.len() {
            return;
        }
        if let Some(m) = &self.music {
            stop_sound(m);
        }
        self.tune = i;
        self.music = Some(self.tunes[i].clone());
        play_sound(&self.tunes[i], PlaySoundParams { looped: true, volume: if self.sound_on { 0.42 } else { 0. } });
    }
    pub fn tr<'a>(&self, en: &'a str, vi: &'a str) -> &'a str {
        if self.vi {
            return vi;
        }
        self.tongues.as_ref().and_then(|t| t.words.get(en).copied()).unwrap_or(en)
    }
    /// More languages. The first two of the list are English and Vietnamese (their words are in the code).
    /// Without an earlier choice the game speaks the language of the computer.
    pub fn languages(&mut self, list: &'static [Tongue]) {
        let mut fonts = vec![];
        for t in list {
            fonts.push(match t.font {
                None => self.font.clone(),
                Some(b) => {
                    let mut f = load_ttf_font_from_bytes(b).unwrap();
                    f.set_filter(FilterMode::Linear);
                    f
                }
            });
        }
        self.tongues = Some(Tongues { list, fonts, words: HashMap::new(), lang: 0 });
        let want = if self.test.is_some() {
            std::env::var("CARTOON_LANG").unwrap_or(if self.vi { "vi" } else { "en" }.into())
        } else {
            self.get("lang").cloned().unwrap_or_else(locale)
        };
        let two: String = want.to_lowercase().chars().take(2).collect();
        self.speak(list.iter().position(|t| t.code == two).unwrap_or(0));
    }
    pub fn lang(&self) -> usize {
        self.tongues.as_ref().map(|t| t.lang).unwrap_or(self.vi as usize)
    }
    fn speak(&mut self, i: usize) {
        if let Some(t) = &mut self.tongues {
            t.lang = i;
            t.words = t.list[i].words.lines().filter_map(|l| l.split_once('\t')).collect();
            self.font = t.fonts[i].clone();
            self.vi = i == 1;
        }
    }
    /// The page with all languages. True = done.
    pub fn language_page(&mut self) -> bool {
        let Some(t) = &self.tongues else { return true };
        let (list, now) = (t.list, t.lang);
        let mut done = is_key_pressed(KeyCode::Escape);
        for (i, l) in list.iter().enumerate() {
            let x = self.w / 2. + ((i % 2) as f32 - 0.5) * if self.up { 344. } else { 380. };
            let y = if self.up { self.h * 0.5 - 200. + (i / 2) as f32 * 100. } else { 196. + (i / 2) as f32 * 88. };
            let f = self.tongues.as_ref().unwrap().fonts[i].clone();
            let own = std::mem::replace(&mut self.font, f);
            let hit = self.button(x, y, if self.up { 320. } else { 340. }, 68., l.name, if i == now { rgb(0xffd23f) } else { CREAM });
            self.font = own;
            if hit {
                self.speak(i);
                self.set("lang", l.code);
                #[cfg(any(target_arch = "wasm32", target_os = "ios"))]
                if i < 2 {
                    unsafe { web::cart_lang(i as i32) };
                }
                done = true;
            }
        }
        done
    }
    pub fn get(&self, k: &str) -> Option<&String> {
        self.save.get(k)
    }
    pub fn num(&self, k: &str) -> i32 {
        self.get(k).and_then(|s| s.parse().ok()).unwrap_or(0)
    }
    pub fn set(&mut self, k: &str, v: impl ToString) {
        self.save.insert(k.into(), v.to_string().replace('\n', " "));
        let s: String = self.save.iter().map(|(a, b)| format!("{a}={b}\n")).collect();
        #[cfg(any(target_arch = "wasm32", target_os = "ios"))]
        web::save(&s);
        if let Some(f) = &self.file {
            let _ = std::fs::write(f, s);
        }
    }
    /// Leaves the game: closes the program, or goes back to the website.
    pub fn leave(&mut self) {
        #[cfg(any(target_arch = "wasm32", target_os = "ios"))]
        unsafe {
            web::cart_quit()
        };
        self.quit = !WEB;
    }
    /// Web only: a text box from the browser, so phones show their keyboard.
    #[allow(unused_variables)]
    pub fn ask(&self, old: &str) -> Option<String> {
        #[cfg(any(target_arch = "wasm32", target_os = "ios"))]
        return web::ask(old);
        #[cfg(not(any(target_arch = "wasm32", target_os = "ios")))]
        None
    }
    pub fn play(&self, n: &str) {
        self.play_v(n, 0.6)
    }
    pub fn play_v(&self, n: &str, v: f32) {
        if self.sound_on {
            if let Some(s) = self.snd.get(n) {
                play_sound(s, PlaySoundParams { looped: false, volume: v });
            }
        }
    }
    pub fn begin(&mut self) {
        self.dt = if self.test.is_some() { 1. / 60. } else { get_frame_time().min(0.05) };
        self.t += self.dt;
        self.ui_t += self.dt;
        self.shake = (self.shake - self.dt * 2.5).max(0.);
        let (sw, sh) = (screen_width(), screen_height());
        self.up = self.tall && sh > sw * 1.1;
        (self.w, self.h) = if self.up { (720., (720. * sh / sw).clamp(1160., 1640.)) } else { (W, H) };
        DIM.with(|d| d.set((self.w, self.h, self.up)));
        self.s = (sw / self.w).min(sh / self.h).max(0.05);
        let q = self.shake * self.shake * 14.;
        self.off = vec2((self.t * 71.).sin(), (self.t * 57.).cos()) * q;
        // what the view was in the last picture, for the pointer
        let old = self.v.take().filter(|_| self.up);
        self.ui();
        let (s, w, h) = (self.s, self.w, self.h);
        let page = |x: f32, y: f32| vec2((x - sw / 2.) / s + w / 2., (y - sh / 2.) / s + h / 2.);
        let (mx, my) = mouse_position();
        self.m = page(mx, my);
        let busy = self.trans.is_some();
        self.click = is_mouse_button_pressed(MouseButton::Left) && !busy;
        self.held = is_mouse_button_down(MouseButton::Left) && !busy;
        self.taps.clear();
        self.pts.clear();
        // fingers: the first one plays, others may press buttons at the same time
        let dpi = screen_dpi_scale();
        let all: Vec<Touch> = touches();
        let live = |t: &&Touch| !matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled);
        let tp = |t: &Touch| page(t.position.x / dpi, t.position.y / dpi);
        if self.up && all.iter().any(|t| live(&t)) {
            if !all.iter().filter(live).any(|t| Some(t.id) == self.finger) {
                self.finger = all.iter().filter(live).min_by_key(|t| (t.phase != TouchPhase::Started, t.id)).map(|t| t.id);
            }
            self.click = false;
            for t in all.iter().filter(live) {
                let main = Some(t.id) == self.finger;
                if main {
                    self.m = tp(t);
                    self.held = !busy;
                }
                if !busy {
                    self.pts.push(tp(t));
                    if t.phase == TouchPhase::Started {
                        self.taps.push((tp(t), main));
                        self.click |= main;
                    }
                }
            }
        } else {
            self.finger = None;
            if self.click {
                self.taps.push((self.m, true));
            }
            if self.held {
                self.pts.push(self.m);
            }
        }
        self.wm = old.map(|v| v.world(self.m)).unwrap_or(self.m);
        self.inw = match old {
            Some(v) => self.m.y > v.y && self.m.y < v.y + v.h,
            None => self.m.y > 80. || self.m.x < self.w - 90.,
        };
        // the thumb pad
        self.stick = Vec2::ZERO;
        if let Some((c, r)) = self.padc.take().filter(|_| self.up) {
            if let Some(p) = self.pts.iter().filter(|p| p.y > c.y - r * 1.25 && p.distance(c) < r * 2.4).min_by(|a, b| a.distance(c).total_cmp(&b.distance(c))) {
                let d = *p - c;
                if d.length() > r * 0.14 {
                    self.stick = d.clamp_length_max(r) / r;
                }
            }
        }
        if !WEB && is_key_pressed(KeyCode::F11) {
            self.full = !self.full;
            set_fullscreen(self.full);
        }
        let dt = self.dt;
        for p in &mut self.parts {
            p.life -= dt;
            p.v.y += p.g * dt;
            p.v *= 1. - 1.2 * dt;
            p.p += p.v * dt;
        }
        self.parts.retain(|p| p.life > 0.);
    }
    pub fn burst(&mut self, p: Vec2, n: usize, c: Color, sp: f32, kind: u8) {
        for i in 0..n {
            let a = i as f32 / n as f32 * 6.283 + rand::gen_range(-0.3, 0.3);
            let l = rand::gen_range(0.4, 0.9);
            self.parts.push(Part { p, v: vec2(a.cos(), a.sin()) * sp * rand::gen_range(0.4, 1.), life: l, max: l, r: rand::gen_range(4., 9.), c, g: 120., kind });
        }
    }
    pub fn draw_parts(&self) {
        if self.page_parts && self.iv.get() {
            return;
        }
        for p in &self.parts {
            let f = (p.life / p.max).min(1.);
            let r = p.r * f.sqrt();
            match p.kind {
                1 => star(p.p.x, p.p.y, r * 1.3, p.life * 4., true),
                2 => ell(p.p.x, p.p.y, r * 1.2, r * 0.6, p.life * 5., p.c),
                3 => heart(p.p.x, p.p.y, r * 1.3, p.c),
                _ => {
                    ell(p.p.x, p.p.y, r + 2., r + 2., 0., INK);
                    ell(p.p.x, p.p.y, r, r, 0., p.c)
                }
            }
        }
    }
    /// Close the iris, switch to `scene`, open again.
    pub fn go(&mut self, scene: i32) {
        if self.trans.is_none() {
            self.trans = Some((0., scene, false));
            self.play_v("whoosh", 0.35);
        }
    }
    pub fn busy(&self) -> bool {
        self.trans.is_some()
    }
    /// Finish the frame. Returns a scene number when it is time to switch.
    pub async fn end(&mut self) -> Option<i32> {
        let mut out = None;
        let mut clear = false;
        self.ui();
        let (pw, ph) = (self.w, self.h);
        let mid = vec2(pw, ph) / 2.;
        if let Some((t, sc, sw)) = &mut self.trans {
            *t += self.dt / 0.38;
            let r = if *sw { *t } else { 1. - *t }.clamp(0., 1.);
            let r = r * r * (mid.length() + 46.);
            let n = 64;
            for i in 0..n {
                let a = i as f32 / n as f32 * 6.2832;
                let b = (i + 1) as f32 / n as f32 * 6.2832;
                let (u, v) = (vec2(a.cos(), a.sin()), vec2(b.cos(), b.sin()));
                let c = mid;
                draw_triangle(c + u * r, c + u * 2600., c + v * 2600., INK);
                draw_triangle(c + u * r, c + v * 2600., c + v * r, INK);
            }
            if *t >= 1. {
                if *sw {
                    clear = true;
                } else {
                    out = Some(*sc);
                    *t = 0.;
                    *sw = true;
                    self.ui_t = 0.;
                    self.parts.clear();
                    self.cam = None;
                    self.page_parts = false;
                }
            }
        }
        if clear {
            self.trans = None;
        }
        // bars outside the picture
        for (x, y, w, h) in [(-3000., -3000., 3000., 8000.), (pw, -3000., 3000., 8000.), (-3000., -3000., 8000., 3000.), (-3000., ph, 8000., 3000.)] {
            draw_rectangle(x, y, w, h, INK);
        }
        self.frame += 1;
        if let Some(t) = &self.test {
            // CARTOON_EVERY=40 also saves a picture every 40 frames on the way
            if let Some(n) = std::env::var("CARTOON_EVERY").ok().and_then(|n| n.parse::<i32>().ok()) {
                if self.frame as i32 % n == 0 {
                    let mut im = get_screen_data();
                    im.bytes.chunks_mut(4).for_each(|p| p[3] = 255);
                    im.export_png(&t.out.replace(".png", &format!("_{:05}.png", self.frame)));
                }
            }
            if self.frame == t.frames {
                let mut im = get_screen_data();
                im.bytes.chunks_mut(4).for_each(|p| p[3] = 255);
                im.export_png(&t.out);
                self.quit = true;
            }
        }
        // The graphics library forgets letters when their store grows while it is still in use (text became black boxes).
        // So the last thing in every picture is never a letter.
        draw_rectangle(0., 0., 1., 1., al(INK, 0.004));
        next_frame().await;
        out
    }

    // ---------- text ----------
    /// Size of the letters in the letter store. Big ones only in steps, so that a sharp phone screen does not fill the store.
    fn px(&self, size: f32) -> u16 {
        let f = (size * self.cs.get()).max(4.) as u16;
        match f {
            0..=31 => f,
            32..=63 => f.div_ceil(4) * 4,
            _ => (f.div_ceil(8) * 8).min(160),
        }
    }
    pub fn tw(&self, s: &str, size: f32) -> f32 {
        let f = self.px(size);
        measure_text(s, Some(&self.font), f, size / f as f32).width
    }
    pub fn text(&self, s: &str, x: f32, y: f32, size: f32, c: Color) {
        let f = self.px(size);
        draw_text_ex(s, x, y + size * 0.32, TextParams { font: Some(&self.font), font_size: f, font_scale: size / f as f32, color: c, ..Default::default() });
    }
    /// The size at which the text is not wider than w.
    pub fn fit(&self, s: &str, size: f32, w: f32) -> f32 {
        let n = self.tw(s, size);
        if n > w { size * w / n } else { size }
    }
    /// Centred text; y is the middle of the line.
    fn line(&self) -> f32 {
        if self.iv.get() { W - 60. } else { self.w - if self.up { 36. } else { 60. } }
    }
    pub fn ctext(&self, s: &str, x: f32, y: f32, size: f32, c: Color) {
        let size = self.fit(s, size, self.line());
        self.text(s, x - self.tw(s, size) / 2., y, size, c);
    }
    pub fn otext(&self, s: &str, x: f32, y: f32, size: f32, c: Color) {
        let size = self.fit(s, size, self.line());
        let x = x - self.tw(s, size) / 2.;
        let o = (size * 0.075).max(2.5);
        for i in 0..12 {
            let a = i as f32 * 0.5236;
            self.text(s, x + a.cos() * o, y + a.sin() * o, size, INK);
        }
        self.text(s, x, y + o * 1.3, size, INK);
        self.text(s, x, y, size, c);
    }
    /// Bouncy title, each letter its own height.
    pub fn title(&self, s: &str, x: f32, y: f32, size: f32, cols: &[Color]) {
        let one: f32 = s.chars().map(|c| if c == ' ' { size * 0.26 } else { self.tw(&c.to_string(), size) + size * 0.05 }).sum();
        let size = size * ((self.w - if self.up { 44. } else { 150. }) / one).min(1.);
        let wd = |ch: char| if ch == ' ' { size * 0.26 } else { self.tw(&ch.to_string(), size) + size * 0.05 };
        let mut cx = x - s.chars().map(wd).sum::<f32>() / 2.;
        for (i, ch) in s.chars().enumerate() {
            let w = wd(ch);
            let pop = ease_back((self.ui_t * 2.2 - i as f32 * 0.09).clamp(0., 1.));
            let yy = y + (self.t * 2.2 + i as f32 * 0.6).sin() * 5. - (1. - pop) * 300.;
            self.otext(&ch.to_string(), cx + w / 2., yy, size, cols[i % cols.len()]);
            cx += w;
        }
    }
    pub fn button(&mut self, x: f32, y: f32, w: f32, h: f32, label: &str, c: Color) -> bool {
        let hot = (self.m.x - x).abs() < w / 2. && (self.m.y - y).abs() < h / 2. && !self.busy();
        let down = hot && self.held;
        let g = if hot { 3. } else { 0. };
        let dy = if down { 5. } else { 0. };
        let (l, t) = (x - w / 2. - g, y - h / 2. - g);
        let (w2, h2) = (w + g * 2., h + g * 2.);
        obox(l, t + 7., w2, h2, 20., dark(c, 0.35));
        obox(l, t + dy, w2, h2, 20., if hot { mix(c, WHITE, 0.18) } else { c });
        rrect(l + 12., t + dy + 6., w2 - 24., h2 * 0.16, 8., al(WHITE, 0.3));
        let mut sz = (h * 0.5).min(36.);
        let need = self.tw(label, sz);
        if need > w - 24. {
            sz *= (w - 24.) / need;
        }
        self.ctext(label, x, y + dy + 1., sz, INK);
        let hit = !self.busy() && self.tapped(x, y, w, h);
        if hit {
            self.play("click");
        }
        hit
    }
    /// Has a finger (also a second one) or the mouse just pressed this place? Takes the press away.
    pub fn tapped(&mut self, x: f32, y: f32, w: f32, h: f32) -> bool {
        let click = self.click;
        let i = self.taps.iter().position(|(p, main)| (p.x - x).abs() < w / 2. && (p.y - y).abs() < h / 2. && (!main || click));
        if let Some(i) = i {
            if self.taps.remove(i).1 {
                self.click = false;
            }
        }
        i.is_some()
    }
    /// Language + sound buttons, bottom right corner.
    /// True = the player wants the page with the languages.
    pub fn corner(&mut self) -> bool {
        let mut ask = false;
        let l = match &self.tongues {
            Some(t) => t.list[t.lang].name,
            None => if self.vi { "Tiếng Việt" } else { "English" },
        };
        let hit = self.button(self.w - 262., self.h - 44., 150., 48., l, rgb(0xbfe3ff));
        if hit && self.tongues.is_some() {
            ask = true;
        } else if hit {
            self.vi = !self.vi;
            self.set("lang", if self.vi { "vi" } else { "en" });
            #[cfg(any(target_arch = "wasm32", target_os = "ios"))]
            unsafe {
                web::cart_lang(self.vi as i32)
            };
        }
        let on = self.sound_on;
        let lab = if on { self.tr("Sound on", "Có tiếng") } else { self.tr("Sound off", "Tắt tiếng") };
        if self.button(self.w - 98., self.h - 44., 150., 48., lab, if on { rgb(0xc9f2c0) } else { rgb(0xd5ccd8) }) {
            self.toggle_sound();
        }
        ask
    }
    pub fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        self.set("sound", self.sound_on as i32);
        if let Some(m) = &self.music {
            set_sound_volume(m, if self.sound_on { 0.42 } else { 0. });
        }
    }
    /// Level picker. Stars are saved as "s<level>"; a level opens when the one before has a star.
    pub fn level_grid(&mut self, n: usize, cols: usize, y0: f32, c: Color) -> Option<usize> {
        self.level_page(0, n, cols, y0, c)
    }
    /// One page of a long list: levels from..from+n. The first level of a page is always open.
    pub fn level_page(&mut self, from: usize, n: usize, cols: usize, y0: f32, c: Color) -> Option<usize> {
        let mut out = None;
        let (cw, ch) = (124., 116.);
        for i in 0..n {
            let row = i / cols;
            let inrow = cols.min(n - row * cols);
            let x = W / 2. + ((i % cols) as f32 - (inrow as f32 - 1.) / 2.) * (cw + 26.);
            let y = y0 + row as f32 * (ch + 24.);
            let st = self.num(&format!("s{}", from + i));
            let open = i == 0 || self.num(&format!("s{}", from + i - 1)) > 0;
            let pop = ease_back((self.ui_t * 2.5 - i as f32 * 0.05).clamp(0.01, 1.));
            let hot = open && (self.m.x - x).abs() < cw / 2. && (self.m.y - y).abs() < ch / 2. && !self.busy();
            let g = pop * if hot { 1.07 } else { 1. };
            let (w, h) = (cw * g, ch * g);
            let col = if !open { rgb(0x9b93a8) } else if st > 0 { c } else { CREAM };
            obox(x - w / 2., y - h / 2. + 6., w, h, 22., dark(col, 0.35));
            obox(x - w / 2., y - h / 2., w, h, 22., col);
            if open {
                self.ctext(&format!("{}", from + i + 1), x, y - 16., 52. * g, INK);
                for s in 0..3 {
                    star(x + (s as f32 - 1.) * 34., y + 34., 13., 0., (s as i32) < st);
                }
            } else {
                toon(vec2(x, y), 1., 1., 0., |p| {
                    p.limb(&[(-11., -4.), (-11., -16.), (-5., -23.), (5., -23.), (11., -16.), (11., -4.)], 3., rgb(0xcfc7da));
                    p.poly(&[(-20., -6.), (20., -6.), (20., 22.), (-20., 22.)], rgb(0xe8c268));
                    p.d_ell(0., 6., 5., 5., 0., INK);
                });
            }
            if hot && self.click {
                self.click = false;
                self.play("click");
                out = Some(from + i);
            }
        }
        out
    }
    pub fn panel(&self, w: f32, h: f32) {
        let (pw, ph) = (self.w, self.h);
        draw_rectangle(0., 0., pw, ph, Color::new(0.1, 0.06, 0.12, 0.5));
        let g = ease_back((self.ui_t * 3.).clamp(0.05, 1.));
        let (w, h) = (w * g, h * g);
        obox(pw / 2. - w / 2., ph / 2. - h / 2. + 9., w, h, 36., rgb(0xc9a98a));
        obox(pw / 2. - w / 2., ph / 2. - h / 2., w, h, 36., CREAM);
    }
    /// How much lower things in the middle of the page are than on the wide page.
    pub fn oy(&self) -> f32 {
        self.h / 2. - H / 2.
    }
    /// Pause panel: 1 continue, 2 restart, 3 level list
    pub fn pause_panel(&mut self) -> i32 {
        self.panel(460., 430.);
        self.ctext(self.tr("Paused", "Tạm dừng"), self.w / 2., 205. + self.oy(), 54., INK);
        let mut r = 0;
        let l = self.tr("Continue", "Chơi tiếp");
        if self.button(self.w / 2., 300. + self.oy(), 300., 66., l, rgb(0x9be08a)) {
            r = 1
        }
        let l = self.tr("Start again", "Chơi lại màn này");
        if self.button(self.w / 2., 388. + self.oy(), 300., 66., l, rgb(0xffd166)) {
            r = 2
        }
        let l = self.tr("Level list", "Danh sách màn");
        if self.button(self.w / 2., 476. + self.oy(), 300., 66., l, rgb(0x9ad4ff)) {
            r = 3
        }
        r
    }
    /// Win panel: 1 next, 2 again, 3 list
    pub fn win_panel(&mut self, head: &str, stars: i32, lines: &[String], last: bool) -> i32 {
        self.panel(620., 470.);
        let mut sz = 50.;
        if self.tw(head, sz) > 560. {
            sz *= 560. / self.tw(head, sz);
        }
        self.ctext(head, self.w / 2., 182. + self.oy(), sz, INK);
        for i in 0..3 {
            let on = i < stars;
            let q = (self.ui_t * 2.4 - 0.5 - i as f32 * 0.45).clamp(0., 1.);
            let x = self.w / 2. + (i as f32 - 1.) * 120.;
            let y = 285. + self.oy() - if i == 1 { 16. } else { 0. };
            star(x, y, 46., 0., false);
            if on && q > 0. {
                star(x, y, 46. * ease_back(q), (1. - q) * 2., true);
            }
        }
        for (i, l) in lines.iter().enumerate() {
            self.ctext(l, self.w / 2., 372. + self.oy() + i as f32 * 34., 27., rgb(0x6b5563));
        }
        let mut r = 0;
        let l = self.tr("List", "Danh sách");
        if self.button(self.w / 2. - 190., 512. + self.oy(), 160., 64., l, rgb(0x9ad4ff)) {
            r = 3
        }
        let l = self.tr("Again", "Chơi lại");
        if self.button(self.w / 2., 512. + self.oy(), 160., 64., l, rgb(0xffd166)) {
            r = 2
        }
        let l = if last { self.tr("The end!", "Kết thúc!") } else { self.tr("Next", "Tiếp") };
        if self.button(self.w / 2. + 190., 512. + self.oy(), 160., 64., l, rgb(0x9be08a)) || is_key_pressed(KeyCode::Enter) {
            r = 1
        }
        r
    }
    /// Zoomed view for the game world: `z` times bigger, with (cx, cy) in the middle of the screen.
    pub fn zoom(&self, z: f32, cx: f32, cy: f32) {
        self.cs.set(self.s * z);
        set_camera(&Camera2D { target: vec2(cx, cy) + self.off, zoom: vec2(2. * self.s * z / screen_width(), 2. * self.s * z / screen_height()), ..Default::default() });
    }
    /// Back to the normal view for buttons and text.
    pub fn ui(&self) {
        self.iv.set(false);
        self.vis.set(Rect::new(0., 0., self.w, self.h));
        self.zoom(1., self.w / 2., self.h / 2.);
    }
    /// Upright only: from now on the pictures of the game world go into a window (y and height on the page),
    /// `z` times as big, with `c` in the middle but never looking out of `world`. Wide: nothing changes.
    pub fn view(&mut self, y: f32, h: f32, z: f32, c: Vec2, world: Rect) {
        if !self.up {
            return;
        }
        let (vw, vh) = (self.w / z, h / z);
        let mid = |c: f32, a: f32, l: f32, v: f32| if v >= l { a + l / 2. } else { c.clamp(a + v / 2., a + l - v / 2.) };
        let c = vec2(mid(c.x, world.x, world.w, vw), mid(c.y, world.y, world.h, vh));
        self.v = Some(View { y, h, z, c });
        self.iv.set(true);
        self.vis.set(Rect::new(c.x - vw / 2., c.y - vh / 2., vw, vh));
        self.cs.set(self.s * z);
        let d = screen_dpi_scale();
        let (sw, sh) = (screen_width(), screen_height());
        let (pw, ph) = (self.w * self.s, h * self.s);
        let bottom = sh / 2. + (self.h / 2. - y - h) * self.s;
        let vp = (((sw - pw) / 2. * d) as i32, (bottom * d) as i32, (pw * d) as i32, (ph * d) as i32);
        set_camera(&Camera2D { target: c + self.off, zoom: vec2(2. * self.s * z / pw, 2. * self.s * z / ph), viewport: Some(vp), ..Default::default() });
    }
    /// Upright only: top and bottom of the window on the page.
    pub fn window(&self) -> Option<(f32, f32)> {
        self.v.map(|v| (v.y, v.y + v.h))
    }
    /// Back to the page, with a line above and below the window.
    pub fn frame(&self) {
        self.ui();
        if let Some(v) = self.v {
            draw_rectangle(0., v.y - 5., self.w, 5., INK);
            draw_rectangle(0., v.y + v.h, self.w, 5., INK);
        }
    }
    /// The camera glides after `t`.
    pub fn follow(&mut self, t: Vec2) -> Vec2 {
        let c = match self.cam {
            Some(c) if c.distance(t) < 900. => c + (t - c) * (1. - (-6. * self.dt).exp()),
            _ => t,
        };
        self.cam = Some(c);
        c
    }
    /// The world the player can see now.
    pub fn seen(&self) -> Rect {
        self.vis.get()
    }
    /// Upright only, after `ui()`: a sign at the edge of the window for something outside it. Returns where the sign is.
    pub fn edge(&self, p: Vec2, c: Color) -> Option<Vec2> {
        let v = self.v?;
        let q = v.page(p);
        let (a, b) = (vec2(42., v.y + 44.), vec2(self.w - 42., v.y + v.h - 42.));
        if q.x > -8. && q.x < self.w + 8. && q.y > v.y && q.y < v.y + v.h {
            return None;
        }
        let e = q.clamp(a, b);
        let d = (q - e).normalize_or_zero();
        let n = vec2(-d.y, d.x);
        let r = 21.;
        stroke(&[e + d * (r + 11.), e + n * r * 0.8, e - n * r * 0.8, e + d * (r + 11.)], 3., INK);
        ell(e.x, e.y, r + 3., r + 3., 0., INK);
        fill(&[e + d * (r + 11.), e + n * r * 0.8, e - n * r * 0.8], c);
        ell(e.x, e.y, r, r, 0., c);
        Some(e)
    }
    /// Upright only: the thumb pad, in the middle of the space from y to the bottom of the page.
    pub fn pad(&mut self, y: f32, bottom: f32) {
        if !self.up {
            return;
        }
        let r = ((bottom - y) * 0.42).min(150.);
        let c = vec2(self.w / 2., (y + bottom) / 2.);
        self.padc = Some((c, r));
        ell(c.x, c.y, r + 4., r + 4., 0., al(CREAM, 0.35));
        ell(c.x, c.y, r, r, 0., al(INK, 0.55));
        for i in 0..4 {
            let a = i as f32 * 1.5708;
            let (d, n) = (vec2(a.cos(), a.sin()), vec2(-a.sin(), a.cos()));
            let on = self.stick.dot(d) > 0.4;
            fill(&[c + d * r * 0.9, c + d * r * 0.68 + n * r * 0.16, c + d * r * 0.68 - n * r * 0.16], if on { rgb(0xffd23f) } else { al(CREAM, 0.7) });
        }
        let k = c + self.stick * r * 0.55;
        ell(k.x, k.y + 5., r * 0.4 + 4., r * 0.4 + 4., 0., INK);
        ell(k.x, k.y, r * 0.4 + 4., r * 0.4 + 4., 0., INK);
        ell(k.x, k.y, r * 0.4, r * 0.4, 0., CREAM);
        ell(k.x - r * 0.1, k.y - r * 0.13, r * 0.16, r * 0.09, -0.4, WHITE);
    }
    /// Splits a text into lines that fit `maxw`.
    pub fn wrap(&self, s: &str, size: f32, maxw: f32) -> Vec<String> {
        let mut out = vec![String::new()];
        for w in s.split(' ') {
            let cur = out.last_mut().unwrap();
            let t = if cur.is_empty() { w.to_string() } else { format!("{cur} {w}") };
            if self.tw(&t, size) > maxw && !cur.is_empty() {
                out.push(w.to_string());
            } else {
                *cur = t;
            }
        }
        out
    }
    /// Story card between chapters. True when the player wants to go on.
    pub fn story(&mut self, title: &str, lines: &[&str]) -> bool {
        self.panel(940., 500.);
        self.ctext(title, W / 2., 158., 42., INK);
        let mut y = 222.;
        for l in lines {
            let talk = l.contains(": ");
            for (i, w) in self.wrap(l, 25., 800.).iter().enumerate() {
                self.text(w, 240. + if i > 0 && talk { 26. } else { 0. }, y, 25., if talk { INK } else { rgb(0x7a5c66) });
                y += 31.;
            }
            y += 9.;
        }
        let l = self.tr("Let's go", "Đi thôi");
        self.button(W / 2., 560., 240., 60., l, rgb(0x9be08a)) || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)
    }
    /// A button that is true for as long as it is held down.
    pub fn hold(&mut self, x: f32, y: f32, w: f32, h: f32, label: &str, c: Color) -> bool {
        let hot = (self.m.x - x).abs() < w / 2. && (self.m.y - y).abs() < h / 2. && !self.busy();
        let down = hot && self.held;
        obox(x - w / 2., y - h / 2. + 6., w, h, 18., dark(c, 0.35));
        obox(x - w / 2., y - h / 2. + if down { 5. } else { 0. }, w, h, 18., if hot { mix(c, WHITE, 0.2) } else { c });
        self.ctext(label, x, y + if down { 6. } else { 1. }, h * 0.5, INK);
        if hot {
            self.click = false;
        }
        down
    }
    /// A line of help on a dark strip, y = its middle. A long text becomes two or three lines, growing down (or up from y).
    pub fn strip(&self, s: &str, x: f32, y: f32, size: f32, max: f32, up: bool) {
        if s.is_empty() {
            return;
        }
        let max = if self.up { self.w - 70. } else { max };
        let mut v = wrap(self, s, size, max);
        if v.len() > 1 {
            // lines of about the same length
            let one = self.tw(s, size) / v.len() as f32;
            for g in 1..8 {
                let q = wrap(self, s, size, (one * (1. + g as f32 * 0.05)).min(max));
                if q.len() == v.len() {
                    v = q;
                    break;
                }
            }
        }
        let lh = size * 1.2;
        let w = v.iter().map(|l| self.tw(l.trim_end(), size)).fold(0., f32::max) + 42.;
        let h = size + 15. + lh * (v.len() - 1) as f32;
        let top = if up { y + (size + 15.) / 2. - h } else { y - (size + 15.) / 2. };
        rrect(x - w / 2., top, w, h, 17., al(INK, 0.82));
        for (i, l) in v.iter().enumerate() {
            self.ctext(l.trim_end(), x, top + (size + 15.) / 2. + lh * i as f32, size, CREAM);
        }
    }
    /// Small text strip at the bottom of the screen.
    pub fn tip(&self, s: &str) {
        if !s.is_empty() {
            let w = self.tw(s, 25.) + 44.;
            rrect(self.w / 2. - w / 2., self.h - 47., w, 40., 18., al(INK, 0.82));
            self.ctext(s, self.w / 2., self.h - 27., 25., CREAM);
        }
    }
    pub fn pause_button(&mut self) -> bool {
        let r = self.button(self.w - 44., 40., 54., 50., "", CREAM);
        rrect(self.w - 55., 28., 8., 24., 3., INK);
        rrect(self.w - 41., 28., 8., 24., 3., INK);
        r || is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P)
    }
    /// Speech bubble with its tail pointing down at (x, y).
    pub fn bubble(&self, s: &str, x: f32, y: f32, size: f32, c: Color) {
        let w = self.tw(s, size) + 32.;
        let h = size * 1.35;
        let r = self.vis.get();
        let by = (y - h - 16.).max(r.y + 8.);
        let (l, e) = if self.up { (10., 10.) } else { (if by < 100. { 178. } else { 12. }, if by < 80. { 84. } else { 12. }) };
        let bx = (x - w / 2.).min(r.right() - w - e).max(r.x + l);
        let tail = [vec2(x - 10., by + h - 2.), vec2(x + 10., by + h - 2.), vec2(x, y)];
        stroke(&[tail[0], tail[2], tail[1]], OW, INK);
        obox(bx, by, w, h, h / 2.2, c);
        fill(&tail, c);
        self.ctext(s, bx + w / 2., by + h / 2. + 1., size, INK);
    }
}
pub fn heart(x: f32, y: f32, r: f32, c: Color) {
    let pts: Vec<Vec2> = (0..24)
        .map(|i| {
            let a = i as f32 / 24. * 6.2832;
            let s = a.sin();
            vec2(x + r * 1.05 * s * s * s, y - r * (0.85 * a.cos() - 0.33 * (2. * a).cos() - 0.13 * (3. * a).cos()))
        })
        .collect();
    let mut q = pts.clone();
    q.push(pts[0]);
    stroke(&q, 2.2, INK);
    fill(&pts, c);
}
/// Breaks a text into lines not wider than w.
pub fn wrap(k: &K, t: &str, size: f32, w: f32) -> Vec<String> {
    let mut v: Vec<String> = vec![String::new()];
    // Chinese and Japanese break anywhere, but not inside a Latin name
    let mut parts: Vec<String> = vec![];
    if t.chars().any(|c| ('\u{3040}'..'\u{a000}').contains(&c)) {
        for c in t.chars() {
            match parts.last_mut() {
                Some(l) if c.is_ascii_alphanumeric() && l.ends_with(|q: char| q.is_ascii_alphanumeric()) => l.push(c),
                _ => parts.push(c.to_string()),
            }
        }
    } else {
        parts.extend(t.split_inclusive(' ').map(|q| q.to_string()));
    }
    for q in parts {
        let l = v.last_mut().unwrap();
        // no full stop at the start of a line
        if !l.is_empty() && k.tw(&format!("{l}{}", q.trim_end()), size) > w && !"。，！？、」”：）…ーっゃゅょ".contains(q.as_str()) {
            v.push(q);
        } else {
            l.push_str(&q);
        }
    }
    v
}
/// Confetti for wins.
pub fn confetti(k: &mut K) {
    if k.up {
        k.parts.clear();
        k.page_parts = true;
    }
    for i in 0..70 {
        let l = rand::gen_range(1.4, 2.6);
        let c = [rgb(0xff6b6b), rgb(0xffd23f), rgb(0x6bcb77), rgb(0x4d96ff), rgb(0xff9ff3)][i % 5];
        k.parts.push(Part { p: vec2(rand::gen_range(0., k.w), rand::gen_range(-160., -10.)), v: vec2(rand::gen_range(-60., 60.), rand::gen_range(120., 320.)), life: l, max: l, r: rand::gen_range(6., 11.), c, g: 60., kind: 2 });
    }
}
