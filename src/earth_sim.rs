//! Level 1, the earth: rules of the world. Two kinds of strength: body and mind.
//! Doing things makes you tired. Sitting still brings you back, and shows what is under the ground.
use macroquad::prelude::{vec2, Vec2};
pub const DT: f32 = 1. / 60.;
pub const SPEED: f32 = 150.;
/// The path winds through the valley: this is how far to the side it runs at x. Everything to do lies on it.
pub fn side(n: usize, x: f32) -> f32 {
    let s = |a: f32, b: f32| { let t = ((x - a) / (b - a)).clamp(0., 1.); t * t * (3. - 2. * t) };
    let wave = 190. * (x * 0.0031 + n as f32 * 1.7).sin() + 80. * (x * 0.0083 + n as f32).sin();
    let keep = match n {
        1 => 1. - s(4950., 5350.),
        2 => (0.55) * (1. - s(3900., 4250.)),
        3 => (1. - s(300., 520.)) + s(4200., 4500.) * 0.3,
        4 => (1. - s(850., 1180.)) + s(3150., 3700.) * (1. - s(3800., 4080.)),
        5 => 1. - s(2050., 2320.) * (1. - s(2480., 2750.)),
        6 => 0.42 * [1150f32, 1800., 2450., 3100., 3780.].iter().map(|d| ((x - d).abs() / 260.).min(1.)).fold(1., |a: f32, b| a.min(b * b * (3. - 2. * b))) * (1. - s(3800., 4000.)),
        _ => 1. - s(2850., 3150.),
    };
    wave * keep
}
/// how far one can walk to the side
pub fn room(n: usize, x: f32) -> (f32, f32) {
    match n {
        3 if x > 500. && x < 4200. => (-14., 34.),
        4 if x > 1230. && x < 3070. => (-24., 24.),
        2 => (-300., 300.),
        6 => (side(n, x) - 95., side(n, x) + 95.),
        _ => (-430., 430.),
    }
}

pub const LEN: f32 = 5700.;
pub const GRANNY: f32 = 250.;
pub const CART: f32 = 1290.;
pub const HORN: f32 = 1890.;
pub const TREES: [f32; 4] = [560., 2060., 3170., 4400.];
pub const CRACKS: [f32; 5] = [2240., 2430., 2620., 2810., 3000.];
/// The spring is under this crack.
pub const WATER: usize = 3;
pub const SOIL: [f32; 5] = [3440., 3630., 3810., 3990., 4170.];
pub const DRUM: f32 = 4600.;
pub const STONES: [f32; 4] = [4740., 4850., 4960., 5070.];
/// Bamboo that sings in the wind: sitting here helps the mind twice as fast.
pub const BAMBOO: [f32; 3] = [350., 2130., 4480.];
pub const FLOWER: f32 = 5400.;
pub const QUICK: f32 = 4.;
pub const DEEP: f32 = 8.;
pub const SEE: f32 = 2.6;
pub const RUBBISH: [(f32, f32); 8] = [(740., 0.), (880., 128.), (1010., 0.), (1150., 0.), (1420., 0.), (1540., 128.), (1660., 0.), (1770., 0.)];
const TANGLES: [f32; 9] = [1100., 1600., 2000., 2520., 2900., 3560., 3900., 4300., 4800.];

