//! Seven games in which all five dogs play together (screens and pictures; the rules are in src/bg).
use super::*;
use beagle::bg::{adv, bath, choir, dinner, drive, pull, storm, trip};

/// Names of the howls in the sound list, one for every half-tone that a song needs.
pub fn howls() -> Vec<(&'static str, i32)> {
    let mut v: Vec<i32> = (0..LEVELS).flat_map(|n| choir::Sim::new(n).pitch).collect();
    v.sort();
    v.dedup();
    v.into_iter().map(|p| (howl_name(p), p)).collect()
}
fn howl_name(p: i32) -> &'static str {
    const N: &str = "h40h41h42h43h44h45h46h47h48h49h50h51h52h53h54h55h56h57h58h59h60h61h62h63h64h65h66h67h68h69h70h71h72h73h74h75h76h77h78h79h80h81h82h83h84h85h86h87h88h89";
    let i = (p.clamp(40, 89) - 40) as usize * 3;
    &N[i..i + 3]
}
const KEYS5: [KeyCode; 5] = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5];

fn look(t: f32) -> Look {
    Look::new(t)
}
/// The whole family in a row.
pub fn pack(at: Vec2, sc: f32, t: f32) {
    for (i, id) in [JOY, JENNY, SNOOPY, WINNIE, PUPPY].iter().enumerate() {
        let mut l = look(t + i as f32 * 0.3);
        l.happy = i != 2;
        l.fan = if *id == JENNY { 0.7 } else { 0. };
        let x = [-168., -86., 4., 98., 172.][i];
        dog(at + vec2(x * sc, 0.), sc, if x > 50. { -1. } else { 1. }, *id, &l);
    }
}
pub fn page(k: &mut K) -> Option<i32> {
    let t = k.t;
    wallpaper(k, 640., |_| garden(1, 230., t));
    let up = k.up;
    let row = ((k.h - 190.) / 4.).min(290.);
    k.otext(k.tr("All five together", "Cả năm cùng chơi"), k.w / 2., 56., 58., rgb(0xffd23f));
    let mut out = None;
    for i in 0..7 {
        let g = i + ALONE;
        let (x, y) = if up {
            (k.w / 2. + if i == 6 { 0. } else { ((i % 2) as f32 - 0.5) * 344. }, 104. + row * ((i / 2) as f32 + 0.5))
        } else if i < 4 { (178. + i as f32 * 308., 220.) } else { (332. + (i - 4) as f32 * 308., 478.) };
        let hot = (k.m.x - x).abs() < 142. && (k.m.y - y).abs() < 118. && !k.busy();
        let gr = if hot { 4. } else { 0. };
        let c = rgb(COLS[g]);
        obox(x - 142. - gr, y - 112., 284. + gr * 2., 232., 26., dark(c, 0.35));
        obox(x - 142. - gr, y - 119. - gr, 284. + gr * 2., 230. + gr, 26., if hot { mix(c, WHITE, 0.2) } else { c });
        ell(x, y + 22., 116., 15., 0., mix(c, WHITE, 0.45));
        let mut l = look(k.t);
        l.happy = hot;
        let b = vec2(x, y + 24.);
        match g {
            5 => {
                toon(b + vec2(76., 0.), 1., 1., 0., |p| {
                    p.poly(&[(-26., -46.), (26., -46.), (26., 0.), (-26., 0.)], rgb(0xf7dfa8));
                    p.poly(&[(-36., -44.), (0., -76.), (36., -44.)], rgb(0xc9594a));
                    p.d_poly(&[(-9., -26.), (9., -26.), (9., 0.), (-9., 0.)], rgb(0x8a5a3c));
                });
                for (j, id) in [SNOOPY, JOY, PUPPY].iter().enumerate() {
                    l.moving = true;
                    l.walk = k.t * 120. + j as f32 * 9.;
                    dog(b + vec2(-10. - j as f32 * 52., 0.), 1., 1., *id, &l);
                }
            }
            6 => {
                tub(b + vec2(0., 2.), 1., k.t);
                dog(b + vec2(-26., -22.), 1.05, 1., WINNIE, &l);
                dog(b + vec2(44., -20.), 1.05, -1., PUPPY, &l);
                foam(b + vec2(0., -26.), 1., k.t);
            }
            7 => car(b + vec2(0., -2.), 0.72, k.t, &[SNOOPY, JENNY, PUPPY]),
            8 => {
                l.moving = true;
                l.walk = k.t * 60.;
                draw_line(x - 60., y, x + 90., y + 2., 5., INK);
                draw_line(x - 60., y, x + 90., y + 2., 2.5, rgb(0xe8c98f));
                load(b + vec2(-84., 0.), 0, 0.72, k.t);
                dog(b + vec2(6., 0.), 1., 1., SNOOPY, &l);
                dog(b + vec2(78., 0.), 1., 1., JENNY, &l);
            }
            9 => {
                for (j, id) in [WINNIE, JOY, PUPPY].iter().enumerate() {
                    let q = b + vec2(-78. + j as f32 * 78., 0.);
                    dog(q, 1., 1., *id, &l);
                    food(q + vec2(20., -84. + (k.t * 2. + j as f32).sin() * 7.), [0, 2, 3][j], 0.9);
                }
            }
            10 => {
                obox(x - 118., y - 78., 236., 104., 16., rgb(0x232a52));
                glow(x, y - 10., 96., 74., al(rgb(0xffe39a), 0.75));
                dog(b + vec2(-24., -8.), 1.1, 1., JOY, &l);
                dog(b + vec2(36., -8.), 1.1, -1., PUPPY, &l);
            }
            _ => {
                for (j, id) in choir::SING.iter().enumerate() {
                    let q = b + vec2(-100. + j as f32 * 50., 0.);
                    dog_tilt(q, 0.78, 1., *id, &l, -0.22, true);
                    note(q + vec2(18., -70. + (k.t * 2.4 + j as f32).sin() * 8.), 0.8);
                }
            }
        }
        k.ctext(k.tr(GAME[g].0, GAME[g].1), x, y + 60., (28f32).min(28. * 262. / k.tw(k.tr(GAME[g].0, GAME[g].1), 28.)), INK);
        star(x - 34., y + 90., 9., 0., true);
        k.text(&format!("{} / 90", total(k, g)), x - 18., y + 91., 20., INK);
        if hot && k.click {
            k.click = false;
            k.play("bark");
            out = Some(10 + g as i32);
        }
    }
    let l = k.tr("Home", "Về nhà");
    if k.button(98., k.h - 44., 150., 48., l, CREAM) || is_key_pressed(KeyCode::Escape) {
        out = Some(0);
    }
    if k.corner() {
        out = Some(3);
    }
    out
}
pub fn start(g: usize, n: usize) -> Box<dyn Play> {
    match g {
        5 => Box::new(Adv::new(n)),
        6 => {
            let s = bath::Sim::new(n);
            Box::new(Bath { old: s.clone(), s, acc: 0., bot: Vec2::ZERO, tick: 0, end: 0., say: (0., String::new()) })
        }
        7 => Box::new(Trip::new(n)),
        8 => Box::new(Pull { s: pull::Sim::new(n), acc: 0., tick: 0, walk: 0., end: 0. }),
        9 => {
            let s = dinner::Sim::new(n);
            Box::new(Dinner { old: s.clone(), s, acc: 0., mood: [0.; 6], bad: [0.; 6] })
        }
        10 => Box::new(Storm::new(n)),
        _ => Box::new(Choir { s: choir::Sim::new(n), pose: [0.; 5], miss: [0.; 5], beat: -1 }),
    }
}
/// Height of a dog's card on upright phones.
const TALL: f32 = 152.;
/// Text under the name of a dog on its card.
fn small(k: &K, t: &str, x: f32, y: f32, size: f32, w: f32) {
    if k.up {
        k.ctext(t, x + 30., y, k.fit(t, 20., 118.), rgb(0x6b5563));
    } else {
        k.text(t, x - 8., y, size.min(size * w / k.tw(t, size)), rgb(0x6b5563));
    }
}
/// The five portraits at the bottom; returns the pressed one.
fn portraits(k: &mut K, y: f32, on: impl Fn(usize) -> bool, sub: impl Fn(&K, usize, f32, f32)) -> Option<usize> {
    let mut out = None;
    if k.up {
        // five tall cards side by side
        for i in 0..5 {
            let x = k.w / 2. + (i as f32 - 2.) * 141.;
            let hot = (k.m.x - x).abs() < 68. && (k.m.y - y).abs() < TALL / 2. && !k.busy();
            let c = if on(i) { rgb(0xffd23f) } else { CREAM };
            let up = if on(i) { 5. } else { 0. };
            obox(x - 66., y - TALL / 2. + 6., 132., TALL - 6., 20., dark(c, 0.35));
            obox(x - 66., y - TALL / 2. - up, 132., TALL - 6., 20., if hot && k.held { mix(c, WHITE, 0.3) } else { c });
            let mut l = look(k.t);
            l.happy = on(i);
            l.fan = if i == JENNY && on(i) { 0.7 } else { 0. };
            dog(vec2(x - 6., y - 2. - up), [1.02, 1.2, 1.14, 1.2, 1.4][i], 1., i, &l);
            k.ctext(NAMES[i], x, y + 16. - up, 25., INK);
            sub(k, i, x - 30., y + 33. - up);
            if k.tapped(x, y, 138., TALL + 10.) || is_key_pressed(KEYS5[i]) {
                out = Some(i);
            }
        }
        return out;
    }
    for i in 0..5 {
        let x = W / 2. + (i as f32 - 2.) * 168.;
        let hot = (k.m.x - x).abs() < 78. && (k.m.y - y).abs() < 36. && !k.busy();
        let c = if on(i) { rgb(0xffd23f) } else { CREAM };
        obox(x - 78., y - 34., 156., 70., 18., dark(c, 0.35));
        obox(x - 78., y - 38. - if on(i) { 4. } else { 0. }, 156., 70., 18., if hot { mix(c, WHITE, 0.3) } else { c });
        let mut l = look(k.t);
        l.happy = on(i);
        l.fan = if i == JENNY && on(i) { 0.7 } else { 0. };
        let sc = [0.62, 0.78, 0.72, 0.78, 0.95][i];
        dog(vec2(x - 48., y + 20.), sc, 1., i, &l);
        k.text(NAMES[i], x - 8., y - 16., 20., INK);
        k.text(&(i + 1).to_string(), x + 63., y - 16., 15., rgb(0xa08f9a));
        sub(k, i, x, y);
        if (hot && k.click) || is_key_pressed(KEYS5[i]) {
            k.click = false;
            out = Some(i);
        }
    }
    out
}

// ------------------------------------------------------------- things
fn tub(at: Vec2, sc: f32, _t: f32) {
    ell(at.x, at.y + 4., 96. * sc, 10. * sc, 0., al(INK, 0.2));
    toon(at, sc, 1., 0., |p| {
        p.limb(&[(-66., -4.), (-70., 4.)], 4., rgb(0xd9a441));
        p.limb(&[(66., -4.), (70., 4.)], 4., rgb(0xd9a441));
        p.poly(&[(-92., -44.), (92., -44.), (74., 0.), (-74., 0.)], rgb(0xfbfdff));
        p.limb(&[(-94., -44.), (94., -44.)], 5., rgb(0xe3eef5));
    });
}
fn foam(at: Vec2, sc: f32, t: f32) {
    for i in 0..13 {
        let x = (i as f32 - 6.) * 13. * sc;
        let r = (9. + h01(i) * 7.) * sc;
        let y = (t * 1.6 + i as f32).sin() * 1.6 - h01(i + 5) * 6. * sc;
        ell(at.x + x, at.y + y, r + 2., r + 2., 0., al(INK, 0.35));
        ell(at.x + x, at.y + y, r, r, 0., rgb(0xf3fbff));
        ell(at.x + x - r * 0.3, at.y + y - r * 0.3, r * 0.25, r * 0.2, 0., WHITE);
    }
}
fn note(at: Vec2, sc: f32) {
    toon(at, sc, 1., 0., |p| {
        p.limb(&[(8., 0.), (8., -30.), (20., -24.)], 2.2, rgb(0x4a3543));
        p.ell(1., 0., 8.5, 6.5, -0.3, rgb(0x4a3543));
    });
}
fn food(at: Vec2, kind: u8, sc: f32) {
    if kind == 0 {
        sausage(at, -0.3, 1.25 * sc);
        return;
    }
    toon(at, 1.15 * sc, 1., 0., |p| match kind {
        1 => {
            p.poly(&[(-6., -9.), (9., -4.), (-2., 20.)], rgb(0xff8a3c));
            p.limb(&[(0., -8.), (-4., -19.)], 2.2, rgb(0x5dbb6c));
            p.limb(&[(2., -8.), (6., -19.)], 2.2, rgb(0x5dbb6c));
        }
        2 => {
            p.ell(0., 0., 17., 11., 0., WHITE);
            p.d_ell(1., -1., 7., 6., 0., rgb(0xffc93c));
        }
        3 => {
            p.poly(&[(-11., 0.), (-22., -8.), (-22., 8.)], rgb(0x6cb4dc));
            p.ell(0., 0., 15., 8.5, 0., rgb(0x8fd0f0));
            p.eye(8., -2., 2., false);
        }
        4 => {
            p.poly(&[(-15., 1.), (15., 1.), (9., 14.), (-9., 14.)], rgb(0x4d9bff));
            p.ell(0., -1., 14., 9., 0., WHITE);
            p.d_ell(-4., -3., 2., 1.2, 0.4, rgb(0xd8dfe8));
            p.d_ell(5., -4., 2., 1.2, -0.4, rgb(0xd8dfe8));
        }
        5 => {
            p.poly(&[(-14., -11.), (14., -11.), (14., 11.), (-14., 11.)], rgb(0x7a4a32));
            p.d_line(&[(0., -10.), (0., 10.)], 1.2, rgb(0x54301f));
            p.d_line(&[(-13., 0.), (13., 0.)], 1.2, rgb(0x54301f));
        }
        6 => {
            p.ell(0., 2., 13., 12., 0., rgb(0xd9a0d8));
            p.limb(&[(0., -9.), (1., -18.)], 2.4, rgb(0xd9a0d8));
            p.d_line(&[(-6., -4.), (-7., 6.)], 1.1, rgb(0xb070b0));
            p.d_line(&[(6., -4.), (7., 6.)], 1.1, rgb(0xb070b0));
        }
        7 => {
            p.limb(&[(-8., -8.), (0., 2.), (10., 8.)], 5., rgb(0xe03a3a));
            p.limb(&[(-9., -9.), (-13., -16.)], 2., rgb(0x5dbb6c));
        }
        _ => {
            for (x, y) in [(-7., -6.), (3., -7.), (-3., 1.), (7., 0.), (2., 8.)] {
                p.ell(x, y, 6.4, 6.4, 0., rgb(0x7d5bb0));
            }
            p.limb(&[(0., -12.), (3., -20.)], 1.8, rgb(0x5a7a3c));
        }
    });
    if kind >= 5 {
        // bad for dogs: crossed out, not only by colour
        let r = 25. * sc;
        for (o, c) in [(6., INK), (3.4, rgb(0xff5d5d))] {
            draw_line(at.x - r * 0.75, at.y - r * 0.75, at.x + r * 0.75, at.y + r * 0.75, o, c);
            draw_line(at.x + r * 0.75, at.y - r * 0.75, at.x - r * 0.75, at.y + r * 0.75, o, c);
        }
    }
}
/// The family car from the side.
fn car(at: Vec2, sc: f32, t: f32, dogs: &[usize]) {
    let b = (t * 9.).sin() * 1.2 * sc;
    ell(at.x, at.y + 3., 150. * sc, 12. * sc, 0., al(INK, 0.22));
    toon(at + vec2(0., b), sc, 1., 0., |p| {
        p.poly(&[(-116., -66.), (-96., -122.), (56., -122.), (84., -66.)], rgb(0xbfe6f7));
        p.poly(&[(-138., -66.), (120., -66.), (142., -48.), (142., -18.), (-138., -18.)], rgb(0xe8574a));
    });
    for (i, id) in dogs.iter().enumerate() {
        let mut l = look(t + i as f32);
        l.happy = true;
        l.fan = 0.;
        let step = 168. / dogs.len().max(3) as f32;
        dog_tilt(at + vec2(-108. + (i as f32 + 0.5) * step, -52. + b / sc) * sc, if dogs.len() > 3 { 0.86 } else { 0.9 } * sc, 1., *id, &l, 0., false);
    }
    toon(at + vec2(0., b), sc, 1., 0., |p| {
        p.poly(&[(-138., -62.), (120., -62.), (142., -46.), (142., -18.), (-138., -18.)], rgb(0xe8574a));
        p.d_line(&[(-130., -40.), (134., -40.)], 2.4, rgb(0xffb0a0));
        p.d_line(&[(-12., -60.), (-12., -22.)], 1.6, dark(rgb(0xe8574a), 0.3));
        p.d_ell(136., -38., 5., 7., 0., rgb(0xfff1a8));
        p.limb(&[(-106., -122.), (62., -122.)], 4., rgb(0xc9463c));
        p.limb(&[(-20., -122.), (-20., -66.)], 2.6, rgb(0xc9463c));
        // peach blossom for Tet on the roof
        p.limb(&[(-60., -126.), (-20., -136.), (20., -146.)], 2.4, rgb(0x8a5a3c));
        for (x, y) in [(-44., -134.), (-22., -142.), (0., -140.), (16., -152.), (28., -144.)] {
            p.ell(x, y, 6., 6., 0., rgb(0xff9fbf));
            p.d_ell(x, y, 2.2, 2.2, 0., rgb(0xffe07a));
        }
    });
    for x in [-86., 84.] {
        toon(at + vec2(x * sc, -14. * sc), sc, 1., t * 9., |p| {
            p.ell(0., 0., 22., 22., 0., rgb(0x4a4452));
            p.d_ell(0., 0., 11., 11., 0., rgb(0xd5dbe2));
            p.d_line(&[(-9., 0.), (9., 0.)], 1.6, rgb(0x8f99a8));
            p.d_line(&[(0., -9.), (0., 9.)], 1.6, rgb(0x8f99a8));
        });
    }
}
/// What they pull: 0 boat, 1 cart, 2 buffalo calf in the mud, 3 car, 4 big pumpkin.
fn load(at: Vec2, kind: usize, sc: f32, t: f32) {
    ell(at.x, at.y + 3., 74. * sc, 10. * sc, 0., al(INK, 0.22));
    if kind == 3 {
        car(at, sc * 0.72, 0., &[]);
        return;
    }
    toon(at, sc * 1.1, 1., 0., |p| match kind {
        0 => {
            p.poly(&[(-66., -34.), (72., -38.), (50., 0.), (-46., 0.)], rgb(0x4aa0c9));
            p.limb(&[(-68., -35.), (74., -39.)], 4., rgb(0xf2d59a));
            p.d_ell(48., -22., 6., 6., 0., WHITE);
            p.d_ell(49., -22., 3., 3., 0., INK);
            p.limb(&[(-6., -38.), (-6., -80.)], 3., rgb(0x9b6b45));
            p.poly(&[(-2., -80.), (30., -64.), (-2., -50.)], rgb(0xff6b57));
        }
        1 => {
            p.poly(&[(-60., -56.), (56., -56.), (48., -22.), (-52., -22.)], rgb(0xc98d52));
            for (x, y, c) in [(-36., -62., 0x9bd65a), (-12., -66., 0xff8a5c), (12., -64., 0xffd23f), (36., -62., 0xb97adb)] {
                p.ell(x, y, 15., 13., 0., rgb(c));
            }
            for x in [-30., 30.] {
                p.ell(x, -14., 16., 16., 0., rgb(0x9b6b45));
                p.d_ell(x, -14., 8., 8., 0., rgb(0xe3c08b));
            }
        }
        2 => {
            let e = (t * 0.6).fract() < 0.08;
            p.ell(-6., -34., 48., 28., 0., rgb(0x8b8494));
            p.ell(44., -52., 22., 19., 0.1, rgb(0x9a93a3));
            p.limb(&[(34., -68.), (22., -78.), (30., -86.)], 4., rgb(0xe8ddc9));
            p.limb(&[(54., -68.), (68., -76.), (62., -86.)], 4., rgb(0xe8ddc9));
            p.ell(60., -44., 12., 9., 0., rgb(0xc9b8b8));
            p.eye(48., -56., 3.6, e);
            p.ell(-4., -4., 74., 13., 0., rgb(0x8a6242));
            p.d_ell(-20., -7., 20., 4., 0., rgb(0xa67a55));
        }
        _ => {
            p.ell(-26., -36., 34., 36., 0., rgb(0xf2893c));
            p.ell(26., -36., 34., 36., 0., rgb(0xf2893c));
            p.ell(0., -36., 28., 39., 0., rgb(0xff9f4d));
            p.limb(&[(0., -74.), (6., -88.)], 5., rgb(0x5a8f4a));
        }
    });
}
fn towel(at: Vec2, sc: f32, fx: f32) {
    toon(at, sc, fx, 0., |p| {
        p.poly(&[(6., -78.), (48., -74.), (46., -30.), (8., -32.)], WHITE);
        p.d_line(&[(9., -40.), (45., -38.)], 2.6, rgb(0x6cb4dc));
        p.d_line(&[(9., -48.), (45., -46.)], 2.6, rgb(0x6cb4dc));
    });
}

