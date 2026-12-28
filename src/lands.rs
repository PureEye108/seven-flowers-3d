//! Levels 2 to 7: rules of six more places. The child, body, mind and sitting are the same as in level 1;
//! every place has its own work, its own kind of noise, and something that only a quiet person sees.
use crate::earth_sim::{room, side, In, DEEP, DT, QUICK, SEE, SPEED};
use macroquad::prelude::{vec2, Vec2};
pub type T2 = (&'static str, &'static str);

pub const LEN: [f32; 8] = [0., 0., 4700., 4900., 4500., 4800., 4400., 3800.];
pub const FLOWER: [f32; 8] = [0., 0., 4330., 4560., 4120., 2400., 4090., 3250.];
pub const GUIDE: [f32; 8] = [0., 0., 230., 230., 250., 230., 230., 250.];
/// something good to eat
pub const FRUIT: [&[f32]; 8] = [&[], &[], &[470., 2660., 3880.], &[1600., 3400., 4330.], &[450., 3330.], &[430., 1420., 3620., 4330.], &[480., 1650., 2950.], &[]];
/// places with quiet music
pub const MUSIC: [&[f32]; 8] = [&[], &[], &[380., 2330., 4100.], &[360., 4420.], &[360., 3480.], &[360., 2250.], &[380., 1950., 3250.], &[460., 3050.]];
const TANGLES: [&[f32]; 8] = [&[], &[], &[900., 1250., 1650., 2700., 3050., 3400., 3750.], &[1000., 1500., 2150., 2750., 3350., 3900.], &[850., 1100., 1700., 2300., 2900., 3500.], &[1050., 1500., 2050., 2900., 3450.], &[], &[]];

// ---- 2, fire
pub const HOUSES: [f32; 6] = [680., 1040., 1400., 2900., 3260., 3620.];
pub const PAPER: [f32; 3] = [1690., 1800., 1910.];
pub const BENCH: f32 = 2070.;
pub const OVEN: f32 = 2480.;
// ---- 3, water
pub const BOATS: usize = 12;
pub const HALF: f32 = 106.;
pub fn boat(i: usize) -> f32 {
    700. + i as f32 * 300.
}
pub const HEAVY: [usize; 4] = [1, 4, 7, 10];
pub const NEEDY: [usize; 5] = [0, 2, 5, 8, 11];
pub const POT: usize = 6;
pub const RIVER: f32 = 604.;
pub const SHORE: (f32, f32) = (530., 4170.);
// ---- 4, wind
pub const CLIFF: (f32, f32) = (1250., 3050.);
pub const GAPS: [f32; 4] = [1500., 1850., 2420., 2780.];
pub const GAPW: f32 = 36.;
pub const WOOD: f32 = 900.;
pub const CHIMEBOX: f32 = 1060.;
pub const POSTS: [f32; 3] = [1670., 2140., 2600.];
pub const PALS: [f32; 3] = [600., 730., 1165.];
pub const PALV: [f32; 3] = [100., 118., 82.];
pub const GUST: f32 = 9.;
// ---- 5, sky
pub const ELDER: [f32; 2] = [800., 4000.];
pub const PERCH: [f32; 5] = [1180., 1640., 1960., 2720., 3480.];
pub const WELL: f32 = 2960.;
pub const POTS: [f32; 3] = [3070., 3170., 3270.];
// ---- 6, light
pub const MEMO: [f32; 5] = [800., 1450., 2100., 2750., 3400.];
pub const DOORS: [f32; 5] = [1150., 1800., 2450., 3100., 3780.];
const ROAM: [(f32, f32); 5] = [(1000., 150.), (1620., 130.), (2280., 130.), (2920., 130.), (3600., 120.)];
// ---- 7, home
pub fn bed(i: usize) -> f32 {
    680. + i as f32 * 370.
}
pub const LONG: f32 = 90.;
pub const ENOUGH: f32 = 20.;

