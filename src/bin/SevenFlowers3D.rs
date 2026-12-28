#![windows_subsystem = "windows"]
//! THE VALLEY OF SEVEN FLOWERS in three dimensions.
use macroquad::prelude::*;
use valley::art::*;
use valley::earth_sim::*;
use valley::hud::*;
use valley::kit::*;
use valley::lands::{boat, Land, E, ELDER, ENOUGH, GUIDE as _, HEAVY, HINTS, PETAL, TASKS as LTASKS};
use valley::synth;
use valley::valley::{hint, Valley, U};
use valley::words::*;

const VERSION: &str = "3D 1.0";
/// The test version: every map is open, with a small bar of helpers.
const ALL: bool = cfg!(feature = "all");
type T2 = (&'static str, &'static str);
const INTRO: [T2; 5] = [
    ("There is a valley with seven flowers. When they were open, people laughed easily and slept well.", "Có một thung lũng với bảy bông hoa. Khi hoa còn nở, người ta dễ cười và ngủ rất ngon."),
    ("Then everybody became busy. Nobody had time to look at a flower. One after another, they closed.", "Rồi ai cũng bận rộn. Chẳng ai có thời gian ngắm một bông hoa. Từng bông, từng bông khép lại."),
    ("{} is ten years old and is never tired. That is what {} says.", "{} mười tuổi và không bao giờ biết mệt. Đó là {} tự nói thế."),
    ("{}: Granny, I will open all seven. Today!", "{}: Bà ơi, cháu sẽ mở cả bảy bông. Ngay hôm nay!"),
    ("Granny: Good. Then we begin with sitting down.", "Bà: Tốt lắm. Vậy mình bắt đầu bằng việc ngồi xuống."),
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
    k.pads = BTN.iter().map(|b| (b.0, b.1 + 8.)).collect();
    if let Some(p) = k.tap {
        let b = (0..3).find(|b| p.distance(BTN[*b].0) < BTN[*b].1 + 8.);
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
        let over = (0..3).find(|b| k.m.distance(BTN[*b].0) < BTN[*b].1 + 4.);
        if let Some(b) = over {
            if k.click {
                match b { 0 => i.sit = true, 1 => i.act = true, _ => i.jump = true }
            }
        } else if k.m.y > 90. && k.m.y < H - hands_off && !(hands_off > 0. && k.m.x < 220.) {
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
    let up = 1. - sit;
    k.vol("m0", 0.55 * (0.4 + 0.6 * far) * (1. - 0.75 * sit));
    k.vol("m1", 0.95 * up * far);
    k.vol("m2", if done > 0. { 0.8 * up * far } else { 0. });
    k.vol("m3", if done >= 0.49 { 0.85 * up * far } else { 0. });
    k.vol("m4", if done >= 0.66 { 0.7 * up * far } else { 0. });
    k.vol("flute", sit * if near_music { 1.0 } else { 0.85 });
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
        let me = NAMES[!girl as usize];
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
                            self.say(k.tr("Four seconds. Enough for people in a hurry. Stay longer, if you like…", "Bốn giây. Đủ cho người đang vội. Muốn thì cứ ngồi thêm…"), 4.);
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
        let deep = if last { 0. } else { smooth(5.4, 6.8, sat) };
        self.see += (deep - self.see) * (dt * 3.).min(1.);
        // the view comes near while the light rises, then opens
        let close = if sit { smooth(0.1, 1.6, sat) * (1. - deep) } else { 0. };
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
        if self.sat > 3. && self.sat - dt <= 3. && sit {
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
            val.text(k, val.tag(x), &scramble(&format!("E · {s}"), w.mind, w.t), 22., 1.);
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
        scribbles(w.mind, w.t);
    }
    fn hud(&mut self, k: &mut K, girl: bool) {
        let w = &self.w;
        let done = w.petals.iter().filter(|p| **p).count();
        let num = [format!("{}/8", w.cleaned()), String::new(), format!("{}/5", w.trees()), format!("{}/3", w.round)];
        let tasks = (0..4).map(|i| (format!("{} {}", k.tr(TASKS[i].0, TASKS[i].1), if w.petals[i] { "" } else { &num[i] }).trim().to_string(), w.petals[i])).collect();
        let s = if w.over { k.tr("The head is empty. Press S and sit for a few seconds.", "Đầu óc cạn rồi. Bấm S và ngồi vài giây.") } else if done > 3 { k.tr("All four petals are awake. Go to the red flower and sit with it.", "Bốn cánh đã thức. Đến bên bông hoa đỏ và ngồi với nó.") } else if self.taught < 9. { k.tr("W A D or arrows: walk. S: sit. E: do something. Space: jump. The mouse works, too.", "W A D hoặc mũi tên: đi. S: ngồi. E: làm. Phím cách: nhảy. Dùng chuột cũng được.") } else if self.taught < 24. && !self.first_sit { k.tr("Try it here, beside Granny: press S and stay for four seconds.", "Thử ngay đây, bên cạnh bà: bấm S và ngồi yên bốn giây.") } else { "" };
        let hint = if self.end == 0. && self.see < 0.3 { s.to_string() } else { String::new() };
        Hud { body: w.body, mind: w.mind, gauge: self.gauge, sitting: w.sit.is_some(), tasks, col: 0xe2574c, msg: &self.msg, child: NAMES[!girl as usize], girl, guide: k.tr("Granny", "Bà"), hint, big: &self.big, gauges: true }.draw(k);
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
        let me = NAMES[!girl as usize];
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
                            self.msg = (k.tr("Four seconds. Stay longer, and look…", "Bốn giây. Ngồi thêm chút nữa, rồi nhìn xem…").into(), 3.);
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
        let deep = if last { if n == 7 { smooth(8., 14., sat) } else { 0. } } else { smooth(4.6, 6., sat) };
        self.see += (if last { 0. } else { deep } - self.see) * (dt * 3.).min(1.);
        let close = if sit { smooth(0.1, 1.6, sat) * (1. - deep) } else { 0. };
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
        if self.sat > 3. && self.sat - dt <= 3. && sit {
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
            let c = vec2(640., 560.);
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
            val.text(k, val.tag(o.x), &scramble(&format!("E · {}", tt(k, o.say)), w.mind, w.t), 22., 1.);
        }
        if n == 5 {
            for j in 0..2 {
                if w.round < 4 && (ELDER[j] - w.p.x).abs() < 900. {
                    val.text(k, valley::valley::at(5, ELDER[j] + if j == 0 { 60. } else { -60. }, -80.) + vec3(0., 2.4 + 0.1 * (k.t * 3. + j as f32).sin(), 0.), "!!!", 24., 0.8);
                }
            }
        }
        scribbles(w.mind, w.t);
    }
    pub fn hud(&mut self, k: &mut K, girl: bool, bar: bool) {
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
            k.tr("The head is empty. Press S and sit for a few seconds.", "Đầu óc cạn rồi. Bấm S và ngồi vài giây.").into()
        } else if w.fold.is_some() {
            k.tr("Press E when the red light is in the green middle. Three times.", "Bấm E khi đốm đỏ ở giữa vùng xanh. Ba lần.").into()
        } else if w.warning() && w.on_bridge() && !w.sit.is_some() {
            k.tr("The wind is coming. Press S and sit.", "Gió sắp đến. Bấm S và ngồi xuống.").into()
        } else if n == 7 && w.at_flower() && w.sit.is_some() {
            let s = w.sit.unwrap();
            if s > ENOUGH && s < 24. { k.tr("Stay as long as you like. Get up when you like.", "Ngồi bao lâu cũng được. Muốn dậy lúc nào thì dậy.").into() } else { String::new() }
        } else if w.all() {
            if n == 7 { k.tr("Go to the last flower and sit down with everybody.", "Đến bên bông hoa cuối cùng và ngồi xuống cùng mọi người.").into() } else { format!("{} {}.", k.tr("Everything is well. Go and sit with", "Mọi việc đã ổn. Đến ngồi bên"), k.tr(f.name.0, f.name.1).to_lowercase()) }
        } else if n == 5 && w.msg == 1 && w.sit.is_none() {
            k.tr("This word is heavy. Sit down with it first.", "Lời này nặng quá. Hãy ngồi xuống với nó trước đã.").into()
        } else if self.taught < 14. {
            [("", ""), ("", ""),
             ("Take paper, make a lantern at the table, hang it on a house.", "Lấy giấy, làm đèn ở bàn, rồi treo lên một ngôi nhà."),
             ("Jump from boat to boat. If you fall in, just swim.", "Nhảy từ thuyền này sang thuyền kia. Rơi xuống nước thì cứ bơi."),
             ("Boards for the bridge, chimes for the wind, a hand for the others.", "Ván cho cây cầu, chuông cho gió, bàn tay cho mọi người."),
             ("Take the message from the village under the blue arrow.", "Nhận lời nhắn ở ngôi làng có mũi tên xanh."),
             ("Walk to the first old story and sit down beside it.", "Đi đến câu chuyện cũ đầu tiên và ngồi xuống bên nó."),
             ("Walk through the garden. Sit beside a flower for a moment.", "Dạo trong vườn. Ngồi bên một bông hoa một lát.")][n].tr(k)
        } else {
            String::new()
        };
        let quiet = n == 7 && w.at_flower() && w.sit.map(|s| s > 7.).unwrap_or(false);
        if quiet {
            if !hint.is_empty() {
                label(k, &hint, W / 2., 668., 23., 0.95);
            }
            return;
        }
        Hud {
            body: w.body, mind: w.mind, gauge: self.gauge, sitting: w.sit.is_some(), tasks, col: f.col, msg: &self.msg, child: NAMES[!girl as usize], girl,
            guide: tt(k, GUIDES[n]), hint: if self.end > 0. || self.see > 0.3 && !w.over || bar { String::new() } else { hint }, big: &self.big, gauges: n != 7,
        }
        .draw(k);
    }
}
trait Tr {
    fn tr(self, k: &K) -> String;
}
impl Tr for T2 {
    fn tr(self, k: &K) -> String {
        tt(k, self).into()
    }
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
fn map(k: &mut K, sel: usize, done: [bool; 7]) -> (usize, bool) {
    let _ = &k;
    draw_rectangle(-900., -300., 3200., 1400., al(rgb(0xfaf0dc), 0.46));
    let pts = [(130., 480.), (320., 366.), (500., 486.), (650., 330.), (840., 452.), (1000., 318.), (1140., 176.)].map(|p| vec2(p.0, p.1));
    // path as stitches
    for i in 0..6 {
        let (a, b) = (pts[i], pts[i + 1]);
        for j in 1..12 {
            let f = j as f32 / 12.;
            let p = a.lerp(b, f) + vec2(0., (f * 3.1416).sin() * if i % 2 == 0 { -26. } else { 26. });
            ell(p.x, p.y, 6., 3.4, (b - a).y.atan2((b - a).x), al(rgb(0x8c6a4a), 0.65));
        }
    }
    k.ttext(k.tr("The Valley of Seven Flowers", "Thung Lũng Bảy Bông Hoa"), 600., 70., 46., rgb(0x7a3f38));
    let mut sel = sel;
    let mut go = false;
    for (i, f) in FLOWERS.iter().enumerate() {
        let p = pts[i];
        let r = [50., 50., 52., 54., 56., 50., 82.][i];
        let hot = k.m.distance(p) < r + 10.;
        if hot {
            if k.click {
                go = ALL || i == 0 || done[i - 1];
                k.play_v("pop", 0.4);
            }
            sel = i;
        }
        let open = ALL || i == 0 || done[i - 1];
        glow(p.x, p.y, r * 2.1, r * 2.1, al(rgb(0xfff6d8), if sel == i { 0.95 } else { 0.4 }));
        flower(p, r * if sel == i { 1.08 } else { 1. }, f.n, f.col, if done[i] { 1. } else if open { 0.34 } else { 0. }, if done[i] { 1. } else { 0.55 }, (k.t * 0.25 + i as f32).sin() * 0.1);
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
    let f = &FLOWERS[sel];
    sheet(330., 604., 700., 96., 24., 1.);
    let head = format!("{} · {}", k.tr(f.name.0, f.name.1), k.tr(f.place.0, f.place.1));
    k.ctext(&head, 680., 632., 27., mix(rgb(f.col), rgb(DARK), 0.4));
    let about = k.tr(f.about.0, f.about.1);
    let mut z = 22.;
    while k.tw(about, z) > 660. {
        z -= 0.5;
    }
    k.ctext(about, 680., 668., z, rgb(DARK));
    let can = ALL || sel == 0 || done[sel - 1];
    let l = if can { k.tr("Go!", "Đi thôi!") } else { k.tr("Still asleep", "Còn đang ngủ") };
    if pbtn(k, 1150., 654., 190., 60., l, if can { rgb(0xffb8a0) } else { rgb(0xded6ca) }) && can || can && is_key_pressed(KeyCode::Enter) {
        go = true;
    }
    (sel, go)
}
/// what remains of a place: a few words, and the way back to the map
fn card(k: &mut K, n: usize, girl: bool, t: f32, sits: u32, long: f32) -> bool {
    let me = NAMES[!girl as usize];
    let mut say = |a: f32, b: f32, s: &str| {
        if t > a && t < b {
            label(k, s, W / 2. - 60., 78., 30., ((t - a) * 3.).min(1.) * ((b - t) * 3.).min(1.));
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
    sheet(836., 46., 410., h, 28., a * 0.96);
    let mut y = 88.;
    for l in &head {
        let mut z = 34.;
        while k.ttw(l, z) > 370. {
            z -= 1.;
        }
        k.ttext(l, 1041., y, z, al(mix(rgb(f.col), rgb(DARK), if n == 6 { 0.65 } else { 0.35 }), a));
        y += 40.;
    }
    y += 8.;
    for l in &l1 {
        k.ctext(l, 1041., y, 23., al(rgb(DARK), a));
        y += 31.;
    }
    y += 10.;
    for l in &l2 {
        k.ctext(l, 1041., y, 21., al(rgb(0x8a6a5a), a));
        y += 28.;
    }
    let l = k.tr("To the map", "Ra bản đồ");
    pbtn(k, 1041., 46. + h - 48., 220., 54., l, rgb(0xa9dcc4)) || is_key_pressed(KeyCode::Enter)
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
        match scene {
            0 => {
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
                for (d, c) in [(5., al(rgb(0x5a3a34), 0.25)), (0., rgb(0xfffaf0))] {
                    k.ttext(a, W / 2., 78. + d, 54., c);
                }
                for (d, c) in [(6., al(rgb(0x5a3a34), 0.3)), (0., rgb(0xd9483c))] {
                    k.ttext(b, W / 2., 162. + d, 84., c);
                }
                label(&k, k.tr("A story for people who are always busy", "Câu chuyện cho những người lúc nào cũng bận"), W / 2., 236., 24., 1.);
                let l = k.tr("Open the book", "Mở sách");
                if pbtn(&mut k, W / 2., 306., 280., 70., l, rgb(0xffd46a)) || is_key_pressed(KeyCode::Enter) {
                    k.go(if ALL || k.num("done1") > 0 { 2 } else { 1 });
                }
                let l = k.tr("Quit", "Thoát");
                if pbtn(&mut k, 92., 46., 130., 46., l, rgb(0xf3e6d2)) {
                    k.leave();
                }
                languages(&mut k, W / 2., 380.);
                k.text(&format!("{} {VERSION}{}", k.tr("Version", "Phiên bản"), if ALL { k.tr(" · test: every map is open", " · bản thử: mở hết các bản đồ") } else { "" }), 24., 700., 17., al(WHITE, 0.95));
                let l = if k.sound_on { k.tr("Sound on", "Có tiếng") } else { k.tr("Sound off", "Tắt tiếng") };
                if pbtn(&mut k, W - 96., 46., 150., 46., l, rgb(0xa9dcc4)) {
                    k.toggle_sound();
                }
            }
            1 => {
                val.cover(&mut k, 1, girl);
                k.ttext(k.tr("Who are you today?", "Hôm nay bạn là ai?"), W / 2., 104., 54., rgb(0x7a3f38));
                val.pick = None;
                for g in [true, false] {
                    let x = if g { 440. } else { 840. };
                    let hot = (k.m.x - x).abs() < 150. && (k.m.y - 390.).abs() < 200. && !k.busy();
                    let y = if hot { -4. } else { 0. };
                    if hot { val.pick = Some(g); }
                    sheet(x - 90., 586. + y, 180., 66., 26., if hot { 1. } else { 0.85 });
                    k.ttext(NAMES[!g as usize], x, 618. + y, 42., if g { rgb(0xd9483c) } else { rgb(0x337a99) });
                    if hot && k.click {
                        k.click = false;
                        girl = g;
                        k.set("child", if g { "girl" } else { "boy" });
                        k.play_v("n2", 0.5);
                        page = 0;
                        k.go(3);
                    }
                }
                let l = k.tr("Back", "Quay lại");
                if pbtn(&mut k, 92., 46., 130., 46., l, rgb(0xf3e6d2)) || is_key_pressed(KeyCode::Escape) {
                    k.go(0);
                }
            }
            2 => {
                val.cover(&mut k, 2, girl);
                let done = std::array::from_fn(|i| k.num(["done1", "done2", "done3", "done4", "done5", "done6", "done7"][i]) > 0);
                let (s, go) = map(&mut k, sel, done);
                sel = s;
                if go {
                    place = sel + 1;
                    k.go(if place == 1 { 101 } else { 120 + place as i32 });
                }
                let l = k.tr("Back", "Quay lại");
                if pbtn(&mut k, 92., 46., 130., 46., l, rgb(0xf3e6d2)) || is_key_pressed(KeyCode::Escape) {
                    k.go(0);
                }
                let l = k.tr("Change child", "Đổi nhân vật");
                if pbtn(&mut k, 124., 660., 190., 50., l, rgb(0xf9d9c4)) {
                    k.go(1);
                }
            }
            3 => {
                val.cover(&mut k, 10 + page as i32, girl);
                sheet(668., 96., 520., 500., 34., 0.93);
                let s = k.tr(INTRO[page].0, INTRO[page].1).replace("{}", NAMES[!girl as usize]);
                let ls = k.wrap(&s, 32., 430.);
                let y0 = 300. - ls.len() as f32 * 23.;
                for (i, l) in ls.iter().enumerate() {
                    k.text(l, 716., y0 + i as f32 * 46., 32., rgb(DARK));
                }
                k.ctext(&format!("{} / 5", page + 1), 928., 578., 17., al(rgb(DARK), 0.5));
                let l = if page == 4 { k.tr("Begin", "Bắt đầu") } else { k.tr("Turn the page", "Lật trang") };
                if pbtn(&mut k, 980., 528., 250., 62., l, rgb(0xffd46a)) || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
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
                    if pbtn(&mut k, 764., 528., 130., 50., l, rgb(0xf3e6d2)) {
                        page -= 1;
                        k.ui_t = 9.;
                    }
                }
            }
            122..=127 => {
                let n = (scene - 120) as usize;
                let f = &FLOWERS[n - 1];
                val.enter(n);
                val.chapter(&mut k, &show.w, n, girl);
                sheet(640., 74., 520., 556., 34., 0.93);
                k.ttext(k.tr(f.name.0, f.name.1), 900., 124., if n == 7 { 27. } else { 38. }, mix(rgb(f.col), rgb(DARK), if n == 6 { 0.6 } else { 0.35 }));
                let s = k.tr(CHAPTER[n].0, CHAPTER[n].1).replace("{}", NAMES[!girl as usize]);
                for (i, l) in k.wrap(&s, 26., 430.).iter().enumerate() {
                    k.text(l, 688., 186. + i as f32 * 37., 26., rgb(DARK));
                }
                let l = k.tr("Begin", "Bắt đầu");
                if pbtn(&mut k, 990., 562., 230., 58., l, rgb(0xffd46a)) || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    k.go(100 + n as i32);
                }
                let l = k.tr("Map", "Bản đồ");
                if pbtn(&mut k, 770., 562., 150., 50., l, rgb(0xf3e6d2)) || is_key_pressed(KeyCode::Escape) {
                    k.go(2);
                }
            }
            111..=117 => {
                let n = (scene - 110) as usize;
                let was = fin_t;
                fin_t += k.dt;
                let t = fin_t;
                let at = |a: f32| was < a && t >= a;
                if at(2.2) { k.play_v(["boom", "boom", "boom", "gust", "light", "bowl", "petal"][n - 1], 0.6); }
                if n == 1 { for a in [5.2, 6.4, 7.6] { if at(a) { k.play_v("boom", 0.55); } } if at(11.8) { k.play_v("trumpet", 0.5); } }
                if n == 7 { show.gather = 1.; show.end = 6. + t; show.w.sit = Some(9. + t); show.w.open = true; show.sat = 9. + t; show.aura = 1.; show.g = 1.; show.msg.1 = 0.; show.big.1 = 0.; show.draw(&mut k, girl, &mut val); } else { val.finale(girl, t, k.dt); val.show(&mut k); }
                if card(&mut k, n, girl, t, if n == 1 { lv.w.sits } else { show.w.sits }, show.w.long) {
                    k.set(&format!("done{n}"), 1);
                    sel = n.min(6);
                    k.go(2);
                }
            }
            _ => {
                let one = place == 1;
                // the test bar lies on the left: the child must not walk there
                let zone = bar && k.m.x < 200. && k.m.y > 146. && k.m.y < 520.;
                let m = k.m;
                if zone {
                    k.m = vec2(-900., 0.);
                }
                if !lv.paused && (!k.busy() || k.test.is_some()) {
                    if one { lv.update(&mut k, girl, &mut val) } else { show.update(&mut k, girl, if ALL { 1. } else { 0. }, &mut val) }
                }
                k.m = m;
                if one { lv.draw(&mut k, girl, &mut val) } else { show.draw(&mut k, girl, &mut val) }
                k.draw_parts();
                let fin = if one { lv.end } else { show.end };
                if fin == 0. && !nohud {
                    if one { lv.hud(&mut k, girl) } else { show.hud(&mut k, girl, false) }
                }
                if fin > if place == 7 { 5.5 } else { 4.2 } {
                    k.go(110 + place as i32);
                }
                if lv.paused {
                    k.wipe();
                    draw_rectangle(0., 0., W, H, al(rgb(0xfdf9f0), 0.62));
                    sheet(W / 2. - 230., 96., 460., 566., 40., 1.);
                    k.ttext(k.tr("A little break", "Nghỉ một chút"), W / 2., 148., 40., rgb(0x7a3f38));
                    let l = k.tr("Go on", "Chơi tiếp");
                    if pbtn(&mut k, W / 2., 220., 300., 56., l, rgb(0xa9dcc4)) || is_key_pressed(KeyCode::Escape) {
                        lv.paused = false;
                    }
                    let l = k.tr("Start this level again", "Chơi lại từ đầu");
                    if pbtn(&mut k, W / 2., 290., 300., 56., l, rgb(0xffd46a)) {
                        k.go(scene);
                    }
                    let l = k.tr("To the map", "Ra bản đồ");
                    if pbtn(&mut k, W / 2., 360., 300., 56., l, rgb(0xcfe0f2)) {
                        k.go(2);
                    }
                    languages(&mut k, W / 2., 434.);
                    for i in 0..2 {
                        let y = 510. + i as f32 * 62.;
                        k.text(if i == 0 { k.tr("Music", "Nhạc") } else { k.tr("Sounds", "Âm thanh") }, W / 2. - 206., y + 7., 23., rgb(DARK));
                        for (x, d, s) in [(-46., -1, "–"), (176., 1, "+")] {
                            if pbtn(&mut k, W / 2. + x, y, 48., 46., s, rgb(0xf3e6d2)) {
                                k.loud[i] = (k.loud[i] + d).clamp(0, 5);
                                let v = k.loud[i];
                                k.set(["music", "noise"][i], v);
                                k.play_v("n2", 0.4);
                            }
                        }
                        for j in 0..5 {
                            ell(W / 2. + 4. + j as f32 * 30., y, 9., 9., 0., if j < k.loud[i] { rgb(0xf5b93a) } else { rgb(0xded4c6) });
                        }
                    }
                } else if fin == 0. && !nohud {
                    let l = "II";
                    if pbtn(&mut k, W - 34., 40., 44., 44., l, rgb(0xf3e6d2)) || is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P) {
                        lv.paused = true;
                    }
                    if ALL {
                        let l = if bar { k.tr("Hide", "Ẩn") } else { k.tr("Test", "Thử") };
                        if pbtn(&mut k, if bar { 122. } else { 60. }, if bar { 407. } else { 172. }, if bar { 128. } else { 84. }, 40., l, rgb(0xe6dcf6)) || is_key_pressed(KeyCode::T) {
                            bar = !bar;
                        }
                    }
                    if bar {
                        for i in 1..=7usize {
                            let y = 172. + (i as f32 - 1.) * 47.;
                            let f = &FLOWERS[i - 1];
                            let key = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5, KeyCode::Key6, KeyCode::Key7][i - 1];
                            if pbtn(&mut k, 32., y, 42., 41., &i.to_string(), mix(rgb(f.col), WHITE, if i == place { 0.15 } else { 0.62 })) || is_key_pressed(key) {
                                place = i;
                                k.go(100 + i as i32);
                            }
                        }
                        let auto = if one { lv.auto } else { show.auto };
                        let next = if one { (0..4).find(|i| !lv.w.petals[*i]) } else { (0..show.w.petals.len()).find(|i| !show.w.petals[*i]) };
                        let l = [if auto { k.tr("Stop", "Dừng lại") } else { k.tr("Plays itself", "Tự chơi") }, k.tr("Do one task", "Xong một việc"), k.tr("Walk ahead", "Đi tới trước"), k.tr("To the flower", "Đến bông hoa"), k.tr("See the end", "Xem kết thúc")];
                        for (i, s) in l.into_iter().enumerate() {
                            if pbtn(&mut k, 122., 172. + i as f32 * 47., 128., 40., s, if i == 0 && auto { rgb(0xffd46a) } else { rgb(0xf6f0e4) }) {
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
            if (101..=107).contains(&s) {
                lv = Level::new();
                place = (s - 100) as usize;
                sel = place - 1;
                if place > 1 {
                    show = Show::new(place);
                }
            }
            fin_t = 0.;
            val.film = 0.;
            if s == 117 && !show.w.open { (0..show.w.petals.len()).for_each(|q| show.w.solve(q)); show.place(valley::lands::FLOWER[7] - 90.); }
            let want = if s <= 3 { 0 } else if (122..=127).contains(&s) { (s - 120) as usize } else if (101..=107).contains(&s) { (s - 100) as usize } else { loaded };
            if want != loaded && k.test.is_none() {
                // one white page while the instruments are tuned
                clear_background(rgb(0xfdf9f0));
                set_default_camera();
                next_frame().await;
                k.band(want).await;
                loaded = want;
            }
            if s <= 3 { val.enter(7); }
            if (122..=127).contains(&s) { show = Show::new((s - 120) as usize); val.s.first = true; }
            if (101..=107).contains(&s) {
                val.enter(place);
                lv.w.solid = if place == 1 { val.solid.clone() } else { vec![] };
                show.w.solid = val.solid.clone();
            }
            scene = s;
        }
        if k.quit {
            break;
        }
    }
}
