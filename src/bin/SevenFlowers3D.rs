#![windows_subsystem = "windows"]
//! THE VALLEY OF SEVEN FLOWERS in three dimensions.
use macroquad::prelude::*;
use valley::art::*;
use valley::earth_sim::*;
use valley::guide::{self, FIRST, FIRST_TOUCH};
use valley::hud::*;
use valley::kit::*;
use valley::lands::{boat, Land, E, ELDER, ENOUGH, GUIDE as _, HEAVY, HINTS, PETAL, TASKS as LTASKS};
use valley::synth;
use valley::valley::{hint, Valley, U};
use valley::words::*;

const VERSION: &str = "3D 1.1";
/// The test version: every map is open, with a small bar of helpers.
const ALL: bool = cfg!(feature = "all");
use valley::inner::{Hands, Inner, Part, Say};
use valley::words::{clean, typed, name_of, set_name, IDEAS, INSIDE};
type T2 = (&'static str, &'static str);
const INTRO: [T2; 5] = [
    ("There are seven flowers inside {}. There are seven inside you, too. They are still closed, like buds in the early morning. Let us play, and let them open.", "Bên trong {} có bảy bông hoa. Bên trong bạn cũng có bảy bông. Hoa còn khép, như nụ lúc sáng sớm. Mình cùng chơi để hoa nở nhé."),
    ("There is also a valley with seven flowers. Then everybody became busy. Nobody had time to look at a flower. One after another, they closed.", "Cũng có một thung lũng với bảy bông hoa. Rồi ai cũng bận rộn. Chẳng ai có thời gian ngắm hoa. Từng bông, từng bông khép lại."),
    ("{} is ten years old and is never tired. That is what {} says.", "{} mười tuổi và không bao giờ biết mệt. Đó là {} tự nói thế."),
    ("{}: Granny, I will open all seven. Today!", "{}: Bà ơi, cháu sẽ mở cả bảy bông. Ngay hôm nay!"),
    ("Granny: Good. When a flower opens in the valley, one opens inside you. We begin with sitting down.", "Bà: Tốt lắm. Khi một bông hoa nở trong thung lũng, một bông cũng nở trong cháu. Mình bắt đầu bằng việc ngồi xuống."),
];
const GRAN: [T2; 5] = [
    ("Your legs get tired, and your head gets tired. Two different things, child.", "Chân biết mệt, mà đầu cũng biết mệt. Hai chuyện khác nhau đấy cháu."),
    ("Tired legs want a mango. A tired head wants to sit still.", "Chân mệt thì thèm xoài. Đầu mệt thì thèm ngồi yên."),
    ("If you do not know where to dig, do not dig. Sit down and look.", "Không biết đào chỗ nào thì đừng đào. Ngồi xuống mà nhìn."),
    ("Those tangles? They only follow people who run.", "Mấy cục rối ấy à? Chúng chỉ đuổi theo người đang chạy thôi."),
    ("When I was small, this hill used to breathe. Nobody believes me.", "Hồi bà còn nhỏ, ngọn đồi này biết thở đấy. Chẳng ai tin bà."),
];
const TASKS: [T2; 4] = [("Clean the meadow", "Dọn sạch đồng cỏ"), ("Find the water", "Tìm mạch nước"), ("Plant five trees", "Trồng năm cái cây"), ("Learn the song of the stones", "Học bài hát của đá")];

