#![windows_subsystem = "windows"]
#![allow(non_snake_case)]
//! THE BEAGLE GAME: Snoopy, Joy, Winnie, Jenny and Puppy. Five dogs, five games, one family.
use beagle::bg::art::*;
use beagle::bg::*;
use beagle::room::Solid;
use beagle::kit::*;
use beagle::synth;
use macroquad::prelude::*;
#[path = "../beagle_together.rs"]
mod together;

const NAMES: [&str; 5] = ["Snoopy", "Joy", "Winnie", "Jenny", "Puppy"];
/// Order of the games: whose game it is.
const WHO: [usize; 5] = [WINNIE, SNOOPY, JOY, JENNY, PUPPY];
const COLS: [u32; 12] = [0xffb37a, 0x9cc4ff, 0xffb3d3, 0x9be3d3, 0xffe08a, 0xb9dc8a, 0xa8d8f5, 0xf7a08a, 0xe8c08a, 0xffcf7a, 0xb8aee8, 0xf0b0d8];
const TUNE: [usize; 12] = [1, 0, 2, 3, 4, 3, 4, 0, 1, 0, 2, 5];
/// games of one dog, and all games
const ALONE: usize = 5;
const GAMES: usize = 12;
type Two = (&'static str, &'static str);
const GAME: [Two; 12] = [("Sausage Heist", "Vụ Trộm Xúc Xích"), ("Brave Dad", "Bố Canh Gác"), ("Warm Blanket", "Tấm Chăn Ấm"), ("Jenny Fan", "Cánh Quạt Jenny"), ("Zoomies!", "Chạy Tung Tăng"), ("Family Adventure", "Cả Nhà Phiêu Lưu"), ("Bath Day", "Ngày Tắm"), ("Tết Road Trip", "Chuyến Đi Tết"), ("Pull Together", "Cùng Nhau Kéo"), ("Dinner Time", "Giờ Ăn Tối"), ("Night of the Storm", "Đêm Giông Bão"), ("Beagle Choir", "Dàn Hợp Xướng Beagle")];
const ABOUT: [Two; 12] = [
    ("Winnie can smell a sausage three rooms away.", "Winnie ngửi thấy xúc xích từ ba phòng xa."),
    ("Snoopy keeps the family safe while they nap.", "Snoopy canh cho cả nhà ngủ trưa bình yên."),
    ("Joy makes the cold floor warm and cuddles everybody.", "Joy sưởi ấm sàn nhà và ôm ấp mọi người."),
    ("Jenny's tail spins like a fan. So she can fly!", "Đuôi Jenny quay tít như cánh quạt. Thế là bay được!"),
    ("Puppy never walks. Puppy runs!", "Puppy không bao giờ đi. Puppy chạy!"),
    ("Each one can do something special. Nobody stays behind.", "Mỗi bé có một tài riêng. Không ai bị bỏ lại."),
    ("Five muddy dogs, two towels. Run to the garden!", "Năm chú cún lấm bùn, hai chiếc khăn. Chạy ra vườn thôi!"),
    ("Find a seat for everybody, then drive! Every dog has a power.", "Xếp chỗ cho cả nhà rồi lái xe! Mỗi bé có một tài riêng."),
    ("Just enough strength, and let the tired ones rest.", "Kéo vừa đủ sức, và cho bạn mệt được nghỉ."),
    ("Food falls from the table. Everybody gets a share.", "Đồ ăn rơi từ trên bàn. Ai cũng có phần."),
    ("The lights are out. Joy looks for her family.", "Mất điện rồi. Joy đi tìm cả nhà."),
    ("Five dogs sing 30 famous songs.", "Năm chú cún hát 30 bài nổi tiếng."),
];
/// Family page, in the order of the dog numbers.
const CARD: [(Two, [Two; 3]); 5] = [
    (("The father", "Bố"), [("Big and strong.", "To và khoẻ."), ("Guards the whole pack.", "Bảo vệ cả đàn."), ("Joy's husband.", "Chồng của Joy.")]),
    (("The mother", "Mẹ"), [("Small and very sweet.", "Nhỏ nhắn, rất hiền."), ("Loves to be cuddled.", "Thích được ôm ấp."), ("Snoopy's wife.", "Vợ của Snoopy.")]),
    (("Child of Snoopy and Joy", "Con của Snoopy và Joy"), [("Medium size, big belly.", "Cỡ vừa, bụng to."), ("Steals food first,", "Trộm đồ ăn trước,"), ("asks later.", "hỏi sau.")]),
    (("Daughter, and Puppy's mum", "Con gái, và là mẹ Puppy"), [("Small, called Jenny Fan:", "Nhỏ, còn gọi là Jenny Fan:"), ("her tail spins", "đuôi quay tít"), ("like a fan.", "như cánh quạt.")]),
    (("Jenny's little girl", "Con gái bé của Jenny"), [("The smallest one.", "Bé nhất nhà."), ("Very naughty,", "Rất nghịch,"), ("runs everywhere.", "chạy khắp nơi.")]),
];
const LOVE: [[Two; 4]; 12] = [
    [("Sharing makes it taste better.", "Chia sẻ thì ăn mới ngon."), ("A full belly, a happy heart.", "No bụng, vui lòng."), ("Nobody should be hungry.", "Đừng để ai phải đói."), ("They scold us, and love us.", "Mắng thế thôi, vẫn thương lắm.")],
    [("Strong means gentle, too.", "Mạnh mẽ là biết dịu dàng."), ("There is room for one more.", "Nhà mình còn chỗ cho bạn."), ("Sleep well, I am here.", "Ngủ ngon nhé, có bố đây."), ("Not every stranger is an enemy.", "Người lạ đâu phải ai cũng xấu.")],
    [("A cuddle helps.", "Ôm một cái là đỡ ngay."), ("Everybody is warm now.", "Giờ ai cũng ấm rồi."), ("Nobody was forgotten.", "Không ai bị bỏ quên."), ("Love grows when you give it.", "Yêu thương cho đi là còn mãi.")],
    [("Home again, little ones.", "Các bé về tổ rồi."), ("Small wings, big thanks.", "Cánh nhỏ, cảm ơn thật to."), ("We carry each other.", "Mình nâng đỡ nhau."), ("Every mother knows this joy.", "Mẹ nào cũng hiểu niềm vui này.")],
    [("Half for you, half for me.", "Bạn một nửa, tớ một nửa."), ("A new friend!", "Có thêm bạn mới!"), ("Fall down, get up, wag your tail.", "Ngã thì đứng dậy, vẫy đuôi."), ("Mum is waiting with a hug.", "Mẹ đang chờ để ôm con.")],
    [("Nobody stays behind.", "Không ai bị bỏ lại."), ("Together we can do it.", "Cùng nhau là làm được."), ("Everybody is needed.", "Ai cũng quan trọng."), ("Home is where the pack is.", "Nhà là nơi có cả đàn.")],
    [("Five clean dogs, one towel.", "Năm chú cún sạch, một chiếc khăn."), ("Wet, warm and loved.", "Ướt, ấm và được yêu."), ("They laughed all evening.", "Cả tối ai cũng cười."), ("Mud today, bath tomorrow.", "Nay nghịch bùn, mai lại tắm.")],
    [("Everybody sits well. Let us go!", "Ai cũng ngồi ổn rồi. Đi thôi!"), ("The best place is beside you.", "Chỗ tốt nhất là bên cạnh bạn."), ("We listen to every wish.", "Mong muốn nào cũng được lắng nghe."), ("Happy New Year, family!", "Chúc mừng năm mới, cả nhà!")],
    [("Small ones help, too.", "Bé nhỏ cũng giúp được."), ("Rest, friend. I will pull.", "Bạn nghỉ đi. Để tớ kéo."), ("One rope, one heart.", "Một sợi dây, một tấm lòng."), ("Thank you, dogs!", "Cảm ơn các bé cún!")],
    [("There is enough for everybody.", "Có đủ cho tất cả."), ("Even Winnie shared.", "Đến Winnie cũng biết chia."), ("The guest eats first.", "Mời khách ăn trước."), ("Good food, good family.", "Cơm ngon, nhà vui.")],
    [("All together, not afraid.", "Có nhau là hết sợ."), ("I will always look for you.", "Mẹ sẽ luôn đi tìm con."), ("The storm is outside. We are inside.", "Bão ở ngoài kia. Mình ở trong nhà."), ("A small light is enough.", "Một ánh sáng nhỏ là đủ.")],
    [("Sleep well, everybody.", "Cả nhà ngủ ngon nhé."), ("Every voice is needed.", "Giọng ai cũng cần."), ("The moon is listening.", "Mặt trăng đang lắng nghe."), ("What a beautiful song!", "Bài hát hay quá!")],
];
const NEEDS: [[Two; 3]; 12] = [
    [("All sausages are safe", "Lấy được hết xúc xích"), ("Never caught", "Không bị bắt lần nào"), ("Shared with a hungry friend", "Chia cho bạn đang đói")],
    [("The family slept", "Cả nhà ngủ yên"), ("At least 4 hearts left", "Còn ít nhất 4 trái tim"), ("Every lonely friend is home", "Mọi bạn lẻ loi đã về nhà")],
    [("Everybody is warm", "Ai cũng ấm"), ("Without a hint", "Không cần gợi ý"), ("Only a few steps back", "Ít phải lùi bước")],
    [("All chicks are home", "Chim non đã về tổ"), ("Before sunset", "Trước khi mặt trời lặn"), ("No bump with a bee", "Không va phải ong")],
    [("Puppy reached her mum", "Puppy đã tới chỗ mẹ"), ("Never tripped", "Không vấp lần nào"), ("Enough biscuits to share", "Đủ bánh để chia sẻ")],
    [("All five are home", "Cả năm đã về nhà"), ("The lost friend came along", "Bạn đi lạc cùng về"), ("All three biscuits found", "Tìm đủ ba cái bánh")],
    [("Three dogs in the garden", "Ba bé ra được vườn"), ("All five in the garden", "Cả năm bé ra được vườn"), ("Found the rubber duck", "Tìm được vịt cao su")],
    [("We arrived", "Đã tới nơi an toàn"), ("At most one bump", "Va chạm nhiều nhất một lần"), ("Took a lonely friend along", "Đón được bạn lẻ loi")],
    [("We made it", "Đã tới nơi"), ("The rope never slipped", "Dây không tuột lần nào"), ("Nobody was too tired", "Không ai bị kiệt sức")],
    [("All five have eaten", "Cả năm đã ăn no"), ("Nothing bad was eaten", "Không ăn phải đồ hại"), ("The guest has eaten, too", "Khách cũng được ăn")],
    [("The family is together", "Cả nhà bên nhau"), ("Joy was never too afraid", "Joy không lần nào quá sợ"), ("Found the kitten, too", "Tìm thấy cả mèo con")],
    [("Half of the notes", "Hát đúng một nửa"), ("Three quarters", "Đúng ba phần tư"), ("Almost every note", "Gần như đúng hết")],
];
/// When enough stars are collected, a friend moves in.
const MOVE_IN: [i32; 5] = [10, 40, 90, 160, 250];

fn india(n: usize, woman: bool) -> bool {
    (n / 2 + woman as usize) % 2 == 0
}
fn key(g: usize, n: usize) -> String {
    format!("g{g}_{n}")
}
fn total(k: &K, g: usize) -> i32 {
    (0..LEVELS).map(|n| k.num(&key(g, n))).sum()
}
fn tip(k: &K, s: &str) {
    if !k.up {
        return k.strip(s, W / 2., H - 27., 25., 1190., true);
    }
    match k.window() {
        Some((_, b)) => k.strip(s, k.w / 2., b + 32., 24., 0., false),
        None => k.strip(s, k.w / 2., k.h - 100., 24., 0., true),
    }
}
/// Upright phones: the page around the window with the game world.
fn desk(k: &K) {
    if !k.up {
        return;
    }
    vgrad(0., 0., k.w, k.h, rgb(0x4b3f63), rgb(0x6d5a86));
    for i in 0..26 {
        let q = vec2(h01(i * 3 + 1) * k.w, (i as f32 + h01(i * 5)) * k.h / 26.);
        let c = al(WHITE, 0.05);
        ell(q.x, q.y, 13., 11., 0., c);
        for (x, y) in [(-15., -11.), (-5., -19.), (6., -19.), (16., -11.)] {
            ell(q.x + x, q.y + y, 5., 6.5, 0., c);
        }
    }
}
/// The place above the window for hearts and numbers.
const HEAD: f32 = 124.;
/// Upright phones: a window on the world that follows `at`. `r` is the part of the world that exists,
/// `below` the space needed under the window, `z` the smallest and biggest zoom.
fn look_at(k: &mut K, at: Vec2, r: Rect, below: f32, z: (f32, f32)) {
    if k.up {
        desk(k);
        let room = k.h - HEAD - below;
        let z = (room / r.h).clamp(z.0, z.1);
        let c = k.follow(at);
        k.view(HEAD, (r.h * z).min(room), z, c, r);
    }
}
const ALL: Rect = Rect { x: 0., y: 0., w: W, h: H };
/// A picture that fills the whole page, also an upright one.
fn wallpaper(k: &mut K, x: f32, f: impl Fn(&K)) {
    let h = k.h;
    k.view(0., h, h / H, vec2(x, H / 2.), ALL);
    f(k);
    k.ui();
}
/// Upright phones: the thumb pad below the window (and below the hint).
fn pad(k: &mut K) {
    if let Some((_, b)) = k.window() {
        let h = k.h;
        k.pad(b + 92., h - 14.);
    }
}
/// A sign with a face at the edge of the window.
fn sign(k: &K, p: Vec2, c: u32, f: impl Fn(Vec2)) {
    if let Some(q) = k.edge(p, rgb(c)) {
        f(q);
    }
}
fn hearts(n: i32, of: i32, x: f32, y: f32) {
    for i in 0..of {
        heart(x + i as f32 * 34., y, 13., if i < n { rgb(0xff5d6c) } else { rgb(0x8d8398) });
    }
}
fn keys() -> Vec2 {
    let mut d = Vec2::ZERO;
    for (ks, v) in [([KeyCode::Left, KeyCode::A], vec2(-1., 0.)), ([KeyCode::Right, KeyCode::D], vec2(1., 0.)), ([KeyCode::Up, KeyCode::W], vec2(0., -1.)), ([KeyCode::Down, KeyCode::S], vec2(0., 1.))] {
        if ks.iter().any(|q| is_key_down(*q)) {
            d += v;
        }
    }
    d
}
/// Arrow keys, or towards the held mouse or finger.
fn steer(k: &K, from: Vec2, stop: f32) -> Vec2 {
    let d = keys();
    if k.stick != Vec2::ZERO {
        return k.stick.normalize();
    }
    if d == Vec2::ZERO && k.held && k.inw {
        let q = k.wm - from;
        if q.length() > stop {
            return q.normalize();
        }
    }
    d.normalize_or_zero()
}