pub const TASKS: [&[T2]; 8] = [
    &[],
    &[],
    &[("Make six lanterns", "Làm sáu chiếc đèn lồng"), ("Hang them where they belong", "Treo đèn đúng nhà"), ("Bring the little flame", "Mang ngọn lửa nhỏ đến")],
    &[("Make the heavy boats light", "Giúp thuyền nặng nhẹ bớt"), ("Give what is really needed", "Cho đúng thứ người ta cần"), ("A soup for everybody", "Nồi canh cho tất cả")],
    &[("Mend the bridge", "Sửa cây cầu"), ("Hang up the wind chimes", "Treo chuông gió"), ("Cross together", "Cùng nhau qua cầu")],
    &[("Carry four messages", "Mang bốn lời nhắn"), ("Make friends with five birds", "Làm bạn với năm chú chim"), ("Find the missing note", "Tìm nốt nhạc bị mất")],
    &[("Put down five stones", "Đặt xuống năm hòn đá"), ("Go through the small door", "Đi qua cánh cửa nhỏ")],
    &[("Old friends", "Những người bạn cũ")],
];
pub const PETAL: [&[T2]; 8] = [
    &[],
    &[],
    &[("Six lanterns, made by two hands", "Sáu chiếc đèn, từ một đôi tay"), ("Every door has its own lantern", "Mỗi cửa nhà một chiếc đèn"), ("The town can see again", "Thị trấn đã sáng trở lại")],
    &[("The boats float again", "Thuyền lại nổi rồi"), ("Five people have enough", "Năm người đã thấy đủ"), ("The soup smells wonderful", "Nồi canh thơm quá")],
    &[("The bridge is whole", "Cây cầu đã lành"), ("Now we can hear the wind coming", "Giờ ta nghe được gió sắp đến"), ("Everybody is across", "Mọi người đều đã qua")],
    &[("The villages have stopped shouting", "Hai làng thôi hét rồi"), ("Five birds, five friends", "Năm chú chim, năm người bạn"), ("The song is whole again", "Bài hát đã trọn vẹn")],
    &[("The bag is empty", "Chiếc túi đã rỗng"), ("So small a door, so much light", "Cửa nhỏ thế, mà sáng đến thế")],
    &[("Everybody is here", "Mọi người đều ở đây")],
];
pub const HINTS: [&[T2]; 8] = [
    &[],
    &[],
    &[
        ("For a hundred years they have been planning the best lantern in the world. It is very dark here.", "Trăm năm nay họ lên kế hoạch làm chiếc đèn đẹp nhất đời. Ở đây tối lắm."),
        ("Take a paper, go to the table, fold it three times. Think too long, and the paper burns.", "Lấy giấy, ra bàn, gấp ba lần. Nghĩ lâu quá là giấy cháy đấy."),
        ("Which lantern for which door? Do not ask. Sit down, then look at the houses.", "Nhà nào hợp đèn nào? Đừng hỏi. Ngồi xuống rồi nhìn các ngôi nhà."),
        ("A flame does not like to run. When it gets small, sit with it.", "Lửa không thích chạy. Khi nó nhỏ lại, hãy ngồi với nó."),
    ],
    &[
        ("On this river everybody shouts \"More!\" Look how deep the boats are.", "Trên sông này ai cũng hét \"Nữa! Nữa!\" Nhìn thuyền chìm sâu chưa kìa."),
        ("Take from the ones who have too much. They will hardly notice.", "Lấy bớt của người có quá nhiều. Họ chẳng nhận ra đâu."),
        ("What people shout is not what they need. Sit down near them.", "Điều người ta hét lên không phải điều họ cần. Ngồi xuống gần họ xem."),
        ("Vegetables go in the big pot. Soup for one is only water.", "Rau củ thì cho vào nồi to. Canh cho một người chỉ là nước lã."),
    ],
    &[
        ("The wind is not angry. It is only big.", "Gió không giận đâu. Nó chỉ to thôi."),
        ("When it blows on the bridge, sit down. It goes over you.", "Khi gió thổi trên cầu, hãy ngồi xuống. Gió sẽ bay qua đầu."),
        ("Somebody who is afraid does not need a push. Walk beside them.", "Người đang sợ không cần ai đẩy. Hãy đi bên cạnh."),
        ("First the bridge. Four boards are missing. Wood is over there.", "Sửa cầu trước đã. Thiếu bốn tấm ván. Gỗ ở đằng kia."),
    ],
    &[
        ("I was the postman. Then they only sent shouting, and my bag got a hole.", "Bác từng là người đưa thư. Rồi họ chỉ gửi toàn tiếng hét, túi bác thủng luôn."),
        ("Carry an angry word for a while, and sit down with it. It will tell you what it means.", "Mang một lời giận dữ, rồi ngồi xuống với nó. Nó sẽ nói điều nó thật sự muốn nói."),
        ("Birds come to people who do not come to them. Stop a little before.", "Chim chỉ đến với người không lao đến nó. Dừng lại trước một quãng."),
        ("The old song goes up and comes down the same way.", "Bài hát cũ đi lên thế nào thì đi xuống thế ấy."),
    ],
    &[
        ("Good evening. That bag looks heavy. No, no, I am not asking.", "Chào cháu. Túi trông nặng nhỉ. Không, không, ông không hỏi đâu."),
        ("You can throw a stone away. It always comes back. I tried for forty years.", "Cháu cứ ném đá đi. Nó luôn quay lại. Ông thử bốn mươi năm rồi."),
        ("Sit down beside an old story and look at it. Only look.", "Ngồi xuống bên một chuyện cũ mà nhìn nó. Chỉ nhìn thôi."),
        ("Those two clouds? Yesterday and Tomorrow. They push. If you sit, they go through you.", "Hai đám mây kia à? Hôm Qua và Ngày Mai. Chúng hay xô. Ngồi xuống là chúng bay xuyên qua."),
    ],
    &[
        ("Nothing to do today. I checked.", "Hôm nay không có việc gì. Bà xem rồi."),
        ("Visit the flowers. Sit with each one a little. Somebody may come.", "Đi thăm mấy bông hoa đi. Ngồi với mỗi bông một lát. Biết đâu có ai đến."),
        ("The last flower? It was never far away. It only waited until you had time.", "Bông cuối cùng à? Nó chưa bao giờ ở xa. Nó chỉ chờ lúc cháu có thời gian."),
    ],
];
/// what they shout, and what it means when you have sat with it
pub const WORDS: [(T2, T2); 4] = [
    (("You took all the water!", "Các người lấy hết nước rồi!"), ("We are thirsty. Can we share the well?", "Chúng tôi khát. Mình dùng chung giếng nhé?")),
    (("Your music is only noise!", "Nhạc của các người ồn chết đi được!"), ("Our baby cannot sleep. Could you play softly?", "Em bé nhà tôi không ngủ được. Các bạn chơi khẽ thôi nhé?")),
    (("You never come here!", "Các người chẳng bao giờ sang đây!"), ("We miss you.", "Chúng tôi nhớ các bạn.")),
    (("It was all your fault!", "Tất cả là lỗi của các người!"), ("We are sorry, too.", "Chúng tôi cũng xin lỗi.")),
];
pub const THANKS: [T2; 4] = [
    ("The well? Of course. Bring your buckets!", "Cái giếng à? Tất nhiên rồi. Mang xô sang đây!"),
    ("A baby? We did not know! We will play a lullaby.", "Có em bé à? Chúng tôi không biết! Để chúng tôi chơi bài hát ru."),
    ("They… miss us? Somebody bake a cake!", "Họ… nhớ mình à? Ai đó nướng bánh đi!"),
    ("Sorry. Such a small word. It opens everything.", "Xin lỗi. Một lời nhỏ xíu. Mà mở được tất cả."),
];
/// an old story: heavy, and after sitting with it
pub const MEMS: [(T2, T2); 5] = [
    (("\"He broke my kite.\"", "\"Bạn ấy làm hỏng con diều của mình.\""), ("He cried, too. I did not see it then.", "Bạn ấy cũng khóc. Hồi đó mình không thấy.")),
    (("\"They laughed at me.\"", "\"Họ cười mình.\""), ("They were small. So was I.", "Lúc đó họ còn bé. Mình cũng thế.")),
    (("\"I was right! I was right!\"", "\"Mình đúng! Mình đúng mà!\""), ("Yes. And then I ate alone.", "Ừ. Rồi mình ngồi ăn một mình.")),
    (("\"I shouted at Granny.\"", "\"Mình đã hét vào mặt bà.\""), ("She was never angry. Only I was.", "Bà có giận bao giờ đâu. Chỉ có mình giận mình.")),
    (("\"I must be the best.\"", "\"Mình phải giỏi nhất.\""), ("The best at what? The moon just shines.", "Giỏi nhất cái gì cơ? Mặt trăng chỉ toả sáng thôi.")),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum E {
    Say(T2, f32),
    Talk(T2),
    Snd(&'static str, f32),
    Burst(Vec2, u32),
    Petal(usize),
    Tangled,
    Free(Vec2),
    Quick,
    Deep,
    Nap,
    TooMuch,
    TooTired,
    Jump,
    Shake(f32),
    Bloom,
}
#[derive(Clone, Copy, Debug)]
pub struct Opt {
    pub x: f32,
    pub id: u32,
    pub say: T2,
    pub time: f32,
    pub hard: bool,
}
#[derive(Clone, Copy)]
pub struct Tangle {
    pub p: Vec2,
    pub z: f32,
    pub home: f32,
    pub st: u8,
    pub t: f32,
}
#[derive(Clone, Copy)]
pub struct Fold {
    pub ph: f32,
    pub hits: u32,
    pub heat: f32,
    pub shape: u8,
    pub flash: f32,
}
#[derive(Clone, Copy)]
pub struct Pal {
    pub x: f32,
    pub v: f32,
    pub heart: f32,
    pub scared: bool,
    pub over: bool,
}
#[derive(Clone, Copy)]
pub struct Bird {
    pub p: Vec2,
    /// 0 on its place, 1 flown up, 2 with you
    pub st: u8,
    pub t: f32,
}
pub struct Land {
    pub n: usize,
    pub t: f32,
    pub p: Vec2,
    pub v: Vec2,
    /// place and speed to the side
    pub z: f32,
    pub vz: f32,
    /// things one cannot walk through: x, side, size
    pub solid: Vec<(f32, f32, f32)>,
    pub air: bool,
    pub fx: f32,
    pub walk: f32,
    pub body: f32,
    pub mind: f32,
    pub sit: Option<f32>,
    pub rooted: f32,
    pub nap: f32,
    pub over: bool,
    pub doing: Option<(Opt, f32)>,
    pub fruit: Vec<f32>,
    pub tangles: Vec<Tangle>,
    pub petals: Vec<bool>,
    pub open: bool,
    pub sits: u32,
    pub long: f32,
    pub ev: Vec<E>,
    pub carry: Vec<u8>,
    pub talk: usize,
    pub swim: bool,
    pub lost: f32,
    // 2
    pub want: [u8; 6],
    pub hung: [bool; 6],
    pub lit: [bool; 6],
    pub made: usize,
    pub flame: f32,
    pub fold: Option<Fold>,
    // 3
    pub stock: [Vec<u8>; 4],
    pub need: [u8; 5],
    pub given: [bool; 5],
    pub pot: usize,
    pub float: [f32; BOATS],
    // 4
    pub mended: [bool; 4],
    pub chime: [bool; 3],
    pub pals: [Pal; 3],
    pub follow: Option<usize>,
    pub gust: f32,
    // 5
    pub round: usize,
    pub msg: u8,
    pub birds: [Bird; 5],
    pub eround: usize,
    pub tune: [u8; 5],
    pub hole: usize,
    pub play: Option<f32>,
    pub ask: bool,
    pub ring: [f32; 3],
    // 6
    pub soft: [f32; 5],
    pub gone: [bool; 5],
    pub bowed: bool,
    pub throw: Option<f32>,
    pub roam: [f32; 5],
    // 7
    pub come: [f32; 6],
    seed: u32,
}
const FULL: T2 = ("Three is all I can carry.", "Mình chỉ mang được ba thứ thôi.");
impl Land {
    pub fn new(n: usize, seed: u32) -> Land {
        let mut w = Land {
            n, t: 0., p: vec2(330., 560.), v: Vec2::ZERO, z: side(n, 330.), vz: 0., solid: vec![], air: false, fx: 1., walk: 0., body: 90., mind: 85., sit: None, rooted: 0., nap: 0., over: false, doing: None,
            fruit: vec![0.; FRUIT[n].len()], tangles: vec![], petals: vec![false; TASKS[n].len()], open: false, sits: 0, long: 0., ev: vec![], carry: vec![], talk: 0, swim: false, lost: 0.,
            want: [0, 1, 2, 2, 0, 1], hung: [false; 6], lit: [false; 6], made: 0, flame: 0., fold: None,
            stock: [vec![0, 5], vec![1, 2], vec![3, 6], vec![4, 7]], need: [0, 1, 2, 3, 4], given: [false; 5], pot: 0, float: [1.; BOATS],
            mended: [false; 4], chime: [false; 3], pals: PALS.map(|x| Pal { x, v: 0., heart: 0.3, scared: false, over: false }), follow: None, gust: 0.,
            round: 0, msg: 0, birds: [Bird { p: Vec2::ZERO, st: 0, t: 0. }; 5], eround: 0, tune: [0; 5], hole: 3, play: None, ask: false, ring: [0.; 3],
            soft: [0.; 5], gone: [false; 5], bowed: false, throw: None, roam: [0.; 5], come: [0.; 6], seed: seed | 1,
        };
        for _ in 0..8 {
            w.r();
        }
        for i in (1..6).rev() {
            let j = w.r() as usize % (i + 1);
            w.want.swap(i, j);
        }
        for i in (1..5).rev() {
            let j = w.r() as usize % (i + 1);
            w.need.swap(i, j);
        }
        for h in HEAVY {
            w.float[h] = 0.;
        }
        if n == 7 {
            w.body = 100.;
            w.mind = 100.;
        }
        w.p.y = w.floor(w.p.x);
        w.tangles = TANGLES[n].iter().enumerate().map(|(i, x)| Tangle { p: vec2(*x, w.floor(*x) - 100.), home: *x, z: side(n, *x), st: 0, t: i as f32 }).collect();
        for i in 0..5 {
            w.birds[i].p = w.perch(i);
        }
        w.new_tune();
        w
    }
    fn r(&mut self) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed >> 7
    }
    /// The song goes up and comes down the same way; one note after the top is missing.
    fn new_tune(&mut self) {
        let a = self.r() as u8 % 3;
        let b = (a + 1 + self.r() as u8 % 2) % 3;
        let c = (0..3).find(|q| *q != a && *q != b).unwrap();
        self.tune = [a, b, c, b, a];
        self.hole = 3 + self.r() as usize % 2;
    }
    pub fn perch(&self, i: usize) -> Vec2 {
        vec2(PERCH[i], self.floor(PERCH[i]) - 66.)
    }
    pub fn stones(&self) -> usize {
        5 - self.gone.iter().filter(|g| **g).count()
    }
    pub fn count(v: &[bool]) -> usize {
        v.iter().filter(|a| **a).count()
    }
    /// how far each task is: (now, of)
    pub fn state(&self, i: usize) -> (usize, usize) {
        let c = Self::count;
        match (self.n, i) {
            (2, 0) => (self.made.min(6), 6),
            (2, 1) => (c(&self.hung), 6),
            (2, _) => (c(&self.lit), 6),
            (3, 0) => (self.stock.iter().filter(|s| s.is_empty()).count(), 4),
            (3, 1) => (c(&self.given), 5),
            (3, _) => (self.pot, 3),
            (4, 0) => (c(&self.mended), 4),
            (4, 1) => (c(&self.chime), 3),
            (4, _) => (self.pals.iter().filter(|p| p.over).count(), 3),
            (5, 0) => (self.round, 4),
            (5, 1) => (self.birds.iter().filter(|b| b.st == 2).count(), 5),
            (5, _) => (self.eround, 3),
            (6, 0) => (c(&self.gone), 5),
            (6, _) => (self.bowed as usize, 1),
            _ => (self.come.iter().filter(|q| **q > 0.).count(), 6),
        }
    }
    /// 0..1: how much of the place is well again
    pub fn healed(&self) -> f32 {
        let k = self.petals.len();
        (0..k).map(|i| { let (a, b) = self.state(i); a as f32 / b as f32 }).sum::<f32>() / k as f32
    }
    pub fn land(n: usize, x: f32) -> f32 {
        let b = |c: f32, w: f32| { let d = ((x - c) / w).abs(); if d < 1. { 0.5 + 0.5 * (d * std::f32::consts::PI).cos() } else { 0. } };
        match n {
            2 => 566. + (x * 0.0031).sin() * 7. - b(FLOWER[2], 340.) * 50. - b(OVEN, 200.) * 18.,
            3 => 560. + (x * 0.004).sin() * 5. - b(FLOWER[3], 300.) * 40.,
            4 => 552. - b(420., 460.) * 26. - b(FLOWER[4], 420.) * 60. + (x * 0.005).sin() * 6.,
            5 => 590. - b(800., 560.) * 120. - b(4000., 560.) * 120. - b(2400., 260.) * 14. + (x * 0.004).sin() * 8.,
            6 => 566. + (x * 0.0048).sin() * 13. + (x * 0.0021).sin() * 10.,
            _ => 566. + (x * 0.0036).sin() * 12. - b(FLOWER[7], 460.) * 56.,
        }
    }
    pub fn bridge(&self, x: f32) -> f32 {
        let q = (x - 2150.) / 900.;
        let e = 552. + (if x < 2150. { CLIFF.0 } else { CLIFF.1 } * 0.005).sin() * 6.;
        e + 58. * (1. - q * q).max(0.) + (self.t * 1.7 + x * 0.006).sin() * (2.5 + 5. * self.blowing()) * (1. - q.abs()).clamp(0., 1.)
    }
    pub fn deck(&self, i: usize) -> f32 {
        558. + 30. * (1. - self.float[i]) + (self.t * 1.3 + i as f32 * 1.7).sin() * 3.5
    }
    /// the floor under x; None = nothing there
    pub fn under(&self, x: f32) -> Option<f32> {
        match self.n {
            3 if x > SHORE.0 && x < SHORE.1 => {
                let i = ((x - 700.) / 300.).round().clamp(0., BOATS as f32 - 1.) as usize;
                if (x - boat(i)).abs() < HALF { Some(self.deck(i)) } else { None }
            }
            4 if x > CLIFF.0 && x < CLIFF.1 => {
                if (0..4).any(|i| !self.mended[i] && (x - GAPS[i]).abs() < GAPW) { None } else { Some(self.bridge(x)) }
            }
            n => Some(Self::land(n, x)),
        }
    }
    pub fn floor(&self, x: f32) -> f32 {
        self.under(x).unwrap_or(if self.n == 3 { RIVER + 34. } else { self.bridge(x) })
    }
    pub fn far(&self, x: f32) -> f32 {
        (x - self.p.x).hypot(side(self.n, x) - self.z)
    }
    pub fn speed(&self) -> f32 {
        self.v.x.hypot(self.vz)
    }
    pub fn attached(&self) -> usize {
        self.tangles.iter().filter(|t| t.st == 1).count()
    }
    pub fn seeing(&self) -> f32 {
        self.sit.map(|s| ((s - SEE) / 0.9).clamp(0., 1.)).unwrap_or(0.)
    }
    pub fn muddled(&self) -> bool {
        self.mind < 40. || self.attached() > 0
    }
    pub fn music_place(&self) -> bool {
        MUSIC[self.n].iter().any(|b| self.far(*b) < 130.)
    }
    pub fn all(&self) -> bool {
        self.petals.iter().all(|p| *p)
    }
    pub fn at_flower(&self) -> bool {
        self.all() && self.far(FLOWER[self.n]) < 170.
    }
    /// 0 calm .. 1 full wind
    pub fn blowing(&self) -> f32 {
        if self.n != 4 || self.all() {
            return 0.;
        }
        let q = self.gust - 7.2;
        (q * 4.).clamp(0., 1.) * ((GUST - self.gust) * 4.).clamp(0., 1.)
    }
    /// the wind is about to come
    pub fn warning(&self) -> bool {
        self.n == 4 && !self.all() && self.gust > if self.petals[1] { 5.4 } else { 6.5 } && self.gust < 7.4
    }
    pub fn on_bridge(&self) -> bool {
        self.n == 4 && self.p.x > CLIFF.0 - 10. && self.p.x < CLIFF.1 + 10.
    }
    pub fn noise(&self) -> f32 {
        let near = |x: f32, r: f32| (1. - self.far(x) / r).clamp(0., 1.);
        match self.n {
            2 => (0..6).filter(|i| !self.lit[*i]).map(|i| near(HOUSES[i], 190.)).fold(0., f32::max) * 0.6,
            3 => (0..4).filter(|i| !self.stock[*i].is_empty()).map(|i| near(boat(HEAVY[i]), 260.)).fold(0., f32::max) * 0.7,
            4 => self.blowing() * if self.on_bridge() { 1. } else { 0.3 },
            5 => if self.round < 4 { near(ELDER[self.round % 2], 420.) * 0.7 } else { 0. },
            6 => self.stones() as f32 * 0.09,
            _ => 0.,
        }
    }
    fn petal(&mut self, i: usize) {
        if !self.petals[i] {
            self.petals[i] = true;
            self.ev.push(E::Petal(i));
        }
    }
    /// Which paper or lantern in the hand fits this door
    pub fn fitting(&self, i: usize) -> Option<usize> {
        self.carry.iter().position(|c| *c == 10 + self.want[i])
    }
    pub fn near(&self) -> Option<Opt> {
        let mut o: Vec<Opt> = vec![];
        let mut add = |x: f32, r: f32, id: u32, say: T2, time: f32, hard: bool| {
            if self.far(x) < r {
                o.push(Opt { x, id, say, time, hard });
            }
        };
        let i32_ = |i: usize| i as u32;
        add(GUIDE[self.n], 74., 1, ("Talk", "Hỏi chuyện"), 0., false);
        for (i, x) in FRUIT[self.n].iter().enumerate() {
            if self.fruit[i] <= 0. {
                add(*x, 56., 10 + i32_(i), ("Eat something", "Ăn một chút"), 0.7, false);
            }
        }
        match self.n {
            2 => {
                for i in 0..3 {
                    if !Self::count(&self.hung).eq(&6) {
                        add(PAPER[i], 52., 20 + i32_(i), [("Take fish paper", "Lấy giấy hình cá"), ("Take star paper", "Lấy giấy hình sao"), ("Take moon paper", "Lấy giấy hình trăng")][i], 0., false);
                    }
                }
                if self.carry.iter().any(|c| *c < 10) || self.fold.is_some() {
                    add(BENCH, 70., 30, if self.fold.is_some() { ("Fold now!", "Gấp nào!") } else { ("Make a lantern", "Làm đèn lồng") }, 0., false);
                }
                if self.flame <= 0. && !self.petals[2] {
                    add(OVEN, 70., 31, ("Take a little flame", "Xin một ngọn lửa nhỏ"), 0.5, false);
                }
                for i in 0..6 {
                    if !self.hung[i] {
                        if self.carry.iter().any(|c| *c >= 10) {
                            add(HOUSES[i], 70., 40 + i32_(i), ("Hang the lantern", "Treo đèn"), 0.5, false);
                        } else {
                            add(HOUSES[i], 60., 60 + i32_(i), ("Listen", "Nghe thử"), 0., false);
                        }
                    } else if !self.lit[i] && self.flame > 0. {
                        add(HOUSES[i], 70., 50 + i32_(i), ("Light it", "Thắp đèn"), 0.4, false);
                    }
                }
            }
            3 => {
                for i in 0..4 {
                    if !self.stock[i].is_empty() {
                        add(boat(HEAVY[i]), 80., 20 + i32_(i), ("Take something away", "Lấy bớt một món"), 0.5, true);
                    }
                }
                for i in 0..5 {
                    if !self.given[i] {
                        add(boat(NEEDY[i]), 80., 30 + i32_(i), if self.carry.is_empty() { ("Listen", "Nghe thử") } else { ("Give", "Tặng") }, 0.3, false);
                    }
                }
                if self.carry.iter().any(|c| *c > 4) {
                    add(boat(POT), 80., 40, ("Into the pot!", "Cho vào nồi!"), 0.4, false);
                }
            }
            4 => {
                let wood = self.carry.iter().filter(|c| **c == 1).count();
                if Self::count(&self.mended) + wood < 4 {
                    add(WOOD, 64., 20, ("Take a board", "Lấy một tấm ván"), 0.6, true);
                }
                if !self.carry.contains(&2) && !self.petals[1] {
                    add(CHIMEBOX, 60., 21, ("Take the wind chimes", "Lấy chuông gió"), 0.3, false);
                }
                for i in 0..4 {
                    if !self.mended[i] && wood > 0 {
                        add(GAPS[i], 86., 30 + i32_(i), ("Put the board in", "Lắp ván"), 0.9, true);
                    }
                }
                for i in 0..3 {
                    if !self.chime[i] && self.carry.contains(&2) {
                        add(POSTS[i], 60., 40 + i32_(i), ("Hang up a chime", "Treo chuông"), 0.5, false);
                    }
                    if !self.pals[i].over && self.follow.is_none() {
                        add(self.pals[i].x, 64., 50 + i32_(i), ("Come, we go together", "Mình cùng đi nhé"), 0.2, false);
                    }
                }
            }
            5 => {
                if self.round < 4 {
                    let (a, b) = (self.round % 2, 1 - self.round % 2);
                    if self.msg == 0 {
                        add(ELDER[a], 84., 20, ("Take the message", "Nhận lời nhắn"), 0.3, false);
                    } else {
                        add(ELDER[b], 84., 21, ("Give the message", "Đưa lời nhắn"), 0.3, false);
                    }
                }
                if self.eround < 3 && self.play.is_none() {
                    add(WELL, 56., 30, ("Listen to the old song", "Nghe bài hát cũ"), 0., false);
                    if self.ask {
                        for i in 0..3 {
                            add(POTS[i], 48., 31 + i32_(i), ("This note?", "Nốt này chăng?"), 0., false);
                        }
                    }
                }
            }
            6 => {
                for i in 0..5 {
                    if !self.gone[i] && self.throw.is_none() {
                        add(MEMO[i], 120., 20 + i32_(i), if self.soft[i] >= 1. { ("Let it go", "Buông xuống") } else { ("Throw the stone away", "Ném hòn đá đi") }, 0.4, false);
                    }
                }
                if !self.bowed && self.stones() == 0 {
                    add(DOORS[4] - 46., 60., 30, ("Bow your head and go in", "Cúi đầu và bước vào"), 0.9, false);
                }
            }
            _ => {}
        }
        o.into_iter().min_by(|a, b| self.far(a.x).total_cmp(&self.far(b.x)))
    }
    fn say(&mut self, en: &'static str, vi: &'static str) {
        self.ev.push(E::Say((en, vi), 3.4));
    }
    fn finish(&mut self, o: Opt) {
        let id = o.id;
        let k = (id % 10) as usize;
        let me = self.p - vec2(0., 60.);
        match (self.n, id) {
            (_, 1) => {
                let h = HINTS[self.n];
                self.ev.push(E::Talk(h[self.talk % h.len()]));
                self.talk += 1;
            }
            (_, 10..=19) => {
                self.fruit[k] = 35.;
                self.body = (self.body + 40.).min(100.);
                self.ev.push(E::Snd("munch", 0.7));
            }
            // ---------------------------------------------------- fire
            (2, 20..=22) => {
                if self.carry.len() >= 3 {
                    self.ev.push(E::Say(FULL, 2.));
                } else {
                    self.carry.push(k as u8);
                    self.ev.push(E::Snd("pop", 0.4));
                }
            }
            (2, 30) => {
                if let Some(f) = &mut self.fold {
                    let zone = if self.mind < 40. { 0.2 } else { 0.38 };
                    f.flash = 1.;
                    if f.ph.sin().abs() < zone {
                        f.hits += 1;
                        self.ev.push(E::Snd(["n0", "n1", "n3"][(f.hits as usize - 1).min(2)], 0.6));
                        if f.hits == 3 {
                            let s = f.shape;
                            self.fold = None;
                            let q = self.carry.iter().position(|c| *c == s).unwrap();
                            self.carry[q] = 10 + s;
                            self.made += 1;
                            self.ev.push(E::Snd("light", 0.6));
                            self.ev.push(E::Burst(vec2(BENCH, me.y - 20.), 0xffd98a));
                            if self.made == 6 {
                                self.petal(0);
                            }
                        }
                    } else {
                        f.heat += 0.3;
                        self.mind -= 4.;
                        self.ev.push(E::Snd("hm", 0.4));
                    }
                } else if let Some(s) = self.carry.iter().find(|c| **c < 10) {
                    self.fold = Some(Fold { ph: 1.4, hits: 0, heat: 0., shape: *s, flash: 0. });
                    self.ev.push(E::Snd("click", 0.5));
                }
            }
            (2, 31) => {
                if Self::count(&self.hung) == 0 {
                    self.say("There is no lantern yet. Where would the flame live?", "Chưa có chiếc đèn nào. Lửa biết ở đâu?");
                } else {
                    self.flame = 1.;
                    self.ev.push(E::Snd("light", 0.5));
                    self.say("Hello, little one. Slowly, slowly.", "Chào bé lửa. Từ từ thôi nhé.");
                }
            }
            (2, 40..=45) => {
                if let Some(q) = self.fitting(k) {
                    self.carry.remove(q);
                    self.hung[k] = true;
                    self.ev.push(E::Snd("n2", 0.6));
                    self.ev.push(E::Burst(vec2(HOUSES[k], self.floor(HOUSES[k]) - 150.), 0xffe9b0));
                    if self.hung.iter().all(|h| *h) {
                        self.petal(1);
                    }
                } else {
                    self.mind -= 6.;
                    self.ev.push(E::Snd("hm", 0.5));
                    self.say("\"Pretty. But it is not mine.\" How should I know? Maybe if I sit down…", "\"Đẹp đấy. Nhưng không phải của tôi.\" Sao mình biết được? Hay thử ngồi xuống…");
                }
            }
            (2, 50..=55) => {
                self.lit[k] = true;
                self.flame = (self.flame - 0.1).max(0.05);
                self.ev.push(E::Snd("petal", 0.4));
                self.ev.push(E::Burst(vec2(HOUSES[k], self.floor(HOUSES[k]) - 150.), 0xffc860));
                if self.lit.iter().all(|h| *h) {
                    self.flame = 0.;
                    self.petal(2);
                }
            }
            (2, 60..=65) => {
                self.mind -= 3.;
                let s = [
                    ("\"Round or square? Red or gold? We must have one more meeting.\"", "\"Tròn hay vuông? Đỏ hay vàng? Phải họp thêm một buổi nữa.\""),
                    ("\"I have a plan for the plan.\"", "\"Tôi có kế hoạch cho bản kế hoạch rồi.\""),
                    ("\"If it is not perfect, I would rather sit in the dark.\"", "\"Không hoàn hảo thì tôi thà ngồi trong bóng tối.\""),
                    ("\"I think, so I am tired.\"", "\"Tôi nghĩ, nên tôi mệt.\""),
                    ("\"What will the neighbours say?\"", "\"Hàng xóm sẽ nói gì đây?\""),
                    ("\"Next year I will surely begin.\"", "\"Sang năm nhất định tôi bắt đầu.\""),
                ][k];
                self.ev.push(E::Talk(s));
            }
            // ---------------------------------------------------- water
            (3, 20..=23) => {
                if self.carry.len() >= 3 {
                    self.ev.push(E::Say(FULL, 2.));
                } else {
                    let g = self.stock[k].remove(0);
                    self.carry.push(g);
                    self.body -= 5.;
                    self.ev.push(E::Snd("pop", 0.5));
                    if self.stock[k].is_empty() {
                        self.ev.push(E::Snd("water", 0.7));
                        self.ev.push(E::Talk([("\"Oh! My boat can dance.\"", "\"Ơ! Thuyền tôi nhún nhảy được này.\""), ("\"Strange. Less, and I feel bigger.\"", "\"Lạ thật. Ít đi mà tôi thấy rộng ra.\""), ("\"I could not even see the river before.\"", "\"Trước đây tôi còn chẳng nhìn thấy sông.\""), ("\"Take it, take it! Now I can lie down.\"", "\"Lấy đi, lấy đi! Giờ tôi có chỗ nằm rồi.\"")][k]));
                    }
                    if self.stock.iter().all(|s| s.is_empty()) {
                        self.petal(0);
                    }
                }
            }
            (3, 30..=34) => {
                if let Some(q) = self.carry.iter().position(|c| *c == self.need[k]) {
                    self.carry.remove(q);
                    self.given[k] = true;
                    self.ev.push(E::Snd("light", 0.6));
                    self.ev.push(E::Burst(vec2(boat(NEEDY[k]), self.deck(NEEDY[k]) - 80.), 0xffe08a));
                    self.ev.push(E::Talk([("\"Rice! I had forgotten to eat.\"", "\"Cơm! Tôi quên cả ăn.\""), ("\"A hat. The sun was so loud.\"", "\"Cái nón. Nắng gắt quá trời.\""), ("\"A lamp. Now the night is not so big.\"", "\"Cái đèn. Giờ đêm không còn to thế nữa.\""), ("\"A blanket. I was only cold.\"", "\"Cái chăn. Hoá ra tôi chỉ lạnh thôi.\""), ("\"A flute! I used to play. I used to laugh, too.\"", "\"Cây sáo! Ngày xưa tôi hay thổi. Ngày xưa tôi cũng hay cười.\"")][self.need[k] as usize]));
                    if self.given.iter().all(|h| *h) {
                        self.petal(1);
                    }
                } else {
                    self.mind -= 4.;
                    self.ev.push(E::Talk([("\"I want a bigger boat! And a bigger hat for the boat!\"", "\"Tôi muốn thuyền to hơn! Và cái nón to hơn cho thuyền!\""), ("\"I want what HE has!\"", "\"Tôi muốn thứ ÔNG KIA có!\""), ("\"I want a hundred fish and a fish for each fish!\"", "\"Tôi muốn trăm con cá, và mỗi con cá một con cá!\""), ("\"I want everything, but blue!\"", "\"Tôi muốn tất cả, nhưng phải màu xanh!\""), ("\"I want… I want… I forgot. More!\"", "\"Tôi muốn… tôi muốn… quên rồi. Thêm nữa!\"")][k]));
                }
            }
            (3, 40) => {
                let q = self.carry.iter().position(|c| *c > 4).unwrap();
                self.carry.remove(q);
                self.pot += 1;
                self.ev.push(E::Snd("plop", 0.8));
                self.ev.push(E::Burst(vec2(boat(POT), self.deck(POT) - 70.), 0xfff3d0));
                if self.pot == 3 {
                    self.petal(2);
                }
            }
            // ---------------------------------------------------- wind
            (4, 20) => {
                if self.carry.iter().filter(|c| **c == 1).count() >= 2 {
                    self.say("Two boards are enough for two arms.", "Hai tay thì hai tấm là đủ.");
                } else {
                    self.carry.push(1);
                    self.body -= 5.;
                    self.ev.push(E::Snd("dig", 0.5));
                }
            }
            (4, 21) => {
                self.carry.push(2);
                self.ev.push(E::Snd("light", 0.5));
            }
            (4, 30..=33) => {
                let q = self.carry.iter().position(|c| *c == 1).unwrap();
                self.carry.remove(q);
                self.mended[k] = true;
                self.body -= 6.;
                self.ev.push(E::Snd("dig", 0.8));
                if self.mended.iter().all(|h| *h) {
                    self.petal(0);
                }
            }
            (4, 40..=42) => {
                self.chime[k] = true;
                self.ev.push(E::Snd(["n1", "n2", "n3"][k], 0.7));
                if self.chime.iter().all(|h| *h) {
                    self.carry.retain(|c| *c != 2);
                    self.petal(1);
                }
            }
            (4, 50..=52) => {
                if !self.petals[0] {
                    self.ev.push(E::Talk([("\"There are holes in the bridge. I can see the clouds through them.\"", "\"Cầu có lỗ. Em nhìn thấy mây qua đó.\""), ("\"Meh. No floor, no goat.\"", "\"Be be. Không có ván, không có dê.\""), ("\"Mend it first, child. I will wait. I am good at waiting.\"", "\"Sửa cầu trước đi cháu. Ông đợi. Ông đợi giỏi lắm.\"")][k]));
                } else {
                    self.follow = Some(k);
                    self.pals[k].heart = 0.6;
                    self.ev.push(E::Snd("n2", 0.5));
                    self.ev.push(E::Talk([("\"I am afraid of the wind. You will not run?\"", "\"Em sợ gió lắm. Anh chị đừng chạy nhé?\""), ("\"Meh! I am not afraid. My legs are.\"", "\"Be be! Tôi có sợ đâu. Chân tôi sợ.\""), ("\"I am slow. Everybody always goes ahead.\"", "\"Ông chậm lắm. Ai cũng toàn đi trước thôi.\"")][k]));
                }
            }
            // ---------------------------------------------------- sky
            (5, 20) => {
                self.msg = 1;
                self.mind -= 5.;
                self.ev.push(E::Snd("hm", 0.5));
                self.ev.push(E::Talk(WORDS[self.round].0));
            }
            (5, 21) => {
                if self.msg == 2 {
                    self.ev.push(E::Talk(THANKS[self.round]));
                    self.ev.push(E::Snd("light", 0.6));
                    self.ev.push(E::Burst(me, 0xbfe6ff));
                    self.msg = 0;
                    self.round += 1;
                    if self.round == 4 {
                        self.petal(0);
                    }
                } else {
                    self.msg = 0;
                    self.mind -= 18.;
                    self.ev.push(E::Shake(0.4));
                    self.ev.push(E::Snd("boom", 0.7));
                    self.ev.push(E::Talk(("\"WHAT did they say?! Go back and tell them they are cabbages!\"", "\"Họ nói CÁI GÌ?! Quay lại bảo họ là đồ bắp cải!\"")));
                }
            }
            (5, 30) => {
                self.play = Some(-0.2);
                self.ask = false;
            }
            (5, 31..=33) => {
                let k = k - 1;
                self.ring[k] = 1.;
                self.ev.push(E::Snd(["n0", "n2", "n3"][k], 0.7));
                if self.tune[self.hole] as usize == k {
                    self.eround += 1;
                    self.ask = false;
                    self.ev.push(E::Snd("light", 0.6));
                    self.ev.push(E::Burst(vec2(POTS[k], self.floor(POTS[k]) - 60.), 0xbfe6ff));
                    if self.eround == 3 {
                        self.petal(2);
                    } else {
                        self.say("That one! The song has another hole.", "Đúng nốt này! Bài hát còn một chỗ trống nữa.");
                        self.new_tune();
                    }
                } else {
                    self.mind -= 8.;
                    self.ev.push(E::Snd("hm", 0.4));
                    self.say("Not this one. It sounds like a door.", "Không phải. Nghe như tiếng cửa kêu.");
                }
            }
            // ---------------------------------------------------- light
            (6, 20..=24) => {
                if self.soft[k] >= 1. {
                    self.gone[k] = true;
                    self.ev.push(E::Snd("petal", 0.5));
                    self.ev.push(E::Burst(me, 0xffffff));
                    self.say(["It is a bird now. It was only waiting.", "Lighter. I did not know I was bent.", "Funny. I can breathe down to my feet.", "Granny would laugh and give me soup.", "The bag is empty. There was nothing in it but me."][k], ["Nó thành chim rồi. Nó chỉ chờ thế thôi.", "Nhẹ hẳn. Mình không biết là mình đang còng lưng.", "Lạ ghê. Mình thở được xuống tận chân.", "Bà mà biết chắc bà cười rồi múc canh cho mình.", "Túi rỗng rồi. Trong đó chẳng có gì ngoài mình."][k]);
                    if self.stones() == 0 {
                        self.petal(0);
                    }
                } else {
                    self.throw = Some(0.);
                    self.body -= 6.;
                    self.ev.push(E::Snd("whoosh", 0.6));
                }
            }
            (6, 30) => {
                self.bowed = true;
                self.p.x = DOORS[4] + 70.;
                self.ev.push(E::Snd("bowl", 0.7));
                self.petal(1);
            }
            _ => {}
        }
    }
    /// what happens by itself in each place
    fn tick(&mut self) {
        let sat = self.sit.unwrap_or(0.);
        match self.n {
            2 => {
                let tired = self.mind < 40.;
                let mut burnt = false;
                if let Some(f) = &mut self.fold {
                    f.ph += DT * if tired { 5.2 } else { 2.7 + f.hits as f32 * 0.35 };
                    f.heat += DT * if tired { 0.11 } else { 0.05 };
                    f.flash = (f.flash - DT * 4.).max(0.);
                    burnt = f.heat >= 1.;
                }
                if burnt {
                    let s = self.fold.take().unwrap().shape;
                    let q = self.carry.iter().position(|c| *c == s).unwrap();
                    self.carry.remove(q);
                    self.mind -= 6.;
                    self.ev.push(E::Snd("hm", 0.6));
                    self.ev.push(E::Burst(vec2(BENCH, self.p.y - 80.), 0x6a5a56));
                    self.say("Burnt! I was thinking about thinking.", "Cháy mất rồi! Mình mải nghĩ về chuyện nghĩ.");
                }
                if self.flame > 0. {
                    self.flame += DT * if self.sit.is_some() { 0.28 } else { -0.012 - 0.15 * (self.speed() / SPEED) };
                    self.flame = self.flame.min(1.);
                    if self.flame <= 0. {
                        self.flame = 0.;
                        self.ev.push(E::Snd("back", 0.4));
                        self.say("Puff. The flame got tired, too. Back to the oven.", "Phụt. Lửa cũng mệt rồi. Quay lại lò thôi.");
                    }
                }
            }
            3 => {
                for i in 0..4 {
                    let g = 1. - self.stock[i].len() as f32 / 2.;
                    let f = &mut self.float[HEAVY[i]];
                    *f += (g - *f) * DT * 1.6;
                }
            }
            4 => {
                let was = self.gust;
                // the wind rests as long as somebody sits quietly: then there is always time to walk on
                if self.sit.is_none() || self.gust > 1. { self.gust = (self.gust + DT) % GUST; }
                if !self.all() {
                    if was < 7.2 && self.gust >= 7.2 {
                        self.ev.push(E::Snd("gust", 0.9));
                    }
                    let w0 = if self.petals[1] { 5.4 } else { 6.5 };
                    if was < w0 && self.gust >= w0 && self.chime.iter().any(|c| *c) {
                        self.ev.push(E::Snd("light", 0.35));
                    }
                }
                let blow = self.blowing();
                if blow > 0.3 && self.on_bridge() && self.sit.is_none() {
                    self.p.x -= 105. * blow * DT;
                }
                if let Some(k) = self.follow {
                    let mut p = self.pals[k];
                    let d = self.p.x - p.x;
                    let near = d.abs();
                    let on = p.x > CLIFF.0 && p.x < CLIFF.1;
                    let together = self.sit.is_some() && near < 120.;
                    p.heart += DT * if together { 0.42 } else if on && blow > 0.3 { -0.6 } else if near > 170. { -0.16 } else if near < 100. { 0.05 } else { 0. };
                    p.heart = p.heart.clamp(0., 1.);
                    if p.heart <= 0.02 && !p.scared {
                        p.scared = true;
                        self.ev.push(E::Snd("hm", 0.4));
                        self.ev.push(E::Say([("She has sat down and shut her eyes. I will sit beside her.", "Em ấy ngồi thụp xuống, nhắm tịt mắt. Mình ngồi cạnh em vậy."), ("The goat has forgotten how legs work. Let us sit a little.", "Dê quên mất cách dùng chân rồi. Ngồi với nó một lát."), ("He cannot go on. No hurry. I will sit with him.", "Ông không đi nổi nữa. Không vội. Mình ngồi với ông.")][k], 4.));
                    }
                    if p.heart > 0.6 {
                        p.scared = false;
                    }
                    let go = !p.scared && near > 44. && near < 420. && !(on && blow > 0.3) && self.sit.is_none();
                    let want = if go { d.signum() * PALV[k] } else { 0. };
                    p.v += (want - p.v) * DT * 7.;
                    p.x += p.v * DT;
                    if p.x > CLIFF.1 + 60. {
                        p.over = true;
                        p.v = 0.;
                        self.follow = None;
                        self.ev.push(E::Snd("petal", 0.4));
                        self.ev.push(E::Talk([("\"We did it! The wind only wanted to play.\"", "\"Mình làm được rồi! Gió chỉ muốn chơi thôi.\""), ("\"Meh. I knew it all the time.\"", "\"Be be. Tôi biết ngay từ đầu mà.\""), ("\"You walked beside me. That was the whole bridge.\"", "\"Cháu đi bên cạnh ông. Cây cầu chỉ có thế thôi.\"")][k]));
                    }
                    self.pals[k] = p;
                    if self.pals.iter().all(|p| p.over) {
                        self.petal(2);
                    }
                }
                for (i, p) in self.pals.iter_mut().enumerate() {
                    if p.over {
                        let to = CLIFF.1 + 150. + i as f32 * 80.;
                        p.x += (to - p.x).clamp(-90., 90.) * DT;
                        p.v = if (to - p.x).abs() > 6. { 80. } else { 0. };
                    }
                }
            }
            5 => {
                if self.msg == 1 {
                    if self.sit.is_none() {
                        self.mind -= 2.2 * DT;
                    } else if sat > QUICK - 0.6 {
                        self.msg = 2;
                        self.ev.push(E::Snd("light", 0.5));
                        self.ev.push(E::Say(WORDS[self.round].1, 5.));
                    }
                }
                for l in &mut self.ring {
                    *l = (*l - DT * 2.).max(0.);
                }
                if let Some(t) = self.play {
                    let b = 0.5;
                    let n = t + DT;
                    let (a, c) = ((t / b).floor() as i32, (n / b).floor() as i32);
                    if c != a && (0..5).contains(&c) && c as usize != self.hole {
                        self.ev.push(E::Snd(["n0", "n2", "n3"][self.tune[c as usize] as usize], 0.7));
                    }
                    if n > b * 5.4 {
                        self.play = None;
                        self.ask = true;
                    } else {
                        self.play = Some(n);
                    }
                }
                for i in 0..5 {
                    let home = self.perch(i);
                    let mut b = self.birds[i];
                    b.t += DT;
                    match b.st {
                        0 => {
                            b.p += (home - b.p) * DT * 3.;
                            let d = self.far(home.x);
                            if d < 135. && self.sit.is_none() && self.speed() > 45. {
                                b.st = 1;
                                b.t = 0.;
                                self.ev.push(E::Snd("squeak", 0.12));
                                if self.birds.iter().all(|b| b.st != 2) {
                                    self.say("Gone. I came too fast. Next time I stop earlier and sit.", "Bay mất. Mình lao đến nhanh quá. Lần sau dừng sớm hơn rồi ngồi xuống.");
                                }
                            } else if d < 240. && sat > 6. {
                                b.st = 2;
                                b.t = i as f32;
                                self.ev.push(E::Snd("light", 0.4));
                                self.ev.push(E::Burst(b.p, 0xbfe6ff));
                            }
                        }
                        1 => {
                            b.p += (home + vec2((b.t * 1.3).sin() * 90., -230. + (b.t * 2.).sin() * 20.) - b.p) * DT * 2.4;
                            if b.t > 3.5 && (self.far(home.x) > 175. || self.sit.is_some()) {
                                b.st = 0;
                            }
                        }
                        _ => {
                            let a = b.t * 1.1 + i as f32 * 1.256;
                            let to = if self.sit.is_some() { self.p + vec2((i as f32 - 2.) * 46. + if i > 1 { 24. } else { -24. }, -10. - (i % 2) as f32 * 4.) } else { self.p + vec2(-30. * self.fx + a.cos() * 70., -150. + a.sin() * 26.) };
                            b.p += (to - b.p) * DT * 3.;
                        }
                    }
                    self.birds[i] = b;
                }
                if self.birds.iter().all(|b| b.st == 2) {
                    self.petal(1);
                }
            }
            6 => {
                if let Some(t) = self.throw {
                    self.throw = if t + DT > 1.5 { None } else { Some(t + DT) };
                    if t < 1.4 && t + DT >= 1.4 {
                        self.ev.push(E::Snd("bump", 0.7));
                        self.say("It came back. It always comes back.", "Nó quay lại. Lúc nào nó cũng quay lại.");
                    }
                }
                for i in 0..5 {
                    if !self.gone[i] && self.far(MEMO[i]) < 160. {
                        if self.sit.is_some() {
                            let was = self.soft[i];
                            self.soft[i] = (was + DT / (QUICK - 0.3)).min(1.);
                            if was < 1. && self.soft[i] >= 1. {
                                self.ev.push(E::Snd("light", 0.5));
                                self.ev.push(E::Say(MEMS[i].1, 5.));
                            }
                        } else if self.soft[i] < 1. {
                            self.soft[i] = (self.soft[i] - DT * 0.2).max(0.);
                        }
                    }
                }
                self.lost = (self.lost - DT).max(0.);
                for i in 0..5 {
                    self.roam[i] += DT * (0.7 + i as f32 * 0.07);
                    let x = self.roamer(i);
                    if self.far(x) < 48. && self.sit.is_none() && self.rooted <= 0. && self.lost <= 0. && !self.all() {
                        self.lost = 1.4;
                        let s = (self.p.x - x).signum();
                        self.v.x = s * 260.;
                        self.mind -= 9.;
                        self.ev.push(E::Snd("whoosh", 0.4));
                        self.ev.push(E::Say(if i % 2 == 0 { ("Yesterday: \"Do you remember? Do you REMEMBER?\"", "Hôm Qua: \"Nhớ không? Có NHỚ không hả?\"") } else { ("Tomorrow: \"And what if? And what IF?\"", "Ngày Mai: \"Nhỡ đâu thì sao? NHỠ ĐÂU?\"") }, 2.4));
                    }
                }
                // a door lets you pass only with a light bag
                for (k, d) in DOORS.iter().enumerate() {
                    let ok = if k == 4 { self.bowed } else { self.stones() <= 4 - k };
                    if !ok && self.p.x > d - 44. && self.p.x < d + 60. {
                        self.p.x = d - 44.;
                        self.v.x = 0.;
                        if self.t % 4. < DT {
                            self.say("The bag does not fit through the door.", "Chiếc túi không lọt qua cửa.");
                        }
                    }
                }
            }
            7 => {
                for i in 0..6 {
                    if self.come[i] > 0. {
                        self.come[i] = (self.come[i] + DT * 0.4).min(1.);
                    } else if self.far(bed(i)) < 150. && sat > 7. {
                        self.come[i] = 0.01;
                        self.ev.push(E::Snd("petal", 0.5));
                        self.ev.push(E::Say([("The earth! The ground laughs when it walks.", "Đất đây rồi! Nó đi mà mặt đất rung lên cười."), ("The dragon! It still smells of paper and glue.", "Rồng! Vẫn thơm mùi giấy và hồ dán."), ("The old turtle. It brought soup.", "Cụ rùa. Cụ mang cả canh đến."), ("The crane, and behind it a small wind.", "Chim hạc, và theo sau là một làn gió nhỏ."), ("One bird, or a hundred. They cannot decide.", "Một con chim, hay một trăm con. Chúng chưa quyết được."), ("My shadow! It learned to shine.", "Cái bóng của mình! Nó biết toả sáng rồi.")][i], 4.));
                    }
                }
                if self.come.iter().all(|c| *c >= 1.) {
                    self.petal(0);
                }
            }
            _ => {}
        }
    }
    pub fn roamer(&self, i: usize) -> f32 {
        ROAM[i].0 + self.roam[i].sin() * ROAM[i].1
    }
    pub fn step(&mut self, i: &In) {
        self.t += DT;
        for f in &mut self.fruit {
            *f = (*f - DT).max(0.);
        }
        if self.open {
            if self.n == 7 && self.sit.is_some() {
                self.long += DT;
            }
            return;
        }
        self.rooted = (self.rooted - DT).max(0.);
        self.tick();
        if self.nap > 0. {
            self.nap -= DT;
            self.body = (self.body + DT * 9.).min(100.);
            self.v = Vec2::ZERO;
            self.vz = 0.;
            return;
        }
        let home = self.n == 7;
        let bloom = |me: &mut Land| {
            me.open = true;
            me.ev.push(E::Bloom);
        };
        if i.sit && !self.air && !self.swim && self.doing.is_none() {
            self.fold = None;
            if home && self.at_flower() && self.sit.unwrap_or(0.) > ENOUGH {
                bloom(self);
                return;
            }
            self.sit = if self.sit.is_some() { None } else { Some(0.) };
            if self.sit.is_some() {
                self.sits += 1;
            }
        } else if self.sit.map(|s| s > 0.4).unwrap_or(false) && (i.moves() || i.jump) {
            if home && self.at_flower() && self.sit.unwrap_or(0.) > ENOUGH {
                bloom(self);
                return;
            }
            self.sit = None;
        }
        if let Some(s) = self.sit {
            let n = s + DT;
            self.sit = Some(n);
            self.v.x *= 0.88;
            self.vz *= 0.88;
            if n > 0.5 {
                let k = if self.music_place() { 1.9 } else { 1. };
                self.mind = (self.mind + 6. * k * DT).min(100.);
                self.body = (self.body + 6. * DT).min(100.);
            }
            if s < QUICK && n >= QUICK {
                self.ev.push(E::Quick);
            }
            if s < DEEP && n >= DEEP {
                self.rooted = 30.;
                self.ev.push(E::Deep);
                if self.at_flower() && !home {
                    bloom(self);
                    return;
                }
            }
            if home && self.at_flower() {
                self.long = n;
                if n >= LONG {
                    bloom(self);
                    return;
                }
            }
            if self.mind > 30. {
                self.over = false;
            }
        }
        // ---- tangles
        let me = self.p - vec2(0., 74.);
        let mut hung = self.attached();
        let still = self.sit.is_some();
        let calm = self.sit.map(|s| s > SEE).unwrap_or(false);
        let mut out = vec![];
        let n = self.n;
        let ys: Vec<f32> = self.tangles.iter().map(|g| self.floor(g.home)).collect();
        for (k, g) in self.tangles.iter_mut().enumerate() {
            g.t += DT;
            let d = me - g.p;
            let dz = self.z - g.z;
            let far = d.length().hypot(dz);
            match g.st {
                0 => {
                    if far < 310. && !still && self.rooted <= 0. {
                        g.p += d / far.max(1.) * 68. * DT;
                        g.z += dz / far.max(1.) * 68. * DT;
                        if far < 30. && hung < 3 {
                            g.st = 1;
                            hung += 1;
                            out.push(E::Tangled);
                        }
                    } else {
                        let h = vec2(g.home + (g.t * 0.5).sin() * 70., ys[k] - 110. + (g.t * 1.3).sin() * 18.);
                        g.p += (h - g.p).clamp_length_max(55. * DT);
                        g.z += (side(n, g.home) + 60. - g.z).clamp(-40. * DT, 40. * DT);
                    }
                    if calm && far < 280. && g.t % 0.6 < DT {
                        g.st = 2;
                        g.t = 0.;
                        out.push(E::Free(g.p));
                    }
                }
                1 => {
                    let a = g.t * 2.1 + k as f32 * 2.1;
                    let to = me + vec2(a.cos() * 34., -26. + (a * 1.7).sin() * 14.) - g.p;
                    g.p += to * (DT * 9.);
                    g.z += (self.z + a.sin() * 34. - g.z) * (DT * 9.);
                    if calm && g.t % 0.5 < DT {
                        g.st = 2;
                        g.t = 0.;
                        out.push(E::Free(g.p));
                    }
                }
                _ => g.p += vec2((g.t * 1.1 + k as f32).sin() * 40., -26. * (1. - g.t * 0.2).max(-0.2)) * DT,
            }
        }
        self.ev.extend(out);
        // ---- tiredness
        let ease = if self.rooted > 0. { 0.45 } else { 1. };
        let load = self.carry.len() as f32 + if self.n == 6 { self.stones() as f32 * 0.9 } else { 0. };
        if !still && !home {
            self.mind -= (0.3 + 3. * hung as f32 + 3.6 * self.noise()) * ease * DT;
            self.body -= (self.speed() / SPEED * (0.9 + 0.55 * load) + if self.swim { 1.5 } else { 0. }) * ease * DT;
        }
        // ---- hands
        if let Some((w, t)) = self.doing {
            self.v.x *= 0.8;
            self.vz *= 0.8;
            if t + DT >= w.time {
                self.doing = None;
                self.finish(w);
            } else {
                self.doing = Some((w, t + DT));
            }
        } else if !still && i.act && !self.air && !self.swim {
            if let Some(w) = self.near() {
                if self.over && w.id != 1 && !(10..20).contains(&w.id) {
                    self.ev.push(E::TooMuch);
                } else if w.hard && self.body < 15. {
                    self.ev.push(E::TooTired);
                } else if w.time == 0. {
                    self.finish(w);
                } else {
                    self.doing = Some((w, 0.));
                }
            }
        }
        // ---- legs
        let busy = still || self.doing.is_some();
        if self.fold.is_some() && (i.moves() || i.jump || self.far(BENCH) > 80.) {
            self.fold = None;
        }
        let weak = 0.5 + 0.5 * (self.body / 35.).min(1.);
        let mut sp = SPEED * weak * if self.over { 0.55 } else { 1. } * (1. - 0.045 * load);
        if self.swim {
            sp *= 0.5;
        }
        if let Some(k) = self.follow {
            // hand in hand
            if (self.p.x - self.pals[k].x).abs() < 84. {
                sp = sp.min(PALV[k] * 1.12);
            }
        }
        let go = vec2(i.dir, i.dz).clamp_length_max(1.) * if busy { 0. } else { sp };
        let want = go.x;
        self.vz += (go.y - self.vz) * DT * 5.;
        self.v.x += (want - self.v.x) * DT * if self.lost > 0.9 { 2. } else { 5. };
        self.p.x = (self.p.x + self.v.x * DT).clamp(70., LEN[self.n] - 90.);
        self.z += self.vz * DT;
        for (x, z, r) in &self.solid {
            let d = vec2(self.p.x - x, self.z - z);
            if d.length() < *r {
                let q = d.normalize_or_zero() * *r;
                self.p.x = x + q.x;
                self.z = z + q.y;
            }
        }
        let (a, b) = room(self.n, self.p.x);
        self.z += (self.z.clamp(a, b) - self.z) * 0.25;
        if self.speed() > 8. {
            if want != 0. {
                self.fx = want.signum();
            }
            self.walk += self.speed() * DT * 0.052;
        }
        if i.jump && !self.air && !busy && !self.swim {
            self.v.y = -600. * (0.8 + 0.2 * weak) * if self.n == 6 { 1. - 0.05 * self.stones() as f32 } else { 1. };
            self.air = true;
            self.body -= if home { 0. } else { 1.2 * ease };
            if self.flame > 0. {
                self.flame = (self.flame - 0.08).max(0.01);
            }
            self.ev.push(E::Jump);
        }
        let g = self.under(self.p.x);
        if self.air {
            let was = self.p.y;
            self.v.y += 1500. * DT;
            self.p.y += self.v.y * DT;
            match g {
                Some(g) if self.p.y >= g && was <= g + 26. => {
                    self.p.y = g;
                    self.air = false;
                    self.v.y = 0.;
                }
                _ => {}
            }
        } else if self.swim {
            match g {
                Some(g) => {
                    self.p.y += (g - self.p.y) * DT * 14.;
                    if (g - self.p.y).abs() < 6. {
                        self.swim = false;
                    }
                }
                None => self.p.y += (RIVER + 34. - self.p.y) * DT * 6.,
            }
        } else if let Some(g) = g {
            self.p.y = g;
        } else {
            self.air = true;
            self.v.y = 60.;
        }
        if self.n == 3 && self.air && self.p.y > RIVER + 20. {
            self.air = false;
            self.swim = true;
            self.v.y = 0.;
            self.body -= 4.;
            self.ev.push(E::Snd("water", 0.8));
            self.ev.push(E::Burst(vec2(self.p.x, RIVER), 0xd4f1fb));
        }
        if self.n == 4 && self.air && self.p.y > 800. {
            // the wind is big, but it is not bad
            let x = if self.p.x < GAPS[0] + 60. { CLIFF.0 - 40. } else { GAPS.iter().filter(|g| **g < self.p.x + 40.).next_back().unwrap() - 70. };
            self.p = vec2(x, self.floor(x) - 260.);
            self.v = Vec2::ZERO;
            self.mind -= 6.;
            self.ev.push(E::Snd("gust", 0.8));
            self.say("The wind caught me and put me back. Thank you!", "Gió đỡ lấy mình rồi đặt lại lên cầu. Cảm ơn nhé!");
        }
        // ---- the end of strength is not the end of the game
        if self.body <= 0. {
            self.body = 1.;
            if !self.swim && !self.air {
                self.nap = 4.;
                self.doing = None;
                self.fold = None;
                self.ev.push(E::Nap);
            }
        }
        if self.mind <= 0. {
            self.mind = 0.;
            if !self.over {
                self.over = true;
                self.ev.push(E::TooMuch);
            }
        }
    }
    /// For the test version: this task is done.
    pub fn solve(&mut self, i: usize) {
        self.fold = None;
        match (self.n, i) {
            (2, 0) => self.made = 6,
            (2, 1) => { self.hung = [true; 6]; self.carry.clear(); }
            (2, _) => { self.lit = [true; 6]; self.flame = 0.; }
            (3, 0) => { self.stock = Default::default(); }
            (3, 1) => { self.given = [true; 5]; self.carry.retain(|c| *c > 4); }
            (3, _) => { self.pot = 3; self.carry.retain(|c| *c < 5); }
            (4, 0) => { self.mended = [true; 4]; self.carry.retain(|c| *c != 1); }
            (4, 1) => { self.chime = [true; 3]; self.carry.retain(|c| *c != 2); }
            (4, _) => { self.follow = None; for (k, p) in self.pals.iter_mut().enumerate() { p.over = true; p.x = CLIFF.1 + 150. + k as f32 * 80.; } }
            (5, 0) => { self.round = 4; self.msg = 0; }
            (5, 1) => self.birds.iter_mut().for_each(|b| b.st = 2),
            (5, _) => { self.eround = 3; self.play = None; self.ask = false; }
            (6, 0) => { self.gone = [true; 5]; self.soft = [1.; 5]; }
            (6, _) => self.bowed = true,
            _ => self.come = [1.; 6],
        }
        self.petals[i] = true;
    }
    pub fn place(&mut self, x: f32) {
        self.p = vec2(x, self.floor(x));
        self.z = side(self.n, x);
        self.vz = 0.;
        self.v = Vec2::ZERO;
        self.air = false;
        self.swim = false;
        self.sit = None;
        self.doing = None;
        self.nap = 0.;
    }
    /// A player for tests, pictures and "watch it play".
    pub fn bot(&self) -> In {
        let mut i = self.think();
        if self.sit.is_none() && !i.sit && !i.act && (i.dir != 0. || (side(self.n, self.p.x) - self.z).abs() > 12.) {
            i.dz = ((side(self.n, self.p.x + i.dir * 30.) - self.z) / 25.).clamp(-1., 1.);
        }
        i
    }
    fn think(&self) -> In {
        let mut i = In::default();
        let tick = (self.t * 60.) as i32;
        if let Some(s) = self.sit {
            if self.at_flower() {
                return i;
            }
            let x = self.p.x;
            let stay = match self.n {
                4 => self.on_bridge() && (self.warning() || self.blowing() > 0.) || self.follow.map(|k| self.pals[k].heart < 0.75).unwrap_or(false),
                5 => self.msg == 1 || (0..5).any(|b| self.birds[b].st != 2 && self.far(PERCH[b]) < 235. && s < 16.),
                6 => (0..5).any(|k| !self.gone[k] && self.soft[k] < 1. && (MEMO[k] - x).abs() < 150.),
                7 => (0..6).any(|k| self.come[k] == 0. && (bed(k) - x).abs() < 140.),
                2 => self.flame > 0. && self.flame < 0.95,
                _ => false,
            };
            i.sit = s > QUICK && self.mind > 78. && self.attached() == 0 && !stay;
            return i;
        }
        if self.air || self.doing.is_some() || self.nap > 0. {
            i.dir = if self.air { self.fx } else { 0. };
            return i;
        }
        let stop = self.speed() < 25.;
        if !self.swim && (self.mind < 45. || self.attached() > 1) || self.over {
            i.sit = !self.swim;
            i.dir = if self.swim { self.fx } else { 0. };
            return i;
        }
        // walk to x, jump over holes, then do `id`
        let go = |x: f32, id: std::ops::RangeInclusive<u32>| -> In {
            let mut i = In::default();
            let d = x - self.p.x;
            if d.abs() < 26. {
                i.act = stop && self.near().map(|o| id.contains(&o.id)).unwrap_or(false) && tick % 12 == 0;
                if !i.act && tick % 12 == 0 && d.abs() > 6. {
                    i.dir = d.signum();
                }
            } else {
                i.dir = d.signum();
                if !self.swim && self.under(self.p.x + i.dir * 16.).is_none() {
                    i.jump = true;
                }
            }
            i
        };
        if self.body < 30. && self.follow.is_none() && !(self.n == 6) {
            if let Some(k) = (0..self.fruit.len()).filter(|k| self.fruit[*k] <= 0.).min_by(|a, b| (FRUIT[self.n][*a] - self.p.x).abs().total_cmp(&(FRUIT[self.n][*b] - self.p.x).abs())) {
                return go(FRUIT[self.n][k], 10..=19);
            }
        }
        if self.body < 22. && !self.swim && self.under(self.p.x).is_some() {
            i.sit = true;
            return i;
        }
        match self.n {
            2 if !self.all() => {
                if self.flame > 0. {
                    if self.flame < 0.25 {
                        i.sit = true;
                        return i;
                    }
                    let k = (0..6).filter(|k| self.hung[*k] && !self.lit[*k]).min_by(|a, b| (HOUSES[*a] - self.p.x).abs().total_cmp(&(HOUSES[*b] - self.p.x).abs())).unwrap();
                    return go(HOUSES[k], 50..=55);
                }
                if Self::count(&self.hung) == 6 {
                    return go(OVEN, 31..=31);
                }
                if let Some(f) = self.fold {
                    i.act = f.ph.sin().abs() < 0.14 && f.flash <= 0.;
                    return i;
                }
                let todo: Vec<usize> = (0..6).filter(|k| !self.hung[*k]).take(3).collect();
                if self.carry.iter().all(|c| *c >= 10) && self.carry.len() == todo.len().min(3) && !self.carry.is_empty() || self.carry.iter().all(|c| *c >= 10) && !self.carry.is_empty() && self.p.x < 1600. || self.carry.iter().all(|c| *c >= 10) && !self.carry.is_empty() && self.p.x > 2700. {
                    let k = *todo.iter().find(|k| self.fitting(**k).is_some()).unwrap();
                    return go(HOUSES[k], 40..=45);
                }
                for s in 0..3u8 {
                    let need = todo.iter().filter(|k| self.want[**k] == s).count();
                    if self.carry.iter().filter(|c| **c == s || **c == 10 + s).count() < need {
                        return go(PAPER[s as usize], 20..=22);
                    }
                }
                return go(BENCH, 30..=30);
            }
            3 if !self.all() => {
                if let Some(c) = self.carry.first().filter(|_| self.carry.len() == 3 || self.stock.iter().all(|s| s.is_empty())) {
                    if *c > 4 {
                        return go(boat(POT), 40..=40);
                    }
                    let k = self.need.iter().position(|n| n == c).unwrap();
                    return go(boat(NEEDY[k]), 30..=34);
                }
                let k = (0..4).filter(|k| !self.stock[*k].is_empty()).min_by(|a, b| (boat(HEAVY[*a]) - self.p.x).abs().total_cmp(&(boat(HEAVY[*b]) - self.p.x).abs())).unwrap();
                return go(boat(HEAVY[k]), 20..=23);
            }
            4 if !self.all() => {
                if self.on_bridge() && (self.warning() || self.blowing() > 0.) && self.under(self.p.x).is_some() {
                    i.sit = true;
                    return i;
                }
                if let Some(k) = self.follow {
                    if self.pals[k].scared || self.pals[k].heart < 0.25 {
                        if (self.pals[k].x - self.p.x).abs() > 60. {
                            i.dir = (self.pals[k].x - self.p.x).signum();
                        } else {
                            i.sit = true;
                        }
                        return i;
                    }
                    i.dir = if self.p.x - self.pals[k].x < 80. { 1. } else { 0. };
                    return i;
                }
                if !self.petals[0] {
                    let w = self.carry.iter().filter(|c| **c == 1).count();
                    if w == 0 || w == 1 && self.p.x < 1000. && Self::count(&self.mended) < 3 {
                        return go(WOOD, 20..=20);
                    }
                    let k = (0..4).find(|k| !self.mended[*k]).unwrap();
                    return go(GAPS[k] - 60., 30..=33);
                }
                if !self.petals[1] {
                    if !self.carry.contains(&2) {
                        return go(CHIMEBOX, 21..=21);
                    }
                    let k = (0..3).find(|k| !self.chime[*k]).unwrap();
                    return go(POSTS[k], 40..=42);
                }
                let k = (0..3).find(|k| !self.pals[*k].over).unwrap();
                return go(self.pals[k].x, 50..=52);
            }
            5 if !self.all() => {
                if self.msg == 1 {
                    i.sit = true;
                    return i;
                }
                if self.round < 4 {
                    return if self.msg == 0 { go(ELDER[self.round % 2], 20..=20) } else { go(ELDER[1 - self.round % 2], 21..=21) };
                }
                if let Some(k) = (0..5).filter(|k| self.birds[*k].st != 2).min_by(|a, b| (PERCH[*a] - self.p.x).abs().total_cmp(&(PERCH[*b] - self.p.x).abs())) {
                    let d = PERCH[k] - self.p.x;
                    let q = self.far(PERCH[k]);
                    if (150. ..225.).contains(&q) {
                        i.sit = stop;
                    } else {
                        i.dir = if q > 200. { d.signum() } else { -d.signum() };
                    }
                    return i;
                }
                if self.play.is_some() {
                    return i;
                }
                return if self.ask { let k = self.tune[self.hole] as usize; go(POTS[k], 31 + k as u32..=31 + k as u32) } else { go(WELL, 30..=30) };
            }
            6 if !self.all() => {
                if let Some(k) = (0..5).find(|k| !self.gone[*k]) {
                    if self.soft[k] >= 1. {
                        return go(MEMO[k], 20..=24);
                    }
                    if (MEMO[k] - self.p.x).abs() > 40. {
                        i.dir = (MEMO[k] - self.p.x).signum();
                    } else {
                        i.sit = stop;
                    }
                    return i;
                }
                return go(DOORS[4] - 50., 30..=30);
            }
            7 if !self.all() => {
                if let Some(k) = (0..6).find(|k| self.come[*k] == 0.) {
                    if (bed(k) - self.p.x).abs() > 60. {
                        i.dir = (bed(k) - self.p.x).signum();
                    } else {
                        i.sit = stop;
                    }
                }
                return i;
            }
            _ => {}
        }
        let x = FLOWER[self.n] - 90.;
        if (x - self.p.x).abs() > 14. {
            i = go(x, 999..=999);
            i.dir = (x - self.p.x).signum();
        } else {
            i.sit = stop;
        }
        i
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_place_can_be_finished() {
        for n in 2..=7 {
            let mut time = vec![];
            let mut sits = 0;
            for s in 1..25 {
                let mut w = Land::new(n, s * 91);
                while w.t < 1200. && !w.open {
                    let i = w.bot();
                    w.step(&i);
                    w.ev.clear();
                    assert!(w.mind <= 100. && w.body <= 100. && w.p.y < 860. && w.p.is_finite());
                }
                assert!(w.open, "level {n} seed {s}: {:?} at {} body {} mind {} carry {:?} states {:?}", w.petals, w.p.x, w.body, w.mind, w.carry, (0..w.petals.len()).map(|i| w.state(i)).collect::<Vec<_>>());
                time.push(w.t as i32);
                sits += w.sits;
            }
            println!("level {n}: {}..{} s, sat {} times", time.iter().min().unwrap(), time.iter().max().unwrap(), sits / 24);
        }
    }
    #[test]
    fn solving_for_the_test_version_opens_the_flower() {
        for n in 2..=7 {
            let mut w = Land::new(n, 5);
            for i in 0..w.petals.len() {
                w.solve(i);
            }
            w.place(FLOWER[n] - 90.);
            while w.t < 200. && !w.open {
                let i = w.bot();
                w.step(&i);
            }
            assert!(w.open, "{n}");
        }
    }
    #[test]
    fn a_thrown_stone_comes_back() {
        let mut w = Land::new(6, 3);
        w.place(MEMO[0]);
        w.step(&In { act: true, ..In::default() });
        for _ in 0..200 {
            w.step(&In::default());
        }
        assert_eq!(w.stones(), 5);
    }
    #[test]
    fn an_angry_word_becomes_kind_only_when_you_sit() {
        let mut w = Land::new(5, 3);
        w.msg = 1;
        for _ in 0..600 {
            w.step(&In::default());
        }
        assert_eq!(w.msg, 1);
        w.step(&In { sit: true, ..In::default() });
        for _ in 0..500 {
            w.step(&In::default());
        }
        assert_eq!(w.msg, 2);
    }
}
#[cfg(test)]
#[test]
fn games_differ() {
    let v: std::collections::HashSet<[u8; 6]> = (1..25).map(|s| Land::new(2, s * 91).want).collect();
    let u: std::collections::HashSet<[u8; 5]> = (1..25).map(|s| Land::new(3, s * 91).need).collect();
    println!("{} different towns, {} different markets", v.len(), u.len());
    assert!(v.len() > 10 && u.len() > 10);
}
#[cfg(test)]
mod walks {
    use super::*;
    #[test]
    fn a_computer_finishes_every_land() {
        let mut bad = 0;
        for n in 2..=7 {
            let (mut lo, mut hi, mut sits) = (1e9f32, 0f32, 0);
            for s in 1..=24u32 {
                let mut w = Land::new(n, s * 7919);
                while w.t < 1500. && !w.open {
                    let i = w.bot();
                    w.step(&i);
                    w.ev.clear();
                }
                if !w.open {
                    bad += 1;
                    println!("land {n} seed {s} stuck: {:?} at {} side {} body {} mind {} carry {:?} air {} swim {}", w.petals, w.p.x, w.z, w.body, w.mind, w.carry, w.air, w.swim);
                }
                lo = lo.min(w.t);
                hi = hi.max(w.t);
                sits += w.sits;
            }
            println!("land {n}: {lo:.0}..{hi:.0} s, sat {} times", sits / 24);
        }
        assert_eq!(bad, 0);
    }
}
