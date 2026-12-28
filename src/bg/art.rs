//! Pictures of The Beagle Game: the five dogs, the man and the woman, friends, rooms.
use super::*;
use crate::room::Solid;
use crate::kit::*;
use macroquad::prelude::*;

pub const SIZE: [f32; 5] = [1.3, 0.94, 1.1, 0.92, 0.68];
pub const COLLAR: [u32; 5] = [0x3d7fe0, 0xff7eb6, 0xf0503c, 0x2fb8a6, 0xffc93c];

#[derive(Clone, Copy)]
pub struct Look {
    pub walk: f32,
    pub moving: bool,
    pub freeze: f32,
    pub sleep: bool,
    pub sad: bool,
    pub happy: bool,
    /// 0 standing, 1 lying flat (sliding)
    pub slide: f32,
    /// speed of Jenny's tail, 0 to 1
    pub fan: f32,
    pub t: f32,
}
impl Look {
    pub fn new(t: f32) -> Look {
        Look { walk: 0., moving: false, freeze: 0., sleep: false, sad: false, happy: false, slide: 0., fan: 0., t }
    }
}
/// One of the five beagles, feet on `at`, looking right when fx = 1. All have the usual beagle colours.
pub fn dog(at: Vec2, scale: f32, fx: f32, id: usize, l: &Look) {
    dog_tilt(at, scale, fx, id, l, 0., true)
}
pub fn dog_tilt(at: Vec2, scale: f32, fx: f32, id: usize, l: &Look, rot: f32, shadow: bool) {
    let sc = SIZE[id] * scale;
    let (white, tan, black) = (rgb(0xfffaf0), [rgb(0xb8682f), rgb(0xd18a4a), rgb(0xc2743a), rgb(0xc97f42), rgb(0xd08646)][id], rgb(0x3a3038));
    let ear = dark(tan, 0.2);
    let c = rgb(COLLAR[id]);
    let baby = id == PUPPY;
    let big = id == SNOOPY;
    // calm steps, also for the small ones: at full speed about three a second
    let w = l.walk * 0.085 / SIZE[id].max(0.92);
    let up = 1. - l.slide.clamp(0., 1.);
    let bob = if l.moving { (0.5 - 0.5 * (w * 2.).cos()) * 2.4 * up } else { (l.t * 2.6 + id as f32).sin() * 0.7 };
    let wag = if l.freeze > 0. || l.sad { 0. } else { (l.t * if l.moving || l.happy { 17. } else { 9. } + id as f32 * 2.).sin() * 7. };
    if shadow {
        ell(at.x, at.y + 1., 27. * sc, 7. * sc, 0., al(INK, 0.22));
    }
    if l.sleep {
        let br = (l.t * 1.8 + id as f32 * 1.3).sin();
        toon(at, sc, fx, 0., |p| {
            p.limb(&[(-20., -8.), (-30., -5.), (-34., -10.)], 3.5, white);
            p.ell(-2., -12. - br * 0.6, 23., 12. + br * 0.8, 0., white);
            p.d_ell(-6., -17. - br, 15., 7., 0., black);
            p.ell(22., -10., 14., 11., 0.15, tan);
            p.ell(32., -5., 9., 6., 0., white);
            p.ell(14., -5., 6., 11., 0.5, ear);
            p.d_ell(39., -7., 3.8, 3., 0., INK);
            p.eye(26., -11., 3., true);
        });
        return;
    }
    let sq = 0.58 + 0.42 * up;
    let leg = |o: f32| if l.moving { ((w + o).sin() * 7. * up, ((w + o).cos() * 5.).max(0.) * up) } else { (0., 0.) };
    toon_sq(at, sc, fx, rot, sq, |p| {
        let q = |x: f32, o: f32, c: Color| {
            let (a, b) = leg(o);
            p.limb(&[(x, -14. - bob), (x + a, -4. - b)], if big { 5.4 } else if baby { 5. } else { 4.5 }, c);
        };
        // tail: white tip; Jenny's turns like a fan
        if id == JENNY && l.fan > 0.12 {
            p.limb(&[(-21., -25. - bob), (-29., -38. - bob), (-30., -56. - bob)], 3.4, white);
            p.d_line(&[(-21., -25. - bob), (-28., -36. - bob)], 3.2, black);
            p.d_ell(-30., -57. - bob, 34., 8., 0., al(WHITE, 0.4 * l.fan));
            for i in 0..3 {
                let a = l.t * (10. + 30. * l.fan) + i as f32 * 2.0944;
                let (x, y) = (a.cos() * 17., a.sin() * 3.4);
                p.ell(-30. + x, -57. - bob + y, 5. + 11. * a.cos().abs(), 4., 0., if i == 0 { rgb(0xe9d8c4) } else { white });
            }
            p.ell(-30., -57. - bob, 4., 4., 0., tan);
        } else {
            let ty = if l.sad { -14. } else { -48. };
            let mid = -32. - bob + if l.sad { 14. } else { 0. };
            p.limb(&[(-21., -24. - bob), (-29., mid), (-31. + wag, ty - bob)], 3.6, white);
            p.d_line(&[(-21., -24. - bob), (-28.5, mid)], 3.4, black);
        }
        q(-9., 3.1, dark(white, 0.12));
        q(15., 0.2, dark(white, 0.12));
        p.ell(-2., -21. - bob, 23., 12.5, -0.04, white);
        if big {
            p.ell(12., -23. - bob, 13., 13.5, 0., white);
        }
        q(-15., 0., white);
        q(9., 3.3, white);
        p.d_ell(-18., -23. - bob, 8., 8., 0., tan);
        let sad = [(18., 9.5), (13., 7.5), (16.5, 8.5), (15., 9.), (14., 8.)][id];
        p.d_ell(-6., -27. - bob, sad.0, sad.1, -0.06, black);
        if id == WINNIE {
            p.d_ell(3., -20. - bob, 5., 4., 0.3, tan);
        }
        // head
        let hs = if baby { 1.24 } else { 1. };
        let hy = -39. - bob * 1.4 + if l.sad { 7. } else { 0. } - if big { 3. } else { 0. };
        let hx = if baby { -2. } else { 0. };
        p.ell(20. + hx, hy, 16. * hs, 14. * hs, 0.05, tan);
        p.ell(32. + hx, hy + 6., 10. * hs, 7.5 * hs, 0.1, white);
        let bl = [3.4, 2., 5., 3., 4.][id];
        p.d_poly(&[(27. - bl, hy - 13. * hs), (28. + bl * 0.4, hy - 12. * hs), (32., hy + 2.), (26., hy + 2.)], white);
        p.d_ell(41. * hs.min(1.1) + hx, hy + 3., 4.4, 3.6, 0.1, INK);
        p.d_line(&[(38. + hx, hy + 9.), (33. + hx, hy + 11.5), (29. + hx, hy + 10.)], 1.1, INK);
        if l.happy || (id == WINNIE && !l.sad && (l.t * 0.4).fract() < 0.3) || (baby && l.moving) {
            p.d_ell(34. + hx, hy + 13.5, 3.4, 4.8, 0.2, rgb(0xff8fa3));
        }
        let ew = if l.moving { (w * 2.).sin() * 0.18 } else { 0. };
        p.ell(10. + hx, hy + 6., 6.8 * hs, 14. * hs, 0.22 + ew, ear);
        let (ex, ey) = (26. + hx, hy - 2.);
        let er = if baby { 3.8 } else { 3. };
        if l.freeze > 0. {
            for x in [ex - 1., ex + 7.] {
                p.d_ell(x, ey - 1., 5., 6., 0., INK);
                p.d_ell(x, ey - 1., 3.6, 4.6, 0., WHITE);
                p.d_ell(x + 0.6, ey - 0.6, 1.5, 1.7, 0., INK);
            }
        } else if l.sad {
            p.eye(ex, ey, er, false);
            p.d_line(&[(ex - 4., ey - 5.), (ex + 3., ey - 8.)], 1.2, INK);
        } else if l.happy {
            p.d_line(&[(ex - 4., ey + 1.), (ex, ey - 3.), (ex + 4., ey + 1.)], 1.5, INK);
        } else {
            p.eye(ex, ey, er, (l.t * 0.37 + id as f32 * 0.21).fract() < 0.03);
        }
        match id {
            JOY if !l.happy => {
                p.d_line(&[(ex - 3., ey - 3.), (ex - 6., ey - 6.)], 1., INK);
                p.d_line(&[(ex - 1., ey - 4.), (ex - 3., ey - 8.)], 1., INK);
                p.d_ell(ex - 4., ey + 7., 3.6, 2.2, 0., rgb(0xffa9a0));
            }
            SNOOPY if !l.happy => p.d_line(&[(ex - 5., ey - 6.5), (ex + 4., ey - 5.)], 1.9, INK),
            _ => {}
        }
        // collar with a tag
        p.d_line(&[(5., -29. - bob), (13., -23.5 - bob), (20., -23.5 - bob)], 2.9, c);
        if id == JOY {
            p.d_ell(13., -19.5 - bob, 2.6, 2.6, 0., rgb(0xff4f7b));
            p.d_ell(16.6, -19.5 - bob, 2.6, 2.6, 0., rgb(0xff4f7b));
            p.d_poly(&[(10.8, -18.5 - bob), (18.8, -18.5 - bob), (14.8, -13.5 - bob)], rgb(0xff4f7b));
        } else {
            p.d_ell(15., -19.5 - bob, 3.4, 3.4, 0., rgb(0xffe07a));
        }
    });
    if l.freeze > 0. {
        let g = ease_back((l.freeze * 6. - id as f32 * 0.35).clamp(0., 1.));
        if g > 0.05 {
            disguise(at + vec2(fx * 19. * sc, -48. * sc), sc, g, fx, id);
        }
    }
}

