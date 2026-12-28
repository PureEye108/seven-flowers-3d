//! What lies on top of the picture: body and mind, the list, round buttons, words.
use crate::art::*;
use crate::kit::*;
use macroquad::prelude::*;

pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// A tired head cannot even read properly.
pub fn scramble(s: &str, mind: f32, t: f32) -> String {
    let bad = ((34. - mind) / 34.).clamp(0., 1.);
    if bad <= 0. {
        return s.into();
    }
    let mut c: Vec<char> = s.chars().collect();
    let q = (t * 2.5) as i32;
    for i in 1..c.len() {
        if c[i] != ' ' && c[i - 1] != ' ' && h01(i as i32 * 31 + q * 7) < bad * 0.55 {
            c.swap(i, i - 1);
        }
    }
    c.into_iter().collect()
}
/// thoughts at the edge of the picture
pub fn scribbles(mind: f32, t: f32) {
    let bad = ((38. - mind) / 38.).clamp(0., 1.);
    if bad > 0. {
        for i in 0..26 {
            let u = h01(i * 3 + 1);
            let c = match i % 4 {
                0 => vec2(u * W, -6.),
                1 => vec2(u * W, H + 6.),
                2 => vec2(-6., u * H),
                _ => vec2(W + 6., u * H),
            };
            let r = (60. + h01(i) * 90.) * bad;
            let v: Vec<Vec2> = (0..=34).map(|j| { let f = j as f32 / 34. * 6.283; c + vec2((f * 3. + t * 1.3 + i as f32).cos() * r, (f * 4. + t + i as f32 * 2.).sin() * r * 0.8) }).collect();
            ribbon(&v, 2., 2., al(rgb(0x5a4a66), 0.4 * bad));
        }
    }
}
/// (key, middle, size) of the round buttons: S, E, Space
pub const BTN: [(Vec2, f32); 3] = [(Vec2::new(1186., 622.), 54.), (Vec2::new(1066., 652.), 42.), (Vec2::new(1204., 494.), 40.)];
pub struct Hud<'a> {
    pub body: f32,
    pub mind: f32,
    pub gauge: (f32, f32),
    pub sitting: bool,
    pub tasks: Vec<(String, bool)>,
    pub col: u32,
    /// "@…" the guide speaks, "~…" somebody else, otherwise the child
    pub msg: &'a (String, f32),
    pub child: &'a str,
    pub girl: bool,
    pub guide: &'a str,
    pub hint: String,
    pub big: &'a (String, f32),
    pub gauges: bool,
}
impl Hud<'_> {
    pub fn draw(&self, k: &mut K) {
        let t = k.t;
        let win = |c: Vec2, f: f32, low: Color, back: Color, low2: bool| {
            let r = 42.;
            for (d, q) in [(9., 0.05), (5., 0.06)] {
                ell(c.x, c.y + d * 0.5, r + d, r + d, 0., al(rgb(0x4a5a70), q));
            }
            ell(c.x, c.y, r + 4., r + 4., 0., rgb(0xfffdf6));
            ell(c.x, c.y, r, r, 0., back);
            let n = 44;
            let top = |x: f32, s: f32| c.y + r - 2. * r * f + ((x * 0.09 + t * 2.1 * s).sin() * 2.4 + (x * 0.17 - t * 1.4).sin() * 1.2) * (4. * f * (1. - f)).max(0.).sqrt();
            for (sp, col) in [(-1., al(low, 0.45)), (1., low)] {
                let e = if sp < 0. { 3. } else { 0. };
                for i in 0..n {
                    let (x0, x1) = (-r + 2. * r * i as f32 / n as f32, -r + 2. * r * (i + 1) as f32 / n as f32);
                    let hh = |x: f32| (r * r - x * x).max(0.).sqrt();
                    let (a0, a1) = ((top(x0, sp) - e).clamp(c.y - hh(x0), c.y + hh(x0)), (top(x1, sp) - e).clamp(c.y - hh(x1), c.y + hh(x1)));
                    let (b0, b1) = (c.y + hh(x0), c.y + hh(x1));
                    draw_triangle(vec2(c.x + x0, a0), vec2(c.x + x1, a1), vec2(c.x + x0, b0), col);
                    draw_triangle(vec2(c.x + x1, a1), vec2(c.x + x1, b1), vec2(c.x + x0, b0), col);
                }
            }
            if low2 {
                let v: Vec<Vec2> = (0..=40).map(|j| c + Vec2::from_angle(j as f32 / 40. * 6.283) * (r + 9.)).collect();
                ribbon(&v, 2.4, 2.4, al(rgb(0xe2574c), 0.5 + 0.5 * (t * 4.).sin()));
            }
        };
        if self.gauges {
            let (a, b) = (vec2(66., 66.), vec2(172., 66.));
            win(a, self.gauge.0.clamp(0., 1.), rgb(0xe8935a), rgb(0xf3dcc4), self.body < 22.);
            let f = rgb(0x8f4a2c);
            ell(a.x - 2., a.y + 6., 9., 16., 0.12, f);
            for i in 0..5 {
                ell(a.x - 11. + i as f32 * 5.4, a.y - 17. + (i as f32 - 1.).abs() * 1.9, 3.6 - i as f32 * 0.35, 3.9 - i as f32 * 0.35, 0., f);
            }
            win(b, self.gauge.1.clamp(0., 1.), rgb(0x7cc0dc), rgb(0xd9dde2), self.mind < 30.);
            if self.mind > 40. {
                ell(b.x, b.y, 17., 18., 0., rgb(0xfff6e2));
                for s in [-1., 1.] {
                    ribbon(&[b + vec2(s * 7. - 4., -1.), b + vec2(s * 7., 1.5), b + vec2(s * 7. + 4., -1.)], 1.1, 1.1, rgb(DARK));
                }
                ribbon(&[b + vec2(-4., 7.), b + vec2(0., 9.), b + vec2(4., 7.)], 1.1, 1.1, rgb(DARK));
            } else {
                tangle(b, 0.95, t, 3);
            }
            for (s, x) in [(k.tr("Body", "Thân"), a.x), (k.tr("Mind", "Tâm"), b.x)] {
                let w = k.tw(s, 19.) + 20.;
                rrect(x - w / 2., 115., w, 26., 13., al(rgb(0xfffdf6), 0.82));
                k.ctext(s, x, 128., 19., rgb(DARK));
            }
        }
        // the list on a strip of paper
        let x = 890.;
        sheet(x - 6., 10., 318., 14. + 30. * self.tasks.len() as f32, 16., 0.93);
        for (i, (s, done)) in self.tasks.iter().enumerate() {
            let y = 32. + i as f32 * 30.;
            ell(x + 12., y, 7.5, 7.5, 0., if *done { mix(rgb(self.col), rgb(DARK), if self.col == 0xf3efe2 { 0.25 } else { 0. }) } else { rgb(0xd9cfc2) });
            let s = scramble(s, self.mind, t);
            let mut z = 20.;
            while k.tw(&s, z) > 278. {
                z -= 0.5;
            }
            k.text(&s, x + 27., y, z, al(rgb(DARK), if *done { 0.45 } else { 1. }));
        }
        let btn = |k: &mut K, c: Vec2, r: f32, col: Color, s: &str, key: &str| {
            let hot = k.m.distance(c) < r;
            let g = k.glide(c.x as i32 * 7 + c.y as i32, if hot && k.held { -0.8 } else if hot { 1. } else { 0. }, 13.);
            let r2 = r * (1. + 0.05 * g);
            for (d, q) in [(9., 0.05), (5., 0.06)] {
                ell(c.x, c.y + d * 0.5 + g, r2 + d * 0.8, r2 + d * 0.8, 0., al(rgb(0x4a5a70), q));
            }
            wash(c.x - r2, c.y - r2 - g, r2 * 2., r2 * 2., r2, mix(col, WHITE, 0.15 * g.max(0.)));
            k.ctext(s, c.x, c.y - 5. - g, r * 0.48, rgb(DARK));
            k.ctext(key, c.x, c.y + r * 0.42 - g, r * 0.3, al(rgb(DARK), 0.65));
        };
        let need = self.mind < 45. && !self.sitting;
        let pulse = if need { 5. * (t * 5.).sin().abs() } else { 0. };
        btn(k, BTN[0].0, BTN[0].1 + pulse, rgb(if need { 0xffd46a } else { 0xa9dcc4 }), if self.sitting { k.tr("Get up", "Dậy") } else { k.tr("Sit", "Ngồi") }, "S");
        btn(k, BTN[1].0, BTN[1].1, rgb(0xf6c9a0), k.tr("Do", "Làm"), "E");
        btn(k, BTN[2].0, BTN[2].1, rgb(0xcfe0f2), k.tr("Jump", "Nhảy"), "Space");
        if self.msg.1 > 0. {
            let a = smooth(0., 0.5, self.msg.1);
            let c0 = self.msg.0.chars().next().unwrap_or(' ');
            let s = self.msg.0.trim_start_matches(['@', '~']);
            let who = match c0 { '@' => self.guide, '~' => "", _ => self.child };
            let ls = k.wrap(s, 25., 560.);
            let ww = ls.iter().map(|l| k.tw(l, 25.)).fold(0., f32::max).max(150.) + 56.;
            let h = 30. + ls.len() as f32 * 34.;
            let (x, y) = (556., 36. + h / 2. - (1. - a) * 14.);
            sheet(x - ww / 2., y - h / 2., ww, h, 20., a);
            if !who.is_empty() {
                let nw = k.tw(who, 20.) + 26.;
                rrect(x - ww / 2. + 18., y - h / 2. - 17., nw, 29., 12., al(rgb(if c0 == '@' { 0x8a6a9c } else if self.girl { 0xe2574c } else { 0x3f8fb0 }), a));
                k.text(who, x - ww / 2. + 31., y - h / 2. - 3., 20., al(WHITE, a));
            }
            for (i, l) in ls.iter().enumerate() {
                k.ctext(l, x, y - h / 2. + 32. + i as f32 * 34., 25., al(rgb(DARK), a));
            }
        } else if !self.hint.is_empty() {
            label(k, &self.hint, 506., 678., 21., 0.95);
        }
        if self.big.1 > 0. {
            let a = (self.big.1 * 2.).min(1.) * ((3.6 - self.big.1) * 4.).clamp(0., 1.);
            let w = k.ttw(&self.big.0, 31.) + 80.;
            rrect(W / 2. - w / 2., 144., w, 58., 26., al(rgb(0x2f3b38), 0.62 * a));
            k.ttext(&self.big.0, W / 2., 172., 31., al(rgb(0xfff3cf), a));
        }
    }
}
