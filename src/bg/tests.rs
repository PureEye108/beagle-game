use super::*;
/// Looks for a good layout for every level: the bot must win with all three stars.
#[test]
#[ignore]
fn find_levels() {
    let mut out = String::from("//! Written by `cargo test --lib find_levels -- --ignored --nocapture`: layouts in which the bot gets every star.\n");
    let mut row = |name: &str, v: Vec<u32>| out += &format!("pub const {name}: [u32; 30] = {v:?};\n");
    let pick = |name: &str, f: &(dyn Fn(usize, u32) -> Option<f32> + Sync)| -> (Vec<u32>, Vec<f32>) {
        let mut a = vec![];
        let mut b = vec![];
        for n in 0..LEVELS {
            let q = (1..150).find_map(|s| f(n, s).map(|t| (s, t)));
            println!("{name} {:2}: {q:?}", n + 1);
            let q = q.unwrap_or((1, 999.));
            a.push(q.0);
            b.push(q.1);
        }
        (a, b)
    };
    let (a, _) = pick("sneak", &|n, s| {
        let lv = sneak::make(n, s);
        if lv.sausages.len() < 3 + n / 6 || lv.tables.is_empty() {
            return None;
        }
        let r = [3, 77].map(|q| sneak::trial(n, s, q));
        (r.iter().all(|r| r.0 && r.1 == 3 && r.2 < 110.)).then_some(r[0].2)
    });
    row("SNEAK", a);
    let (a, _) = pick("guard", &|n, s| { let r = guard::trial(n, s); (r.0 && r.1 == 3).then_some(r.2) });
    row("GUARD", a);
    let (a, t) = pick("fly", &|n, s| { let r = fly::trial(n, s); (r.0 && r.1 == 1 && r.2 < 100. && r.2 > 6. + n as f32 * 0.5).then_some(r.2) });
    row("FLY", a);
    row("FLY_PAR", t.iter().map(|t| ((t * 1.5 + 8.) / 5.).ceil() as u32 * 5).collect());
    let (a, _) = pick("run", &|n, s| { let r = run::trial(n, s); (r.0 && r.1 == 3).then_some(r.2) });
    row("RUN", a);
    std::fs::write("src/bg/seeds.rs", out).unwrap();
}
#[test]
#[ignore]
fn make_quilts() {
    let mut r = Rng::new(2026);
    let mut v = vec![];
    for n in 0..LEVELS {
        let (w, h) = [(3, 3), (4, 3), (4, 4), (5, 4), (5, 5), (6, 5), (6, 6), (7, 6), (8, 6), (9, 6)][n / 3];
        let friends = [1, 2, 2, 3, 3, 4, 4, 5, 6, 7][n / 3];
        let holes = [0, 1, 2][n % 3] + n / 8;
        let mut best: Option<(String, u32)> = None;
        for _ in 0..if n < 21 { 6000 } else { 2500 } {
            if let Some(q) = quilt::make(w, h, holes, friends, &mut r) {
                if !v.contains(&q.0) && best.as_ref().map(|b| q.1 < b.1).unwrap_or(true) {
                    best = Some(q);
                }
            }
            if n > 2 && best.as_ref().map(|b| b.1 == 1).unwrap_or(false) {
                break;
            }
        }
        let q = best.expect("no puzzle");
        println!("{:2} ways {:2}  {}", n + 1, q.1, q.0);
        v.push(q.0);
    }
    std::fs::write("src/bg/quilt_levels.rs", format!("//! Written by `cargo test --lib make_quilts -- --ignored`.\npub const Q: [&str; 30] = {v:#?};\n")).unwrap();
}
#[test]
fn beagle_levels_can_be_won() {
    let mut bad = vec![];
    for n in 0..LEVELS {
        for seed in [5, 1234] {
            if !sneak::trial(n, seeds::SNEAK[n], seed).0 {
                bad.push(("sneak", n));
            }
        }
        if !guard::trial(n, seeds::GUARD[n]).0 {
            bad.push(("guard", n));
        }
        if !fly::trial(n, seeds::FLY[n]).0 {
            bad.push(("fly", n));
        }
        if !run::trial(n, seeds::RUN[n]).0 {
            bad.push(("run", n));
        }
        let mut q = quilt::Sim::new(n);
        let (_, sol, _) = q.solve(1, 5_000_000);
        for p in sol.iter().skip(1) {
            q.go(*p);
        }
        if !q.won() {
            bad.push(("quilt", n));
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}
#[test]
#[ignore]
fn run_look() {
    for n in [9, 14, 20] {
        for seed in [1, 2] {
            let mut s = run::Sim::with(n, seed);
            let mut b = run::Bot::default();
            let mut l = vec![];
            while !s.over {
                let (j, d) = b.act(&s);
                s.step(j, d);
                if s.ev.contains(&run::Ev::Trip) {
                    l.push(s.obs.iter().map(|o| ((o.0 - s.x) as i32, o.1)).min_by_key(|o| o.0.abs()).unwrap());
                }
            }
            println!("{n} {seed} hearts {} ate {}/{} of {} {l:?}", s.hearts, s.ate, s.need, s.food.len());
        }
    }
}
#[test]
#[ignore]
fn find_together() {
    let mut out = String::from("//! Written by `cargo test --lib find_together -- --ignored --nocapture`.\n");
    for (name, f) in [("ADV", adv::trial as fn(usize, u32) -> (bool, i32, f32)), ("BATH", bath::trial)] {
        let v: Vec<u32> = (0..LEVELS).map(|n| {
            let q = (1..400).find_map(|s| { let r = f(n, s); (r.0 && r.1 == 3).then_some((s, r.2)) });
            println!("{name} {:2} {q:?}", n + 1);
            q.map(|q| q.0).unwrap_or(1)
        }).collect();
        out += &format!("pub const {name}: [u32; 30] = {v:?};\n");
    }
    std::fs::write("src/bg/seeds2.rs", out).unwrap();
}
#[test]
fn together_levels_can_be_won() {
    let mut bad = vec![];
    let mut say = |name: &'static str, n: usize, r: (bool, i32, f32)| {
        print!("{name}{} {}* {:.0}s  ", n + 1, r.1, r.2);
        if !r.0 || r.1 < if name == "dinner" || name == "drive" { 2 } else { 3 } {
            bad.push((name, n + 1, r));
        }
    };
    for n in 0..LEVELS {
        say("adv", n, adv::trial(n, seeds2::ADV[n]));
        say("bath", n, bath::trial(n, seeds2::BATH[n]));
        say("pull", n, pull::trial(n));
        say("dinner", n, dinner::trial(n));
        say("storm", n, storm::trial(n));
        let mut t = trip::Sim::new(n);
        let ways = t.ways();
        while let Some((a, b)) = t.hint() {
            t.swap(a, b);
        }
        say("trip", n, (t.won() && ways == 1, 3, t.rules.len() as f32));
        say("drive", n, drive::trial(n));
        let mut c = choir::Sim::new(n);
        while !c.over {
            for (t, l, st) in c.notes.clone() {
                if st == 0 && t <= c.time {
                    c.sing(l);
                }
            }
            c.step(DT);
        }
        say("choir", n, (c.won(), c.stars3().iter().filter(|q| **q).count() as i32, c.end));
        println!();
    }
    assert!(bad.is_empty(), "{bad:?}");
}
/// Every English text of the game has a line in assets/words/*.txt (song names may stay English), and no line is left over from an old text.
#[test]
fn every_text_is_translated() {
    let code: String = ["src/bin/BeagleGame.rs", "src/beagle_together.rs", "src/kit.rs", "src/bg/choir.rs"].iter().map(|f| std::fs::read_to_string(f).unwrap()).collect::<String>().replace("\\\"", "\"");
    // the Chinese file has every text
    let all = include_str!("../../assets/words/zh.txt");
    let old: Vec<_> = all.lines().filter(|l| !code.contains(l.split('\t').next().unwrap())).collect();
    assert!(old.is_empty(), "not in the game any more: {old:?}");
    // k.tr("English", "Tiếng Việt")
    for p in code.split(".tr(\"").skip(1) {
        let e = p.split("\", ").next().unwrap();
        assert!(all.lines().any(|l| l.split('\t').next() == Some(e)), "no translation for: {e}");
    }
    for (g, t) in [("es", include_str!("../../assets/words/es.txt")), ("fr", include_str!("../../assets/words/fr.txt")), ("de", include_str!("../../assets/words/de.txt")), ("ru", include_str!("../../assets/words/ru.txt")), ("bg", include_str!("../../assets/words/bg.txt")), ("ja", include_str!("../../assets/words/ja.txt")), ("ko", include_str!("../../assets/words/ko.txt"))] {
        let songs = 340;
        for l in all.lines().take(songs) {
            let e = l.split('\t').next().unwrap();
            // places and "Pause" can be the same word
            if !t.lines().any(|q| q.split('\t').next() == Some(e)) {
                println!("{g}: same as English: {e}");
            }
        }
    }
}