const SKIN: [u32; 2] = [0xf2c199, 0xd9a072];
/// Clothes: 0 Vietnam (ao dai), 1 India (kurta or sari).
#[derive(Clone, Copy, PartialEq)]
pub enum Tool {
    None,
    Broom,
    Pan,
}
#[derive(Clone, Copy)]
pub struct Pose {
    pub fx: f32,
    pub back: bool,
    pub walk: bool,
    pub tool: Tool,
    pub smile: bool,
    pub sit: bool,
    pub hat: bool,
    /// eyes shut
    pub nap: bool,
    pub t: f32,
}
impl Pose {
    pub fn new(t: f32) -> Pose {
        Pose { fx: 1., back: false, walk: false, tool: Tool::None, smile: true, sit: false, hat: false, nap: false, t }
    }
}
fn cloth(woman: bool, india: bool) -> (Color, Color) {
    match (woman, india) {
        (true, false) => (rgb(0xf27fa5), rgb(0xffffff)),
        (true, true) => (rgb(0x9b3fa8), rgb(0xffc94a)),
        (false, false) => (rgb(0x2f6fb0), rgb(0xffffff)),
        (false, true) => (rgb(0xf0953a), rgb(0xfff3dd)),
    }
}
fn face(p: &Pen, x: f32, y: f32, woman: bool, india: bool, back: bool, smile: bool, eyes: u8, t: f32) {
    let skin = rgb(SKIN[india as usize]);
    let hair = rgb(0x2a2028);
    if woman {
        if india {
            p.ell(x - 15., y + 2., 9., 9., 0., hair);
        } else {
            p.poly(&[(x - 18., y - 6.), (x + 12., y - 6.), (x + 10., y + 38.), (x - 17., y + 38.)], hair);
        }
    }
    p.ell(x, y, 17., 18.5, 0., if back { hair } else { skin });
    if back {
        p.ell(x, y - 4., 18.5, 17., 0., hair);
        if woman && india {
            p.ell(x, y + 2., 9., 9., 0., dark(hair, 0.4));
            for i in 0..5 {
                p.d_ell(x - 8. + i as f32 * 4., y - 7. + (i as f32 - 2.).abs() * 1.6, 2., 2., 0., rgb(0xfff8e8));
            }
        }
        if woman && !india {
            p.poly(&[(x - 17., y - 2.), (x + 17., y - 2.), (x + 13., y + 36.), (x - 13., y + 36.)], hair);
        }
        return;
    }
    p.ell(x - 3., y - 12., 17., 9.5, -0.12, hair);
    p.ell(x - 14., y - 5., 5., 9., 0.1, hair);
    if !woman {
        p.ell(x + 7., y - 16., 9., 5., 0.2, hair);
    }
    for (i, e) in [2., 12.].iter().enumerate() {
        match eyes {
            0 => p.eye(x + e, y, 2.7, (t * 0.3).fract() < 0.03),
            1 => p.eye(x + e, y + 1., 3.4, true),
            2 => {
                if i == 0 {
                    p.eye(x + e, y + 1., 3.4, true)
                } else {
                    p.d_ell(x + e, y, 3.6, 2.4, 0., INK);
                    p.d_ell(x + e, y, 2.4, 1.4, 0., WHITE);
                }
            }
            _ => {
                p.d_ell(x + e, y - 1., 5.2, 6., 0., INK);
                p.d_ell(x + e, y - 1., 4., 4.8, 0., WHITE);
                p.d_ell(x + e + (t * 3.).sin() * 1.6, y - 0.5, 1.9, 2.3, 0., INK);
            }
        }
        p.d_line(&[(x + e - 3.5, y - 7.), (x + e + 3., y - 7.5)], 1.2, hair);
    }
    p.d_ell(x - 3., y + 6.5, 4., 2.4, 0., rgb(0xf79a86));
    p.d_ell(x + 14., y + 6.5, 3., 2.4, 0., rgb(0xf79a86));
    if smile {
        p.d_line(&[(x + 2., y + 8.), (x + 7., y + 11.), (x + 12., y + 8.)], 1.4, INK);
    } else {
        p.d_ell(x + 7., y + 10., 2.6, 3., 0., rgb(0x9b3a3a));
    }
    if woman {
        p.d_ell(x + 7., y + 8.5, 3., 1.3, 0., rgb(0xe0526b));
        if india {
            p.d_ell(x + 7., y - 8., 1.8, 1.8, 0., rgb(0xe03040));
            p.d_ell(x - 11., y + 9., 2., 2.6, 0., rgb(0xffd23f));
        } else {
            p.d_ell(x - 13., y - 12., 4., 4., 0., rgb(0xffd23f));
        }
    }
}
/// The man or the woman (about 30), feet on `at`.
pub fn person(at: Vec2, sc: f32, woman: bool, india: bool, o: &Pose) {
    let (c, trim) = cloth(woman, india);
    let skin = rgb(SKIN[india as usize]);
    let s = if o.walk { (o.t * 8.).sin() } else { 0. };
    let at0 = at;
    let at = if o.sit { at + vec2(0., 27. * sc) } else { at };
    ell(at0.x, at0.y + 2., 30. * sc, 8. * sc, 0., al(INK, 0.25));
    toon(at, sc, o.fx, s * 0.02, |p| {
        if o.tool == Tool::Broom {
            let b = (o.t * 6.).sin() * 5.;
            p.limb(&[(20., -72.), (42. + b, -10.)], 2.2, rgb(0xc98d52));
            p.poly(&[(36. + b, -16.), (49. + b, -12.), (57. + b, 4.), (30. + b, 4.)], rgb(0xf2d06b));
        }
        let k = if woman && india { c } else { trim };
        if o.sit {
            // legs crossed on the floor
            p.limb(&[(-20., -32.), (6., -29.)], 7.5, k);
            p.limb(&[(22., -32.), (-4., -28.)], 7.5, k);
        } else {
            p.limb(&[(-7. + s * 5., -34.), (-8. + s * 8., -4.)], 6.5, k);
            p.limb(&[(8. - s * 5., -34.), (9. - s * 8., -4.)], 6.5, k);
            p.ell(-6. + s * 8., 0., 8., 4., 0., rgb(0x6b4a3a));
            p.ell(12. - s * 8., 0., 8., 4., 0., rgb(0x6b4a3a));
        }
        let hem = if o.sit { -36. } else if woman && india { -5. } else if woman { -10. } else if india { -24. } else { -20. };
        let wd = if woman && india { 23. } else { 18. };
        p.poly(&[(-13., -80.), (14., -80.), (wd + 1., hem), (-wd, hem)], c);
        if woman && india {
            p.d_poly(&[(-13., -80.), (-5., -80.), (15., -46.), (14., -34.), (4., -40.)], rgb(0xf26fae));
            p.d_line(&[(-9., -80.), (15., -44.)], 1.6, trim);
            p.d_line(&[(-wd + 1., hem - 3.), (wd, hem - 3.)], 2.4, trim);
        } else if woman {
            p.d_poly(&[(8., -46.), (12., -46.), (19., hem), (13., hem)], trim);
            for (x, y) in [(-6., -62.), (0., -52.), (-4., -34.), (4., -24.)] {
                p.d_ell(x, y, 2.4, 2.4, 0., rgb(0xffe6ee));
            }
        } else if india {
            p.d_poly(&[(-13., -80.), (-2., -80.), (-4., -46.), (-16., -46.)], rgb(0x7b3b2c));
            p.d_poly(&[(14., -80.), (4., -80.), (6., -46.), (17., -46.)], rgb(0x7b3b2c));
            p.d_line(&[(1., -78.), (1., -52.)], 1.3, trim);
        } else {
            p.d_line(&[(2., -78.), (9., -66.), (10., -50.)], 1.4, trim);
            for (x, y) in [(-7., -60.), (4., -40.)] {
                p.d_ell(x, y, 3.4, 3.4, 0., mix(c, WHITE, 0.3));
            }
        }
        p.limb(&[(0., -84.), (0., -80.)], 5., if o.back { rgb(0x2a2028) } else { skin });
        let hd = -101. + s.abs() + if o.nap { (o.t * 1.5).sin() + 2. } else { 0. };
        face(p, 0., hd, woman, india, o.back, o.smile, if o.nap { 1 } else if o.smile { 0 } else { 3 }, o.t);
        if o.hat {
            p.poly(&[(-31., hd - 8.), (31., hd - 8.), (0., hd - 34.)], rgb(0xf5e2ad));
            p.d_line(&[(-18., hd - 14.), (18., hd - 14.)], 1., rgb(0xd1b06a));
        }
        // arms
        let hand = match o.tool {
            Tool::Broom => (24., -58.),
            Tool::Pan => (24., -52. + (o.t * 7.).sin() * 3.),
            _ => (18. + s * 5., -44.),
        };
        p.limb(&[(9., -74.), (17., -62.), hand], 5.4, if woman && india { rgb(0xf26fae) } else { c });
        p.ell(hand.0 + 2., hand.1 + 2., 5., 5., 0., skin);
        if o.tool == Tool::Pan {
            p.limb(&[(hand.0 + 4., hand.1), (hand.0 + 14., hand.1 - 2.)], 2., rgb(0x54505c));
            p.ell(hand.0 + 26., hand.1 - 3., 14., 5., 0., rgb(0x54505c));
            p.d_ell(hand.0 + 26., hand.1 - 5., 9., 2.6, 0., rgb(0xffd23f));
        }
        p.limb(&[(-10., -74.), (-17., -58.), (-15. - s * 5., -44.)], 5.4, if woman && india { rgb(0xf26fae) } else { c });
        p.ell(-15. - s * 5., -40., 5., 5., 0., skin);
    });
}
/// Somebody in bed: state 0 asleep, 1 half awake, 2 sitting up.
pub fn sleeper(x: f32, woman: bool, india: bool, state: u8, f: f32, t: f32) {
    let (c, _) = cloth(woman, india);
    let br = if state == 0 { (t * 1.6).sin() } else { 0. };
    ell(x, 250., 122., 13., 0., al(INK, 0.25));
    let wood = rgb(0xa86f43);
    obox(x - 112., 142., 18., 106., 7., wood);
    obox(x + 96., 172., 16., 76., 7., wood);
    obox(x - 96., 206., 194., 28., 6., wood);
    obox(x - 94., 188., 190., 22., 9., rgb(0xfff8ea));
    toon(vec2(x - 60., 180.), 1., 1., 0., |p| p.ell(0., 0., 31., 13., 0., WHITE));
    if state < 2 {
        toon(vec2(x - 58., 172. - state as f32 * f * 5.), 1.05, 1., if state == 0 { -0.35 } else { -0.18 }, |p| {
            face(p, 0., 0., woman, india, false, true, 1 + state, t);
            if br > 0.2 {
                p.d_ell(7., 10., 2. + br * 1.6, 2. + br * 1.6, 0., INK);
            }
        });
    } else {
        toon(vec2(x - 40., 196.), 1.1, 1., 0., |p| {
            p.poly(&[(-17., -46.), (17., -46.), (22., 2.), (-22., 2.)], c);
            p.limb(&[(-13., -40.), (-26., -20.), (-20., -6.)], 5.4, c);
            p.limb(&[(13., -40.), (26., -20.), (22., -6.)], 5.4, c);
            face(p, 0., -64., woman, india, false, false, 3, t);
        });
    }
    let bc = if woman { rgb(0x8fc7e8) } else { rgb(0xf0b65c) };
    toon(vec2(x + 26., 196.), 1., 1., 0., |p| {
        p.ell(-6., -8. - br, 68., 22. + br * 1.5, 0.04, bc);
        p.poly(&[(-72., -8.), (70., -10.), (74., 26.), (-70., 26.)], bc);
        for i in 0..5 {
            for j in 0..2 {
                p.d_ell(-52. + i as f32 * 26., 0. + j as f32 * 15., 4.4, 4.4, 0., mix(bc, WHITE, 0.55));
            }
        }
    });
}
pub fn tv(x: f32, t: f32, advert: bool) {
    obox(x - 66., 62., 132., 84., 9., rgb(0x3c3845));
    let c = if advert { rgb(0xb9b2c4) } else { mix(rgb(0x7fd0f5), rgb(0xffe07a), (t * 2.).sin() * 0.5 + 0.5) };
    rrect(x - 58., 70., 116., 68., 5., c);
    if advert {
        for i in 0..3 {
            rrect(x - 40., 82. + i as f32 * 16., 80. - i as f32 * 18., 8., 4., al(INK, 0.35));
        }
    } else {
        rrect(x - 58., 112., 116., 26., 5., rgb(0x6cc070));
        ell(x + (t * 0.7).sin() * 34., 110. - (t * 5.).sin().abs() * 16., 8., 8., 0., WHITE);
    }
}