/// What every game needs to do.
trait Play {
    fn update(&mut self, k: &mut K);
    fn draw(&mut self, k: &mut K);
    /// None while playing, Some(0) lost, Some(1..3) stars
    fn done(&self) -> Option<i32>;
    fn stars3(&self) -> [bool; 3];
}

// ---------------------------------------------------------------- Winnie
struct Sneak {
    s: sneak::Sim,
    old: sneak::Sim,
    bot: sneak::Bot,
    acc: f32,
    lamp: f32,
    froze: f32,
    hello: f32,
    bang: Option<(Vec2, Option<usize>)>,
}
impl Sneak {
    fn cone(s: &sneak::Sim, i: usize, a: f32) {
        let (o, c) = (&s.ppl[i], &s.lv.people[i]);
        let col = if s.seen > 0. && s.seen_by == i { Color::new(1., 0.45, 0.3, a) } else { Color::new(1., 0.93, 0.5, a) };
        let v = |p: Vec2, f: f32| Vertex::new(p.x, p.y, 0., 0., 0., al(col, f));
        let mut vs = vec![v(o.p, 1.)];
        let mut ix = vec![];
        let n = 26;
        for j in 0..=n {
            let q = o.a - c.half + 2. * c.half * j as f32 / n as f32;
            let u = vec2(q.cos(), q.sin());
            let mut r = c.range;
            for h in 1..=26 {
                let l = c.range * h as f32 / 26.;
                if s.stops(i, o.p + u * l) || (o.p + u * l).y < 206. {
                    r = l;
                    break;
                }
            }
            vs.push(v(o.p + u * r, 0.5));
            if j > 0 {
                ix.extend([0, j as u16, j as u16 + 1]);
            }
        }
        draw_mesh(&Mesh { vertices: vs, indices: ix, texture: None });
    }
}
impl Play for Sneak {
    fn done(&self) -> Option<i32> {
        self.s.over.then(|| if self.s.hearts > 0 { self.s.stars() } else { 0 })
    }
    fn stars3(&self) -> [bool; 3] {
        [true, self.s.hearts == 3, self.s.fed]
    }
    fn update(&mut self, k: &mut K) {
        let dir = steer(k, self.s.dogs[0].p, 14.);
        self.acc += k.dt;
        while self.acc >= DT {
            self.acc -= DT;
            self.old = self.s.clone();
            let d = if k.test.is_some() { self.bot.act(&self.s) } else { dir };
            self.s.step(d);
            for e in self.s.ev.clone() {
                use sneak::Ev::*;
                match e {
                    Pick(p) => {
                        k.play("pop");
                        k.burst(p, 8, rgb(0xffa88c), 130., 0);
                    }
                    Bank(n) => {
                        k.play("chime");
                        k.burst(self.s.lv.basket - vec2(0., 20.), 6 + n * 4, rgb(0xff6b8b), 190., 3);
                    }
                    Share(p) => {
                        k.play("win");
                        k.burst(p - vec2(0., 30.), 18, rgb(0xff6b8b), 210., 3);
                    }
                    Squeak(p) => {
                        k.play("squeak");
                        k.burst(p, 7, rgb(0xffd83d), 150., 1);
                    }
                    Hm => k.play("hm"),
                    Look => k.play_v("click", 0.9),
                    Snore => k.play_v("snore", 0.3),
                    Caught(w, p) => {
                        self.bang = Some((p, w));
                        k.shake = 1.;
                        k.play("caught");
                    }
                    Win | Lose => {}
                }
            }
        }
        if self.s.caught <= 0. {
            self.bang = None;
        }
    }
    fn draw(&mut self, k: &mut K) {
        let smooth = self.s.smooth(&self.old, (self.acc / DT).clamp(0., 1.));
        let s = &smooth;
        let lv = s.lv.clone();
        let look = lv.sleeper.is_some() && s.gp == sneak::Gp::Look;
        self.lamp += ((look || self.bang.is_some()) as i32 as f32 - self.lamp) * (k.dt * 12.).min(1.);
        self.froze = if look && s.caught <= 0. { self.froze + k.dt } else { 0. };
        let mut keep: Vec<f32> = lv.sleeper.iter().map(|q| q.0).collect();
        let mut cook = vec![];
        for p in &lv.people {
            match p.act {
                sneak::Act::Tv => keep.push(p.ways[0].p.x),
                sneak::Act::Cook => cook = vec![p.ways[0].p.x, p.ways[1].p.x],
                _ => {}
            }
        }
        if !cook.is_empty() || lv.room == 1 {
            keep.extend(&cook);
        }
        look_at(k, s.dogs[0].p, ALL, 390., (0.9, 1.2));
        room(lv.room, lv.time, &keep, &cook, k.t);
        for (i, p) in lv.people.iter().enumerate() {
            if p.act == sneak::Act::Tv {
                tv(p.ways[0].p.x, k.t, s.ppl[i].a.sin() > -0.8);
            }
        }
        if let Some((x, _)) = lv.sleeper {
            glow(x, 250., 420. * self.lamp + 1., 250. * self.lamp + 1., Color::new(1., 0.9, 0.55, 0.45 * self.lamp));
        }
        basket(lv.basket);
        // mat of the hungry guest
        ell(lv.guest.x, lv.guest.y + 4., 46., 16., 0., al(INK, 0.5));
        ell(lv.guest.x, lv.guest.y + 4., 43., 13.5, 0., rgb(0x7fc8a9));
        for (i, t) in lv.toys.iter().enumerate() {
            toy(*t, s.toy_cd[i], i);
        }
        for i in 0..s.ppl.len() {
            Self::cone(s, i, 0.6);
        }
        let mut z: Vec<(f32, u8, usize)> = vec![(lv.guest.y, 7, 0)];
        z.extend(lv.sleeper.iter().map(|_| (240., 8, 0)));
        z.extend(lv.solids.iter().enumerate().map(|(i, q)| (q.0.bottom(), 0, i)));
        z.extend(lv.tables.iter().enumerate().map(|(i, q)| (q.bottom() + 1., 1, i)));
        z.extend(s.dogs.iter().enumerate().map(|(i, d)| (d.p.y + 0.1 * i as f32, 2, i)));
        z.extend((0..s.left.len()).filter(|i| s.left[*i]).map(|i| (lv.sausages[i].y, 3, i)));
        z.extend((0..s.carry).map(|i| (s.link(i).y, 4, i)));
        z.extend(s.ppl.iter().enumerate().map(|(i, q)| (q.p.y + if lv.people[i].act == sneak::Act::Tv { -8. } else { 0. }, 6, i)));
        z.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, kind, i) in z {
            match kind {
                8 => {
                    let (x, w) = lv.sleeper.unwrap();
                    sleeper(x, w, india(s.n, w), s.gp as u8, 1. - s.gt / s.gp_max, k.t)
                }
                0 => {
                    let (r, q) = lv.solids[i];
                    let watched = lv.people.iter().any(|p| p.act == sneak::Act::Tv && r.contains(p.ways[0].p));
                    if watched {
                        // the sofa from behind
                        ell(r.x + r.w / 2., r.bottom(), r.w * 0.55, 10., 0., al(INK, 0.22));
                        let c = rgb(0x4f9d97);
                        obox(r.x - 4., r.y - 14., 26., r.h + 12., 12., dark(c, 0.12));
                        obox(r.right() - 22., r.y - 14., 26., r.h + 12., 12., dark(c, 0.12));
                        obox(r.x + 6., r.y - 26., r.w - 12., r.h + 24., 16., c);
                        rrect(r.x + 18., r.y - 16., r.w - 36., 9., 4., mix(c, WHITE, 0.25));
                    } else {
                        furniture((r.x, r.y, r.w, r.h, q))
                    }
                }
                1 => {
                    let r = lv.tables[i];
                    table((r.x, r.y, r.w, r.h), i)
                }
                2 => {
                    let d = &s.dogs[i];
                    let mut l = Look::new(k.t);
                    l.walk = d.walk;
                    l.moving = d.sp > 5.;
                    l.freeze = if !d.hid && d.sp < 25. { self.froze } else { 0. };
                    l.sleep = d.p.distance(lv.basket) < 62. && look;
                    l.sad = s.caught > 0.;
                    l.fan = if l.moving { 0.5 } else { 0. };
                    dog(d.p, 0.92, d.fx, d.id, &l);
                }
                3 => {
                    let q = lv.sausages[i];
                    let b = (k.t * 3. + i as f32).sin() * 3.;
                    ell(q.x, q.y + 10., 26., 8., 0., al(INK, 0.2));
                    toon(vec2(q.x, q.y + 6.), 1., 1., 0., |p| {
                        p.ell(0., 0., 27., 9., 0., WHITE);
                        p.d_ell(0., -1., 19., 5.5, 0., rgb(0xd8e6f0));
                    });
                    sausage(vec2(q.x, q.y - 6. + b), -0.25, 1.35);
                }
                4 => {
                    let p = s.link(i);
                    let q = if i == 0 { s.dogs.last().unwrap().p } else { s.link(i - 1) };
                    let a = q - p;
                    draw_line(p.x, p.y - 4., q.x, q.y - 4., 4., INK);
                    sausage(p - vec2(0., 5.), a.y.atan2(a.x), 0.9);
                }
                7 => {
                    let g = lv.guest;
                    friend(g, 1.15, if g.x < 640. { 1. } else { -1. }, (s.n % 5) as u8, 0., s.fed, k.t);
                }
                _ => {
                    let (o, c) = (&s.ppl[i], &lv.people[i]);
                    let mut q = Pose::new(k.t);
                    q.back = o.a.sin() < -0.6;
                    q.fx = if o.a.cos() >= -0.01 { 1. } else { -1. };
                    q.walk = o.walking && s.caught <= 0.;
                    q.smile = !(self.bang.map(|b| b.1 == Some(i)).unwrap_or(false) || s.seen > 0. && s.seen_by == i);
                    q.hat = lv.room == 3 && !india(s.n, c.woman);
                    q.tool = match c.act {
                        sneak::Act::Cook if !q.back => Tool::Pan,
                        sneak::Act::Clean => Tool::Broom,
                        _ => Tool::None,
                    };
                    let up = if c.act == sneak::Act::Tv { vec2(0., 10.) } else { Vec2::ZERO };
                    person(o.p + up, 1.02, c.woman, india(s.n, c.woman), &q);
                }
            }
        }
        // eyes under the tablecloth
        for (i, d) in s.dogs.iter().enumerate() {
            if let Some(t) = lv.tables.iter().find(|t| t.contains(d.p)) {
                let y = t.bottom() - 22.;
                let x = d.p.x.clamp(t.x + 14., t.right() - 14.);
                if (k.t * 0.5 + i as f32 * 0.23).fract() > 0.05 {
                    for e in [-6., 6.] {
                        ell(x + e, y, 5.6, 6.6, 0., INK);
                        ell(x + e, y, 4., 5., 0., WHITE);
                        ell(x + e + d.fx, y + 0.6, 1.9, 2.3, 0., INK);
                    }
                }
            }
        }
        // light of the day
        let c = [Color::new(1., 0.85, 0.5, 0.07), Color::new(1., 1., 1., 0.), Color::new(0.9, 0.35, 0.15, 0.13), Color::new(0.1, 0.1, 0.38, 0.33 * (1. - self.lamp))][lv.time as usize];
        draw_rectangle(0., 0., W, H, c);
        if lv.time > 1 {
            for i in 0..s.ppl.len() {
                Self::cone(s, i, 0.22);
            }
        }
        k.draw_parts();
        if !s.fed {
            let g = lv.guest;
            let b = (k.t * 3.).sin() * 2.;
            let r = Rect::new(g.x.clamp(60., 1220.) - 34., g.y - 96. + b, 68., 38.);
            obox(r.x, r.y, r.w, r.h, 16., WHITE);
            sausage(vec2(r.x + 34., r.y + 20.), -0.2, 1.);
        }
        if let Some((x, _)) = lv.sleeper {
            let head = vec2(x - 50., 118.);
            match s.gp {
                sneak::Gp::Sleep => {
                    for i in 0..3 {
                        let f = (k.t * 0.42 + i as f32 / 3.).fract();
                        k.otext("Z", head.x + 26. + f * 40. + (f * 9.).sin() * 6., head.y + 14. - f * 74., 20. + f * 22., WHITE);
                    }
                }
                sneak::Gp::Stir => k.bubble(k.tr("Hmm…?", "Hửm…?"), head.x + 10., head.y + 20., 34. + (k.t * 20.).sin() * 2., rgb(0xffe07a)),
                sneak::Gp::Look => {
                    if self.bang.is_none() {
                        k.bubble(k.tr("Who is there?", "Ai đó?"), head.x + 14., head.y - 28., 32., WHITE)
                    }
                }
            }
        }
        if let Some((p, w)) = self.bang {
            let r = 70. + (k.t * 24.).sin() * 5.;
            for i in 0..10 {
                let a = i as f32 * 0.628 + k.t;
                let (u, v) = (vec2(a.cos(), a.sin() * 0.8), vec2((a + 0.12).cos(), (a + 0.12).sin() * 0.8));
                draw_triangle(p + u * r * 0.7, p + v * r * 0.7, p + u * r * 1.2, rgb(0xffe07a));
            }
            let l = if s.n % 2 == 0 { k.tr("Winnie! My sausages!", "Winnie! Xúc xích của tôi!") } else { k.tr("Naughty dogs! Come here!", "Lũ cún hư! Lại đây nào!") };
            let q = w.map(|i| s.ppl[i].p - vec2(0., 132.)).unwrap_or(vec2(lv.sleeper.map(|q| q.0).unwrap_or(640.) - 40., 90.));
            k.bubble(l, q.x, q.y, 32., WHITE);
        } else {
            for (i, o) in s.ppl.iter().enumerate() {
                let q = o.p - vec2(0., 128.);
                if s.seen > 0. && s.seen_by == i {
                    k.bubble("!", q.x, q.y, 40., rgb(0xffa07a));
                } else if o.warn {
                    k.bubble("…", q.x, q.y, 26., rgb(0xffe07a));
                }
            }
        }
        self.hello -= k.dt;
        if self.hello > 0. && s.time < 5. {
            let d = s.dogs.last().unwrap();
            let msg = match s.n {
                0 => k.tr("Winnie smells sausages!", "Winnie ngửi thấy xúc xích!"),
                1 => k.tr("Puppy comes too!", "Puppy đi cùng!"),
                5 => k.tr("Jenny comes too!", "Jenny đi cùng!"),
                10 => k.tr("Joy comes too!", "Joy đi cùng!"),
                16 => k.tr("Even dad Snoopy comes!", "Cả bố Snoopy cũng đi!"),
                _ => "",
            };
            if !msg.is_empty() {
                k.bubble(msg, d.p.x, d.p.y - 66., 27., CREAM);
            }
        }
        k.frame();
        if self.done().is_none() {
            for i in 0..s.ppl.len() {
                let c = if s.seen > 0. && s.seen_by == i { 0xff8a5c } else { 0xffe07a };
                sign(k, s.ppl[i].p - vec2(0., 40.), c, |q| {
                    ell(q.x, q.y, 13., 14., 0., rgb(0xf2c199));
                    ell(q.x, q.y - 8., 13., 7., 0., rgb(0x4a3543));
                    for x in [-5., 5.] {
                        ell(q.x + x, q.y + 2., 2.4, 3., 0., INK);
                    }
                });
            }
            for i in (0..s.left.len()).filter(|i| s.left[*i]) {
                sign(k, lv.sausages[i], 0xfff7e3, |q| sausage(q, -0.3, 0.75));
            }
            if s.carry > 0 {
                sign(k, lv.basket, 0x9be08a, |q| heart(q.x, q.y, 10., rgb(0xff5d6c)));
                if !s.fed {
                    sign(k, lv.guest, 0x9ad4ff, |q| heart(q.x, q.y, 10., WHITE));
                }
            }
        }
        pad(k);
        let t = match s.n {
            0 if s.time < 8. => k.tr("Arrow keys, or hold mouse or finger, to walk. Bring the sausages to the basket!", "Phím mũi tên, hoặc giữ chuột hay ngón tay để đi. Mang xúc xích về ổ!"),
            0 => k.tr("\"Hmm…?\" means STOP, or hide under a table!", "Nghe \"Hửm…?\" thì ĐỨNG YÊN, hoặc trốn dưới gầm bàn!"),
            1 if s.time < 12. => k.tr("A hungry friend sits at the door. Bring one sausage!", "Có một bạn đang đói ngồi ở cửa. Mang cho bạn một cái xúc xích nhé!"),
            3 if s.time < 14. => k.tr("Cooking: stay out of the yellow light. That is what they see.", "Đang nấu ăn: tránh vùng sáng vàng. Đó là chỗ họ nhìn thấy."),
            6 if s.time < 14. => k.tr("Watching TV: when the adverts come, they look around!", "Đang xem TV: tới quảng cáo là họ ngó quanh đấy!"),
            7 if s.time < 10. => k.tr("Squeaky toys make them turn their head.", "Đồ chơi kêu chít chít làm họ quay lại nhìn."),
            9 if s.time < 12. => k.tr("Cleaning: they walk all around. Sneak behind the broom!", "Đang quét nhà: họ đi khắp nơi. Hãy lẻn sau cây chổi!"),
            _ => "",
        };
        if self.done().is_none() {
            tip(k, t);
        }
        obox(14., 12., 150., 46., 18., CREAM);
        sausage(vec2(42., 36.), -0.3, 0.95);
        k.text(&format!("{} / {}", s.bank + s.fed as usize, lv.sausages.len()), 70., 36., 30., INK);
        hearts(s.hearts, 3, 38., 84.);
    }
}