// ------------------------------------------------------------- 1 adventure
struct Adv {
    s: adv::Sim,
    bot: adv::Bot,
    acc: f32,
    px: [Vec2; 5],
    fx: [f32; 5],
    walk: [f32; 5],
    mv: [f32; 5],
    boxes: Vec<Vec2>,
    path: Vec<adv::P>,
    say: (f32, usize, String),
    pos0: bool,
    lostp: Vec2,
}
const SKILL: [Two; 5] = [("pushes boxes", "đẩy thùng"), ("calms friends", "dỗ dành bạn"), ("digs up keys", "đào chìa khoá"), ("flies over water", "bay qua nước"), ("fits in holes", "chui lỗ nhỏ")];
impl Adv {
    fn new(n: usize) -> Adv {
        let s = adv::Sim::new(n);
        let boxes = vec![];
        Adv { bot: Default::default(), acc: 0., px: [Vec2::ZERO; 5], fx: [1.; 5], walk: [0.; 5], mv: [0.; 5], boxes, path: vec![], say: (0., 0, String::new()), pos0: true, lostp: Vec2::ZERO, s }
    }
    fn c(&self) -> f32 {
        (1236. / self.s.w as f32).min(544. / self.s.h as f32)
    }
    fn at(&self, p: adv::P) -> Vec2 {
        let c = self.c();
        vec2(W / 2. + (p.0 as f32 - (self.s.w - 1) as f32 / 2.) * c, 356. + (p.1 as f32 - (self.s.h - 1) as f32 / 2.) * c)
    }
}
/// Zoom of the small map of the whole place on upright phones.
const MAP: f32 = 720. / 1280.;
impl Adv {
    /// Height of the board with its edge, and the top left corner of the map in the world.
    fn map(&self, _k: &K) -> (f32, Vec2) {
        let h = self.s.h as f32 * self.c() + 28.;
        (h, vec2(0., 356. - h / 2.))
    }
}
impl Play for Adv {
    fn done(&self) -> Option<i32> {
        self.s.over.then(|| self.stars3().iter().filter(|q| **q).count() as i32)
    }
    fn stars3(&self) -> [bool; 3] {
        self.s.stars3()
    }
    fn update(&mut self, k: &mut K) {
        self.say.0 -= k.dt;
        if is_key_pressed(KeyCode::Tab) {
            self.s.pick((self.s.act + 1) % 5);
            self.path.clear();
            k.play("click");
        }
        let d = keys();
        let mut dir = if d.x.abs() > 0.1 { (d.x.signum() as i32, 0) } else if d.y.abs() > 0.1 { (0, d.y.signum() as i32) } else { (0, 0) };
        if dir != (0, 0) {
            self.path.clear();
        } else if k.click && if k.up { k.inw || (k.m.y > HEAD && k.window().is_some_and(|w| k.m.y < w.0)) } else { k.m.y < 634. && (k.m.y > 74. || (k.m.x > 180. && k.m.x < W - 90.)) } {
            let c = self.c();
            // upright: also a tap on the small map above the window
            let m = if k.up && !k.inw { self.map(k).1 + vec2(k.m.x, k.m.y - HEAD) / MAP } else { k.wm };
            let o = self.at((0, 0)) - vec2(c, c) / 2.;
            let q = ((m - o) / c).floor();
            let mut q = (q.x as i32, q.y as i32);
            // animals and boxes are taller than their tile
            let tall = self.s.animals.iter().filter(|a| !a.1).map(|a| a.0).chain(self.s.crates.iter().copied());
            if let Some(t) = tall.min_by(|a, b| self.at(*a).distance(m).total_cmp(&self.at(*b).distance(m))) {
                if (self.at(t) - vec2(0., c * 0.2)).distance(m) < c * 0.62 {
                    q = t;
                }
            }
            // a dog in this place? then it is her turn
            if let Some(i) = (0..5).find(|i| *i != self.s.act && self.px[*i].distance(m + vec2(0., 14.)) < c * 0.45) {
                self.s.pick(i);
                self.path.clear();
                k.play("click");
            } else if self.s.crates.contains(&q) && self.s.act == SNOOPY {
                let me = self.s.dogs[SNOOPY];
                let t = (q.0 - me.0, q.1 - me.1);
                self.path = if t.0.abs() + t.1.abs() == 1 { vec![t] } else { vec![] };
            } else if self.s.at(q) != b'#' {
                // for a frightened animal, walk to the place beside it
                let to = std::iter::once(q).chain(adv::D4.iter().map(|d| (q.0 + d.0, q.1 + d.1))).find_map(|t| adv::Bot::walk(&self.s, self.s.act, t));
                match to {
                    Some(mut v) => {
                        v.reverse();
                        self.path = v;
                    }
                    None => {
                        k.play("bump");
                        self.say = (1.6, self.s.act, k.tr("I cannot go there!", "Tớ không tới đó được!").into());
                    }
                }
            }
        }
        self.acc += k.dt;
        while self.acc >= DT {
            self.acc -= DT;
            if k.test.is_some() {
                dir = self.bot.act(&mut self.s);
            } else if dir == (0, 0) {
                if let Some(p) = self.path.last() {
                    let before = self.s.dogs[self.s.act];
                    let p = *p;
                    self.s.step(p);
                    if self.s.dogs[self.s.act] != before || self.s.ev.contains(&adv::Ev::No) {
                        self.path.pop();
                    }
                    self.events(k);
                    continue;
                }
            }
            self.s.step(dir);
            self.events(k);
        }
        let c = self.c();
        for i in 0..5 {
            let t = self.at(self.s.dogs[i]) + vec2([-5., 4., 0., 6., -3.][i], [0., -5., 3., 6., 9.][i] + c * 0.3);
            if self.pos0 {
                self.px[i] = t;
            }
            let v = t - self.px[i];
            let go = v.clamp_length_max(c / adv::STEP * 1.02 * k.dt);
            self.px[i] += go;
            self.walk[i] += go.length() * 1.3;
            self.mv[i] = if go.length() > 0.2 { 0.1 } else { self.mv[i] - k.dt };
            if go.x.abs() > 0.3 {
                self.fx[i] = go.x.signum();
            }
        }
        self.boxes.resize(self.s.crates.len(), Vec2::splat(-1.));
        for i in 0..self.boxes.len() {
            let t = self.at(self.s.crates[i]);
            let v = t - self.boxes[i];
            self.boxes[i] = if v.length() > c * 1.2 { t } else { self.boxes[i] + v.clamp_length_max(c / adv::STEP * k.dt) };
        }
        let t = if self.s.lost.1 { self.px[JOY] - vec2(self.fx[JOY] * c * 0.55, 0.) } else { self.at(self.s.lost.0) + vec2(0., c * 0.3) };
        self.lostp = if self.pos0 { t } else { self.lostp + (t - self.lostp) * (k.dt * 6.).min(1.) };
        self.pos0 = false;
    }
    fn draw(&mut self, k: &mut K) {
        if k.up {
            // the whole place small on top, below it a window that follows the dog
            desk(k);
            let (h, o) = self.map(k);
            let part = Rect::new(0., o.y, W, h);
            k.view(HEAD, h * MAP, MAP, part.center(), part);
            self.world(k);
            k.frame();
            let y = HEAD + h * MAP + 8.;
            let room = k.h - y - 90. - TALL - 84.;
            let z = (room / h).clamp(0.9, 1.7);
            let at = k.follow(self.px[self.s.act]);
            k.view(y, (h * z).min(room), z, at, part);
        }
        self.world(k);
        if self.say.0 > 0. {
            let q = self.px[self.say.1];
            k.bubble(&self.say.2, q.x, q.y - 74. * self.c() / 62., 24., CREAM);
        }
        k.frame();
        let act = self.s.act;
        let y = if k.up { k.h - 84. - TALL / 2. } else { 676. };
        let r = portraits(k, y, |i| i == act, |k, i, x, y| small(k, k.tr(SKILL[i].0, SKILL[i].1), x, y + 10., 17., 82.));
        if let Some(i) = r {
            self.s.pick(i);
            self.path.clear();
            k.play("click");
        }
        let l = k.tr("Hint", "Gợi ý");
        let (hx, hy) = if k.up { (k.w / 2., k.h - 40.) } else { (W - 86., 678.) };
        if k.button(hx, hy, if k.up { 240. } else { 118. }, 50., l, rgb(0xfff0a8)) {
            if let Some((id, _)) = adv::Bot::plan(&self.s) {
                self.s.pick(id);
                self.path.clear();
                self.say = (3., id, k.tr("I can help now!", "Giờ tớ giúp được đây!").into());
            }
        }
        let s = &self.s;
        obox(14., 12., 176., 46., 18., CREAM);
        for i in 0..3 {
            if s.food[i].1 {
                biscuit(vec2(38. + i as f32 * 34., 35.), 0.85);
            } else {
                ell(38. + i as f32 * 34., 35., 9., 6., 0., al(INK, 0.2));
            }
        }
        if s.lost.1 { chick(vec2(156., 47.), 0.9, true, 0.) } else { heart(156., 35., 9., rgb(0x9ad4ff)) }
        let t = match s.n {
            0 => k.tr("Joy, comfort the scared friend at the door. Click a dog, then where to go (or arrow keys, Tab).", "Joy ơi, dỗ bạn đang sợ ở cửa. Bấm vào cún rồi bấm chỗ muốn đi (hoặc phím mũi tên, Tab)."),
            1 => k.tr("Winnie smells a key under the ground. Walk onto the star!", "Winnie ngửi thấy chìa khoá dưới đất. Đi tới chỗ có ngôi sao!"),
            2 => k.tr("Snoopy is strong: push the box into the water, then everybody can cross.", "Snoopy rất khoẻ: đẩy thùng xuống nước để cả nhà đi qua."),
            3 => k.tr("Jenny flies over the water to the button A. It opens gate A.", "Jenny bay qua nước tới nút A. Nút này mở cổng A."),
            4 => k.tr("Only Puppy is small enough for the hole in the log.", "Chỉ Puppy đủ bé để chui qua lỗ khúc gỗ."),
            5 => k.tr("Everybody is needed. Find the way home for all five!", "Ai cũng cần có mặt. Tìm đường về nhà cho cả năm!"),
            _ => "",
        };
        if !t.is_empty() && self.done().is_none() {
            if k.up {
                tip(k, t);
            } else {
                k.strip(t, W / 2. + 40., 34., 21., 920., false);
            }
        }
    }
}
impl Adv {
    fn world(&self, k: &mut K) {
        let s = &self.s;
        let c = self.c();
        let sc = c / 62.;
        let (a, b) = sky([1, 0, 2][s.n % 3]);
        vgrad(0., 0., W, H, a, b);
        let o = self.at((0, 0)) - vec2(c, c) / 2.;
        obox(o.x - 5., o.y - 5., s.w as f32 * c + 10., s.h as f32 * c + 10., 20., rgb(0x6fae5c));
        for y in 0..s.h {
            for x in 0..s.w {
                let p = (x, y);
                let q = self.at(p);
                let (l, t) = (q.x - c / 2., q.y - c / 2.);
                match s.at(p) {
                    b'#' => {}
                    b'H' => {
                        draw_rectangle(l, t, c + 0.6, c + 0.6, if (x + y) % 2 == 0 { rgb(0xf0c48e) } else { rgb(0xe7b67c) });
                    }
                    _ => {
                        draw_rectangle(l, t, c + 0.6, c + 0.6, if (x + y) % 2 == 0 { rgb(0xb4de8e) } else { rgb(0xa8d582) });
                        if h01(x * 31 + y * 7) > 0.8 {
                            draw_line(q.x - 8., q.y + 9., q.x - 11., q.y, 2., rgb(0x86bf66));
                            draw_line(q.x - 6., q.y + 9., q.x - 4., q.y - 1., 2., rgb(0x86bf66));
                        }
                    }
                }
                if matches!(s.at(p), b'~' | b'=') {
                    draw_rectangle(l, t, c + 0.6, c + 0.6, rgb(0x58b4e6));
                    for i in 0..2 {
                        let w = (k.t * 1.4 + (x + y * 2 + i) as f32).sin() * 5.;
                        ell(q.x - 6. + w + i as f32 * 12., q.y - 9. + i as f32 * 17., c * 0.2, 2.4, 0., al(WHITE, 0.65));
                    }
                    if s.at(p) == b'=' {
                        obox(l + 4., t + 7., c - 8., c - 14., 6., rgb(0xb98d5c));
                        draw_line(l + 6., q.y, l + c - 6., q.y, 2.5, rgb(0x8a6239));
                    }
                }
            }
        }
        // home: a big soft bed
        let hx = (s.w - 1) as f32 - 1. - ((0..s.w).filter(|x| s.at((*x, 1)) == b'H').count() as f32 - 1.) / 2.;
        let h = self.at((0, 0)) + vec2(hx * c, (s.h - 1) as f32 * c / 2.);
        ell(h.x, h.y, c * 1.35 + OW, c * 1.75 + OW, 0., INK);
        ell(h.x, h.y, c * 1.35, c * 1.75, 0., rgb(0x7fb8e6));
        ell(h.x, h.y, c * 1.1, c * 1.45, 0., rgb(0xa5d2f5));
        heart(h.x, h.y - c * 0.1, c * 0.42, rgb(0xff8fa3));
        for (p, d, used) in &s.levers {
            let q = self.at(*p);
            let dy = if *used { 0. } else { -5. };
            ell(q.x, q.y + 4., c * 0.34 + OW, c * 0.24 + OW, 0., INK);
            ell(q.x, q.y + 4., c * 0.34, c * 0.24, 0., rgb(0xb0702f));
            ell(q.x, q.y + dy, c * 0.3, c * 0.2, 0., if *used { rgb(0x9be08a) } else { rgb(0xff6b57) });
            k.ctext(["A", "B", "C", "D", "E"][*d % 5], q.x, q.y + dy - 1., c * 0.32, INK);
        }
        for (p, _, used) in &s.digs {
            let q = self.at(*p);
            ell(q.x, q.y + 6., c * 0.36, c * 0.2, 0., rgb(0x8a6242));
            if *used {
                ell(q.x, q.y + 5., c * 0.24, c * 0.11, 0., rgb(0x5f4029));
            } else {
                ell(q.x, q.y, c * 0.24, c * 0.17, 0., rgb(0xa67a55));
                if s.act == WINNIE || (k.t * 0.5).fract() < 0.3 {
                    star(q.x + c * 0.16, q.y - c * 0.16 + (k.t * 5.).sin() * 2., c * 0.13, k.t, true);
                }
            }
        }
        for (i, (p, got)) in s.food.iter().enumerate() {
            if !got {
                let q = self.at(*p);
                biscuit(q + vec2(0., (k.t * 3. + i as f32).sin() * 3.), 1.15 * sc.max(0.8));
            }
        }
        // things that stand, from back to front
        let mut z: Vec<(f32, u8, usize)> = vec![(self.lostp.y, 9, 0)];
        for y in 0..s.h {
            for x in 0..s.w {
                if matches!(s.at((x, y)), b'#' | b'o') {
                    z.push((self.at((x, y)).y + c * 0.3, if s.at((x, y)) == b'#' { 0 } else { 1 }, (y * s.w + x) as usize));
                }
            }
        }
        z.extend(s.doors.iter().enumerate().map(|(i, d)| (self.at(d.0).y + c * 0.2, 2, i)));
        z.extend(self.boxes.iter().enumerate().map(|(i, b)| (b.y + c * 0.32, 3, i)));
        z.extend(s.animals.iter().enumerate().map(|(i, d)| (self.at(d.0).y + c * 0.25, 4, i)));
        z.extend((0..5).map(|i| (self.px[i].y, 5, i)));
        z.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, w, i) in z {
            match w {
                0 => {
                    let p = (i as i32 % s.w, i as i32 / s.w);
                    let q = self.at(p);
                    let g = [rgb(0x5dae5a), rgb(0x68b862), rgb(0x54a354)][(p.0 * 5 + p.1 * 3) as usize % 3];
                    ell(q.x, q.y + c * 0.12, c * 0.56, c * 0.44, 0., dark(g, 0.35));
                    ell(q.x, q.y - c * 0.06, c * 0.54, c * 0.46, 0., g);
                    ell(q.x - c * 0.14, q.y - c * 0.2, c * 0.2, c * 0.12, -0.3, mix(g, WHITE, 0.2));
                    if h01(i as i32 * 3) > 0.72 {
                        ell(q.x + c * 0.1, q.y - c * 0.05, 4.5, 4.5, 0., [rgb(0xff9fb2), rgb(0xfff0a8), WHITE][i % 3]);
                    }
                }
                1 => {
                    let q = self.at((i as i32 % s.w, i as i32 / s.w));
                    toon(q + vec2(0., c * 0.36), sc, 1., 0., |p| {
                        p.ell(0., -26., 32., 30., 0., rgb(0xa9764a));
                        p.d_ell(0., -26., 25., 23., 0., rgb(0xc99a68));
                        p.d_ell(0., -18., 15., 15., 0., rgb(0x3a2a26));
                    });
                }
                2 => {
                    let (p, open) = s.doors[i];
                    let q = self.at(p);
                    for y in [-1., 1.] {
                        obox(q.x - 5., q.y + y * c * 0.45 - c * 0.3, 10., c * 0.5, 4., rgb(0x9b6b45));
                    }
                    if !open {
                        for j in 0..4 {
                            obox(q.x - 6., q.y - c * 0.42 + j as f32 * c * 0.22, 12., c * 0.17, 4., rgb(0xd9a066));
                        }
                        ell(q.x, q.y, c * 0.2 + 3., c * 0.2 + 3., 0., INK);
                        ell(q.x, q.y, c * 0.2, c * 0.2, 0., rgb(0xffd23f));
                        let dig = s.digs.iter().any(|d| d.1 == i);
                        if dig {
                            toon(q, sc * 0.5, 1., 0., |p| {
                                p.d_ell(0., -5., 7., 7., 0., INK);
                                p.d_poly(&[(-4., 0.), (4., 0.), (7., 15.), (-7., 15.)], INK);
                            });
                        } else {
                            k.ctext(["A", "B", "C", "D", "E"][i % 5], q.x, q.y - 1., c * 0.3, INK);
                        }
                    }
                }
                3 => {
                    let q = self.boxes[i];
                    toon(q + vec2(0., c * 0.36), sc, 1., 0., |p| {
                        p.poly(&[(-25., -50.), (25., -50.), (25., 0.), (-25., 0.)], rgb(0xc99a62));
                        p.d_line(&[(-22., -36.), (22., -36.)], 2., rgb(0x9b6b3f));
                        p.d_line(&[(-22., -16.), (22., -16.)], 2., rgb(0x9b6b3f));
                        p.d_line(&[(-20., -46.), (20., -4.)], 2.4, rgb(0xe3c08b));
                    });
                }
                4 => {
                    let (p, calm) = s.animals[i];
                    let q = self.at(p) + vec2(if calm { 0. } else { 0. }, c * 0.3);
                    friend(q, 1.15 * sc, -1., ((i + s.n) % 5) as u8, 0., calm, k.t);
                    if !calm {
                        k.bubble(k.tr("I am scared…", "Tớ sợ lắm…"), q.x, q.y - c * 0.62, 20., CREAM);
                    }
                }
                9 => {
                    if self.lostp.x > 0. {
                        chick(self.lostp, 1.15 * sc, s.lost.1, k.t);
                        if !s.lost.1 {
                            heart(self.lostp.x, self.lostp.y - c * 0.68 + (k.t * 3.).sin() * 2., 7., rgb(0x9ad4ff));
                        }
                    }
                }
                _ => {
                    let mut l = look(k.t);
                    l.moving = self.mv[i] > 0.;
                    l.walk = self.walk[i];
                    let cell = s.at(s.dogs[i]);
                    let fly = i == JENNY && cell == b'~';
                    l.fan = if fly { 1. } else if i == JENNY && s.act == JENNY { 0.4 } else { 0. };
                    l.happy = cell == b'H' && !l.moving;
                    let p = self.px[i] - vec2(0., if fly { 12. * sc + (k.t * 6.).sin() * 2. } else { 0. });
                    if s.act == i {
                        ell(self.px[i].x, self.px[i].y + 1., 34. * sc, 11. * sc, 0., INK);
                        ell(self.px[i].x, self.px[i].y + 1., 31. * sc, 8.5 * sc, 0., rgb(0xffe07a));
                    }
                    dog(p, 1.02 * sc, self.fx[i], i, &l);
                }
            }
        }
        k.draw_parts();
        let p = self.px[s.act];
        toon(p - vec2(0., (62. * SIZE[s.act] + 12.) * sc + (k.t * 5.).sin() * 3.), 0.7, 1., 0., |p| p.poly(&[(-12., -10.), (12., -10.), (0., 8.)], rgb(0xffd23f)));
    }
}
impl Adv {
    fn events(&mut self, k: &mut K) {
        for e in self.s.ev.clone() {
            use adv::Ev::*;
            match e {
                Calm(p) => {
                    k.play("chime");
                    let q = self.at(p);
                    k.burst(q - vec2(0., 20.), 14, rgb(0xff6b8b), 180., 3);
                }
                Dig(p) => {
                    k.play("pop");
                    let q = self.at(p);
                    k.burst(q, 12, rgb(0xa67a55), 170., 0);
                }
                Lever(_) => k.play("click"),
                Open(p) => {
                    k.play("mail");
                    let q = self.at(p);
                    k.burst(q, 10, rgb(0xffd23f), 180., 1);
                }
                Push => k.play_v("bump", 0.4),
                Splash(p) => {
                    k.play("gust");
                    let q = self.at(p);
                    k.burst(q, 14, rgb(0x9fdcf7), 210., 0);
                }
                Eat(p) => {
                    k.play("pop");
                    let q = self.at(p);
                    k.burst(q, 7, rgb(0xf2b866), 140., 0);
                }
                Found(p) => {
                    k.play("chime");
                    let q = self.at(p);
                    k.burst(q, 12, rgb(0xff6b8b), 180., 3);
                }
                No => {
                    k.play("bump");
                    self.say = (1.6, SNOOPY, k.tr("Not that way!", "Hướng này không được!").into());
                }
                Win => {}
            }
        }
    }
}

