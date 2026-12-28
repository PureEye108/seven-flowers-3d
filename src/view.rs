//! Levels 2 to 7 on the screen.
use crate::art::*;
use crate::earth_sim::{In, DEEP, DT, QUICK, SEE};
use crate::friends::*;
use crate::hud::*;
use crate::kit::*;
use crate::lands::*;
use crate::words::*;
use macroquad::prelude::*;

struct Look {
    sky: [u32; 4],
    sun: (u32, f32, f32, f32),
    far: [u32; 6],
    top: [u32; 4],
    soil: [u32; 3],
}
/// colours: first when the place is sad, then when it is well
const LOOK: [Look; 6] = [
    Look { sky: [0x2c3354, 0x55506e, 0x3b3a6c, 0xb0708a], sun: (0xf4efdc, 1010., 130., 46.), far: [0x3d4263, 0x52507c, 0x363a58, 0x463f68, 0x2e324c, 0x3c3456], top: [0x6a6a86, 0x8f7a78, 0x575872, 0x75605f], soil: [0x4a4a62, 0x3b3a50, 0x2c2b3e] },
    Look { sky: [0xc8cbb6, 0xe9e2c8, 0x9fd8dc, 0xf5f0d2], sun: (0xfff3c8, 960., 140., 74.), far: [0xa9b49c, 0x9fd0ae, 0x93a288, 0x83c096, 0x7d8f74, 0x67ad7e], top: [0xb9b47c, 0xa4d47c, 0xa09a68, 0x7cb55c], soil: [0xa08468, 0x86684f, 0x66503f] },
    Look { sky: [0x9aa3b8, 0xc9ccd6, 0xa8cfec, 0xfbe3e4], sun: (0xfff0e4, 940., 170., 66.), far: [0x8b93ab, 0xb3bfe0, 0x7b839c, 0xa3b0d4, 0x6e7690, 0x94a2c8], top: [0x9aa58e, 0xa9d488, 0x848f7c, 0x84b86a], soil: [0x8e8894, 0x736d7c, 0x5a5565] },
    Look { sky: [0xa9b6c4, 0xd8d6d0, 0x79bdec, 0xe9f4f8], sun: (0xfff6d8, 1000., 120., 70.), far: [0x9aa8b4, 0xa3cfe4, 0x8b9aa6, 0x8cc0d4, 0x7e8f98, 0x7ab4b8], top: [0xb0ab88, 0xa6d882, 0x979272, 0x80bd62], soil: [0xa08a74, 0x846e5c, 0x665347] },
    Look { sky: [0x1f2146, 0x3e3a68, 0x4c5796, 0xd9c7e4], sun: (0xfffbe8, 900., 170., 84.), far: [0x2f3160, 0x7f86c0, 0x373868, 0x9296cc, 0x414274, 0xaaa8d6], top: [0x7d7fae, 0xf4f1fb, 0x67689a, 0xdcd9ee], soil: [0x55568a, 0x44447a, 0x35356a] },
    Look { sky: [0xf6c79a, 0xfdeccb, 0xf9cfa4, 0xfff3d8], sun: (0xfff6d0, 880., 210., 90.), far: [0xd6c39c, 0xcfd3a4, 0xbcc08a, 0xb4cc8e, 0x9fb87a, 0x98c07c], top: [0xa6d47e, 0xb2dc86, 0x80b65e, 0x88c066], soil: [0x966c50, 0x7a5644, 0x64463b] },
];
pub struct Show {
    pub w: Land,
    acc: f32,
    pub cam: Vec2,
    zoom: f32,
    g: f32,
    see: f32,
    pub msg: (String, f32),
    pub big: (String, f32),
    taught: f32,
    first_sit: bool,
    step: f32,
    pub end: f32,
    pub near: f32,
    pub sat: f32,
    aura: f32,
    shut: f32,
    gauge: (f32, f32),
    gather: f32,
    old: (Vec2, f32, Vec<Vec2>),
    /// test version: the computer plays
    pub auto: bool,
    light: f32,
}
fn tt(k: &K, s: T2) -> &'static str {
    if k.vi { s.1 } else { s.0 }
}
impl Show {
    pub fn new(n: usize) -> Show {
        let w = Land::new(n, (macroquad::miniquad::date::now() * 13.) as u32);
        let old = (w.p, w.walk, w.tangles.iter().map(|t| t.p).collect());
        Show { old, cam: vec2(640., 360.), w, acc: 0., zoom: 1., g: 0., see: 0., msg: (String::new(), 0.), big: (String::new(), 0.), taught: 0., first_sit: false, step: 0., end: 0., near: 0., sat: 0., aura: 0., shut: 0., gauge: (0., 0.), gather: 0., auto: false, light: 0. }
    }
    /// jump somewhere (test version, test pictures)
    pub fn place(&mut self, x: f32) {
        self.w.place(x);
        self.cam.x = x.clamp(640., LEN[self.w.n] - 640.);
        self.old.0 = self.w.p;
    }
    fn scr_pos(&self, p: Vec2) -> Vec2 {
        (p - self.cam) * self.zoom + vec2(W / 2., H / 2.)
    }
    fn input(&mut self, k: &mut K, hands_off: f32) -> In {
        let mut i = In::default();
        for (a, b, v) in [(KeyCode::Left, KeyCode::A, -1.), (KeyCode::Right, KeyCode::D, 1.)] {
            if is_key_down(a) || is_key_down(b) {
                i.dir += v;
            }
        }
        i.jump = [KeyCode::Space, KeyCode::Up, KeyCode::W].iter().any(|c| is_key_pressed(*c));
        i.act = is_key_pressed(KeyCode::E) || is_key_pressed(KeyCode::Enter);
        i.sit = [KeyCode::S, KeyCode::Down].iter().any(|c| is_key_pressed(*c));
        k.pads = BTN.iter().map(|b| (b.0, b.1 + 8.)).collect();
        if let Some(p) = k.tap {
            let b = (0..3).find(|b| p.distance(BTN[*b].0) < BTN[*b].1 + 8.);
            i.sit |= b == Some(0);
            i.act |= b == Some(1);
            i.jump |= b == Some(2);
        }
        let hit = (0..3).find(|b| k.m.distance(BTN[*b].0) < BTN[*b].1 + 4.);
        if let Some(b) = hit {
            if k.click {
                match b {
                    0 => i.sit = true,
                    1 => i.act = true,
                    _ => i.jump = true,
                }
            }
        } else if k.m.y > 90. && k.m.y < H - hands_off {
            let world = (k.m - vec2(W / 2., H / 2.)) / self.zoom + self.cam;
            let me = world.distance(self.w.p - vec2(0., 50.)) < 62. || self.w.fold.is_some();
            if k.click && me {
                i.act = true;
            } else if k.held && !me {
                let d = world.x - self.w.p.x;
                if d.abs() > 40. {
                    i.dir = d.signum();
                    if k.click && self.w.p.y - world.y > 150. {
                        i.jump = true;
                    }
                }
            }
        }
        i
    }
    pub fn update(&mut self, k: &mut K, girl: bool, hands_off: f32) {
        let me = NAMES[!girl as usize];
        let test = k.test.is_some();
        let mut i = if test { In::default() } else { self.input(k, hands_off) };
        if self.auto && (i.dir != 0. || i.act || i.jump || i.sit) {
            self.auto = false;
        }
        self.acc += k.dt;
        while self.acc >= DT {
            self.acc -= DT;
            if test && std::env::var("HOLD").is_err() || self.auto {
                i = self.w.bot();
            }
            self.old = (self.w.p, self.w.walk, self.w.tangles.iter().map(|t| t.p).collect());
            self.w.step(&i);
            if (self.w.p.x - self.old.0.x).abs() > 60. {
                self.old.0 = self.w.p;
            }
            i = In { dir: i.dir, ..In::default() };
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
                    E::Burst(p, c) => k.burst(self.scr_pos(p), 9, rgb(c), 120., if n == 6 || n == 5 { 2 } else { 0 }),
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
                        k.burst(self.scr_pos(q), 7, rgb(0xffe9a8), 80., 2);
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
        let px = self.old.0.lerp(w.p, (self.acc / DT).clamp(0., 1.));
        let dt = k.dt;
        let sit = w.sit.is_some();
        let sat = w.sit.unwrap_or(0.);
        let last = w.at_flower();
        let deep = if last { if n == 7 { smooth(8., 14., sat) } else { 0. } } else { smooth(4.6, 6., sat) };
        self.see += (if last { 0. } else { deep } - self.see) * (dt * 3.).min(1.);
        let close = if sit { smooth(0.1, 1.6, sat) * (1. - deep) } else { 0. };
        self.near += (close - self.near) * (1. - (-dt * if sit { 2.4 } else { 3.4 }).exp());
        self.sat = if sit { self.sat.max(0.) + dt } else { self.sat };
        self.aura = (self.aura + if sit { dt * 2. } else { -dt * 3.2 }).clamp(0., 1.);
        if self.aura <= 0. {
            self.sat = 0.;
        }
        self.g += (w.healed() - self.g) * (dt * 0.9).min(1.);
        self.gather += ((n == 7 && w.all()) as i32 as f32 - self.gather) * (1. - (-dt * 0.9).exp());
        let l = if n == 6 { 0.15 + 0.85 * (1. - w.stones() as f32 / 5.) } else { 1. };
        self.light += (l - self.light) * (dt * 1.2).min(1.);
        let wide = if last && n == 7 { -0.12 * deep } else { -0.12 * self.see };
        let z = 1. + wide + if last { 0.75 } else { 1.05 } * self.near;
        self.zoom += (z - self.zoom) * (1. - (-dt * 5.).exp());
        let half = 640. / self.zoom.min(1.);
        let cx = (px.x + w.fx * if sit { 0. } else { 110. }).clamp(half, LEN[n] - half);
        let cx = cx + (px.x + if last { 40. } else { 0. } - cx) * self.near;
        let cy = 360. + (px.y - 540.).min(0.) * if n == 5 { 0.75 } else { 0.5 } + self.see * if n == 3 || n == 4 { 80. } else { 0. } - self.see * if n == 3 || n == 4 { 0. } else { 40. };
        let cy = cy + (px.y - 104. - cy) * self.near;
        self.cam += (vec2(cx, cy) - self.cam) * vec2(1. - (-dt * 3.4).exp(), 1. - (-dt * 2.6).exp());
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
        if !sit && !w.air && w.v.x.abs() > 40. {
            let q = (w.walk / 3.1416).floor();
            if q != self.step {
                self.step = q;
                k.play_v(if w.swim { "plip" } else { "step" }, 0.35);
            }
        }
        let s = self.shut;
        k.vol("land", 0.4 * (1. - s) * (0.35 + 0.65 * (w.mind / 40.).min(1.)));
        k.vol("walk", 0.);
        k.vol("flute", 0.62 * s * if w.music_place() { 1.25 } else { 0.8 });
        k.vol("buzz", (w.attached() as f32 * 0.09 + if n == 6 || n == 4 { 0. } else { w.noise() * 0.12 }) * (1. - 0.7 * s));
        set_grey(((55. - w.mind) / 55.).clamp(0., 1.) * 0.8);
        if self.end > 0. {
            self.end += dt;
        }
    }
    pub fn draw(&mut self, k: &mut K, girl: bool) {
        let f = (self.acc / DT).clamp(0., 1.);
        let keep = (self.w.p, self.w.walk, self.w.tangles.iter().map(|t| t.p).collect::<Vec<_>>());
        self.w.p = self.old.0.lerp(self.w.p, f);
        self.w.walk = self.old.1 + (self.w.walk - self.old.1) * f;
        for (i, t) in self.w.tangles.iter_mut().enumerate() {
            t.p = self.old.2[i].lerp(t.p, f);
        }
        self.picture(k, girl);
        self.w.p = keep.0;
        self.w.walk = keep.1;
        for (i, t) in self.w.tangles.iter_mut().enumerate() {
            t.p = keep.2[i];
        }
    }
    fn picture(&mut self, k: &mut K, girl: bool) {
        let w = &self.w;
        let n = w.n;
        let t = k.t;
        let g = if n == 6 { self.light } else { self.g };
        let lo = &LOOK[n - 2];
        let c2 = |a: u32, b: u32| mix(pal(a), pal(b), g);
        // ---------- sky
        vgrad(0., 0., W, H, c2(lo.sky[0], lo.sky[2]), c2(lo.sky[1], lo.sky[3]));
        let night = n == 2 || n == 6;
        if night {
            for i in 0..70 {
                let x = (h01(i * 3) * 1500. - self.cam.x * 0.03).rem_euclid(1400.) - 60.;
                let r = 1.2 + h01(i + 9) * 1.9;
                ell(x, h01(i * 7 + 1) * 380., r, r, 0., al(pal(0xfff6d8), (0.35 + 0.35 * (t * 1.5 + i as f32).sin()) * (1. - 0.6 * g)));
            }
        }
        let (sc, sx, sy, sr) = lo.sun;
        for (r, a) in [(2., 0.14), (1.5, 0.2), (1., 1.)] {
            ell(sx - self.cam.x * 0.02, sy, sr * r, sr * r, 0., al(pal(sc), a * if night { 0.95 } else { 0.6 + 0.4 * g }));
        }
        let fast = 1. + 10. * w.blowing();
        for i in 0..if n == 4 { 8 } else { 5 } {
            let x = (h01(i * 5 + 3) * 1700. - t * (4. + i as f32) * if n == 4 { fast.min(3.) } else { -1. } - self.cam.x * 0.05).rem_euclid(1700.) - 200.;
            let y = 70. + h01(i + 11) * if n == 4 { 210. } else { 130. };
            for (a, b, r) in [(-52., 9., 30.), (0., 0., 42.), (50., 10., 32.)] {
                ell(x + a, y + b, r * 1.4, r * 0.6, 0., al(pal(0xffffff), if night { 0.12 + 0.2 * g } else { 0.6 }));
            }
        }
        let up = (360. - self.cam.y) * 0.5;
        let ridge = |y: f32, a: f32, f: f32, s: f32, par: f32, c: Color| {
            let h = |x: f32| y + up * (par * 1.6) + ((x + self.cam.x * par) * f + s).sin() * a + ((x + self.cam.x * par) * f * 2.7 + s * 3.).sin() * a * 0.35;
            let mut x = 0.;
            while x < W {
                let (p, q) = (vec2(x, h(x)), vec2(x + 16., h(x + 16.)));
                for (d, e) in [(-9., 0.05), (-5., 0.07)] {
                    draw_triangle(p + vec2(0., d), q + vec2(0., d), p, al(pal(0x3a3034), e));
                    draw_triangle(q + vec2(0., d), q, p, al(pal(0x3a3034), e));
                }
                draw_triangle(p, q, vec2(x, H), c);
                draw_triangle(q, vec2(x + 16., H), vec2(x, H), c);
                draw_line(p.x, p.y, q.x, q.y, 3., al(pal(0xffffff), if night { 0.1 } else { 0.3 }));
                x += 16.;
            }
        };
        let (h, a) = if n == 4 { (60., 1.9) } else { (0., 1.) };
        ridge(330. - h, 56. * a, 0.0052, 0.6, 0.08, c2(lo.far[0], lo.far[1]));
        ridge(405. - h * 0.4, 44. * a, 0.0068, 2.4, 0.18, c2(lo.far[2], lo.far[3]));
        ridge(480. + if n == 4 { 70. } else { 0. }, 32., 0.0085, 4.4, 0.34, c2(lo.far[4], lo.far[5]));
        // ---------- the world
        k.view = (self.cam.x, self.cam.y, self.zoom);
        k.zoom(self.zoom, self.cam.x, self.cam.y);
        let r = 700. / self.zoom.min(1.);
        let (x0, x1) = (self.cam.x - r, self.cam.x + r);
        let vis = |x: f32| x > x0 - 200. && x < x1 + 200.;
        let gy = |x: f32| Land::land(n, x);
        for b in MUSIC[n] {
            if vis(*b) {
                chimes(*b, gy(*b), t, night);
            }
        }
        match n {
            2 => self.town_back(k, &vis),
            5 => self.villages(k, &vis),
            _ => {}
        }
        // the ground
        let solid = |x: f32| match n {
            3 => x < SHORE.0 || x > SHORE.1,
            4 => x < CLIFF.0 || x > CLIFF.1,
            _ => true,
        };
        if n == 4 {
            clouds_below(self.cam.x, x0, x1, t, g);
        }
        let mut x = (x0 / 10.).floor() * 10.;
        while x < x1 {
            if !solid(x + 5.) {
                x += 10.;
                continue;
            }
            let (a, b) = (gy(x), gy(x + 10.));
            let quad = |d0: f32, d1: f32, c: Color| {
                draw_triangle(vec2(x, a + d0), vec2(x + 10., b + d0), vec2(x, a + d1), c);
                draw_triangle(vec2(x + 10., b + d0), vec2(x + 10., b + d1), vec2(x, a + d1), c);
            };
            let torn = |d: f32, s: f32, k: f32, c: Color| {
                let j = |x: f32| d + ((x * 0.05 + s).sin() * 5. + (x * 0.021 + s).sin() * 7. + (x * 0.13 + s).sin() * 1.6) * k;
                let (p, q) = (vec2(x, a + j(x)), vec2(x + 10., b + j(x + 10.)));
                draw_triangle(vec2(x, a), vec2(x + 10., b), p, c);
                draw_triangle(vec2(x + 10., b), q, p, c);
                draw_line(p.x, p.y, q.x, q.y, 2.4, al(pal(0xfff3dc), 0.22));
            };
            quad(-6., 0., al(pal(0x3a3034), 0.07));
            quad(0., 900., pal(lo.soil[2]));
            torn(214., 8., 1.4, pal(lo.soil[1]));
            torn(66., 1., 1., pal(lo.soil[0]));
            torn(24., 4., 0.5, c2(lo.top[2], lo.top[3]));
            quad(0., 7., c2(lo.top[0], lo.top[1]));
            x += 10.;
        }
        // edges of the cliffs and the shore
        for (e, s) in match n { 3 => vec![(SHORE.0, 1.), (SHORE.1, -1.)], 4 => vec![(CLIFF.0, 1.), (CLIFF.1, -1.)], _ => vec![] } {
            if vis(e) {
                let y = gy(e);
                let v: Vec<Vec2> = (0..=50).map(|i| { let d = i as f32 * 10.; vec2(e + s * (7. + (d * 0.045).sin() * 6. + (d * 0.021).sin() * 9. * (d / 60.).min(1.)).max(0.), y + d) }).collect();
                for i in 1..v.len() {
                    let (a, b) = (v[i - 1], v[i]);
                    let d = i as f32 * 10.;
                    let (q, q2) = (vec2(e - s, a.y), vec2(e - s, b.y));
                    let c = if d <= 7. { c2(lo.top[0], lo.top[1]) } else if d <= 20. { c2(lo.top[2], lo.top[3]) } else if d <= 70. { pal(lo.soil[0]) } else if d <= 215. { pal(lo.soil[1]) } else { pal(lo.soil[2]) };
                    draw_triangle(a, b, q, c);
                    draw_triangle(b, q2, q, c);
                }
                ribbon(&v, 2., 1.4, al(pal(0xfff3dc), 0.4));
            }
        }
        for i in (x0 / 40.) as i32..(x1 / 40.) as i32 {
            let q = i as f32 * 40. + h01(i) * 30.;
            if !solid(q - 20.) || !solid(q + 20.) {
                continue;
            }
            let y = gy(q);
            ell(q, y + 84. + h01(i + 31) * 290., 7. + h01(i + 70) * 14., 5. + h01(i + 70) * 11., h01(i + 5), al(pal(0xe0d0c0), if night { 0.12 } else { 0.27 }));
            if n == 6 {
                // the path goes over clouds
                let r = 20. + h01(i + 3) * 22.;
                ell(q, y + 12., r * 1.6, r * 0.62, 0., al(c2(lo.top[0], lo.top[1]), 0.95));
                ell(q - 6., y + 7., r, r * 0.34, 0., al(WHITE, 0.25 + 0.3 * g));
                continue;
            }
            for s in 0..3 {
                let u = q - 12. + s as f32 * 12.;
                let hh = (7. + h01(i * 3 + s) * 13.) * (0.45 + 0.55 * g);
                let b = (t * 1.6 + u * 0.05).sin() * 3. - 9. * w.blowing();
                let y = gy(u);
                ribbon(&[vec2(u, y + 3.), vec2(u + b * 0.4, y - hh * 0.6), vec2(u + b, y - hh)], 2.4, 0.6, c2(lo.top[2], lo.top[3]));
            }
            if (g > 0.5 || n == 7) && i % 2 == 0 {
                let f = if n == 7 { 1. } else { ((g - 0.5) / 0.4).min(1.) };
                draw_line(q, y, q, y - 1. - 14. * f, 2., c2(lo.top[2], lo.top[3]));
                flower(vec2(q, y - 15. * f), 8.5 * f, 5, [0xf6a6b8, 0xfff0d0, 0xf7c35a, 0xb9a5e6][i.unsigned_abs() as usize % 4], 1., 1., i as f32);
            }
        }
        // roots of light
        if self.see > 0.01 && !w.swim {
            let s = self.see;
            let grow = w.sit.map(|q| ((q - SEE) / 4.).clamp(0., 1.)).unwrap_or(s);
            for i in 0..7 {
                let a = (i as f32 - 3.) * 0.36;
                let l = (120. + h01(i + 3) * 110.) * grow;
                let v: Vec<Vec2> = (0..=14).map(|j| { let f = j as f32 / 14.; vec2(w.p.x + (a * 1.2).sin() * l * f + (f * 9. + i as f32 * 2.).sin() * 11. * f, w.p.y + 6. + l * f * a.cos()) }).collect();
                ribbon(&v, 7., 1., al(rgb(0xffd98a), 0.25 * s));
                ribbon(&v, 2.6, 0.5, al(rgb(0xfff0c0), 0.9 * s));
            }
        }
        for (i, x) in FRUIT[n].iter().enumerate() {
            if vis(*x) {
                tree(vec2(*x, w.floor(*x) + 4.), if n == 3 { 0.72 } else { 1.08 }, 1., 0.45 + 0.55 * g, i as i32, w.fruit[i] <= 0., t);
            }
        }
        // ---------- what belongs to each place
        match n {
            2 => self.town(k, &vis),
            3 => self.market(k, &vis),
            4 => self.bridge(k, &vis),
            5 => self.sky(k, &vis),
            6 => self.clouds(k, &vis),
            _ => self.garden(k, &vis, girl),
        }
        let w = &self.w;
        // ---------- the flower
        if vis(FLOWER[n]) {
            let fx = FLOWER[n];
            let y = gy(fx);
            let f = &FLOWERS[n - 1];
            let b = (t * 0.9).sin() * 5.;
            let op = if n == 7 { if w.all() { smooth(3., LONG, w.long) } else { 0. } } else if self.end > 0. { smooth(0., 2.4, self.end) } else { 0. };
            let op = if n == 7 && self.end > 0. { op.max(smooth(0., 3., self.end)) } else { op };
            let hh = if n == 7 { 230. } else { 176. };
            let top = vec2(fx + b, y - hh);
            let v: Vec<Vec2> = (0..=10).map(|j| { let f = j as f32 / 10.; vec2(fx + b * f * f + (f * 5.).sin() * 7., y + 4. - hh * f) }).collect();
            ribbon(&v, 10., 7., pal(0xfff9ea));
            ribbon(&v, 7., 4., pal(0x5f9f5b));
            for (s, h) in [(1., 62.), (-1., 96.)] {
                toon(vec2(fx + 3., y - h), 1., s, 0., |p| p.ell(32., -10., 34., 12., -0.4, rgb(0x74b266)));
            }
            let lit = if n == 7 { w.come.iter().sum::<f32>() / 6. } else { self.g };
            if w.all() || op > 0. {
                glow(top.x, top.y, 170. + 200. * op, 170. + 200. * op, al(mix(rgb(f.col), WHITE, 0.6), 0.5 + 0.4 * op));
            }
            let (r0, r1) = if n == 7 { (70., 120.) } else { (58., 36.) };
            flower(top, r0 + r1 * op, f.n, f.col, lit, 0.12 + 0.88 * op, t * 0.02);
        }
        // the guide
        if vis(GUIDE[n]) {
            let y = gy(GUIDE[n]);
            ell(GUIDE[n], y + 3., 36., 7., 0., al(pal(0x3a3034), 0.14));
            let talk = self.msg.0.starts_with('@') && self.msg.1 > 0.;
            let at = vec2(GUIDE[n], y + 2.);
            let m = if talk { Mood::Happy } else { Mood::Calm };
            match n {
                2 => person(at, 1.08, 1., 0x8c5a4a, Hat::Old, m, t),
                3 => person(at, 1.05, 1., 0xa4566a, Hat::Leaf, m, t),
                4 => person(at, 1.05, 1., 0x6a8a5a, Hat::Leaf, m, t),
                5 => person(at, 1.08, 1., 0x4a6f9c, Hat::Cap, m, t),
                6 => {
                    person(at, 1.05, 1., 0x6a5a8c, Hat::Old, m, t);
                    glow(at.x + 34., at.y - 40., 90., 90., al(rgb(0xffd890), 0.6));
                    goods(at + vec2(30., -30.), 2, 0.9);
                }
                _ => granny(at, 1., t, talk),
            }
        }
        for (i, g) in w.tangles.iter().enumerate() {
            if g.st == 0 && vis(g.p.x) {
                tangle(g.p, 1.1, t + i as f32, i as i32);
            }
        }
        self.child(k, girl);
        let w = &self.w;
        if n == 3 {
            water(x0, x1, t, g, self.see, true);
        }
        for (i, g) in w.tangles.iter().enumerate() {
            if g.st == 1 {
                tangle(g.p, 0.95, t + i as f32, i as i32);
            } else if g.st == 2 && vis(g.p.x) {
                butterfly(g.p, 0.95, t + i as f32, [0xf6a93b, 0x7fb8e8, 0xf08fb0, 0xb79ae0][i % 4]);
            }
        }
        if n == 6 && self.light < 0.98 {
            dusk(w.p - vec2(0., 60.), 330. + 900. * self.light * self.light + 160. * self.aura, 0.66 * (1. - self.light), 0x14142e);
            for (i, d) in DOORS.iter().enumerate() {
                if vis(*d) {
                    glow(*d, gy(*d) - 40., 60., 80., al(rgb(0xffe9b0), 0.25 * (1. - self.light) * (1. + 0.2 * (t * 2. + i as f32).sin())));
                }
            }
        }
        self.quiet_eye(k, &vis);
        // the ring of a short rest
        let w = &self.w;
        let on = w.p;
        if let Some(s) = w.sit {
            let c = on + vec2(0., 5.);
            let f = (s / QUICK).min(1.);
            let arc = |f: f32, r: f32| -> Vec<Vec2> { (0..=(f * 48.) as usize).map(|j| { let a = -1.57 + j as f32 / 48. * 6.283; c + vec2(a.cos() * r, a.sin() * r * 0.24) }).collect() };
            ribbon(&arc(1., 58.), 1.6, 1.6, al(WHITE, 0.4));
            ribbon(&arc(f, 58.), 2.6, 2.6, al(rgb(0xfff2b0), 0.95));
            if s > QUICK {
                let long = if n == 7 && w.at_flower() { LONG } else { DEEP };
                ribbon(&arc(((s - QUICK) / (long - QUICK)).min(1.), 72.), 2., 2., al(rgb(0xa9e4d0), 0.95));
            }
        }
        if let (Some(h), None, None, true) = (w.near(), w.sit, w.doing, self.near < 0.12 && self.end == 0.) {
            let y = (w.floor(h.x) - 150.).min(on.y - 136.) - if w.carry.is_empty() { 0. } else { 30. } - if w.fold.is_some() { 74. } else { 0. };
            label(k, &scramble(&format!("E · {}", tt(k, h.say)), w.mind, w.t), if n == 6 && h.id >= 20 { on.x } else { h.x }, y, 22., 1.);
        }
        k.ui();
        if w.blowing() > 0. || w.warning() {
            let a = w.blowing().max(0.25);
            for i in 0..26 {
                let sp = if w.blowing() > 0. { 1500. } else { 500. };
                let x = 1400. - (h01(i) * 1600. + t * sp * (0.7 + h01(i + 7) * 0.6)).rem_euclid(1600.);
                let y = 120. + h01(i + 40) * 520.;
                let v: Vec<Vec2> = (0..=8).map(|j| { let f = j as f32 / 8.; vec2(x + f * 170., y + (f * 5. + i as f32).sin() * 9.) }).collect();
                ribbon(&v, 0.6, 2.6, al(WHITE, 0.5 * a));
            }
        }
        scribbles(w.mind, t);
    }
    fn child(&self, k: &K, girl: bool) {
        let w = &self.w;
        let t = k.t;
        let on = w.p + vec2(0., 2.);
        if !w.swim {
            ell(on.x, w.floor(on.x) + 3., 24., 6., 0., al(pal(0x3a3034), 0.16));
        }
        if w.n == 6 && w.stones() > 0 && w.sit.is_none() {
            // the bag
            let c = on + vec2(-20. * w.fx, -44.);
            let q = w.stones() as f32;
            toon(c, 1., w.fx, 0., |p| {
                p.ell(0., 2., 10. + q * 2.6, 13. + q * 2.4, 0.1, rgb(0x8a6a56));
                for i in 0..w.stones() {
                    p.d_ell(-7. + (i % 3) as f32 * 7., -6. + (i / 3) as f32 * 9., 5., 4.4, i as f32, rgb(0xb9b4c4));
                }
            });
        }
        let pose = if w.nap > 0. {
            Pose::Nap
        } else if w.sit.is_some() {
            Pose::Sit
        } else if w.fold.is_some() || w.doing.map(|d| d.0.time > 0.25).unwrap_or(false) {
            Pose::Work(t)
        } else if w.swim {
            Pose::Walk(t * 8.)
        } else if w.air {
            Pose::Jump
        } else if w.v.x.abs() > 14. {
            Pose::Walk(w.walk)
        } else if w.over {
            Pose::Over
        } else {
            Pose::Stand
        };
        kid(on, 1.05, w.fx, pose, girl, t, 0, if w.rooted > 0. { (w.rooted / 4.).min(1.) * 0.7 } else { 0. });
        if w.n == 6 && w.stones() > 0 && w.sit.is_some() {
            let c = on + vec2(-62., -10.);
            toon(c, 0.8, 1., 0.1, |p| {
                p.poly(&[(-11., -26.), (0., -14.), (11., -27.)], rgb(0x9c7a64));
                p.ell(0., 0., 24., 19., 0., rgb(0x8a6a56));
                p.d_line(&[(-9., -15.), (9., -15.)], 2., rgb(0xe0b264));
            });
        }
        if self.aura > 0. {
            connect(on, 1.05, self.sat, t, self.aura);
        }
        if w.flame > 0. {
            let c = if w.sit.is_some() { on + vec2(66., -2.) } else { on + vec2(20. * w.fx, -30.) };
            ell(c.x, c.y + 2., 9., 4., 0., pal(0x9c6038));
            fire(c, 0.35 + 0.75 * w.flame, t);
        }
        if let Some(q) = w.throw {
            let f = q / 1.4;
            let c = on + vec2(w.fx * (f * 3.1416).sin() * 330., -60. - (f * 6.283).sin().abs() * 70.);
            ell(c.x, c.y, 13., 11., t * 9., pal(0xfff9ea));
            ell(c.x, c.y, 10.5, 8.5, t * 9., pal(0x9a94a8));
        }
        // things in the hands float over the head on a strip of paper
        if !w.carry.is_empty() && w.sit.is_none() && w.fold.is_none() {
            let m = w.carry.len() as f32;
            let y = on.y - 122. + (t * 2.).sin() * 2.;
            rrect(on.x - m * 22. - 6., y - 24., m * 44. + 12., 46., 18., al(pal(0xfffdf6), 0.82));
            for (i, c) in w.carry.iter().enumerate() {
                let p = vec2(on.x + (i as f32 - (m - 1.) / 2.) * 44., y);
                match (w.n, *c) {
                    (2, c) if c < 10 => paper(p, c, 0.8),
                    (2, c) => lantern(p + vec2(0., -1.), 0.56, c - 10, 0., 0.),
                    (3, c) => goods(p + vec2(0., 4.), c, 0.86),
                    (4, 1) => toon(p, 0.8, 1., -0.3, |p| p.poly(&[(-24., -5.), (24., -5.), (24., 5.), (-24., 5.)], rgb(0xc09060))),
                    _ => chime(p + vec2(0., -13.), 0.7, t),
                }
            }
        }
        if w.n == 5 && w.msg > 0 {
            let p = on + vec2(0., -132. + (t * 2.4).sin() * 3.);
            if w.sit.is_none() || w.msg == 2 {
                word(p, w.msg == 1, 1., t);
            }
        }
    }
    // ---------------------------------------------------------------- fire
    fn town_back(&self, _k: &K, vis: &dyn Fn(f32) -> bool) {
        let w = &self.w;
        for i in 0..6 {
            let x = HOUSES[i];
            if vis(x) {
                house(vec2(x, Land::land(2, x) + 5.), 1.1, [0xb8a08c, 0xa89aa0, 0xb09a84, 0xa8a090, 0xb29898, 0xa09aa8][i], [0x7c4a4a, 0x5a5478, 0x7a5a48, 0x64506c, 0x7c4c50, 0x54607c][i], w.lit[i] as i32 as f32);
            }
        }
    }
    fn town(&self, k: &K, vis: &dyn Fn(f32) -> bool) {
        let w = &self.w;
        let t = k.t;
        for i in 0..6 {
            let x = HOUSES[i];
            if !vis(x) {
                continue;
            }
            let y = Land::land(2, x);
            // the pole for the lantern
            toon(vec2(x + 92., y + 3.), 1., 1., 0., |p| {
                p.limb(&[(0., 0.), (0., -172.), (-30., -178.)], 3.2, rgb(0x7a5a48));
            });
            if w.hung[i] {
                lantern(vec2(x + 62., y - 126.), 1., w.want[i], w.lit[i] as i32 as f32, t);
            }
            let m = if w.lit[i] { Mood::Happy } else if w.hung[i] { Mood::Calm } else { Mood::Think };
            person(vec2(x - 52., y + 4.), 0.98, 1., [0x7a8ab0, 0xb07a8a, 0x8aa07a, 0xb09a6a, 0x8a7ab0, 0x6aa0a8][i], [Hat::No, Hat::Bun, Hat::Old, Hat::Bun, Hat::No, Hat::Old][i], m, t + i as f32);
            if !w.hung[i] {
                // a thought that goes round and round
                let c = vec2(x - 74., y - 142. + (t * 1.4 + i as f32).sin() * 4.);
                for (d, r) in [(vec2(14., 40.), 4.), (vec2(9., 29.), 6.5)] {
                    ell(c.x + d.x, c.y + d.y, r, r, 0., al(pal(0xfffdf6), 0.85));
                }
                for (a, b, r) in [(-20., 2., 17.), (0., -6., 21.), (20., 2., 17.), (2., 8., 17.)] {
                    ell(c.x + a, c.y + b, r, r * 0.85, 0., al(pal(0xfffdf6), 0.85));
                }
                let v: Vec<Vec2> = (0..=40).map(|j| { let f = j as f32 / 40. * 6.283; c + vec2((f * 3. + t).cos() * 18., (f * 2. + t * 1.4).sin() * 10.) }).collect();
                ribbon(&v, 1.2, 1.2, pal(0x6a5a76));
            }
        }
        for i in 0..3 {
            let x = PAPER[i];
            if vis(x) {
                let y = Land::land(2, x);
                toon(vec2(x, y + 3.), 1., 1., 0., |p| {
                    p.limb(&[(-20., 0.), (-20., -30.)], 3., rgb(0x7a5a48));
                    p.limb(&[(20., 0.), (20., -30.)], 3., rgb(0x7a5a48));
                    p.poly(&[(-30., -38.), (30., -38.), (30., -30.), (-30., -30.)], rgb(0x9c7450));
                });
                for q in 0..3 {
                    paper(vec2(x + q as f32 * 2., y - 46. - q as f32 * 5.), if q == 2 { i as u8 } else { 9 }, 1.);
                }
            }
        }
        if vis(BENCH) {
            let y = Land::land(2, BENCH);
            toon(vec2(BENCH + 34., y + 3.), 1., 1., 0., |p| {
                p.limb(&[(-40., 0.), (-34., -36.)], 3.6, rgb(0x7a5a48));
                p.limb(&[(40., 0.), (34., -36.)], 3.6, rgb(0x7a5a48));
                p.poly(&[(-54., -46.), (54., -46.), (50., -35.), (-50., -35.)], rgb(0xb98a5c));
                p.ell(36., -52., 8., 7., 0., rgb(0xd9b88a));
                p.d_line(&[(30., -57.), (40., -48.)], 1., rgb(0x8c6a48));
            });
            if let Some(f) = w.fold {
                let c = vec2(BENCH + 20., y - 62.);
                let burn = f.heat.min(1.);
                let s = 1. - f.hits as f32 * 0.2;
                fill(&[c + vec2(-26. * s, 8.), c + vec2(-20. * s, -12. * s), c + vec2(24. * s, -14. * s), c + vec2(28. * s, 7.)], mix(pal([0xf08a4a, 0xf2c23c, 0x8fb8e8][f.shape as usize]), pal(0x3a2a26), burn * 0.85));
                for q in 0..(burn * 6.) as i32 {
                    let u = (t * 0.7 + q as f32 * 0.17) % 1.;
                    ell(c.x + (q as f32 - 2.5) * 8., c.y - 14. - u * 40., 4. + u * 6., 4. + u * 5., 0., al(pal(0x8a8088), 0.5 * (1. - u)));
                }
                // swing: press when it is in the middle
                let zone = if w.mind < 40. { 0.2 } else { 0.38 };
                let b = vec2(BENCH, y - 176.);
                rrect(b.x - 120., b.y - 22., 240., 44., 22., al(pal(0xfffdf6), 0.95));
                rrect(b.x - 104., b.y - 7., 208., 14., 7., pal(0xe3d9cc));
                rrect(b.x - 104. * zone, b.y - 11., 208. * zone, 22., 9., pal(0x9bd49a));
                let q = b + vec2(f.ph.sin() * 104., 0.);
                glow(q.x, q.y, 26., 26., al(rgb(0xffc860), 0.7));
                ell(q.x, q.y, 9. + 4. * f.flash, 13. + 4. * f.flash, 0., pal(0xe2574c));
                for i in 0..3 {
                    let p = b + vec2((i as f32 - 1.) * 24., 33.);
                    ell(p.x, p.y, 8., 8., 0., pal(0xfffdf6));
                    ell(p.x, p.y, 5.5, 5.5, 0., if (i as u32) < f.hits { pal(0xf0a030) } else { pal(0xb8aeb0) });
                }
            }
        }
        if vis(OVEN) {
            let y = Land::land(2, OVEN);
            glow(OVEN, y - 40., 190., 150., al(rgb(0xffb050), 0.45));
            toon(vec2(OVEN, y + 4.), 1., 1., 0., |p| {
                p.ell(0., -34., 48., 42., 0., rgb(0xb0705a));
                p.poly(&[(-52., -10.), (52., -10.), (52., 0.), (-52., 0.)], rgb(0x8c5a4a));
                p.poly(&[(-10., -72.), (10., -72.), (8., -98.), (-8., -98.)], rgb(0x9c6250));
                p.d_ell(0., -24., 25., 22., 0., rgb(0x3a2226));
            });
            fire(vec2(OVEN, y - 8.), 1.25, t);
        }
        let lit = Land::count(&w.lit) as f32;
        // sparks over a town that can see again
        for i in 0..(lit * 4.) as i32 {
            let f = (t * (0.05 + 0.05 * h01(i)) + h01(i + 30)).fract();
            let x = 500. + h01(i * 7) * 3400. + (t * 0.6 + i as f32).sin() * 20.;
            if vis(x) {
                ell(x, 540. - f * 420., 3., 3., 0., al(rgb(0xffd98a), (f * 6.).min(1.) * (1. - f)));
            }
        }
    }
    // ---------------------------------------------------------------- water
    fn market(&self, k: &K, vis: &dyn Fn(f32) -> bool) {
        let w = &self.w;
        let t = k.t;
        water(self.cam.x - 800., self.cam.x + 800., t, self.g, self.see, false);
        for i in 0..BOATS {
            let x = boat(i);
            if !vis(x) {
                continue;
            }
            let y = w.deck(i);
            let tilt = (t * 1.1 + i as f32).sin() * 0.012;
            let hv = HEAVY.iter().position(|h| *h == i);
            let nd = NEEDY.iter().position(|h| *h == i);
            if let Some(h) = hv {
                let st = &w.stock[h];
                // a mountain of things
                if !st.is_empty() {
                    let m = st.len() * 7;
                    for q in 0..m {
                        let row = (q as f32 / 5.).floor();
                        let u = vec2(x + 40. - 34. + (q % 5) as f32 * 17. + row * 6., y - 8. - row * 21.);
                        rrect(u.x - 12., u.y - 18., 23., 21., 4., pal(0xfff9ea));
                        rrect(u.x - 10., u.y - 16., 19., 17., 3., pal([0xc99a62, 0xb88a5a, 0xd9ae74][q % 3]));
                    }
                }
                person(vec2(x - 66., y + 2.), 0.95, -1., [0xb0705a, 0x7a6aa0, 0xa08a4a, 0x5a8a8a][h], [Hat::Leaf, Hat::Bun, Hat::No, Hat::Leaf][h], if st.is_empty() { Mood::Happy } else { Mood::Shout }, t + i as f32);
                for (q, g) in st.iter().enumerate() {
                    goods(vec2(x + 10. + q as f32 * 44., y - 14. - if q == 0 { 0. } else { 0. }), *g, 1.15);
                }
                if !st.is_empty() && ((w.p.x - x).abs() > 130. || w.sit.is_some()) {
                    shout(k, vec2(x - 66., y - 128.), k.tr("More!", "Nữa!"), t + i as f32);
                }
            } else if let Some(h) = nd {
                let ok = w.given[h];
                person(vec2(x + 34., y + 2.), 0.95, -1., [0x6f8fc0, 0xc07a8a, 0x7aa86a, 0xb08ac0, 0xc0986a][h], [Hat::No, Hat::Old, Hat::Bun, Hat::No, Hat::Bun][h], if ok { Mood::Happy } else { Mood::Afraid }, t + i as f32);
                if ok {
                    match w.need[h] {
                        1 => toon(vec2(x + 34., y - 92.), 0.95, 1., 0., |p| p.poly(&[(-29., 5.), (0., -21.), (29., 5.)], rgb(0xf0dca8))),
                        g => goods(vec2(x + 80., y - 6.), g, 1.05),
                    }
                }
            } else if i == POT {
                fire(vec2(x + 6., y - 2.), 0.9, t);
                toon(vec2(x + 6., y - 14.), 1., 1., 0., |p| {
                    p.poly(&[(-42., -44.), (42., -44.), (34., -4.), (20., 4.), (-20., 4.), (-34., -4.)], rgb(0x6a6470));
                    p.ell(0., -44., 43., 10., 0., rgb(0x8a8490));
                    p.d_ell(0., -44., 37., 7., 0., mix(rgb(0x9fc4cc), rgb(0xf0b050), w.pot as f32 / 3.));
                });
                for q in 0..4 {
                    let f = (t * 0.45 + q as f32 * 0.25) % 1.;
                    ell(x + (q as f32 - 1.5) * 16. + (t + q as f32).sin() * 6., y - 70. - f * 74., 7. + f * 10., 6. + f * 8., 0., al(WHITE, 0.4 * (1. - f)));
                }
                person(vec2(x - 66., y + 2.), 0.95, 1., 0xd9804a, Hat::Bun, if w.pot == 3 { Mood::Happy } else { Mood::Calm }, t);
            }
            boat_hull(vec2(x, y), HALF, [0x9c6a48, 0x7a8a6a, 0xa87a50, 0x6a8090][i % 4], tilt);
        }
    }
    // ---------------------------------------------------------------- wind
    fn bridge(&self, k: &K, vis: &dyn Fn(f32) -> bool) {
        let w = &self.w;
        let t = k.t;
        let (a, b) = CLIFF;
        // ropes
        for (d, r) in [(-66., 2.6), (-36., 1.6)] {
            let v: Vec<Vec2> = (0..=60).map(|i| { let x = a + (b - a) * i as f32 / 60.; vec2(x, w.bridge(x) + d) }).collect();
            ribbon(&v, r + 1.6, r + 1.6, pal(0xfff9ea));
            ribbon(&v, r, r, pal(0x9c7a58));
        }
        let m = 50;
        for i in 0..m {
            let x = a + (b - a) * (i as f32 + 0.5) / m as f32;
            if !vis(x) {
                continue;
            }
            let y = w.bridge(x);
            if i % 3 == 0 {
                draw_line(x, y, x, y - 66., 2.4, pal(0xb08c66));
            }
            let gap = (0..4).find(|g| (x - GAPS[*g]).abs() < GAPW - 2.);
            if gap.map(|g| !w.mended[g]).unwrap_or(false) {
                continue;
            }
            let c = if gap.is_some() { 0xe0b880 } else { [0xa87c54, 0x98704c, 0xb48860][i % 3] };
            toon(vec2(x, y + 5.), 1., 1., (h01(i as i32) - 0.5) * 0.06, |p| p.poly(&[(-16.5, -5.), (16.5, -5.), (16.5, 6.), (-16.5, 6.)], rgb(c)));
        }
        for (i, x) in GAPS.iter().enumerate() {
            if !w.mended[i] && vis(*x) {
                let y = w.bridge(*x);
                for q in 0..5 {
                    let u = x - 28. + q as f32 * 14.;
                    ell(u, y + 1. + (t * 3. + q as f32).sin(), 2.4, 2.4, 0., al(WHITE, 0.8));
                }
            }
        }
        for (x, s) in [(a, 1.), (b, -1.)] {
            if vis(x) {
                toon(vec2(x - s * 8., Land::land(4, x) + 4.), 1., 1., 0., |p| {
                    p.limb(&[(0., 0.), (0., -92.)], 6., rgb(0x8c6a4c));
                    p.ell(0., -96., 9., 8., 0., rgb(0xd9487a));
                });
            }
        }
        for (i, x) in POSTS.iter().enumerate() {
            if vis(*x) {
                let y = w.bridge(*x);
                toon(vec2(*x, y + 2.), 1., 1., 0., |p| p.limb(&[(0., 0.), (0., -128.), (20., -132.)], 3., rgb(0x8c6a4c)));
                if w.chime[i] {
                    chime(vec2(x + 20., y - 126.), 1., t * (1. + 3. * w.blowing() + if w.warning() { 2. } else { 0. }));
                }
            }
        }
        if vis(WOOD) {
            let y = Land::land(4, WOOD);
            for q in 0..6 {
                let (r, c) = if q < 3 { (0, q) } else if q < 5 { (1, q - 3) } else { (2, 0) };
                let p = vec2(WOOD - 36. + c as f32 * 36. + r as f32 * 18., y - 8. - r as f32 * 16.);
                toon(p, 1., 1., 0., |p| p.poly(&[(-19., -7.), (19., -7.), (19., 7.), (-19., 7.)], rgb([0xc09060, 0xb08454, 0xd0a070][q % 3])));
            }
        }
        if vis(CHIMEBOX) && !w.petals[1] && !w.carry.contains(&2) {
            let y = Land::land(4, CHIMEBOX);
            toon(vec2(CHIMEBOX, y + 2.), 1., 1., 0., |p| p.poly(&[(-24., -26.), (24., -26.), (20., 0.), (-20., 0.)], rgb(0x7a9aa8)));
            chime(vec2(CHIMEBOX - 6., y - 54.), 0.8, t);
        }
        for (i, p) in w.pals.iter().enumerate() {
            if !vis(p.x) {
                continue;
            }
            let on = p.x > a && p.x < b;
            let y = if on { w.bridge(p.x) } else { Land::land(4, p.x) };
            let fx = if w.follow == Some(i) { (w.p.x - p.x).signum() } else if p.over { -1. } else { 1. };
            let low = p.scared || on && w.blowing() > 0.3;
            let ph = p.x * 0.07;
            let m = if low { Mood::Afraid } else if p.v.abs() > 12. { Mood::Go(ph) } else if p.over { Mood::Happy } else { Mood::Calm };
            let at = vec2(p.x, y + 3.);
            match i {
                0 => person(at, 0.8, fx, 0xf0b45a, Hat::Bun, m, t),
                1 => goat(at, 0.95, fx, if p.v.abs() > 12. { ph } else { 0. }, low, t),
                _ => person(at, 1., fx, 0x7a8a9c, Hat::Old, m, t),
            }
            if w.follow == Some(i) {
                // courage
                let q = at + vec2(0., -[104., 112., 122.][i]);
                let b = 1. + 0.12 * (t * if p.scared { 11. } else { 5. }).sin();
                love(q, 16. * b, pal(0xfff9ea));
                love(q, 13. * b, pal(0xd9cfd4));
                love(q, 13. * b * p.heart.max(0.1), pal(0xe25a80));
            }
        }
    }
    // ---------------------------------------------------------------- sky
    fn villages(&self, _k: &K, vis: &dyn Fn(f32) -> bool) {
        for v in 0..2 {
            for (i, d) in [-250., -90., 120., 290.].iter().enumerate() {
                let x = ELDER[v] + d;
                if vis(x) {
                    house(vec2(x, Land::land(5, x) + 6.), 0.82 + 0.1 * (i % 2) as f32, if v == 0 { [0xf2d9b0, 0xf0c8a0, 0xf6e0c0, 0xeed0a8][i] } else { [0xd8e0ea, 0xc8d8e6, 0xe2e6ee, 0xd0dce8][i] }, if v == 0 { 0xc8685a } else { 0x5a86b0 }, self.g);
                }
            }
        }
    }
    fn sky(&self, k: &K, vis: &dyn Fn(f32) -> bool) {
        let w = &self.w;
        let t = k.t;
        let loud = w.round < 4;
        for v in 0..2 {
            for (i, d) in [0., -150., 60., 200.].iter().enumerate() {
                let x = ELDER[v] + d;
                if vis(x) {
                    let fx = if v == 0 { 1. } else { -1. };
                    person(vec2(x, Land::land(5, x) + 3.), if i == 0 { 1.05 } else { 0.92 }, fx, if v == 0 { [0xd0604e, 0xe0905a, 0xc87a50, 0xe0b05a][i] } else { [0x4a78b0, 0x6a9ac0, 0x5a88a0, 0x7a8ac8][i] }, [Hat::Old, Hat::Bun, Hat::No, Hat::Leaf][i], if loud { Mood::Shout } else { Mood::Happy }, t + i as f32 * 1.3 + v as f32);
                }
            }
            if loud {
                // words fly over the valley
                for i in 0..4 {
                    let f = (t * 0.085 + i as f32 * 0.25 + v as f32 * 0.12).fract();
                    let (a, b) = (ELDER[v] + if v == 0 { 130. } else { -130. }, ELDER[1 - v]);
                    let x = a + (b - a) * f;
                    if vis(x) {
                        word(vec2(x, 330. - (f * 3.1416).sin() * 90. - v as f32 * 34. + i as f32 * 9.), true, 0.62 * (f * 12.).min(1.) * ((1. - f) * 12.).min(1.), t + i as f32);
                    }
                }
            }
        }
        if w.round < 4 {
            let e = if w.msg == 0 { w.round % 2 } else { 1 - w.round % 2 };
            let q = vec2(ELDER[e], Land::land(5, ELDER[e]) - 122. + (t * 3.).sin() * 4.);
            fill(&[q + vec2(-11., -11.), q + vec2(11., -11.), q + vec2(0., 8.)], pal(0xfff9ea));
            fill(&[q + vec2(-8., -9.), q + vec2(8., -9.), q + vec2(0., 5.)], pal(0x4f9fd8));
        }
        if vis(WELL + 150.) {
            let y = Land::land(5, WELL);
            toon(vec2(WELL, y + 3.), 1., 1., 0., |p| {
                p.poly(&[(-34., -36.), (34., -36.), (30., 0.), (-30., 0.)], rgb(0x9aa6ac));
                p.ell(0., -36., 34., 9., 0., rgb(0xc4ccd0));
                p.d_ell(0., -36., 27., 6., 0., rgb(0x3f6a8c));
                p.limb(&[(-29., -36.), (-29., -86.)], 3., rgb(0x8c6a4c));
                p.limb(&[(29., -36.), (29., -86.)], 3., rgb(0x8c6a4c));
                p.poly(&[(-42., -84.), (0., -108.), (42., -84.)], rgb(0x5a86b0));
            });
            let cs = [0xe8806a, 0xf2c23c, 0x7ac0a8];
            for i in 0..3 {
                let y = Land::land(5, POTS[i]);
                let l = w.ring[i];
                if l > 0. {
                    glow(POTS[i], y - 40., 90., 90., al(rgb(0xfff0a0), 0.8 * l));
                }
                toon(vec2(POTS[i], y + 3.), 1. + 0.04 * l, 1., 0., |p| {
                    let h = [54., 68., 84.][2 - i];
                    p.ell(0., -h * 0.42, 24., h * 0.44, 0., rgb(cs[i]));
                    p.ell(0., -h * 0.86, 12., 6., 0., mix(rgb(cs[i]), WHITE, 0.3));
                    p.d_ell(0., -h * 0.86, 8., 3.4, 0., rgb(0x5a4a50));
                    p.d_line(&[(-19., -h * 0.5), (19., -h * 0.5)], 1.6, mix(rgb(cs[i]), WHITE, 0.55));
                });
            }
            if w.eround < 3 && (w.play.is_some() || w.ask) {
                // the song as beads: up and down again, one is missing
                let now = w.play.map(|p| (p / 0.5).floor() as i32).unwrap_or(9);
                rrect(3010., y - 262., 220., 66., 30., al(pal(0xfffdf6), 0.92));
                for i in 0..5 {
                    let c = vec2(3044. + i as f32 * 38., y - 226. + [10., 0., -10., 0., 10.][i]);
                    let big = if now == i as i32 { 1.35 } else { 1. };
                    if i == w.hole {
                        let v: Vec<Vec2> = (0..=20).map(|j| c + Vec2::from_angle(j as f32 / 20. * 6.283) * 11.).collect();
                        ribbon(&v, 1.6, 1.6, pal(0x8a7a80));
                        k.ctext("?", c.x, c.y, 17., pal(0x8a7a80));
                    } else if now >= i as i32 {
                        ell(c.x, c.y, 12. * big, 12. * big, 0., pal(cs[w.tune[i] as usize]));
                    } else {
                        ell(c.x, c.y, 5., 5., 0., pal(0xcfc6bb));
                    }
                }
            }
        }
        for (i, b) in w.birds.iter().enumerate() {
            let x = PERCH[i];
            if vis(x) {
                toon(vec2(x, w.floor(x) + 3.), 1., 1., 0., |p| {
                    p.limb(&[(0., 0.), (0., -44.)], 3.4, rgb(0x9c7a58));
                    p.limb(&[(-17., -46.), (17., -46.)], 2.6, rgb(0x9c7a58));
                });
            }
            if vis(b.p.x) {
                let far = b.p.distance(w.perch(i)) > 14.;
                let fly = b.st == 1 || b.st == 0 && far || b.st == 2 && w.sit.is_none();
                let fx = if b.st == 2 { w.fx } else if w.p.x > b.p.x { 1. } else { -1. };
                bird(b.p, 0.9, fx, fly, [0x5aa0e0, 0xf08a6a, 0x7ac08a, 0xb08ae0, 0xf2b84a][i], t + i as f32);
            }
        }
    }
    // ---------------------------------------------------------------- light
    fn clouds(&self, k: &K, vis: &dyn Fn(f32) -> bool) {
        let w = &self.w;
        let t = k.t;
        for i in 0..5 {
            let x = DOORS[i];
            if vis(x) {
                let ok = if i == 4 { w.bowed } else { w.stones() <= 4 - i };
                door(vec2(x, Land::land(6, x) + 3.), [190., 166., 142., 120., 74.][i], ok as i32 as f32, t);
            }
            let x = MEMO[i];
            if vis(x) {
                let y = Land::land(6, x);
                if w.gone[i] {
                    // it flies now
                    bird(vec2(x + (t * 0.5 + i as f32).sin() * 120., y - 190. + (t * 0.9 + i as f32).sin() * 24.), 0.9, if (t * 0.5 + i as f32).cos() > 0. { 1. } else { -1. }, true, 0xf4f0ff, t);
                    flower(vec2(x, y - 26.), 15., 6, 0xffffff, 1., 1., t * 0.2);
                } else {
                    memory(vec2(x + 96., y + 3.), i, w.soft[i], t);
                }
            }
            let x = w.roamer(i);
            if vis(x) && !w.all() {
                time_cloud(vec2(x, Land::land(6, x) - 62. + (t * 1.2 + i as f32).sin() * 8.), i % 2 == 0, t, if w.sit.is_some() || w.rooted > 0. { 0.4 } else { 0.95 });
            }
        }
        // the old story speaks when you are near
        if let Some(i) = (0..5).find(|i| !w.gone[*i] && (w.p.x - MEMO[*i]).abs() < 150.) {
            let y = Land::land(6, MEMO[i]);
            if self.near < 0.3 && w.soft[i] < 1. {
                label(k, tt(k, MEMS[i].0), MEMO[i] + 96., y - 206., 21., 0.95);
            }
        }
    }
    // ---------------------------------------------------------------- home
    fn garden(&self, k: &K, vis: &dyn Fn(f32) -> bool, girl: bool) {
        let w = &self.w;
        let t = k.t;
        if vis(110.) {
            house(vec2(104., Land::land(7, 104.) + 5.), 1.25, 0xf6dcb0, 0xb8583f, 1.);
        }
        let m = self.gather;
        let fx = FLOWER[7];
        // where everybody sits at the end
        let end = [vec2(-430., 0.), vec2(-40., -360.), vec2(455., 12.), vec2(-330., -300.), vec2(260., -260.), vec2(-172., 0.)];
        for i in [0, 2, 1, 3, 4, 5] {
            let c = w.come[i];
            let b = bed(i);
            if c > 0. {
                let s = ease_back(c).max(0.05);
                let from = vec2(b + if i == 5 { 90. } else { 110. }, Land::land(7, b + 100.)) + vec2(0., [0., -230., 26., -210., -200., 0.][i]);
                let to = vec2(fx, Land::land(7, fx + end[i].x)) + end[i];
                let p = from.lerp(to, m) + vec2(0., -(m * 3.1416).sin() * 60.);
                if vis(p.x) {
                    match i {
                        0 => {
                            elephant(p, 0.5 * s, 1., 1., 1., 0.5 + 0.5 * (t * 0.7).sin(), t);
                            meadow_back(p, 0.5 * s, 1., t, true);
                        }
                        1 => dragon(|f| p + vec2(-f * 420. + 160. + (t * 0.5).sin() * 60., (f * 8. - t * 1.6).sin() * 34.) * s, 0.75 * s, t, 1.),
                        2 => turtle(p, 0.42 * s, 1., t, 1.),
                        3 => crane(p + vec2((t * 0.4).sin() * 50., (t * 0.8).sin() * 14.), 0.75 * s, 1., t),
                        4 => {
                            for q in 0..60 {
                                let g = great_bird(q, 60, t) * 0.62 * s;
                                small_bird(p + g + vec2((t * 0.5).cos() * 40., 0.), 0.42, t + q as f32, [0x5aa0e0, 0x8fc4ee, 0x4a80c8][q % 3]);
                            }
                        }
                        _ => shadow(p + vec2(0., 2.), 1.02 * s, 1., true, 0., 1., girl, t),
                    }
                }
            }
            // the six open flowers
            if vis(b) {
                let y = Land::land(7, b);
                let f = &FLOWERS[i];
                let v: Vec<Vec2> = (0..=8).map(|j| { let q = j as f32 / 8.; vec2(b + (t * 0.8 + i as f32).sin() * 5. * q * q, y + 4. - 128. * q) }).collect();
                ribbon(&v, 8., 6., pal(0xfff9ea));
                ribbon(&v, 5., 3.4, pal(0x5f9f5b));
                glow(v[8].x, v[8].y, 100., 100., al(mix(rgb(f.col), WHITE, 0.5), 0.5));
                flower(v[8], 50., f.n, f.col, 1., 1., t * 0.05 + i as f32);
            }
        }
        if m > 0.05 {
            // people from everywhere
            for (i, (d, c, h)) in [(262., 0x8c5a4a, Hat::Old), (345., 0xa4566a, Hat::Leaf), (-560., 0x4a6f9c, Hat::Cap), (-640., 0xf0b45a, Hat::Bun)].iter().enumerate() {
                let x = fx + d + (1. - m) * if *d > 0. { 500. } else { -500. };
                if vis(x) && x < LEN[7] + 60. {
                    person(vec2(x, Land::land(7, x) + 3.), 0.98, if *d > 0. { -1. } else { 1. }, *c, *h, if m > 0.96 { Mood::Sit } else { Mood::Go(t * 9. + i as f32) }, t);
                }
            }
        }
    }
    // ---------------------------------------------------------------- what only a quiet person sees
    fn quiet_eye(&self, k: &K, vis: &dyn Fn(f32) -> bool) {
        let s = self.see;
        if s < 0.01 {
            return;
        }
        let w = &self.w;
        let t = k.t;
        let line = |v: &[Vec2], r: f32, c: u32| {
            ribbon(v, r * 3.2, r * 3.2, al(rgb(c), 0.18 * s));
            ribbon(v, r, r, al(mix(rgb(c), WHITE, 0.5), 0.85 * s));
        };
        match w.n {
            2 => {
                for i in 0..6 {
                    if !w.hung[i] && vis(HOUSES[i]) {
                        let c = vec2(HOUSES[i] + 62., Land::land(2, HOUSES[i]) - 126. + (t * 1.5 + i as f32).sin() * 4.);
                        glow(c.x, c.y, 100., 90., al(rgb(0xffe08a), 0.7 * s));
                        dream(c, w.want[i], s);
                    }
                }
                // it sleeps under the street
                let v: Vec<Vec2> = (0..=70).map(|j| { let f = j as f32 / 70.; vec2(1000. + f * 2300., 668. + (f * 26. + t * 0.6).sin() * 26.) }).collect();
                line(&v, 5., 0xffb050);
                for j in (4..70).step_by(5) {
                    ell(v[j].x, v[j].y, 20., 17., 0., al(rgb(0xffc860), 0.3 * s));
                }
            }
            3 => {
                for i in 0..5 {
                    let b = NEEDY[i];
                    if !w.given[i] && vis(boat(b)) {
                        let c = vec2(boat(b) + 34., w.deck(b) - 122. + (t * 1.5 + i as f32).sin() * 4.);
                        glow(c.x, c.y, 80., 70., al(rgb(0xffefb0), 0.9 * s));
                        ell(c.x, c.y, 33., 31., 0., al(rgb(0xfffdf0), 0.9 * s));
                        if s > 0.4 {
                            goods(c + vec2(0., 5.), w.need[i], 1.05);
                        }
                    }
                }
                let c = vec2(2380., 800.);
                let b = (t * 1.2).sin() * 6.;
                line(&(0..=60).map(|j| { let a = 3.1416 + j as f32 / 60. * 3.1416; c + vec2(a.cos() * 900., a.sin() * (120. + b)) }).collect::<Vec<_>>(), 5., 0x9fe8c0);
                for q in 0..7 {
                    let x = c.x - 660. + q as f32 * 220.;
                    line(&(0..=6).map(|j| { let a = j as f32 * 1.0472; vec2(x + a.cos() * 74., 752. + (q as f32 - 3.).powi(2) * 5. + a.sin() * 26.) }).collect::<Vec<_>>(), 2.4, 0x9fe8c0);
                }
            }
            4 => {
                // everybody has the same light in the chest
                let mut c: Vec<Vec2> = w.pals.iter().map(|p| vec2(p.x, if p.x > CLIFF.0 && p.x < CLIFF.1 { w.bridge(p.x) } else { Land::land(4, p.x) } - 44.)).collect();
                c.push(w.p - vec2(0., 40.));
                for (i, q) in c[..3].iter().enumerate() {
                    let b = 1. + 0.16 * (t * 5. + i as f32).sin();
                    glow(q.x, q.y, 70. * b, 70. * b, al(rgb(0xff9ab8), 0.8 * s));
                    love(*q, 12. * b, al(rgb(0xfff0f4), s));
                    let a = c[3];
                    if a.distance(*q) < 1200. {
                        line(&(0..=24).map(|j| { let f = j as f32 / 24.; a.lerp(*q, f) + vec2(0., (f * 3.1416).sin() * -50. + (f * 14. - t * 4.).sin() * 5.) }).collect::<Vec<_>>(), 1.8, 0xffb0c8);
                    }
                }
                let c = vec2(2150., 770.);
                let u = (t * 1.1).sin() * 6.;
                line(&(0..=40).map(|j| { let f = j as f32 / 40.; c + vec2(-330. + f * 700., -(f * 3.1416).sin() * (66. + u) + if f > 0.72 { -(f - 0.72) * 330. } else { 0. }) }).collect::<Vec<_>>(), 4.5, 0xffe0ec);
                line(&(0..=20).map(|j| { let f = j as f32 / 20.; c + vec2(-250. + f * 330., -8. - (f * 3.1416).sin() * (24. + u)) }).collect::<Vec<_>>(), 3., 0xffe0ec);
            }
            5 => {
                let (a, b) = (vec2(ELDER[0], Land::land(5, ELDER[0]) - 60.), vec2(ELDER[1], Land::land(5, ELDER[1]) - 60.));
                for q in 0..3 {
                    line(&(0..=60).map(|j| { let f = j as f32 / 60.; a.lerp(b, f) + vec2(0., (f * 3.1416).sin() * (60. + q as f32 * 26.) + (f * 20. - t * 2. + q as f32 * 2.).sin() * 9.) }).collect::<Vec<_>>(), 2.4, [0xbfe6ff, 0xfff0b0, 0xd9c8ff][q]);
                }
                if w.eround < 3 {
                    let q = w.tune[w.hole] as usize;
                    glow(POTS[q], Land::land(5, POTS[q]) - 44., 110., 110., al(rgb(0xfff6b0), 0.95 * s));
                }
                for (i, b) in w.birds.iter().enumerate() {
                    if b.st != 2 {
                        glow(b.p.x, b.p.y, 60., 60., al(rgb(0xbfe6ff), 0.8 * s));
                        let _ = i;
                    }
                }
            }
            6 => {
                // your shadow sits with you
                let p = w.p + vec2(-150., 0.);
                shadow(vec2(p.x, Land::land(6, p.x) + 2.), 1.02, 1., true, 0., 0.25 + 0.6 * self.light, true, t);
            }
            _ => {
                for i in 0..6 {
                    if w.come[i] == 0. && vis(bed(i)) {
                        glow(bed(i), Land::land(7, bed(i)) - 128., 150., 150., al(rgb(0xfff0b0), 0.7 * s));
                    }
                }
            }
        }
    }
    pub fn hud(&mut self, k: &mut K, girl: bool, bar: bool) {
        let w = &self.w;
        let n = w.n;
        let mut tasks: Vec<(String, bool)> = vec![];
        if n == 7 {
            tasks.push((k.tr("Nothing to carry", "Không phải mang gì").into(), true));
            tasks.push((k.tr("Nothing to win", "Không phải thắng ai").into(), true));
        }
        for (i, s) in TASKS[n].iter().enumerate() {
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
fn shout(k: &K, p: Vec2, s: &str, t: f32) {
    let q = 1. + 0.08 * (t * 7.).sin();
    let w = k.tw(s, 21.) + 28.;
    let v: Vec<Vec2> = (0..18).map(|i| { let a = i as f32 / 18. * 6.283; let r = if i % 2 == 0 { 1.24 } else { 0.96 }; p + vec2(a.cos() * w * 0.62 * r, a.sin() * 23. * r) * q }).collect();
    fill(&v, al(pal(0xfffdf6), 0.94));
    k.ctext(s, p.x, p.y, 21., pal(0xc8503e));
}
/// A word on its way: with thorns, or round and soft.
fn word(p: Vec2, angry: bool, s: f32, t: f32) {
    if angry {
        let v: Vec<Vec2> = (0..22).map(|i| { let a = i as f32 / 22. * 6.283 + t * 0.4; let r = if i % 2 == 0 { 31. + (t * 9. + i as f32).sin() * 3. } else { 19. }; p + vec2(a.cos() * r * 1.15, a.sin() * r) * s }).collect();
        let c = v.iter().map(|q| p + (*q - p) * 1.14).collect::<Vec<_>>();
        fill(&c, pal(0xfff9ea));
        fill(&v, pal(0xd9604e));
        for q in [-9., 0., 9.] {
            ribbon(&[p + vec2(q, -9.) * s, p + vec2(q + 1., 4.) * s], 2.6 * s, 1.6 * s, WHITE);
            ell(p.x + (q + 1.) * s, p.y + 10. * s, 2. * s, 2. * s, 0., WHITE);
        }
    } else {
        glow(p.x, p.y, 70. * s, 62. * s, al(rgb(0xbfe6ff), 0.9));
        ell(p.x, p.y, 31. * s, 25. * s, 0., pal(0xfff9ea));
        ell(p.x, p.y, 28. * s, 22. * s, 0., pal(0x7fc0ea));
        love(p, 11. * s, WHITE);
    }
}
pub fn small_bird(p: Vec2, s: f32, t: f32, c: u32) {
    let u = (t * 8.).sin() * 13. * s;
    ribbon(&[p + vec2(-20. * s, -9. * s - u), p + vec2(-8. * s, -3. * s), p, p + vec2(8. * s, -3. * s), p + vec2(20. * s, -9. * s - u)], 5.4 * s, 5.4 * s, pal(c));
    ell(p.x, p.y, 10. * s, 6. * s, 0., pal(c));
}
fn love(p: Vec2, r: f32, c: Color) {
    let v: Vec<Vec2> = (0..40).map(|i| { let a = i as f32 / 40. * 6.2832; let s = a.sin(); p + vec2(16. * s * s * s, -(13. * a.cos() - 5. * (2. * a).cos() - 2. * (3. * a).cos() - (4. * a).cos())) * r / 16. }).collect();
    fill(&v, c);
}
fn paper(p: Vec2, k: u8, s: f32) {
    let q = |x: f32, y: f32| p + vec2(x, y) * s;
    fill(&[q(-21., -15.), q(21., -15.), q(21., 15.), q(-21., 15.)], pal(0xfffdf6));
    let c = pal(match k { 0 => 0xf5a878, 1 => 0xf6d678, 2 => 0xa9cbee, _ => 0xe4d8cc });
    fill(&[q(-19., -13.), q(19., -13.), q(19., 13.), q(-19., 13.)], c);
    if k < 3 {
        mark(p, k, 9. * s, al(WHITE, 0.95));
    }
}
/// fish, star or moon as a small sign
fn mark(p: Vec2, k: u8, r: f32, c: Color) {
    match k {
        0 => {
            ell(p.x - r * 0.15, p.y, r * 0.85, r * 0.55, 0., c);
            fill(&[p + vec2(r * 0.5, 0.), p + vec2(r * 1.25, -r * 0.6), p + vec2(r * 1.25, r * 0.6)], c);
        }
        1 => fill(&star_pts(p.x, p.y, r * 1.1, 0.), c),
        _ => {
            for q in 0..=12 {
                let f = q as f32 / 12.;
                let a = 0.95 + f * 4.4;
                let z = r * (0.1 + 0.34 * (f * 3.1416).sin());
                ell(p.x + a.cos() * r * 0.62, p.y + a.sin() * r * 0.75, z, z, 0., c);
            }
        }
    }
}
fn dream(p: Vec2, k: u8, a: f32) {
    ell(p.x, p.y, 38., 36., 0., al(rgb(0xfff6cf), 0.45 * a));
    mark(p, k, 25., al(rgb(0xf0a030), a));
    mark(p, k, 20., al(rgb(0xfffbe6), a));
}
fn chime(c: Vec2, s: f32, t: f32) {
    ell(c.x, c.y, 17. * s, 4.4 * s, 0., pal(0xb8793f));
    for i in 0..4 {
        let b = (t * 2.2 + i as f32 * 1.4).sin() * 3.5;
        let x = c.x + (-12. + i as f32 * 8.) * s;
        ribbon(&[vec2(x, c.y), vec2(x + b * s, c.y + (26. + (i % 2) as f32 * 9.) * s)], 2.8 * s, 2.8 * s, pal(0xe8c078));
    }
}
/// bamboo that sings
fn chimes(x: f32, y: f32, t: f32, night: bool) {
    for i in 0..7 {
        let q = x - 78. + i as f32 * 25.;
        let hh = 170. + h01(i + x as i32) * 90.;
        let b = (t * 0.8 + i as f32 * 0.7).sin() * 9.;
        let v: Vec<Vec2> = (0..=6).map(|j| { let f = j as f32 / 6.; vec2(q + b * f * f, y + 6. - hh * f) }).collect();
        let d = |c: u32| if night { mix(pal(c), pal(0x3a3a66), 0.45) } else { pal(c) };
        ribbon(&v, 7., 5., d(0xfff9ea));
        ribbon(&v, 4.6, 3., d([0x7fae6a, 0x94bf74, 0x6d9f62][i as usize % 3]));
        for j in 1..6 {
            draw_line(v[j].x - 5., v[j].y, v[j].x + 5., v[j].y, 1.6, d(0x55804e));
            let s = if (i as usize + j) % 2 == 0 { 1. } else { -1. };
            ell(v[j].x + s * 13., v[j].y - 5., 13., 3.6, s * -0.45 + b * 0.01, d(0x8cc474));
        }
    }
    let c = vec2(x + 10., y - 150.);
    draw_line(c.x, c.y - 26., c.x, c.y, 1.6, pal(DARK));
    chime(c, 1., t);
}
fn water(x0: f32, x1: f32, t: f32, g: f32, see: f32, front: bool) {
    let (x0, x1) = (x0.max(SHORE.0 - 30.), x1.min(SHORE.1 + 30.));
    let a = if front { 0.55 - 0.2 * see } else { 1. };
    let mut x = x0;
    while x < x1 {
        for (d, s, c, e) in [(0., 0.9, [0xb8cfc4, 0x9fe0e4], if front { 0.7 } else { 1. }), (14., -0.7, [0x9ab8ae, 0x74c8d4], 1.), (60., 0.5, [0x7fa49c, 0x52aebf], 1.), (150., -0.4, [0x668a86, 0x3f92a8], 1.)] {
            let h = |x: f32| RIVER + d + if front { 6. } else { -8. } + (x * 0.018 + t * 1.6 * s + d).sin() * 4. + (x * 0.041 - t * s).sin() * 2.;
            let (p, q) = (vec2(x, h(x)), vec2((x + 16.).min(x1), h(x + 16.)));
            let col = al(mix(pal(c[0]), pal(c[1]), g), a * e);
            if front && d > 0. {
                continue;
            }
            draw_triangle(p, q, vec2(p.x, 1100.), col);
            draw_triangle(q, vec2(q.x, 1100.), vec2(p.x, 1100.), col);
            draw_line(p.x, p.y, q.x, q.y, 2.6, al(WHITE, 0.4));
        }
        x += 16.;
    }
}
fn clouds_below(cam: f32, x0: f32, x1: f32, t: f32, g: f32) {
    for r in 0..3 {
        let y = 660. + r as f32 * 46.;
        let par = 0.75 + r as f32 * 0.1;
        let off = cam * (1. - par);
        let i0 = ((x0 - off) / 120.) as i32 - 2;
        for i in i0..i0 + ((x1 - x0) / 120.) as i32 + 5 {
            let x = i as f32 * 120. + off + (t * 0.3 + i as f32).sin() * 10.;
            let q = 72. + h01(i * 3 + r) * 60.;
            ell(x, y + 60. + (t * 0.5 + i as f32 * 1.3).sin() * 5., q * 1.35, q, 0., mix(mix(pal(0xaeb4c6), pal(0xfdf3f4), g), WHITE, r as f32 * 0.12));
        }
    }
    draw_rectangle(x0, 800., x1 - x0, 900., mix(pal(0xb8bdcc), pal(0xfdf6f6), g));
}