// ---------------------------------------------------------------- Snoopy
struct Guard {
    s: guard::Sim,
    old: guard::Sim,
    acc: f32,
    woof: f32,
    at: Vec2,
}
impl Play for Guard {
    fn done(&self) -> Option<i32> {
        self.s.over.then(|| if self.s.hearts > 0 { self.s.stars() } else { 0 })
    }
    fn stars3(&self) -> [bool; 3] {
        [true, self.s.hearts >= 4, self.s.home == self.s.friends]
    }
    fn update(&mut self, k: &mut K) {
        let dir = steer(k, self.s.p - vec2(0., 20.), 12.);
        self.acc += k.dt;
        self.woof -= k.dt;
        while self.acc >= DT {
            self.acc -= DT;
            self.old = self.s.clone();
            let d = if k.test.is_some() { self.s.bot() } else { dir };
            self.s.step(d);
            for e in self.s.ev.clone() {
                use guard::Ev::*;
                match e {
                    Woof(p) => {
                        k.play("bark");
                        self.woof = 0.5;
                        self.at = p;
                        k.burst(p, 9, WHITE, 190., 0);
                    }
                    Steal(p) => {
                        k.play("caught");
                        k.shake = 0.7;
                        k.burst(p, 10, rgb(0xffe2a0), 170., 0);
                    }
                    Meet(p) => {
                        k.play("pop");
                        k.burst(p - vec2(0., 30.), 6, rgb(0xff6b8b), 130., 3);
                    }
                    Home(p) => {
                        k.play("chime");
                        k.burst(p - vec2(0., 20.), 16, rgb(0xff6b8b), 210., 3);
                    }
                    Scared(p) => {
                        k.play("hm");
                        k.burst(p, 6, rgb(0x9ad4ff), 120., 0);
                    }
                    Warn => k.play("hm"),
                    Boom(ok) => {
                        k.play("bump");
                        k.play("gust");
                        k.shake = 1.;
                        if ok {
                            k.burst(guard::MID, 14, rgb(0xff6b8b), 200., 3);
                        }
                    }
                    Win | Lose => {}
                }
            }
        }
    }
    fn draw(&mut self, k: &mut K) {
        let smooth = self.s.smooth(&self.old, (self.acc / DT).clamp(0., 1.));
        let s = &smooth;
        let time = [1, 0, 2][s.n / 4 % 3];
        look_at(k, s.p, ALL, 390., (0.9, 1.2));
        garden(time, 150., k.t);
        for (i, x) in [60., 260., 1010., 1210.].iter().enumerate() {
            tree(*x, 178. + (i % 2) as f32 * 10., 0.95, i as i32);
        }
        for i in 0..9 {
            let q = [(110., 330.), (1180., 300.), (330., 640.), (960., 660.), (70., 600.), (1215., 560.), (420., 250.), (900., 235.), (640., 670.)][i];
            toon(vec2(q.0, q.1), 0.8 + h01(i as i32) * 0.3, 1., 0., |p| {
                p.ell(-20., -10., 20., 14., 0., rgb(0x6cb85e));
                p.ell(20., -10., 21., 15., 0., rgb(0x6cb85e));
                p.ell(0., -18., 24., 19., 0., rgb(0x7ac76a));
                for j in 0..5 {
                    p.d_ell(-22. + j as f32 * 11., -12. - (j % 2) as f32 * 11., 3.4, 3.4, 0., [rgb(0xff9fb2), rgb(0xffe07a), WHITE][i % 3]);
                }
            });
        }
        let m = guard::MID;
        // the blanket
        ell(m.x, m.y + 6., guard::RX + 28., guard::RY + 20., 0., al(INK, 0.16));
        ell(m.x, m.y, guard::RX + 22. + OW, guard::RY + 14. + OW, 0., INK);
        ell(m.x, m.y, guard::RX + 22., guard::RY + 14., 0., rgb(0xf26d6d));
        ell(m.x, m.y, guard::RX + 8., guard::RY + 3., 0., rgb(0xfff3e0));
        for i in -3..=3 {
            let x = i as f32 * 42.;
            let h = (1. - (x / (guard::RX + 8.)).powi(2)).max(0.).sqrt() * (guard::RY + 3.);
            draw_rectangle(m.x + x - 9., m.y - h, 18., h * 2., al(rgb(0xf26d6d), 0.35));
        }
        for i in -2..=2 {
            let y = i as f32 * 36.;
            let w = (1. - (y / (guard::RY + 3.)).powi(2)).max(0.).sqrt() * (guard::RX + 8.);
            draw_rectangle(m.x - w, m.y + y - 7., w * 2., 14., al(rgb(0xf26d6d), 0.35));
        }
        let puppy_out = s.vis.iter().any(|q| q.kind == guard::Kind::Puppy);
        let mut z: Vec<(f32, u8, usize)> = vec![(m.y - 50., 0, 0), (m.y - 6., 1, 0), (m.y - 2., 2, 0), (m.y + 52., 3, 0), (m.y + 20., 4, 0), (s.p.y, 9, 0)];
        if !puppy_out {
            z.push((m.y + 40., 5, 0));
        }
        z.extend(s.vis.iter().enumerate().map(|(i, q)| (q.p.y + if q.kind == guard::Kind::Crow { 40. } else { 0. }, 6, i)));
        z.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut nap = Look::new(k.t);
        nap.sleep = s.warn <= 0.;
        nap.sad = s.warn > 0.;
        let mut nh = 0;
        for (_, w, i) in z {
            match w {
                0 => {
                    // the man and the woman lie back to back and sleep
                    for (x, woman) in [(-50., true), (50., false)] {
                        let mut o = Pose::new(k.t);
                        o.fx = if woman { 1. } else { -1. };
                        o.hat = woman && !india(s.n, true);
                        o.sit = true;
                        o.nap = s.warn <= 0.;
                        person(m + vec2(x, -24.), 0.95, woman, india(s.n, woman), &o);
                    }
                }
                1 => dog(m + vec2(-92., 0.), 0.9, 1., JOY, &nap),
                2 => dog(m + vec2(88., 4.), 0.9, -1., JENNY, &nap),
                3 => dog(m + vec2(-34., 58.), 0.9, 1., WINNIE, &nap),
                5 => dog(m + vec2(44., 48.), 0.9, 1., PUPPY, &nap),
                4 => {
                    for i in 0..s.hearts {
                        let x = m.x - 48. + i as f32 * 24.;
                        toon(vec2(x, m.y + 18.), 0.9, 1., 0., |p| {
                            p.ell(0., 0., 12., 5., 0., WHITE);
                            p.poly(&[(-9., -2.), (9., -2.), (0., -13.)], rgb(0xffe2a0));
                            p.d_line(&[(-7., -4.), (7., -4.)], 1.6, rgb(0x6cc070));
                        });
                    }
                }
                6 => {
                    let q = &s.vis[i];
                    use guard::*;
                    match q.kind {
                        Kind::Crow => crow(q.p, q.fx, k.t + i as f32, q.hp == -9),
                        Kind::Monkey => monkey(q.p, q.fx, q.walk, q.hp == -9),
                        Kind::Goose => goose(q.p, q.fx, q.walk, q.st == St::Come),
                        Kind::Puppy => {
                            let mut l = Look::new(k.t);
                            l.moving = true;
                            l.walk = q.walk;
                            l.happy = q.st == St::Flee;
                            dog(q.p, 1., q.fx, PUPPY, &l);
                            if q.st == St::Come && !inside(q.p, 0.) {
                                k.bubble(k.tr("A butterfly!", "Bướm kìa!"), q.p.x, q.p.y - 48., 22., CREAM);
                            }
                        }
                        Kind::Friend(f) => {
                            let p = if q.st == St::Home {
                                nh += 1;
                                m + vec2([-118., 118., 0., -70.][(nh - 1) % 4], [30., 34., 76., 70.][(nh - 1) % 4])
                            } else {
                                q.p
                            };
                            if q.st == St::Wait {
                                glow(p.x, p.y - 14., 60., 44., al(rgb(0xfff3b0), 0.6 + 0.2 * (k.t * 3.).sin()));
                            }
                            friend(p, 1.1, q.fx, f, q.walk, q.st != St::Wait, k.t);
                            if q.st == St::Wait {
                                heart(p.x, p.y - 62. + (k.t * 3.).sin() * 3., 9., rgb(0x9ad4ff));
                            }
                        }
                    }
                }
                _ => {
                    let mut l = Look::new(k.t);
                    l.moving = s.sp > 5.;
                    l.walk = s.walk;
                    l.happy = self.woof > 0.;
                    dog(s.p, 1.08, s.fx, SNOOPY, &l);
                }
            }
        }
        if s.warn > 0. || s.flash > 0. {
            draw_rectangle(0., 0., W, H, Color::new(0.1, 0.1, 0.3, 0.38));
            for i in 0..80 {
                let x = h01(i) * W;
                let y = (h01(i + 200) * H + k.t * 900.).rem_euclid(H);
                draw_line(x, y, x - 5., y + 18., 2., al(rgb(0xbfe3ff), 0.6));
            }
            if s.warn > 0. && !guard::inside(s.p, 30.) {
                k.bubble(k.tr("Thunder! Daddy, stay with us!", "Sấm! Bố ơi, ở bên chúng con!"), m.x, m.y - 128., 30., WHITE);
            }
        }
        if s.flash > 0. {
            draw_rectangle(0., 0., W, H, Color::new(1., 1., 0.9, s.flash));
        }
        k.draw_parts();
        if self.woof > 0. {
            let r = (0.5 - self.woof) * 220.;
            for i in 0..3 {
                draw_circle_lines(self.at.x, self.at.y, r + i as f32 * 14., 4., al(WHITE, self.woof * 1.6));
            }
            k.otext(k.tr("WOOF!", "GÂU!"), s.p.x, s.p.y - 96., 40., rgb(0xffd23f));
        }
        k.frame();
        if self.done().is_none() {
            for q in &s.vis {
                use guard::*;
                if q.hp == -9 || q.st == St::Flee || q.st == St::Home {
                    continue;
                }
                match q.kind {
                    Kind::Friend(_) => sign(k, q.p, 0x9ad4ff, |a| heart(a.x, a.y, 10., WHITE)),
                    Kind::Puppy => sign(k, q.p, 0xffe08a, |a| heart(a.x, a.y, 10., rgb(0xff5d6c))),
                    _ => sign(k, q.p, 0xff8a5c, |a| k.ctext("!", a.x, a.y, 34., INK)),
                }
            }
            sign(k, guard::MID, 0xfff3e0, |a| {
                ell(a.x, a.y, 15., 11., 0., rgb(0xf26d6d));
                ell(a.x, a.y, 10., 7., 0., rgb(0xfff3e0));
            });
        }
        pad(k);
        let t = match s.n {
            0 if s.time < 9. => k.tr("Run into the crows to bark them away!", "Chạy tới lũ quạ để sủa đuổi chúng!"),
            0 => k.tr("Somebody lonely? Go close, then lead them slowly to the blanket.", "Có bạn lẻ loi? Lại gần rồi dẫn bạn từ từ về tấm chăn."),
            3 if s.time < 9. => k.tr("Monkeys never run straight.", "Khỉ chẳng bao giờ chạy thẳng."),
            6 if s.time < 16. => k.tr("Puppy likes to run away. Bring her back!", "Puppy hay chạy đi chơi. Đưa bé về nhé!"),
            9 if s.time < 9. => k.tr("A goose needs two barks.", "Với ngỗng phải sủa hai lần."),
            12 if s.time < 13. => k.tr("When thunder comes, be with your family on the blanket.", "Khi có sấm, hãy ở bên gia đình trên tấm chăn."),
            _ => "",
        };
        if self.done().is_none() {
            tip(k, t);
        }
        hearts(s.hearts, 5, 32., 32.);
        obox(14., 56., 170., 22., 10., CREAM);
        rrect(17., 59., 164. * (s.time / s.len).min(1.), 16., 7., rgb(0x9be08a));
        let t = format!("{} {}/{}", k.tr("Friends home", "Bạn đã về"), s.home, s.friends);
        k.otext(&t, (k.tw(&t, 25.) / 2. + 16.).max(104.), 102., 25., CREAM);
    }
}