// ------------------------------------------------------------- 2 bath day
struct Bath {
    s: bath::Sim,
    old: bath::Sim,
    acc: f32,
    bot: Vec2,
    tick: u32,
    end: f32,
    say: (f32, String),
}
impl Play for Bath {
    fn done(&self) -> Option<i32> {
        (self.s.over && self.end > 3.).then(|| if self.s.out() >= 3 { self.stars3().iter().filter(|q| **q).count() as i32 } else { 0 })
    }
    fn stars3(&self) -> [bool; 3] {
        self.s.stars3()
    }
    fn update(&mut self, k: &mut K) {
        self.say.0 -= k.dt;
        if self.s.over {
            if self.end == 0. {
                k.play("win");
            }
            self.end += k.dt;
            return;
        }
        let dir = steer(k, self.s.p - vec2(0., 18.), 12.);
        self.acc += k.dt;
        while self.acc >= DT && !self.s.over {
            self.acc -= DT;
            self.old = self.s.clone();
            if k.test.is_some() && self.tick % 5 == 0 {
                self.bot = self.s.bot();
            }
            self.tick += 1;
            self.s.step(if k.test.is_some() { self.bot } else { dir });
            for e in self.s.ev.clone() {
                use bath::Ev::*;
                match e {
                    Caught(p) => {
                        k.play("squeak");
                        k.burst(p, 16, rgb(0xe4f6ff), 200., 0);
                        self.say = (1.6, k.tr("Got you! Into the bath!", "Bắt được rồi! Vào bồn tắm nào!").into());
                    }
                    Bump(p) => {
                        k.play("bark");
                        k.burst(p, 10, WHITE, 190., 0);
                        self.say = (1.6, k.tr("Snoopy is too heavy to lift!", "Snoopy nặng quá, bế không nổi!").into());
                    }
                    Out(p) => {
                        k.play("chime");
                        k.burst(p, 12, rgb(0xff6b8b), 200., 3);
                    }
                    Duck(p) => {
                        k.play("squeak");
                        k.burst(p, 10, rgb(0xffd83d), 190., 1);
                    }
                    Win | Lose => {}
                }
            }
        }
    }
    fn draw(&mut self, k: &mut K) {
        let smooth = self.s.smooth(&self.old, if self.s.over { 1. } else { (self.acc / DT).clamp(0., 1.) });
        let s = &smooth;
        look_at(k, s.p, ALL, 390., (0.9, 1.2));
        // garden behind the open door
        garden(1, 96., k.t);
        for i in 0..5 {
            let q = vec2(150. + i as f32 * 240., 150. + (i % 2) as f32 * 14.);
            ell(q.x, q.y, 52., 12., 0., rgb(0x8a6242));
            ell(q.x - 8., q.y - 2., 24., 4., 0., rgb(0xa67a55));
        }
        for (i, st) in s.st.iter().enumerate() {
            if *st == 1 {
                let j = bath::ORDER.iter().position(|q| *q == i).unwrap();
                let mut l = look(k.t + i as f32);
                l.happy = true;
                l.fan = 0.6;
                dog(vec2(150. + j as f32 * 240., 152. + (j % 2) as f32 * 14.), 0.95, 1., i, &l);
            }
        }
        // bathroom floor
        let top = bath::TOP - 14.;
        draw_rectangle(0., top, W, H - top, rgb(0xdcebf0));
        for j in 0..10 {
            for i in 0..23 {
                if (i + j) % 2 == 0 {
                    draw_rectangle(i as f32 * 58., top + j as f32 * 58., 58., 58., rgb(0xc4dde6));
                }
            }
        }
        draw_rectangle(0., top - 8., W, 12., rgb(0xb77f4e));
        draw_rectangle(0., top + 4., W, 3., INK);
        for (i, l) in s.lanes.iter().enumerate() {
            rrect(-20., l.y - 20., W + 40., 44., 10., al(if i % 2 == 0 { rgb(0x9fc9dc) } else { rgb(0xf5e6c4) }, 0.45));
        }
        if let Some(d) = s.duck {
            glow(d.x, d.y, 46., 34., al(rgb(0xfff3b0), 0.8));
            toy(d, 0., 0);
        }
        let mut z: Vec<(f32, u8, usize, Vec2)> = vec![];
        for (i, l) in s.lanes.iter().enumerate() {
            for q in s.things(i) {
                z.push((l.y + 16., 0, i, q));
            }
        }
        if !s.over {
            z.push((s.p.y + 10., 1, 0, s.p));
        }
        z.sort_by(|a, b| a.0.total_cmp(&b.0));
        let who = s.dog();
        for (_, w, i, q) in z {
            if w == 1 {
                let mut l = look(k.t);
                l.moving = s.moving;
                l.walk = s.walk;
                l.fan = if who == JENNY { 0.8 } else { 0. };
                if !(s.inv > 0. && (k.t * 12.).fract() < 0.35) {
                    dog(q + vec2(0., 12.), 1.05, s.fx, who, &l);
                    // mud on the fur
                    for (a, b) in [(-12., -22.), (-2., -17.), (4., -30.)] {
                        let z = SIZE[who] * 1.05;
                        ell(q.x + a * z * s.fx, q.y + 12. + b * z, 4. * z, 3. * z, 0., rgb(0x7a5638));
                    }
                }
                continue;
            }
            let l = &s.lanes[i];
            let fx = match l.kind {
                bath::Hz::Man | bath::Hz::Woman => if s.p.x < q.x { -1. } else { 1. },
                _ => l.v.signum(),
            };
            match l.kind {
                bath::Hz::Man | bath::Hz::Woman => {
                    let woman = l.kind == bath::Hz::Woman;
                    let mut o = Pose::new(k.t + q.y);
                    o.fx = fx;
                    o.walk = true;
                    towel(q + vec2(0., 20.), 0.82, fx);
                    person(q + vec2(0., 20.), 0.82, woman, super::india(s.n, woman), &o);
                }
                bath::Hz::Bucket => {
                    ell(q.x, q.y + 14., 30., 8., 0., al(INK, 0.2));
                    toon(q + vec2(0., 14.), 1.05, 1., (k.t * 7. + q.y).sin() * 0.06, |p| {
                        p.limb(&[(-20., -38.), (0., -54.), (20., -38.)], 1.6, rgb(0x8f99a8));
                        p.poly(&[(-24., -40.), (24., -40.), (18., 0.), (-18., 0.)], rgb(0x4d9bff));
                        p.ell(0., -40., 23., 6., 0., rgb(0xe4f6ff));
                        for (x, y) in [(-12., -46.), (0., -49.), (12., -46.)] {
                            p.ell(x, y, 8., 7., 0., rgb(0xf6fcff));
                        }
                    });
                }
                bath::Hz::Bubble => {
                    let y = q.y - 4. + (k.t * 3. + q.x * 0.01).sin() * 4.;
                    ell(q.x, y, 33., 33., 0., al(rgb(0x5aa9d6), 0.9));
                    ell(q.x, y, 30., 30., 0., rgb(0xe2f5ff));
                    ell(q.x - 11., y - 11., 8., 5., -0.7, WHITE);
                }
            }
        }
        // bath tub with those who were caught
        let b = vec2(150., 706.);
        let mut j = 0;
        tub(b, 1.2, k.t);
        for (i, st) in s.st.iter().enumerate() {
            if *st == 2 {
                let mut l = look(k.t);
                l.happy = true;
                dog_tilt(b + vec2(-70. + j as f32 * 34., -30.), 0.8, 1., i, &l, 0., false);
                j += 1;
            }
        }
        foam(b + vec2(0., -44.), 1.2, k.t);
        // those who wait
        for (j, i) in bath::ORDER.iter().enumerate() {
            if j > s.who {
                dog(vec2(860. + (j - s.who) as f32 * 84., 706.), 0.8, -1., *i, &look(k.t + j as f32));
            }
        }
        k.draw_parts();
        if self.say.0 > 0. {
            let x = if k.up { s.p.x } else { 640. };
            k.bubble(&self.say.1, x, 610., 28., CREAM);
        }
        k.frame();
        if let (Some(d), false) = (s.duck, s.over) {
            sign(k, d, 0xfff3b0, |q| toy(q + vec2(0., 7.), 0., 0));
        }
        if !s.over {
            pad(k);
        }
        obox(14., 12., 196., 46., 18., CREAM);
        for (j, i) in bath::ORDER.iter().enumerate() {
            let x = 38. + j as f32 * 37.;
            match s.st[*i] {
                1 => heart(x, 35., 12., rgb(0xff5d6c)),
                2 => {
                    ell(x, 35., 12., 12., 0., rgb(0x5aa9d6));
                    ell(x, 35., 9.5, 9.5, 0., rgb(0xe2f5ff));
                }
                _ => ell(x, 35., 9., 9., 0., al(INK, 0.2)),
            }
        }
        let t = match (s.n, who) {
            (0, WINNIE) => k.tr("Run up into the garden! Keep away from towels and buckets.", "Chạy lên vườn đi! Tránh khăn tắm và xô nước nhé."),
            (0, JOY) => k.tr("People slow down when they see sweet Joy.", "Ai thấy Joy đáng yêu cũng đi chậm lại."),
            (0, SNOOPY) => k.tr("Snoopy is heavy: the first time they cannot lift him.", "Snoopy nặng lắm: lần đầu không ai bế nổi."),
            (0, JENNY) => k.tr("Jenny's fan blows the bubbles away.", "Đuôi quạt của Jenny thổi bay bong bóng."),
            (0, PUPPY) => k.tr("Puppy is the smallest and the fastest.", "Puppy bé nhất và nhanh nhất."),
            (1, _) => k.tr("Find the lost rubber duck, too.", "Tìm cả bạn vịt cao su bị lạc nhé."),
            _ => "",
        };
        if !s.over {
            tip(k, t);
        }
        if self.end > 0. {
            // everybody gets a bath in the end
            let g = ease_back((self.end * 1.6).min(1.));
            let (cx, oy, z) = if k.up { (k.w / 2., k.oy(), 0.8) } else { (640., 0., 1.) };
            let g = g * z;
            draw_rectangle(0., 0., k.w, k.h, al(rgb(0xffe9c2), (self.end * 2.).min(0.85)));
            toon(vec2(cx, oy + 560.), 1.9 * g, 1., 0., |p| {
                p.poly(&[(-230., -40.), (230., -40.), (250., 24.), (-250., 24.)], WHITE);
                p.d_line(&[(-240., 6.), (240., 6.)], 4., rgb(0x6cb4dc));
            });
            pack(vec2(cx, oy + 554. - 24. * z), 2.3 * g, k.t);
            for i in 0..9 {
                let q = (k.t * 0.3 + h01(i)).fract();
                let r = 8. + h01(i + 3) * 12.;
                ell(cx * 0.19 + h01(i + 20) * cx * 1.62, oy + 620. - q * 520., r + 2., r + 2., 0., al(rgb(0x5aa9d6), 0.7 * (1. - q)));
                ell(cx * 0.19 + h01(i + 20) * cx * 1.62, oy + 620. - q * 520., r, r, 0., al(WHITE, 0.9 * (1. - q)));
            }
            k.otext(k.tr("And in the evening: five clean dogs!", "Và tối đến: năm chú cún thơm tho!"), cx, oy + 150., 46., rgb(0xffd23f));
        }
    }
}

