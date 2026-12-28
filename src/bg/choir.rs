//! Beagle Choir: each dog sings one note. Old songs everybody knows, and small lullabies made here.
use super::*;
/// From deep to high: who sings the five notes.
pub const SING: [usize; 5] = [SNOOPY, WINNIE, JOY, JENNY, PUPPY];
/// Old songs everybody knows; all are free of rights (their composers died long ago).
/// Name, Vietnamese name, beats a minute, key (MIDI number of "do"), tune:
/// digits 1-7 = do to ti, _ before = one octave lower, ^ = higher, # = half a tone up,
/// then the length in beats: a=1/4 b=1/2 c=3/4 d=1 f=1.5 h=2 i=3 p=4
pub const SONGS: [(&str, &str, f32, i32, &str); 30] = [
    ("Twinkle, Twinkle, Little Star", "Ngôi sao lấp lánh", 96., 60, "1d1d5d5d6d6d5h4d4d3d3d2d2d1h5d5d4d4d3d3d2h5d5d4d4d3d3d2h1d1d5d5d6d6d5h4d4d3d3d2d2d1h"),
    ("Mary Had a Little Lamb", "Mary có chú cừu nhỏ", 96., 62, "3d2d1d2d3d3d3h2d2d2h3d5d5h3d2d1d2d3d3d3d3d2d2d3d2d1p"),
    ("Brother Jacques", "Kìa con bướm vàng", 100., 62, "1d2d3d1d1d2d3d1d3d4d5h3d4d5h5b6b5b4b3d1d5b6b5b4b3d1d1d_5d1h1d_5d1h"),
    ("London Bridge", "Cầu Luân Đôn", 100., 60, "5f6b5d4d3d4d5h2d3d4h3d4d5h5f6b5d4d3d4d5h2h5h3d1i"),
    ("Happy Birthday", "Chúc mừng sinh nhật", 92., 65, "_5c_5a_6d_5d1d_7h_5c_5a_6d_5d2d1h_5c_5a5d3d1d_7d_6h4c4a3d1d2d1i"),
    ("Row, Row, Row Your Boat", "Chèo, chèo thuyền đi", 104., 60, "1f1f1d2b3f3d2b3d4b5i^1b^1b^1b5b5b5b3b3b3b1b1b1b5d4b3d2b1i"),
    ("Old MacDonald Had a Farm", "Ông MacDonald có trang trại", 104., 65, "1d1d1d_5d_6d_6d_5h3d3d2d2d1i_5d1d1d1d_5d_6d_6d_5h3d3d2d2d1p"),
    ("By the Light of the Moon", "Dưới ánh trăng", 100., 62, "1d1d1d2d3h2h1d3d2d2d1p2d2d2d2d_6h_6h2d1d_7d_6d_5p1d1d1d2d3h2h1d3d2d2d1p"),
    ("When the Saints Go Marching In", "Khi các thánh diễu hành", 112., 60, "1d3d4d5p1d3d4d5p1d3d4d5h3h1h3h2p3d3d2d1i1d3h5d5d4i3d4d5h3h1h2h1p"),
    ("Lullaby (Brahms)", "Hát ru (Brahms)", 80., 60, "3b3b5h3b3b5h3b5b^1d7f6b6d5d2b3b4h2b3b4h2b4b7b6b5d7d^1h1b1b^1h6b4b5h3b1b4d5d6d5h1b1b^1h6b4b5h3b1b4d3d2d1h"),
    ("Jingle Bells", "Tiếng chuông ngân", 116., 60, "3d3d3h3d3d3h3d5d1f2b3p4d4d4f4b4d3d3d3b3b3d2d2d3d2h5h3d3d3h3d3d3h3d5d1f2b3p4d4d4f4b4d3d3d3b3b5d5d4d2d1p"),
    ("Silent Night", "Đêm thánh vô cùng", 88., 58, "5f6b5d3i5f6b5d3i^2h^2d7i^1h^1d5i6h6d^1f7b6d5f6b5d3i6h6d^1f7b6d5f6b5d3i^2h^2d^4f^2b7d^1i^3i^1d5d3d5f4b2d1i"),
    ("We Wish You a Merry Christmas", "Chúc bạn Giáng sinh vui vẻ", 108., 65, "_5d1d1b2b1b_7b_6d_6d_6d2d2b3b2b1b_7d_5d_5d3d3b4b3b2b1d_6d_5b_5b_6d2d_7d1h"),
    ("Auld Lang Syne", "Bài ca tạm biệt (Auld Lang Syne)", 92., 65, "_5d1f1b1d3d2f1b2d3d1f1b3d5d6i6d5f3b3d1d2f1b2d3d1f_6b_6d_5d1i6d5f3b3d1d2f1b2d6d5f3b3d5d6i6d5f3b3d1d2f1b2d3d1f_6b_6d_5d1i"),
    ("Ode to Joy", "Khúc hoan ca", 112., 62, "3d3d4d5d5d4d3d2d1d1d2d3d3f2b2h3d3d4d5d5d4d3d2d1d1d2d3d2f1b1h2d2d3d1d2d3b4b3d1d2d3b4b3d2d1d2d_5h3d3d4d5d5d4d3d2d1d1d2d3d2f1b1h"),
    ("Amazing Grace", "Ân điển diệu kỳ (Amazing Grace)", 84., 65, "_5d1h3b1b3h2d1h_6d_5h_5d1h3b1b3h2d5p3d5h3b1b3h2d1h_6d_5h_5d1h3b1b3h2d1i"),
    ("Oh! Susanna", "Ôi Susanna", 116., 60, "1b2b3d5d5f6b5d3d1f2b3d3d2d1d2i1b2b3d5d5f6b5d3d1f2b3d3d2d2d1p4h4h6d6h6d5d5d3d1d2i1b2b3d5d5f6b5d3d1f2b3d3d2d2d1p"),
    ("La Cucaracha", "La Cucaracha", 112., 65, "_5b_5b_5b1f3d_5b_5b_5b1f3h1d1b_7b_7b_6b_6b_5h_5b_5b_5b_7f2d_5b_5b_5b_7f2h5d5b6b5b4b3b2b1h"),
    ("Deck the Halls", "Trang hoàng nhà cửa", 116., 60, "5f4b3d2d1d2d3d1d2b3b4b2b3f2b1d_7d1h5f4b3d2d1d2d3d1d2b3b4b2b3f2b1d_7d1h2f3b4d2d3f4b5d2d3b#4b5d6b7b^1d7d6d5h5f4b3d2d1d2d3d1d6b6b6b6b5f4b3d2d1h"),
    ("Joy to the World", "Phước cho nhân loại (Joy to the World)", 96., 60, "^1d7c6a5f4b3d2d1f5b6f6b7f7b^1h^1b^1b7b6b5b5c4a3b^1b^1b7b6b5b5c4a3b3b3b3b3b3a4a5f4a3a2b2b2b2b2a3a4f3a2a1b^1d6b5c4a3b4b3d2d1h"),
    ("O Christmas Tree", "Cây thông Noel", 92., 65, "_5b1c1a1f2b3c3a3f3b2b3b4d_7d2d1f_5b1c1a1f2b3c3a3f3b2b3b4d_7d2d1h"),
    ("Wedding March (Here Comes the Bride)", "Hành khúc đám cưới", 84., 65, "_5d1c1a1h_5d2c_7a1h_5d1c4a4d3c2a1d_7c1a2h_5d1c1a1h_5d2c_7a1h_5d1c3a5d3c1a_6d2c3a1h"),
    ("Greensleeves", "Tay áo xanh (Greensleeves)", 112., 60, "_6d1h2d3f4b3d2h_7d_5f_6b_7d1h_6d_6f#_5b_6d_7h#_5d_3h_6d1h2d3f4b3d2h_7d_5f_6b_7d1f_7b_6d#_5f#_4b#_5d_6i5i5f4b3d2h_7d_5f_6b_7d1h_6d_6f#_5b_6d_7h#_5d_3i5i5f4b3d2h_7d_5f_6b_7d1f_7b_6d#_5f#_4b#_5d_6i"),
    ("Swan Lake (Tchaikovsky)", "Hồ thiên nga (Tchaikovsky)", 92., 67, "3h_6b_7b1b2b3f1b3f1b3f_6b1b_6b_4b1b_6h2b1b_7b3h_6b_7b1b2b3f1b3f1b3f_6b1b_6b_4b1b_6p"),
    ("Spring (Vivaldi)", "Mùa xuân (Vivaldi)", 100., 64, "1b3b3b3b2a1a5f5a4a3b3b3b2a1a5f5a4a3b4a5a4b3b2d_5b1b3b3b3b2a1a5f5a4a3b3b3b2a1a5f5a4a3b4a5a4b3b2h"),
    ("For Elise (Beethoven)", "Thư gửi Elise (Beethoven)", 72., 67, "3b#2b3b#2b3b_7b2b1b_6f_1b_3b_6b_7f_3b#_5b_7b1f_3b3b#2b3b#2b3b_7b2b1b_6f_1b_3b_6b_7f_3b1b_7b_6i"),
    ("A Little Night Music (Mozart)", "Khúc nhạc đêm nhỏ (Mozart)", 116., 65, "1f_5b1f_5b1b_5b1b3b5h4f2b4f2b4b2b_7b2b_5h1f_5b1f_5b1b_5b1b3b5h4f2b4f2b4b2b_7b2b_5h"),
    ("The Blue Danube (Strauss)", "Dòng Danube xanh (Strauss)", 132., 60, "1d1d3d5d5h5d5h3d3h1d1d3d5d5h5d5h4d4h_7d_7d2d6d6h6d6h4d4h_7d_7d2d6d6h6d6h3d3h"),
    ("The Entertainer (Joplin)", "The Entertainer (Joplin)", 76., 60, "2a#2a3a^1b3a^1b3a^1f^1a^2a#^2a^3a^1a^2a^3b7a^2b^1f2a#2a3a^1b3a^1b3a^1f^1a^2a#^2a^3a^1a^2a^3b7a^2b^1h"),
    ("Can-can (Offenbach)", "Điệu Can-can (Offenbach)", 112., 60, "1h2b4b3b2b5d5d5b6b3b4b2d2d2b4b3b2b1b^1b7b6b5b4b3b2b1h2b4b3b2b5d5d5b6b3b4b2d2d2b4b3b2b1b5b2b3b1h"),
];
#[derive(Clone)]
pub struct Sim {
    pub n: usize,
    pub name: (&'static str, &'static str),
    /// time in seconds, lane 0..4, 0 = waiting, 1 = sung, 2 = missed
    pub notes: Vec<(f32, usize, u8)>,
    /// MIDI number of each note
    pub pitch: Vec<i32>,
    /// the note a dog sings when nothing is due
    pub idle: [i32; 5],
    pub beat: f32,
    pub time: f32,
    pub good: usize,
    pub row: usize,
    pub best: usize,
    pub end: f32,
    pub over: bool,
}
/// how early or late is still right, in seconds
pub const WIN: f32 = 0.17;
impl Sim {
    pub fn new(n: usize) -> Sim {
        let (en, vi, bpm, key, tune) = SONGS[n];
        let beat = 60. / bpm;
        let mut t = 2.6;
        let mut notes = vec![];
        let mut pitch = vec![];
        let (mut oct, mut sharp) = (0, 0);
        let mut c = tune.chars();
        while let Some(q) = c.next() {
            match q {
                '_' => oct = -12,
                '^' => oct = 12,
                '#' => sharp = 1,
                _ => {
                    let d = q as usize - '1' as usize;
                    pitch.push(key + [0, 2, 4, 5, 7, 9, 11][d] + oct + sharp);
                    notes.push((t, 0, 0));
                    t += beat * match c.next().unwrap() {
                        'a' => 0.25,
                        'b' => 0.5,
                        'c' => 0.75,
                        'd' => 1.,
                        'f' => 1.5,
                        'h' => 2.,
                        'i' => 3.,
                        _ => 4.,
                    };
                    oct = 0;
                    sharp = 0;
                }
            }
        }
        // five dogs share the notes from low to high
        let mut all = pitch.clone();
        all.sort();
        all.dedup();
        let lane = |p: i32| {
            let i = all.iter().position(|q| *q == p).unwrap();
            if all.len() < 5 { i + (5 - all.len()) / 2 } else { i * 5 / all.len() }
        };
        for (q, p) in notes.iter_mut().zip(&pitch) {
            q.1 = lane(*p);
        }
        let idle = std::array::from_fn(|i| *all.iter().min_by_key(|p| (lane(**p) as i32 - i as i32).abs()).unwrap());
        let end = notes.last().unwrap().0 + 2.;
        Sim { n, name: (en, vi), notes, pitch, idle, beat, time: 0., good: 0, row: 0, best: 0, end, over: false }
    }
    pub fn part(&self) -> f32 {
        self.good as f32 / self.notes.len() as f32
    }
    pub fn won(&self) -> bool {
        self.part() >= 0.5
    }
    pub fn stars3(&self) -> [bool; 3] {
        [self.won(), self.part() >= 0.75, self.part() >= 0.92]
    }
    /// A dog sings now: which note, and was it the right moment?
    pub fn sing(&mut self, lane: usize) -> (i32, bool) {
        let t = self.time;
        let k = self.notes.iter().enumerate().filter(|(_, q)| q.1 == lane && q.2 == 0 && (q.0 - t).abs() < WIN).min_by(|a, b| (a.1 .0 - t).abs().total_cmp(&(b.1 .0 - t).abs())).map(|q| q.0);
        if let Some(k) = k {
            self.notes[k].2 = 1;
            self.good += 1;
            self.row += 1;
            self.best = self.best.max(self.row);
        }
        (k.map(|k| self.pitch[k]).unwrap_or(self.idle[lane]), k.is_some())
    }
    pub fn step(&mut self, dt: f32) {
        self.time += dt;
        for q in &mut self.notes {
            if q.2 == 0 && self.time > q.0 + WIN {
                q.2 = 2;
                self.row = 0;
            }
        }
        self.over = self.time >= self.end;
    }
}