// ---------------------------------------------------------------- Joy
struct Quilt {
    s: quilt::Sim,
    n: usize,
    hint: Option<(i32, i32)>,
    say: (f32, String),
    end: f32,
    last: (i32, i32),
    auto: f32,
    pos: Vec2,
    fx: f32,
    walk: f32,
}
impl Quilt {
    fn cell(&self) -> f32 {
        let (w, h, up) = dim();
        if up {
            // the board stands on its short side
            return ((w - 60.) / self.s.h as f32).min((h - 310.) / self.s.w as f32).min(170.);
        }
        (1080. / self.s.w as f32).min(528. / self.s.h as f32).min(142.)
    }
    fn at(&self, p: (i32, i32)) -> Vec2 {
        let c = self.cell();
        let (w, h, up) = dim();
        if up {
            return vec2(w / 2. + (p.1 as f32 - (self.s.h - 1) as f32 / 2.) * c, 110. + (h - 310.) / 2. + (p.0 as f32 - (self.s.w - 1) as f32 / 2.) * c);
        }
        vec2(W / 2. + (p.0 as f32 - (self.s.w - 1) as f32 / 2.) * c, 382. + (p.1 as f32 - (self.s.h - 1) as f32 / 2.) * c)
    }
    fn go(&mut self, k: &mut K, to: (i32, i32)) {
        use quilt::Step::*;
        let p = self.at(to);
        match self.s.go(to) {
            Walk => k.play_v("move", 0.5),
            Back => k.play("back"),
            Cuddle(_) => {
                k.play("chime");
                k.burst(p - vec2(0., 20.), 12, rgb(0xff6b8b), 170., 3);
            }
            Win => {
                k.play("win");
                for q in self.s.path.clone() {
                    let q = self.at(q);
                    k.burst(q, 2, rgb(0xff6b8b), 120., 3);
                }
            }
            Early(w) => {
                k.play("bump");
                let t = if w == self.s.friends { k.tr("Warm all the tiles first!", "Sưởi ấm hết các ô trước nhé!").to_string() } else { format!("{} {w}", k.tr("First, cuddle number", "Trước tiên, ôm bạn số")) };
                self.say = (2., t);
            }
            No => {}
        }
        self.hint = None;
    }
}
impl Play for Quilt {
    fn done(&self) -> Option<i32> {
        (self.end > 1.3).then(|| self.s.stars())
    }
    fn stars3(&self) -> [bool; 3] {
        let s = self.s.stars();
        [true, self.s.hints == 0, s == 3]
    }
    fn update(&mut self, k: &mut K) {
        self.say.0 -= k.dt;
        if self.s.won() {
            self.end += k.dt;
        } else {
            let me = *self.s.path.last().unwrap();
            for (ks, d) in [([KeyCode::Left, KeyCode::A], (-1, 0)), ([KeyCode::Right, KeyCode::D], (1, 0)), ([KeyCode::Up, KeyCode::W], (0, -1)), ([KeyCode::Down, KeyCode::S], (0, 1))] {
                if ks.iter().any(|q| is_key_pressed(*q)) {
                    self.go(k, if k.up { (me.0 + d.1, me.1 + d.0) } else { (me.0 + d.0, me.1 + d.1) });
                }
            }
            if is_key_pressed(KeyCode::Z) || is_key_pressed(KeyCode::Backspace) {
                self.s.back();
                k.play("back");
            }
            if k.held {
                let c = self.cell();
                let o = self.at((0, 0)) - vec2(c, c) / 2.;
                let q = ((k.m - o) / c).floor();
                let q = if k.up { (q.y as i32, q.x as i32) } else { (q.x as i32, q.y as i32) };
                if q != self.last {
                    self.last = q;
                    let me = *self.s.path.last().unwrap();
                    if q != me && self.s.at(q).is_some() {
                        self.go(k, q);
                    }
                }
            } else {
                self.last = (-9, -9);
            }
            if k.test.is_some() {
                self.auto += k.dt;
                if self.auto > 0.2 {
                    self.auto = 0.;
                    let (_, sol, _) = self.s.solve(1, 3_000_000);
                    if let Some(q) = sol.get(self.s.path.len()) {
                        self.go(k, *q);
                    }
                }
            }
        }
        let t = self.at(*self.s.path.last().unwrap());
        let d = t - self.pos;
        if d.length() > 600. {
            self.pos = t;
        }
        self.pos += d * (k.dt * 16.).min(1.);
        self.walk += d.length() * (k.dt * 16.).min(1.);
        if d.x.abs() > 2. {
            self.fx = d.x.signum();
        }
    }
    fn draw(&mut self, k: &mut K) {
        // a cold evening room
        let warm = self.s.path.len() as f32 / self.s.cells as f32;
        vgrad(0., 0., k.w, k.h, mix(rgb(0x6d8fc4), rgb(0xf3b27a), warm), mix(rgb(0x9db8dc), rgb(0xffe0b0), warm));
        for i in 0..60 {
            let f = (h01(i) + k.t * 0.03 * (1. + h01(i + 9))).fract();
            ell(h01(i + 70) * k.w + (k.t + i as f32).sin() * 12., f * k.h, 3.5, 3.5, 0., al(WHITE, 0.55 * (1. - warm)));
        }
        let c = self.cell();
        let a = self.at((0, 0)) - vec2(c, c) / 2.;
        let (bw, bh) = if k.up { (self.s.h, self.s.w) } else { (self.s.w, self.s.h) };
        obox(a.x - 14., a.y - 14., bw as f32 * c + 28., bh as f32 * c + 28., 24., rgb(0xa9805e));
        let pal = [0xff9fb2, 0xffcf7a, 0x9fdcc2, 0xb9b2f0, 0xffb58a, 0x9fd0f5];
        for y in 0..self.s.h {
            for x in 0..self.s.w {
                let q = self.at((x, y));
                let i = self.s.path.iter().position(|p| *p == (x, y));
                let l = vec2(q.x - c / 2. + 2., q.y - c / 2. + 2.);
                let w = c - 4.;
                match (self.s.at((x, y)), i) {
                    (None, _) => {
                        rrect(l.x, l.y, w, w, 10., rgb(0x8d6a4e));
                        if (x * 7 + y * 3) % 2 == 0 {
                            toon(q + vec2(0., c * 0.36), c / 88., 1., 0., |p| {
                                for (i, a) in [-0.8f32, 0., 0.8].iter().enumerate() {
                                    p.ell(a.sin() * 18., -44. - a.cos() * 14., 9., 17., *a, if i == 1 { rgb(0x5dbb6c) } else { rgb(0x4aa65c) });
                                }
                                p.poly(&[(-19., -34.), (19., -34.), (14., 0.), (-14., 0.)], rgb(0xe0805a));
                            });
                        } else {
                            toon(q + vec2(0., c * 0.3), c / 88., 1., 0., |p| {
                                p.poly(&[(-27., -44.), (27., -44.), (27., 0.), (-27., 0.)], rgb(0xb98d5c));
                                p.d_poly(&[(-4., -44.), (4., -44.), (4., 0.), (-4., 0.)], rgb(0xe3c08b));
                                p.d_line(&[(-24., -30.), (24., -30.)], 1.4, INK);
                            });
                        }
                    }
                    (_, None) => {
                        rrect(l.x, l.y, w, w, 10., rgb(0xc3d6ea));
                        ell(q.x - c * 0.2, q.y - c * 0.22, c * 0.12, c * 0.05, -0.5, al(WHITE, 0.8));
                    }
                    (_, Some(i)) => {
                        let col = rgb(pal[i % 6]);
                        rrect(l.x, l.y, w, w, 10., col);
                        rrect(l.x + 6., l.y + 6., w - 12., w - 12., 7., mix(col, WHITE, 0.3));
                        for j in 0..5 {
                            let f = 10. + j as f32 * (w - 24.) / 4.5;
                            for (sx, sy) in [(f, 3.5), (f, w - 3.5), (3.5, f), (w - 3.5, f)] {
                                ell(l.x + sx, l.y + sy, 2.2, 1.6, 0., WHITE);
                            }
                        }
                    }
                }
            }
        }
        // the way she walked
        let pts: Vec<Vec2> = self.s.path.iter().map(|p| self.at(*p)).collect();
        if pts.len() > 1 {
            ribbon(&pts, 5., 5., al(rgb(0xff5d8c), 0.7));
        }
        if let Some(h) = self.hint {
            let q = self.at(h);
            glow(q.x, q.y, c * 0.7, c * 0.7, al(rgb(0xfff06a), 0.7 + 0.3 * (k.t * 6.).sin()));
            heart(q.x, q.y, 14., rgb(0xff5d6c));
        }
        let sc = c / 88.;
        for y in 0..self.s.h {
            for x in 0..self.s.w {
                if let Some(f) = self.s.at((x, y)).filter(|f| *f > 0) {
                    let q = self.at((x, y));
                    let ok = self.s.path.contains(&(x, y));
                    let at = q + vec2(if ok { -c * 0.12 } else { 0. }, c * 0.3);
                    if f == self.s.friends {
                        // the last one is somebody of the family
                        let mut l = Look::new(k.t);
                        l.sad = !ok;
                        l.happy = ok;
                        dog(at, sc, -1., [PUPPY, WINNIE, JENNY, SNOOPY][self.n % 4], &l);
                    } else {
                        friend(at, sc * 1.05, if ok { 1. } else { -1. }, (f as usize + self.n) as u8 % 5, 0., ok, k.t);
                    }
                    let b = q + vec2(c * 0.33, -c * 0.32);
                    heart(b.x, b.y, 13. * sc.max(0.8), if ok { rgb(0xff5d6c) } else { WHITE });
                    k.ctext(&f.to_string(), b.x, b.y - 1., 21. * sc.max(0.8), if ok { WHITE } else { INK });
                }
            }
        }
        let mut l = Look::new(k.t);
        let far = self.at(*self.s.path.last().unwrap()).distance(self.pos) > 3.;
        l.moving = far;
        l.walk = self.walk;
        l.happy = self.s.at(*self.s.path.last().unwrap()).unwrap_or(0) > 0;
        dog(self.pos + vec2(if l.happy { c * 0.14 } else { 0. }, c * 0.32), sc * 1.05, self.fx, JOY, &l);
        k.draw_parts();
        if self.say.0 > 0. {
            k.bubble(&self.say.1, self.pos.x, self.pos.y - c * 0.5, 28., CREAM);
        }
        if !self.s.won() {
            let l = k.tr("Back", "Lùi lại");
            if k.button(98., k.h - 44., 150., 48., l, CREAM) {
                self.s.back();
            }
            let l = k.tr("Hint", "Gợi ý");
            if k.button(k.w - 98., k.h - 44., 150., 48., l, rgb(0xfff0a8)) {
                let (_, sol, _) = self.s.solve(1, 3_000_000);
                self.s.hints += 1;
                match sol.get(self.s.path.len()) {
                    Some(q) => self.hint = Some(*q),
                    None => self.say = (3., k.tr("This way does not work. Go back a bit!", "Đường này không được. Lùi lại một chút nhé!").to_string()),
                }
            }
        }
        let t = match self.n {
            0 => k.tr("Step on every cold tile once. The last one is a sad friend: cuddle!", "Bước lên mỗi ô lạnh một lần. Ô cuối cùng có bạn đang buồn: ôm nào!"),
            1 => k.tr("Drag your finger, or use the arrow keys. Z goes one step back.", "Kéo ngón tay, hoặc dùng phím mũi tên. Phím Z lùi một bước."),
            3 => k.tr("Cuddle the friends in order: 1, 2, 3…", "Ôm các bạn theo thứ tự: 1, 2, 3…"),
            _ => "",
        };
        if !self.s.won() {
            tip(k, t);
        }
        obox(14., 12., 150., 46., 18., CREAM);
        heart(42., 36., 12., rgb(0xff5d6c));
        k.text(&format!("{} / {}", self.s.path.len(), self.s.cells), 66., 36., 30., INK);
    }
}