/// The lonely friends: 0 kitten, 1 street puppy, 2 duckling, 3 turtle, 4 baby goat.
pub fn friend(at: Vec2, sc: f32, fx: f32, kind: u8, walk: f32, happy: bool, t: f32) {
    let shiver = if happy { 0. } else { (t * 34.).sin() * 1. };
    let at = at + vec2(shiver, 0.);
    let w = (walk * 0.16).sin();
    ell(at.x, at.y + 1., 20. * sc, 5.5 * sc, 0., al(INK, 0.2));
    let eye = |p: &Pen, x: f32, y: f32| {
        if happy {
            p.d_line(&[(x - 3., y + 1.), (x, y - 2.), (x + 3., y + 1.)], 1.4, INK)
        } else {
            p.eye(x, y, 3., (t * 0.4).fract() < 0.04)
        }
    };
    toon(at, sc, fx, 0., |p| match kind {
        0 => {
            let c = rgb(0xf5a552);
            p.limb(&[(-13., -10.), (-23., -16.), (-21., -30.)], 3., c);
            for (x, s) in [(-9., 1.), (7., -1.)] {
                p.limb(&[(x, -9.), (x + w * 5. * s, -2.)], 3.4, c);
            }
            p.ell(-1., -13., 14., 9., 0., c);
            p.d_line(&[(-7., -20.), (-7., -14.)], 1.4, dark(c, 0.3));
            p.d_line(&[(-1., -21.), (-1., -15.)], 1.4, dark(c, 0.3));
            p.poly(&[(5., -31.), (7., -42.), (14., -35.)], c);
            p.poly(&[(17., -35.), (23., -42.), (24., -30.)], c);
            p.ell(14., -26., 12., 11., 0., c);
            p.d_ell(18., -22., 6., 4., 0., CREAM);
            p.d_ell(20., -24., 1.8, 1.4, 0., rgb(0xe0526b));
            eye(p, 11., -28.);
            eye(p, 20., -29.);
        }
        1 => {
            let c = rgb(0xe0c08c);
            p.limb(&[(-15., -14.), (-23., if happy { -28. } else { -8. })], 3., c);
            for (x, s) in [(-10., 1.), (8., -1.)] {
                p.limb(&[(x, -10.), (x + w * 5. * s, -2.)], 3.6, c);
            }
            p.ell(-1., -15., 15., 9., 0., c);
            p.ell(15., -28., 12., 11., 0., c);
            p.poly(&[(6., -36.), (2., -26.), (11., -30.)], dark(c, 0.3));
            p.ell(23., -24., 7., 5., 0., mix(c, WHITE, 0.4));
            p.d_ell(28., -26., 2.8, 2.2, 0., INK);
            eye(p, 18., -31.);
        }
        2 => {
            let c = rgb(0xffdc4a);
            p.limb(&[(-3. + w * 3., -6.), (-3. + w * 5., 0.)], 1.8, rgb(0xf08a3c));
            p.limb(&[(4. - w * 3., -6.), (4. - w * 5., 0.)], 1.8, rgb(0xf08a3c));
            p.ell(-2., -13., 14., 10., -0.1, c);
            p.poly(&[(-13., -17.), (-21., -22.), (-13., -9.)], c);
            p.ell(9., -26., 9.5, 9., 0., c);
            p.ell(19., -25., 5.5, 3., 0., rgb(0xf08a3c));
            p.d_ell(-3., -13., 7., 5., 0.2, dark(c, 0.14));
            eye(p, 11., -28.);
        }
        3 => {
            let g = rgb(0x8cc26a);
            for (x, s) in [(-11., 1.), (10., -1.)] {
                p.ell(x + w * 3. * s, -3., 5., 4., 0., g);
            }
            p.limb(&[(12., -9.), (20., -15.)], 4., g);
            p.ell(23., -18., 8., 7., 0., g);
            p.ell(-1., -11., 17., 12., 0., rgb(0x9a7446));
            p.d_ell(-7., -14., 5., 4., 0., rgb(0xc29a62));
            p.d_ell(4., -15., 5., 4., 0., rgb(0xc29a62));
            p.d_ell(-1., -7., 5., 3., 0., rgb(0xc29a62));
            eye(p, 25., -20.);
        }
        _ => {
            let c = rgb(0xf6f0e6);
            for (x, s) in [(-10., 1.), (8., -1.)] {
                p.limb(&[(x, -12.), (x + w * 5. * s, -2.)], 2.8, c);
            }
            p.ell(-1., -18., 15., 9.5, 0., c);
            p.d_ell(-6., -21., 6., 5., 0., rgb(0xb98d5c));
            p.limb(&[(10., -34.), (6., -43.)], 2., rgb(0xb7a58c));
            p.limb(&[(16., -35.), (15., -44.)], 2., rgb(0xb7a58c));
            p.ell(4., -30., 7., 3.4, 0.4, c);
            p.ell(16., -29., 11., 9., 0.25, c);
            p.d_ell(25., -25., 2.4, 1.8, 0., rgb(0xe59a9a));
            eye(p, 17., -31.);
        }
    });
}
pub fn chick(at: Vec2, sc: f32, happy: bool, t: f32) {
    let hop = if happy { (t * 7.).sin().abs() * 4. } else { 0. };
    toon(at - vec2(0., hop), sc, 1., 0., |p| {
        p.ell(0., -10., 11., 10., 0., rgb(0x8fd0f0));
        p.d_ell(0., -6., 7., 5., 0., CREAM);
        let f = if happy { 0. } else { (t * 14.).sin() * 0.5 };
        p.ell(-10., -11., 4., 7., 0.5 + f, rgb(0x6cb4dc));
        p.ell(10., -11., 4., 7., -0.5 - f, rgb(0x6cb4dc));
        p.limb(&[(0., -20.), (-2., -25.)], 1.4, rgb(0x6cb4dc));
        p.eye(-4., -13., 2.4, false);
        p.eye(5., -13., 2.4, false);
        p.poly(&[(-2.5, -10.), (3.5, -10.), (0.5, if happy { -6. } else { -4. })], rgb(0xffb03a));
    });
}
pub fn crow(at: Vec2, fx: f32, t: f32, loot: bool) {
    ell(at.x, at.y + 30., 20., 6., 0., al(INK, 0.18));
    let f = (t * 11.).sin();
    toon(at, 1.1, fx, 0., |p| {
        let c = rgb(0x4a4660);
        p.poly(&[(-14., -2.), (-32., -8.), (-31., 4.)], c);
        p.ell(0., 0., 18., 11., 0.05, c);
        p.ell(16., -9., 10., 9., 0., c);
        p.poly(&[(24., -11.), (39., -6.), (24., -4.)], rgb(0xffb03a));
        p.poly(&[(-9., -4.), (9., -4.), (-4., -4. - 27. * f), (-16., -3. - 20. * f)], mix(c, WHITE, 0.14));
        p.eye(18., -11., 3., false);
        if loot {
            p.poly(&[(30., -3.), (46., -3.), (38., 9.)], rgb(0xffe2a0));
        }
    });
}
pub fn monkey(at: Vec2, fx: f32, walk: f32, loot: bool) {
    ell(at.x, at.y + 2., 20., 6., 0., al(INK, 0.2));
    let w = (walk * 0.12).sin();
    toon(at - vec2(0., (walk * 0.12).cos().abs() * 7.), 1., fx, 0., |p| {
        let c = rgb(0x9a6a45);
        p.limb(&[(-12., -14.), (-27., -20.), (-30., -36.), (-22., -42.)], 3., c);
        p.limb(&[(-7., -12.), (-9. + w * 8., -2.)], 4.2, c);
        p.limb(&[(6., -12.), (8. - w * 8., -2.)], 4.2, c);
        p.ell(-1., -20., 14., 13., 0., c);
        p.limb(&[(8., -24.), (20., -16. + w * 5.)], 3.8, c);
        p.ell(-3., -42., 5.5, 6., 0., rgb(0xf0c79a));
        p.ell(8., -42., 14., 13., 0., c);
        p.d_ell(11., -40., 10., 9., 0., rgb(0xf0c79a));
        p.eye(8., -43., 2.6, false);
        p.eye(16., -43., 2.6, false);
        p.d_line(&[(8., -36.), (12., -34.), (17., -37.)], 1.4, INK);
        if loot {
            p.limb(&[(20., -20.), (30., -30.), (28., -38.)], 4., rgb(0xffe04a));
        }
    });
}
pub fn goose(at: Vec2, fx: f32, walk: f32, angry: bool) {
    ell(at.x, at.y + 2., 22., 6., 0., al(INK, 0.2));
    let w = (walk * 0.18).sin();
    toon(at, 1.12, fx, w * 0.06, |p| {
        p.limb(&[(-4. + w * 3., -9.), (-4. + w * 6., 0.)], 2., rgb(0xf08a3c));
        p.limb(&[(5. - w * 3., -9.), (5. - w * 6., 0.)], 2., rgb(0xf08a3c));
        p.poly(&[(-18., -24.), (-31., -30.), (-19., -13.)], WHITE);
        p.ell(-2., -19., 20., 13., 0., WHITE);
        p.limb(&[(12., -24.), (17., -40.), (17., -50.)], 5.4, WHITE);
        p.ell(19., -53., 8.5, 7.5, 0., WHITE);
        p.poly(&[(25., -56.), (39., -52.), (25., -48.)], rgb(0xf08a3c));
        p.d_ell(-6., -19., 10., 7., 0.1, rgb(0xdfe6ee));
        p.eye(20., -55., 2.4, false);
        if angry {
            p.d_line(&[(16., -60.), (24., -57.)], 1.8, INK);
        }
    });
}
pub fn bee(at: Vec2, fx: f32, t: f32) {
    let f = (t * 40.).sin();
    toon(at, 1.15, fx, 0., |p| {
        p.ell(-3., -13., 7., 9. + f * 2., -0.4, rgb(0xe4f5ff));
        p.ell(5., -13., 6., 8. - f * 2., 0.3, rgb(0xe4f5ff));
        p.ell(0., 0., 15., 11., 0., rgb(0xffcf3a));
        p.d_line(&[(-5., -8.), (-5., 8.)], 2., INK);
        p.d_line(&[(2., -9.), (2., 9.)], 2., INK);
        p.eye(9., -2., 2.4, false);
        p.d_line(&[(7., 4.), (10., 5.5), (13., 3.5)], 1.1, INK);
    });
}
pub fn biscuit(at: Vec2, sc: f32) {
    toon(at, sc, 1., -0.3, |p| {
        for (x, y) in [(-9., -4.), (-9., 4.), (9., -4.), (9., 4.)] {
            p.ell(x, y, 5., 5., 0., rgb(0xf2b866));
        }
        p.limb(&[(-8., 0.), (8., 0.)], 4., rgb(0xf2b866));
        p.d_line(&[(-5., -2.), (3., -2.)], 1.2, rgb(0xffdf9e));
    });
}
pub fn tree(x: f32, y: f32, sc: f32, i: i32) {
    ell(x, y, 60. * sc, 12. * sc, 0., al(INK, 0.18));
    toon(vec2(x, y), sc, 1., 0., |p| {
        p.poly(&[(-11., -70.), (11., -70.), (17., 0.), (-17., 0.)], rgb(0x9b6b45));
        let g = [rgb(0x63b56b), rgb(0x55a764), rgb(0x79c26a)][(i.rem_euclid(3)) as usize];
        for (a, b, r) in [(-34., -92., 34.), (32., -96., 36.), (0., -130., 42.), (0., -88., 34.)] {
            p.ell(a, b, r, r * 0.86, 0., g);
        }
        for q in 0..5 {
            p.d_ell(-40. + h01(i * 9 + q) * 80., -140. + h01(i * 7 + q + 3) * 60., 9., 5., 0.3, mix(g, WHITE, 0.2));
        }
    });
}
/// Sky colours of the four times of day (top, bottom).
pub fn sky(time: u8) -> (Color, Color) {
    match time {
        0 => (rgb(0x9fd8f5), rgb(0xffe9c2)),
        1 => (rgb(0x6cc3f2), rgb(0xd3f1ff)),
        2 => (rgb(0xf08a6b), rgb(0xffd58f)),
        _ => (rgb(0x1f2a5a), rgb(0x56559f)),
    }
}
fn window(x: f32, time: u8, t: f32) {
    obox(x - 62., 34., 124., 118., 8., rgb(0xfff3e0));
    let (a, b) = sky(time);
    vgrad(x - 52., 44., 104., 98., a, b);
    if time == 3 {
        ell(x + 18., 76., 16., 16., 0., rgb(0xfff1b8));
        for q in 0..6 {
            let a = 0.4 + 0.6 * ((t * 2. + q as f32 * 1.7).sin() * 0.5 + 0.5);
            ell(x - 44. + h01(q) * 88., 50. + h01(q + 40) * 84., 1.8, 1.8, 0., al(WHITE, a));
        }
    } else {
        ell(x - 20., if time == 1 { 66. } else { 100. }, 13., 13., 0., rgb(0xfff3b0));
        ell(x + 18., 84., 20., 7., 0., al(WHITE, 0.8));
        ell(x, 146., 44., 16., 0., rgb(0x6cb56a));
        draw_rectangle(x - 52., 142., 104., 10., rgb(0xfff3e0));
    }
    draw_rectangle(x - 3., 44., 6., 98., rgb(0xfff3e0));
    draw_rectangle(x - 52., 90., 104., 6., rgb(0xfff3e0));
}
pub fn room(room: u8, time: u8, keep: &[f32], cook: &[f32], t: f32) {
    let clear = |x: f32, d: f32| keep.iter().all(|k| (x - k).abs() > d);
    if room == 3 {
        // courtyard: sky, wall with a gate, trees, tiles
        let (a, b) = sky(time);
        vgrad(0., 0., W, 200., a, b);
        for i in 0..6 {
            tree(90. + i as f32 * 225., 178., 0.95 + h01(i) * 0.3, i);
        }
        obox(-10., 128., W + 20., 70., 4., rgb(0xf3cf8e));
        obox(-10., 118., W + 20., 16., 4., rgb(0xc9694a));
        for i in 0..32 {
            ell(20. + i as f32 * 41., 164., 11., 16., 0., al(rgb(0xb98d5c), 0.55));
        }
        draw_rectangle(0., 200., W, H - 200., rgb(0xd98f6c));
        for j in 0..9 {
            for i in 0..17 {
                let c = if (i + j) % 2 == 0 { al(WHITE, 0.09) } else { al(INK, 0.05) };
                draw_rectangle(i as f32 * 80. - 20., 204. + j as f32 * 60., 78., 58., c);
            }
        }
        return;
    }
    let wall = rgb([0x8fc3c9, 0xf3d08e, 0xc9b2dd][room as usize]);
    let floor = rgb([0xd9a066, 0xe9dcc6, 0xc99a7a][room as usize]);
    draw_rectangle(0., 0., W, 200., wall);
    for i in 0..27 {
        let x = i as f32 * 50. - 10.;
        match room {
            0 => draw_rectangle(x, 0., 20., 200., al(WHITE, 0.09)),
            1 => {
                draw_line(x, 0., x, 200., 2., al(WHITE, 0.35));
                if i < 5 {
                    draw_line(0., i as f32 * 44., W, i as f32 * 44., 2., al(WHITE, 0.35));
                }
            }
            _ => {
                for j in 0..4 {
                    ell(x + if j % 2 == 0 { 0. } else { 25. }, 22. + j as f32 * 48., 5., 5., 0., al(WHITE, 0.24));
                }
            }
        }
    }
    draw_rectangle(0., 184., W, 18., rgb(0xfff3e0));
    draw_rectangle(0., 200., W, 4., INK);
    draw_rectangle(0., 204., W, H - 204., floor);
    for j in 0..9 {
        let y = 204. + j as f32 * 58.;
        if room == 1 {
            for i in 0..22 {
                if (i + j) % 2 == 0 {
                    draw_rectangle(i as f32 * 58., y, 58., 58., al(rgb(0x7fb8a8), 0.35));
                }
            }
        } else {
            draw_line(0., y, W, y, 2.5, al(INK, 0.2));
            for i in 0..7 {
                let x = i as f32 * 210. + if j % 2 == 0 { 40. } else { 140. };
                draw_line(x, y, x, y + 58., 2.5, al(INK, 0.16));
            }
        }
    }
    for x in [110., 400., 880., 1170.] {
        if clear(x, 150.) {
            window(x, time, t);
        }
    }
    // family pictures
    for (i, x) in [255., 640., 1025.].iter().enumerate() {
        if clear(*x, 130.) {
            obox(x - 42., 48., 84., 70., 6., rgb(0xb77f4e));
            rrect(x - 34., 56., 68., 54., 3., rgb(0xfff8e8));
            let mut l = Look::new(0.5);
            l.happy = i == 1;
            dog(vec2(x - 5., 106.), 0.72, 1., [JOY, SNOOPY, PUPPY][i], &l);
        }
    }
    if room == 1 {
        // counter, stove and sink
        obox(60., 168., W - 120., 58., 6., rgb(0xb98a5c));
        obox(52., 156., W - 104., 16., 5., rgb(0xf4ede2));
        for i in 0..12 {
            rrect(74. + i as f32 * 96., 180., 82., 38., 5., rgb(0xcfa172));
            ell(115. + i as f32 * 96., 188., 6., 2.6, 0., rgb(0x7a5638));
        }
        if let Some(x) = cook.first() {
            obox(x - 48., 160., 96., 66., 6., rgb(0xe6ebf0));
            rrect(x - 34., 180., 68., 34., 5., rgb(0x54505c));
            toon(vec2(x - 18., 152.), 1., 1., 0., |p| {
                p.poly(&[(-20., -20.), (20., -20.), (17., 4.), (-17., 4.)], rgb(0xe0574f));
                p.limb(&[(-22., -21.), (22., -21.)], 2.4, rgb(0xf2f2f2));
            });
            for i in 0..3 {
                let f = (t * 0.5 + i as f32 / 3.).fract();
                ell(x - 18. + (f * 7. + i as f32).sin() * 8., 122. - f * 60., 7. + f * 9., 6. + f * 7., 0., al(WHITE, 0.5 * (1. - f)));
            }
        }
        if let Some(x) = cook.get(1) {
            obox(x - 44., 157., 88., 16., 6., rgb(0xc3d0dc));
            toon(vec2(*x, 156.), 1., 1., 0., |p| {
                p.limb(&[(0., 0.), (0., -26.), (16., -26.), (16., -18.)], 3., rgb(0x9fb1bd));
            });
        }
    } else {
        let rc = rgb([0xe37f6b, 0, 0x7aa6d9][room as usize]);
        ell(640., 470., 400. + OW, 150. + OW, 0., al(INK, 0.6));
        ell(640., 470., 400., 150., 0., rc);
        ell(640., 470., 366., 132., 0., mix(rc, WHITE, 0.35));
        ell(640., 470., 346., 122., 0., rc);
        ell(640., 470., 200., 66., 0., mix(rc, WHITE, 0.2));
    }
}
/// Meadow used behind menus and outdoor games.
pub fn garden(time: u8, y: f32, t: f32) {
    let (a, b) = sky(time);
    vgrad(0., 0., W, y + 10., a, b);
    for i in 0..5 {
        let x = (h01(i + 3) * W + t * (6. + i as f32 * 2.)).rem_euclid(W + 260.) - 130.;
        let cy = 60. + h01(i + 30) * 120.;
        for (dx, r) in [(-34., 20.), (0., 30.), (36., 22.)] {
            ell(x + dx, cy, r * 1.5, r * 0.8, 0., al(WHITE, 0.75));
        }
    }
    ell(250., y + 40., 520., 90., 0., rgb(0x8ccf86));
    ell(1050., y + 50., 560., 110., 0., rgb(0x7dc47c));
    draw_rectangle(0., y, W, H - y, rgb(0x86c96f));
    for i in 0..70 {
        let (x, q) = (h01(i * 3) * W, y + 14. + h01(i * 5 + 1) * (H - y - 20.));
        if i % 4 == 0 {
            for a in 0..5 {
                let r = a as f32 * 1.257;
                ell(x + r.cos() * 4., q + r.sin() * 4., 3., 3., 0., [WHITE, rgb(0xffd6e6), rgb(0xfff0a8)][i as usize % 3]);
            }
            ell(x, q, 2.4, 2.4, 0., rgb(0xffb03a));
        } else {
            draw_line(x, q, x - 3., q - 8., 2., rgb(0x6db35c));
            draw_line(x + 3., q, x + 6., q - 9., 2., rgb(0x6db35c));
        }
    }
}