fn input(k: &mut K, val: &mut Valley, stone: bool, hands_off: f32) -> (In, bool) {
    let mut i = In::default();
    let key = |a: &[KeyCode]| a.iter().any(|c| is_key_down(*c)) as i32 as f32;
    let hit = |a: &[KeyCode]| a.iter().any(|c| is_key_pressed(*c));
    let x = key(&[KeyCode::Right, KeyCode::D]) - key(&[KeyCode::Left, KeyCode::A]);
    let y = key(&[KeyCode::Up, KeyCode::W]) - key(&[KeyCode::Down, KeyCode::X]);
    let mut go = vec2(x, y).clamp_length_max(1.);
    i.jump = hit(&[KeyCode::Space]);
    i.act = hit(&[KeyCode::E, KeyCode::Enter]);
    i.sit = hit(&[KeyCode::S]);
    // turning the view: right mouse button, Q and R, or a finger on the right half
    let turn = key(&[KeyCode::R]) - key(&[KeyCode::Q]);
    if turn != 0. {
        val.turn(vec2(turn * 340. * k.dt, 0.));
    }
    let m = Vec2::from(mouse_position());
    if is_mouse_button_down(MouseButton::Right) {
        if let Some(o) = val.drag {
            val.turn((m - o) / k.s);
        }
        val.drag = Some(m);
    } else if !k.fingers {
        val.drag = None;
    }
    let btn = btns(k);
    k.pads = btn.iter().map(|b| (b.0, b.1 + 8.)).collect();
    if let Some(p) = k.tap {
        let b = (0..3).find(|b| p.distance(btn[*b].0) < btn[*b].1 + 8.);
        i.sit |= b == Some(0);
        i.act |= b == Some(1);
        i.jump |= b == Some(2);
    }
    if k.fingers {
        // one thumb walks, the other side of the picture turns the view
        if let Some((from, now)) = k.stick {
            let d = (now - from) / 62.;
            if d.length() > 0.18 {
                go = vec2(d.x, -d.y).clamp_length_max(1.);
            }
        }
        if let Some(d) = k.swipe {
            val.turn(d * 1.5);
        }
    } else {
        let over = (0..3).find(|b| k.m.distance(btn[*b].0) < btn[*b].1 + 4.);
        if let Some(b) = over {
            if k.click {
                match b { 0 => i.sit = true, 1 => i.act = true, _ => i.jump = true }
            }
        } else if k.m.y > k.box_.1 + if k.tall { 150. } else { 90. } && k.m.y < k.box_.3 - hands_off && !(hands_off > 0. && k.m.x < 220.) {
            let me = val.s.seen(val.kid + vec3(0., 0.8, 0.), k).unwrap_or(vec2(640., 400.));
            if k.click && me.distance(k.m) < 74. {
                i.act = true;
            } else if k.held && !stone {
                let feet = val.s.seen(val.kid, k).unwrap_or(vec2(640., 500.));
                let d = k.m - feet;
                // things further up in the picture are far away
                let d = vec2(d.x, -d.y * 2.1);
                if d.length() > 46. && me.distance(k.m) > 60. {
                    go = d.normalize() * (d.length() / 170.).clamp(0.45, 1.);
                }
            }
        }
    }
    let w = val.way(go.x, go.y);
    i.dir = w.x;
    i.dz = w.y;
    (i, go != Vec2::ZERO)
}
/// The music follows the player: a tired mind makes it thin and far away, sitting leaves only the flute,
/// and every good deed brings one more instrument.
fn tune(k: &mut K, val: &Valley, mind: f32, sit: f32, done: f32, near_music: bool, spot: Option<Vec3>) {
    let clear = ((mind - 10.) / 35.).clamp(0., 1.);
    let far = 0.16 + 0.84 * clear * clear;
    // with a raga the same flute goes on while somebody sits, only clearer
    let real = k.plays.is_some();
    let raga = k.pick[0] != 9;
    let up = if raga { 1. - 0.45 * sit } else { 1. - sit };
    if raga {
        k.vol("m0", 0.62 * (0.5 + 0.5 * far));
        k.vol("m1", (0.80 + 0.25 * sit) * far.max(0.75 * sit) * if real { 0.9 } else { 1. });
    } else {
    k.vol("m0", 0.55 * (0.4 + 0.6 * far) * (1. - 0.75 * sit));
    k.vol("m1", 0.95 * up * far);
    }
    k.vol("m2", if done > 0. { 0.8 * up * far } else { 0. });
    k.vol("m3", if done >= 0.49 { 0.85 * up * far } else { 0. });
    k.vol("m4", if done >= 0.66 { 0.7 * up * far } else { 0. });
    k.vol("flute", if raga { 0. } else { sit } * if near_music { 1.0 } else { 0.85 });
    k.vol("place", 1.5 * (1. - 0.55 * sit));
    let (mut l, mut r) = (0., 0.);
    if let Some(p) = spot {
        let d = p - val.s.cam.eye;
        let v = (1. - (p - val.kid).length() / 13.).clamp(0., 1.).powi(2) * 0.9 * (1. - 0.4 * sit);
        let side = val.s.right_up().0.dot(d.normalize_or_zero()).clamp(-1., 1.);
        l = v * (0.5 - 0.5 * side).sqrt();
        r = v * (0.5 + 0.5 * side).sqrt();
    }
    k.vol("spot_l", l);
    k.vol("spot_r", r);
}
struct Level {
    w: World,
    acc: f32,
    g: [f32; 4],
    see: f32,
    msg: (String, f32),
    big: (String, f32),
    fall: Vec<(f32, f32, usize)>,
    taught: f32,
    gran: usize,
    first_sit: bool,
    boom: f32,
    step: f32,
    paused: bool,
    end: f32,
    shut: f32,
    old: (Vec2, f32, Vec<Vec2>, f32),
    near: f32,
    lean: f32,
    sat: f32,
    aura: f32,
    gauge: (f32, f32),
    auto: bool,
    pops: Vec<(Vec2, u32)>,
}
impl Level {
    fn new() -> Level {
        let w = World::new((macroquad::miniquad::date::now() * 13.) as u32);
        let old = (w.p, w.walk, w.tangles.iter().map(|t| t.p).collect(), w.z);
        Level { auto: false, old, near: 0., lean: 0., sat: 0., aura: 0., gauge: (0., 0.), w, acc: 0., g: [0.; 4], see: 0., msg: (String::new(), 0.), big: (String::new(), 0.), fall: vec![], taught: 0., gran: 0, first_sit: false, boom: 0., step: 0., paused: false, end: 0., shut: 0., pops: vec![] }
    }
    fn say(&mut self, s: &str, t: f32) {
        self.msg = (s.into(), t);
    }
    fn update(&mut self, k: &mut K, girl: bool, val: &mut Valley) {
        let me = name_of(girl);
        let you = matches!(self.w.song, Song::You(_));
        let mut stone = None;
        if you && k.click {
            for s in 0..4 {
                let p = val.s.seen(valley::valley::at(1, STONES[s], -52.) + vec3(0., 0.9, 0.), k);
                if p.map(|p| p.distance(k.m) < 62.).unwrap_or(false) {
                    stone = Some(s);
                }
            }
        }
        let (mut i, _) = if k.test.is_some() { (In::default(), false) } else { input(k, val, stone.is_some(), if ALL { 1. } else { 0. }) };
        i.stone = stone;
        if self.auto && (i.moves() || i.act || i.jump || i.sit) {
            self.auto = false;
        }
        self.acc += k.dt;
        while self.acc >= DT {
            self.acc -= DT;
            if self.auto {
                i = self.w.bot(true);
            } else if k.test.is_some() {
                i = if std::env::var("HOLD").is_ok() { In::default() } else { self.w.bot(true) };
            }
            self.old = (self.w.p, self.w.walk, self.w.tangles.iter().map(|t| t.p).collect(), self.w.z);
            self.w.step(&i);
            i = In { dir: i.dir, dz: i.dz, ..In::default() };
            for e in std::mem::take(&mut self.w.ev) {
                let p = self.w.p;
                match e {
                    Ev::Pick(q) => {
                        k.play_v("pop", 0.35);
                        self.pops.push((q, 0xfff3d0));
                    }
                    Ev::Full => self.say(k.tr("The basket is full. Bring it to the cart.", "Giỏ đầy rồi. Mang ra xe đẩy đi."), 2.),
                    Ev::Bin(n) => {
                        k.play_v("dig", 0.5);
                        for q in 0..n {
                            self.fall.push((q as f32 * -0.12, 0., q));
                        }
                    }
                    Ev::Eaten => {
                        k.play_v("munch", 0.7);
                        self.say(k.tr("Mango! My legs are happy.", "Xoài! Chân mình vui rồi."), 2.);
                    }
                    Ev::HornOff => {
                        k.play_v("click", 0.6);
                        self.say(k.tr("Click. Oh… so that is what birds sound like.", "Tách. Ồ… thì ra tiếng chim là như thế."), 3.);
                    }
                    Ev::Dug(_, ok) => {
                        k.play_v("dig", 0.9);
                        self.pops.push((p + vec2(20. * self.w.fx, -4.), 0xb98a62));
                        if ok {
                            k.play_v("water", 0.8);
                            k.shake = 0.3;
                        } else {
                            let n = self.w.holes.iter().filter(|h| **h).count();
                            self.say([k.tr("Only stones. Digging everywhere is hard work…", "Toàn đá. Đào lung tung mệt thật…"), k.tr("A worm. He looks at me as if I should sit down.", "Một con giun. Nó nhìn mình như bảo: ngồi xuống đi."), k.tr("Stones again. Granny said: do not dig, look.", "Lại đá. Bà bảo rồi: đừng đào, hãy nhìn.")][(n - 1) % 3], 3.4);
                        }
                    }
                    Ev::Drink => {
                        k.play_v("water", 0.7);
                        self.say(k.tr("A sip for me, a bucket for the trees.", "Một ngụm cho mình, một xô cho cây."), 2.);
                    }
                    Ev::Planted(_) => k.play_v("dig", 0.6),
                    Ev::Watered(q) => {
                        k.play_v("water", 0.7);
                        self.pops.push((vec2(SOIL[q], ground(SOIL[q]) - 30.), 0x9fd4f0));
                        if self.w.trees() == 3 {
                            self.say(k.tr("Did the hill just… move?", "Ơ… ngọn đồi vừa nhúc nhích à?"), 3.);
                            self.boom = 1.;
                            k.shake = 0.35;
                            k.play_v("boom", 0.9);
                        }
                    }
                    Ev::NoWater => self.say(if self.w.spring > 0. { k.tr("The bucket is empty. Back to the spring.", "Xô cạn rồi. Quay lại mạch nước thôi.") } else { k.tr("It needs water. There must be some in the dry field.", "Hạt cần nước. Chắc chắn đâu đó trên cánh đồng khô có nước.") }, 2.6),
                    Ev::Petal(n) => {
                        k.play_v("petal", 0.7);
                        self.big = (k.tr(["The meadow can breathe again", "The water is back", "Five new trees", "The stones remember their song"][n], ["Đồng cỏ lại thở được rồi", "Nước đã trở về", "Năm cái cây mới", "Đá đã nhớ lại bài hát"][n]).into(), 3.6);
                    }
                    Ev::Note(n) => k.play_v(["n0", "n1", "n2", "n3", "drum"][n], 0.7),
                    Ev::Wrong => {
                        k.play_v("hm", 0.5);
                        let s = if self.w.mind < 45. { k.tr("My head is full of wool. I cannot hear it.", "Đầu mình đầy bông gòn. Chẳng nghe ra nữa.") } else { k.tr("Not that one. Beat the drum again.", "Không phải viên này. Gõ trống lại nào.") };
                        self.say(s, 3.);
                    }
                    Ev::RoundDone => {
                        k.play_v("light", 0.6);
                        self.say(k.tr("Yes! The stones know a longer one, too.", "Đúng rồi! Đá còn biết bài dài hơn nữa."), 2.4);
                    }
                    Ev::Tangled => {
                        k.play_v("hm", 0.35);
                        if self.w.attached() == 1 {
                            self.say(k.tr("A tangle! \"Hurry, hurry, you forgot something!\"", "Một cục rối! \"Nhanh lên, nhanh lên, quên gì rồi kìa!\""), 2.6);
                        }
                    }
                    Ev::Free(q) => {
                        k.play_v("light", 0.35);
                        self.pops.push((q, 0xffe9a8));
                    }
                    Ev::Quick => {
                        k.play_v("n2", 0.4);
                        if !self.first_sit {
                            self.first_sit = true;
                            self.say(k.tr("Eight seconds. Enough for people in a hurry. Stay longer, if you like…", "Tám giây. Đủ cho người đang vội. Muốn thì cứ ngồi thêm…"), 4.);
                        }
                    }
                    Ev::Deep => {
                        k.play_v("bowl", 0.6);
                        if !self.w.open {
                            self.big = (k.tr("Rooted: for a while, nothing pulls at you", "Bén rễ: một lúc lâu không gì kéo được bạn").into(), 3.);
                        }
                    }
                    Ev::Nap => self.say(k.tr("My legs say: no.", "Chân mình bảo: thôi nhé."), 3.),
                    Ev::TooMuch => self.say(k.tr("Too much! I have to sit down.", "Nhiều quá! Mình phải ngồi xuống thôi."), 2.6),
                    Ev::TooTired => self.say(k.tr("My arms are too tired. A mango, or a rest.", "Tay mỏi quá. Cần một quả xoài, hoặc nghỉ một lát."), 2.6),
                    Ev::Jump => k.play_v("move", 0.25),
                    Ev::Granny => {
                        let q = GRAN[self.gran % 5];
                        self.gran += 1;
                        self.taught = 0.;
                        self.msg = (format!("@{}", k.tr(q.0, q.1)), 5.);
                    }
                    Ev::Bloom => {
                        k.play("win");
                        self.end = 0.01;
                    }
                }
            }
        }
        let w = &self.w;
        let _ = me;
        
        // eyes, ears and camera follow softly
        let dt = k.dt;
        let sit = w.sit.is_some();
        let sat = w.sit.unwrap_or(0.);
        let last = w.petals.iter().all(|p| *p) && w.far(FLOWER) < 190.;
        let deep = if last { 0. } else { smooth(10., 12., sat) };
        self.see += (deep - self.see) * (dt * 3.).min(1.);
        // the view comes near while the light rises, then opens
        let close = if sit { smooth(0.1, 2.6, sat) * (1. - deep) } else { 0. };
        let e = 1. - (-dt * if sit { 5. } else { 4.2 }).exp();
        self.lean += (close - self.lean) * e;
        self.near += (self.lean - self.near) * e;
        self.sat = if sit { self.sat.max(0.) + dt } else { self.sat };
        self.aura = (self.aura + if sit { dt * 2. } else { -dt * 2.4 }).clamp(0., 1.);
        if self.aura <= 0. {
            self.sat = 0.;
        }
        let tgt = [w.petals[0] as i32 as f32, w.spring, w.grow.iter().sum::<f32>() / 5., w.petals[3] as i32 as f32];
        for q in 0..4 {
            self.g[q] += (tgt[q] - self.g[q]) * (dt * 0.9).min(1.);
        }
        if self.sat > 6. && self.sat - dt <= 6. && sit {
            k.play_v("light", 0.5);
        }
        self.shut = (self.shut + if sit { dt } else { -dt * 3. }).clamp(0., 1.);
        self.msg.1 -= dt;
        self.big.1 -= dt;
        self.taught += dt;
        let e = 1. - (-dt * 6.).exp();
        self.gauge.0 += (w.body / 100. - self.gauge.0) * e;
        self.gauge.1 += (w.mind / 100. - self.gauge.1) * e;
        // steps
        if matches!(w.sit, None) && !w.air && w.speed() > 25. {
            let n = (w.walk * 1.35 / 3.1416).floor();
            if n != self.step {
                self.step = n;
                k.play_v(["g0", "g1", "g2"][n.rem_euclid(3.) as usize], 0.5);
            }
        }
        // the hill breathes when somebody is quiet on it
        self.boom -= dt;
        if self.see > 0.6 && w.p.x > 3150. && w.p.x < 4420. && self.boom <= 0. {
            self.boom = 1.7;
            k.play_v("boom", 0.8);
        }
        let s = self.shut;
        let noise = w.noise() * if sit { 0.4 } else { 1. };
        let done = w.petals.iter().filter(|p| **p).count() as f32 / 4.;
        let at = if w.spring > 0. { Some(valley::valley::at(1, CRACKS[WATER], 0.)) } else { None };
        tune(k, val, w.mind, s, done, w.music_place(), at);
        k.vol("buzz", 0.6 * (w.attached() as f32 * 0.09 + noise * 0.3) * (1. - 0.7 * s));
        // seeds fall into the cart
        for f in &mut self.fall {
            f.0 += dt;
        }
        self.fall.retain(|f| f.0 < 0.7);
        let dull = ((55. - w.mind) / 55.).clamp(0., 1.) * 0.8;
        let _ = dull;
        if self.end > 0. {
            self.end += dt;
        }
    }
    fn unseen(&mut self, k: &K, girl: bool, val: &mut Valley) {
        val.earth(k, &self.w, self.g, self.see, self.sat, self.aura, girl, false, self.end, k.dt);
        self.pops.clear();
    }
    fn draw(&mut self, k: &mut K, girl: bool, val: &mut Valley) {
        let f = (self.acc / DT).clamp(0., 1.);
        let keep = (self.w.p, self.w.walk, self.w.z);
        self.w.p = self.old.0.lerp(self.w.p, f);
        self.w.walk = self.old.1 + (self.w.walk - self.old.1) * f;
        self.w.z = self.old.3 + (self.w.z - self.old.3) * f;
        let talk = self.msg.0.starts_with('@') && self.msg.1 > 0.;
        val.earth(k, &self.w, self.g, self.see, self.sat, self.aura, girl, talk, self.end, k.dt);
        for (p, c) in self.pops.drain(..) {
            val.pop(p, self.w.z, c);
        }
        self.w.p = keep.0;
        self.w.walk = keep.1;
        self.w.z = keep.2;
        val.show(k);
        let w = &self.w;
        if let (Some(h), None, None, true) = (w.near(), w.sit, w.doing, self.near < 0.12) {
            let (x, s) = hint(h, k);
            val.text(k, val.tag(x), &scramble(&format!("{} · {s}", if k.fingers { k.tr("Do", "Làm") } else { "E" }), w.mind, w.t), 22., 1.);
        }
        if let Song::You(n) = w.song {
            if let Some(q) = val.s.seen(valley::valley::at(1, 4905., -52.) + vec3(0., 2.35, 0.), k) {
                for j in 0..w.seq.len() {
                    let x = q.x + (j as f32 - (w.seq.len() as f32 - 1.) / 2.) * 26.;
                    ell(x, q.y, 9., 9., 0., rgb(0xfff9ea));
                    ell(x, q.y, 6., 6., 0., if j < n { rgb(0xf0a030) } else { rgb(0xcfc6bb) });
                }
            }
        }
        scribbles(k, w.mind, w.t);
    }
    fn hud(&mut self, k: &mut K, girl: bool, room: f32) {
        let w = &self.w;
        let done = w.petals.iter().filter(|p| **p).count();
        let num = [format!("{}/8", w.cleaned()), String::new(), format!("{}/5", w.trees()), format!("{}/3", w.round)];
        let tasks = (0..4).map(|i| (format!("{} {}", k.tr(TASKS[i].0, TASKS[i].1), if w.petals[i] { "" } else { &num[i] }).trim().to_string(), w.petals[i])).collect();
        let hint = if w.over && self.end == 0. { keys(k, k.tr("The head is empty. Press {sit} and sit quietly for a while.", "Đầu óc cạn rồi. Bấm {sit} và ngồi yên một lát.")) } else { String::new() };
        let _ = done;
        Hud { body: w.body, mind: w.mind, gauge: self.gauge, sitting: w.sit.is_some(), tasks, col: 0xe2574c, msg: &self.msg, child: name_of(girl), girl, guide: k.tr("Granny", "Bà"), hint: if room > 0. { String::new() } else { hint }, big: &self.big, gauges: true, room }.draw(k);
    }
    fn solve(&mut self, i: usize) {
        let w = &mut self.w;
        w.petals[i] = true;
        match i {
            0 => { w.rub.iter_mut().for_each(|r| r.st = 2); w.horn = false; }
            1 => { w.spring = w.spring.max(0.01); w.holes[WATER] = true; }
            2 => w.soil = [2; 5],
            _ => { w.round = 3; w.song = Song::Idle; }
        }
    }
    fn place(&mut self, x: f32) {
        self.w.p = vec2(x, ground(x));
        self.w.z = side(1, x);
        self.w.sit = None;
        self.w.air = false;
        self.w.doing = None;
        self.old.0 = self.w.p;
        self.old.3 = self.w.z;
    }
}
fn tt(k: &K, s: T2) -> &'static str {
    if k.vi { s.1 } else { s.0 }
}
struct Show {
    w: Land,
    acc: f32,
    g: f32,
    see: f32,
    msg: (String, f32),
    big: (String, f32),
    taught: f32,
    first_sit: bool,
    step: f32,
    end: f32,
    near: f32,
    lean: f32,
    sat: f32,
    aura: f32,
    shut: f32,
    gauge: (f32, f32),
    gather: f32,
    old: (Vec2, f32, Vec<Vec2>, f32),
    auto: bool,
    light: f32,
    pops: Vec<(Vec2, u32)>,
}
impl Show {
    fn new(n: usize) -> Show {
        let w = Land::new(n, (macroquad::miniquad::date::now() * 13.) as u32);
        let old = (w.p, w.walk, w.tangles.iter().map(|t| t.p).collect(), w.z);
        Show { old, w, acc: 0., g: 0., see: 0., msg: (String::new(), 0.), big: (String::new(), 0.), taught: 0., first_sit: false, step: 0., end: 0., near: 0., lean: 0., sat: 0., aura: 0., shut: 0., gauge: (0., 0.), gather: 0., auto: false, light: 1., pops: vec![] }
    }
    fn place(&mut self, x: f32) {
        self.w.place(x);
        self.w.z = side(self.w.n, x);
        self.old.0 = self.w.p;
        self.old.3 = self.w.z;
    }
    pub fn update(&mut self, k: &mut K, girl: bool, hands_off: f32, val: &mut Valley) {
        let me = name_of(girl);
        let test = k.test.is_some();
        let mut i = if test { In::default() } else { input(k, val, self.w.fold.is_some(), hands_off).0 };
        if self.auto && (i.moves() || i.act || i.jump || i.sit) {
            self.auto = false;
        }
        self.acc += k.dt;
        while self.acc >= DT {
            self.acc -= DT;
            if test && std::env::var("HOLD").is_err() || self.auto {
                i = self.w.bot();
            }
            self.old = (self.w.p, self.w.walk, self.w.tangles.iter().map(|t| t.p).collect(), self.w.z);
            self.w.step(&i);
            if (self.w.p.x - self.old.0.x).abs() > 60. {
                self.old.0 = self.w.p;
            }
            i = In { dir: i.dir, dz: i.dz, ..In::default() };
            for e in std::mem::take(&mut self.w.ev) {
                let n = self.w.n;
                match e {
                    E::Say(s, t) => self.msg = (tt(k, s).replace("{}", me), t),
                    E::Talk(s) => {
                        let g = HINTS[n].contains(&s);
                        self.msg = (format!("{}{}", if g { '@' } else { '~' }, tt(k, s)), 5.);
                        if g {
                            self.taught = 30.;
                        }
                    }
                    E::Snd(s, v) => k.play_v(s, v),
                    E::Burst(p, c) => self.pops.push((p, c)),
                    E::Petal(q) => {
                        k.play_v("petal", 0.7);
                        self.big = (tt(k, PETAL[n][q]).into(), 3.6);
                    }
                    E::Tangled => {
                        k.play_v("hm", 0.35);
                        if self.w.attached() == 1 {
                            let s = [
                                ("A tangle! \"Think faster! Think about thinking!\"", "Một cục rối! \"Nghĩ nhanh lên! Nghĩ về chuyện nghĩ đi!\""),
                                ("A tangle! \"You need more! More!\"", "Một cục rối! \"Thiếu rồi! Thêm nữa đi!\""),
                                ("A tangle! \"And if you fall? And if everybody sees?\"", "Một cục rối! \"Ngã thì sao? Ai cũng thấy thì sao?\""),
                                ("A tangle! \"What did they say about you?\"", "Một cục rối! \"Họ nói gì về bạn thế?\""),
                            ][(n - 2).min(3)];
                            self.msg = (tt(k, s).into(), 2.6);
                        }
                    }
                    E::Free(q) => {
                        k.play_v("light", 0.35);
                        self.pops.push((q, 0xffe9a8));
                    }
                    E::Quick => {
                        k.play_v("n2", 0.4);
                        if !self.first_sit && self.msg.1 <= 0. && n != 7 {
                            self.first_sit = true;
                            self.msg = (k.tr("Eight seconds. Stay longer, and look…", "Tám giây. Ngồi thêm chút nữa, rồi nhìn xem…").into(), 3.);
                        }
                    }
                    E::Deep => {
                        k.play_v("bowl", 0.6);
                        if !self.w.open && n != 7 {
                            self.big = (k.tr("Rooted: for a while, nothing pulls at you", "Bén rễ: một lúc lâu không gì kéo được bạn").into(), 3.);
                        }
                    }
                    E::Nap => self.msg = (k.tr("My legs say: no.", "Chân mình bảo: thôi nhé.").into(), 3.),
                    E::TooMuch => self.msg = (k.tr("Too much! I have to sit down.", "Nhiều quá! Mình phải ngồi xuống thôi.").into(), 2.6),
                    E::TooTired => self.msg = (k.tr("My arms are too tired. Something to eat, or a rest.", "Tay mỏi quá. Ăn chút gì, hoặc nghỉ một lát.").into(), 2.6),
                    E::Jump => k.play_v("move", 0.25),
                    E::Shake(a) => k.shake = a,
                    E::Bloom => {
                        k.play("win");
                        self.end = 0.01;
                    }
                }
            }
        }
        let w = &self.w;
        let n = w.n;
        
        let dt = k.dt;
        let sit = w.sit.is_some();
        let sat = w.sit.unwrap_or(0.);
        let last = w.at_flower();
        let deep = if last { if n == 7 { smooth(8., 14., sat) } else { 0. } } else { smooth(9.5, 11.5, sat) };
        self.see += (if last { 0. } else { deep } - self.see) * (dt * 3.).min(1.);
        let close = if sit { smooth(0.1, 2.6, sat) * (1. - deep) } else { 0. };
        let e = 1. - (-dt * if sit { 5. } else { 4.2 }).exp();
        self.lean += (close - self.lean) * e;
        self.near += (self.lean - self.near) * e;
        self.sat = if sit { self.sat.max(0.) + dt } else { self.sat };
        self.aura = (self.aura + if sit { dt * 2. } else { -dt * 2.4 }).clamp(0., 1.);
        if self.aura <= 0. {
            self.sat = 0.;
        }
        self.g += (w.healed() - self.g) * (dt * 0.9).min(1.);
        self.gather += ((n == 7 && w.all()) as i32 as f32 - self.gather) * (1. - (-dt * 0.9).exp());
        let l = if n == 6 { 0.15 + 0.85 * (1. - w.stones() as f32 / 5.) } else { 1. };
        self.light += (l - self.light) * (dt * 1.2).min(1.);
        if self.sat > 6. && self.sat - dt <= 6. && sit {
            k.play_v("light", 0.5);
        }
        self.shut = (self.shut + if sit { dt } else { -dt * 3. }).clamp(0., 1.);
        self.msg.1 -= dt;
        self.big.1 -= dt;
        self.taught += dt;
        let e = 1. - (-dt * 6.).exp();
        self.gauge.0 += (w.body / 100. - self.gauge.0) * e;
        self.gauge.1 += (w.mind / 100. - self.gauge.1) * e;
        if !sit && !w.air && w.speed() > 25. {
            let q = (w.walk * 1.35 / 3.1416).floor();
            if q != self.step {
                self.step = q;
                let j = q.rem_euclid(3.) as usize;
                let wood = n == 3 && w.p.x > valley::lands::SHORE.0 && w.p.x < valley::lands::SHORE.1 || w.on_bridge();
                k.play_v(if w.swim { ["p0", "p1", "p2"][j] } else if wood { ["w0", "w1", "w2"][j] } else if n == 6 { ["c0", "c1", "c2"][j] } else { ["g0", "g1", "g2"][j] }, 0.5);
            }
        }
        let s = self.shut;
        let done = if n == 7 { w.come.iter().filter(|c| **c > 0.).count() as f32 / 6. } else { w.petals.iter().filter(|p| **p).count() as f32 / w.petals.len() as f32 };
        let near = |l: &[f32]| l.iter().map(|x| valley::valley::at(n, *x, -60.)).min_by(|a, b| (a.x - val.kid.x).abs().total_cmp(&(b.x - val.kid.x).abs()));
        let at = match n { 2 => near(&[valley::lands::OVEN]), 3 => Some(vec3(val.kid.x + 2., 0., 3.)), 4 => near(&(0..3).filter(|i| w.chime[*i]).map(|i| valley::lands::POSTS[i]).collect::<Vec<_>>()), _ => near(valley::lands::MUSIC[n]) };
        tune(k, val, w.mind, s, done, w.music_place(), at);
        k.vol("buzz", 0.6 * (w.attached() as f32 * 0.09 + if n == 6 || n == 4 { 0. } else { w.noise() * 0.12 }) * (1. - 0.7 * s));
                if self.end > 0. {
            self.end += dt;
        }
    }
    fn unseen(&mut self, k: &K, girl: bool, val: &mut Valley) {
        val.land(k, &self.w, self.g, self.see, self.sat, self.aura, girl, false, self.end, self.gather, k.dt);
        self.pops.clear();
    }
    fn draw(&mut self, k: &mut K, girl: bool, val: &mut Valley) {
        let f = (self.acc / DT).clamp(0., 1.);
        let keep = (self.w.p, self.w.walk, self.w.z);
        self.w.p = self.old.0.lerp(self.w.p, f);
        self.w.walk = self.old.1 + (self.w.walk - self.old.1) * f;
        self.w.z = self.old.3 + (self.w.z - self.old.3) * f;
        let talk = self.msg.0.starts_with('@') && self.msg.1 > 0.;
        val.land(k, &self.w, self.g, self.see, self.sat, self.aura, girl, talk, self.end, self.gather, k.dt);
        for (p, c) in self.pops.drain(..) {
            val.pop(p, self.w.z, c);
        }
        self.w.p = keep.0;
        self.w.walk = keep.1;
        self.w.z = keep.2;
        val.show(k);
        let w = &self.w;
        let n = w.n;
        if n == 3 {
            for (j, h) in HEAVY.iter().enumerate() {
                if !w.stock[j].is_empty() && (boat(*h) - w.p.x).abs() < 700. {
                    val.text(k, vec3(boat(*h) * U - 0.7, val.kid.y.max(0.) + 2.25, -0.3), k.tr("More!", "Nữa!"), 20., 0.6 + 0.4 * (k.t * 2. + j as f32).sin().abs());
                }
            }
        }
        if let Some(f) = w.fold {
            // the light swings; press when it is in the green middle
            let c = vec2(640., if k.tall { k.box_.3 - 430. } else { 560. });
            sheet(c.x - 190., c.y - 40., 380., 80., 26., 0.95);
            let wide = if w.mind < 40. { 0.2 } else { 0.38 };
            rrect(c.x - 150., c.y - 11., 300., 22., 11., rgb(0xe9dfd2));
            let g = 150. * wide;
            rrect(c.x - g, c.y - 11., g * 2., 22., 11., rgb(0x9fd8a4));
            let x = c.x + 150. * f.ph.sin();
            ell(x, c.y, 17., 17., 0., rgb(0xfffdf6));
            ell(x, c.y, 13., 13., 0., rgb(0xe2574c));
            for j in 0..3 {
                ell(c.x - 26. + j as f32 * 26., c.y + 25., 6., 6., 0., if j < f.hits as usize { rgb(0xf5b93a) } else { rgb(0xd9cfc2) });
            }
        }
        if let (Some(o), None, None, true, 0.) = (w.near(), w.sit, w.doing, self.near < 0.12, self.end) {
            val.text(k, val.tag(o.x), &scramble(&format!("{} · {}", if k.fingers { k.tr("Do", "Làm") } else { "E" }, tt(k, o.say)), w.mind, w.t), 22., 1.);
        }
        if n == 5 {
            for j in 0..2 {
                if w.round < 4 && (ELDER[j] - w.p.x).abs() < 900. {
                    val.text(k, valley::valley::at(5, ELDER[j] + if j == 0 { 60. } else { -60. }, -80.) + vec3(0., 2.4 + 0.1 * (k.t * 3. + j as f32).sin(), 0.), "!!!", 24., 0.8);
                }
            }
        }
        scribbles(k, w.mind, w.t);
    }
    pub fn hud(&mut self, k: &mut K, girl: bool, room: f32) {
        let w = &self.w;
        let n = w.n;
        let mut tasks: Vec<(String, bool)> = vec![];
        if n == 7 {
            tasks.push((k.tr("Nothing to carry", "Không phải mang gì").into(), true));
            tasks.push((k.tr("Nothing to win", "Không phải thắng ai").into(), true));
        }
        for (i, s) in LTASKS[n].iter().enumerate() {
            let (a, b) = w.state(i);
            let d = w.petals[i];
            tasks.push((if d || b == 1 { tt(k, *s).into() } else { format!("{} {a}/{b}", tt(k, *s)) }, d));
        }
        let f = &FLOWERS[n - 1];
        let hint = if w.over {
            keys(k, k.tr("The head is empty. Press {sit} and sit quietly for a while.", "Đầu óc cạn rồi. Bấm {sit} và ngồi yên một lát."))
        } else if w.fold.is_some() {
            keys(k, k.tr("Press {do} when the red light is in the green middle. Three times.", "Bấm {do} khi đốm đỏ ở giữa vùng xanh. Ba lần."))
        } else if w.warning() && w.on_bridge() && !w.sit.is_some() {
            keys(k, k.tr("The wind is coming. Press {sit} and sit.", "Gió sắp đến. Bấm {sit} và ngồi xuống."))
        } else if n == 7 && w.at_flower() && w.sit.is_some() {
            let s = w.sit.unwrap();
            if s > ENOUGH && s < 40. { k.tr("Stay as long as you like. Get up when you like.", "Ngồi bao lâu cũng được. Muốn dậy lúc nào thì dậy.").into() } else { String::new() }
        } else {
            String::new()
        };
        let quiet = n == 7 && w.at_flower() && w.sit.map(|s| s > 7.).unwrap_or(false);
        if quiet {
            if !hint.is_empty() {
                label(k, &hint, W / 2., k.box_.3 - 52., 23., 0.95);
            }
            return;
        }
        Hud {
            body: w.body, mind: w.mind, gauge: self.gauge, sitting: w.sit.is_some(), tasks, col: f.col, msg: &self.msg, child: name_of(girl), girl,
            guide: tt(k, GUIDES[n]), hint: if self.end > 0. || self.see > 0.3 && !w.over || room > 0. { String::new() } else { hint }, big: &self.big, gauges: n != 7, room,
        }
        .draw(k);
    }
}
/// {do}, {sit}, {jump}: the key on a computer, the name of the round button on a phone
fn keys(k: &K, s: &str) -> String {
    let b = if k.fingers { [k.tr("“Do”", "“Làm”"), k.tr("“Sit”", "“Ngồi”"), k.tr("“Jump”", "“Nhảy”")] } else { ["E", "S", k.tr("Space", "phím cách")] };
    s.replace("{do}", b[0]).replace("{sit}", b[1]).replace("{jump}", b[2])
}
/// The guide for new players: first how to walk, look, talk and sit, then always the next step.
struct Guide {
    on: bool,
    /// 0..3 the first steps, 4 = they are known
    step: usize,
    yaw: f32,
    at: Vec2,
    way: f32,
    talked: bool,
    saw: bool,
    say: String,
    age: f32,
    goal: Option<guide::Goal>,
}
impl Guide {
    fn new(k: &K) -> Guide {
        Guide { on: k.get("hints").map(|s| s != "0").unwrap_or(true), step: if k.num("knows") > 0 { 4 } else { 0 }, yaw: 0., at: Vec2::ZERO, way: 0., talked: false, saw: false, say: String::new(), age: 0., goal: None }
    }
    fn turn(&mut self, k: &mut K) {
        self.on = !self.on;
        k.set("hints", self.on as i32);
        if self.on {
            // switched on again: begin with the first steps
            self.step = 0;
            self.way = 0.;
            self.yaw = 0.;
            self.talked = false;
            k.set("knows", 0);
        }
    }
    fn place(&mut self) {
        self.saw = false;
        self.say.clear();
        self.age = 0.;
        self.at = Vec2::ZERO;
        self.talked = false;
    }
    /// looks at the world; returns the words and the place to go to
    fn think(&mut self, k: &mut K, lv: &Level, show: &Show, one: bool, yaw: f32) {
        let (p, z, sit, see) = if one { (lv.w.p, lv.w.z, lv.w.sit, lv.see) } else { (show.w.p, show.w.z, show.w.sit, show.see) };
        let here = vec2(p.x, z);
        if self.at != Vec2::ZERO { self.way += (here - self.at).length().min(20.); }
        self.at = here;
        self.saw |= one && see > 0.6 && (p.x - CRACKS[2]).abs() < 520.;
        let msg = if one { &lv.msg } else { &show.msg };
        self.talked |= msg.0.starts_with('@') && msg.1 > 0.;
        if self.step == 1 && self.yaw == 0. { self.yaw = yaw + 1000.; }
        let done = match self.step {
            0 => self.way > 150.,
            1 => (yaw + 1000. - self.yaw).abs() > 0.45 || self.age > 14.,
            2 => self.talked,
            3 => sit.map(|s| s > 4.2).unwrap_or(false),
            _ => false,
        };
        if done {
            self.step += 1;
            k.play_v("n2", 0.35);
            if self.step == 4 { k.set("knows", 1); }
        }
        let guide_x = if one { valley::earth_sim::GRANNY } else { valley::lands::GUIDE[show.w.n] };
        let mut goal = if one { guide::earth(&lv.w, self.saw) } else { guide::land(&show.w) };
        if self.step < 4 {
            let s = if k.fingers && self.step < 2 { FIRST_TOUCH[self.step] } else if self.step == 2 && !one { ("Follow the little lights to the person who waits there and press {do}.", "Đi theo những đốm sáng đến chỗ người đang đợi rồi bấm {do}.") } else { FIRST[self.step] };
            goal = guide::Goal { say: s, at: if self.step == 2 { Some(guide_x) } else { None }, btn: [None, None, Some(1), Some(0)][self.step] };
        } else if sit.map(|s| s > 5.).unwrap_or(false) && (goal.btn != Some(0) || goal.at.map(|a| (a - p.x).abs() > 150.).unwrap_or(false)) {
            goal = guide::Goal { say: ("Good. Stay as long as you like. To get up, press {sit} again.", "Tốt lắm. Ngồi bao lâu cũng được. Muốn dậy thì bấm {sit} lần nữa."), at: None, btn: None };
        } else if one && matches!(lv.w.song, Song::You(_)) && lv.w.petals[2] {
            goal.at = None;
        }
        let s = keys(k, k.tr(goal.say.0, goal.say.1));
        if s != self.say { self.say = s; self.age = 0.; }
        self.age += k.dt;
        self.goal = Some(goal);
    }
    /// the words, a ring round the button that helps, and an arrow over the goal
    fn draw(&self, k: &mut K, val: &Valley, x: f32, sit: bool) -> f32 {
        let Some(gl) = self.goal else { return 0. };
        if !self.on || self.say.is_empty() { return 0.; }
        let t = k.t;
        if let Some(to) = gl.at {
            if (to - x).abs() > 70. {
                let w = val.tag(to) + vec3(0., 0.45, 0.);
                // not over something that stands beside or behind the eye
                if let Some(q) = val.s.seen(w, k).filter(|_| (w - val.s.cam.eye).length() > 4.5) {
                    let (l, o, r, b) = k.box_;
                    let y = q.y + 7. * (t * 2.4).sin();
                    if q.x > l + 40. && q.x < r - 40. && y > o + 170. && y < b - 60. {
                        ell(q.x, y, 25., 25., 0., al(rgb(0xffd46a), 0.35));
                        ell(q.x, y, 18., 18., 0., rgb(0xfffdf6));
                        ell(q.x, y, 14.5, 14.5, 0., rgb(0xf5b93a));
                        ribbon(&[vec2(q.x - 6.5, y - 3.), vec2(q.x, y + 4.5), vec2(q.x + 6.5, y - 3.)], 2.3, 2.3, rgb(0xfffdf6));
                    }
                }
            }
        }
        if let Some(b) = gl.btn {
            let near = gl.at.map(|to| (to - x).abs() < if b == 0 { 70. } else { 58. }).unwrap_or(true);
            if near && !(b == 0 && sit) {
                let (c, r) = btns(k)[b];
                for j in 0..2 {
                    let q = (t * 0.55 + j as f32 * 0.5).fract();
                    let v: Vec<Vec2> = (0..=48).map(|i| c + Vec2::from_angle(i as f32 / 48. * 6.2832) * (r + 4. + 20. * q)).collect();
                    ribbon(&v, 3.4, 3.4, al(rgb(0xf5a623), 0.75 * (1. - q)));
                }
            }
        }
        strip(k, &self.say, Some(t))
    }
}
/// names of the music and of the sounds of nature
const TUNES: [T2; 10] = [("Flute raga, by land", "Sáo raga theo nơi"), ("Flute: Bhupali", "Sáo: Bhupali"), ("Flute: Durga", "Sáo: Durga"), ("Flute: Malkauns", "Sáo: Malkauns"), ("Flute: Kafi", "Sáo: Kafi"), ("Flute: Bhimpalasi", "Sáo: Bhimpalasi"), ("Flute: Yaman", "Sáo: Yaman"), ("Flute: Bhairav", "Sáo: Bhairav"), ("Flute: Bhairavi", "Sáo: Bhairavi"), ("Little songs", "Những bài ca nhỏ")];
const AIRS: [T2; 8] = [("As the land", "Theo từng nơi"), ("Dry meadow", "Đồng cỏ khô"), ("Evening crickets", "Dế kêu buổi tối"), ("Water", "Tiếng nước"), ("Mountain wind", "Gió núi"), ("Birds", "Tiếng chim"), ("Quiet night", "Đêm yên tĩnh"), ("Garden", "Khu vườn")];
/// Settings: hints, music, sounds. Returns true when it is closed.
fn settings(k: &mut K, gd: &mut Guide) -> bool {
    let (l, o, r_, b) = k.box_;
    k.wipe();
    draw_rectangle(l - 900., o - 900., r_ - l + 1800., b - o + 1800., al(rgb(0xfdf9f0), 0.66));
    let y0 = if k.tall { 360. - 400. } else { 26. };
    let step = if k.tall { 84. } else { 68. };
    let h = if k.tall { 800. } else { 668. };
    sheet(W / 2. - 285., y0, 570., h, 40., 1.);
    k.ttext(k.tr("Settings", "Cài đặt"), W / 2., y0 + 54., 42., rgb(0x7a3f38));
    let mut y = y0 + if k.tall { 138. } else { 122. };
    let left = W / 2. - 256.;
    let on = rgb(0xffd46a);
    let off = rgb(0xf6f0e4);
    let row = |k: &K, y: f32, s: &str| k.text(s, left, y, 23., rgb(DARK));
    // hints
    row(k, y, k.tr("Hints", "Gợi ý"));
    for (i, s) in [k.tr("On", "Bật"), k.tr("Off", "Tắt")].into_iter().enumerate() {
        if pbtn(k, W / 2. + 30. + i as f32 * 134., y, 122., 48., s, if gd.on == (i == 0) { on } else { off }) && gd.on != (i == 0) {
            gd.turn(k);
        }
    }
    y += step;
    let mut pick = |k: &mut K, y: f32, j: usize, names: &[T2]| {
        let real: Vec<String> = if j == 0 { k.real.iter().map(|r| r.0.clone()).collect() } else { vec![] };
        let n = names.len() as i32 + real.len() as i32;
        for (x, d, s) in [(-54., -1, "‹"), (228., 1, "›")] {
            if pbtn(k, W / 2. + x, y, 48., 46., s, off) {
                k.pick[j] = (k.pick[j] + d).rem_euclid(n);
                let v = k.pick[j];
                k.set(["tune", "nature"][j], v);
            }
        }
        let i = k.pick[j].clamp(0, n - 1) as usize;
        let s: &str = if i >= names.len() { &real[i - names.len()] } else if i == 0 && !real.is_empty() { k.tr("Real flute, by land", "Sáo thật, theo nơi") } else { tt(k, names[i]) };
        let mut z = 22.;
        while k.tw(s, z) > 216. { z -= 0.5; }
        k.ctext(s, W / 2. + 87., y, z, rgb(0x7a3f38));
    };
    let mut loud = |k: &mut K, y: f32, i: usize| {
        for (x, d, s) in [(-54., -1, "–"), (228., 1, "+")] {
            if pbtn(k, W / 2. + x, y, 48., 46., s, off) {
                k.loud[i] = (k.loud[i] + d).clamp(0, 5);
                let v = k.loud[i];
                k.set(["music", "noise", "air"][i], v);
                if !k.sound_on { k.toggle_sound(); }
                k.play_v("n2", 0.5);
            }
        }
        for j in 0..5 {
            ell(W / 2. + 23. + j as f32 * 32., y, 10., 10., 0., if j < k.loud[i] && k.sound_on { rgb(0xf5b93a) } else { rgb(0xded4c6) });
        }
    };
    row(k, y, k.tr("Music", "Nhạc nền"));
    loud(k, y, 0);
    y += step;
    row(k, y, k.tr("Which music", "Bản nhạc"));
    pick(k, y, 0, &TUNES);
    y += step;
    row(k, y, k.tr("Effects", "Hiệu ứng"));
    loud(k, y, 1);
    y += step;
    row(k, y, k.tr("Nature", "Thiên nhiên"));
    loud(k, y, 2);
    y += step;
    row(k, y, k.tr("Which nature", "Âm thanh nền"));
    pick(k, y, 1, &AIRS);
    y += step;
    row(k, y, k.tr("Language", "Ngôn ngữ"));
    for (i, (s, v)) in [("English", false), ("Tiếng Việt", true)].into_iter().enumerate() {
        if pbtn(k, W / 2. + 18. + i as f32 * 148., y, 140., 48., s, if k.vi == v { on } else { off }) {
            k.vi = v;
            k.set("lang", if v { "vi" } else { "en" });
            k.told();
        }
    }
    y += step + 4.;
    let s = if k.sound_on { k.tr("All sound off", "Tắt hết tiếng") } else { k.tr("Sound on", "Bật tiếng") };
    if pbtn(k, W / 2. - 134., y, 236., 54., s, off) {
        k.toggle_sound();
    }
    let s = k.tr("Done", "Xong");
    pbtn(k, W / 2. + 134., y, 236., 54., s, rgb(0xa9dcc4)) || is_key_pressed(KeyCode::Escape)
}
/// English or Vietnamese, side by side.
fn languages(k: &mut K, x: f32, y: f32) {
    for (i, (l, v)) in [("English", false), ("Tiếng Việt", true)].into_iter().enumerate() {
        let on = k.vi == v;
        if pbtn(k, x + (i as f32 - 0.5) * 176., y, 164., 48., l, if on { rgb(0xffd46a) } else { rgb(0xf6f0e4) }) {
            k.vi = v;
            k.set("lang", if v { "vi" } else { "en" });
            k.told();
        }
    }
}
fn map(k: &mut K, sel: usize, done: [bool; 8]) -> (usize, bool) {
    let _ = &k;
    draw_rectangle(-900., -300., 3200., 1400., al(rgb(0xfaf0dc), 0.46));
    let (l0, t0, _, b0) = k.box_;
    let pts = if k.tall {
        let (y0, hh) = (t0 + 220., b0 - 330. - t0 - 220.);
        [(0.22, 0.96), (0.66, 0.90), (0.26, 0.72), (0.74, 0.60), (0.27, 0.45), (0.72, 0.30), (0.34, 0.12), (0.83, 0.06)].map(|p| vec2(l0 + p.0 * 620., y0 + p.1 * hh))
    } else {
        [(130., 480.), (320., 366.), (500., 486.), (650., 330.), (840., 452.), (1000., 318.), (1140., 176.), (1176., 400.)].map(|p| vec2(p.0, p.1))
    };
    // path as stitches
    for i in 0..7 {
        let (a, b) = (pts[i], pts[i + 1]);
        for j in 1..12 {
            let f = j as f32 / 12.;
            let p = a.lerp(b, f) + vec2(0., (f * 3.1416).sin() * if i % 2 == 0 { -26. } else { 26. });
            ell(p.x, p.y, 6., 3.4, (b - a).y.atan2((b - a).x), al(rgb(0x8c6a4a), 0.65));
        }
    }
    let name = k.tr("The Valley of Seven Flowers", "Thung Lũng Bảy Bông Hoa");
    let mut z = 38.;
    while k.ttw(name, z) > 560. { z -= 0.5; }
    if k.tall { k.ttext(name, 640., t0 + 124., z, rgb(0x7a3f38)); } else { k.ttext(name, 600., 70., 46., rgb(0x7a3f38)); }
    let mut sel = sel;
    let mut go = false;
    for (i, f) in FLOWERS.iter().chain([&INSIDE]).enumerate() {
        let p = pts[i];
        let r = [50., 50., 52., 54., 56., 50., 78., 50.][i];
        let hot = k.m.distance(p) < r + 10.;
        if hot {
            if k.click {
                // with a finger the first touch chooses, the second one goes
                go = (ALL || i == 0 || done[i - 1]) && (!k.fingers || sel == i);
                k.play_v("pop", 0.4);
            }
            sel = i;
        }
        let open = ALL || i == 0 || done[i - 1];
        glow(p.x, p.y, r * 2.1, r * 2.1, al(rgb(0xfff6d8), if sel == i { 0.95 } else { 0.4 }));
        let big = r * if sel == i { 1.08 } else { 1. };
        if i == 7 { small_child(p, big, k.t, done[7], open); } else if done[i] { flower(p, big, f.n, f.col, 1., 1., k.t * 0.22 * if i % 2 == 0 { 1. } else { -1. }); } else { bud(p, big, f.col, open, k.t + i as f32 * 1.7); }
        if !open {
            // still asleep
            let q = p + vec2(r * 0.7, -r * 0.75);
            for z in 0..2 {
                let s = 5. + z as f32 * 3.;
                let q = q + vec2(z as f32 * 13., -(z as f32) * 13. + (k.t * 1.4 + i as f32).sin() * 3.);
                ribbon(&[q + vec2(-s, -s), q + vec2(s, -s), q + vec2(-s, s), q + vec2(s, s)], 1.7, 1.7, al(rgb(0x7a5a48), 0.7));
            }
        }
        label(k, &format!("{}", i + 1), p.x, p.y + r + 20., 19., 1.);
    }
    let f = if sel == 7 { &INSIDE } else { &FLOWERS[sel] };
    let head = format!("{} · {}", k.tr(f.name.0, f.name.1), k.tr(f.place.0, f.place.1));
    let about = k.tr(f.about.0, f.about.1);
    let can = ALL || sel == 0 || done[sel - 1];
    let l = if can { k.tr("Go!", "Đi thôi!") } else { k.tr("Still asleep", "Còn đang ngủ") };
    let ink = mix(rgb(f.col), rgb(DARK), 0.4);
    let (bx, by) = if k.tall {
        sheet(350., b0 - 268., 580., 158., 26., 1.);
        let mut z = 30.;
        while k.tw(&head, z) > 540. { z -= 0.5; }
        k.ctext(&head, 640., b0 - 228., z, ink);
        for (i, l) in k.wrap(about, 25., 530.).iter().enumerate() {
            k.ctext(l, 640., b0 - 184. + i as f32 * 34., 25., rgb(DARK));
        }
        (794., b0 - 58.)
    } else {
        sheet(330., 604., 700., 96., 24., 1.);
        k.ctext(&head, 680., 632., 27., ink);
        let mut z = 22.;
        while k.tw(about, z) > 660. { z -= 0.5; }
        k.ctext(about, 680., 668., z, rgb(DARK));
        (1150., 654.)
    };
    if pbtn(k, bx, by, if k.tall { 272. } else { 190. }, if k.tall { 70. } else { 60. }, l, if can { rgb(0xffb8a0) } else { rgb(0xded6ca) }) && can || can && is_key_pressed(KeyCode::Enter) {
        go = true;
    }
    (sel, go)
}
/// a closed flower on the map; it breathes a little when it may be opened
fn bud(p: Vec2, r: f32, col: u32, ready: bool, t: f32) {
    let c = if ready { mix(rgb(col), WHITE, 0.05) } else { mix(rgb(0xcfc6ba), rgb(col), 0.22) };
    let leaf = if ready { rgb(0x6fae62) } else { rgb(0xa9b79a) };
    let r = r * (0.86 + if ready { 0.03 * (t * 1.6).sin() } else { 0. });
    let a = 0.05 * (t * 0.7).sin();
    let at = |x: f32, y: f32| p + Vec2::from_angle(a).rotate(vec2(x, y)) * r;
    let e = |x: f32, y: f32, w: f32, h: f32, q: f32, c: Color| { let v = at(x, y); ell(v.x, v.y, w * r, h * r, a + q, c); };
    ribbon(&[at(0., 0.45), at(0.03, 0.75), at(-0.02, 1.02)], 5.5, 5., EDGE);
    for (d, c0) in [(0.07, EDGE), (0., c)] {
        for (i, x) in [-0.20f32, 0.20, 0.].into_iter().enumerate() {
            let c1 = if d > 0. { c0 } else { mix(c0, if i == 2 { WHITE } else { rgb(DARK) }, if i == 2 { 0.16 } else { 0.10 }) };
            e(x, -0.08 + 0.05 * (i < 2) as i32 as f32, 0.30 + d, 0.60 + d, x * 0.9, c1);
        }
    }
    ribbon(&[at(0., -0.56), at(0.04, -0.2), at(0., 0.2)], 1.6, 0.6, al(rgb(DARK), 0.25));
    ribbon(&[at(0., 0.45), at(0.03, 0.75), at(-0.02, 1.02)], 3., 2.6, leaf);
    for x in [-1.0f32, 1.0] { e(x * 0.20, 0.40, 0.14, 0.28, -x * 0.55, leaf); }
}
/// the last place on the map: a sitting child in a round of light
fn small_child(p: Vec2, r: f32, t: f32, done: bool, ready: bool) {
    let g = |c: u32| if ready { rgb(c) } else { mix(rgb(c), rgb(0xcfc6ba), 0.75) };
    for (i, c) in [0xf0655a, 0xf5b93a, 0x5fbe62, 0x5fb4f0].into_iter().enumerate() {
        let q = r * (1.0 - 0.07 * i as f32);
        let v: Vec<Vec2> = (0..=40).map(|j| { let a = 3.1416 * (1. + j as f32 / 40.); p + vec2(a.cos() * q, a.sin() * q + r * 0.42) }).collect();
        ribbon(&v, 2.2, 2.2, al(g(c), if done { 0.95 } else { 0.6 }));
    }
    for (d, w) in [(3., true), (0., false)] {
        let c = |c: u32| if w { EDGE } else { g(c) };
        ell(p.x, p.y + r * 0.44, r * 0.52 + d, r * 0.17 + d, 0., c(0x3f6480));
        ell(p.x, p.y + r * 0.16, r * 0.22 + d, r * 0.30 + d, 0., c(0xe2574c));
        ell(p.x, p.y - r * 0.30, r * 0.27 + d, r * 0.27 + d, 0., c(0x34262e));
        ell(p.x, p.y - r * 0.24, r * 0.21 + d * 0.2, r * 0.19 + d * 0.2, 0., c(0xf2c199));
    }
    for i in 0..7 { let y = p.y + r * (0.40 - 0.155 * i as f32); let b = 1. + 0.25 * (t * 2. - i as f32 * 0.8).sin(); ell(p.x, y, 2.6 * b, 2.6 * b, 0., rgb(0xfffbe0)); }
}
/// The last level: water for the flowers, and a bow of light around them.
struct Garden {
    w: Inner,
    acc: f32,
    msg: (String, f32),
    last: Option<Vec2>,
    head: Option<f32>,
    turn: f32,
    auto: bool,
}
impl Garden {
    fn new() -> Garden {
        Garden { w: Inner::new(), acc: 0., msg: (String::new(), 0.), last: None, head: None, turn: 0., auto: false }
    }
    /// 1 = finished, 2 = back to the map, 3 = settings
    fn update(&mut self, k: &mut K, girl: bool, val: &mut Valley) -> i32 {
        let (l0, t0, r0, b0) = k.box_;
        let tall = k.tall;
        let me = name_of(girl);
        // ---- hands
        let part = self.w.part;
        let c = if tall { vec2(r0 - 110., b0 - 116.) } else { vec2(1168., 588.) };
        let rad = if tall { 78. } else { 68. };
        let on_btn = k.m.distance(c) < rad + 6.;
        let play = matches!(part, Part::Lift | Part::Knot | Part::Bow);
        let mut h = Hands { hold: is_key_down(KeyCode::Space) || play && k.held && on_btn || self.auto, ..Default::default() };
        h.tap = part == Part::Knot && (k.click && k.m.y > t0 + 90. || is_key_pressed(KeyCode::E) || is_key_pressed(KeyCode::Enter));
                if k.held && !on_btn {
            if let Some(p) = self.last {
                let d = k.m - p;
                if d.length() > 5. {
                    let a = d.y.atan2(d.x);
                    if let Some(b) = self.head {
                        let q = (a - b + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                        if q.abs() < 2.2 { self.turn += q.abs(); }
                    }
                    self.head = Some(a);
                    self.last = Some(k.m);
                }
            } else { self.last = Some(k.m); }
            if part == Part::Bow {
                let m = val.s.seen(val.s.me + vec3(0., 0.35, 0.3), k).unwrap_or(vec2(640., 520.));
                let d = k.m - m;
                h.to = Some(if d.y > 0. { if d.x > 0. { 0. } else { 1. } } else { (-d.y).atan2(d.x) / std::f32::consts::PI });
            }
        } else { self.last = None; self.head = None; self.turn = 0.; }
        if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) { h.to = Some(1.); }
        if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) { h.to = Some(0.); }
        // ---- time
        self.acc = (self.acc + k.dt).min(0.25);
        if ALL && self.auto { self.acc = k.dt * std::env::var("SPEED").ok().and_then(|s| s.parse::<f32>().ok()).unwrap_or(1.).min(8.) + self.acc % DT_; }
        let give = (self.turn * (k.dt * 8.).min(1.)) / (k.dt.max(0.001));
        self.turn *= 1. - (k.dt * 8.).min(1.);
        while self.acc >= DT_ {
            self.acc -= DT_;
            h.turn = give * DT_;
            self.w.step(&h);
            h.tap = false;
            for e in std::mem::take(&mut self.w.ev) {
                let (s, t): (String, f32) = match e {
                    Say::Flower(i) => { k.play_v(["n0", "n1", "n2", "n3"][i % 4], 0.35); let f = tt(k, FLOWERS[i].name); (k.tr("{} drinks.", "{} uống nước.").replace("{}", f), 1.6) }
                    Say::Top => { k.play_v("light", 0.5); (String::new(), 0.) }
                    Say::Knot => { k.play_v("bowl", 0.45); (String::new(), 0.) }
                    Say::Again => { k.play_v("petal", 0.4); (if self.w.round == 1 { k.tr("Once more. The buds are getting round.", "Thêm lần nữa. Nụ hoa đang căng tròn.") } else { k.tr("The last time. Slowly.", "Lần cuối. Chầm chậm thôi.") }.into(), 3.) }
                    Say::Spill => { k.play_v("p1", 0.5); (k.tr("It spills! Water does not like to hurry.", "Nước tràn mất rồi! Nước không thích vội.").into(), 2.6) }
                    Say::Round(0) => { k.play_v("win", 0.5); (k.tr("All seven flowers are open.", "Cả bảy bông hoa đã nở.").into(), 3.) }
                    Say::Round(n) => { k.play_v("light", 0.4); (format!("{n} / 7"), 1.4) }
                    Say::Storm => { k.play_v("gust", 0.5); (k.tr("Here come the worries…", "Những nỗi lo kéo đến…").into(), 3.) }
                    Say::Bump => { k.play_v("petal", 0.35); (String::new(), 0.) }
                    Say::Rest => { k.play_v("bowl", 0.6); (k.tr("They found no door. They turned into butterflies.", "Chúng không tìm được cửa. Chúng hoá thành bướm.").into(), 4.5) }
                };
                if t > 0. { self.msg = (s, t); }
            }
        }
        self.msg.1 -= k.dt;
        // ---- the picture
        val.aside = if self.w.open { 0.26 } else { 0. };
        val.frame_ = (1.42, if self.w.open { 0.2 } else { 0.04 }, 0.);
        let open = std::array::from_fn(|i| self.w.bloom(i));
        let w = self.w.clone();
        val.inside(k, girl, open, Some(&w));
        let w = &self.w;
        if std::env::var("NOHUD").is_ok() { return 0; }
        // ---- words
        let say = match part {
            _ if w.open => "",
            Part::Lift if k.fingers => k.tr("The left hand goes up, the right hand turns around it. Draw slow circles with a finger, or hold the round button.", "Tay trái đi lên, tay phải quay quanh tay trái. Vẽ vòng tròn chậm bằng ngón tay, hoặc giữ nút tròn."),
            Part::Lift => k.tr("The left hand goes up, the right hand turns around it. Hold the mouse and draw slow circles, or hold Space.", "Tay trái đi lên, tay phải quay quanh tay trái. Giữ chuột và vẽ vòng tròn chậm, hoặc giữ phím Space."),
            Part::Knot => [k.tr("Above the head: tie one knot of light. Tap once.", "Trên đỉnh đầu: thắt một nút ánh sáng. Chạm một lần."), k.tr("Tie two knots of light. Tap twice.", "Thắt hai nút ánh sáng. Chạm hai lần."), k.tr("Tie three knots of light. Tap three times.", "Thắt ba nút ánh sáng. Chạm ba lần.")][w.round.min(2)],
            Part::Bow if k.fingers => k.tr("Now protect the flowers. Draw a big bow over the head, from one hip to the other, and back. Seven times.", "Giờ hãy che chở cho hoa. Vẽ một vòng cung lớn qua đầu, từ hông này sang hông kia, rồi trở lại. Bảy lần."),
            Part::Bow => k.tr("Now protect the flowers. Lead the right hand over the head and back: with the mouse, with the arrows left and right, or hold Space. Seven times.", "Giờ hãy che chở cho hoa. Đưa tay phải qua đầu rồi trở lại: bằng chuột, phím mũi tên trái phải, hoặc giữ Space. Bảy lần."),
            Part::Storm => k.tr("Do nothing. Just look.", "Không cần làm gì. Chỉ nhìn thôi."),
            Part::Rest if w.rest < 12. => k.tr("Hands on the knees. Nothing more to do. Sit with the child for a while.", "Đặt tay lên đầu gối. Không còn gì phải làm. Ngồi cùng bạn nhỏ một lúc nhé."),
            _ => "",
        };
        if !say.is_empty() {
            let (cx, y, mw, z) = if tall { (640., t0 + 92., 540., 24.) } else { (640., 18., 700., 22.) };
            let ls = k.wrap(say, z, mw - 40.);
            let ww = ls.iter().map(|l| k.tw(l, z)).fold(0., f32::max) + 46.;
            sheet(cx - ww / 2., y, ww, ls.len() as f32 * z * 1.34 + 22., 20., 0.96);
            for (i, l) in ls.iter().enumerate() { k.ctext(l, cx, y + 11. + (i as f32 + 0.5) * z * 1.34, z, rgb(DARK)); }
        }
        if self.msg.1 > 0. {
            let mut z = 28.;
            while k.tw(&self.msg.0, z) > r0 - l0 - 110. { z -= 0.5; }
            label(k, &self.msg.0, 640., if tall { t0 + 270. } else { 150. }, z, self.msg.1.min(1.));
        }
        // ---- how far: three drops, seven bows
        if play {
            let y = if tall { b0 - 40. } else { 690. };
            let x0 = if tall { l0 + 60. } else { 640. - 150. };
            if part == Part::Bow {
                for i in 0..7 {
                    let x = x0 + i as f32 * 48.;
                    let v: Vec<Vec2> = (0..=14).map(|j| { let a = 3.1416 * (1. + j as f32 / 14.); vec2(x + 17. * a.cos(), y + 17. * a.sin()) }).collect();
                    ribbon(&v, 6., 6., al(WHITE, 0.85));
                    ribbon(&v, 3.4, 3.4, if i < w.bows() { rgb(FLOWERS[i].col) } else { rgb(0xcfc6ba) });
                }
            } else {
                for i in 0..3 {
                    let x = x0 + 40. + i as f32 * 54.;
                    let f = if i < w.round { 1. } else if i == w.round { w.y } else { 0. };
                    ell(x, y - 12., 19., 19., 0., al(WHITE, 0.9));
                    ell(x, y - 12., 15., 15., 0., rgb(0xd9d2c6));
                    ell(x, y - 12., 15. * f, 15. * f, 0., rgb(0x5fb4e8));
                }
            }
            // the calm button
            ell(c.x, c.y, rad + 5., rad + 5., 0., al(WHITE, 0.85));
            ell(c.x, c.y, rad, rad, 0., if h.hold { rgb(0x8fd4c0) } else { rgb(0xa9dcc4) });
            let f = match part { Part::Lift => w.y, Part::Bow => w.half as f32 / 14., _ => 1. };
            let n = (f * 48.) as usize;
            if n > 1 { let v: Vec<Vec2> = (0..=n).map(|j| c + Vec2::from_angle(j as f32 / 48. * 6.2832 - 1.5708) * (rad - 7.)).collect(); ribbon(&v, 4., 4., rgb(0xf5b93a)); }
            let s = match part { Part::Lift => k.tr("Hold: slowly", "Giữ: chầm chậm"), Part::Knot => k.tr("Tie", "Thắt nút"), _ => k.tr("Hold: around", "Giữ: vòng qua") };
            for (i, q) in s.split(": ").enumerate() { let two = s.contains(": "); k.ctext(q, c.x, c.y + if two { i as f32 * 27. - 12. } else { 0. }, if i == 0 { 25. } else { 19. }, rgb(DARK)); }
        }
        let l = k.tr("Map", "Bản đồ");
        if pbtn(k, l0 + 82., t0 + 42., 124., 50., l, rgb(0xf3e6d2)) || is_key_pressed(KeyCode::Escape) { return 2; }
        let l = k.tr("Settings", "Cài đặt");
        if pbtn(k, r0 - 92., t0 + 42., 150., 50., l, rgb(0xa9dcc4)) { return 3; }
        if ALL {
            let l = if self.auto { k.tr("Stop", "Dừng lại") } else { k.tr("Plays itself", "Tự chơi") };
            if pbtn(k, l0 + 82., t0 + if tall { 330. } else { 110. }, 124., 40., l, if self.auto { rgb(0xffd46a) } else { rgb(0xe6dcf6) }) { self.auto = !self.auto; }
        }
        if part == Part::Rest && !w.open && w.rest > 15. {
            let l = k.tr("Get up", "Đứng dậy");
            if pbtn(k, 640., b0 - 54., 220., 58., l, al(rgb(0xf6f0e4), 0.9)) { self.w.open = true; }
        }
        if self.w.open {
            let s = k.tr("The water rises by itself now, and gives the flowers the strength to bloom. The bow of light goes with {}, and with you. Begin the day like this, and end it like this.", "Giờ nước tự dâng lên, cho hoa sức để nở. Vòng ánh sáng đi cùng {}, và đi cùng bạn. Hãy bắt đầu một ngày như thế này, và kết thúc một ngày cũng như thế này.").replace("{}", me);
            let pw = if tall { 580. } else { 400. };
            let ls = k.wrap(&s, 24., pw - 60.);
            let hh = 170. + ls.len() as f32 * 34.;
            let (px, py) = if tall { (350., b0 - hh - 36.) } else { (850., 130.) };
            sheet(px, py, pw, hh, 30., 0.95);
            k.ttext(k.tr(INSIDE.name.0, INSIDE.name.1), px + pw / 2., py + 46., 33., rgb(0x7a3f38));
            for (i, l) in ls.iter().enumerate() { k.ctext(l, px + pw / 2., py + 96. + i as f32 * 34., 24., rgb(DARK)); }
            let l = k.tr("To the map", "Ra bản đồ");
            if pbtn(k, px + pw / 2., py + hh - 46., 230., 56., l, rgb(0xa9dcc4)) || is_key_pressed(KeyCode::Enter) { return 1; }
        }
        0
    }
}
const DT_: f32 = 1. / 60.;
/// what remains of a place: a few words, and the way back to the map
fn card(k: &mut K, n: usize, girl: bool, t: f32, sits: u32, long: f32) -> bool {
    let me = name_of(girl);
    let mut say = |a: f32, b: f32, s: &str| {
        if t > a && t < b {
            let mut z = 30.;
            while k.tw(s, z) > 520. && k.tall { z -= 0.5; }
            label(k, s, if k.tall { W / 2. } else { W / 2. - 60. }, k.box_.1 + 78., z, ((t - a) * 3.).min(1.) * ((b - t) * 3.).min(1.));
        }
    };
    let vi = valley::kit::vi_now();
    let two = |a: &'static str, b: &'static str| if vi { b } else { a };
    if n == 1 {
        say(0.6, 3.2, two("The red flower is open. Listen…", "Bông hoa đỏ đã nở. Lắng nghe…"));
        say(3.5, 5.4, two("The hill is breathing.", "Ngọn đồi đang thở."));
        say(8.6, 11.4, two("Granny was right. The hill used to breathe.", "Bà nói đúng. Ngọn đồi này biết thở."));
    }
    let from = [0., 15., 9., 9., 9., 10., 11., 5.][n];
    if t < from {
        return false;
    }
    let a = ((t - from) * 1.0).min(1.);
    let f = &FLOWERS[n - 1];
    let s1 = if n == 1 { if vi { format!("Đất rất mạnh, mà chẳng bao giờ vội. {me} giờ có một người bạn to và hiền như đất.") } else { format!("The earth is very strong and never in a hurry. {me} now has a friend, as big and as gentle as the earth.") } } else { k.tr(LAST[n].0, LAST[n].1).replace("{}", me) };
    let s2 = if n == 7 { if vi { format!("Lần cuối, bạn đã ngồi yên {long:.0} giây.") } else { format!("You sat still for {long:.0} seconds at the end.") } } else if vi { format!("{me} đã ngồi xuống {sits} lần ở đây.") } else if sits == 1 { format!("{me} sat down once here.") } else { format!("{me} sat down {sits} times here.") };
    let head = k.wrap(k.tr(f.name.0, f.name.1), 34., 350.);
    let l1 = k.wrap(&s1, 23., 350.);
    let l2 = k.wrap(&s2, 21., 350.);
    let h = 60. + head.len() as f32 * 40. + l1.len() as f32 * 31. + l2.len() as f32 * 28. + 96.;
    let (cx, top) = if k.tall { (640., k.box_.3 - h - 40.) } else { (1041., 46.) };
    sheet(cx - 205., top, 410., h, 28., a * 0.96);
    let mut y = top + 42.;
    for l in &head {
        let mut z = 34.;
        while k.ttw(l, z) > 370. {
            z -= 1.;
        }
        k.ttext(l, cx, y, z, al(mix(rgb(f.col), rgb(DARK), if n == 6 { 0.65 } else { 0.35 }), a));
        y += 40.;
    }
    y += 8.;
    for l in &l1 {
        k.ctext(l, cx, y, 23., al(rgb(DARK), a));
        y += 31.;
    }
    y += 10.;
    for l in &l2 {
        k.ctext(l, cx, y, 21., al(rgb(0x8a6a5a), a));
        y += 28.;
    }
    let l = k.tr("To the map", "Ra bản đồ");
    pbtn(k, cx, top + h - 48., 220., 54., l, rgb(0xa9dcc4)) || is_key_pressed(KeyCode::Enter)
}
fn window_conf() -> Conf {
    conf(if ALL { "The Valley of Seven Flowers 3D - test version" } else { "The Valley of Seven Flowers 3D" }, Some(valley::icons::FLOWER))
}
#[macroquad::main(window_conf)]
async fn main() {
    let mut k = K::new(if ALL { "valley_test" } else { "valley" }, || vec![0.; 44100]).await;
    k.add_wav("flute", valley::music::wav(&valley::music::sitting(), 1., 1.)).await;
    k.add_loop("buzz", synth::buzz_loop()).await;
    let mut val = Valley::new();
    k.ready();
    let mut scene = k.test.as_ref().map(|t| t.scene).unwrap_or(0);
    let mut girl = k.get("child").map(|s| s != "boy").unwrap_or(true);
    if std::env::var("BOY").is_ok() {
        girl = false;
    }
    let env = |s: &str| std::env::var(s).ok().and_then(|s| s.parse::<f32>().ok());
    let mut lv = Level::new();
    let mut page = env("PAGE").unwrap_or(0.) as usize;
    let mut sel = 0;
    // where the player is: 1 to 7
    let mut place = env("LV").unwrap_or(1.) as usize;
    let mut show = Show::new(place.max(2));
    let mut fin_t = env("FT").unwrap_or(0.);
    let mut loaded = 0;
    k.band(0).await;
    // only for pictures: the scene without buttons
    let nohud = std::env::var("NOHUD").is_ok();
    let mut gd = Guide::new(&k);
    let mut just = env("JUST").unwrap_or(1.) as usize;
    // only for tests on slow computers: more steps of the rules for each picture
    let speed = if ALL { env("SPEED").unwrap_or(1.) as usize } else { 1 };
    let mut garden = Garden::new();
    if let Some(t) = env("GT") { garden.auto = true; while garden.w.t < t { garden.w.step(&Hands { hold: true, ..Default::default() }); } garden.w.ev.clear(); }
    for g in [true, false] { let s = k.get(if g { "name_girl" } else { "name_boy" }).cloned().unwrap_or_default(); set_name(g, &s); }
    let mut writing = name_of(girl).to_string();
    if let Ok(s) = std::env::var("NAME") { set_name(girl, &s); writing = s; }
    if std::env::var("GUIDE").is_ok() { gd.on = true; gd.step = env("GUIDE").unwrap_or(4.) as usize; }
    if std::env::var("FINGERS").is_ok() { k.fingers = true; }
    let mut sett = std::env::var("SETT").is_ok();
    // the chosen music is made anew a moment after the last change
    let mut heard = (k.pick, 0.);
    let mut bar = ALL && std::env::var("NOBAR").is_err();
    if let Ok(n) = std::env::var("PLAY") {
        // the computer finishes every place several times, with all trees and houses standing there
        let n: u32 = n.parse().unwrap_or(5);
        for p in 1..=7usize {
            val.enter(p);
            let mut out = vec![];
            for s in 1..=n {
                let t = if p == 1 {
                    let mut w = World::new(s * 7919);
                    w.solid = val.solid.clone();
                    while w.t < 1500. && !w.open { let i = w.bot(true); w.step(&i); w.ev.clear(); }
                    if !w.open { println!("place 1 stuck at {} {} {:?}", w.p.x, w.z, w.petals); }
                    w.t
                } else {
                    let mut w = Land::new(p, s * 7919);
                    w.solid = val.solid.clone();
                    while w.t < 1500. && !w.open { let i = w.bot(); w.step(&i); w.ev.clear(); }
                    if !w.open { println!("place {p} stuck at {} {} {:?}", w.p.x, w.z, w.petals); }
                    w.t
                };
                out.push(format!("{t:.0}"));
            }
            println!("place {p}: finished in {} seconds", out.join(", "));
        }
        return;
    }
    if scene > 100 && scene < 200 && k.test.is_some() {
        val.enter(place);
        if scene == 117 { (0..show.w.petals.len()).for_each(|q| show.w.solve(q)); show.place(valley::lands::FLOWER[7] - 90.); }
    }
    if scene > 200 {
        // test pictures: start somewhere in a place
        let x = scene as f32;
        lv.place(x);
        let st = std::env::var("ST").unwrap_or_default();
        for c in st.chars() {
            match c {
                'a'..='d' => { let q = c as usize - 'a' as usize; lv.solve(q); if q < show.w.petals.len() { show.w.solve(q); } }
                'p' => { lv.paused = true; }
                'f' => { show.w.fold = Some(valley::lands::Fold { ph: 1.4, hits: 1, heat: 0.4, shape: 1, flash: 0. }); }
                'm' => { lv.w.mind = 14.; lv.w.over = true; show.w.mind = 14.; show.w.over = true; }
                _ => {}
            }
        }
        lv.w.grow = lv.w.soil.map(|s| (s == 2) as i32 as f32);
        show.place(x);
        show.w.t = 3.;
        if let Ok(c) = std::env::var("CARRY") { show.w.carry = c.split('.').filter_map(|b| b.parse().ok()).collect(); }
        if st.contains('s') { lv.w.sit = Some(0.); show.w.sit = Some(0.); }
        if let Some(z) = env("SZ") { lv.w.z = z; show.w.z = z; }
        val.enter(place);
        lv.w.solid = val.solid.clone();
        show.w.solid = val.solid.clone();
        if let Some(y) = env("YAW") { val.yaw = y; }
        if let Some(y) = env("PITCH") { val.pitch = y; }
        if let Some(d) = env("DIR") { lv.w.v.x = d; show.w.v.x = d; }
        scene = 100 + place as i32;
        // run ahead without drawing
        for _ in 0..env("WARM").unwrap_or(0.) as i32 {
            k.dt = 1. / 60.;
            k.t += k.dt;
            if place == 1 { lv.update(&mut k, girl, &mut val); lv.unseen(&k, girl, &mut val) } else if show.end == 0. { show.update(&mut k, girl, 0., &mut val); show.unseen(&k, girl, &mut val) }
        }
        val.s.first = env("WARM").is_none();
        k.parts.clear();
    }
    loop {
        k.begin();
        clear_background(rgb(0x2f3b38));
        if !(101..=107).contains(&scene) {
            let end = (111..=117).contains(&scene);
            for (n, v) in [("m0", 0.5), ("m1", 0.9), ("m2", 0.7), ("m3", 0.75), ("m4", if end { 0.7 } else { 0. })] {
                k.vol(n, v);
            }
            for n in ["flute", "buzz", "spot_l", "spot_r"] {
                k.vol(n, 0.);
            }
            k.vol("place", 0.8);
        }
        let tall = k.tall;
        let (l0, t0, r0, b0) = k.box_;
        if sett {
            for (n, v) in [("m0", 0.5), ("m1", 0.9), ("m2", 0.7), ("m3", 0.75), ("m4", 0.)] { k.vol(n, v); }
            k.vol("place", 1.2);
        }
        val.done = std::array::from_fn(|i| k.num(["done1", "done2", "done3", "done4", "done5", "done6", "done7"][i]) > 0);
        match scene {
            _ if sett => {
                if (101..=107).contains(&scene) {
                    if place == 1 { lv.draw(&mut k, girl, &mut val) } else { show.draw(&mut k, girl, &mut val) }
                } else {
                    val.frame_ = (1.9, 0., 0.);
                    val.cover(&mut k, 2, girl);
                }
                if settings(&mut k, &mut gd) { sett = false; }
            }
            0 => {
                val.frame_ = (1.75, -0.06, 0.);
                val.cover(&mut k, 0, girl);
                for (i, f) in FLOWERS.iter().enumerate().filter(|_| false) {
                    let x = 130. + i as f32 * 170.;
                    let y = 590. + (i as f32 * 1.9).sin() * 22. - ((i as f32 - 3.).abs() - 1.5) * 16.;
                    let b = (k.t * 0.8 + i as f32).sin() * 6.;
                    let v: Vec<Vec2> = (0..=8).map(|j| { let q = j as f32 / 8.; vec2(x + b * q * q, 726. - (726. - y) * q) }).collect();
                    ribbon(&v, 6., 5., EDGE);
                    ribbon(&v, 3.6, 2.6, rgb(0x4d8d58));
                    let o = ((k.ui_t - 0.4 - i as f32 * 0.25) * 1.2).clamp(0., 1.);
                    flower(v[8], if i == 6 { 66. } else { 50. }, f.n, f.col, 1., ease_back(o).clamp(0.1, 1.05), b * 0.02);
                }
                let (a, b) = (k.tr("The Valley of", "Thung Lũng"), k.tr("Seven Flowers", "Bảy Bông Hoa"));
                let ty = if tall { t0 + 176. } else { 78. };
                let mut z2 = 84.;
                while k.ttw(b, z2) > r0 - l0 - 60. { z2 -= 1.; }
                for (d, c) in [(5., al(rgb(0x5a3a34), 0.25)), (0., rgb(0xfffaf0))] {
                    k.ttext(a, W / 2., ty + d, 54., c);
                }
                for (d, c) in [(6., al(rgb(0x5a3a34), 0.3)), (0., rgb(0xd9483c))] {
                    k.ttext(b, W / 2., ty + 84. + d, z2, c);
                }
                let s = k.tr("A story for people who are always busy", "Câu chuyện cho những người lúc nào cũng bận");
                let mut z = 24.;
                while k.tw(s, z) > r0 - l0 - 100. { z -= 0.5; }
                label(&k, s, W / 2., ty + 158., z, 1.);
                let l = k.tr("Open the book", "Mở sách");
                let (oy, ow, oh) = if tall { (b0 - 232., 380., 88.) } else { (306., 280., 70.) };
                if pbtn(&mut k, W / 2., oy, ow, oh, l, rgb(0xffd46a)) || is_key_pressed(KeyCode::Enter) {
                    k.go(if ALL || k.num("done1") > 0 { 2 } else { 1 });
                }
                let l = k.tr("Quit", "Thoát");
                if pbtn(&mut k, l0 + 92., t0 + 46., 130., 50., l, rgb(0xf3e6d2)) {
                    k.leave();
                }
                languages(&mut k, W / 2., if tall { b0 - 142. } else { 380. });
                k.text(&format!("{} {VERSION}{}", k.tr("Version", "Phiên bản"), if ALL { k.tr(" · test: every map is open", " · bản thử: mở hết các bản đồ") } else { "" }), l0 + 24., b0 - 20., 17., al(WHITE, 0.95));
                let l = k.tr("Settings", "Cài đặt");
                let (sx, sy, sw_) = if tall { (W / 2., b0 - 74., 240.) } else { (W - 96., 46., 150.) };
                if pbtn(&mut k, sx, sy, sw_, 50., l, rgb(0xa9dcc4)) {
                    sett = true;
                }
            }
            1 => {
                val.frame_ = (2.0, 0.04, 0.);
                val.cover(&mut k, 1, girl);
                let mut nz = 42.0f32;
                while k.ttw(name_of(true), nz).max(k.ttw(name_of(false), nz)) > 158. { nz -= 1.; }
                let mut z = 54.;
                while k.ttw(k.tr("Who are you today?", "Hôm nay bạn là ai?"), z) > r0 - l0 - 60. { z -= 1.; }
                k.ttext(k.tr("Who are you today?", "Hôm nay bạn là ai?"), W / 2., if tall { t0 + 190. } else { 104. }, z, rgb(0x7a3f38));
                val.pick = None;
                for g in [true, false] {
                    let x = if tall { if g { 484. } else { 796. } } else if g { 440. } else { 840. };
                    let dy = if tall { -10. } else { 0. };
                    let hot = (k.m.x - x).abs() < 150. && (k.m.y - 390. - dy).abs() < 220. && !k.busy();
                    let y = dy + if hot { -4. } else { 0. };
                    if hot { val.pick = Some(g); }
                    sheet(x - 90., 586. + y, 180., 66., 26., if hot { 1. } else { 0.85 });
                    k.ttext(name_of(g), x, 618. + y, nz, if g { rgb(0xd9483c) } else { rgb(0x337a99) });
                    if hot && k.click {
                        k.click = false;
                        girl = g;
                        k.set("child", if g { "girl" } else { "boy" });
                        k.play_v("n2", 0.5);
                        page = 0;
                        k.go(5);
                    }
                }
                let l = k.tr("Back", "Quay lại");
                if pbtn(&mut k, l0 + 92., t0 + 46., 130., 50., l, rgb(0xf3e6d2)) || is_key_pressed(KeyCode::Escape) {
                    k.go(0);
                }
            }
            2 => {
                val.frame_ = (1.9, 0., 0.);
                val.cover(&mut k, 2, girl);
                let done = std::array::from_fn(|i| k.num(["done1", "done2", "done3", "done4", "done5", "done6", "done7", "done8"][i]) > 0);
                let (s, go) = map(&mut k, sel, done);
                sel = s;
                if go {
                    place = sel + 1;
                    k.go(if place == 8 { 130 } else if place == 1 { 101 } else { 120 + place as i32 });
                }
                let l = k.tr("Back", "Quay lại");
                if pbtn(&mut k, l0 + 92., t0 + 46., 130., 50., l, rgb(0xf3e6d2)) || is_key_pressed(KeyCode::Escape) {
                    k.go(0);
                }
                let l = k.tr("Child and name", "Nhân vật, tên");
                let (cx, cy, cw, ch) = if tall { (486., b0 - 58., 272., 70.) } else { (124., 660., 190., 50.) };
                if pbtn(&mut k, cx, cy, cw, ch, l, rgb(0xf9d9c4)) {
                    k.go(1);
                }
                let l = k.tr("Settings", "Cài đặt");
                let sx = if tall { r0 - 92. } else { r0 - 90. };
                if pbtn(&mut k, sx, t0 + 46., 150., 50., l, rgb(0xa9dcc4)) {
                    sett = true;
                }
            }
            3 => {
                val.frame_ = (1.55, 0.34, 0.42);
                if page == 0 { val.frame_ = (1.5, 0.36, 0.); val.aside = 0.42; val.inside(&mut k, girl, [0.; 7], None); } else { val.cover(&mut k, 10 + page as i32, girl); }
                // the page: beside the picture, or below it
                let (px, py, pw, ph) = if tall { (350., b0 - 560., 580., 530.) } else { (668., 96., 520., 500.) };
                sheet(px, py, pw, ph, 34., 0.93);
                let s = k.tr(INTRO[page].0, INTRO[page].1).replace("{}", name_of(girl));
                let ls = k.wrap(&s, 32., pw - 90.);
                let y0 = py + 204. - ls.len() as f32 * 23.;
                for (i, l) in ls.iter().enumerate() {
                    k.text(l, px + 48., y0 + i as f32 * 46., 32., rgb(DARK));
                }
                k.ctext(&format!("{} / 5", page + 1), px + pw / 2., py + ph - 18., 17., al(rgb(DARK), 0.5));
                let l = if page == 4 { k.tr("Begin", "Bắt đầu") } else { k.tr("Turn the page", "Lật trang") };
                if pbtn(&mut k, px + pw - 208., py + 432., 270., 68., l, rgb(0xffd46a)) || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    if page == 4 {
                        place = 1;
                        k.go(101);
                    } else {
                        page += 1;
                        k.ui_t = 0.;
                    }
                }
                if page > 0 {
                    let l = k.tr("Back", "Lùi lại");
                    if pbtn(&mut k, px + 96., py + 432., 140., 56., l, rgb(0xf3e6d2)) {
                        page -= 1;
                        k.ui_t = 9.;
                    }
                }
            }
            4 => {
                // what opened outside opens inside
                let before: [f32; 7] = std::array::from_fn(|i| if i + 1 != just && (val.done[i] || i + 1 < just) { 1. } else { 0. });
                let mut open = before;
                let q = ((k.ui_t - 1.2) / 3.5).clamp(0., 1.);
                open[(just - 1).min(6)] = q * q * (3. - 2. * q);
                val.frame_ = (1.5, 0.22, 0.);
                val.aside = 0.30;
                val.inside(&mut k, girl, open, None);
                if k.ui_t > 1.2 && k.ui_t - k.dt <= 1.2 { k.play_v("bowl", 0.5); }
                let n = open.iter().filter(|o| **o > 0.).count().max(just);
                let f = &FLOWERS[(just - 1).min(6)];
                let me = name_of(girl);
                let s = if n >= 7 { k.tr("All seven flowers inside {} are open. Now they need water, and somebody who looks after them.", "Cả bảy bông hoa bên trong {} đã nở. Giờ hoa cần nước, và cần một người chăm sóc.") } else { k.tr("Now it opens inside {}, too. It turns quietly, all day long.", "Giờ hoa cũng nở bên trong {}. Hoa lặng lẽ xoay, suốt cả ngày.") }.replace("{}", me);
                let (px, py, pw) = if tall { (350., b0 - 330., 580.) } else { (800., 170., 420.) };
                let ls = k.wrap(&s, 26., pw - 70.);
                let hh = 210. + ls.len() as f32 * 37.;
                let py = if tall { b0 - hh - 40. } else { py };
                sheet(px, py, pw, hh, 32., 0.94);
                let mut z = 34.;
                while k.ttw(k.tr(f.name.0, f.name.1), z) > pw - 50. { z -= 1.; }
                k.ttext(k.tr(f.name.0, f.name.1), px + pw / 2., py + 48., z, mix(rgb(f.col), rgb(DARK), if just == 6 { 0.6 } else { 0.35 }));
                for (i, l) in ls.iter().enumerate() { k.ctext(l, px + pw / 2., py + 100. + i as f32 * 37., 26., rgb(DARK)); }
                k.ctext(&format!("{n} / 7"), px + pw / 2., py + hh - 104., 24., rgb(0x8a6a5a));
                let l = k.tr("To the map", "Ra bản đồ");
                if pbtn(&mut k, px + pw / 2., py + hh - 48., 240., 58., l, rgb(0xa9dcc4)) || is_key_pressed(KeyCode::Enter) { k.go(2); }
            }
            5 => {
                // the name
                val.frame_ = (2.3, 0.30, 0.);
                val.cover(&mut k, if girl { 6 } else { 7 }, girl);
                // typing helpers for Vietnamese send "delete" and the new letter in one moment: keep their order
                let mut wiped = false;
                while let Some(c) = get_char_pressed() { wiped |= c == '\u{8}'; writing = typed(&writing, c); }
                if is_key_pressed(KeyCode::Backspace) && !wiped { writing.pop(); }
                let (px, py, pw, ph) = if tall { (350., b0 - 640., 580., 600.) } else { (640., 90., 560., 540.) };
                sheet(px, py, pw, ph, 34., 0.95);
                k.ttext(k.tr("Choose a name", "Chọn một cái tên"), px + pw / 2., py + 58., 42., rgb(0x7a3f38));
                let (fx, fy, fw, fh) = (px + 60., py + 104., pw - 120., 78.);
                rrect(fx - 3., fy - 3., fw + 6., fh + 6., 20., rgb(0xf5b93a));
                rrect(fx, fy, fw, fh, 18., rgb(0xfffef8));
                let show_ = if writing.is_empty() { k.tr("write here", "viết ở đây").to_string() } else { writing.clone() };
                k.ctext(&show_, px + pw / 2., fy + 38., 38., if writing.is_empty() { al(rgb(DARK), 0.35) } else { rgb(DARK) });
                if (k.t * 1.6).fract() < 0.6 && !k.fingers { let x = px + pw / 2. + if writing.is_empty() { 0. } else { k.tw(&writing, 38.) / 2. + 5. }; rrect(x, fy + 18., 3., 42., 1.5, rgb(0xd9483c)); }
                if k.click && k.m.x > fx && k.m.x < fx + fw && k.m.y > fy && k.m.y < fy + fh && k.fingers {
                    let _ = k.ask(&writing);
                }
                if let Some(s) = k.asked() { writing = clean(&s); }
                for (i, s) in IDEAS[!girl as usize].iter().enumerate() {
                    let x = px + pw / 2. + (i as f32 % 3. - 1.) * 158.;
                    let y = py + 236. + (i / 3) as f32 * 70.;
                    if pbtn(&mut k, x, y, 146., 54., s, if writing == *s { rgb(0xffd46a) } else { rgb(0xf6f0e4) }) { writing = s.to_string(); }
                }
                let s = k.tr("It can be your own name.", "Có thể là tên của chính bạn.");
                k.ctext(s, px + pw / 2., py + ph - 158., 23., rgb(0x8a6a5a));
                let l = k.tr("That is me", "Là mình đây");
                if (pbtn(&mut k, px + pw - 190., py + ph - 72., 290., 72., l, rgb(0xffb8a0)) || is_key_pressed(KeyCode::Enter)) && !k.busy() {
                    set_name(girl, &writing);
                    k.set(if girl { "name_girl" } else { "name_boy" }, name_of(girl));
                    page = 0;
                    k.go(if k.num("done1") > 0 { 2 } else { 3 });
                }
                let l = k.tr("Back", "Quay lại");
                if pbtn(&mut k, px + 114., py + ph - 72., 150., 58., l, rgb(0xf3e6d2)) || is_key_pressed(KeyCode::Escape) { k.go(1); }
            }
            130 => {
                match garden.update(&mut k, girl, &mut val) { 1 => { k.set("done8", 1); sel = 7; k.go(2) } 2 => { sel = 7; k.go(2) } 3 => sett = true, _ => {} }
            }
            122..=127 => {
                let n = (scene - 120) as usize;
                let f = &FLOWERS[n - 1];
                val.enter(n);
                val.frame_ = (1.35, 0.42, 0.25);
                val.chapter(&mut k, &show.w, n, girl);
                let (px, py, pw) = if tall { (350., b0 - 640., 580.) } else { (640., 74., 520.) };
                sheet(px, py, pw, if tall { 610. } else { 556. }, 34., 0.93);
                k.ttext(k.tr(f.name.0, f.name.1), px + pw / 2., py + 50., if n == 7 { 27. } else { 38. }, mix(rgb(f.col), rgb(DARK), if n == 6 { 0.6 } else { 0.35 }));
                let s = k.tr(CHAPTER[n].0, CHAPTER[n].1).replace("{}", name_of(girl));
                for (i, l) in k.wrap(&s, if tall { 28. } else { 26. }, pw - 90.).iter().enumerate() {
                    k.text(l, px + 48., py + 112. + i as f32 * if tall { 39. } else { 37. }, if tall { 28. } else { 26. }, rgb(DARK));
                }
                let l = k.tr("Begin", "Bắt đầu");
                if pbtn(&mut k, px + pw - 170., py + if tall { 552. } else { 488. }, 250., 66., l, rgb(0xffd46a)) || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    k.go(100 + n as i32);
                }
                let l = k.tr("Map", "Bản đồ");
                if pbtn(&mut k, px + 124., py + if tall { 552. } else { 488. }, 150., 56., l, rgb(0xf3e6d2)) || is_key_pressed(KeyCode::Escape) {
                    k.go(2);
                }
            }
            111..=117 => {
                let n = (scene - 110) as usize;
                let was = fin_t;
                fin_t += k.dt * (speed as f32).min(6.);
                let t = fin_t;
                let at = |a: f32| was < a && t >= a;
                let up = 0.22 * ((t - 8.) / 3.).clamp(0., 1.);
                val.frame_ = match n { 3 => (2.7, up, -0.36), 4 => (2.2, up, 0.), 5 => (2.2, up, 0.), _ => (1.75, up, 0.) };
                if at(2.2) { k.play_v(["boom", "boom", "boom", "gust", "light", "bowl", "petal"][n - 1], 0.6); }
                if n == 1 { for a in [5.2, 6.4, 7.6] { if at(a) { k.play_v("boom", 0.55); } } if at(11.8) { k.play_v("trumpet", 0.5); } }
                if n == 7 { show.gather = 1.; show.end = 6. + t; show.w.sit = Some(9. + t); show.w.open = true; show.sat = 9. + t; show.aura = 1.; show.g = 1.; show.msg.1 = 0.; show.big.1 = 0.; show.draw(&mut k, girl, &mut val); } else { val.finale(girl, t, k.dt); val.show(&mut k); }
                if card(&mut k, n, girl, t, if n == 1 { lv.w.sits } else { show.w.sits }, show.w.long) {
                    k.set(&format!("done{n}"), 1);
                    sel = n;
                    just = n;
                    k.go(4);
                }
            }
            _ => {
                let one = place == 1;
                // the test bar lies on the left: the child must not walk there
                let (bx, by) = if tall { (l0, t0 + 330.) } else { (0., 0.) };
                let zone = bar && k.m.x < bx + 200. && k.m.y > by + 146. && k.m.y < by + 520.;
                let m = k.m;
                if zone {
                    k.m = vec2(-900., 0.);
                }
                if !lv.paused && (!k.busy() || k.test.is_some()) {
                    gd.think(&mut k, &lv, &show, one, val.yaw);
                    for _ in 0..speed { if one { lv.update(&mut k, girl, &mut val) } else { show.update(&mut k, girl, if ALL { 1. } else { 0. }, &mut val) } }
                }
                k.m = m;
                let still = if one { lv.end > 0. || lv.see > 0.3 && gd.age > 4. } else { show.end > 0. || show.see > 0.3 && gd.age > 4. || place == 7 && show.w.at_flower() && show.w.sit.is_some() };
                let help = gd.on && !still && !nohud && !lv.paused;
                val.to = if help { gd.goal.and_then(|g| g.at) } else { None };
                if one { lv.draw(&mut k, girl, &mut val) } else { show.draw(&mut k, girl, &mut val) }
                k.draw_parts();
                let fin = if one { lv.end } else { show.end };
                if fin == 0. && !nohud {
                    let (x, sit) = if one { (lv.w.p.x, lv.w.sit.is_some()) } else { (show.w.p.x, show.w.sit.is_some()) };
                    let room = if help { gd.draw(&mut k, &val, x, sit) } else { 0. };
                    if one { lv.hud(&mut k, girl, room) } else { show.hud(&mut k, girl, room) }
                    if k.fingers && k.stick.is_none() && !sit && !lv.paused {
                        // where the left thumb may rest
                        let c = vec2(l0 + 118., b0 - 118.);
                        ell(c.x, c.y, 66., 66., 0., al(WHITE, 0.16));
                        ell(c.x, c.y, 28., 28., 0., al(WHITE, 0.34));
                    } else if let Some((from, now)) = k.stick {
                        let d = (now - from).clamp_length_max(62.);
                        ell(from.x, from.y, 66., 66., 0., al(WHITE, 0.22));
                        ell(from.x + d.x, from.y + d.y, 30., 30., 0., al(WHITE, 0.55));
                    }
                }
                if fin > if place == 7 { 5.5 } else { 4.2 } {
                    k.go(110 + place as i32);
                }
                if lv.paused {
                    k.wipe();
                    draw_rectangle(l0 - 900., t0 - 900., r0 - l0 + 1800., b0 - t0 + 1800., al(rgb(0xfdf9f0), 0.62));
                    sheet(W / 2. - 230., 146., 460., 440., 40., 1.);
                    k.ttext(k.tr("A little break", "Nghỉ một chút"), W / 2., 204., 40., rgb(0x7a3f38));
                    let l = k.tr("Go on", "Chơi tiếp");
                    if pbtn(&mut k, W / 2., 286., 320., 62., l, rgb(0xa9dcc4)) || is_key_pressed(KeyCode::Escape) {
                        lv.paused = false;
                    }
                    let l = k.tr("Settings", "Cài đặt");
                    if pbtn(&mut k, W / 2., 362., 320., 62., l, rgb(0xffd46a)) {
                        sett = true;
                    }
                    let l = k.tr("Start this level again", "Chơi lại từ đầu");
                    if pbtn(&mut k, W / 2., 438., 320., 62., l, rgb(0xf3e6d2)) {
                        k.go(scene);
                    }
                    let l = k.tr("To the map", "Ra bản đồ");
                    if pbtn(&mut k, W / 2., 514., 320., 62., l, rgb(0xcfe0f2)) {
                        k.go(2);
                    }
                } else if fin == 0. && !nohud {
                    let l = "II";
                    if pbtn(&mut k, r0 - if tall { 40. } else { 34. }, t0 + 40., if tall { 58. } else { 44. }, if tall { 58. } else { 44. }, l, rgb(0xf3e6d2)) || is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P) {
                        lv.paused = true;
                    }
                    // the lamp: hints on or off
                    let c = if tall { vec2(r0 - 40., t0 + 108.) } else { vec2(248., 40.) };
                    let q = if tall { 58. } else { 44. };
                    if pbtn(&mut k, c.x, c.y, q, q, "", if gd.on { rgb(0xffe9a8) } else { rgb(0xe6e0d6) }) || is_key_pressed(KeyCode::H) {
                        gd.turn(&mut k);
                        let s = if gd.on { k.tr("Hints on", "Đã bật gợi ý") } else { k.tr("Hints off", "Đã tắt gợi ý") };
                        if one { lv.big = (s.into(), 2.) } else { show.big = (s.into(), 2.) }
                    }
                    let f = q / 44.;
                    ell(c.x, c.y - 3. * f, 9. * f, 9. * f, 0., if gd.on { rgb(0xf5a623) } else { rgb(0xa79f94) });
                    rrect(c.x - 4.5 * f, c.y + 5. * f, 9. * f, 7. * f, 2.5 * f, rgb(DARK));
                    if !gd.on { ribbon(&[c + vec2(-11., 11.) * f, c + vec2(11., -12.) * f], 2.2, 2.2, rgb(0xd9483c)); }
                    if ALL {
                        let l = if bar { k.tr("Hide", "Ẩn") } else { k.tr("Test", "Thử") };
                        if pbtn(&mut k, bx + if bar { 122. } else { 60. }, by + if bar { 407. } else { 172. }, if bar { 128. } else { 84. }, 40., l, rgb(0xe6dcf6)) || is_key_pressed(KeyCode::T) {
                            bar = !bar;
                        }
                    }
                    if bar {
                        for i in 1..=7usize {
                            let y = 172. + (i as f32 - 1.) * 47.;
                            let f = &FLOWERS[i - 1];
                            let key = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5, KeyCode::Key6, KeyCode::Key7][i - 1];
                            if pbtn(&mut k, bx + 32., by + y, 42., 41., &i.to_string(), mix(rgb(f.col), WHITE, if i == place { 0.15 } else { 0.62 })) || is_key_pressed(key) {
                                place = i;
                                k.go(100 + i as i32);
                            }
                        }
                        let auto = if one { lv.auto } else { show.auto };
                        let next = if one { (0..4).find(|i| !lv.w.petals[*i]) } else { (0..show.w.petals.len()).find(|i| !show.w.petals[*i]) };
                        let l = [if auto { k.tr("Stop", "Dừng lại") } else { k.tr("Plays itself", "Tự chơi") }, k.tr("Do one task", "Xong một việc"), k.tr("Walk ahead", "Đi tới trước"), k.tr("To the flower", "Đến bông hoa"), k.tr("See the end", "Xem kết thúc")];
                        for (i, s) in l.into_iter().enumerate() {
                            if pbtn(&mut k, bx + 122., by + 172. + i as f32 * 47., 128., 40., s, if i == 0 && auto { rgb(0xffd46a) } else { rgb(0xf6f0e4) }) {
                                let far = |x: f32, l: f32| if x + 620. > l - 200. { 330. } else { x + 620. };
                                match i {
                                    0 => if one { lv.auto = !auto } else { show.auto = !auto },
                                    1 => if let Some(q) = next { if one { lv.solve(q) } else { show.w.solve(q) } },
                                    2 => if one { let x = far(lv.w.p.x, LEN); lv.place(x) } else { let x = far(show.w.p.x, valley::lands::LEN[place]); show.place(x) },
                                    3 => {
                                        if one { (0..4).for_each(|q| lv.solve(q)); lv.place(FLOWER - 90.) } else { (0..show.w.petals.len()).for_each(|q| show.w.solve(q)); show.place(valley::lands::FLOWER[place] - 90.) }
                                    }
                                    _ => k.go(110 + place as i32),
                                }
                            }
                        }
                    }
                }
            }
        }
        if let Some(s) = k.end().await {
            gd.place();
            if ALL && std::env::var("TRACE").is_ok() { eprintln!("SCENE {s} at {:.0}", k.t); }
            if (101..=107).contains(&s) {
                lv = Level::new();
                place = (s - 100) as usize;
                sel = place - 1;
                if place > 1 {
                    show = Show::new(place);
                }
            }
            if ALL && std::env::var("AUTO").is_ok() { lv.auto = true; show.auto = true; garden.auto = true; }
            fin_t = 0.;
            val.film = 0.;
            if s == 117 && !show.w.open { (0..show.w.petals.len()).for_each(|q| show.w.solve(q)); show.place(valley::lands::FLOWER[7] - 90.); }
            let want = if s == 130 { 7 } else if s <= 3 || s == 5 { 0 } else if (122..=127).contains(&s) { (s - 120) as usize } else if (101..=107).contains(&s) { (s - 100) as usize } else { loaded };
            if want != loaded && k.test.is_none() {
                // one white page while the instruments are tuned
                clear_background(rgb(0xfdf9f0));
                set_default_camera();
                next_frame().await;
                k.band(want).await;
                loaded = want;
            }
            if s <= 5 || s == 130 { val.enter(7); val.s.first = true; }
            if s == 130 { garden = Garden::new(); garden.auto = ALL && std::env::var("AUTO").is_ok();
                if let Some(t) = env("GT").filter(|_| ALL) { while garden.w.t < t { garden.w.step(&Hands { hold: true, ..Default::default() }); } garden.w.ev.clear(); } }
            if s == 5 { writing = name_of(girl).to_string(); }
            if (122..=127).contains(&s) { show = Show::new((s - 120) as usize); show.auto = ALL && std::env::var("AUTO").is_ok(); val.s.first = true; }
            if (101..=107).contains(&s) {
                val.enter(place);
                lv.w.solid = if place == 1 { val.solid.clone() } else { vec![] };
                show.w.solid = val.solid.clone();
            }
            scene = s;
        }
        if k.pick != heard.0 { heard = (k.pick, 0.6); }
        if heard.1 > 0. {
            heard.1 -= k.dt;
            if heard.1 <= 0. { k.band(loaded).await; }
        }
        if k.quit {
            break;
        }
    }
}