// ---------------------------------------------------------------- Jenny
struct Fly {
    s: fly::Sim,
    old: fly::Sim,
    bot: fly::Bot,
    acc: f32,
}
impl Play for Fly {
    fn done(&self) -> Option<i32> {
        self.s.over.then(|| self.s.stars())
    }
    fn stars3(&self) -> [bool; 3] {
        [true, self.s.time <= seeds::FLY_PAR[self.s.n] as f32, self.s.bumps == 0]
    }
    fn update(&mut self, k: &mut K) {
        let mut d = keys();
        if is_key_down(KeyCode::Space) {
            d.y = -1.;
        }
        if k.stick != Vec2::ZERO {
            d = vec2(k.stick.x * 1.6, if k.stick.y < -0.25 { -1. } else if k.stick.y > 0.6 { 1. } else { 0. });
            d.x = d.x.clamp(-1., 1.);
        } else if d == Vec2::ZERO && k.held && k.inw {
            let q = k.wm - (self.s.p - vec2(0., 24.));
            d.x = (q.x / 60.).clamp(-1., 1.);
            // fly when the finger is above her, hover when it is beside her
            d.y = if q.y < -14. || (q.y < 26. && self.s.v.y > 20.) { -1. } else if q.y > 70. { 1. } else { 0. };
        }
        self.acc += k.dt;
        while self.acc >= DT {
            self.acc -= DT;
            self.old = self.s.clone();
            let d = if k.test.is_some() { self.bot.act(&self.s) } else { d };
            self.s.step(d);
            for e in self.s.ev.clone() {
                use fly::Ev::*;
                match e {
                    Pick(p) => {
                        k.play("pop");
                        k.burst(p - vec2(0., 20.), 6, rgb(0xff6b8b), 130., 3);
                    }
                    Nest(p, n) => {
                        k.play("chime");
                        k.burst(p - vec2(0., 20.), 8 + n * 6, rgb(0xff6b8b), 200., 3);
                    }
                    Bump(p) => {
                        k.play("squeak");
                        k.shake = 0.6;
                        k.burst(p, 9, rgb(0xffcf3a), 180., 1);
                    }
                    Tired => k.play("hm"),
                    Win => {}
                }
            }
        }
    }
    fn draw(&mut self, k: &mut K) {
        let smooth = self.s.smooth(&self.old, (self.acc / DT).clamp(0., 1.));
        let s = &smooth;
        let lv = s.lv.clone();
        let par = seeds::FLY_PAR[s.n] as f32;
        let f = (s.time / par).min(1.);
        look_at(k, s.p, ALL, 390., (0.9, 1.2));
        garden(if s.time > par { 3 } else { 1 }, 560., k.t);
        // the sun goes down slowly
        let sun = vec2(150. + f * 980., 110. + (f * 2. - 1.).powi(2) * 330. * if f > 0.5 { 1.2 } else { 0.2 });
        if s.time <= par {
            draw_rectangle(0., 0., W, 560., al(rgb(0xff8a5c), 0.3 * ((f - 0.5) * 2.).max(0.)));
            glow(sun.x, sun.y, 130., 130., al(rgb(0xfff3b0), 0.7));
            ell(sun.x, sun.y, 36., 36., 0., rgb(0xffe27a));
        }
        for i in 0..5 {
            ell(130. + i as f32 * 270., 566., 90. + h01(i) * 60., 46. + h01(i + 4) * 22., 0., rgb(0x6fb966));
        }
        draw_rectangle(0., 600., W, 120., rgb(0x86c96f));
        for i in 0..40 {
            let x = h01(i * 3) * W;
            draw_line(x, 650. + h01(i) * 60., x - 3., 640. + h01(i) * 60., 2.4, rgb(0x64ab54));
        }
        for (r, w) in &lv.winds {
            for i in 0..7 {
                let g = (k.t * 0.7 + h01(i)).fract();
                let g2 = if w.x > 0. { g } else { 1. - g };
                let y = r.y + 12. + h01(i + 30) * (r.h - 24.);
                let x = r.x + g2 * r.w;
                let pts: Vec<Vec2> = (0..8).map(|j| vec2(x - w.x.signum() * j as f32 * 9., y + (j as f32 * 0.7 + k.t * 5.).sin() * 4.)).collect();
                ribbon(&pts, 3.4, 0.5, al(WHITE, 0.8 * (g * 3.14).sin()));
            }
        }
        for r in &lv.rain {
            for i in 0..22 {
                let y = r.y + 40. + ((h01(i + 60) + k.t * 1.3).fract()) * (r.h - 40.);
                let x = r.x + h01(i) * r.w;
                draw_line(x, y, x - 2., y + 15., 2.6, al(rgb(0x4d9bff), 0.55));
            }
            toon(vec2(r.x + r.w / 2., r.y + 18.), 1., 1., 0., |p| {
                let c = rgb(0x9fb0c9);
                p.ell(-48., 4., 36., 21., 0., c);
                p.ell(46., 4., 38., 22., 0., c);
                p.ell(0., -10., 46., 30., 0., c);
                p.ell(0., 12., 60., 16., 0., c);
            });
        }
        // trees carry the branches
        for (i, q) in lv.plats.iter().enumerate() {
            let x = q.x + q.w / 2.;
            let nest = lv.nests.iter().any(|n| n.x == x);
            let top = q.y;
            toon(vec2(x, 0.), 1., 1., 0., |p| {
                p.poly(&[(-9., top + 14.), (9., top + 14.), (15., 640.), (-15., 640.)], rgb(0x9b6b45));
                let g = [rgb(0x63b56b), rgb(0x79c26a), rgb(0x55a764)][i % 3];
                if nest {
                    p.ell(0., top - 34., q.w * 0.5, 50., 0., g);
                    p.ell(-q.w * 0.3, top - 8., q.w * 0.3, 30., 0., g);
                    p.ell(q.w * 0.3, top - 8., q.w * 0.3, 30., 0., g);
                } else {
                    p.ell(-q.w * 0.44, top + 2., 26., 17., 0.2, g);
                    p.ell(q.w * 0.44, top + 2., 26., 17., -0.2, g);
                }
            });
            obox(q.x, q.y, q.w, 15., 7., rgb(0xb07d50));
            rrect(q.x + 8., q.y + 3., q.w - 16., 4., 2., rgb(0xcf9c6b));
            for j in 0..4 {
                let lx = q.x + 12. + j as f32 * (q.w - 24.) / 3.;
                toon(vec2(lx, q.y + 15.), 0.8, 1., 0., |p| p.ell(0., 5., 8., 5., 0.5, rgb(0x6fbf62)));
            }
        }
        for w in &lv.walls {
            // a small house to fly over
            let c = rgb(0xf0b98a);
            obox(w.x, w.y + 24., w.w, w.h - 24., 4., c);
            let r = [vec2(w.x - 12., w.y + 28.), vec2(w.x + 14., w.y), vec2(w.right() - 14., w.y), vec2(w.right() + 12., w.y + 28.)];
            let mut q = r.to_vec();
            q.push(r[0]);
            stroke(&q, OW, INK);
            fill(&r, rgb(0xc9594a));
            for y in 0..((w.h - 60.) / 56.) as i32 {
                obox(w.x + 20., w.y + 42. + y as f32 * 56., 32., 30., 4., if y % 2 == 0 { rgb(0xffe9a8) } else { rgb(0xbfe3ff) });
            }
        }
        for (j, n) in lv.nests.iter().enumerate() {
            for i in 0..s.in_nest[j] {
                let w = s.in_nest[j] as f32 - 1.;
                chick(vec2(n.x + (i as f32 - w / 2.) * 20., n.y - 12.), 0.95, true, k.t + i as f32 * 0.3);
            }
            toon(*n, 1., 1., 0., |p| {
                p.poly(&[(-44., -20.), (44., -20.), (32., 0.), (-32., 0.)], rgb(0xb98d4e));
                for i in 0..7 {
                    let x = -36. + i as f32 * 12.;
                    p.d_line(&[(x, -16.), (x + 9., -4.)], 1.6, if i % 2 == 0 { rgb(0x8a6333) } else { rgb(0xe0bd7c) });
                }
            });
        }
        for (i, c) in lv.chicks.iter().enumerate() {
            if s.st[i] == 0 {
                chick(*c, 1.15, false, k.t + i as f32);
                if (k.t * 0.6 + i as f32 * 0.37).fract() < 0.4 {
                    k.otext(k.tr("peep!", "chíp!"), c.x, c.y - 44., 22., CREAM);
                }
            }
        }
        for i in 0..lv.bees.len() {
            let b = s.bee(i);
            let (p, q, _) = lv.bees[i];
            let n = (p.distance(q) / 24.) as i32;
            for j in 0..n {
                let m = p.lerp(q, j as f32 / n as f32);
                ell(m.x, m.y, 2., 2., 0., al(WHITE, 0.6));
            }
            bee(b, if (k.t * 0.6 + i as f32).sin() > 0. { 1. } else { -1. }, k.t);
        }
        let mut l = Look::new(k.t);
        l.moving = s.ground && s.v.x.abs() > 20.;
        l.walk = s.walk;
        l.fan = ((s.spin - 8.) / 24.).clamp(0., 1.);
        l.sad = s.inv > 0.7;
        l.happy = s.load() > 0;
        let blink = s.inv > 0. && (k.t * 12.).fract() < 0.4;
        if !blink {
            dog_tilt(s.p, 1.12, s.fx, JENNY, &l, if s.ground { 0. } else { (s.v.x / 900.).clamp(-0.3, 0.3) }, s.ground);
            for i in 0..s.load() {
                chick(s.p + vec2(s.fx * (-4. - i as f32 * 13.), -33.), 0.85, true, k.t + i as f32 * 0.4);
            }
        }
        k.draw_parts();
        // strength of the tail
        let e = s.energy.max(0.);
        let q = s.p - vec2(32., 92.);
        if e < 0.98 {
            obox(q.x, q.y, 64., 9., 4., rgb(0x5a4a5c));
            rrect(q.x + 1., q.y + 1., 62. * e, 7., 3., if e > 0.35 { rgb(0x7fe0a0) } else { rgb(0xff8a5c) });
        }
        if s.tired {
            k.bubble(k.tr("Phew… my tail is tired", "Phù… mỏi đuôi quá"), s.p.x, s.p.y - 96., 24., CREAM);
        }
        k.frame();
        if self.done().is_none() {
            for (i, c) in lv.chicks.iter().enumerate() {
                if s.st[i] == 0 {
                    sign(k, *c, 0xfff7e3, |q| chick(q + vec2(0., 11.), 0.8, false, k.t));
                }
            }
            if s.load() > 0 {
                for n in &lv.nests {
                    sign(k, *n - vec2(0., 10.), 0x9be08a, |q| heart(q.x, q.y, 10., rgb(0xff5d6c)));
                }
            }
        }
        pad(k);
        let t = match s.n {
            0 if s.time < 9. => k.tr("Hold Up (or Space, or a finger above Jenny) and her tail spins: she flies!", "Giữ phím Lên (hay Space, hay ngón tay phía trên Jenny): đuôi quay tít và bay!"),
            0 => k.tr("Pick up the fallen baby birds and bring them to the nest.", "Đón chim non bị rơi và đưa các bé về tổ."),
            1 if s.time < 12. => k.tr("The tail gets tired. Rest on the ground or on a branch.", "Đuôi cũng biết mỏi. Hãy nghỉ trên đất hoặc trên cành cây."),
            4 if s.time < 10. => k.tr("Bees are only busy. Do not bump into them!", "Ong chỉ đang bận thôi. Đừng va vào ong nhé!"),
            10 if s.time < 10. => k.tr("The wind pushes. Use it!", "Gió đẩy đấy. Hãy tận dụng!"),
            11 if s.time < 10. => k.tr("Jenny is stronger now: she can carry two.", "Jenny khoẻ hơn rồi: chở được hai bé."),
            14 if s.time < 10. => k.tr("Rain makes the tail wet and tired.", "Mưa làm ướt đuôi, nhanh mỏi hơn."),
            _ => "",
        };
        if self.done().is_none() {
            tip(k, t);
        }
        obox(14., 12., 150., 46., 18., CREAM);
        chick(vec2(42., 48.), 1.05, true, 0.);
        k.text(&format!("{} / {}", s.st.iter().filter(|q| **q == 2).count(), s.st.len()), 70., 36., 30., INK);
    }
}