/// "I am furniture": what each dog pretends to be when somebody looks.
pub fn disguise(a: Vec2, sc: f32, g: f32, fx: f32, id: usize) {
            toon(a, sc * g, fx, 0., |p| match id {
                0 => {
                    p.poly(&[(-24., 14.), (-13., -20.), (13., -20.), (24., 14.)], rgb(0xffe08a));
                    p.d_line(&[(-10., -17.), (-18., 11.)], 1.8, rgb(0xe0a843));
                    p.d_line(&[(0., -17.), (0., 11.)], 1.8, rgb(0xe0a843));
                    p.d_line(&[(10., -17.), (18., 11.)], 1.8, rgb(0xe0a843));
                    p.ell(0., -23., 4., 4., 0., rgb(0xe0a843));
                }
                1 => {
                    p.limb(&[(0., -12.), (0., -34.)], 2.4, rgb(0x4fa65a));
                    for i in 0..5 {
                        let a = i as f32 * 1.257;
                        p.ell(a.cos() * 8., -38. + a.sin() * 8., 6., 6., 0., rgb(0xff8fb8));
                    }
                    p.d_ell(0., -38., 5., 5., 0., rgb(0xffd23f));
                    p.poly(&[(-19., -14.), (19., -14.), (14., 14.), (-14., 14.)], rgb(0xd9744a));
                    p.poly(&[(-22., -16.), (22., -16.), (22., -8.), (-22., -8.)], rgb(0xe88a5c));
                }
                2 => {
                    p.limb(&[(20., 0.), (30., -6.), (34., -14.)], 4., rgb(0xbfe3ff));
                    p.limb(&[(-20., -8.), (-31., -8.), (-31., 6.), (-20., 6.)], 2.6, rgb(0xbfe3ff));
                    p.ell(0., -2., 23., 18., 0., rgb(0xbfe3ff));
                    p.d_line(&[(-16., -4.), (-8., 2.), (0., -4.), (8., 2.), (16., -4.)], 1.8, rgb(0x4d9bff));
                    p.ell(0., -20., 11., 4., 0., rgb(0x8cc7f5));
                    p.ell(0., -26., 3.6, 3.6, 0., rgb(0x4d9bff));
                }
                3 => {
                    p.poly(&[(-23., -20.), (23., -20.), (23., 14.), (-23., 14.)], rgb(0xb98d5c));
                    p.d_poly(&[(-3., -20.), (3., -20.), (3., 14.), (-3., 14.)], rgb(0xe3c08b));
                    p.d_line(&[(9., 6.), (18., 6.)], 1.4, INK);
                    p.d_line(&[(9., 1.), (18., 1.)], 1.4, INK);
                }
                _ => {
                    p.poly(&[(-15., -22.), (15., -22.), (20., 14.), (-20., 14.)], rgb(0xc7ced8));
                    p.poly(&[(-23., 10.), (23., 10.), (23., 17.), (-23., 17.)], rgb(0xdde3ea));
                    p.d_line(&[(-14., -12.), (14., -12.)], 1.8, rgb(0x8f99a8));
                }
            });
}