fn bump(x: f32, c: f32, w: f32) -> f32 {
    let d = ((x - c) / w).abs();
    if d < 1. { 0.5 + 0.5 * (d * std::f32::consts::PI).cos() } else { 0. }
}
pub fn ground(x: f32) -> f32 {
    556. + (x * 0.0041).sin() * 12. + (x * 0.0017 + 1.).sin() * 12. - bump(x, 960., 330.) * 44. + bump(x, 2620., 560.) * 34. - bump(x, 3810., 640.) * 170. - bump(x, FLOWER, 330.) * 46.
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What {
    Granny,
    Eat(usize),
    Horn,
    Dig(usize),
    Spring,
    Plant(usize),
    Water(usize),
    Drum,
    Stone(usize),
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ev {
    Pick(Vec2),
    Full,
    Bin(usize),
    Eaten,
    HornOff,
    Dug(usize, bool),
    Drink,
    Planted(usize),
    Watered(usize),
    NoWater,
    Petal(usize),
    Note(usize),
    Wrong,
    RoundDone,
    Tangled,
    Free(Vec2),
    Quick,
    Deep,
    Nap,
    TooMuch,
    TooTired,
    Jump,
    Granny,
    Bloom,
}
#[derive(Clone, Copy)]
pub struct Rub {
    pub x: f32,
    pub z: f32,
    /// 0 lying there, 1 in the basket, 2 gone
    pub st: u8,
}
#[derive(Clone, Copy)]
pub struct Tangle {
    pub p: Vec2,
    pub z: f32,
    pub home: f32,
    /// 0 free, 1 on you, 2 turned into a butterfly
    pub st: u8,
    pub t: f32,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Song {
    Idle,
    Show(f32),
    You(usize),
}
#[derive(Clone, Copy, Default)]
pub struct In {
    pub dir: f32,
    /// to the side
    pub dz: f32,
    pub jump: bool,
    pub act: bool,
    pub sit: bool,
    /// a stone that was clicked with the mouse
    pub stone: Option<usize>,
}
impl In {
    pub fn moves(&self) -> bool {
        self.dir != 0. || self.dz != 0.
    }
}
pub struct World {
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
    pub doing: Option<(What, f32)>,
    pub rub: Vec<Rub>,
    pub horn: bool,
    pub fruit: [f32; 4],
    pub holes: [bool; 5],
    pub spring: f32,
    /// 0 empty, 1 seed, then it grows
    pub soil: [u8; 5],
    pub grow: [f32; 5],
    pub bucket: u32,
    pub song: Song,
    pub round: usize,
    pub seq: Vec<usize>,
    pub lit: [f32; 4],
    pub tangles: Vec<Tangle>,
    pub petals: [bool; 4],
    pub open: bool,
    pub sits: u32,
    pub ev: Vec<Ev>,
    seed: u32,
}
impl World {
    pub fn new(seed: u32) -> World {
        let mut w = World {
            t: 0., p: vec2(330., ground(330.)), v: Vec2::ZERO, z: side(1, 330.), vz: 0., solid: vec![], air: false, fx: 1., walk: 0., body: 85., mind: 80., sit: None, rooted: 0., nap: 0., over: false, doing: None,
            rub: RUBBISH.iter().map(|r| Rub { x: r.0, z: r.1, st: 0 }).collect(),
            horn: true, fruit: [0.; 4], holes: [false; 5], spring: 0., soil: [0; 5], grow: [0.; 5], bucket: 0, song: Song::Idle, round: 0, seq: vec![], lit: [0.; 4],
            tangles: TANGLES.iter().enumerate().map(|(i, x)| Tangle { p: vec2(*x, ground(*x) - 90.), home: *x, z: side(1, *x), st: 0, t: i as f32 }).collect(),
            petals: [false; 4], open: false, sits: 0, ev: vec![], seed: seed | 1,
        };
        for _ in 0..8 {
            w.r();
        }
        w.new_song();
        w
    }
    fn r(&mut self) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed >> 7
    }
    fn new_song(&mut self) {
        self.seq.clear();
        for _ in 0..self.round + 3 {
            let mut n = self.r() as usize % 4;
            if self.seq.last() == Some(&n) {
                n = (n + 1) % 4;
            }
            self.seq.push(n);
        }
    }
    pub fn carried(&self) -> usize {
        self.rub.iter().filter(|r| r.st == 1).count()
    }
    pub fn cleaned(&self) -> usize {
        self.rub.iter().filter(|r| r.st == 2).count()
    }
    pub fn far(&self, x: f32) -> f32 {
        (x - self.p.x).hypot(side(1, x) - self.z)
    }
    pub fn speed(&self) -> f32 {
        self.v.x.hypot(self.vz)
    }
    pub fn attached(&self) -> usize {
        self.tangles.iter().filter(|t| t.st == 1).count()
    }
    pub fn trees(&self) -> usize {
        self.soil.iter().filter(|s| **s == 2).count()
    }
    /// Sitting long enough to see under the ground.
    pub fn seeing(&self) -> f32 {
        self.sit.map(|s| ((s - SEE) / 0.9).clamp(0., 1.)).unwrap_or(0.)
    }
    /// The mind is tired: the stones flicker and the song is too fast.
    pub fn muddled(&self) -> bool {
        self.mind < 40. || self.attached() > 0
    }
    pub fn beat(&self) -> f32 {
        if self.muddled() { 0.4 } else { 0.72 }
    }
    pub fn music_place(&self) -> bool {
        BAMBOO.iter().any(|b| self.far(*b) < 130.)
    }
    pub fn noise(&self) -> f32 {
        if self.horn { (1. - self.far(HORN) / 330.).clamp(0., 1.) } else { 0. }
    }
    /// What the hand can do here.
    pub fn near(&self) -> Option<What> {
        let d = |x: f32| self.far(x);
        let mut o: Vec<(f32, What)> = vec![];
        if d(GRANNY) < 70. {
            o.push((d(GRANNY), What::Granny));
        }
        for i in 0..4 {
            if d(TREES[i]) < 60. && self.fruit[i] <= 0. {
                o.push((d(TREES[i]) + 20., What::Eat(i)));
            }
        }
        if self.horn && d(HORN) < 60. {
            o.push((d(HORN), What::Horn));
        }
        for i in 0..5 {
            if d(CRACKS[i]) < 60. {
                if self.holes[i] && i == WATER {
                    o.push((d(CRACKS[i]), What::Spring));
                } else if !self.holes[i] && self.spring == 0. {
                    o.push((d(CRACKS[i]), What::Dig(i)));
                }
            }
            if d(SOIL[i]) < 60. && self.soil[i] < 2 {
                o.push((d(SOIL[i]), if self.soil[i] == 0 { What::Plant(i) } else { What::Water(i) }));
            }
        }
        if !self.petals[3] {
            if d(DRUM) < 60. && !matches!(self.song, Song::Show(_)) {
                o.push((d(DRUM), What::Drum));
            }
            for i in 0..4 {
                if d(STONES[i]) < 50. && matches!(self.song, Song::You(_)) {
                    o.push((d(STONES[i]), What::Stone(i)));
                }
            }
        }
        o.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).map(|a| a.1)
    }
    fn petal(&mut self, i: usize) {
        if !self.petals[i] {
            self.petals[i] = true;
            self.ev.push(Ev::Petal(i));
        }
    }
    fn press(&mut self, i: usize) {
        if let Song::You(k) = self.song {
            self.lit[i] = 1.;
            if self.seq[k] == i {
                self.ev.push(Ev::Note(i));
                if k + 1 == self.seq.len() {
                    self.round += 1;
                    self.mind -= 9.;
                    self.song = Song::Idle;
                    if self.round == 3 {
                        self.petal(3);
                    } else {
                        self.ev.push(Ev::RoundDone);
                        self.new_song();
                    }
                } else {
                    self.song = Song::You(k + 1);
                }
            } else {
                self.ev.push(Ev::Wrong);
                self.mind -= 13.;
                self.song = Song::Idle;
            }
        }
    }
    fn finish(&mut self, w: What) {
        match w {
            What::Granny => self.ev.push(Ev::Granny),
            What::Eat(i) => {
                self.fruit[i] = 35.;
                self.body = (self.body + 38.).min(100.);
                self.ev.push(Ev::Eaten);
            }
            What::Horn => {
                self.horn = false;
                self.ev.push(Ev::HornOff);
            }
            What::Dig(i) => {
                self.holes[i] = true;
                self.body -= 17.;
                self.ev.push(Ev::Dug(i, i == WATER));
                if i == WATER {
                    self.spring = 0.01;
                    self.petal(1);
                }
            }
            What::Spring => {
                self.bucket = 3;
                self.body = (self.body + 30.).min(100.);
                self.ev.push(Ev::Drink);
            }
            What::Plant(i) => {
                self.soil[i] = 1;
                self.body -= 6.;
                self.ev.push(Ev::Planted(i));
            }
            What::Water(i) => {
                if self.bucket == 0 {
                    self.ev.push(Ev::NoWater);
                } else {
                    self.bucket -= 1;
                    self.soil[i] = 2;
                    self.body -= 4.;
                    self.ev.push(Ev::Watered(i));
                    if self.trees() == 5 {
                        self.petal(2);
                    }
                }
            }
            What::Drum => {
                self.song = Song::Show(-0.6);
                self.ev.push(Ev::Note(4));
            }
            What::Stone(i) => self.press(i),
        }
    }
    pub fn time_for(w: What) -> f32 {
        match w {
            What::Dig(_) => 1.3,
            What::Plant(_) => 0.8,
            What::Water(_) | What::Eat(_) | What::Spring => 0.7,
            What::Horn => 0.6,
            _ => 0.,
        }
    }
    pub fn step(&mut self, i: &In) {
        self.t += DT;
        for f in &mut self.fruit {
            *f = (*f - DT).max(0.);
        }
        for l in &mut self.lit {
            *l = (*l - DT * 2.2).max(0.);
        }
        if self.spring > 0. {
            self.spring = (self.spring + DT * 0.35).min(1.);
        }
        for k in 0..5 {
            if self.soil[k] == 2 {
                self.grow[k] = (self.grow[k] + DT * 0.4).min(1.);
            }
        }
        if self.open {
            return;
        }
        self.rooted = (self.rooted - DT).max(0.);
        // ---- rest
        if self.nap > 0. {
            self.nap -= DT;
            self.body = (self.body + DT * 9.).min(100.);
            self.v = Vec2::ZERO;
            self.vz = 0.;
            return;
        }
        if i.sit && !self.air && self.doing.is_none() {
            self.sit = if self.sit.is_some() { None } else { Some(0.) };
            if self.sit.is_some() {
                self.sits += 1;
            }
        } else if self.sit.map(|s| s > 0.4).unwrap_or(false) && (i.moves() || i.jump) {
            self.sit = None;
        }
        if let Some(s) = self.sit {
            let n = s + DT;
            self.sit = Some(n);
            self.v.x *= 0.88;
            self.vz *= 0.88;
            if n > 0.5 {
                let k = if self.music_place() { 1.9 } else { 1. };
                self.mind = (self.mind + 11. * k * DT).min(100.);
                self.body = (self.body + 6. * DT).min(100.);
            }
            if s < QUICK && n >= QUICK {
                self.ev.push(Ev::Quick);
            }
            if s < DEEP && n >= DEEP {
                self.rooted = 30.;
                self.ev.push(Ev::Deep);
                if self.petals.iter().all(|p| *p) && self.far(FLOWER) < 170. {
                    self.open = true;
                    self.ev.push(Ev::Bloom);
                }
            }
            if self.mind > 30. {
                self.over = false;
            }
        }
        // ---- the tangles: worries that fly after busy people
        let me = self.p - vec2(0., 74.);
        let mut hung = self.attached();
        let still = self.sit.is_some();
        let calm = self.sit.map(|s| s > SEE).unwrap_or(false);
        let mut free = vec![];
        for (k, g) in self.tangles.iter_mut().enumerate() {
            g.t += DT;
            let d = me - g.p;
            let dz = self.z - g.z;
            let far = d.length().hypot(dz);
            match g.st {
                0 => {
                    if far < 330. && !still && self.rooted <= 0. {
                        g.p += d / far.max(1.) * 68. * DT;
                        g.z += dz / far.max(1.) * 68. * DT;
                        if far < 30. && hung < 3 {
                            g.st = 1;
                            hung += 1;
                            free.push(Ev::Tangled);
                        }
                    } else {
                        let h = vec2(g.home + (g.t * 0.5).sin() * 70., ground(g.home) - 104. + (g.t * 1.3).sin() * 18.);
                        let to = h - g.p;
                        g.p += to.clamp_length_max(55. * DT);
                        g.z += (side(1, g.home) + 60. - g.z).clamp(-40. * DT, 40. * DT);
                    }
                    if calm && far < 280. && g.t % 0.6 < DT {
                        g.st = 2;
                        g.t = 0.;
                        free.push(Ev::Free(g.p));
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
                        free.push(Ev::Free(g.p));
                    }
                }
                _ => {
                    g.p += vec2((g.t * 1.1 + k as f32).sin() * 40., -26. * (1. - g.t * 0.2).max(-0.2)) * DT;
                }
            }
        }
        self.ev.extend(free);
        // ---- tiredness
        let ease = if self.rooted > 0. { 0.45 } else { 1. };
        if !still {
            self.mind -= (0.35 + 3.2 * hung as f32 + 4. * self.noise()) * ease * DT;
            let mv = self.speed() / SPEED;
            self.body -= mv * (1.0 + 0.9 * self.carried() as f32 + 0.5 * self.bucket as f32) * ease * DT;
        }
        // ---- the song of the stones
        if let Song::Show(t) = self.song {
            let b = self.beat();
            let n = t + DT;
            let (a, c) = ((t / b).floor() as i32, (n / b).floor() as i32);
            if c != a && c >= 0 && (c as usize) < self.seq.len() {
                let k = self.seq[c as usize];
                self.lit[k] = 1.;
                self.ev.push(Ev::Note(k));
            }
            self.song = if n > b * self.seq.len() as f32 { Song::You(0) } else { Song::Show(n) };
        }
        // ---- hands
        if let Some((w, t)) = self.doing {
            self.v.x *= 0.8;
            self.vz *= 0.8;
            if t + DT >= Self::time_for(w) {
                self.doing = None;
                self.finish(w);
            } else {
                self.doing = Some((w, t + DT));
            }
        } else if !still {
            if let Some(s) = i.stone {
                if !self.over {
                    self.press(s);
                }
            }
            if i.act && !self.air {
                if let Some(w) = self.near() {
                    let hard = matches!(w, What::Dig(_) | What::Plant(_));
                    if self.over && !matches!(w, What::Granny | What::Eat(_) | What::Spring) {
                        self.ev.push(Ev::TooMuch);
                    } else if hard && self.body < 18. {
                        self.ev.push(Ev::TooTired);
                    } else {
                        self.doing = Some((w, 0.));
                    }
                }
            }
        }
        // ---- legs
        let busy = still || self.doing.is_some();
        let weak = 0.5 + 0.5 * (self.body / 35.).min(1.);
        let sp = SPEED * weak * if self.over { 0.55 } else { 1. } * (1. - 0.05 * self.carried() as f32);
        let go = vec2(i.dir, i.dz).clamp_length_max(1.) * if busy { 0. } else { sp };
        let want = go.x;
        self.vz += (go.y - self.vz) * DT * 5.;
        self.v.x += (want - self.v.x) * DT * 5.;
        self.p.x = (self.p.x + self.v.x * DT).clamp(70., LEN - 90.);
        self.z += self.vz * DT;
        for (x, z, r) in &self.solid {
            let d = vec2(self.p.x - x, self.z - z);
            if d.length() < *r {
                let q = d.normalize_or_zero() * *r;
                self.p.x = x + q.x;
                self.z = z + q.y;
            }
        }
        let (a, b) = room(1, self.p.x);
        self.z += (self.z.clamp(a, b) - self.z) * 0.25;
        if self.speed() > 8. {
            self.fx = self.v.x.signum();
            self.walk += self.speed() * DT * 0.052;
        }
        if i.jump && !self.air && !busy {
            self.v.y = -600. * (0.8 + 0.2 * weak);
            self.air = true;
            self.body -= 1.2 * ease;
            self.ev.push(Ev::Jump);
        }
        let g = ground(self.p.x);
        if self.air {
            self.v.y += 1500. * DT;
            self.p.y += self.v.y * DT;
            if self.p.y >= g {
                self.p.y = g;
                self.air = false;
                self.v.y = 0.;
            }
        } else {
            self.p.y = g;
        }
        // ---- rubbish and cart
        let mut c = self.carried();
        for r in &mut self.rub {
            if r.st == 0 && (r.x - self.p.x).hypot(side(1, r.x) - self.z) < 46. {
                let y = ground(r.x) - r.z;
                if y > self.p.y - 96. - 20. {
                    if c < 4 {
                        r.st = 1;
                        c += 1;
                        self.ev.push(Ev::Pick(vec2(r.x, y)));
                    } else if self.t % 1.5 < DT {
                        self.ev.push(Ev::Full);
                    }
                }
            }
        }
        if c > 0 && self.far(CART) < 60. {
            for r in &mut self.rub {
                if r.st == 1 {
                    r.st = 2;
                }
            }
            self.ev.push(Ev::Bin(c));
            if self.cleaned() == 8 {
                self.petal(0);
            }
        }
        // ---- the end of strength is not the end of the game
        if self.body <= 0. {
            self.body = 1.;
            self.nap = 4.;
            self.doing = None;
            self.ev.push(Ev::Nap);
        }
        if self.mind <= 0. {
            self.mind = 0.;
            if !self.over {
                self.over = true;
                self.ev.push(Ev::TooMuch);
            }
        }
    }
    /// A player for tests and pictures. `rests` = sits when the mind is tired.
    pub fn bot(&self, rests: bool) -> In {
        let mut i = self.think(rests);
        if self.sit.is_none() && (i.dir != 0. || (side(1, self.p.x) - self.z).abs() > 12. && !i.sit && !i.act) {
            i.dz = ((side(1, self.p.x + i.dir * 30.) - self.z) / 25.).clamp(-1., 1.);
        }
        i
    }
    fn think(&self, rests: bool) -> In {
        let mut i = In::default();
        if self.sit.is_some() {
            let s = self.sit.unwrap();
            let long = self.petals.iter().all(|p| *p) && (FLOWER - self.p.x).abs() < 160.;
            let done = if long { false } else { s > QUICK && self.mind > 78. && self.attached() == 0 };
            i.sit = done;
            return i;
        }
        if self.air || self.doing.is_some() || self.nap > 0. {
            return i;
        }
        if rests && (self.mind < 45. || self.attached() > 1 || self.attached() > 0 && self.p.x > 4450.) && !matches!(self.song, Song::Show(_)) {
            i.sit = true;
            return i;
        }
        let act = |me: &World, x: f32, w: fn(What) -> bool| -> In {
            let mut i = In::default();
            if (me.p.x - x).abs() < 24. {
                i.act = me.near().map(w).unwrap_or(false) && (me.t * 60.) as i32 % 12 == 0;
            } else {
                i.dir = (x - me.p.x).signum();
            }
            i
        };
        if self.body < 32. {
            if let Some(k) = (0..4).filter(|k| self.fruit[*k] <= 0.).min_by(|a, b| (TREES[*a] - self.p.x).abs().total_cmp(&(TREES[*b] - self.p.x).abs())) {
                return act(self, TREES[k], |w| matches!(w, What::Eat(_)));
            }
        }
        if !self.petals[0] {
            let next = self.rub.iter().filter(|r| r.st == 0).map(|r| *r).min_by(|a, b| (a.x - self.p.x).abs().total_cmp(&(b.x - self.p.x).abs()));
            let x = if self.carried() == 4 || next.is_none() { CART } else { next.unwrap().x };
            i.dir = if (x - self.p.x).abs() > 8. { (x - self.p.x).signum() } else { 0. };
            i.jump = next.map(|r| r.z > 0. && (r.x - self.p.x).abs() < 40.).unwrap_or(false) && self.carried() < 4;
            return i;
        }
        if !self.petals[1] {
            let k = if rests { WATER } else { (0..5).find(|k| !self.holes[*k]).unwrap_or(WATER) };
            return act(self, CRACKS[k], |w| matches!(w, What::Dig(_)));
        }
        if !self.petals[2] {
            if let Some(k) = (0..5).find(|k| self.soil[*k] == 0) {
                return act(self, SOIL[k], |w| matches!(w, What::Plant(_)));
            }
            if self.bucket == 0 {
                return act(self, CRACKS[WATER], |w| w == What::Spring);
            }
            let k = (0..5).find(|k| self.soil[*k] == 1).unwrap();
            return act(self, SOIL[k], |w| matches!(w, What::Water(_)));
        }
        if !self.petals[3] {
            return match self.song {
                Song::Idle => act(self, DRUM, |w| w == What::Drum),
                Song::Show(_) => i,
                Song::You(k) => {
                    // with a tired mind the song is easily mixed up
                    let mut s = self.seq[k];
                    if self.muddled() && (self.t * 60.) as i32 % 5 < 2 {
                        s = (s + 1) % 4;
                    }
                    i.stone = if self.lit[s] < 0.2 && (self.t * 60.) as i32 % 30 == 0 { Some(s) } else { None };
                    i
                }
            };
        }
        if (self.p.x - FLOWER + 90.).abs() > 14. {
            i.dir = (FLOWER - 90. - self.p.x).signum();
        } else {
            i.sit = self.speed() < 20.;
        }
        i
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn play(seed: u32, rests: bool, max: f32) -> (Option<f32>, World) {
        let mut w = World::new(seed);
        while w.t < max {
            let i = w.bot(rests);
            w.step(&i);
            w.ev.clear();
            assert!((0. ..=100.).contains(&w.body.max(0.)) && w.mind <= 100. && w.p.y < 720.);
            if w.open {
                return (Some(w.t), w);
            }
        }
        (None, w)
    }
    #[test]
    fn a_player_who_rests_can_finish() {
        for s in 1..30 {
            let (t, w) = play(s * 77, true, 1500.);
            assert!(t.is_some(), "seed {s}: petals {:?} at {} body {} mind {}", w.petals, w.p.x, w.body, w.mind);
            if s < 5 {
                println!("rests: {:.0} s, sat {} times", t.unwrap(), w.sits);
            }
        }
    }
    #[test]
    fn a_player_who_never_rests_gets_stuck() {
        for s in 1..12 {
            let (t, w) = play(s * 77, false, 600.);
            if s < 4 {
                println!("never rests: {t:?}, petals {:?}, mind {:.0}", w.petals, w.mind);
            }
            assert!(t.is_none());
        }
    }
    #[test]
    fn four_seconds_are_enough_for_people_in_a_hurry() {
        let mut w = World::new(5);
        w.mind = 30.;
        w.step(&In { sit: true, ..In::default() });
        while w.sit.unwrap() < QUICK {
            w.step(&In::default());
        }
        println!("mind 30 -> {:.0} after 4 s", w.mind);
        assert!(w.mind > 65.);
    }
}