// ---------------------------------------------------------------- Puppy
struct Run {
    s: run::Sim,
    old: run::Sim,
    bot: run::Bot,
    acc: f32,
    end: f32,
    tilt: f32,
    flat: f32,
}
const RX: f32 = 270.;
const RY: f32 = 590.;
impl Play for Run {
    fn done(&self) -> Option<i32> {
        if self.s.over && self.s.hearts <= 0 { Some(0) } else if self.end > 3.4 { Some(self.s.stars()) } else { None }
    }
    fn stars3(&self) -> [bool; 3] {
        [true, self.s.hearts == 3, self.s.ate >= self.s.need]
    }
    fn update(&mut self, k: &mut K) {
        if self.s.over {
            let was = self.end;
            self.end += k.dt;
            if was < 1.6 && self.end >= 1.6 {
                k.play("win");
                k.burst(vec2(760., RY - 60.), 24, rgb(0xff6b8b), 240., 3);
            }
            return;
        }
        let any = |v: &[KeyCode]| v.iter().any(|q| is_key_down(*q));
        let ok = k.held && (k.m.y > 80. || k.m.x < k.w - 90.);
        // upright: any finger on the left or the right half
        let half = |right: bool| if k.up { k.pts.iter().any(|p| p.y > 120. && (p.x > k.w / 2.) == right) } else { ok && (k.m.x > W * 0.4) == right };
        let j = any(&[KeyCode::Space, KeyCode::Up, KeyCode::W]) || half(true);
        let d = any(&[KeyCode::Down, KeyCode::S]) || half(false);
        self.acc += k.dt;
        while self.acc >= DT {
            self.acc -= DT;
            self.old = self.s.clone();
            let (j, d) = if k.test.is_some() { self.bot.act(&self.s) } else { (j, d) };
            self.s.step(j, d);
            for e in self.s.ev.clone() {
                use run::Ev::*;
                match e {
                    Jump => k.play_v("move", 0.6),
                    Slide => k.play_v("whoosh", 0.25),
                    Eat(x, y) => {
                        k.play_v("pop", 0.5);
                        k.burst(vec2(RX + x - self.s.x, RY - y - 6.), 5, rgb(0xf2b866), 120., 0);
                    }
                    Trip => {
                        k.play("squeak");
                        k.shake = 0.7;
                        k.burst(vec2(RX + 20., RY - 30.), 9, rgb(0xffe07a), 180., 1);
                    }
                    Win | Lose => {}
                }
            }
        }
    }
    fn draw(&mut self, k: &mut K) {
        let smooth = self.s.smooth(&self.old, (self.acc / DT).clamp(0., 1.));
        let s = &smooth;
        let dt = k.dt;
        let place = s.n / 6; // home, garden, village lane, beach, rice field
        let time = [1, 0, 2, 1, 2][place];
        let x0 = s.x;
        let rep = |f: f32, gap: f32| {
            let off = (x0 * f).rem_euclid(gap);
            let first = (x0 * f / gap).floor() as i32;
            (0..(W / gap) as i32 + 3).map(move |i| (i as f32 * gap - off - gap * 0.5, first + i)).collect::<Vec<_>>()
        };
        look_at(k, vec2(RX + (self.end * 420.).min(300.) + 290., 400.), Rect::new(0., 90., W, 630.), 330., (0.8, 0.85));
        let (a, b) = sky(time);
        vgrad(0., 0., W, 512., a, b);
        match place {
            0 => {
                draw_rectangle(0., 0., W, 500., rgb(0xf3d9a4));
                for (x, _) in rep(0.5, 60.) {
                    draw_rectangle(x, 0., 24., 480., al(WHITE, 0.2));
                }
                for (x, i) in rep(0.5, 430.) {
                    if i % 2 == 0 {
                        obox(x - 80., 120., 160., 190., 8., rgb(0xfff3e0));
                        vgrad(x - 68., 132., 136., 166., rgb(0x6cc3f2), rgb(0xd3f1ff));
                        ell(x, 300., 60., 26., 0., rgb(0x6cb56a));
                        draw_rectangle(x - 4., 132., 8., 166., rgb(0xfff3e0));
                    } else {
                        furniture((x - 80., 420., 160., 60., [Solid::Books, Solid::Sofa, Solid::Cupboard][(i / 2).rem_euclid(3) as usize]));
                    }
                }
                draw_rectangle(0., 482., W, 18., rgb(0xfff3e0));
                draw_rectangle(0., 498., W, H, rgb(0xd9a066));
            }
            1 => {
                for (x, i) in rep(0.25, 300.) {
                    ell(x, 480., 240., 90. + h01(i) * 60., 0., rgb(0x9bd694));
                }
                for (x, i) in rep(0.55, 260.) {
                    tree(x, 498., 1.25 + h01(i) * 0.4, i);
                }
                draw_rectangle(0., 494., W, H, rgb(0x86c96f));
            }
            2 => {
                for (x, i) in rep(0.4, 250.) {
                    let h = 170. + h01(i) * 90.;
                    let c = [rgb(0xffd98a), rgb(0xf6b5a0), rgb(0xa9d8d0), rgb(0xf7e6b5)][i.rem_euclid(4) as usize];
                    obox(x - 105., 500. - h, 210., h + 10., 4., c);
                    obox(x - 118., 488. - h, 236., 20., 4., rgb(0xb8563f));
                    obox(x - 28., 410., 56., 90., 4., rgb(0x8a5a3c));
                    for w in [-70., 48.] {
                        obox(x + w - 6., 520. - h, 40., 44., 4., rgb(0x5fa07a));
                    }
                    // lanterns
                    draw_line(x - 125., 470. - h, x + 125., 476. - h, 2.5, INK);
                    for j in 0..3 {
                        let q = vec2(x - 70. + j as f32 * 70., 494. - h);
                        ell(q.x, q.y, 14. + OW, 17. + OW, 0., INK);
                        ell(q.x, q.y, 14., 17., 0., [rgb(0xff6b57), rgb(0xffd23f), rgb(0x64b6e8)][j]);
                    }
                }
                draw_rectangle(0., 498., W, H, rgb(0xd9b48c));
            }
            3 => {
                draw_rectangle(0., 330., W, 180., rgb(0x3fa9d8));
                for (x, i) in rep(0.3, 170.) {
                    ell(x, 350. + h01(i) * 120., 46., 3., 0., al(WHITE, 0.6));
                }
                for (x, i) in rep(0.2, 620.) {
                    // round basket boat
                    toon(vec2(x, 400. + h01(i) * 40. + (k.t * 1.6).sin() * 4.), 1.3, 1., 0., |p| {
                        p.ell(0., 0., 44., 17., 0., rgb(0xb98d5c));
                        p.d_ell(0., -4., 36., 10., 0., rgb(0x7d5a35));
                    });
                }
                draw_rectangle(0., 490., W, H, rgb(0xf7e0a6));
                for (x, i) in rep(0.6, 420.) {
                    toon(vec2(x, 510.), 1.3 + h01(i) * 0.3, if i % 2 == 0 { 1. } else { -1. }, 0., |p| {
                        p.limb(&[(0., 0.), (8., -70.), (26., -140.)], 7., rgb(0xb98d5c));
                        for a in [-2.7f32, -2.1, -1.2, -0.5, 0.2] {
                            p.limb(&[(26., -142.), (26. + a.cos() * 34., -148. + a.sin() * 26.), (26. + a.cos() * 60., -130. + a.sin() * 26.)], 5., rgb(0x57ad5e));
                        }
                    });
                }
            }
            _ => {
                for (x, i) in rep(0.15, 330.) {
                    fill(&[vec2(x - 230., 420.), vec2(x, 250. - h01(i) * 90.), vec2(x + 230., 420.)], rgb(0x8fae9d));
                }
                draw_rectangle(0., 410., W, 100., rgb(0xb7d86a));
                for (x, i) in rep(0.5, 26.) {
                    for r in 0..3 {
                        let y = 436. + r as f32 * 28.;
                        draw_line(x, y, x - 4. + (k.t * 2. + i as f32).sin() * 2., y - 17., 3., rgb(0x7fb543));
                    }
                }
                draw_rectangle(0., 494., W, H, rgb(0xc79a68));
            }
        }
        draw_rectangle(0., RY - 2., W, 5., al(INK, 0.55));
        draw_rectangle(0., RY + 3., W, H, al(INK, 0.1));
        for (x, i) in rep(1., 90.) {
            ell(x + h01(i) * 50., RY + 26. + h01(i + 7) * 80., 20., 4., 0., al(INK, 0.14));
        }
        for (i, (_, o)) in s.obs.iter().enumerate() {
            let x = RX + s.ob_x(i) - x0;
            if !(-220. ..W + 60.).contains(&x) {
                continue;
            }
            use run::Ob::*;
            let v = i % 3;
            match o {
                Low => {
                    ell(x + 23., RY, 32., 7., 0., al(INK, 0.22));
                    match v {
                        0 => {
                            // bucket
                            toon(vec2(x + 23., RY), 1., 1., 0., |p| {
                                p.limb(&[(-20., -38.), (0., -52.), (20., -38.)], 1.6, rgb(0x8f99a8));
                                p.poly(&[(-23., -40.), (23., -40.), (17., 0.), (-17., 0.)], rgb(0x4d9bff));
                                p.d_line(&[(-20., -30.), (20., -30.)], 2., rgb(0xbfe3ff));
                            })
                        }
                        1 => toon(vec2(x + 23., RY), 1., 1., 0., |p| {
                            // slippers
                            for (a, y) in [(0., -8.), (3., -26.)] {
                                p.ell(a, y, 25., 9., 0., rgb(0xff9ad5));
                                p.ell(a + 9., y - 6., 13., 8., 0., rgb(0xd95fa6));
                            }
                        }),
                        _ => toon(vec2(x + 23., RY), 1., 1., 0., |p| {
                            p.poly(&[(-24., -40.), (24., -40.), (24., 0.), (-24., 0.)], rgb(0xc99a62));
                            p.d_line(&[(-22., -27.), (22., -27.)], 1.6, INK);
                            p.d_line(&[(-22., -13.), (22., -13.)], 1.6, INK);
                        }),
                    }
                }
                Tall => {
                    ell(x + 22., RY, 36., 8., 0., al(INK, 0.22));
                    toon(vec2(x + 22., RY), 1., 1., 0., |p| {
                        for (j, c) in [0xff8066, 0x64b6e8, 0xffd166, 0x8fd694].iter().enumerate() {
                            let y = -22. * j as f32;
                            let d = [0., 3., -3., 1.][j];
                            p.poly(&[(-25. + d, y - 21.), (24. + d, y - 21.), (24. + d, y - 1.), (-25. + d, y - 1.)], rgb(*c));
                            p.d_line(&[(-20. + d, y - 11.), (12. + d, y - 11.)], 1.5, WHITE);
                        }
                    });
                }
                Puddle => {
                    ell(x + 65., RY + 9., 72. + OW, 13. + OW, 0., INK);
                    ell(x + 65., RY + 9., 72., 13., 0., rgb(0x5fb6ea));
                    ell(x + 45., RY + 6., 26., 4., 0., al(WHITE, 0.7));
                }
                Bar => {
                    // washing on a line, or a broom somebody holds
                    draw_line(x + 6., RY - 250., x + 6., RY - 40., 0., INK);
                    obox(x - 70., RY - 208., 200., 6., 3., rgb(0x9b6b45));
                    for (q, c) in [(-8., 0xf2f7ff), (0., [0xff9fb2, 0x9fdcc2, 0xffcf7a][v])] {
                        if q == 0. {
                            let sw = (k.t * 2. + i as f32).sin() * 3.;
                            let p = [vec2(x - 4., RY - 202.), vec2(x + 64., RY - 202.), vec2(x + 66. + sw, RY - 46.), vec2(x - 6. + sw, RY - 46.)];
                            let mut o = p.to_vec();
                            o.push(p[0]);
                            stroke(&o, OW, INK);
                            fill(&p, rgb(c));
                            for j in 0..5 {
                                let y = RY - 184. + j as f32 * 28.;
                                draw_line(x + 2., y, x + 58., y, 6., al(WHITE, 0.45));
                            }
                        }
                    }
                    for q in [x - 66., x + 124.] {
                        obox(q - 4., RY - 214., 8., 214., 3., rgb(0x9b6b45));
                    }
                }
                Ball => {
                    ell(x + 20., RY, 24., 6., 0., al(INK, 0.22));
                    let r = -x / 20.;
                    toon(vec2(x + 20., RY - 21.), 1., 1., r, |p| {
                        p.ell(0., 0., 21., 21., 0., rgb(0xff6b57));
                        p.d_poly(&[(0., 0.), (20., -5.), (14., 14.)], WHITE);
                        p.d_poly(&[(0., 0.), (-14., 14.), (-20., -5.)], rgb(0xffd23f));
                        p.d_poly(&[(0., 0.), (-6., -20.), (7., -19.)], rgb(0x64b6e8));
                    });
                }
            }
        }
        for (i, (x, y, got)) in s.food.iter().enumerate() {
            let x = RX + x - x0;
            if !got && (-40. ..W + 40.).contains(&x) {
                biscuit(vec2(x, RY - y - 8. + (k.t * 4. + i as f32).sin() * 3.), 1.);
            }
        }
        // the goal: mum Jenny and a hungry little dog
        let gx = RX + s.end - x0 + 340.;
        let e = self.end;
        if gx < W + 200. {
            let mut l = Look::new(k.t);
            l.happy = true;
            l.fan = 0.6;
            dog(vec2(gx + 260., RY), 1.5, -1., JENNY, &l);
            let fed = e > 1.6 && s.ate >= s.need;
            friend(vec2(gx + 110., RY), 1.5, -1., 1, 0., fed, k.t);
            if !fed {
                k.bubble("…", gx + 110., RY - 78., 26., WHITE);
            }
            toon(vec2(gx + 58., RY + 6.), 1.3, 1., 0., |p| {
                p.poly(&[(-20., -11.), (20., -11.), (14., 0.), (-14., 0.)], rgb(0x4d9bff));
                p.d_line(&[(-15., -6.), (15., -6.)], 1.6, WHITE);
            });
            if e > 0.6 {
                for i in 0..(((e - 0.6) * 9.) as i32).min(if s.ate >= s.need { 7 } else { 2 }) {
                    biscuit(vec2(gx + 38. + (i % 4) as f32 * 13., RY - 14. - (i / 4) as f32 * 10.), 0.9);
                }
            }
        }
        let px = RX + (e * 420.).min(300.);
        let mut l = Look::new(k.t);
        l.moving = !s.over || e < 0.71;
        l.walk = x0 * 0.5 + e * 210.;
        let ease = |k: f32| 1. - (-k * dt).exp();
        self.flat += ((s.slide > 0. && s.y <= 0.) as i32 as f32 - self.flat) * ease(22.);
        self.tilt += (if s.y > 0. { (-s.vy / 2400.).clamp(-0.2, 0.2) } else { 0. } - self.tilt) * ease(12.);
        l.slide = self.flat;
        l.sad = s.inv > 1.;
        l.happy = e > 0.8;
        if !(s.inv > 0. && (k.t * 12.).fract() < 0.35) {
            if s.y > 0. {
                ell(px, RY + 1., 22., 5., 0., al(INK, 0.2));
            }
            dog_tilt(vec2(px, RY - s.y), 1.62, 1., PUPPY, &l, self.tilt, s.y <= 0.);
        }
        if l.moving && s.y <= 0. {
            for i in 0..3 {
                let f = (k.t * 3. + i as f32 / 3.).fract();
                ell(px - 40. - f * 50., RY - 6. - f * 12., 8. * (1. - f) + 2., 6. * (1. - f) + 2., 0., al(WHITE, 0.6 * (1. - f)));
            }
        }
        k.draw_parts();
        if e > 1.6 {
            k.bubble(if s.ate >= s.need { k.tr("For you!", "Cho bạn này!") } else { k.tr("I only have a little…", "Tớ chỉ còn một ít…") }, px, RY - 84., 30., CREAM);
        }
        k.frame();
        if let (Some((_, y)), false) = (k.window(), s.over) {
            // two big buttons for the thumbs
            let y = y + 92.;
            let h = (k.h - 16. - y).min(400.);
            for (x, right) in [(k.w * 0.25, false), (k.w * 0.75, true)] {
                let on = k.pts.iter().any(|p| p.y > 120. && (p.x > k.w / 2.) == right);
                let c = if right { rgb(0xffd23f) } else { rgb(0x9ad4ff) };
                let dy = if on { 8. } else { 0. };
                obox(x - 164., y + 10., 328., h - 10., 40., dark(c, 0.35));
                obox(x - 164., y + dy, 328., h - 14., 40., if on { mix(c, WHITE, 0.3) } else { c });
                let m = vec2(x, y + dy + h * 0.38);
                let g = if right { -1. } else { 1. };
                fill(&[m + vec2(-46., -26. * g), m + vec2(46., -26. * g), m + vec2(0., 34. * g)], INK);
                let t = if right { k.tr("Jump", "Nhảy") } else { k.tr("Slide", "Trượt") };
                k.ctext(t, x, y + dy + h * 0.72, k.fit(t, 40., 280.), INK);
            }
        }
        let t = match s.n {
            0 if s.time < 8. => k.tr("Jump: Space, Up, or tap the right side. Hold for a higher jump.", "Nhảy: Space, phím Lên, hoặc chạm bên phải. Giữ lâu nhảy cao hơn."),
            0 => k.tr("Collect biscuits. Somebody hungry waits at the end.", "Nhặt bánh nhé. Cuối đường có bạn đang đói."),
            1 if s.time < 8. => k.tr("Slide: Down, or hold the left side.", "Trượt: phím Xuống, hoặc giữ bên trái."),
            9 if s.time < 8. => k.tr("Tall books: hold the jump!", "Chồng sách cao: giữ lâu để nhảy cao!"),
            14 if s.time < 8. => k.tr("Look out, rolling balls!", "Coi chừng bóng lăn!"),
            _ => "",
        };
        if !s.over {
            tip(k, t);
        }
        hearts(s.hearts, 3, 32., 32.);
        obox(14., 56., 190., 22., 10., CREAM);
        let f = (x0 / s.end).min(1.);
        rrect(17., 59., 184. * f, 16., 7., rgb(0xffd166));
        biscuit(vec2(38., 104.), 1.);
        k.otext(&format!("{} / {}", s.ate, s.need), 106., 104., 28., if s.ate >= s.need { rgb(0x9be08a) } else { CREAM });
    }
}