pub fn sausage(at: Vec2, rot: f32, sc: f32) {
    toon(at, sc, 1., rot, |p| {
        p.limb(&[(-13., 0.), (13., 0.)], 2.4, rgb(0xb04a35));
        p.limb(&[(-7., 1.), (0., 2.4), (7., 1.)], 6.6, rgb(0xe2674a));
        p.d_line(&[(-7., -2.4), (2., -1.4)], 1.5, rgb(0xffa88c));
    });
}

pub fn basket(at: Vec2) {
    toon(at, 1., 1., 0., |p| {
        p.ell(0., 0., 62., 27., 0., rgb(0xc98d52));
        p.d_ell(0., -3., 50., 19., 0., rgb(0x7fb8e6));
        p.d_ell(0., -1., 44., 14., 0., rgb(0xa5d2f5));
        for i in 0..11 {
            let x = -52. + i as f32 * 10.4;
            let y = (1. - (x / 62.).powi(2)).max(0.).sqrt() * 24.;
            p.d_line(&[(x, y - 8.), (x + 3., y - 1.)], 1.5, rgb(0x93602f));
        }
    });
}

pub fn furniture(r: (f32, f32, f32, f32, Solid)) {
    let (x, y, w, h, kind) = r;
    ell(x + w / 2., y + h, w * 0.55, 10., 0., al(INK, 0.22));
    match kind {
        Solid::Sofa => {
            let c = rgb(0x4f9d97);
            obox(x + 6., y - 50., w - 12., 70., 20., dark(c, 0.12));
            obox(x + 14., y - 10., w / 2. - 14., 36., 12., mix(c, WHITE, 0.2));
            obox(x + w / 2., y - 10., w / 2. - 14., 36., 12., mix(c, WHITE, 0.2));
            obox(x + 6., y + 22., w - 12., h - 24., 8., c);
            obox(x - 2., y - 18., 26., h + 14., 13., c);
            obox(x + w - 24., y - 18., 26., h + 14., 13., c);
            toon(vec2(x + 48., y - 14.), 1., 1., 0.3, |p| p.poly(&[(-15., -15.), (15., -15.), (15., 15.), (-15., 15.)], rgb(0xffd166)));
        }
        Solid::Plant => toon(vec2(x + w / 2., y + h), 1.15, 1., 0., |p| {
            for (i, a) in [-1.1f32, -0.6, 0., 0.6, 1.1].iter().enumerate() {
                p.limb(&[(0., -34.), (a.sin() * 18., -34. - a.cos() * 20.)], 2., rgb(0x3f8f55));
                p.ell(a.sin() * 26., -40. - a.cos() * 32., 9., 19., *a, if i % 2 == 0 { rgb(0x5dbb6c) } else { rgb(0x4aa65c) });
            }
            p.poly(&[(-22., -36.), (22., -36.), (16., 0.), (-16., 0.)], rgb(0xe0805a));
            p.poly(&[(-25., -40.), (25., -40.), (25., -31.), (-25., -31.)], rgb(0xf09a72));
        }),
        Solid::Cupboard => {
            let c = rgb(0xb77f4e);
            obox(x, y - 74., w, h + 72., 8., c);
            obox(x - 4., y - 80., w + 8., 12., 5., mix(c, WHITE, 0.2));
            for i in 0..2 {
                let q = x + 8. + i as f32 * (w / 2. - 3.);
                rrect(q, y - 58., w / 2. - 13., h + 44., 5., dark(c, 0.18));
                ell(q + if i == 0 { w / 2. - 19. } else { 6. }, y - 10., 3., 3., 0., rgb(0xffe07a));
            }
        }
        Solid::Fridge => {
            let c = rgb(0xe9f1f5);
            obox(x, y - 92., w, h + 90., 12., c);
            draw_line(x, y - 46., x + w, y - 46., 3., INK);
            rrect(x + 9., y - 80., 6., 24., 3., rgb(0x9fb1bd));
            rrect(x + 9., y - 34., 6., 34., 3., rgb(0x9fb1bd));
            heart(x + w * 0.66, y - 70., 6., rgb(0xff6b6b));
            rrect(x + w * 0.42, y - 26., w * 0.38, 24., 2., rgb(0xffe07a));
        }
        Solid::Books => {
            let c = rgb(0x8c5b3a);
            obox(x, y - 84., w, h + 82., 6., c);
            for r in 0..3 {
                let yy = y - 76. + r as f32 * 43.;
                rrect(x + 8., yy, w - 16., 36., 3., dark(c, 0.4));
                let mut bx = x + 11.;
                let mut i = r * 40;
                while bx < x + w - 24. {
                    let bw = 7. + h01(i) * 8.;
                    let bh = 22. + h01(i + 7) * 11.;
                    if h01(i + 3) > 0.12 {
                        rrect(bx, yy + 36. - bh, bw, bh, 2., [rgb(0xff8066), rgb(0x64b6e8), rgb(0xffd166), rgb(0x8fd694), rgb(0xc7a0f0)][i as usize % 5]);
                    }
                    bx += bw + 1.6;
                    i += 1;
                }
            }
        }
    }
}