// ------------------------------------------------------------- 3 road trip
#[derive(PartialEq)]
enum Part {
    Story,
    Seats,
    Drive,
    There,
}
struct Trip {
    s: trip::Sim,
    d: drive::Sim,
    old: drive::Sim,
    part: Part,
    sel: Option<usize>,
    hint: Option<(usize, usize)>,
    /// seconds since the last part began or was solved
    end: f32,
    bot: f32,
    aim: f32,
    acc: f32,
    tick: u32,
    clear: Vec<f32>,
    say: (f32, String),
}
/// Place, and what happens there: the family invites everybody who would be alone at Tet.
const STOPS: [(Two, Two); 30] = [
    (("Dragon Bridge", "Cầu Rồng"), ("Tết is coming. \"Nobody should be alone,\" says Joy. So the family starts the car.", "Tết sắp đến. Joy bảo: \"Đừng để ai phải một mình.\" Thế là cả nhà lên xe.")),
    (("Marble Mountains", "Ngũ Hành Sơn"), ("At the foot of the mountain somebody waits for a bus that never comes.", "Dưới chân núi có bạn chờ mãi một chuyến xe không tới.")),
    (("Trà Quế gardens", "Làng rau Trà Quế"), ("The farmers give fresh herbs for the Tết table. Winnie wants sausages.", "Bác nông dân tặng rau thơm cho mâm cỗ Tết. Winnie thì thích xúc xích.")),
    (("Hội An", "Hội An"), ("Lanterns everywhere! Under the smallest one sits a small friend.", "Đâu đâu cũng đèn lồng! Dưới chiếc nhỏ nhất có một bạn nhỏ.")),
    (("Cẩm Thanh palms", "Rừng dừa Cẩm Thanh"), ("The round boats are sleeping. Somebody is afraid of the water.", "Thuyền thúng đang ngủ. Có bạn sợ nước lắm.")),
    (("Tam Kỳ", "Tam Kỳ"), ("The village painted its walls. One picture looks just like Snoopy.", "Cả làng vẽ tranh lên tường. Có bức giống hệt Snoopy.")),
    (("Sa Kỳ harbour", "Cảng Sa Kỳ"), ("The last ship has left. Somebody missed it.", "Chuyến tàu cuối đã rời bến. Có bạn bị lỡ tàu.")),
    (("Quy Nhơn", "Quy Nhơn"), ("Puppy sees the sea and wants to drink it all.", "Puppy nhìn thấy biển và muốn uống hết.")),
    (("Gành Đá Đĩa", "Gành Đá Đĩa"), ("Stones like honeycomb! Jenny looks for the bees.", "Đá xếp như tổ ong! Jenny đi tìm ong.")),
    (("Tuy Hoà", "Tuy Hoà"), ("Wide rice fields, and one small lost voice in the middle.", "Đồng lúa mênh mông, ở giữa có tiếng gọi bé xíu.")),
    (("Nha Trang", "Nha Trang"), ("A postcard for Grandma: \"We bring guests. Many guests.\"", "Một tấm thiệp gửi bà: \"Nhà mình đưa khách về. Nhiều khách lắm.\"")),
    (("Đà Lạt", "Đà Lạt"), ("It is cold here. Joy shares her blanket.", "Ở đây lạnh quá. Joy chia chăn cho bạn.")),
    (("The flower farm", "Vườn hoa"), ("They choose flowers for the house. Winnie eats one.", "Cả nhà chọn hoa về chưng Tết. Winnie ăn mất một bông.")),
    (("The tea hill", "Đồi chè"), ("Tea for Grandma, and a rest for tired feet.", "Chè biếu bà, và nghỉ chân một chút.")),
    (("Buôn Ma Thuột", "Buôn Ma Thuột"), ("It smells of coffee. Nobody can sleep, so they sing.", "Thơm mùi cà phê. Không ai ngủ được nên cả nhà hát.")),
    (("Pleiku lake", "Biển Hồ Pleiku"), ("The lake is as clear as an eye. It sees who is lonely.", "Hồ trong như mắt. Hồ thấy ai đang cô đơn.")),
    (("Kon Tum", "Kon Tum"), ("Children wave at the wooden church. Snoopy waves back.", "Trẻ em vẫy tay bên nhà thờ gỗ. Snoopy vẫy lại.")),
    (("Măng Đen", "Măng Đen"), ("Fog between the pines. Good that Winnie has a nose.", "Sương giăng giữa rừng thông. May mà có mũi của Winnie.")),
    (("The mountain road", "Đường Trường Sơn"), ("A long road. They tell each other stories.", "Đường dài. Cả nhà kể chuyện cho nhau nghe.")),
    (("Phong Nha", "Phong Nha"), ("In the big cave every bark comes back three times.", "Trong hang lớn, sủa một tiếng vọng lại ba tiếng.")),
    (("The village market", "Chợ quê"), ("Sticky rice, leaves and string: now they can make bánh chưng.", "Gạo nếp, lá dong, dây lạt: đủ để gói bánh chưng rồi.")),
    (("Huế", "Huế"), ("The old palace is quiet. One guest has nowhere to go.", "Hoàng cung yên ắng. Có một bạn không biết về đâu.")),
    (("Perfume River", "Sông Hương"), ("They let a paper boat go, with a wish for everybody.", "Cả nhà thả một chiếc thuyền giấy, chúc điều lành cho mọi người.")),
    (("Bạch Mã forest", "Rừng Bạch Mã"), ("Rain on the leaves. The car is full, but there is always room.", "Mưa rơi trên lá. Xe chật rồi, nhưng lúc nào cũng còn chỗ.")),
    (("Lập An lagoon", "Đầm Lập An"), ("The mountains look into the water like a mirror.", "Núi soi mình xuống nước như soi gương.")),
    (("Lăng Cô", "Lăng Cô"), ("One more hill, then the sea of home.", "Qua một ngọn đèo nữa là tới biển quê nhà.")),
    (("Hải Vân Pass", "Đèo Hải Vân"), ("Above the clouds! Jenny thinks the car is flying already.", "Trên cả mây! Jenny tưởng xe đang bay rồi.")),
    (("Mỹ Khê beach", "Biển Mỹ Khê"), ("Everybody must wash their paws before Tết.", "Trước Tết ai cũng phải rửa chân thật sạch.")),
    (("The night market", "Chợ đêm"), ("A peach tree on the roof, and lucky money in every pocket.", "Cây đào trên nóc xe, túi nào cũng có lì xì.")),
    (("Home for Tết", "Về nhà ăn Tết"), ("Grandma opens the door. She counts the guests and laughs: \"Come in, all of you!\"", "Bà mở cửa, đếm khách rồi cười: \"Vào đi, vào hết đi các cháu!\"")),
];
const POWERS: [Two; 5] = [("Woof!", "Gâu!"), ("Calm", "Dỗ dành"), ("Sniff", "Đánh hơi"), ("Fly", "Bay"), ("Zoom", "Phóng nhanh")];
impl Trip {
    fn new(n: usize) -> Trip {
        let s = trip::Sim::new(n);
        let d = drive::Sim::new(n, &s.sol[..3]);
        Trip { clear: vec![-1.; d.blocks.len()], old: d.clone(), aim: d.y, d, s, part: Part::Story, sel: None, hint: None, end: 0., bot: 0., acc: 0., tick: 0, say: (0., String::new()) }
    }
    fn seat(i: usize) -> Vec2 {
        vec2(206. + (i % 3) as f32 * 152., 372. + (i / 3) as f32 * 142.)
    }
    fn text(k: &K, r: trip::Rule) -> String {
        use trip::Rule::*;
        let (t, a, b) = match r {
            Next(a, b) => (k.tr("{a} wants to sit beside {b}", "{a} muốn ngồi cạnh {b}"), a, b),
            Apart(a, b) => (k.tr("{a} not beside {b}", "{a} không ngồi cạnh {b}"), a, b),
            Window(a) => (k.tr("{a} wants a window", "{a} muốn ngồi cạnh cửa sổ"), a, a),
            Middle(a) => (k.tr("{a} wants the middle", "{a} muốn ngồi giữa"), a, a),
            Front(a) => (k.tr("{a} wants the front row", "{a} muốn ngồi hàng trước"), a, a),
            Back(a) => (k.tr("{a} wants the back row", "{a} muốn ngồi hàng sau"), a, a),
            NoFood(a) => (k.tr("{a} must not sit beside the food", "{a} không được ngồi cạnh đồ ăn"), a, a),
        };
        t.replace("{a}", NAMES[a]).replace("{b}", NAMES[b])
    }
    fn press(&mut self, k: &mut K, id: usize) {
        if self.d.power(id) {
            match id {
                SNOOPY => k.play("bark"),
                JOY => k.play("chime"),
                WINNIE => k.play("star"),
                JENNY => k.play("gust"),
                _ => k.play("whoosh"),
            }
        } else {
            k.play_v("back", 0.4);
        }
    }
    /// Land beside the road; `kind` goes with the place.
    fn land(n: usize, off: f32, t: f32) {
        let time = [1, 0, 2, 1, 2, 0][n / 3 % 6];
        let (a, b) = sky(time);
        vgrad(0., 0., W, 300., a, b);
        let rep = |f: f32, gap: f32| {
            let o = (off * f).rem_euclid(gap);
            let first = (off * f / gap).floor() as i32;
            (0..(W / gap) as i32 + 4).map(move |i| (i as f32 * gap - o - gap, first + i)).collect::<Vec<_>>()
        };
        let base = 296.;
        // 0 town, 1 sea, 2 fields, 3 mountains, 4 forest
        let kind = [0, 3, 2, 0, 4, 2, 1, 1, 1, 2, 1, 4, 2, 3, 2, 3, 0, 4, 3, 3, 2, 0, 1, 4, 1, 1, 3, 1, 0, 0][n];
        match kind {
            0 => {
                for (x, i) in rep(0.4, 210.) {
                    let h = 120. + h01(i) * 80.;
                    let c = [rgb(0xffd98a), rgb(0xf6b5a0), rgb(0xa9d8d0), rgb(0xf7e6b5)][i.rem_euclid(4) as usize];
                    obox(x - 90., base - h, 180., h + 10., 4., c);
                    obox(x - 100., base - h - 12., 200., 16., 4., rgb(0xb8563f));
                    obox(x - 22., base - 62., 44., 64., 4., rgb(0x8a5a3c));
                    for w in [-62., 34.] {
                        obox(x + w, base - h + 18., 30., 34., 4., rgb(0x5fa07a));
                    }
                    for j in 0..3 {
                        let q = vec2(x - 60. + j as f32 * 60., base - h + 12. + (t * 2. + j as f32).sin() * 1.5);
                        ell(q.x, q.y, 11. + OW, 13. + OW, 0., INK);
                        ell(q.x, q.y, 11., 13., 0., [rgb(0xff6b57), rgb(0xffd23f), rgb(0x64b6e8)][j]);
                    }
                }
            }
            1 => {
                draw_rectangle(0., 180., W, 130., rgb(0x3fa9d8));
                for (x, i) in rep(0.2, 130.) {
                    ell(x, 194. + h01(i) * 80., 34., 2.4, 0., al(WHITE, 0.65));
                }
                for (x, i) in rep(0.16, 560.) {
                    load(vec2(x, 236. + h01(i) * 20. + (t * 1.5 + i as f32).sin() * 3.), 0, 0.5, t);
                }
                draw_rectangle(0., 276., W, 40., rgb(0xf7e0a6));
                for (x, i) in rep(0.6, 380.) {
                    toon(vec2(x, 300.), 1. + h01(i) * 0.2, if i % 2 == 0 { 1. } else { -1. }, 0., |p| {
                        p.limb(&[(0., 0.), (8., -70.), (26., -140.)], 7., rgb(0xb98d5c));
                        for a in [-2.7f32, -2.1, -1.2, -0.5, 0.2] {
                            p.limb(&[(26., -142.), (26. + a.cos() * 34., -148. + a.sin() * 26.), (26. + a.cos() * 60., -130. + a.sin() * 26.)], 5., rgb(0x57ad5e));
                        }
                    });
                }
            }
            2 => {
                for (x, i) in rep(0.1, 330.) {
                    fill(&[vec2(x - 230., 220.), vec2(x, 110. - h01(i) * 50.), vec2(x + 230., 220.)], rgb(0x8fae9d));
                }
                draw_rectangle(0., 210., W, 100., rgb(0xb7d86a));
                for (x, i) in rep(0.5, 30.) {
                    for r in 0..3 {
                        let y = 236. + r as f32 * 27.;
                        draw_line(x, y, x - 4. + (t * 2. + i as f32).sin() * 2., y - 16., 3., rgb(0x7fb543));
                    }
                }
                for (x, i) in rep(0.55, 760.) {
                    let mut o = Pose::new(t + i as f32);
                    o.hat = true;
                    person(vec2(x, 288.), 0.72, i % 2 == 0, false, &o);
                }
            }
            3 => {
                for (x, i) in rep(0.08, 300.) {
                    fill(&[vec2(x - 240., 300.), vec2(x, 60. + h01(i) * 60.), vec2(x + 240., 300.)], rgb(0x7fa3a8));
                }
                for (x, i) in rep(0.2, 360.) {
                    fill(&[vec2(x - 260., 310.), vec2(x, 140. + h01(i + 5) * 60.), vec2(x + 260., 310.)], rgb(0x6d9a7c));
                }
                for (x, _) in rep(0.3, 420.) {
                    ell(x, 170., 110., 13., 0., al(WHITE, 0.6));
                }
                for (x, i) in rep(0.6, 330.) {
                    tree(x, 298., 0.8, i);
                }
            }
            _ => {
                draw_rectangle(0., 190., W, 120., rgb(0x7fbf86));
                for (l, f, y) in [(0, 0.3, 250.), (1, 0.6, 300.)] {
                    for (x, i) in rep(f, 120. + l as f32 * 40.) {
                        let g = [rgb(0x4f9a68), rgb(0x3f8a5a)][l];
                        toon(vec2(x + h01(i) * 40., y), 0.9 + l as f32 * 0.25, 1., 0., |p| {
                            p.poly(&[(-6., -30.), (6., -30.), (7., 0.), (-7., 0.)], rgb(0x8a5a3c));
                            for q in 0..3 {
                                let yy = -26. - q as f32 * 30.;
                                let w = 36. - q as f32 * 8.;
                                p.poly(&[(-w, yy), (w, yy), (0., yy - 48.)], g);
                            }
                        });
                    }
                }
            }
        }
        draw_rectangle(0., base, W, H, rgb([0xcfc6b4, 0xe9d7a0, 0x9ccf78, 0x8fbf7c, 0x7fb978][kind]));
    }
}
fn buffalo(at: Vec2, sc: f32, fx: f32, t: f32, walk: bool) {
    ell(at.x, at.y + 2., 52. * sc, 9. * sc, 0., al(INK, 0.2));
    let w = if walk { (t * 9.).sin() } else { 0. };
    toon(at, sc, fx, 0., |p| {
        let c = rgb(0x8b8494);
        for (x, s) in [(-28., 1.), (-14., -1.), (16., 1.), (28., -1.)] {
            p.limb(&[(x, -20.), (x + w * 7. * s, -4.)], 6., dark(c, 0.1));
        }
        p.limb(&[(-42., -40.), (-52., -22.)], 2.4, c);
        p.ell(-4., -36., 42., 22., 0., c);
        p.ell(40., -46., 19., 16., 0.1, rgb(0x9a93a3));
        p.limb(&[(32., -58.), (20., -68.), (28., -76.)], 3.6, rgb(0xe8ddc9));
        p.limb(&[(48., -58.), (62., -66.), (56., -76.)], 3.6, rgb(0xe8ddc9));
        p.ell(54., -40., 10., 8., 0., rgb(0xc9b8b8));
        p.eye(43., -49., 3., (t * 0.5).fract() < 0.06);
    });
}
/// A motorbike as in Vietnam before Tet: with a peach or a kumquat tree on the back.
fn bike(at: Vec2, sc: f32, fx: f32, i: i32, t: f32) {
    ell(at.x, at.y + 2., 42. * sc, 7. * sc, 0., al(INK, 0.22));
    let c = rgb([0x4d9bff, 0xff6b57, 0x2fb8a6, 0xb97adb][i.rem_euclid(4) as usize]);
    toon(at + vec2(0., (t * 22. + i as f32).sin() * 0.8), sc, fx, 0., |p| {
        // tree on the back
        p.limb(&[(-24., -34.), (-30., -62.)], 2.6, rgb(0x8a5a3c));
        for (x, y) in [(-38., -66.), (-24., -72.), (-32., -82.), (-20., -60.)] {
            p.ell(x, y, 11., 10., 0., if i % 2 == 0 { rgb(0xffa9c4) } else { rgb(0x5dae5a) });
            p.d_ell(x + 2., y, 3., 3., 0., if i % 2 == 0 { WHITE } else { rgb(0xffa03a) });
        }
        p.limb(&[(-22., -20.), (4., -18.), (22., -30.)], 7., c);
        p.limb(&[(20., -14.), (27., -44.), (19., -47.)], 2.4, rgb(0x54505c));
        for x in [-24., 25.] {
            p.ell(x, -11., 12., 12., 0., rgb(0x4a4452));
            p.d_ell(x, -11., 5., 5., 0., rgb(0xd5dbe2));
        }
        // rider
        p.limb(&[(-6., -28.), (8., -22.), (8., -10.)], 5., rgb(0x3f5a8a));
        p.limb(&[(-6., -30.), (-2., -50.)], 9., mix(c, WHITE, 0.5));
        p.limb(&[(0., -48.), (18., -44.)], 3.6, mix(c, WHITE, 0.5));
        p.ell(1., -66., 10., 10.5, 0., rgb(0xf2c199));
        p.ell(-1., -70., 12., 9., 0., rgb(0xfff3e0));
        p.eye(6., -65., 1.8, false);
    });
}
fn gift(at: Vec2, kind: u8, sc: f32) {
    toon(at, sc, 1., 0., |p| match kind {
        0 => {
            p.poly(&[(-11., -16.), (11., -16.), (11., 16.), (-11., 16.)], rgb(0xe8323c));
            p.d_poly(&[(-11., -16.), (11., -16.), (0., -4.)], rgb(0xc42430));
            p.d_ell(0., 3., 5.5, 5.5, 0., rgb(0xffd23f));
        }
        1 => {
            p.poly(&[(-15., -15.), (15., -15.), (15., 15.), (-15., 15.)], rgb(0x5dae5a));
            for a in [-6., 6.] {
                p.d_line(&[(a, -14.), (a, 14.)], 1.3, rgb(0xf5e2ad));
                p.d_line(&[(-14., a), (14., a)], 1.3, rgb(0xf5e2ad));
            }
        }
        _ => {
            p.ell(0., 2., 14., 13., 0., rgb(0xffa03a));
            p.ell(7., -12., 8., 4., -0.5, rgb(0x5dae5a));
            p.d_ell(-4., -2., 3.4, 2.4, -0.5, rgb(0xffd9a0));
        }
    });
}
impl Play for Trip {
    fn done(&self) -> Option<i32> {
        (self.part == Part::There && self.end > 4.).then(|| self.stars3().iter().filter(|q| **q).count() as i32)
    }
    fn stars3(&self) -> [bool; 3] {
        self.d.stars3()
    }
    fn update(&mut self, k: &mut K) {
        let go = |k: &K| is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) || k.test.is_some();
        self.say.0 -= k.dt;
        match self.part {
            Part::Story => {
                self.end += k.dt;
                if self.end > 0.5 && (k.click && (k.m.y > 80. || k.m.x < k.w - 90.) || go(k)) {
                    k.click = false;
                    self.part = Part::Seats;
                    self.end = 0.;
                    k.play("click");
                }
            }
            Part::Seats if self.s.won() => {
                if self.end == 0. {
                    k.play("chime");
                    self.sel = None;
                }
                self.end += k.dt;
                if self.end > 1.6 {
                    self.part = Part::Drive;
                    self.end = 0.;
                    k.play("whoosh");
                }
            }
            Part::Seats => {
                if k.test.is_some() {
                    self.bot += k.dt;
                    if self.bot > 0.4 {
                        self.bot = 0.;
                        if let Some((a, b)) = self.s.hint() {
                            self.s.swap(a, b);
                        }
                    }
                }
                if k.click {
                    if let Some(i) = (0..6).find(|i| (Trip::seat(*i) - k.wm).abs().max_element() < 68.) {
                        k.click = false;
                        if self.s.fixed[i] {
                            k.play("bump");
                        } else {
                            match self.sel {
                                Some(j) if j != i => {
                                    self.s.swap(i, j);
                                    self.sel = None;
                                    self.hint = None;
                                    k.play("pop");
                                }
                                Some(_) => self.sel = None,
                                None => {
                                    self.sel = Some(i);
                                    k.play("click");
                                }
                            }
                        }
                    }
                }
            }
            Part::Drive => self.drive(k),
            Part::There => self.end += k.dt,
        }
    }
    fn draw(&mut self, k: &mut K) {
        match self.part {
            Part::Story => {
                let ((a, b), (c, d)) = STOPS[self.s.n];
                let (z, h) = (k.h / H, k.h);
                k.view(0., h, z, vec2(640., 360.), ALL);
                Trip::land(self.s.n, k.t * 60., k.t);
                draw_rectangle(0., 470., W, 250., rgb(0x8d8a94));
                draw_rectangle(0., 470., W, 6., INK);
                for i in 0..9 {
                    let x = (i as f32 * 180. - k.t * 190.).rem_euclid(1620.) - 160.;
                    rrect(x, 640., 90., 10., 4., rgb(0xfff3c0));
                }
                car(vec2(640., 624.), if k.up { 1.35f32.min(700. / z / 290.) } else { 1.35 }, k.t, &[SNOOPY, JENNY, WINNIE, JOY, PUPPY]);
                k.ui();
                let g = ease_back((self.end * 3.).clamp(0.05, 1.));
                let l = wrap(k, k.tr(c, d), 29., if k.up { 580. } else { 840. });
                let (cx, cy) = if k.up { (k.w / 2., k.h * 0.3) } else { (W / 2., 200.) };
                let tall = if k.up { 210. + l.len() as f32 * 38. } else { 270. };
                let (w, h) = (if k.up { 660. } else { 960. } * g, tall * g);
                obox(cx - w / 2., cy - h / 2. + 8., w, h, 34., rgb(0xc9a98a));
                obox(cx - w / 2., cy - h / 2., w, h, 34., CREAM);
                if g > 0.9 {
                    let t = format!("{}. {}", self.s.n + 1, k.tr(a, b));
                    k.ctext(&t, cx, cy - tall / 2. + 53., k.fit(&t, 46., if k.up { 600. } else { 860. }), rgb(0xc2556b));
                    for (i, t) in l.iter().enumerate() {
                        k.ctext(t, cx, cy - 4. + (i as f32 - (l.len() as f32 - 1.) / 2.) * 38., 29., INK);
                    }
                    let t = k.tr("Click to go on", "Bấm để tiếp tục");
                    k.ctext(t, cx, cy + tall / 2. - 31., 22., al(INK, 0.4 + 0.3 * (k.t * 4.).sin()));
                }
            }
            Part::Seats => self.draw_seats(k),
            Part::Drive => self.draw_drive(k),
            Part::There => {
                let e = self.end;
                let stop = STOPS[self.s.n].0;
                let v = (1. - e / 1.6).max(0.);
                if k.up {
                    desk(k);
                    let y = (k.h - 432.) / 2. - 40.;
                    k.view(y, 432., 0.72, vec2(785., 350.), Rect::new(0., 40., W, 600.));
                }
                Trip::land(self.s.n, self.d.x + 420. * (1. - v * v), k.t);
                draw_rectangle(0., 330., W, 290., rgb(0x8d8a94));
                draw_rectangle(0., 330., W, 6., INK);
                draw_rectangle(0., 614., W, 6., INK);
                let x = 1010. + v * v * 500.;
                obox(x + 110., 330. - 60., 14., 100., 4., rgb(0x9b6b45));
                obox(x - 20., 180., 270., 92., 14., rgb(0x3f8f62));
                let t = k.tr(stop.0, stop.1);
                k.ctext(t, x + 115., 226., (32f32).min(32. * 246. / k.tw(t, 32.)), WHITE);
                let cx = 300. + (1. - v * v) * 180.;
                car(vec2(cx, 560.), 1.3, if v > 0. { k.t } else { 0. }, &self.s.seat.iter().copied().filter(|d| *d < 5).collect::<Vec<_>>());
                if e > 1.4 {
                    let g = ease_back(((e - 1.4) * 2.).min(1.));
                    if self.d.friend {
                        friend(vec2(cx + 250., 588.), 2. * g, -1., (self.s.n % 5) as u8, 0., true, k.t);
                        k.bubble(k.tr("Thank you for taking me along!", "Cảm ơn đã đón tớ đi cùng!"), cx + 250., 470., 27., CREAM);
                    }
                    k.frame();
                    for i in 0..self.d.gifts.min(12) {
                        let q = if let Some((_, b)) = k.window() { vec2(k.w / 2. + ((i % 6) as f32 - 2.5) * 84., b + 70. + (i / 6) as f32 * 84.) } else { vec2(90. + (i % 6) as f32 * 42., 640. + (i / 6) as f32 * 42.) };
                        gift(q, (i % 3) as u8, if k.up { g * 1.7 } else { g });
                    }
                    let t = if self.s.n == 29 { k.tr("Happy New Year, everybody!", "Chúc mừng năm mới, mọi người!") } else { k.tr("We are here!", "Tới nơi rồi!") };
                    let y = k.window().map_or(90., |w| w.0 - 70.);
                    k.otext(t, k.w / 2., y, 54., rgb(0xffd23f));
                }
                k.frame();
            }
        }
        if !k.up || self.part == Part::Seats {
            k.draw_parts();
        }
    }
}
/// Breaks a text into lines that fit (also for languages without spaces).
impl Trip {
    fn drive(&mut self, k: &mut K) {
        let mut d = keys();
        if k.stick != Vec2::ZERO {
            d = vec2(if k.stick.x > 0.5 { 1. } else if k.stick.x < -0.5 { -1. } else { 0. }, (k.stick.y * 1.8).clamp(-1., 1.));
            if k.stick.y.abs() < 0.25 {
                d.y = 0.;
            }
        } else if k.up && k.held && k.inw {
            d.y = ((k.wm.y - 18. - self.d.y) / 14.).clamp(-1., 1.);
        } else if d == Vec2::ZERO && !k.up && k.held && k.m.y > 120. && k.m.y < 632. {
            // the car drives to the height of the finger; far right = faster, far left = slower
            d.y = ((k.m.y - 18. - self.d.y) / 14.).clamp(-1., 1.);
            d.x = if k.m.x > 1080. { 1. } else if k.m.x < 150. { -1. } else { 0. };
        }
        if is_key_pressed(KeyCode::Space) {
            // the right dog for what lies ahead
            let id = self.d.ahead().filter(|b| b.0 < 900.).map(|b| b.1.who()).unwrap_or(if self.d.fog() > 0.1 { WINNIE } else { SNOOPY });
            self.press(k, id);
        }
        self.acc += k.dt;
        while self.acc >= DT && !self.d.over {
            self.acc -= DT;
            self.old = self.d.clone();
            if k.test.is_some() {
                if self.tick % 8 == 0 {
                    let (y, p) = self.d.bot();
                    self.aim = y;
                    if let Some(p) = p {
                        self.press(k, p);
                    }
                }
                d = self.d.to(self.aim);
            }
            self.tick += 1;
            self.d.step(d);
            let sx = 300. - self.d.x;
            for e in std::mem::take(&mut self.d.ev) {
                use drive::Ev::*;
                match e {
                    Hit(p) => {
                        k.play("bump");
                        k.play("squeak");
                        k.shake = 0.8;
                        k.burst(vec2(p.x + sx, p.y - 20.), 10, rgb(0xffe07a), 190., 1);
                    }
                    Gift(p) => {
                        k.play_v("pop", 0.5);
                        k.burst(vec2(p.x + sx, p.y - 20.), 5, rgb(0xffd23f), 130., 1);
                    }
                    Friend(p) => {
                        k.play("chime");
                        k.burst(vec2(p.x + sx, p.y - 30.), 16, rgb(0xff6b8b), 200., 3);
                        self.say = (2., k.tr("Come with us!", "Đi cùng nhà mình nhé!").into());
                    }
                    Smash(p) => {
                        k.play("bump");
                        for i in 0..3 {
                            k.burst(vec2(p.x + sx, p.y - 40. + i as f32 * 40.), 9, rgb(0xf2d06b), 260., 0);
                        }
                    }
                    Clear(p) => {
                        k.play("chime");
                        k.burst(vec2(p.x + sx, p.y), 12, rgb(0xff6b8b), 220., 3);
                    }
                    Rest => {
                        k.play("hm");
                        self.say = (2.6, k.tr("A short break. Everybody stretches their legs.", "Nghỉ một chút cho giãn chân nào.").into());
                    }
                    Power(_) => {}
                    Win => {
                        k.play("win");
                        self.part = Part::There;
                        self.end = 0.;
                    }
                }
            }
        }
        for (c, b) in self.clear.iter_mut().zip(&self.d.blocks) {
            if b.2 {
                *c = c.max(0.) + k.dt;
            }
        }
    }
    fn draw_drive(&mut self, k: &mut K) {
        let smooth = self.d.smooth(&self.old, (self.acc / DT).clamp(0., 1.));
        let s = &smooth;
        let sx = 300. - s.x;
        let (top, low) = (drive::TOP - 42., drive::LOW + 38.);
        look_at(k, vec2(590., 300.), Rect::new(0., 20., W, 640.), 330. + TALL, (0.8, 0.85));
        Trip::land(s.n, s.x, k.t);
        draw_rectangle(0., top, W, low - top, rgb(0x8d8a94));
        draw_rectangle(0., top, W, 5., INK);
        draw_rectangle(0., low - 5., W, 5., INK);
        for r in 0..3 {
            let y = drive::TOP + (r as f32 + 0.5) * drive::LANE;
            for i in 0..12 {
                let x = (i as f32 * 130. - s.x).rem_euclid(1560.) - 140.;
                rrect(x, y - 3., 62., 6., 3., al(rgb(0xfff3c0), 0.75));
            }
        }
        for i in 0..20 {
            let x = (h01(i) * 1500. - s.x).rem_euclid(1500.) - 100.;
            ell(x, top + 20. + h01(i + 40) * (low - top - 40.), 12., 2., 0., al(INK, 0.12));
        }
        // what lies on the ground first
        for (i, b) in s.blocks.iter().enumerate() {
            let x = b.0 + sx;
            if !(-500. ..W + 300.).contains(&x) || b.1 != drive::Block::Gap {
                continue;
            }
            let _ = i;
            let edge = |x0: f32, sg: f32| -> Vec<Vec2> { (0..=8).map(|j| vec2(x0 + if j % 2 == 0 { 0. } else { sg * 16. }, top - 14. + (low - top + 28.) * j as f32 / 8.)).collect() };
            let l = edge(x, 1.);
            let r = edge(x + drive::GAP, -1.);
            for j in 0..8 {
                draw_triangle(l[j], r[j], l[j + 1], rgb(0x3f9fd4));
                draw_triangle(r[j], l[j + 1], r[j + 1], rgb(0x3f9fd4));
            }
            stroke(&l, 3., INK);
            stroke(&r, 3., INK);
            for j in 0..7 {
                let w = (k.t * 1.3 + j as f32).sin() * 12.;
                ell(x + drive::GAP / 2. + w, top + 14. + j as f32 * 44., 52., 3.4, 0., al(WHITE, 0.6));
            }
        }
        let mut z: Vec<(f32, u8, usize, usize)> = vec![(s.y, 2, 0, 0)];
        for (i, t) in s.things.iter().enumerate() {
            let x = t.p.x + sx;
            if (-160. ..W + 160.).contains(&x) {
                match t.kind {
                    drive::It::Pot => {
                        if !t.off || t.t > 8. {
                            ell(x, t.p.y + 6., 34., 14., 0., rgb(0x5f5b68));
                            ell(x + 2., t.p.y + 8., 28., 10., 0., rgb(0x3f3c48));
                        }
                    }
                    _ => z.push((t.p.y, 0, i, 0)),
                }
            }
        }
        for (i, b) in s.blocks.iter().enumerate() {
            let x = b.0 + sx;
            if (-900. ..W + 400.).contains(&x) && !matches!(b.1, drive::Block::Gap | drive::Block::Fog) {
                for j in 0..4 {
                    z.push((drive::TOP + j as f32 * drive::LANE + 1., 1, i, j));
                }
            }
        }
        z.sort_by(|a, b| a.0.total_cmp(&b.0));
        let car_y = s.y + 14. - s.lift * 74.;
        for (_, w, i, j) in z {
            if w == 0 {
                let t = &s.things[i];
                let q = vec2(t.p.x + sx, t.p.y + 12.);
                use drive::It::*;
                match t.kind {
                    Rock if !t.off => toon(q, 1., 1., 0., |p| {
                        p.poly(&[(-26., 0.), (-22., -20.), (-4., -32.), (18., -24.), (27., 0.)], rgb(0xa9a4b0));
                        p.d_line(&[(-10., -22.), (2., -12.)], 1.6, rgb(0x8a8594));
                    }),
                    Cone if !t.off => toon(q, 1., 1., 0., |p| {
                        p.poly(&[(-17., -3.), (17., -3.), (17., 3.), (-17., 3.)], rgb(0xd95f2a));
                        p.poly(&[(-10., -3.), (10., -3.), (3., -38.), (-3., -38.)], rgb(0xff8a3c));
                        p.d_poly(&[(-7., -14.), (7., -14.), (5., -23.), (-5., -23.)], WHITE);
                    }),
                    Bike if t.t < 8. => bike(q, 0.95, if t.off { 1. } else { -1. }, i as i32, k.t),
                    Hen if t.t < 8. => {
                        let f = if t.off { (k.t * 30.).sin() * 9. } else { (k.t * 12. + i as f32).sin() * 2. };
                        toon(q, 1., if i % 2 == 0 { 1. } else { -1. }, 0., |p| {
                            p.limb(&[(-2., -8.), (-2. + f * 0.4, 0.)], 1.5, rgb(0xf08a3c));
                            p.limb(&[(4., -8.), (4. - f * 0.4, 0.)], 1.5, rgb(0xf08a3c));
                            p.poly(&[(-10., -20.), (-21., -32.), (-18., -14.)], rgb(0x8a4a30));
                            p.ell(0., -16., 14., 11., 0., rgb(0xd9824a));
                            p.ell(-1., -17. - f.abs() * 0.5, 8., 6., 0.2, rgb(0xb8653a));
                            p.ell(11., -28., 7., 7., 0., rgb(0xd9824a));
                            p.ell(11., -36., 4., 3., 0., rgb(0xe8323c));
                            p.poly(&[(17., -30.), (24., -27.), (17., -25.)], rgb(0xffb03a));
                            p.eye(13., -29., 1.7, false);
                        });
                    }
                    Gift(g) if !t.off => gift(q - vec2(0., 20. + (k.t * 3. + i as f32).sin() * 4.), g, 1.),
                    Friend if !t.off => {
                        glow(q.x, q.y - 26., 90., 60., al(rgb(0xfff3b0), 0.7 + 0.2 * (k.t * 3.).sin()));
                        friend(q, 1.3, -1., (s.n % 5) as u8, 0., false, k.t);
                        toon(q + vec2(36., 2.), 0.9, 1., 0., |p| {
                            p.limb(&[(-6., -24.), (0., -31.), (6., -24.)], 1.6, rgb(0x7a4a32));
                            p.poly(&[(-17., -24.), (17., -24.), (17., 0.), (-17., 0.)], rgb(0xb0703f));
                        });
                        heart(q.x, q.y - 76. + (k.t * 3.).sin() * 3., 11., rgb(0x9ad4ff));
                    }
                    _ => {}
                }
            } else if w == 1 {
                let b = s.blocks[i];
                let c = self.clear[i];
                let q = vec2(b.0 + sx + 24. + (j % 2) as f32 * 34., drive::TOP + j as f32 * drive::LANE + 14.);
                let side = if j < 2 { -1. } else { 1. };
                match b.1 {
                    drive::Block::Herd => {
                        let m = if c >= 0. { c * 150. } else { 0. };
                        if m < 420. {
                            buffalo(q + vec2(20. + m * 0.9, side * m * 0.75), 0.95, if j % 2 == 0 || c >= 0. { 1. } else { -1. }, k.t + j as f32, c >= 0.);
                        }
                    }
                    drive::Block::Jam => {
                        let m = if c >= 0. { c * 190. } else { 0. };
                        if m < 700. {
                            bike(q + vec2(16. - m, side * m * 0.4), 1.05, -1., i as i32 * 3 + j as i32, k.t);
                            if c < 0. && ((k.t * 1.6 + j as f32 * 0.4).fract()) < 0.4 {
                                k.otext(k.tr("honk!", "bíp!"), q.x - 20., q.y - 92., 21., rgb(0xffe07a));
                            }
                        }
                    }
                    _ => {
                        if c < 0. {
                            for h in 0..2 {
                                let p = q + vec2(h as f32 * 10., -h as f32 * 34.);
                                obox(p.x - 34., p.y - 38., 74., 38., 9., rgb(0xf2d06b));
                                for l in 0..4 {
                                    draw_line(p.x - 26. + l as f32 * 18., p.y - 32., p.x - 32. + l as f32 * 18., p.y - 8., 2., rgb(0xcfa53f));
                                }
                                draw_line(p.x - 12., p.y - 38., p.x - 12., p.y, 3., rgb(0xb5793a));
                                draw_line(p.x + 20., p.y - 38., p.x + 20., p.y, 3., rgb(0xb5793a));
                            }
                        }
                    }
                }
            } else if !(s.inv > 0. && s.rest <= 0. && (k.t * 12.).fract() < 0.3) {
                if s.lift > 0.02 {
                    ell(300., s.y + 16., 104. * (1. - s.lift * 0.25), 11., 0., al(INK, 0.25));
                }
                let row: Vec<usize> = self.s.seat.iter().copied().filter(|d| *d < 5).collect();
                // the dog whose power works now sits on the roof
                let hero = (0..5).filter(|i| s.on[*i] > 0.).max_by(|a, b| (s.on[*a] / s.full[*a]).total_cmp(&(s.on[*b] / s.full[*b])));
                car(vec2(300., car_y), 0.76, if s.v > 5. { k.t } else { 0. }, &row);
                if let Some(h) = hero {
                    let mut l = look(k.t);
                    l.happy = true;
                    l.fan = if h == JENNY { 1. } else { 0. };
                    l.moving = h == PUPPY;
                    l.walk = k.t * 200.;
                    let at = vec2(270., car_y - 88.);
                    dog(at, if h == SNOOPY { 1. } else { 1.15 }, 1., h, &l);
                    match h {
                        SNOOPY => {
                            for r in 0..3 {
                                let q = ((k.t * 2.2 + r as f32 / 3.).fract()) * 170.;
                                draw_circle_lines(at.x + 60., at.y - 40., 20. + q, 4., al(WHITE, 1. - q / 170.));
                            }
                            k.otext(k.tr("WOOF!", "GÂU!"), at.x + 110., at.y - 60., 40., rgb(0xffd23f));
                        }
                        JOY => {
                            for r in 0..5 {
                                let f = (k.t * 0.8 + r as f32 / 5.).fract();
                                heart(at.x + 50. + f * 460., at.y - 30. + (f * 9. + r as f32).sin() * 26. + f * 90., 12. * (1. - f * 0.5), al(rgb(0xff6b8b), 1.));
                            }
                        }
                        PUPPY => {
                            for r in 0..7 {
                                let y = car_y - 86. + r as f32 * 13.;
                                let x = 180. - h01(r + (k.t * 20.) as i32) * 60.;
                                draw_line(x, y, x - 90., y, 4., al(WHITE, 0.8));
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        // fog; Winnie's nose opens a window in it
        let f = s.fog();
        if f > 0. {
            let clear = (s.on[WINNIE] * 2.).min(1.);
            let a = f * (0.97 - 0.72 * clear);
            draw_rectangle(620., 100., W, low - 100., al(rgb(0xe6edf2), a));
            for i in 0..30 {
                draw_rectangle(380. + i as f32 * 8., 100., 8., low - 100., al(rgb(0xe6edf2), a * (i as f32 + 0.5) / 30.));
            }
            for i in 0..34 {
                let x = 430. + h01(i) * 900. + (k.t * 0.4 + i as f32).sin() * 26.;
                let y = 110. + h01(i + 60) * (low - 120.);
                ell(x, y, 70. + h01(i + 9) * 50., 34. + h01(i + 3) * 16., 0., al(rgb(0xf4f8fb), a * 0.8));
            }
        }
        k.draw_parts();
        if self.say.0 > 0. {
            k.bubble(&self.say.1, 330., car_y - 104., 27., CREAM);
        }
        k.frame();
        // who can help?
        let need = s.ahead().filter(|b| b.0 < 760.).map(|b| b.1.who()).or((f > 0.3 && s.on[WINNIE] <= 0.).then_some(WINNIE));
        if let Some(id) = need {
            if s.wait > 0.5 || s.n < 5 || id == WINNIE {
                let t = k.tr("{a}, help us!", "{a} ơi, giúp với!").replace("{a}", NAMES[id]);
                let r = 1. + (k.t * 6.).sin() * 0.05;
                let y = k.window().map_or(268., |w| w.0 + 40.);
                k.otext(&t, if k.up { k.w / 2. } else { W / 2. + 60. }, y, 36. * r, rgb(0xffd23f));
            }
        }
        let (on, cd, full) = (s.on, s.cd, s.full);
        let blink = (k.t * 3.).fract() < 0.5;
        let y = k.window().map_or(676., |w| w.1 + 100. + TALL / 2.);
        if k.up {
            let h = k.h;
            k.pad(y + TALL / 2. + 8., h - 10.);
        }
        let r = portraits(k, y, |i| on[i] > 0. || (need == Some(i) && cd[i] <= 0. && blink), |k, i, x, y| {
            let t = k.tr(POWERS[i].0, POWERS[i].1);
            small(k, t, x, y + 6., 18., 80.);
            obox(x - 6., y + 18., 72., 8., 4., rgb(0x5a4a5c));
            rrect(x - 5., y + 19., 70. * (1. - cd[i] / full[i]), 6., 3., if cd[i] <= 0. { rgb(0x7fe0a0) } else { rgb(0xffb35c) });
        });
        if let Some(i) = r {
            self.press(k, i);
        }
        let s = &self.d;
        hearts(s.hearts, 3, 38., 36.);
        obox(14., 58., 230., 22., 10., CREAM);
        rrect(17., 61., 224. * (s.x / s.len).clamp(0., 1.), 16., 7., rgb(0xffd166));
        if s.friend { heart(230., 69., 9., rgb(0xff5d6c)) }
        obox(14., 88., 92., 40., 14., CREAM);
        gift(vec2(36., 108.), 0, 0.72);
        k.ctext(&format!("{}", s.gifts), 74., 108., 25., INK);
        let t = match s.n {
            0 if s.time < 9. => k.tr("Up and down: steer. Right: faster, left: slower. Keys 1 to 5 or a click: the dog's power.", "Lên xuống: lái xe. Phải: nhanh, trái: chậm. Phím 1 đến 5 hoặc bấm vào cún: dùng tài năng."),
            0 if s.time < 20. => k.tr("Somebody alone at the roadside? Drive close to pick them up.", "Có bạn một mình bên đường? Lái sát lại để đón bạn."),
            1 if s.time < 9. => k.tr("The road is broken! Jenny's fan lifts the car.", "Đường bị đứt! Đuôi quạt của Jenny nhấc bổng cả xe."),
            2 if s.time < 9. => k.tr("Everybody honks before Tết. Joy calms them down.", "Gần Tết ai cũng bấm còi. Joy dỗ cho mọi người bình tĩnh."),
            3 if s.time < 9. => k.tr("Hay on the road! With Puppy the car races right through.", "Rơm chắn đường! Có Puppy, xe phóng xuyên qua luôn."),
            4 if s.time < 9. => k.tr("In the fog, Winnie smells the way.", "Trong sương mù, Winnie đánh hơi tìm đường."),
            5 if s.time < 9. => k.tr("Dogs in the front row are ready again sooner.", "Cún ngồi hàng trước hồi sức nhanh hơn."),
            _ => "",
        };
        if !t.is_empty() {
            if k.up {
                tip(k, t);
            } else {
                k.strip(t, W / 2. + 60., 39., 23., 900., false);
            }
        }
    }
    fn draw_seats(&mut self, k: &mut K) {
        let s = &self.s;
        let stop = STOPS[s.n].0;
        let short = k.h < 1240.;
        if k.up {
            desk(k);
            let z = if short { 0.8 } else { 0.95 };
            k.view(HEAD - 30., 600. * z, z, vec2(360., 384.), Rect::new(-200., 84., W + 200., 600.));
            draw_rectangle(-300., 0., 400., H, rgb(0x86c96f));
        }
        garden(1, 120., k.t);
        draw_rectangle(40., 90., 640., H, rgb(0x9a97a3));
        for i in 0..5 {
            rrect(54., 110. + i as f32 * 140., 9., 70., 4., rgb(0xfff3c0));
            rrect(657., 110. + i as f32 * 140., 9., 70., 4., rgb(0xfff3c0));
        }
        // the car from above, without its roof
        for (x, y) in [(96., 220.), (606., 220.), (96., 520.), (606., 520.)] {
            obox(x, y, 20., 84., 9., rgb(0x3c3845));
        }
        obox(112., 104., 494., 560., 74., rgb(0xe8574a));
        obox(134., 170., 450., 474., 44., rgb(0xf7dfc0));
        rrect(160., 122., 398., 40., 20., rgb(0xbfe6f7));
        for x in [180., 520.] {
            ell(x, 108., 20., 9., 0., rgb(0xfff1a8));
        }
        for (x, w) in [(240., false), (478., true)] {
            obox(x - 58., 196., 116., 92., 22., rgb(0xb77f5e));
            let mut o = Pose::new(k.t);
            o.sit = true;
            o.fx = if w { -1. } else { 1. };
            person(vec2(x, 276.), 0.84, w, super::india(s.n, w), &o);
        }
        let all: Vec<bool> = s.rules.iter().map(|r| trip::ok(*r, &s.seat)).collect();
        for i in 0..6 {
            let q = Trip::seat(i);
            let hot = (q - k.wm).abs().max_element() < 68. && !s.fixed[i];
            let sel = self.sel == Some(i) || self.hint.map(|h| h.0 == i || h.1 == i).unwrap_or(false);
            obox(q.x - 66., q.y - 58., 132., 122., 24., if sel { rgb(0xffd23f) } else if hot { rgb(0xe3a987) } else { rgb(0xc98d6c) });
            rrect(q.x - 54., q.y - 28., 108., 80., 18., al(WHITE, 0.22));
            let d = s.seat[i];
            if d == trip::FOOD {
                toon(q + vec2(0., 44.), 1.25, 1., 0., |p| {
                    p.limb(&[(-28., -28.), (0., -56.), (28., -28.)], 2.4, rgb(0x93602f));
                    p.poly(&[(-34., -30.), (34., -30.), (26., 0.), (-26., 0.)], rgb(0xc98d52));
                    p.ell(-14., -33., 12., 8., 0., rgb(0x6cc070));
                    p.ell(12., -34., 14., 8., 0., rgb(0xf5e2ad));
                    p.d_line(&[(-30., -18.), (30., -18.)], 1.6, rgb(0x93602f));
                });
                sausage(q + vec2(0., -2.), -0.2, 1.2);
            } else {
                // is this dog content?
                let good = s.rules.iter().zip(&all).all(|(r, ok)| *ok || {
                    use trip::Rule::*;
                    !match *r {
                        Next(a, b) | Apart(a, b) => a == d || b == d,
                        Window(a) | Middle(a) | Front(a) | Back(a) | NoFood(a) => a == d,
                    }
                });
                let mut l = look(k.t + i as f32);
                l.happy = good;
                l.sad = !good;
                l.fan = if d == JENNY && good { 0.5 } else { 0. };
                let up = if self.sel == Some(i) { -10. } else { 0. };
                dog(q + vec2(-4., 44. + up), if d == SNOOPY { 1.22 } else { 1.45 }, if i % 3 == 2 { -1. } else { 1. }, d, &l);
                k.otext(NAMES[d], q.x, q.y + 58., 22., CREAM);
            }
            if s.fixed[i] && d != trip::FOOD {
                // belt: this place is taken
                draw_line(q.x - 46., q.y - 44., q.x + 40., q.y + 40., 9., INK);
                draw_line(q.x - 46., q.y - 44., q.x + 40., q.y + 40., 5., rgb(0x6b8fc9));
            }
        }
        k.frame();
        // wishes
        let n = s.rules.len() as f32;
        // upright: below the car
        let row = k.window().map_or(58., |w| ((k.h - w.1 - 200.) / n).min(62.));
        let (px, py, pw) = k.window().map_or((730., 96., 520.), |w| (20., w.1 + 22., 680.));
        obox(px, py, pw, if k.up { 74. } else { 96. } + n * row, 26., CREAM);
        k.ctext(k.tr("Wishes", "Mong muốn"), px + pw / 2., py + if k.up { 32. } else { 34. }, 36., INK);
        for (i, r) in s.rules.iter().enumerate() {
            let y = py + if k.up { 58. + row / 2. } else { 94. } + i as f32 * row;
            let t = Trip::text(k, *r);
            let z = if k.up { k.fit(&t, 28., 560.) } else { (25f32).min(25. * 404. / k.tw(&t, 25.)) };
            if all[i] {
                rrect(px + 16., y - row * 0.41, pw - 32., row * 0.82, 14., rgb(0xd9f2cf));
                heart(px + 46., y, 13., rgb(0xff5d6c));
            } else {
                ell(px + 46., y, 13., 13., 0., INK);
                ell(px + 46., y, 10.5, 10.5, 0., CREAM);
            }
            k.text(&t, px + 76., y + 1., z, INK);
        }
        let t = format!("{}. {}", s.n + 1, k.tr(stop.0, stop.1));
        k.otext(&t, if k.up { k.w / 2. - 30. } else { 360. }, if k.up { 44. } else { 50. }, (36f32).min(36. * 560. / k.tw(&t, 36.)), rgb(0xffd23f));
        if self.end == 0. {
            let l = k.tr("Hint", "Gợi ý");
            if k.button(k.w - 98., k.h - 44., 150., 48., l, rgb(0xfff0a8)) {
                self.hint = self.s.hint();
            }
            let t = match self.s.n {
                0 => k.tr("Click two seats to swap them. A heart means the wish is fulfilled.", "Bấm vào hai chỗ để đổi cho nhau. Có trái tim là mong muốn đã thành."),
                1 => k.tr("Beside = left, right, in front or behind.", "Cạnh nhau = bên trái, bên phải, phía trước hoặc phía sau."),
                _ => "",
            };
            if k.up {
                k.strip(t, k.w / 2., k.h - 100., 24., 0., true);
            } else {
                tip(k, t);
            }
        } else {
            let t = k.tr("Everybody is happy. Off we go!", "Ai cũng vui. Lên đường thôi!");
            let (x, y) = if k.up { (k.w / 2., k.h - 50.) } else { (978., 640.) };
            k.otext(t, x, y, k.fit(t, 38., 540.), rgb(0xffd23f));
        }
    }
}

// ------------------------------------------------------------- 4 pull together
struct Pull {
    s: pull::Sim,
    acc: f32,
    tick: u32,
    walk: f32,
    end: f32,
}
impl Play for Pull {
    fn done(&self) -> Option<i32> {
        if self.s.over && self.s.hearts <= 0 {
            return Some(0);
        }
        (self.end > 1.8).then(|| self.stars3().iter().filter(|q| **q).count() as i32)
    }
    fn stars3(&self) -> [bool; 3] {
        self.s.stars3()
    }
    fn update(&mut self, k: &mut K) {
        if self.s.over {
            self.end += k.dt;
            return;
        }
        self.acc += k.dt;
        while self.acc >= DT {
            self.acc -= DT;
            if k.test.is_some() && self.tick % 18 == 0 {
                let t = self.s.bot();
                for i in 0..5 {
                    if t[i] != self.s.on[i] {
                        self.s.toggle(i);
                    }
                }
            }
            self.tick += 1;
            self.s.step();
            for e in self.s.ev.clone() {
                match e {
                    pull::Ev::Slip => {
                        k.play("caught");
                        k.shake = 0.8;
                    }
                    pull::Ev::Tired(_) => k.play("hm"),
                    pull::Ev::Win => {
                        k.play("chime");
                        k.burst(vec2(300., 420.), 24, rgb(0xff6b8b), 240., 3);
                    }
                    pull::Ev::Lose => {}
                }
            }
        }
        self.walk += self.s.v * self.s.road.len() as f32 * 190. * k.dt;
    }
    fn draw(&mut self, k: &mut K) {
        let s = &self.s;
        let len = s.road.len() as f32;
        let part = 460.;
        // how far the load has come, in picture units
        let cam = (s.pos + s.v * self.acc) * len * part;
        look_at(k, vec2(612., 400.), Rect::new(0., 40., W, 560.), 500., (0.7, 0.72));
        let time = [1, 0, 2][s.n / 3 % 3];
        let (a, b) = sky(time);
        vgrad(0., 0., W, 470., a, b);
        for i in 0..7 {
            let x = (i as f32 * 280. - cam * 0.2).rem_euclid(1960.) - 280.;
            ell(x, 470., 230., 90. + h01(i) * 80., 0., rgb(0x9bd694));
        }
        for i in 0..7 {
            let x = (i as f32 * 250. - cam * 0.55).rem_euclid(1750.) - 200.;
            tree(x, 456., 1. + h01(i + 3) * 0.35, i);
        }
        let ground = 470.;
        draw_rectangle(0., ground, W, H, rgb(0x9ccf78));
        let load_x = 250.;
        for (i, w) in s.road.iter().enumerate() {
            let x = load_x + i as f32 * part - cam;
            if x > W || x + part < 0. {
                continue;
            }
            // mud, stones or grass: the heavier, the deeper
            let c = mix(rgb(0xd9b98a), rgb(0x7a5638), (*w as f32 - 2.) / 9.);
            draw_rectangle(x, ground, part + 1., 70., c);
            for j in 0..*w {
                let q = h01(i as i32 * 37 + j * 5);
                ell(x + 20. + q * (part - 40.), ground + 14. + h01(j * 3 + i as i32) * 44., 16. + q * 14., 5., 0., dark(c, 0.25));
            }
            obox(x + 6., ground - 58., 62., 40., 8., rgb(0xf5e2ad));
            obox(x + 33., ground - 18., 8., 22., 2., rgb(0x9b6b45));
            k.ctext(&w.to_string(), x + 37., ground - 39., 28., INK);
        }
        draw_rectangle(0., ground - 2., W, 4., al(INK, 0.5));
        let gx = load_x + len * part - cam;
        if gx < W + 100. {
            obox(gx + 10., ground - 130., 10., 134., 3., rgb(0x9b6b45));
            fill(&[vec2(gx + 20., ground - 128.), vec2(gx + 96., ground - 106.), vec2(gx + 20., ground - 84.)], rgb(0xff6b57));
        }
        let f = s.force();
        let w = s.weight();
        let fit = if f == 0 { 0 } else if f < w { 1 } else if f <= w + pull::SLACK { 2 } else { 3 };
        // rope and dogs
        let y = ground + 44.;
        let sh = if s.strain > 0.3 { (k.t * 60.).sin() * s.strain * 3. } else { 0. };
        let sag = if f == 0 { 16. } else { 2. };
        let pts: Vec<Vec2> = (0..=16).map(|i| { let q = i as f32 / 16.; vec2(load_x + 62. + q * 800., y - 30. + (q * 3.1416).sin() * sag + sh * (i % 2) as f32) }).collect();
        stroke(&pts, 4.4, INK);
        stroke(&pts, 2.4, rgb(0xe8c98f));
        load(vec2(load_x - 10., y + (k.t * 20.).sin() * s.v.abs() * 30.), s.n % 5, 1.35, k.t);
        for (j, id) in [SNOOPY, WINNIE, JOY, JENNY, PUPPY].iter().enumerate() {
            let x = load_x + 190. + j as f32 * 152.;
            let mut l = look(k.t + j as f32);
            let on = s.on[*id];
            l.moving = on && s.v.abs() > 0.001;
            l.walk = self.walk;
            l.sad = s.out[*id];
            l.happy = self.end > 0. || (on && fit == 2);
            l.sleep = s.out[*id] && s.st[*id] < 0.3;
            l.fan = if *id == JENNY && on { 0.9 } else { 0. };
            dog_tilt(vec2(x, y + if on { 0. } else { 26. }), 1.35, 1., *id, &l, if on { 0.1 } else { 0. }, true);
            if on {
                draw_line(x - 6., y - 30., x + 14. * SIZE[*id], y - 32. * SIZE[*id], 4., rgb(0xe8c98f));
            }
            if s.out[*id] {
                k.bubble(k.tr("so tired…", "mệt quá…"), x, y - 58., 20., CREAM);
            }
        }
        k.draw_parts();
        if k.up && self.end > 0. {
            k.bubble(k.tr("Thank you, all of you!", "Cảm ơn tất cả các bạn!"), 300., 370., 32., CREAM);
        }
        k.frame();
        // balance: weight against strength, in words too
        // upright: spread over the free space
        let free = k.window().map_or(0., |w| (k.h - w.1 - 370. - TALL).max(0.) / 3.);
        let (bx, by) = k.window().map_or((0., 0.), |w| (k.w / 2. - 640., w.1 + 90. + free));
        obox(bx + 360., by + 20., 560., 116., 24., CREAM);
        k.text(&format!("{} {w}", k.tr("Weight", "Sức nặng")), bx + 384., by + 48., 27., INK);
        k.text(&format!("{} {f}", k.tr("Strength", "Sức kéo")), bx + 384., by + 80., 27., INK);
        let u = 25.;
        for (i, v) in [(0, w), (1, f)] {
            for j in 0..13 {
                let x = bx + 560. + j as f32 * u;
                let yy = by + 40. + i as f32 * 32.;
                rrect(x, yy, u - 4., 18., 5., if j < v { if i == 0 { rgb(0x9a7a5c) } else { rgb(0x5aa9d6) } } else { al(INK, 0.1) });
            }
        }
        let t = [k.tr("Everybody rests", "Cả đàn nghỉ"), k.tr("Too weak!", "Yếu quá!"), k.tr("Just right!", "Vừa sức!"), k.tr("Too strong, the rope slips!", "Mạnh quá, dây sắp tuột!")][fit];
        k.ctext(t, bx + 640., by + 116., 27., [rgb(0x6b5563), rgb(0xb0603a), rgb(0x2f8f4f), rgb(0xc03a3a)][fit]);
        hearts(s.hearts, 3, 38., 36.);
        obox(14., 60., 190., 22., 10., CREAM);
        rrect(17., 63., 184. * s.pos.min(1.), 16., 7., rgb(0xffd166));
        let (on, st, out) = (s.on, s.st, s.out);
        let y = if k.up { by + 180. + free + TALL / 2. } else { 654. };
        let r = portraits(k, y, |i| on[i], |k, i, x, y| {
            for j in 0..pull::POWER[i] {
                ell(x + j as f32 * 13., y + 6., 5., 5., 0., rgb(0x5aa9d6));
            }
            let _ = k;
            obox(x - 6., y + 17., 72., 9., 4., rgb(0x5a4a5c));
            rrect(x - 5., y + 18., 70. * st[i].max(0.), 7., 3., if out[i] { rgb(0xff8a5c) } else { rgb(0x7fe0a0) });
        });
        if let Some(i) = r {
            k.play(if self.s.toggle(i) { "click" } else { "hm" });
        }
        let t = match self.s.n {
            0 if self.s.time < 14. => k.tr("Click the dogs who should pull. The strength must be the weight, or up to 2 more.", "Bấm chọn cún kéo dây. Sức kéo phải bằng sức nặng, hoặc hơn tối đa 2."),
            1 if self.s.time < 14. => k.tr("Pulling makes tired (green bar). Take turns!", "Kéo lâu sẽ mệt (thanh màu xanh). Thay phiên nhau nhé!"),
            _ => "",
        };
        if !t.is_empty() && !self.s.over {
            if k.up {
                tip(k, t);
            } else {
                k.strip(t, W / 2., 169., 24., 1190., false);
            }
        }
        if self.end > 0. && !k.up {
            k.bubble(k.tr("Thank you, all of you!", "Cảm ơn tất cả các bạn!"), 300., 370., 32., CREAM);
        }
    }
}

// ------------------------------------------------------------- 5 dinner time
struct Dinner {
    s: dinner::Sim,
    old: dinner::Sim,
    acc: f32,
    mood: [f32; 6],
    bad: [f32; 6],
}
impl Play for Dinner {
    fn done(&self) -> Option<i32> {
        self.s.over.then(|| if self.s.hearts > 0 { self.stars3().iter().filter(|q| **q).count() as i32 } else { 0 })
    }
    fn stars3(&self) -> [bool; 3] {
        self.s.stars3()
    }
    fn update(&mut self, k: &mut K) {
        let mut d = keys().x;
        if k.stick != Vec2::ZERO {
            d = (k.stick.x * 1.7).clamp(-1., 1.);
        } else if d == 0. && k.held && k.inw {
            d = ((k.wm.x - self.s.x) / 26.).clamp(-1., 1.);
        }
        for i in 0..6 {
            self.mood[i] -= k.dt;
            self.bad[i] -= k.dt;
        }
        self.acc += k.dt;
        while self.acc >= DT {
            self.acc -= DT;
            self.old = self.s.clone();
            let d = if k.test.is_some() { self.s.bot() } else { d };
            self.s.step(d);
            for e in self.s.ev.clone() {
                use dinner::Ev::*;
                match e {
                    Yum(i) => {
                        k.play("pop");
                        self.mood[i] = 0.9;
                        let x = self.s.bowl(i);
                        k.burst(vec2(x, dinner::Y - 10.), 7, rgb(0xff6b8b), 150., 3);
                    }
                    Full(i) => {
                        k.play("back");
                        self.mood[i] = 0.3;
                    }
                    Bad(i) => {
                        k.play("caught");
                        k.shake = 0.6;
                        self.bad[i] = 1.4;
                    }
                    Drop(x) => {
                        k.play_v("bump", 0.4);
                        k.burst(vec2(x, 640.), 5, rgb(0xd8c0a0), 110., 0);
                    }
                    Win | Lose => {}
                }
            }
        }
    }
    fn draw(&mut self, k: &mut K) {
        let smooth = self.s.smooth(&self.old, (self.acc / DT).clamp(0., 1.));
        let s = &smooth;
        look_at(k, vec2(s.x, 360.), ALL, 330., (0.76, 0.84));
        room(1, 2, &[640., 400., 880., 255., 1025.], &[], k.t);
        // the long table, seen from below
        draw_rectangle(0., 0., W, 150., rgb(0xf3d08e));
        for i in 0..27 {
            draw_line(i as f32 * 50., 0., i as f32 * 50., 90., 2., al(WHITE, 0.35));
        }
        for (x, w) in [(330., true), (950., false)] {
            let mut o = Pose::new(k.t);
            o.fx = if w { 1. } else { -1. };
            o.sit = true;
            person(vec2(x, 112.), 1.12, w, super::india(s.n, w), &o);
        }
        obox(-10., 92., W + 20., 30., 8., rgb(0xb77f4e));
        for i in 0..17 {
            let c = if i % 2 == 0 { rgb(0xf26d6d) } else { rgb(0xfff3e0) };
            draw_rectangle(i as f32 * 78. - 20., 104., 78., 26., c);
            ell(i as f32 * 78. + 19., 130., 39., 11., 0., c);
        }
        for (i, x) in [130., 480., 640., 800., 1150.].iter().enumerate() {
            ell(*x, 90., 44. + OW, 10. + OW, 0., INK);
            ell(*x, 90., 44., 10., 0., WHITE);
            food(vec2(*x, 74.), [2, 0, 4, 3, 1][i], 1.15);
        }
        for q in &s.items {
            let y = s.y(q);
            if y > dinner::Y0 {
                food(vec2(q.x, y), q.kind, 1.25);
                ell(q.x, 640., 22. * ((y - 100.) / 460.).clamp(0.2, 1.), 5., 0., al(INK, 0.15));
            }
        }
        // the family behind their bowls
        for (i, id) in dinner::ROW.iter().enumerate() {
            let x = s.bowl(i);
            let full = s.got[i] >= s.need[i];
            let mut l = look(k.t + i as f32 * 0.4);
            l.happy = self.mood[i] > 0. || full;
            l.sad = self.bad[i] > 0.;
            l.fan = if *id == JENNY && l.happy { 0.7 } else { 0. };
            let y = 610. - if self.mood[i] > 0. { (self.mood[i] * 9.).sin().abs() * 9. } else { 0. };
            if i < 5 {
                dog(vec2(x - 12., y), 1.25, 1., *id, &l);
            } else {
                friend(vec2(x, y), 1.35, -1., (s.n % 5) as u8, 0., l.happy, k.t);
            }
            toon(vec2(x + 6., 650.), 1.2, 1., 0., |p| {
                p.poly(&[(-31., -22.), (31., -22.), (23., 0.), (-23., 0.)], rgb([0x4d9bff, 0xff6b57, 0xff9ad5, 0x2fb8a6, 0xffc93c, 0xc9b6ec][i]));
                p.limb(&[(-33., -23.), (33., -23.)], 3., WHITE);
            });
            // how much is still missing
            let n = s.need[i];
            for j in 0..n {
                let bx = x + 6. + (j as f32 - (n - 1) as f32 / 2.) * 15.;
                ell(bx, 673., 6.6, 6.6, 0., INK);
                ell(bx, 673., 4.8, 4.8, 0., if j < s.got[i] { rgb(0xffd23f) } else { rgb(0x8d8398) });
            }
            k.ctext(if i < 5 { NAMES[*id] } else { k.tr("guest", "khách") }, x + 6., 697., 18., if full { rgb(0x2f8f4f) } else { INK });
            if self.bad[i] > 0. {
                k.bubble(k.tr("Yuck!", "Ghê quá!"), x, 530., 26., CREAM);
            }
        }
        k.draw_parts();
        k.frame();
        for q in &s.items {
            let y = s.y(q);
            if y > dinner::Y0 && y < dinner::Y && q.kind < 5 {
                sign(k, vec2(q.x, y), 0xfff7e3, |a| food(a, q.kind, 0.7));
            }
        }
        if !s.over {
            pad(k);
        }
        hearts(s.hearts, 3, 38., 36.);
        let t = match s.n {
            0 if s.time < 11. => k.tr("Move left and right. Each dog needs food in its own bowl.", "Di chuyển trái phải. Mỗi chú cún cần đồ ăn trong bát của mình."),
            0 => k.tr("Crossed-out food is bad for dogs: chocolate, onion, chili, grapes!", "Đồ bị gạch chéo có hại cho cún: sô-cô-la, hành, ớt, nho!"),
            1 if s.time < 10. => k.tr("When a bowl is full, let the others eat. The guest, too!", "Bát nào đầy rồi thì nhường bạn khác. Cả bạn khách nữa!"),
            _ => "",
        };
        if !t.is_empty() && !s.over {
            if k.up {
                tip(k, t);
            } else {
                k.strip(t, W / 2., 184., 25., 1190., false);
            }
        }
    }
}

// ------------------------------------------------------------- 6 storm
struct Storm {
    s: storm::Sim,
    acc: f32,
    px: Vec<Vec2>,
    fx: Vec<f32>,
    walk: f32,
    mv: f32,
    flash: f32,
    path: Vec<storm::P>,
    end: f32,
    say: (f32, String),
    r: f32,
}
impl Storm {
    fn new(n: usize) -> Storm {
        let s = storm::Sim::new(n);
        let mut q = Storm { acc: 0., px: vec![], fx: vec![1.; 6], walk: 0., mv: 0., flash: 1.6, path: vec![], end: 0., say: (0., String::new()), r: 120., s };
        q.px = vec![q.at(q.s.bed); 6];
        q
    }
    fn c(&self) -> f32 {
        (1240. / self.s.w as f32).min(630. / self.s.h as f32)
    }
    fn at(&self, p: storm::P) -> Vec2 {
        let c = self.c();
        vec2(W / 2. + (p.0 as f32 - (self.s.w - 1) as f32 / 2.) * c, 378. + (p.1 as f32 - (self.s.h - 1) as f32 / 2.) * c)
    }
}
impl Play for Storm {
    fn done(&self) -> Option<i32> {
        (self.end > 2.6).then(|| self.stars3().iter().filter(|q| **q).count() as i32)
    }
    fn stars3(&self) -> [bool; 3] {
        self.s.stars3()
    }
    fn update(&mut self, k: &mut K) {
        self.say.0 -= k.dt;
        self.flash = (self.flash - k.dt).max(0.);
        let c = self.c();
        if self.s.over {
            self.end += k.dt;
        } else {
            let d = keys();
            let mut dir = if d.x.abs() > 0.1 { (d.x.signum() as i32, 0) } else if d.y.abs() > 0.1 { (0, d.y.signum() as i32) } else { (0, 0) };
            if dir != (0, 0) {
                self.path.clear();
            } else if k.stick.length() > 0.3 {
                self.path.clear();
                // the stronger direction; if there is a wall, the other one
                let (x, y) = ((k.stick.x.signum() as i32, 0), (0, k.stick.y.signum() as i32));
                let (a, b) = if k.stick.x.abs() > k.stick.y.abs() { (x, y) } else { (y, x) };
                let p = self.s.me();
                let side = k.stick.x.abs().min(k.stick.y.abs()) > 0.3;
                dir = if !self.s.free((p.0 + a.0, p.1 + a.1)) && side { b } else { a };
            } else if k.held && k.inw {
                let o = self.at((0, 0)) - vec2(c, c) / 2.;
                let q = ((k.wm - o) / c).floor();
                let q = (q.x as i32, q.y as i32);
                if self.s.free(q) && q != self.s.me() {
                    // walk there the short way
                    let f = self.s.field(q);
                    let p = self.s.me();
                    let v = f[self.s.i(p)];
                    dir = adv::D4.iter().copied().find(|d| { let r = (p.0 + d.0, p.1 + d.1); self.s.free(r) && f[self.s.i(r)] < v }).unwrap_or((0, 0));
                }
            }
            self.acc += k.dt;
            while self.acc >= DT && !self.s.over {
                self.acc -= DT;
                let d = if k.test.is_some() { self.s.bot() } else { dir };
                self.s.step(d);
                for e in self.s.ev.clone() {
                    use storm::Ev::*;
                    match e {
                        Found(id, p) => {
                            k.play("bark");
                            k.play("chime");
                            let q = self.at(p);
                            k.burst(q, 16, rgb(0xff6b8b), 200., 3);
                            self.say = (1.8, format!("{}!", NAMES[id]));
                        }
                        Kitten(p) => {
                            k.play("chime");
                            let q = self.at(p);
                            k.burst(q, 16, rgb(0xff6b8b), 200., 3);
                            self.say = (1.8, k.tr("You come with us!", "Bạn đi cùng nhà mình nhé!").into());
                        }
                        Candle(_) => k.play("star"),
                        Flash => {
                            self.flash = 1.1;
                            k.play_v("gust", 0.5);
                            k.play_v("bump", 0.8);
                        }
                        Scared => {
                            k.play("hm");
                            self.say = (2.4, k.tr("Too dark! Quick, to the bed!", "Tối quá! Chạy về giường thôi!").into());
                        }
                        Win => {
                            k.play("win");
                            let q = self.at(self.s.bed);
                            k.burst(q, 30, rgb(0xff6b8b), 260., 3);
                        }
                    }
                }
            }
        }
        let n = self.s.trail.len();
        for i in 0..self.px.len() {
            let mut t = self.at(self.s.trail[n.saturating_sub(1 + i)]) + vec2(0., c * 0.28);
            if self.s.over {
                t = self.at(self.s.bed) + vec2([-1.1, -0.5, 0.2, 0.8, 0., 1.3][i], [0.3, 0.75, 0.2, 0.7, 1.1, 0.4][i]) * c * 0.62;
            }
            let v = t - self.px[i];
            let far = v.length() > c * 2.6;
            let go = if far { v } else { v.clamp_length_max(c / storm::STEP * 1.03 * k.dt) };
            self.px[i] += go;
            if go.x.abs() > 0.3 {
                self.fx[i] = go.x.signum();
            }
            if i == 0 {
                self.walk += if far { 0. } else { go.length() * 1.3 };
                self.mv = if go.length() > 0.2 { 0.1 } else { self.mv - k.dt };
            }
        }
        let want = if self.s.over { 1500. } else { self.s.light() * c };
        self.r += (want - self.r) * (k.dt * if self.s.over { 1.2 } else { 4. }).min(1.);
    }
    fn draw(&mut self, k: &mut K) {
        let s = &self.s;
        let c = self.c();
        let sc = c / 72.;
        if k.up {
            let h = self.s.h as f32 * c + 40.;
            look_at(k, self.px[0], Rect::new(0., 378. - h / 2., W, h), 390., (0.9, 1.3));
        } else {
            clear_background(rgb(0x3a3550));
        }
        draw_rectangle(0., 0., W, H, rgb(0x5a5170));
        let o = self.at((0, 0)) - vec2(c, c) / 2.;
        for y in 0..s.h {
            for x in 0..s.w {
                let (l, t) = (o.x + x as f32 * c, o.y + y as f32 * c);
                if s.free((x, y)) {
                    draw_rectangle(l, t, c + 0.6, c + 0.6, rgb(0xd9a066));
                    draw_line(l, t + c * 0.5, l + c, t + c * 0.5, 2., al(INK, 0.16));
                    draw_line(l, t, l + c, t, 2., al(INK, 0.16));
                    draw_line(l + if y % 2 == 0 { c * 0.3 } else { c * 0.7 }, t, l + if y % 2 == 0 { c * 0.3 } else { c * 0.7 }, t + c * 0.5, 2., al(INK, 0.13));
                    if (x + y * 3) % 5 == 0 {
                        ell(l + c / 2., t + c / 2., c * 0.36, c * 0.26, 0., al(rgb([0xe37f6b, 0x7aa6d9, 0x86b98a][(x + y) as usize % 3]), 0.6));
                    }
                }
            }
        }
        for y in 0..s.h {
            for x in 0..s.w {
                if !s.free((x, y)) {
                    let (l, t) = (o.x + x as f32 * c, o.y + y as f32 * c);
                    draw_rectangle(l - 0.5, t - c * 0.2, c + 1., c * 1.2, rgb(0x8fa9c9));
                    if s.free((x, y + 1)) {
                        draw_rectangle(l - 0.5, t + c * 0.42, c + 1., c * 0.58, rgb(0xb9cbe2));
                        draw_rectangle(l - 0.5, t + c * 0.9, c + 1., c * 0.1, rgb(0xfff3e0));
                        draw_line(l, t + c, l + c, t + c, 2.5, INK);
                        if (x * 5 + y) % 6 == 0 {
                            obox(l + c * 0.3, t + c * 0.5, c * 0.4, c * 0.3, 3., rgb(0xb77f4e));
                            rrect(l + c * 0.35, t + c * 0.55, c * 0.3, c * 0.2, 2., rgb(0xfff8e8));
                        }
                    }
                }
            }
        }
        // bed with the man and the woman
        let b = self.at(s.bed);
        ell(b.x, b.y, c * 0.47, c * 0.4, 0., INK);
        ell(b.x, b.y, c * 0.44, c * 0.37, 0., rgb(0x7fb8e6));
        ell(b.x, b.y, c * 0.33, c * 0.26, 0., rgb(0xa5d2f5));
        heart(b.x, b.y, c * 0.13, rgb(0xff8fa3));
        for p in &s.candles {
            let q = self.at(*p);
            let f = (k.t * 13. + q.x).sin() * 1.4;
            toon(q + vec2(c * 0.26, c * 0.1), sc, 1., 0., |p| {
                p.ell(0., 0., 15., 6., 0., rgb(0xd9a441));
                p.poly(&[(-6., -24.), (6., -24.), (6., -2.), (-6., -2.)], rgb(0xfff3e0));
                p.ell(f * 0.4, -33., 5., 9., 0., rgb(0xffb03a));
                p.d_ell(f * 0.4, -31., 2.6, 5., 0., rgb(0xfff3b0));
            });
        }
        for (id, p, got) in &s.lost {
            if !got {
                let mut l = look(k.t + *id as f32);
                l.sad = true;
                dog(self.at(*p) + vec2(0., c * 0.28), 1.05 * sc, if p.0 > s.me().0 { -1. } else { 1. }, *id, &l);
            }
        }
        if !s.kitten.1 {
            friend(self.at(s.kitten.0) + vec2(0., c * 0.28), 1.1 * sc, 1., 0, 0., false, k.t);
        }
        // the line behind Joy
        for i in (0..=s.order.len()).rev() {
            let mut l = look(k.t + i as f32 * 0.4);
            l.moving = self.mv > 0. && !s.over;
            l.walk = self.walk + i as f32 * 11.;
            l.happy = i > 0 || s.over;
            l.sleep = self.end > 1.2 && i != 0;
            let id = if i == 0 { JOY } else { s.order[i - 1] };
            if id == storm::KIT {
                friend(self.px[i], 1.05 * sc, self.fx[i], 0, self.walk, true, k.t);
            } else {
                dog(self.px[i], 1.05 * sc, self.fx[i], id, &l);
            }
        }
        // the dark: a hole of light around Joy
        let me = self.px[0] - vec2(0., c * 0.2);
        let day = (self.flash / 1.1).min(1.) * (0.6 + 0.4 * (k.t * 40.).sin().abs());
        let dark_a = if s.over { (0.95 - self.end * 0.4).max(0.15) } else { 0.965 * (1. - day * 0.8) };
        let night = Color::new(0.07, 0.07, 0.2, dark_a);
        let r = self.r * (1. + (k.t * 7.).sin() * 0.012);
        let v = |p: Vec2, a: f32| Vertex::new(p.x, p.y, 0., 0., 0., al(night, a));
        let n = 56u16;
        let mut vs = vec![];
        let mut ix = vec![];
        for i in 0..=n {
            let a = i as f32 / n as f32 * 6.28319;
            let u = vec2(a.cos(), a.sin());
            vs.extend([v(me + u * r * 0.62, 0.), v(me + u * r * 0.86, 0.45), v(me + u * r * 1.12, 1.), v(me + u * 2600., 1.)]);
            if i > 0 {
                let q = i * 4;
                for j in 0..3 {
                    ix.extend([q - 4 + j, q - 3 + j, q + j, q - 3 + j, q + j, q + 1 + j]);
                }
            }
        }
        draw_mesh(&Mesh { vertices: vs, indices: ix, texture: None });
        glow(me.x, me.y, r, r, Color::new(1., 0.85, 0.5, 0.16));
        if !s.over {
            for p in s.candles.iter().chain([&s.bed]) {
                let q = self.at(*p);
                glow(q.x, q.y - c * 0.1, c * 0.62, c * 0.62, Color::new(1., 0.8, 0.4, 0.42));
            }
            // they call from the dark
            for (j, p) in s.lost.iter().filter(|l| !l.2).map(|l| l.1).chain((!s.kitten.1).then_some(s.kitten.0)).enumerate() {
                let q = self.at(p);
                if (k.t * 0.22 + j as f32 * 0.21).fract() < 0.2 && q.distance(me) > r * 0.9 {
                    let kit = p == s.kitten.0;
                    k.otext(if kit { k.tr("meow…", "meo…") } else { k.tr("awooo…", "auuu…") }, q.x.clamp(k.seen().x + 60., k.seen().right() - 60.), (q.y - c * 0.3).clamp(k.seen().y + 30., k.seen().bottom() - 20.), 23., rgb(0xcfd6ff));
                }
            }
        }
        k.draw_parts();
        if self.say.0 > 0. {
            k.bubble(&self.say.1, me.x, me.y - c * 0.62, 27., CREAM);
        }
        k.frame();
        if !s.over {
            sign(k, self.at(s.bed), 0xa5d2f5, |q| heart(q.x, q.y, 10., rgb(0xff8fa3)));
            pad(k);
        }
        obox(14., 12., 236., 46., 18., CREAM);
        for i in 0..5 {
            let got = if i < 4 { s.lost[i].2 } else { s.kitten.1 };
            let x = 38. + i as f32 * 36.;
            if got { heart(x, 35., 12., if i < 4 { rgb(0xff5d6c) } else { rgb(0xffb03a) }) } else { ell(x, 35., 9., 9., 0., al(INK, 0.2)) }
        }
        toon(vec2(228., 48.), 0.8, 1., 0., |p| {
            p.poly(&[(-7., -22.), (7., -22.), (7., 0.), (-7., 0.)], rgb(0xfff3e0));
            p.ell(0., -30., 4.5, 8., 0., rgb(0xffb03a));
        });
        obox(14., 68., 236., 16., 7., rgb(0x5a4a5c));
        rrect(16., 70., 232. * s.courage.clamp(0., 1.), 12., 5., if s.courage > 0.3 { rgb(0xffd23f) } else { rgb(0xff8a5c) });
        let all = s.lost.iter().all(|l| l.2);
        let t = match s.n {
            _ if all => k.tr("Everybody is here. Back to bed!", "Đủ cả nhà rồi. Về giường thôi!"),
            0 if s.time < 9. => k.tr("Arrow keys, or hold the mouse or a finger. Find your family by their voices.", "Phím mũi tên, hoặc giữ chuột hay ngón tay. Tìm cả nhà theo tiếng gọi."),
            0 => k.tr("Courage gets smaller in the dark. Candles and the bed bring it back.", "Trong bóng tối, can đảm giảm dần. Nến và giường giúp hồi lại."),
            _ => "",
        };
        if !s.over {
            tip(k, t);
        } else {
            k.otext(k.tr("All together. Not afraid any more.", "Có nhau rồi. Không sợ nữa."), if k.up { k.w / 2. } else { 640. }, k.window().map_or(60., |w| w.1 + 60.), 42., rgb(0xffd23f));
        }
    }
}

// ------------------------------------------------------------- 7 choir
struct Choir {
    s: choir::Sim,
    pose: [f32; 5],
    miss: [f32; 5],
    beat: i32,
}
impl Choir {
    fn x(i: usize) -> f32 {
        let (w, _, up) = dim();
        w / 2. + (i as f32 - 2.) * if up { 139. } else { 196. }
    }
    /// Height of the rings.
    fn line() -> f32 {
        let (_, h, up) = dim();
        if up { h - 420. } else { 440. }
    }
    fn sing(&mut self, k: &mut K, i: usize) {
        let (p, good) = self.s.sing(i);
        k.play_v(howl_name(p), 0.85);
        self.pose[i] = 0.42;
        if good {
            k.burst(vec2(Choir::x(i), Choir::line()), 7, rgb(0xff6b8b), 170., 3);
        } else {
            self.miss[i] = 0.35;
        }
    }
}
impl Play for Choir {
    fn done(&self) -> Option<i32> {
        self.s.over.then(|| self.stars3().iter().filter(|q| **q).count() as i32)
    }
    fn stars3(&self) -> [bool; 3] {
        self.s.stars3()
    }
    fn update(&mut self, k: &mut K) {
        for i in 0..5 {
            self.pose[i] -= k.dt;
            self.miss[i] -= k.dt;
        }
        self.s.step(k.dt);
        let b = (self.s.time / self.s.beat) as i32;
        if b != self.beat {
            self.beat = b;
            k.play_v("click", if b % 4 == 0 { 0.1 } else { 0.05 });
        }
        if k.test.is_some() {
            for (t, l, st) in self.s.notes.clone() {
                if st == 0 && t <= self.s.time {
                    self.sing(k, l);
                }
            }
            return;
        }
        let alt = [KeyCode::D, KeyCode::F, KeyCode::Space, KeyCode::J, KeyCode::K];
        for i in 0..5 {
            if is_key_pressed(KEYS5[i]) || is_key_pressed(alt[i]) {
                self.sing(k, i);
            }
        }
        for i in 0..5 {
            // several fingers may tap at the same time
            let h = k.h;
            if k.tapped(Choir::x(i), h / 2. + 60., Choir::x(1) - Choir::x(0), h - 80.) {
                self.sing(k, i);
            }
        }
    }
    fn draw(&mut self, k: &mut K) {
        let s = &self.s;
        let up = k.up;
        let ly = Choir::line();
        // how much lower the roof and the dogs are than on the wide page
        let dy = ly - 440.;
        vgrad(0., 0., k.w, k.h, rgb(0x1d2558), rgb(0x7a63b8));
        for i in 0..70 {
            let a = 0.35 + 0.65 * ((k.t * 1.6 + i as f32 * 2.1).sin() * 0.5 + 0.5);
            ell(h01(i) * k.w, h01(i + 90) * (ly + 30.), 2., 2., 0., al(WHITE, a));
        }
        let (mx, my) = if up { (k.w - 1160., 80.) } else { (0., 0.) };
        glow(mx + 1060., my + 150., 230., 230., al(rgb(0xfff1b8), 0.4));
        ell(mx + 1060., my + 150., 78., 78., 0., rgb(0xfff1b8));
        for (x, y, r) in [(mx + 1036., my + 130., 13.), (mx + 1086., my + 172., 18.), (mx + 1074., my + 112., 9.)] {
            ell(x, y, r, r, 0., rgb(0xecd98f));
        }
        // the moon listens
        let e = (k.t * 0.3).fract() < 0.05;
        for x in [mx + 1042., mx + 1076.] {
            if e { draw_line(x - 6., my + 150., x + 6., my + 150., 3., INK) } else { ell(x, my + 150., 4.4, 5.6, 0., INK) }
        }
        let m: Vec<Vec2> = (0..9).map(|i| { let a = 0.5 + i as f32 / 8. * 2.14; vec2(mx + 1059. + a.cos() * 20., my + 160. + a.sin() * 14.) }).collect();
        stroke(&m, 1.6, INK);
        // the roof they sit on
        let e = if up { -60. } else { 60. };
        fill(&[vec2(e, dy + 610.), vec2(k.w - e, dy + 610.), vec2(k.w - e + 110., k.h + 40.), vec2(e - 110., k.h + 40.)], INK);
        fill(&[vec2(e + 4., dy + 615.), vec2(k.w - e - 4., dy + 615.), vec2(k.w - e + 106., k.h + 40.), vec2(e - 106., k.h + 40.)], rgb(0xb8563f));
        for r in 0..if up { 7 } else { 3 } {
            for i in 0..26 {
                let y = dy + 634. + r as f32 * 38.;
                let q = -20. + i as f32 * 52. + (r % 2) as f32 * 26.;
                ell(q, y, 27., 13., 0., al(rgb(0x7f3528), 0.5));
                ell(q, y - 4., 25., 11., 0., rgb(0xc96a50));
            }
        }
        let pal = [0x8fb8ff, 0xff9f8a, 0xffa6cf, 0x8fe3d2, 0xffdf7a];
        for i in 0..5 {
            let x = Choir::x(i);
            vgrad(x - 52., 90., 104., ly - 90., al(WHITE, 0.02), al(WHITE, 0.13));
            let on = self.pose[i] > 0.;
            let r = 37. + if on { 5. } else { 0. };
            ell(x, ly, r + 4., r + 4., 0., INK);
            ell(x, ly, r, r, 0., if self.miss[i] > 0. { rgb(0x9b93a8) } else if on { WHITE } else { al(rgb(pal[i]), 0.55) });
            ell(x, ly, r - 7., r - 7., 0., rgb(0x3d3a78));
            k.ctext(&(i + 1).to_string(), x, ly, 26., al(WHITE, 0.75));
        }
        let fall = (185. + s.n as f32 * 2.5) * if up { ly / 520. } else { 1. };
        for (t, l, st) in &s.notes {
            let y = ly - (t - s.time) * fall;
            if *st == 1 || !(40. ..ly + 70.).contains(&y) {
                continue;
            }
            let x = Choir::x(*l);
            let a = if *st == 2 { 0.35 } else { 1. };
            ell(x, y, 31.5, 31.5, 0., al(INK, a));
            ell(x, y, 28., 28., 0., al(rgb(pal[*l]), a));
            ell(x - 9., y - 11., 8., 5., -0.6, al(WHITE, 0.8 * a));
            toon(vec2(x - 3., y + 9.), 0.62, 1., 0., |p| {
                p.d_line(&[(8., 0.), (8., -30.), (20., -24.)], 2.6, INK);
                p.d_ell(1., 0., 8.5, 6.5, -0.3, INK);
            });
        }
        for (i, id) in choir::SING.iter().enumerate() {
            let x = Choir::x(i);
            let on = self.pose[i] > 0.;
            let mut l = look(k.t + i as f32 * 0.3);
            l.happy = on;
            l.fan = if *id == JENNY && on { 0.8 } else { 0. };
            let sw = (s.time / s.beat * 3.14159).sin() * 0.03;
            dog_tilt(vec2(x - if up { 2. } else { 8. }, dy + 622.), if up { 1.32 } else { 1.5 }, 1., *id, &l, if on { -0.3 } else { sw }, true);
            if on {
                k.otext(["Auuu", "Auu", "Auuu", "Auu", "Auuu"][i], x + 34., dy + 506. - (0.42 - self.pose[i]) * 50., 25., CREAM);
            }
        }
        k.draw_parts();
        let t = k.tr(s.name.0, s.name.1);
        let z = k.fit(t, 36., 700.);
        if up {
            let z = k.fit(t, 36., k.w - 40.);
            k.otext(t, k.w / 2., 88., z, rgb(0xffd23f));
        } else {
            k.otext(t, (k.tw(t, z) / 2. + 206.).max(420.), 40., z, rgb(0xffd23f));
        }
        obox(14., 14., 168., 44., 18., CREAM);
        heart(40., 36., 12., rgb(0xff5d6c));
        k.text(&format!("{} / {}", s.good, s.notes.len()), 62., 36., 27., INK);
        if s.row >= 5 {
            k.otext(&format!("{} {}", s.row, k.tr("in a row!", "nốt liền!")), if up { 330. } else { 106. }, if up { 38. } else { 86. }, 27., rgb(0x9be08a));
        }
        let (w, h) = (k.w, k.h);
        obox(14., h - 20., w - 28., 12., 5., rgb(0x3d3a78));
        rrect(16., h - 18., (w - 32.) * (s.time / s.end).min(1.), 8., 4., rgb(0xffd23f));
        if s.n == 0 && s.time < 6. {
            let t = k.tr("When a bubble reaches the ring, tap that dog. Keys 1 to 5, mouse or finger.", "Khi bong bóng chạm vòng tròn, bấm vào chú cún đó. Phím 1 đến 5, chuột hoặc ngón tay.");
            k.strip(t, w / 2., h - 44., 25., 1190., true);
        }
    }
}