fn start(g: usize, n: usize) -> Box<dyn Play> {
    let seed = (macroquad::miniquad::date::now() as u64 % 100000) as u32;
    match g {
        0 => Box::new(Sneak { old: sneak::Sim::new(n, seed), s: sneak::Sim::new(n, seed), bot: Default::default(), acc: 0., lamp: 0., froze: 0., hello: 4.5, bang: None }),
        1 => Box::new(Guard { old: guard::Sim::new(n), s: guard::Sim::new(n), acc: 0., woof: 0., at: Vec2::ZERO }),
        2 => {
            let mut q = Quilt { s: quilt::Sim::new(n), n, hint: None, say: (0., String::new()), end: 0., last: (-9, -9), auto: 0., pos: Vec2::ZERO, fx: 1., walk: 0. };
            q.pos = q.at(q.s.path[0]);
            Box::new(q)
        }
        3 => Box::new(Fly { old: fly::Sim::new(n), s: fly::Sim::new(n), bot: Default::default(), acc: 0. }),
        5.. => together::start(g, n),
        _ => Box::new(Run { old: run::Sim::new(n), s: run::Sim::new(n), bot: Default::default(), acc: 0., end: 0., tilt: 0., flat: 0. }),
    }
}

/// Home: the whole family in the living room. A dog opens its game.
fn hub(k: &mut K) -> Option<i32> {
    let up = k.up;
    // upright: the living room on top, the games below it in two columns
    let top = if up { k.h - 160. - ((k.h * 0.67 - 160.) / 3.).max(246.) * 3. } else { H };
    if up {
        desk(k);
        let low = 440. - (420. - top).clamp(0., 64.);
        k.view(0., top, 0.92, vec2(640., low - top / 1.84), Rect::new(0., -400., W, 1200.));
        draw_rectangle(0., -400., W, 410., rgb(0xf3d9a4));
    }
    room(0, 1, &[255., 400., 640., 880., 1025.], &[], k.t);
    let sum: i32 = (0..GAMES).map(|g| total(k, g)).sum();
    // the man and the woman on the sofa
    furniture((520., 262., 240., 62., Solid::Sofa));
    let mut o = Pose::new(k.t);
    o.fx = 1.;
    o.sit = true;
    person(vec2(590., 312.), 1.2, true, false, &o);
    o.fx = -1.;
    person(vec2(690., 312.), 1.2, false, true, &o);
    // friends who moved in
    for (i, need) in MOVE_IN.iter().enumerate() {
        let p = [vec2(230., 372.), vec2(1020., 330.), vec2(360., 316.), vec2(900., 312.), vec2(1090., 376.)][i];
        let p = if up { [vec2(330., 392.), vec2(975., 330.), vec2(405., 316.), vec2(870., 312.), vec2(930., 396.)][i] } else { p };
        if sum >= *need || k.test.is_some() {
            friend(p, 1., if p.x < 640. { 1. } else { -1. }, i as u8, 0., true, k.t + i as f32);
        }
    }
    k.frame();
    let t = k.tr("THE BEAGLE GAME", "GIA ĐÌNH BEAGLE");
    let z = if up { k.fit(t, 84., k.w - 60.) } else { 84. };
    k.title(t, k.w / 2., if up && top < 420. { 64. } else if up { 92. } else { 78. }, z, &[rgb(0xffd23f), rgb(0xff8a5c), rgb(0xff9ad5)]);
    let mut out = None;
    for g in 0..5 {
        let row = (k.h - top - 160.) / 3.;
        let (x, y) = if up { (k.w / 2. + ((g % 2) as f32 - 0.5) * 350., top + 26. + row * (g / 2) as f32 + row / 2. + 18.) } else { (148. + g as f32 * 246., 542.) };
        let id = WHO[g];
        let hot = if up { (k.m.x - x).abs() < 166. && (k.m.y - y + 18.).abs() < row / 2. - 6. } else { (k.m.x - x).abs() < 112. && k.m.y > 392. && k.m.y < 640. } && !k.busy();
        let pop = ease_back((k.ui_t * 2.2 - g as f32 * 0.1).clamp(0.01, 1.));
        let gr = if hot { 4. } else { 0. };
        let c = rgb(COLS[g]);
        let (cw, ct, ch) = if up { (332., y - 18. - row / 2. + 8., row - 20.) } else { (220., 402., 230.) };
        obox(x - cw / 2. - gr, ct + 7., cw + gr * 2., ch + 2., 26., dark(c, 0.35));
        obox(x - cw / 2. - gr, ct - gr, cw + gr * 2., ch + gr, 26., if hot { mix(c, WHITE, 0.2) } else { c });
        ell(x, y - 14., 84., 17., 0., mix(c, WHITE, 0.5));
        let mut l = Look::new(k.t);
        l.happy = hot;
        l.moving = id == PUPPY || (hot && id != JOY);
        l.walk = if l.moving { k.t * 165. } else { 0. };
        l.fan = if id == JENNY { 0.75 } else { 0. };
        dog(vec2(x - 6., y - 10.), if id == SNOOPY { 1.65 } else { 1.85 } * pop, 1., id, &l);
        if id == WINNIE {
            sausage(vec2(x + 70., y - 18.), -0.2, 1.3);
        } else if id == JOY {
            heart(x + 76., y - 80. + (k.t * 3.).sin() * 4., 11., rgb(0xff5d6c));
        }
        k.ctext(NAMES[id], x, y + 26., 36., INK);
        let t = k.tr(GAME[g].0, GAME[g].1);
        k.ctext(t, x, y + 56., k.fit(t, if up { 26. } else { 22. }, cw - 20.), rgb(0x5a4452));
        star(x - 34., y + 78., 9., 0., true);
        k.text(&format!("{} / 90", total(k, g)), x - 18., y + 79., 20., INK);
        if hot && k.click {
            k.click = false;
            k.play("bark");
            out = Some(10 + g as i32);
        }
    }
    if up {
        // the sixth card: all five together
        let row = (k.h - top - 160.) / 3.;
        let (x, y) = (k.w / 2. + 175., top + 26. + row * 2.5);
        let hot = (k.m.x - x).abs() < 166. && (k.m.y - y).abs() < row / 2. - 6. && !k.busy();
        let c = rgb(0xffd23f);
        let gr = if hot { 4. } else { 0. };
        obox(x - 166. - gr, y - row / 2. + 15., 332. + gr * 2., row - 18., 26., dark(c, 0.35));
        obox(x - 166. - gr, y - row / 2. + 8. - gr, 332. + gr * 2., row - 20. + gr, 26., if hot { mix(c, WHITE, 0.3) } else { c });
        ell(x, y + 12., 140., 16., 0., mix(c, WHITE, 0.5));
        together::pack(vec2(x, y + 14.), 0.72, k.t);
        let t = k.tr("All five together: 7 games", "Cả năm cùng chơi: 7 trò");
        let l = wrap(k, t, 27., 300.);
        for (i, t) in l.iter().enumerate() {
            k.ctext(t.trim_end(), x, y + 62. + (i as f32 - (l.len() as f32 - 1.) / 2.) * 31., k.fit(t, 27., 310.), INK);
        }
        if hot && k.click {
            k.click = false;
            k.play("bark");
            out = Some(2);
        }
    }
    let l = k.tr("All five together: 7 games", "Cả năm cùng chơi: 7 trò");
    if !up && k.button(W / 2., 366., 420., 54., l, rgb(0xffd23f)) {
        out = Some(2);
    }
    let l = k.tr("Our family", "Gia đình mình");
    if if up { k.button(k.w - 186., k.h - 104., 326., 52., l, rgb(0xff9ad5)) } else { k.button(W / 2. + 50., H - 34., 230., 48., l, rgb(0xff9ad5)) } {
        out = Some(1);
    }
    let l = if cfg!(feature = "store") { k.tr("Privacy", "Riêng tư") } else if WEB { k.tr("More games", "Trò khác") } else { k.tr("Quit", "Thoát") };
    if k.button(98., k.h - if up { 44. } else { 34. }, 150., 48., l, CREAM) {
        k.leave();
    }
    let (sx, sy, sw) = if up { (23., k.h - 104., 326.) } else { (196., H - 34., 250.) };
    obox(sx, sy - 24., sw, 48., 18., CREAM);
    heart(sx + 26., sy, 12., rgb(0xff5d6c));
    let next = MOVE_IN.iter().find(|m| **m > sum);
    let t = match next {
        Some(m) => format!("{sum} / {m}  {}", k.tr("new friend", "bạn mới")),
        None => format!("{sum} / 1080"),
    };
    k.text(&t, sx + 48., sy, k.fit(&t, 23., sw - 60.), INK);
    if k.corner() {
        out = Some(3);
    }
    out
}
fn family(k: &mut K) -> bool {
    let t = k.t;
    wallpaper(k, 640., |_| garden(1, 210., t));
    k.otext(k.tr("Our family", "Gia đình mình"), k.w / 2., 62., 60., rgb(0xffd23f));
    for (i, id) in [SNOOPY, JOY, WINNIE, JENNY, PUPPY].iter().enumerate() {
        let x = 148. + i as f32 * 246.;
        let ((a, b), lines) = CARD[*id];
        if k.up {
            // one card below the other: the dog on the left, words on the right
            let h = (k.h - 184.) / 5.;
            let y = 104. + h * i as f32;
            obox(20., y + 7., k.w - 40., h - 16., 26., rgb(0xc9a98a));
            obox(20., y, k.w - 40., h - 16., 26., CREAM);
            let m = y + (h - 16.) / 2.;
            ell(140., m + 62., 92., 17., 0., rgb(0xe8f3d0));
            let mut l = Look::new(k.t);
            l.happy = *id == JOY;
            l.fan = if *id == JENNY { 0.8 } else { 0. };
            l.moving = *id == PUPPY;
            l.walk = if l.moving { k.t * 165. } else { 0. };
            dog(vec2(138., m + 62.), if *id == SNOOPY { 1.75 } else { 1.95 }, 1., *id, &l);
            k.ctext(NAMES[*id], 460., m - 62., 46., INK);
            let t = k.tr(a, b);
            k.ctext(t, 460., m - 25., k.fit(t, 25., 430.), rgb(0xc2556b));
            for (j, (a, b)) in lines.iter().enumerate() {
                let t = k.tr(a, b);
                k.ctext(t, 460., m + 11. + j as f32 * 30., k.fit(t, 25., 430.), rgb(0x5a4452));
            }
            continue;
        }
        obox(x - 112., 130. + 7., 224., 476., 26., rgb(0xc9a98a));
        obox(x - 112., 130., 224., 476., 26., CREAM);
        ell(x, 330., 86., 18., 0., rgb(0xe8f3d0));
        let mut l = Look::new(k.t);
        l.happy = *id == JOY;
        l.fan = if *id == JENNY { 0.8 } else { 0. };
        l.moving = *id == PUPPY;
        l.walk = if l.moving { k.t * 165. } else { 0. };
        dog(vec2(x - if *id == JENNY { -8. } else { 4. }, 330.), if *id == SNOOPY { 1.75 } else { 1.95 }, 1., *id, &l);
        k.ctext(NAMES[*id], x, 388., 46., INK);
        let t = k.tr(a, b);
        let z = (21f32).min(21. * 204. / k.tw(t, 21.));
        k.ctext(t, x, 424., z, rgb(0xc2556b));
        for (j, (a, b)) in lines.iter().enumerate() {
            let t = k.tr(a, b);
            let z = (22f32).min(22. * 206. / k.tw(t, 22.));
            k.ctext(t, x, 470. + j as f32 * 32., z, rgb(0x5a4452));
        }
    }
    let l = k.tr("Back", "Quay lại");
    k.button(98., k.h - 44., 150., 48., l, CREAM) || is_key_pressed(KeyCode::Escape)
}
fn list(k: &mut K, g: usize) -> Option<i32> {
    let t = k.t;
    wallpaper(k, 640., |_| garden([3, 1, 2, 1, 0, 1, 0, 1, 2, 2, 3, 3][g], 520., t));
    let up = k.up;
    let mid = k.w / 2.;
    let id = WHO[g.min(4)];
    let mut out = None;
    k.otext(k.tr(GAME[g].0, GAME[g].1), mid, 62., 60., rgb(0xffd23f));
    let t = k.tr(ABOUT[g].0, ABOUT[g].1);
    let l = if up { wrap(k, t, 28., k.w - 60.) } else { vec![t.to_string()] };
    for (i, t) in l.iter().enumerate() {
        k.otext(t.trim_end(), mid, 118. + i as f32 * 36., 28., CREAM);
    }
    for i in 0..LEVELS {
        let (cw, ch) = (100., 96.);
        let (x, y) = if up { (mid + ((i % 5) as f32 - 2.) * 130., 244. + (i / 5) as f32 * ((k.h - 520.) / 5.).min(132.)) } else { (W / 2. + ((i % 10) as f32 - 4.5) * 118., 214. + (i / 10) as f32 * 116.) };
        let st = k.num(&key(g, i));
        let open = i == 0 || k.num(&key(g, i - 1)) > 0;
        let hot = open && (k.m.x - x).abs() < cw / 2. && (k.m.y - y).abs() < ch / 2. && !k.busy();
        let q = ease_back((k.ui_t * 3. - i as f32 * 0.03).clamp(0.01, 1.)) * if hot { 1.07 } else { 1. };
        let (w, h) = (cw * q, ch * q);
        let c = if !open { rgb(0x9b93a8) } else if st > 0 { rgb(COLS[g]) } else { CREAM };
        obox(x - w / 2., y - h / 2. + 6., w, h, 20., dark(c, 0.35));
        obox(x - w / 2., y - h / 2., w, h, 20., c);
        if open {
            k.ctext(&format!("{}", i + 1), x, y - 13., 44. * q, INK);
            for s in 0..3 {
                star(x + (s as f32 - 1.) * 27., y + 27., 10.5, 0., s < st);
            }
        } else {
            toon(vec2(x, y), 0.85, 1., 0., |p| {
                p.limb(&[(-11., -4.), (-11., -16.), (-5., -23.), (5., -23.), (11., -16.), (11., -4.)], 3., rgb(0xcfc7da));
                p.poly(&[(-20., -6.), (20., -6.), (20., 22.), (-20., 22.)], rgb(0xe8c268));
                p.d_ell(0., 6., 5., 5., 0., INK);
            });
        }
        if hot && k.click {
            k.click = false;
            k.play("click");
            out = Some(100 * (g as i32 + 1) + i as i32);
        }
    }
    let mut l = Look::new(k.t);
    l.happy = true;
    l.fan = if id == JENNY { 0.8 } else { 0. };
    l.moving = id == PUPPY;
    l.walk = if l.moving { k.t * 165. } else { 0. };
    if g < ALONE {
        dog(vec2(mid - 10., if up { k.h - 92. } else { 668. }), if up { 1.9 } else { 2.3 }, 1., id, &l);
    } else {
        together::pack(vec2(mid, if up { k.h - 92. } else { 664. }), 1.45, k.t);
    }
    let l = if g < ALONE { k.tr("Home", "Về nhà") } else { k.tr("Back", "Quay lại") };
    if k.button(98., k.h - 44., 150., 48., l, CREAM) || is_key_pressed(KeyCode::Escape) {
        out = Some(if g < ALONE { 0 } else { 2 });
    }
    if k.corner() {
        out = Some(3);
    }
    out
}