pub fn table(r: (f32, f32, f32, f32), i: usize) {
    let (x, y, w, h) = r;
    let c = [rgb(0xf26d6d), rgb(0x6aa7f0), rgb(0x67c58f)][i % 3];
    ell(x + w / 2., y + h, w * 0.54, 11., 0., al(INK, 0.2));
    // cloth, wavy at the bottom
    let n = 8;
    let mut p = vec![vec2(x, y - 52.), vec2(x + w, y - 52.)];
    for j in 0..=n * 4 {
        let f = j as f32 / (n * 4) as f32;
        p.push(vec2(x + w - w * f, y + h - 3. - ((f * n as f32 * 3.14159).sin().abs()) * 8.));
    }
    let mut q = p.clone();
    q.push(p[0]);
    stroke(&q, OW, INK);
    let top = y + h - 50.;
    for j in 0..n {
        let bx = x + w * j as f32 / n as f32;
        let bw = w / n as f32;
        let cc = if j % 2 == 0 { c } else { rgb(0xfff3e0) };
        draw_rectangle(bx, top, bw + 0.5, 42., cc);
        ell(bx + bw / 2., top + 42., bw / 2., 7., 0., cc);
    }
    rrect(x - 4. - OW, y - 56. - OW, w + 8. + OW * 2., h + 10. + OW * 2., 16., INK);
    rrect(x - 4., y - 56., w + 8., h + 10., 14., mix(c, WHITE, 0.35));
    rrect(x + 10., y - 46., w - 20., h - 10., 10., mix(c, WHITE, 0.52));
    // something on the table
    let m = vec2(x + w / 2., y + h / 2. - 56.);
    if i % 2 == 0 {
        toon(m, 0.9, 1., 0., |p| {
            p.ell(0., 14., 30., 8., 0., WHITE);
            p.ell(-10., 6., 9., 9., 0., rgb(0xff6b57));
            p.ell(8., 7., 9., 9., 0., rgb(0xffb648));
            p.ell(-1., -3., 9., 9., 0., rgb(0x9bd65a));
        });
    } else {
        toon(m, 0.9, 1., 0., |p| {
            p.limb(&[(0., 4.), (-8., -22.)], 1.6, rgb(0x4fa65a));
            p.limb(&[(0., 4.), (9., -18.)], 1.6, rgb(0x4fa65a));
            p.ell(-9., -25., 7., 7., 0., rgb(0xffd23f));
            p.ell(10., -21., 7., 7., 0., rgb(0xff9ad5));
            p.poly(&[(-8., -4.), (8., -4.), (11., 14.), (-11., 14.)], rgb(0xbfe3ff));
        });
    }
}

