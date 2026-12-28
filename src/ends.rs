//! What happens when a flower opens: levels 2 to 7.
use crate::art::*;
use crate::friends::*;
use crate::hud::smooth;
use crate::kit::*;
use crate::lands::T2;
use crate::view::small_bird;
use crate::words::*;
use macroquad::prelude::*;

#[derive(Default)]
pub struct End {
    pub t: f32,
}
fn tt(k: &K, s: T2) -> &'static str {
    if k.vi { s.1 } else { s.0 }
}
fn ridge(y: f32, a: f32, s: f32, c: Color) {
    let h = |x: f32| y + (x * 0.005 + s).sin() * a + (x * 0.012 + s * 2.).sin() * a * 0.4;
    let mut x = 0.;
    while x < W {
        let (p, q) = (vec2(x, h(x)), vec2(x + 16., h(x + 16.)));
        draw_triangle(p - vec2(0., 7.), q - vec2(0., 7.), p, al(rgb(0x3a3034), 0.08));
        draw_triangle(q - vec2(0., 7.), q, p, al(rgb(0x3a3034), 0.08));
        draw_triangle(p, q, vec2(x, H), c);
        draw_triangle(q, vec2(x + 16., H), vec2(x, H), c);
        draw_line(p.x, p.y, q.x, q.y, 3., al(WHITE, 0.25));
        x += 16.;
    }
}
fn stem(x: f32, y: f32, h: f32, t: f32, r: f32, n: usize) -> Vec2 {
    let f = &FLOWERS[n - 1];
    let v: Vec<Vec2> = (0..=8).map(|j| { let q = j as f32 / 8.; vec2(x + (t * 0.9).sin() * 5. * q, y - h * q) }).collect();
    ribbon(&v, 8., 6., EDGE);
    ribbon(&v, 5., 3.6, rgb(0x5f9f5b));
    glow(v[8].x, v[8].y, r * 2.3, r * 2.3, al(mix(rgb(f.col), WHITE, 0.6), 0.8));
    flower(v[8], r, f.n, f.col, 1., 1., t * 0.03);
    v[8]
}
impl End {
    /// True when the page can be turned.
    pub fn show(&mut self, k: &mut K, n: usize, girl: bool, sits: u32, long: f32) -> bool {
        let was = self.t;
        self.t += k.dt;
        let t = self.t;
        let c = k.t;
        set_grey(0.);
        let at = |a: f32| was < a && t >= a;
        if at(2.2) {
            k.play_v(["boom", "boom", "gust", "light", "bowl", "petal"][n - 2], 0.9);
        }
        if at(5.) {
            k.play_v("petal", 0.5);
        }
        let me = NAMES[!girl as usize];
        let ground = |k: &K, c1: u32, c2: u32, c3: u32| {
            let _ = k;
            let mut x = 0.;
            while x < W {
                let h = |x: f32| 636. + (x * 0.008).sin() * 7.;
                let (p, q) = (vec2(x, h(x)), vec2(x + 16., h(x + 16.)));
                for (d, c) in [(0., c1), (6., c2), (32., c3)] {
                    draw_triangle(p + vec2(0., d), q + vec2(0., d), vec2(x, H), rgb(c));
                    draw_triangle(q + vec2(0., d), vec2(x + 16., H), vec2(x, H), rgb(c));
                }
                x += 16.;
            }
        };
        let home = vec2(262., 640.);
        let up = smooth(8.4, 10.6, t);
        let mut says: Vec<(f32, f32, T2)> = vec![];
        match n {
            2 => {
                vgrad(0., 0., W, H, rgb(0x34356a), rgb(0xd98a7a));
                for i in 0..60 {
                    ell(h01(i * 3) * W, h01(i * 7 + 1) * 360., 1.6, 1.6, 0., al(rgb(0xfff6d8), 0.4 + 0.4 * (c * 1.5 + i as f32).sin()));
                }
                ridge(470., 40., 1., rgb(0x5a4a78));
                ridge(540., 26., 3.4, rgb(0x4a3f66));
                for i in 0..6 {
                    let x = 430. + i as f32 * 150.;
                    house(vec2(x, 632.), 0.78, [0xc8a890, 0xb8a0a8, 0xc0a68c, 0xb8ae98, 0xc2a4a4, 0xb0a8b8][i], [0x8c5450, 0x6a6088, 0x8a6654, 0x745c7c, 0x8c585c, 0x64708c][i], 1.);
                    // one lantern after another lets go and flies up
                    let f = smooth(1.4 + i as f32 * 0.35, 4.6 + i as f32 * 0.2, t);
                    if f < 1. {
                        lantern(vec2(x + 62. + (f * 6.).sin() * 20., 560. - f * 420.), 0.7, (i % 3) as u8, 1., c);
                    }
                }
                ground(k, 0x9a8a88, 0x7c6e74, 0x4a4660);
                let s = smooth(4., 7., t);
                if s > 0. {
                    let q = t - 4.;
                    let far = smooth(7.6, 9.6, t);
                    let path = |f: f32| {
                        let u = q * 0.55 - f * 2.3;
                        let a = vec2(620. + u.cos() * 330., 250. + (u * 2.).sin() * 110.);
                        let b = vec2(560. - f * 500. + 40. * (q * 0.5).sin(), 300. + (f * 7. - q * 1.8).sin() * 46. + (q * 0.8).sin() * 16.);
                        a.lerp(b, far)
                    };
                    dragon(path, 1.15, c, s);
                    if up >= 1. {
                        let p = path(0.12) + vec2(0., -30.);
                        kid(p, 0.95, 1., Pose::Sit, girl, c, 0, 0.);
                        connect(p, 0.95, t - 10.6, c, 1.);
                    } else {
                        let p = home.lerp(path(0.12) + vec2(0., -30.), up) - vec2(0., (up * 3.14).sin() * 70.);
                        kid(p, 1.05, 1., if up > 0.02 { Pose::Jump } else { Pose::Stand }, girl, c, 0, 0.);
                    }
                } else {
                    kid(home, 1.05, 1., Pose::Sit, girl, c, 0, 0.);
                    connect(home, 1.05, 9., c, 1. - smooth(3., 4., t));
                }
                says = vec![(0.6, 3.2, ("The yellow flower is open. Look up…", "Bông hoa vàng đã nở. Nhìn lên kìa…")), (4., 7.4, ("The lanterns are holding hands!", "Những chiếc đèn đang nắm tay nhau!")), (8., 10.8, ("\"Climb on. I am only made of small lights.\"", "\"Lên đi. Ta chỉ là những ánh đèn nhỏ thôi.\""))];
            }
            3 => {
                vgrad(0., 0., W, H, rgb(0x9fd8dc), rgb(0xfdf0cc));
                for (r, a) in [(170., 0.2), (120., 0.3), (80., 1.)] {
                    ell(300., 190., r, r, 0., al(rgb(0xfff3c8), a));
                }
                ridge(380., 40., 1., rgb(0x9fd0ae));
                ridge(440., 26., 3.4, rgb(0x7dbd92));
                let sea = |y: f32, col: Color, s: f32| {
                    let mut x = 0.;
                    while x < W {
                        let h = |x: f32| y + (x * 0.014 + c * s).sin() * 5. + (x * 0.031 - c).sin() * 2.;
                        let (p, q) = (vec2(x, h(x)), vec2(x + 16., h(x + 16.)));
                        draw_triangle(p, q, vec2(x, H), col);
                        draw_triangle(q, vec2(x + 16., H), vec2(x, H), col);
                        draw_line(p.x, p.y, q.x, q.y, 2.6, al(WHITE, 0.45));
                        x += 16.;
                    }
                };
                sea(478., rgb(0x9fe0e4), 1.2);
                let rise = smooth(2.4, 6.4, t);
                let p = vec2(760. - 110. * smooth(10., 12.4, t), 560.);
                let mx = p.x;
                turtle(p, 1.05, rise, c, smooth(4.2, 5.2, t));
                // the market goes with it
                for i in 0..5 {
                    let x = mx + (i as f32 - 2.) * 96.;
                    let y0 = 500. + (c * 1.3 + i as f32).sin() * 4.;
                    let y1 = 560. + (1. - rise) * 200. - 30. - 128. * (1. - ((x - mx) / 268.).powi(2)).max(0.).sqrt();
                    let y = y0.min(y1 - 14.);
                    person(vec2(x - 14., y + 2.), 0.6, if i % 2 == 0 { 1. } else { -1. }, [0xb0705a, 0x6f8fc0, 0xd9804a, 0xc07a8a, 0x7aa86a][i], [Hat::Leaf, Hat::Old, Hat::Bun, Hat::Leaf, Hat::No][i], Mood::Happy, c + i as f32);
                    boat_hull(vec2(x, y), 40., [0x9c6a48, 0x7a8a6a, 0xa87a50, 0x6a8090, 0x9c6a48][i], (c + i as f32).sin() * 0.03);
                }
                sea(586., al(rgb(0x74c8d4), 0.8), -0.9);
                sea(640., al(rgb(0x52aebf), 0.9), 0.7);
                if (2.4..5.5).contains(&t) {
                    for i in 0..20 {
                        let f = (c * 0.9 + h01(i)) % 1.;
                        ell(460. + h01(i + 7) * 620., 590. - (f * 3.14).sin() * 90., 5., 7., 0., al(rgb(0xd4f4fb), 1. - f));
                    }
                }
                toon(vec2(170., 660.), 1., 1., 0., |p| p.ell(0., 26., 190., 44., 0., rgb(0x86bd62)));
                stem(92., 640., 150., c, 66., 3);
                let from = vec2(236., 646.);
                let to = p + vec2(-322., -118.) * 1.05 + vec2(0., (c * 0.9).sin() * 3.);
                let q = from.lerp(to, up) - vec2(0., (up * 3.14).sin() * 80.);
                let sit = t < 3. || up >= 1.;
                kid(q, 1., 1., if sit { Pose::Sit } else if up > 0.02 { Pose::Jump } else { Pose::Stand }, girl, c, 0, 0.);
                connect(q, 1., if up >= 1. { t - 10.6 } else { 9. }, c, if up >= 1. { 1. } else { 1. - smooth(2.4, 3., t) });
                says = vec![(0.6, 2.8, ("The green flower is open. The river holds its breath…", "Bông hoa xanh lá đã nở. Dòng sông nín thở…")), (3.6, 7., ("It was here all the time. It carried everybody.", "Cụ vẫn ở đây suốt. Cụ cõng tất cả mọi người.")), (7.8, 10.8, ("\"I never said anything. Nobody was quiet enough.\"", "\"Ta có nói gì đâu. Chẳng ai đủ yên để nghe.\""))];
            }
            4 => {
                vgrad(0., 0., W, H, rgb(0x9cc8ee), rgb(0xffe6e8));
                for (r, a) in [(180., 0.2), (128., 0.3), (86., 1.)] {
                    ell(940., 200., r, r, 0., al(rgb(0xfff4e4), a));
                }
                ridge(420., 70., 1., rgb(0xb3bfe0));
                ridge(520., 50., 3.4, rgb(0x94a2c8));
                let fly = smooth(8., 12., t);
                for r in 0..3 {
                    for i in 0..14 {
                        let x = (i as f32 * 120. - c * (14. + r as f32 * 16.) * (1. + fly * 2.)).rem_euclid(1680.) - 200.;
                        let q = 78. + h01(i * 3 + r) * 60.;
                        ell(x, 640. + r as f32 * 40. + fly * 40., q * 1.4, q * 0.9, 0., mix(rgb(0xf6e4ee), WHITE, r as f32 * 0.4));
                    }
                }
                let land = |d: f32| {
                    toon(vec2(170. - fly * 700., 660. + d), 1., 1., 0., |p| p.ell(0., 60., 300., 80., 0., rgb(0x8fbf72)));
                };
                land(0.);
                stem(100. - fly * 700., 640., 160., c, 70., 4);
                for (i, (x, q)) in [(330., 0), (392., 1)].iter().enumerate() {
                    let at = vec2(x - fly * 700., 634. + i as f32 * 5.);
                    if *q == 0 { person(at, 0.8, 1., 0xf0b45a, Hat::Bun, Mood::Happy, c) } else { goat(at, 0.9, 1., 0., false, c) }
                }
                let come = smooth(2.4, 6.4, t);
                let p = vec2(1500., 40.).lerp(vec2(640. - 200. * smooth(10., 12.4, t), 420.), come) + vec2((c * 0.5).sin() * 22., (c * 1.1).sin() * 14.);
                crane(p, 1.55, 1., c);
                let to = p + vec2(-8., -18.);
                let from = vec2(248., 640.);
                let q = from.lerp(to, up) - vec2(0., (up * 3.14).sin() * 90.);
                let sit = t < 4. || up >= 1.;
                kid(q, 1., 1., if sit { Pose::Sit } else if up > 0.02 { Pose::Jump } else { Pose::Stand }, girl, c, 0, 0.);
                connect(q, 1., if up >= 1. { t - 10.6 } else { 9. }, c, if up >= 1. { 1. } else { 1. - smooth(3., 4., t) });
                says = vec![(0.6, 3.2, ("The rose flower is open. The wind lies down like a dog.", "Bông hoa hồng đã nở. Gió nằm xuống ngoan như chú chó.")), (4., 7.4, ("That was no storm. Those were wings.", "Đó đâu phải bão. Đó là đôi cánh.")), (8., 10.8, ("\"I was afraid of you, too,\" says the crane.", "\"Tôi cũng sợ bạn mà,\" chim hạc nói."))];
            }
            5 => {
                vgrad(0., 0., W, H, rgb(0x6fb6ea), rgb(0xf6f6ee));
                for (r, a) in [(180., 0.2), (128., 0.3), (84., 1.)] {
                    ell(640., 210., r, r, 0., al(rgb(0xfff6d8), a));
                }
                ridge(500., 46., 1.2, rgb(0xa3cfe4));
                ridge(566., 30., 3.4, rgb(0x8cc6b4));
                ground(k, 0xb7dc8c, 0x86bd62, 0x966c50);
                let f = smooth(3.4, 7.4, t);
                let n = 150;
                let mid = vec2(620. - 90. * smooth(10., 12.4, t) + (c * 0.4).sin() * 50., 260. + (c * 0.8).sin() * 18.);
                for i in 0..n {
                    let a = h01(i as i32) * 6.283 + c * (0.5 + 0.4 * h01(i as i32 + 3));
                    let far = 340. - 200. * smooth(0., 3.4, t);
                    let loose = vec2(650. + a.cos() * (far + h01(i as i32 + 8) * 420.), 270. + a.sin() * (90. + h01(i as i32 + 5) * 170.)) + vec2(0., -700. * (1. - smooth(-0.5, 2.6, t - h01(i as i32 + 4))));
                    let shape = mid + great_bird(i, n, c) * 1.12;
                    let p = loose.lerp(shape, smooth(h01(i as i32 + 60) * 0.35, 0.65 + h01(i as i32 + 60) * 0.35, f));
                    small_bird(p, 0.62, c + i as f32, [0x3f7fc0, 0x5aa0e0, 0x8fc4ee, 0x4a8fd0][i % 4]);
                }
                stem(110., 640., 160., c, 74., 5);
                // both villages, one song
                for i in 0..6 {
                    let x = [400., 470., 540., 880., 950., 1020.][i];
                    person(vec2(x, 640.), 0.86, if i < 3 { 1. } else { -1. }, [0xd0604e, 0xe0905a, 0xe0b05a, 0x4a78b0, 0x6a9ac0, 0x7a8ac8][i], [Hat::Old, Hat::Bun, Hat::Leaf, Hat::Old, Hat::Bun, Hat::No][i], Mood::Happy, c + i as f32);
                }
                let q = vec2(250., 642.);
                kid(q, 1.08, 1., Pose::Sit, girl, c, 0, 0.);
                connect(q, 1.08, 9., c, 1.);
                says = vec![(0.6, 3.2, ("The blue flower is open. It takes its petals off its ears.", "Bông hoa xanh đã nở. Nó thôi bịt tai rồi.")), (3.8, 7.4, ("A hundred birds…", "Một trăm con chim…")), (7.6, 10.8, ("…and one bird.", "…và một con chim."))];
            }
            6 => {
                let l = smooth(2.5, 8., t);
                vgrad(0., 0., W, H, mix(rgb(0x2c2d5c), rgb(0xb9b4ea), l), mix(rgb(0x5a5490), rgb(0xfff2dc), l));
                for i in 0..60 {
                    ell(h01(i * 3) * W, h01(i * 7 + 1) * 420., 1.7, 1.7, 0., al(WHITE, (0.4 + 0.4 * (c * 1.5 + i as f32).sin()) * (1. - 0.6 * l)));
                }
                for (r, a) in [(200., 0.2), (140., 0.3), (92., 1.)] {
                    ell(660., 190., r, r, 0., al(rgb(0xfffbe8), a));
                }
                for i in 0..26 {
                    let r = 50. + h01(i) * 60.;
                    ell(i as f32 * 54. - 30., 690. + h01(i + 5) * 40., r * 1.5, r * 0.8, 0., mix(rgb(0x8a8cc0), rgb(0xfdf8ff), 0.3 + 0.7 * l));
                }
                door(vec2(960., 646.), 96. + 0. * l, 1., c);
                stem(110., 650., 170., c, 82., 6);
                let q = vec2(470., 646.);
                let go = smooth(3.2, 7.2, t);
                let sit = go >= 1.;
                let sx = 940. - go * 330.;
                shadow(vec2(sx, 646.), 1.08, -1., sit, t * 9., smooth(6.6, 9., t), girl, c);
                kid(q, 1.08, 1., Pose::Sit, girl, c, 0, 0.);
                connect(q, 1.08, 9., c, 1.);
                if t > 8.4 {
                    connect(vec2(sx, 646.), 1.08, t - 8.4, c, 1.);
                }
                says = vec![(0.6, 3.2, ("The white flower is open. It has only two petals. Two are enough.", "Bông hoa trắng đã nở. Nó chỉ có hai cánh. Hai là đủ.")), (3.8, 7., ("Somebody is coming through the small door.", "Có ai đó bước qua cánh cửa nhỏ.")), (7.6, 10.8, ("\"I carried the bag when you slept,\" says the shadow.", "\"Lúc bạn ngủ, tôi xách túi hộ đấy,\" cái bóng nói."))];
            }
            _ => {
                vgrad(0., 0., W, H, rgb(0xf9c99c), rgb(0xfff3d8));
                for (r, a) in [(330., 0.16), (240., 0.22), (160., 0.9)] {
                    ell(560., 270., r, r, 0., al(rgb(0xfff6d0), a));
                }
                ridge(430., 44., 1., rgb(0xcfd3a4));
                ridge(510., 30., 3.4, rgb(0xb4cc8e));
                dragon(|f| vec2(330. - f * 420. + (c * 0.4).sin() * 40., 120. + (f * 8. - c * 1.6).sin() * 34.), 0.8, c, smooth(1., 4., t));
                crane(vec2(745. + (c * 0.4).sin() * 16., 112. + (c * 0.8).sin() * 12.), 0.7, -1., c);
                for q in 0..70 {
                    let g = great_bird(q, 70, c) * 0.5;
                    small_bird(vec2(170., 292.) + g + vec2((c * 0.5).cos() * 26., 0.), 0.4, c + q as f32, [0x5aa0e0, 0x8fc4ee, 0x4a80c8][q as usize % 3]);
                }
                let o = smooth(0., 6., t);
                let m = vec2(560., 330.);
                let v: Vec<Vec2> = (0..=8).map(|j| { let q = j as f32 / 8.; vec2(560. + (q * 5.).sin() * 6., 640. - 310. * q) }).collect();
                ribbon(&v, 11., 8., EDGE);
                ribbon(&v, 7.5, 5., rgb(0x5f9f5b));
                glow(m.x, m.y, 330. * o, 330. * o, al(rgb(0xfff3c8), 0.9));
                flower(m, 120. + 60. * o, 1000, FLOWERS[6].col, 1., 0.4 + 0.6 * o, c * 0.03);
                elephant(vec2(196., 628.), 0.5, 1., 1., 1., 0.5 + 0.5 * (c * 0.7).sin(), c);
                meadow_back(vec2(196., 628.), 0.5, 1., c, true);
                turtle(vec2(960., 624.), 0.44, 1., c, 1.);
                ground(k, 0xb7dc8c, 0x86bd62, 0x966c50);
                for i in 0..36 {
                    let x = i as f32 * 36. + h01(i) * 20.;
                    flower(vec2(x, 672. + h01(i + 9) * 34.), 8., 5, [0xf6a6b8, 0xfff0d0, 0xf7c35a, 0xb9a5e6, 0x9fd0f0][i as usize % 5], 1., 1., i as f32);
                }
                let rows: [(f32, u32, Hat); 6] = [(330., 0x8c5a4a, Hat::Old), (400., 0xa4566a, Hat::Leaf), (760., 0x6a8a5a, Hat::Leaf), (836., 0x4a6f9c, Hat::Cap), (912., 0xf0b45a, Hat::Bun), (1000., 0x7a8a9c, Hat::Old)];
                for (i, (x, s, h)) in rows.iter().enumerate() {
                    person(vec2(*x, 646. + (i % 2) as f32 * 10.), if i == 4 { 0.8 } else { 0.96 }, 1., *s, *h, Mood::Sit, c + i as f32);
                }
                goat(vec2(1080., 650.), 0.8, -1., 0., false, c);
                granny(vec2(470., 652.), 1., c, false);
                shadow(vec2(668., 654.), 1.02, 1., true, 0., 1., girl, c);
                let q = vec2(566., 662.);
                kid(q, 1.12, 1., Pose::Sit, girl, c, 0, 0.3);
                connect(q, 1.12, 9., c, 1.);
                if at(1.) || at(3.) || at(5.) {
                    confetti_soft(k);
                }
                says = vec![(0.6, 4., ("All seven.", "Cả bảy bông.")), (4.4, 7.8, ("Granny: You see? Nothing. And look what came of it.", "Bà: Thấy chưa? Chẳng làm gì cả. Mà xem này."))];
            }
        }
        k.draw_parts();
        for (a, b, s) in says {
            if t > a && t < b {
                let q = ((t - a) * 3.).min(1.) * ((b - t) * 3.).min(1.);
                label(k, tt(k, s), if n == 7 { 560. } else { W / 2. }, if n == 7 { 44. } else { 60. }, 27., q);
            }
        }
        let start = if n == 7 { 8.4 } else { 12.4 };
        if t > start {
            let a = ((t - start) * 1.5).min(1.);
            let f = &FLOWERS[n - 1];
            let s1 = tt(k, LAST[n]).replace("{}", me);
            let s2 = if n == 7 {
                let l = long.round() as i32;
                if k.vi { format!("Lần cuối, bạn đã ngồi yên {l} giây.") } else { format!("You sat still for {l} seconds at the end.") }
            } else if k.vi {
                format!("Ở đây {me} đã ngồi xuống {sits} lần.")
            } else if sits == 1 {
                format!("{me} sat down once here.")
            } else {
                format!("{me} sat down {sits} times here.")
            };
            let (l1, l2) = (k.wrap(&s1, 23., 350.), k.wrap(&s2, 21., 350.));
            let head = k.wrap(tt(k, f.name), 34., 350.);
            let h = 60. + head.len() as f32 * 40. + l1.len() as f32 * 31. + l2.len() as f32 * 28. + 96.;
            sheet(836., 46., 410., h, 28., a);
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
            return pbtn(k, 1041., 46. + h - 48., 220., 54., l, rgb(0xa9dcc4)) || is_key_pressed(KeyCode::Enter);
        }
        false
    }
}
fn confetti_soft(k: &mut K) {
    for i in 0..26 {
        let c = [0xe2574c, 0xf5b93a, 0x5fae62, 0xd9487a, 0x4f9fd8, 0xfffdf4, 0xb79ae0][i % 7];
        k.parts.push(Part { p: vec2(rand::gen_range(200., 920.), rand::gen_range(-60., 60.)), v: vec2(rand::gen_range(-30., 30.), rand::gen_range(20., 80.)), life: 5., max: 5., r: rand::gen_range(6., 10.), c: rgb(c), g: 26., kind: 2 });
    }
}