macro_rules! tongue {
    ($code:literal, $name:literal, $font:expr) => {
        Tongue { code: $code, name: $name, words: include_str!(concat!("../../assets/words/", $code, ".txt")), font: $font }
    };
}
const CYRILLIC: Option<&[u8]> = Some(include_bytes!("../../assets/words/cy.ttf"));
/// All languages of the game. New texts in the code also need a line in every assets/words/*.txt (the test `every_text_is_translated` checks it).
static TONGUES: [Tongue; 10] = [
    Tongue { code: "en", name: "English", words: "", font: None },
    Tongue { code: "vi", name: "Tiếng Việt", words: "", font: None },
    tongue!("es", "Español", None),
    tongue!("fr", "Français", None),
    tongue!("de", "Deutsch", None),
    tongue!("bg", "Български", CYRILLIC),
    tongue!("ru", "Русский", CYRILLIC),
    tongue!("zh", "简体中文", Some(include_bytes!("../../assets/words/zh.ttf"))),
    tongue!("ja", "日本語", Some(include_bytes!("../../assets/words/ja.ttf"))),
    tongue!("ko", "한국어", Some(include_bytes!("../../assets/words/ko.ttf"))),
];
fn icon_scene() {
    vgrad(0., 0., W, H, rgb(0x6cc3f2), rgb(0xffe08a));
    glow(640., 360., 420., 420., al(WHITE, 0.6));
    let mut l = Look::new(0.5);
    l.happy = true;
    dog(vec2(590., 650.), 7.4, 1., WINNIE, &l);
    heart(890., 180., 62., rgb(0xff5d6c));
}
fn window_conf() -> Conf {
    conf("The Beagle Game", Some(beagle::icons::BEAGLE))
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut k = K::new("beagle_game", synth::snail_music).await;
    k.add_tune(synth::heist_music()).await;
    k.add_tune(synth::joy_music()).await;
    k.add_tune(synth::wind_music()).await;
    k.add_tune(synth::run_music()).await;
    k.add_tune(vec![0.; 44100]).await; // silence: the dogs sing by themselves
    k.tall = true; // phones held upright get their own layout
    k.languages(&TONGUES);
    for (n, h) in together::howls() {
        k.add_sound(n, synth::howl(h)).await;
    }
    let mut back = 0;
    let mut scene = k.test.as_ref().map(|t| t.scene).unwrap_or(0);
    let split = |s: i32| ((s / 100 - 1).clamp(0, GAMES as i32 - 1) as usize, (s % 100).clamp(0, 29) as usize);
    let (mut g, mut n) = split(scene);
    let mut play = start(g, n);
    let mut paused = false;
    let mut done: Option<i32> = None;
    loop {
        k.begin();
        clear_background(INK);
        match scene {
            0 => {
                if let Some(s) = hub(&mut k) {
                    k.go(s);
                }
            }
            1 => {
                if family(&mut k) {
                    k.go(0);
                }
            }
            2 => {
                if let Some(s) = together::page(&mut k) {
                    k.go(s);
                }
            }
            3 => {
                let t = k.t;
                wallpaper(&mut k, 640., |_| garden(1, 700., t));
                k.otext(k.tr("Language", "Ngôn ngữ"), k.w / 2., 84., 60., rgb(0xffd23f));
                let l = k.tr("Back", "Quay lại");
                if k.language_page() | k.button(98., k.h - 44., 150., 48., l, CREAM) {
                    k.go(back);
                }
            }
            9 => icon_scene(),
            10..=21 => {
                if let Some(s) = list(&mut k, scene as usize - 10) {
                    k.go(s);
                }
            }
            _ => {
                if !paused && done.is_none() && (!k.busy() || k.test.is_some()) {
                    play.update(&mut k);
                }
                play.draw(&mut k);
                k.ui();
                let (cx, oy) = (k.w / 2., k.oy());
                if done.is_none() {
                    done = play.done();
                    if let Some(st) = done {
                        k.ui_t = 0.;
                        if st > 0 {
                            if g != 4 && g != 2 && g != 11 {
                                k.play("win");
                            }
                            confetti(&mut k);
                            let q = key(g, n);
                            let best = k.num(&q).max(st);
                            k.set(&q, best);
                        }
                    }
                }
                if let Some(st) = done {
                    let last = n + 1 == LEVELS;
                    let r = if st > 0 {
                        let h = LOVE[g][n % 4];
                        let h = k.tr(h.0, h.1).to_string();
                        // the panel shows how many stars; each line says which one
                        let r = k.win_panel(&h, st, &[], last);
                        for (i, on) in play.stars3().iter().enumerate() {
                            let y = oy + 374. + i as f32 * 34.;
                            let t = k.tr(NEEDS[g][i].0, NEEDS[g][i].1);
                            let w = k.tw(t, 25.);
                            star(cx - w / 2. - 18., y - 1., 11., 0., *on);
                            k.text(t, cx - w / 2. + 4., y, 25., if *on { rgb(0x4a3543) } else { rgb(0xa08f9a) });
                        }
                        r
                    } else {
                        k.panel(560., 340.);
                        k.ctext(k.tr("Never mind. Come here!", "Không sao đâu. Lại đây nào!"), cx, oy + 262., 40., INK);
                        k.ctext(k.tr("First a hug, then we try again.", "Ôm một cái, rồi mình thử lại nhé."), cx, oy + 316., 27., rgb(0x6b5563));
                        heart(cx, oy + 366., 16., rgb(0xff5d6c));
                        let l = k.tr("Try again", "Thử lại");
                        let mut r = 0;
                        if k.button(cx + 110., oy + 450., 190., 66., l, rgb(0x9be08a)) || is_key_pressed(KeyCode::Enter) {
                            r = 2;
                        }
                        let l = k.tr("List", "Danh sách");
                        if k.button(cx - 110., oy + 450., 190., 66., l, rgb(0x9ad4ff)) {
                            r = 3;
                        }
                        r
                    };
                    match r {
                        1 => k.go(if last { 0 } else { scene + 1 }),
                        2 => k.go(scene),
                        3 => k.go(10 + g as i32),
                        _ => {}
                    }
                    k.draw_parts();
                } else if paused {
                    match k.pause_panel() {
                        1 => paused = false,
                        2 => k.go(scene),
                        3 => k.go(10 + g as i32),
                        _ => {
                            if is_key_pressed(KeyCode::Escape) {
                                paused = false
                            }
                        }
                    }
                } else if k.pause_button() {
                    paused = true;
                    k.ui_t = 0.;
                }
            }
        }
        if let Some(s) = k.end().await {
            if s == 3 {
                back = scene;
            }
            scene = s;
            done = None;
            paused = false;
            if s >= 100 {
                (g, n) = split(s);
                play = start(g, n);
            }
            k.play_tune(if s >= 100 { TUNE[g] } else if s >= 10 { TUNE[s as usize - 10] } else { 0 });
        }
        if k.quit {
            break;
        }
    }
}