pub fn toy(at: Vec2, cd: f32, i: usize) {
    let q = if cd > 0. { 0.6 } else { 1. };
    ell(at.x, at.y + 6., 17., 6., 0., al(INK, 0.2));
    if i % 2 == 0 {
        toon_sq(at, 0.95, 1., 0., q, |p| {
            // rubber duck
            p.ell(-3., -3., 15., 10., 0., rgb(0xffd83d));
            p.ell(8., -14., 8.5, 8.5, 0., rgb(0xffd83d));
            p.ell(17., -13., 5., 3., 0., rgb(0xff8a3c));
            p.eye(10., -16., 2., false);
            p.d_line(&[(-10., -4.), (-3., -1.), (2., -5.)], 1.4, rgb(0xd9a520));
        });
    } else {
        toon_sq(at, 0.95, 1., 0.2, q, |p| {
            // squeaky bone
            for (x, y) in [(-13., -9.), (-13., -1.), (13., -9.), (13., -1.)] {
                p.ell(x, y, 6., 6., 0., rgb(0xff9ad5));
            }
            p.limb(&[(-11., -5.), (11., -5.)], 4.6, rgb(0xff9ad5));
            p.d_line(&[(-7., -7.), (3., -7.)], 1.3, WHITE);
        });
    }
}
