//! People, animals and things of levels 2 to 7.
use crate::art::*;
use crate::kit::*;
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Hat {
    No,
    Leaf,
    Bun,
    Old,
    Cap,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Mood {
    Calm,
    Think,
    Shout,
    Afraid,
    Happy,
    /// walking, with the step
    Go(f32),
    /// cross-legged, open hands on the knees
    Sit,
}
/// Somebody of the valley. `at` = the ground between the feet.
pub fn person(at: Vec2, sc: f32, fx: f32, shirt: u32, hat: Hat, mood: Mood, t: f32) {
    let skin = rgb(0xeab98f);
    let sh = rgb(shirt);
    let pants = rgb(0x5a5468);
    let hr = rgb(if hat == Hat::Old { 0xdad6d8 } else { 0x3a2c30 });
    let b = (t * 1.7).sin() * 0.8;
    let sit = mood == Mood::Sit;
    let dy = if sit { 20. } else if mood == Mood::Afraid { 12. } else { 0. };
    let head = |p: &Pen| {
        let y = -78. + dy + b;
        if hat == Hat::Bun {
            p.ell(-4., y - 18., 8., 7., 0., hr);
        }
        p.ell(-1., y - 2., 17.5, 17., 0., hr);
        p.ell(2., y + 3., 15., 14., 0., skin);
        if hat == Hat::Old {
            p.ell(4., y + 15., 9., 8., 0., hr);
        } else {
            p.d_poly(&[(-16., y), (-14., y - 13.), (0., y - 18.), (13., y - 13.), (17., y - 2.), (9., y - 7.), (-8., y - 6.)], hr);
        }
        for s in [-5.5, 6.] {
            match mood {
                Mood::Afraid | Mood::Sit => p.d_line(&[(3. + s - 3., y + 3.), (3. + s, y + 5.), (3. + s + 3., y + 3.)], 0.9, rgb(DARK)),
                Mood::Happy => p.d_line(&[(3. + s - 3., y + 4.), (3. + s, y + 1.5), (3. + s + 3., y + 4.)], 0.9, rgb(DARK)),
                _ => p.d_ell(3. + s, y + 3., 1.9, 2.5, 0., rgb(DARK)),
            }
            p.d_ell(3. + s * 1.6, y + 8., 3., 2., 0., al(rgb(0xf08a76), 0.55));
        }
        match mood {
            Mood::Shout => p.d_ell(4., y + 10., 4., 2.5 + (t * 13.).sin().abs() * 3., 0., rgb(0x9c4a4a)),
            Mood::Afraid | Mood::Think => p.d_line(&[(0., y + 11.5), (3., y + 10.), (6., y + 11.5)], 0.9, rgb(DARK)),
            _ => p.d_line(&[(-1., y + 9.5), (3., y + 12.), (7., y + 9.5)], 0.9, rgb(DARK)),
        }
        match hat {
            Hat::Leaf => {
                p.poly(&[(-29., y - 5.), (1., y - 30.), (31., y - 5.)], rgb(0xf0dca8));
                p.d_line(&[(-14., y - 14.), (16., y - 14.)], 0.7, rgb(0xcdb47c));
                p.d_line(&[(-22., y - 9.), (24., y - 9.)], 0.7, rgb(0xcdb47c));
            }
            Hat::Cap => {
                p.poly(&[(-16., y - 6.), (-13., y - 19.), (6., y - 22.), (17., y - 8.)], rgb(0x4a6f9c));
                p.poly(&[(8., y - 9.), (27., y - 5.), (17., y - 3.)], rgb(0x3b5a80));
            }
            _ => {}
        }
    };
    if sit {
        toon(at, sc, 1., 0., |p| {
            p.poly(&[(-14., -44. + b), (14., -44. + b), (19., -11.), (-19., -11.)], sh);
            p.limb(&[(-9., -10.), (-34., -6.)], 7.5, pants);
            p.limb(&[(9., -10.), (34., -6.)], 7.5, pants);
            p.limb(&[(-34., -4.), (6., 0.)], 6.5, pants);
            p.limb(&[(34., -4.), (-6., 1.)], 6.5, pants);
            for s in [-1f32, 1.] {
                p.limb(&[(s * 15., -39. + b), (s * 25., -27.), (s * 32., -16.)], 4., skin);
                p.limb(&[(s * 14., -40. + b), (s * 21., -31.)], 5.8, sh);
                p.ell(s * 37., -16., 6.5, 3.6, 0., skin);
                p.d_ell(s * 38., -16.6, 3.6, 1.7, 0., mix(skin, WHITE, 0.45));
            }
            head(p);
        });
        return;
    }
    let (ph, mv) = if let Mood::Go(w) = mood { (w, 1.) } else { (0., 0.) };
    let sw = ph.sin() * 11. * mv;
    toon(at, sc, fx, if mood == Mood::Shout { 0.06 * fx } else { 0. }, |p| {
        if mood == Mood::Afraid {
            // knees drawn up, arms round them
            p.ell(-3., -18., 17., 20., 0.1, sh);
            p.limb(&[(-4., -8.), (15., -26.), (15., -4.)], 6.5, pants);
            head(p);
            p.limb(&[(-6., -36.), (10., -26.), (20., -22.)], 4., skin);
            p.limb(&[(-6., -36.), (4., -30.)], 5.4, sh);
            return;
        }
        match mood {
            Mood::Shout | Mood::Happy => {
                let u = (t * 7.).sin() * 4.;
                p.limb(&[(-10., -52. + b), (-22., -60.), (-26., -76. + u)], 4., skin);
                p.limb(&[(-10., -52. + b), (-17., -56.)], 5.6, sh);
            }
            _ => p.limb(&[(-10., -52. + b), (-15. - sw * 0.4, -40.), (-15. - sw * 0.8, -29.)], 4., mix(skin, rgb(0xb98a68), 0.3)),
        }
        p.limb(&[(-5., -26.), (-5. - sw, -4.)], 5.8, mix(pants, BLACK, 0.1));
        p.limb(&[(5., -26.), (5. + sw, -4.)], 5.8, pants);
        p.poly(&[(-11., -60. + b), (11., -60. + b), (16., -20.), (-16., -20.)], sh);
        head(p);
        match mood {
            Mood::Think => {
                p.limb(&[(9., -52. + b), (20., -46.), (11., -61. + b)], 4., skin);
                p.limb(&[(9., -52. + b), (16., -48.)], 5.6, sh);
            }
            Mood::Shout | Mood::Happy => {
                let u = (t * 7. + 1.).sin() * 4.;
                p.limb(&[(10., -52. + b), (22., -60.), (27., -76. + u)], 4., skin);
                p.limb(&[(10., -52. + b), (17., -56.)], 5.6, sh);
            }
            _ => {
                p.limb(&[(10., -52. + b), (15. + sw * 0.4, -40.), (15. + sw * 0.8, -29.)], 4., skin);
                p.limb(&[(10., -52. + b), (13. + sw * 0.2, -44.)], 5.6, sh);
            }
        }
    });
}
pub fn house(at: Vec2, sc: f32, wall: u32, roof: u32, lit: f32) {
    toon(at, sc, 1., 0., |p| {
        p.poly(&[(-74., -84.), (74., -84.), (74., 2.), (-74., 2.)], rgb(wall));
        p.poly(&[(-98., -78.), (-78., -92.), (-56., -138.), (56., -138.), (78., -92.), (98., -78.)], rgb(roof));
        for i in 0..7 {
            let q = -48. + i as f32 * 16.;
            p.d_line(&[(q, -134.), (q * 1.55, -82.)], 1., dark(rgb(roof), 0.2));
        }
        let win = mix(rgb(0x6a7a8c), rgb(0xffdf8a), lit);
        p.d_poly(&[(-20., -56.), (16., -56.), (16., 2.), (-20., 2.)], rgb(0x7a5238));
        for x in [-60., 32.] {
            p.d_poly(&[(x, -62.), (x + 28., -62.), (x + 28., -34.), (x, -34.)], win);
            p.d_line(&[(x + 14., -62.), (x + 14., -34.)], 1.1, rgb(0x7a5238));
            p.d_line(&[(x, -48.), (x + 28., -48.)], 1.1, rgb(0x7a5238));
        }
    });
}
/// 0 fish, 1 star, 2 moon
pub fn lantern(at: Vec2, sc: f32, shape: u8, lit: f32, t: f32) {
    if lit > 0. {
        let f = 1. + 0.05 * (t * 7. + at.x).sin();
        glow(at.x, at.y, 120. * sc * f, 110. * sc * f, al(rgb(0xffc860), 0.75 * lit));
    }
    let c = [0xf08a4a, 0xf2c23c, 0x8fb8e8][shape as usize % 3];
    let c = mix(mix(rgb(c), rgb(0x8a8a98), 0.45), mix(rgb(c), rgb(0xfff0b0), 0.25), lit);
    let k = dark(c, 0.28);
    toon(at, sc, 1., (t * 1.3 + at.x).sin() * 0.06, |p| {
        p.limb(&[(0., -46.), (0., -24.)], 0.9, rgb(0x5a4038));
        match shape {
            0 => {
                p.poly(&[(20., 0.), (40., -16.), (36., 0.), (40., 16.)], k);
                p.ell(0., 0., 28., 18., 0., c);
                p.d_ell(-15., -4., 3.4, 3.4, 0., rgb(DARK));
                for x in [-2., 8., 17.] {
                    p.d_line(&[(x, -10.), (x + 4., 0.), (x, 10.)], 1.1, k);
                }
            }
            1 => {
                let v: Vec<(f32, f32)> = star_pts(0., 1., 29., 0.).iter().map(|q| (q.x, q.y)).collect();
                p.poly(&v, c);
                for i in 0..5 {
                    p.d_line(&[(0., 1.), v[i * 2]], 1., k);
                }
            }
            _ => {
                let mut v: Vec<(f32, f32)> = (0..=14).map(|i| { let a = 0.75 + i as f32 / 14. * 4.8; (a.cos() * 25., a.sin() * 25.) }).collect();
                v.extend((0..=10).rev().map(|i| { let a = 1.25 + i as f32 / 10. * 3.8; (9. + a.cos() * 18., a.sin() * 18.) }));
                // the moon is hollow on one side: drawn as beads, so it stays clean
                for q in 0..=14 {
                    let f = q as f32 / 14.;
                    let a = 0.95 + f * 4.4;
                    let r = 3. + 9. * (f * 3.1416).sin();
                    p.ell(a.cos() * 17., a.sin() * 19., r, r, 0., c);
                }
                p.d_ell(-13., -3., 1.9, 2.3, 0., rgb(DARK));
                let _ = v;
            }
        }
        for x in [-4., 0., 4.] {
            p.limb(&[(x, 22.), (x * 1.4 + (t * 2.).sin() * 1.5, 38.)], 1., rgb(0xe2574c));
        }
    });
}
pub fn fire(at: Vec2, sc: f32, t: f32) {
    let w = (t * 9.).sin() * 0.12;
    glow(at.x, at.y - 12. * sc, 74. * sc, 74. * sc, al(rgb(0xffc060), 0.7));
    for (r, c) in [(1., 0xf0793a), (0.66, 0xffb83c), (0.34, 0xfff3c0)] {
        let v: Vec<Vec2> = (0..=20)
            .map(|i| {
                let a = i as f32 / 20. * 6.283;
                let (x, y) = (a.sin(), -a.cos());
                let up = ((-y + 1.) / 2.).max(0.);
                at + vec2(x * (1. - (1. - y) * 0.42).max(0.02) * 14. + w * 30. * (1. - y) * 0.5, y * 15. - 10. - 13. * up.powi(2)) * sc * r
            })
            .collect();
        fill(&v, rgb(c));
    }
}
/// Head first, then the body follows the path of `at(f)`, f = 0 head .. 1 tail.
pub fn dragon(path: impl Fn(f32) -> Vec2, sc: f32, t: f32, show: f32) {
    let n = 17;
    let cs = [0xe2574c, 0xf5a83a, 0xf2c94c, 0x8fcf8a, 0x7fb8e8, 0xb79ae0];
    let m = ((n as f32) * show) as usize;
    for i in (1..=m).rev() {
        let f = i as f32 / n as f32;
        let p = path(f);
        let r = (33. - 17. * f) * sc;
        glow(p.x, p.y, r * 3.2, r * 3.2, al(rgb(0xffd070), 0.3));
        let c = rgb(cs[i % 6]);
        toon(p, 1., 1., (t * 2. + f * 8.).sin() * 0.1, |q| {
            // little fin
            q.poly(&[(-r * 0.35, -r * 0.8), (0., -r * 1.55), (r * 0.35, -r * 0.8)], rgb(0xffe9b0));
            q.ell(0., 0., r, r * 0.88, 0., c);
            q.d_ell(0., 0., r * 0.55, r * 0.8, 0., mix(c, rgb(0xfff3c0), 0.45));
            q.d_ell(0., 0., r * 0.2, r * 0.8, 0., mix(c, rgb(0xfff3c0), 0.75));
        });
        if i == n {
            for a in [-0.5, 0., 0.5f32] {
                let d = (p - path((i - 1) as f32 / n as f32)).normalize_or_zero();
                ribbon(&[p, p + Vec2::from_angle(d.y.atan2(d.x) + a) * 42. * sc], 7. * sc, 1., rgb(0xe2574c));
            }
        }
    }
    let (h, nx) = (path(0.), path(0.06));
    let fx = if h.x < nx.x { -1. } else { 1. };
    glow(h.x, h.y, 130. * sc, 120. * sc, al(rgb(0xffd890), 0.6));
    toon(h, sc, fx, ((h.y - nx.y) / (h.x - nx.x).abs().max(20.)).clamp(-0.5, 0.5) * fx, |p| {
        // mane
        for i in 0..7 {
            let a = 1.9 + i as f32 * 0.42;
            p.ell(-8. + a.cos() * 32., a.sin() * 32., 13., 9., a, rgb(if i % 2 == 0 { 0xf5a83a } else { 0xf2c94c }));
        }
        for s in [-10., 4.] {
            p.limb(&[(s, -26.), (s - 12., -46.), (s - 6., -60.)], 3.6, rgb(0xfff0c8));
        }
        p.ell(0., 0., 36., 30., 0., rgb(0xe2574c));
        p.ell(30., 9., 23., 16., 0., rgb(0xf0785e));
        p.d_ell(45., 3., 2.6, 2.6, 0., rgb(0x8c3a34));
        p.d_line(&[(14., 18.), (32., 21.), (50., 15.)], 1.6, rgb(0x8c3a34));
        for (y, k) in [(8., 0.), (14., 1.)] {
            p.limb(&[(48., y), (66., y + 8. + (t * 3. + k).sin() * 5.), (82., y + (t * 3. + k).sin() * 8.)], 1.5, rgb(0xf2c94c));
        }
        p.d_ell(10., -11., 10., 11., 0., WHITE);
        p.d_ell(13., -10., 5.4, 6.6, 0., rgb(DARK));
        p.d_ell(15., -13., 1.9, 1.9, 0., WHITE);
        p.d_ell(8., 9., 8., 5., 0., al(rgb(0xffb0a0), 0.7));
    });
}
/// Things people have: 0 rice, 1 hat, 2 lamp, 3 blanket, 4 flute, 5 pumpkin, 6 corn, 7 fish
pub fn goods(at: Vec2, k: u8, sc: f32) {
    toon(at, sc, 1., 0., |p| match k {
        0 => {
            p.ell(0., -11., 13., 7., 0., WHITE);
            p.poly(&[(-16., -9.), (16., -9.), (9., 5.), (-9., 5.)], rgb(0x6f9fd0));
        }
        1 => {
            p.poly(&[(-23., 4.), (0., -18.), (23., 4.)], rgb(0xf0dca8));
            p.d_line(&[(-12., -5.), (12., -5.)], 0.8, rgb(0xc9ae74));
        }
        2 => {
            p.limb(&[(-7., -16.), (0., -25.), (7., -16.)], 1.3, rgb(0x6a5a50));
            p.poly(&[(-9., -16.), (9., -16.), (11., 5.), (-11., 5.)], rgb(0xffdf8a));
            p.d_line(&[(-10., -15.), (10., -15.)], 2., rgb(0x6a5a50));
            p.d_line(&[(-11., 4.), (11., 4.)], 2., rgb(0x6a5a50));
            p.d_ell(0., -4., 3., 5.5, 0., rgb(0xf08a3a));
        }
        3 => {
            p.poly(&[(-17., -13.), (17., -13.), (17., 5.), (-17., 5.)], rgb(0xd97a94));
            p.d_line(&[(-16., -7.), (16., -7.)], 1.7, rgb(0xfff0e0));
            p.d_line(&[(-16., -1.), (16., -1.)], 1.7, rgb(0xfff0e0));
        }
        4 => {
            p.limb(&[(-22., 3.), (22., -13.)], 3.4, rgb(0xd9a85a));
            for i in 0..4 {
                p.d_ell(-6. + i as f32 * 7., -3. - i as f32 * 2.5, 1.4, 1.4, 0., rgb(0x6a4a30));
            }
        }
        5 => {
            p.limb(&[(0., -14.), (3., -20.)], 2., rgb(0x5f8a4a));
            p.ell(0., -4., 17., 12., 0., rgb(0xf0903a));
            for x in [-8., 0., 8.] {
                p.d_line(&[(x, -13.), (x * 1.3, -4.), (x, 5.)], 0.9, rgb(0xc96f24));
            }
        }
        6 => {
            p.ell(0., -6., 8., 15., 0.3, rgb(0xf6d048));
            p.ell(-6., 1., 6., 12., 0.7, rgb(0x7fb860));
            p.ell(7., 2., 5., 11., -0.3, rgb(0x6aa352));
        }
        _ => {
            p.poly(&[(12., -4.), (25., -13.), (25., 5.)], rgb(0x6aa8c4));
            p.ell(-1., -4., 17., 9., 0., rgb(0x86c4dc));
            p.d_ell(-10., -6., 2., 2., 0., rgb(DARK));
        }
    });
}
pub fn boat_hull(at: Vec2, half: f32, c: u32, tilt: f32) {
    toon(at, 1., 1., tilt, |p| {
        p.poly(&[(-half - 24., -16.), (-half, 0.), (half, 0.), (half + 24., -16.), (half - 6., 40.), (-half + 6., 40.)], rgb(c));
        p.d_line(&[(-half - 10., 4.), (half + 10., 4.)], 2.4, mix(rgb(c), WHITE, 0.35));
        p.d_line(&[(-half + 2., 18.), (half - 2., 18.)], 1.2, dark(rgb(c), 0.25));
    });
}
/// The one who carried the market. `at` = the waterline in the middle of the shell.
pub fn turtle(at: Vec2, sc: f32, rise: f32, t: f32, eye: f32) {
    let b = (t * 0.9).sin() * 3.;
    let y = (1. - rise) * 190.;
    let shell = rgb(0x5f9a78);
    let skin = rgb(0x9cc48a);
    toon(at, sc, 1., 0., |p| {
        let q = (t * 1.1).sin() * 8.;
        p.ell(-150., 26. + y + q, 62., 22., 0.45, skin);
        p.ell(170., 30. + y - q, 58., 21., -0.45, skin);
        p.poly(&[(250., 10. + y), (298., 22. + y + b), (250., 30. + y)], skin);
        // neck and head
        p.limb(&[(-220., 0. + y), (-268., -26. + y + b), (-300., -62. + y + b)], 30., skin);
        p.ell(-316., -84. + y + b, 52., 40., -0.1, skin);
        p.ell(0., -30. + y, 256., 122., 0., shell);
        p.poly(&[(-262., -14. + y), (262., -14. + y), (236., 34. + y), (-236., 34. + y)], rgb(0xe3d3a0));
        for (x, h, r) in [(-150., -56., 38.), (-54., -88., 46.), (54., -88., 46.), (150., -56., 38.), (0., -36., 34.), (-100., -26., 28.), (100., -26., 28.)] {
            let v: Vec<(f32, f32)> = (0..6).map(|i| { let a = i as f32 * 1.0472 + 0.52; (x + a.cos() * r, h + y + a.sin() * r * 0.72) }).collect();
            p.d_poly(&v, rgb(0x7cb58e));
        }
        let (ex, ey) = (-332., -92. + y + b);
        if eye < 0.2 {
            p.d_line(&[(ex - 9., ey), (ex, ey + 5.), (ex + 9., ey)], 1.8, rgb(DARK));
        } else {
            p.d_ell(ex, ey, 9.5, 10.5 * eye, 0., WHITE);
            p.d_ell(ex - 2., ey + 1., 6., 7.5 * eye, 0., rgb(DARK));
            p.d_ell(ex, ey - 2., 2., 2., 0., WHITE);
        }
        p.d_line(&[(-358., -70. + y + b), (-336., -60. + y + b), (-312., -66. + y + b)], 1.8, rgb(0x5a7a50));
        p.d_ell(-318., -76. + y + b, 9., 5., 0., al(rgb(0xf08a76), 0.5));
    });
}
/// Flying crane; `at` = middle of the back.
pub fn crane(at: Vec2, sc: f32, fx: f32, t: f32) {
    let w = (t * 2.4).sin();
    let white = rgb(0xfffdf8);
    let wing = |p: &Pen, dx: f32, c: Color| {
        let u = w * 74.;
        for i in (0..6).rev() {
            let f = i as f32 / 5.;
            p.limb(&[(dx - 6. - f * 26., 0.), (dx - 14. - f * 46., -34. - u * 0.6), (dx - 34. - f * 76., -62. - u * (1.2 - f * 0.3) + f * 34.)], 8.5 - f * 2., if i > 3 { rgb(0x4a4450) } else { c });
        }
        p.limb(&[(dx + 12., 0.), (dx + 4., -34. - u * 0.6), (dx - 26., -64. - u * 1.2)], 8., c);
    };
    toon(at, sc, fx, -0.05 * fx + w * 0.02, |p| {
        wing(p, 8., rgb(0xe4e2e6));
        p.limb(&[(-60., 6.), (-112., 14.), (-160., 16.)], 2.6, rgb(0x6a5a5a));
        p.limb(&[(-60., 10.), (-112., 21.), (-158., 25.)], 2.6, rgb(0x6a5a5a));
        p.poly(&[(-52., -8.), (-92., -2.), (-86., 12.), (-48., 14.)], rgb(0x4a4450));
        p.ell(-4., 4., 62., 21., -0.06, white);
        p.limb(&[(48., -2.), (86., -18.), (124., -20.)], 9., white);
        p.ell(134., -22., 15., 12., 0., white);
        p.d_ell(133., -31., 9., 4.5, 0., rgb(0xe2574c));
        p.poly(&[(146., -26.), (186., -18.), (146., -15.)], rgb(0xd9b45a));
        p.d_ell(139., -23., 2.4, 2.8, 0., rgb(DARK));
    });
    toon(at + vec2(0., 2.), sc, fx, -0.05 * fx, |p| wing(p, -4., white));
}
pub fn goat(at: Vec2, sc: f32, fx: f32, walk: f32, afraid: bool, t: f32) {
    let s = walk.sin() * 8.;
    let d = if afraid { 14. } else { 0. };
    toon(at, sc, fx, if afraid { (t * 30.).sin() * 0.015 } else { 0. }, |p| {
        let c = rgb(0xf3ece0);
        for (x, q) in [(-20., s), (-12., -s), (14., -s), (22., s)] {
            p.limb(&[(x, -26. + d), (x + if afraid { 9. } else { q }, -2.)], 4., rgb(0xd9cdbb));
        }
        p.ell(0., -36. + d, 32., 19., 0., c);
        p.limb(&[(-30., -44. + d), (-38., -52. + d + (t * 9.).sin() * 2.)], 4., c);
        p.limb(&[(22., -44. + d), (34., -60. + d)], 9., c);
        for x in [30., 37.] {
            p.limb(&[(x, -70. + d), (x - 8., -82. + d), (x - 16., -84. + d)], 2.6, rgb(0xa58a6a));
        }
        p.ell(24., -66. + d, 9., 4.5, 0.5, rgb(0xd9cdbb));
        p.ell(40., -63. + d, 14., 10., 0.35, c);
        p.limb(&[(44., -53. + d), (44., -44. + d)], 2.6, rgb(0xd9cdbb));
        p.eye(38., -66. + d, 2.6, afraid);
        p.d_ell(51., -60. + d, 2., 1.6, 0., rgb(0x9c6a5a));
    });
}
pub fn bird(at: Vec2, sc: f32, fx: f32, fly: bool, c: u32, t: f32) {
    toon(at, sc, fx, 0., |p| {
        if !fly {
            p.limb(&[(-2., 8.), (-2., 18.)], 1.3, rgb(0xd98a3a));
            p.limb(&[(4., 8.), (4., 18.)], 1.3, rgb(0xd98a3a));
        }
        p.poly(&[(-12., -2.), (-31., -7.), (-28., 5.)], dark(rgb(c), 0.15));
        p.ell(0., 0., 17., 12., -0.15, rgb(c));
        p.d_ell(3., 5., 11., 6., 0., rgb(0xfff3dc));
        p.ell(14., -9., 9.5, 9., 0., rgb(c));
        p.poly(&[(22., -12.), (32., -7.), (22., -5.)], rgb(0xf5a83a));
        p.d_ell(16., -10., 1.9, 2.2, 0., rgb(DARK));
        if fly {
            let u = (t * 14.).sin() * 19.;
            p.poly(&[(-7., -3.), (8., -3.), (-7., -7. - u)], mix(rgb(c), WHITE, 0.3));
        } else {
            p.d_ell(-3., -1., 11., 6., 0.2, dark(rgb(c), 0.13));
        }
    });
}
/// Points of a great bird with open wings, seen from the front, made of small ones.
pub fn great_bird(i: usize, n: usize, t: f32) -> Vec2 {
    let f = i as f32 / n as f32;
    let u = (t * 1.5).sin();
    let r = |k: i32| h01(i as i32 * 3 + k) - 0.5;
    if f < 0.16 {
        // body
        let y = f / 0.16;
        vec2(r(1) * 50. * (y * 3.1416).sin().max(0.35), -34. + y * 100.)
    } else if f < 0.22 {
        // head
        let a = (f - 0.16) / 0.06 * 6.283;
        vec2(a.cos() * 13., -58. + a.sin() * 12.)
    } else if f < 0.32 {
        // tail, a fan
        let q = (f - 0.22) / 0.1;
        let l = 0.35 + 0.65 * ((i % 3) as f32 / 2.);
        vec2((q - 0.5) * 120. * l, 66. + 66. * l)
    } else {
        // wings: a full front edge, feathers behind it
        let k = i - (n as f32 * 0.32).ceil() as usize;
        let side = if k % 2 == 0 { 1. } else { -1. };
        let row = (k / 2 % 4) as f32;
        let m = (n as f32 * 0.68 / 8.).max(1.);
        let a = ((k / 8) as f32 + 0.25 * row) / m;
        let y = -26. - 96. * (a * 2.5).sin() + 60. * a * a - u * 58. * a * a;
        vec2(side * (24. + a * 268. - row * 9. * a), y + row * (21. - 12. * a))
    }
}
/// A stone figure of an old story: dark while it is heavy, warm when it is soft.
pub fn memory(at: Vec2, k: usize, soft: f32, t: f32) {
    let c = |a: u32| mix(mix(rgb(0x6a6590), rgb(a), 0.22), rgb(a), soft);
    glow(at.x, at.y - 60., 150., 120., al(mix(rgb(0x8a84c0), rgb(0xffe6b0), soft), 0.5));
    let small = |x: f32, fx: f32, col: u32, mad: bool| {
        toon(at + vec2(x, 0.), 0.86, fx, 0., |p| {
            p.limb(&[(-5., -24.), (-5., -3.)], 5.4, c(0x6a6478));
            p.limb(&[(5., -24.), (5., -3.)], 5.4, c(0x6a6478));
            p.poly(&[(-10., -54.), (10., -54.), (14., -20.), (-14., -20.)], c(col));
            let up = if mad { (t * 5.).sin() * 4. * (1. - soft) - 18. * (1. - soft) } else { 0. };
            p.limb(&[(9., -47.), (19., -40. + up * 0.4), (26., -34. + up)], 3.8, c(0xf0c096));
            p.limb(&[(-9., -47.), (-15., -36.), (-15., -26.)], 3.8, c(0xf0c096));
            p.ell(0., -70., 16., 15., 0., c(0x4a3638));
            p.ell(2., -67., 13.5, 12.5, 0., c(0xf0c096));
            let s = 1. - 2. * soft;
            p.d_line(&[(-2., -60.5), (2., -60.5 - 2.4 * s), (6., -60.5)], 0.9, rgb(DARK));
            for e in [-3., 6.] {
                p.d_ell(e, -68., 1.7, 2.1, 0., rgb(DARK));
                if soft < 0.6 {
                    p.d_line(&[(e - 3.4, -72. - if e > 0. { 1.6 } else { -1. }), (e + 3., -72. + if e > 0. { 1. } else { -1.6 })], 0.9, rgb(DARK));
                }
            }
        });
    };
    match k {
        0 => {
            small(-44., 1., 0x6fa8a0, true);
            small(46., -1., 0xe08a5a, false);
            let a = 0.9 * (1. - soft);
            toon(at + vec2(0., -30. - 78. * soft), 1., 1., a, |p| {
                p.poly(&[(0., -26.), (19., 0.), (0., 26.), (-19., 0.)], c(0xe2574c));
                p.d_line(&[(0., -24.), (0., 24.)], 1.1, c(0xfff0d0));
                p.d_line(&[(-17., 0.), (17., 0.)], 1.1, c(0xfff0d0));
                p.limb(&[(0., 26.), (6. + (t * 2.).sin() * 4., 40.), (-3., 54.)], 1.3, c(0xf5b93a));
            });
        }
        1 => {
            small(-60., 1., 0x8fa8d0, true);
            small(-20., 1., 0xd98aa0, true);
            small(54., -1., 0xf5c96a, false);
        }
        2 => {
            small(-34., 1., 0xc98ad0, true);
            toon(at + vec2(38., 0.), 1., 1., 0., |p| {
                p.poly(&[(-32., -30.), (32., -30.), (32., -24.), (-32., -24.)], c(0xb8895a));
                p.limb(&[(-25., -24.), (-25., 0.)], 3., c(0x9c7048));
                p.limb(&[(25., -24.), (25., 0.)], 3., c(0x9c7048));
                p.ell(0., -38., 15., 6., 0., c(0xfff6e8));
                p.poly(&[(-10., -40.), (10., -40.), (8., -52.), (-8., -52.)], c(0xf0a8b8));
            });
        }
        3 => {
            small(-46., 1., 0xe2574c, true);
            toon(at + vec2(44., 0.), 0.95, -1., 0., |p| {
                p.poly(&[(-13., -58.), (13., -58.), (20., 0.), (-20., 0.)], c(0x8a6a9c));
                p.limb(&[(9., -48.), (18., -36.), (8., -28.)], 4., c(0xe8b88f));
                p.limb(&[(-9., -48.), (-17., -36.), (-8., -28.)], 4., c(0xe8b88f));
                p.ell(0., -86., 7.5, 6.5, 0., c(0xd9d5d8));
                p.ell(0., -71., 16., 16., 0., c(0xd9d5d8));
                p.ell(2., -68., 13., 12.5, 0., c(0xe8b88f));
                for e in [-3., 7.] {
                    p.d_line(&[(e - 3., -68.), (e, -70. + 1. * (1. - soft)), (e + 3., -68.)], 0.9, rgb(DARK));
                }
                p.d_line(&[(-1., -61.), (2., -61. + 2.4 * soft), (6., -61.)], 0.9, rgb(DARK));
            });
        }
        _ => {
            for (x, h, q) in [(-46., 24., 2), (0., 44., 1), (46., 14., 3)] {
                toon(at + vec2(x, 0.), 1., 1., 0., |p| p.poly(&[(-22., -h), (22., -h), (22., 0.), (-22., 0.)], c([0, 0xf2c94c, 0xcfd4da, 0xd9a878][q])));
            }
            toon(at + vec2(0., -44.), 0.9, 1., 0., |p| {
                p.poly(&[(-10., -46.), (10., -46.), (13., -8.), (-13., -8.)], c(0x5fae8a));
                p.limb(&[(-5., -10.), (-5., -1.)], 5., c(0x6a6478));
                p.limb(&[(5., -10.), (5., -1.)], 5., c(0x6a6478));
                for s in [-1., 1.] {
                    p.limb(&[(s * 9., -40.), (s * 20., -48.), (s * 21., -62.)], 3.6, c(0xf0c096));
                }
                p.ell(0., -61., 15., 14., 0., c(0x4a3638));
                p.ell(0., -58., 12.5, 11.5, 0., c(0xf0c096));
                for e in [-4.5, 4.5] {
                    p.d_ell(e, -59., 1.6, 2., 0., rgb(DARK));
                }
                p.d_line(&[(-3., -52.), (0., -51. + 1.5 * soft), (3., -52.)], 0.9, rgb(DARK));
            });
        }
    }
}
/// A door in the night; `h` = height of the opening.
pub fn door(at: Vec2, h: f32, open: f32, t: f32) {
    let w = h * 0.62;
    glow(at.x, at.y - h * 0.5, w * 1.6 + 60. * open, h * 1.1 + 60. * open, al(rgb(0xffeebc), 0.35 + 0.5 * open));
    toon(at, 1., 1., 0., |p| {
        let v = |k: f32| -> Vec<(f32, f32)> {
            let mut v = vec![(-w * 0.5 - k, 4.)];
            for i in 0..=14 {
                let a = 3.1416 + i as f32 / 14. * 3.1416;
                v.push((a.cos() * (w * 0.5 + k), -h + w * 0.5 + a.sin() * (w * 0.5 + k)));
            }
            v.push((w * 0.5 + k, 4.));
            v
        };
        p.poly(&v(15.), rgb(0xcfc9e0));
        p.d_poly(&v(0.), mix(rgb(0x3a3560), rgb(0xfff6d4), open));
        for i in 0..5 {
            let a = 3.6 + i as f32 * 0.52;
            p.d_ell(a.cos() * (w * 0.5 + 8.), -h + w * 0.5 + a.sin() * (w * 0.5 + 8.), 2.6, 2.6, 0., mix(rgb(0x9a92b8), rgb(0xffd98a), open.max(0.4 + 0.3 * (t * 2. + i as f32).sin())));
        }
    });
}
/// Yesterday (looks back) and Tomorrow (looks ahead)
pub fn time_cloud(at: Vec2, back: bool, t: f32, a: f32) {
    let c = if back { 0xa8b4d8 } else { 0xd8b4cc };
    for (dx, dy, r) in [(-30., 6., 25.), (0., -8., 35.), (31., 5., 27.), (4., 13., 30.)] {
        ell(at.x + dx, at.y + dy + (t * 1.6 + dx).sin() * 2., r + 3., r * 0.8 + 3., 0., al(EDGE, 0.8 * a));
    }
    for (dx, dy, r) in [(-30., 6., 25.), (0., -8., 35.), (31., 5., 27.), (4., 13., 30.)] {
        ell(at.x + dx, at.y + dy + (t * 1.6 + dx).sin() * 2., r, r * 0.8, 0., al(rgb(c), a));
    }
    let s = if back { -1. } else { 1. };
    for e in [-9., 9.] {
        ell(at.x + e + s * 7., at.y - 5., 5.5, 7., 0., al(WHITE, a));
        ell(at.x + e + s * 10., at.y - 4., 2.8, 3.6, 0., al(rgb(DARK), a));
    }
    ell(at.x + s * 8., at.y + 10., 5., 2.5 + (t * 9.).sin().abs() * 3., 0., al(rgb(0x6a5a80), a));
}
/// Your own shadow. `light` 0 dark .. 1 shining
pub fn shadow(at: Vec2, sc: f32, fx: f32, sit: bool, walk: f32, light: f32, girl: bool, t: f32) {
    let c = mix(rgb(0x4a4470), rgb(0xfff0b8), light);
    if light > 0. {
        glow(at.x, at.y - 45. * sc, 120. * sc, 110. * sc, al(rgb(0xffeeb0), 0.75 * light));
    }
    let e = mix(rgb(0xcfd4ff), rgb(0x8a6a4a), light);
    toon(at, sc, fx, 0., |p| {
        let d = if sit { 4. } else { 0. };
        if sit {
            p.poly(&[(-14., -50.), (14., -50.), (19., -12.), (-19., -12.)], c);
            for s in [-1f32, 1.] {
                p.limb(&[(s * 9., -11.), (s * 36., -7.)], 8., c);
                p.limb(&[(s * 36., -5.), (-s * 6., 0.)], 7., c);
                p.limb(&[(s * 15., -44.), (s * 26., -30.), (s * 36., -18.)], 4.2, c);
                p.ell(s * 40., -18., 7., 3.6, 0., c);
            }
        } else {
            let w = walk.sin() * 12.;
            p.limb(&[(-8., -47.), (-13. - w * 0.4, -26.)], 4., c);
            p.limb(&[(-4., -26.), (-4. - w, -3.)], 5.6, c);
            p.limb(&[(4., -26.), (4. + w, -3.)], 5.6, c);
            p.poly(&[(-10., -54.), (10., -54.), (14., -22.), (-14., -22.)], c);
            p.limb(&[(8., -47.), (13. + w * 0.4, -26.)], 4., c);
        }
        if girl {
            for s in [-1., 1.] {
                p.ell(s * 20., -63. + d, 7., 12., s * -0.25, c);
            }
        }
        p.ell(0., -72. + d, 20., 19.5, 0., c);
        for s in [-6.5, 6.5] {
            if sit {
                p.d_line(&[(s - 3.2, -69. + d), (s, -67. + d), (s + 3.2, -69. + d)], 1., e);
            } else {
                p.d_ell(s + 4., -69. + d, 2.2, 2.8, 0., e);
            }
        }
        p.d_line(&[(-3.5, -62. + d), (0., -60. + d), (3.5, -62. + d)], 1., e);
    });
    let _ = t;
}
/// Darkness round the one who walks; `r` = how far the light goes.
pub fn dusk(c: Vec2, r: f32, a: f32, col: u32) {
    let n = 48u16;
    let mut vs = vec![];
    let mut ix = vec![];
    for i in 0..n {
        let d = Vec2::from_angle(i as f32 / n as f32 * 6.2832);
        for (q, al_) in [(r * 0.45, 0.), (r, a * 0.8), (r + 1500., a)] {
            let p = c + d * q;
            vs.push(Vertex::new(p.x, p.y, 0., 0., 0., al(rgb(col), al_)));
        }
        let (j, k) = (i * 3, (i + 1) % n * 3);
        for q in 0..2 {
            ix.extend([j + q, j + q + 1, k + q, j + q + 1, k + q + 1, k + q]);
        }
    }
    draw_mesh(&Mesh { vertices: vs, indices: ix, texture: None });
}
