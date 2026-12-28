//! Cut-paper figures.
use crate::kit::*;
use macroquad::prelude::*;

pub const DARK: u32 = 0x4a3a40;
#[derive(Clone, Copy, PartialEq)]
pub enum Pose {
    Stand,
    Walk(f32),
    Jump,
    Sit,
    Work(f32),
    Nap,
    /// too much: hands on the head
    Over,
}
fn hair(girl: bool) -> Color {
    rgb(if girl { 0x33272d } else { 0x3f2f2a })
}
/// The child you play. `at` = the ground between the feet.
pub fn kid(at: Vec2, sc: f32, fx: f32, pose: Pose, girl: bool, t: f32, basket: usize, glow_: f32) {
    let skin = rgb(0xf0c096);
    let (shirt, shade, pants) = if girl { (rgb(0xe2574c), rgb(0xc9463e), rgb(0x3f5f73)) } else { (rgb(0x3f8fb0), rgb(0x337a99), rgb(0x7a5a48)) };
    let hr = hair(girl);
    if glow_ > 0. {
        glow(at.x, at.y - 46. * sc, 120. * sc, 110. * sc, al(rgb(0xfff0b8), 0.5 * glow_));
    }
    let face = |p: &Pen, y: f32, front: bool, shut: bool, sad: bool| {
        // pigtails or short hair behind
        if girl {
            if front {
                for s in [-1., 1.] {
                    p.ell(s * 21., y + 8., 7., 12., s * -0.25, hr);
                }
            } else {
                p.ell(-18., y + 9., 8., 13., 0.4, hr);
            }
        }
        if girl {
            p.ell(0., y, 20., 20., 0., hr);
        } else {
            p.ell(-2., y - 3., 19., 17.5, 0., hr);
        }
        p.ell(if front { 0. } else { 3.5 }, y + 3.5, 16.5, 15.5, 0., skin);
        if girl {
            p.d_poly(&[(-17., y - 2.), (-14., y - 15.), (0., y - 19.), (14., y - 15.), (18., y - 2.), (12., y - 7.), (-12., y - 7.)], hr);
            if front {
                for s in [-1., 1.] {
                    p.d_ell(s * 19., y - 1., 4., 4., 0., rgb(0xffc94a));
                }
            } else {
                p.d_ell(-17., y - 2., 4., 4., 0., rgb(0xffc94a));
            }
        } else {
            p.d_poly(&[(-18., y + 1.), (-17., y - 13.), (-3., y - 20.), (13., y - 16.), (19., y - 4.), (10., y - 9.), (4., y - 5.), (-5., y - 9.), (-12., y - 3.)], hr);
        }
        let o = if front { 0. } else { 5. };
        for s in [-6.5, 6.5] {
            if shut {
                p.d_line(&[(o + s - 3.2, y + 4.), (o + s, y + 5.8), (o + s + 3.2, y + 4.)], 0.9, rgb(DARK));
            } else {
                p.d_ell(o + s, y + 4., 2.1, 2.7, 0., rgb(DARK));
            }
            p.d_ell(o + s * 1.55, y + 9.5, 3.2, 2.1, 0., al(rgb(0xf08a76), 0.65));
        }
        if sad {
            p.d_line(&[(o - 3.5, y + 13.), (o, y + 11.2), (o + 3.5, y + 13.)], 0.9, rgb(DARK));
        } else {
            p.d_line(&[(o - 3.5, y + 11.), (o, y + 12.8), (o + 3.5, y + 11.)], 0.9, rgb(DARK));
        }
    };
    match pose {
        Pose::Sit => {
            let b = (t * 1.5).sin() * 0.9;
            toon(at, sc, 1., 0., |p| {
                p.poly(&[(-14., -50. + b), (14., -50. + b), (19., -12.), (-19., -12.)], shirt);
                p.limb(&[(-9., -11.), (-36., -7.)], 8., pants);
                p.limb(&[(9., -11.), (36., -7.)], 8., pants);
                p.limb(&[(-36., -5.), (6., 0.)], 7., pants);
                p.limb(&[(36., -5.), (-6., 1.)], 7., pants);
                p.ell(-13., 2., 7., 4., 0.1, skin);
                for s in [-1f32, 1.] {
                    p.limb(&[(s * 16., -44. + b), (s * 26., -30.), (s * 34., -17.)], 4.2, skin);
                    p.limb(&[(s * 15., -45. + b), (s * 22., -34. + b)], 6.2, shirt);
                    // open hand on the knee, palm up
                    for (i, a) in [-0.42f32, -0.2, 0., 0.2].iter().enumerate() {
                        let l = [7.5, 9., 9., 7.5][i];
                        p.limb(&[(s * 39., -17.5), (s * (39. + a.cos() * l), -18.5 + a.sin() * l)], 1.5, skin);
                    }
                    p.limb(&[(s * 36., -19.), (s * 39., -25.)], 1.6, skin);
                    p.ell(s * 37., -17., 5.4, 3.7, 0., skin);
                    p.d_ell(s * 38., -17.6, 3.3, 1.8, 0., mix(skin, WHITE, 0.45));
                }
                face(p, -68. + b, true, true, false);
            });
        }
        Pose::Nap => {
            let b = (t * 2.).sin() * 1.2;
            toon(at, sc, fx, 0., |p| {
                p.limb(&[(-8., -9.), (-34., -7.), (-54., -6.)], 7.5, pants);
                p.ell(-60., -7., 5., 7., 0., skin);
                p.ell(6., -13. - b, 22., 12. + b, 0., shirt);
                p.limb(&[(14., -12.), (24., -5.)], 4.2, skin);
            });
            let h = at + vec2(36. * fx, -16.) * sc;
            toon(h + vec2(0., 0.), sc, fx, 1.25 * fx, |p| face(p, 0., false, true, false));
            for i in 0..3 {
                let f = (t * 0.5 + i as f32 * 0.33) % 1.;
                let q = h + vec2(20. * f * fx, -26. - f * 46.);
                let s = 4. + f * 6.;
                ribbon(&[q + vec2(-s, -s), q + vec2(s, -s), q + vec2(-s, s), q + vec2(s, s)], 1.6, 1.6, al(EDGE, 1. - f));
            }
        }
        _ => {
            let (ph, moving) = match pose {
                Pose::Walk(p) => (p, 1.),
                _ => (0., 0.),
            };
            let sw = ph.sin() * 13. * moving;
            let bob = -(ph.cos().abs()) * 3. * moving + (t * 2.).sin() * 0.8 * (1. - moving);
            let lean = match pose {
                Pose::Walk(_) => 0.05 * fx,
                Pose::Work(w) => (0.35 + 0.22 * (w * 14.).sin()) * fx,
                Pose::Over => 0.16 * fx,
                _ => 0.,
            };
            let jump = pose == Pose::Jump;
            toon(at, sc, fx, lean, |p| {
                // far arm
                match pose {
                    Pose::Over => {}
                    _ => p.limb(&[(-8., -48. + bob), (-13. - sw * 0.5, -36. + bob), (-14. - sw * 0.9, -26. + bob)], 4., mix(skin, rgb(0xb98a68), 0.35)),
                }
                if basket > 0 {
                    p.ell(-19., -44. + bob, 14., 17., 0., rgb(0xc99a55));
                    for i in 0..basket.min(4) {
                        p.ell(-24. + (i % 2) as f32 * 11., -62. - (i / 2) as f32 * 9. + bob, 6.5, 6., 0.5, rgb([0x8fc4c9, 0xd9d3c4, 0xe8a06a, 0xa9c98f][i]));
                    }
                    for y in [-50., -42., -34.] {
                        p.d_line(&[(-31., y + bob), (-8., y + bob)], 0.8, rgb(0x9c7238));
                    }
                }
                // legs
                if jump {
                    p.limb(&[(-5., -26.), (-13., -17.), (-20., -14.)], 5.6, mix(pants, BLACK, 0.12));
                    p.limb(&[(5., -26.), (14., -20.), (12., -8.)], 5.6, pants);
                } else {
                    p.limb(&[(-4., -26. + bob), (-4. - sw * 0.5, -14.), (-4. - sw, -4. - (ph.cos().max(0.)) * 5. * moving)], 5.6, mix(pants, BLACK, 0.12));
                    p.limb(&[(4., -26. + bob), (4. + sw * 0.5, -14.), (4. + sw, -4. - ((-ph.cos()).max(0.)) * 5. * moving)], 5.6, pants);
                    p.ell(-2. - sw, -2.5 - (ph.cos().max(0.)) * 5. * moving, 7., 3.6, 0., rgb(0x6b4a3a));
                    p.ell(7. + sw, -2.5 - ((-ph.cos()).max(0.)) * 5. * moving, 7., 3.6, 0., rgb(0x7d5a46));
                }
                p.poly(&[(-10., -54. + bob), (10., -54. + bob), (14., -22. + bob), (-14., -22. + bob)], shirt);
                p.d_poly(&[(-14., -27. + bob), (14., -27. + bob), (14., -22. + bob), (-14., -22. + bob)], shade);
                face(p, -72. + bob, false, matches!(pose, Pose::Over), matches!(pose, Pose::Over));
                match pose {
                    Pose::Over => {
                        for s in [-1., 1.] {
                            p.limb(&[(s * 10., -48.), (s * 23., -58.), (3. + s * 17., -77.)], 4., skin);
                            p.limb(&[(s * 10., -48.), (s * 17., -54.)], 5.6, shirt);
                        }
                    }
                    Pose::Work(_) => {
                        p.limb(&[(7., -47.), (20., -38.), (29., -28.)], 4., skin);
                        p.limb(&[(7., -47.), (14., -42.)], 5.6, shirt);
                    }
                    _ if jump => {
                        p.limb(&[(8., -48.), (20., -56.), (25., -68.)], 4., skin);
                        p.limb(&[(8., -48.), (15., -52.)], 5.6, shirt);
                    }
                    _ => {
                        p.limb(&[(8., -48. + bob), (12. + sw * 0.5, -36. + bob), (14. + sw * 0.9, -26. + bob)], 4., skin);
                        p.limb(&[(8., -48. + bob), (11. + sw * 0.3, -40. + bob)], 5.6, shirt);
                    }
                }
            });
        }
    }
}
pub fn granny(at: Vec2, sc: f32, t: f32, talk: bool) {
    let b = (t * 1.6).sin() * 0.8;
    toon(at, sc, 1., 0., |p| {
        // low wooden bench
        p.poly(&[(-34., -20.), (34., -20.), (34., -13.), (-34., -13.)], rgb(0xa9794a));
        p.limb(&[(-26., -13.), (-28., 0.)], 3., rgb(0x8c6038));
        p.limb(&[(26., -13.), (28., 0.)], 3., rgb(0x8c6038));
        p.limb(&[(-7., -24.), (-9., -4.)], 6.5, rgb(0x4a4050));
        p.limb(&[(7., -24.), (9., -4.)], 6.5, rgb(0x4a4050));
        p.poly(&[(-13., -60. + b), (13., -60. + b), (20., -20.), (-20., -20.)], rgb(0x8a6a9c));
        p.ell(0., -91. + b, 8., 7., 0., rgb(0xd9d5d8));
        p.ell(0., -74. + b, 18., 18., 0., rgb(0xd9d5d8));
        p.ell(0., -71. + b, 15., 14.5, 0., rgb(0xe8b88f));
        p.d_poly(&[(-15., -74. + b), (-11., -86. + b), (0., -89. + b), (11., -86. + b), (15., -74. + b), (8., -80. + b), (-8., -80. + b)], rgb(0xd9d5d8));
        for s in [-6., 6.] {
            p.d_line(&[(s - 3., -71. + b), (s, -73. + b), (s + 3., -71. + b)], 0.9, rgb(DARK));
            p.d_ell(s * 1.5, -66. + b, 3., 2., 0., al(rgb(0xf08a76), 0.6));
        }
        if talk {
            p.d_ell(0., -63.5 + b, 3.2, 1.6 + (t * 12.).sin().abs() * 1.5, 0., rgb(0x9c4a4a));
        } else {
            p.d_line(&[(-4., -64. + b), (0., -62. + b), (4., -64. + b)], 0.9, rgb(DARK));
        }
        for s in [-1., 1.] {
            p.limb(&[(s * 14., -52. + b), (s * 19., -38.), (s * 7., -29.)], 4., rgb(0xe8b88f));
            p.limb(&[(s * 14., -53. + b), (s * 18., -43.)], 5.6, rgb(0x8a6a9c));
        }
    });
}
/// Worry in a ball: a scribble with eyes.
pub fn tangle(at: Vec2, sc: f32, t: f32, seed: i32) {
    let c = pal(0x5a4a66);
    let n = 90;
    let v: Vec<Vec2> = (0..=n)
        .map(|i| {
            let f = i as f32 / n as f32 * 6.283;
            let s = seed as f32;
            at + vec2((f * 5. + t * 2.6 + s).cos() * 13. + (f * 3. - t * 1.9).sin() * 6., (f * 7. + t * 2.2 + s * 2.).sin() * 11. + (f * 2. + t).cos() * 5.) * sc
        })
        .collect();
    ell(at.x, at.y, 20. * sc, 18. * sc, 0., al(pal(0xfff9ea), 0.75));
    ribbon(&v, 1.7 * sc, 1.7 * sc, c);
    for s in [-1., 1.] {
        ell(at.x + s * 6. * sc, at.y - 1., 4.8 * sc, 5.4 * sc, 0., WHITE);
        ell(at.x + s * 6. * sc + (t * 7. + seed as f32).sin() * 1.6, at.y, 2.1 * sc, 2.4 * sc, 0., rgb(DARK));
    }
}
pub fn butterfly(at: Vec2, sc: f32, t: f32, c: u32) {
    let w = (t * 9.).sin().abs() * 0.7 + 0.3;
    toon(at, sc, 1., (t * 2.).sin() * 0.25, |k| {
        for s in [-1., 1.] {
            k.ell(s * 10. * w, -6., 10. * w, 9., 0., rgb(c));
            k.ell(s * 7.5 * w, 6., 7. * w, 6.5, 0., mix(rgb(c), WHITE, 0.35));
        }
        k.limb(&[(0., -8.), (0., 8.)], 1.8, rgb(DARK));
    });
}
/// Paper tree. g = size 0..1, life = 0 dry .. 1 green
pub fn tree(at: Vec2, sc: f32, g: f32, life: f32, seed: i32, fruit: bool, t: f32) {
    let sway = (t * 0.9 + seed as f32).sin() * 0.02;
    let k = sc * (0.25 + 0.75 * g);
    toon(at, k, 1., sway, |p| {
        let w = mix(rgb(0xa08a78), rgb(0x8a5f42), life);
        p.limb(&[(0., 2.), (-2., -46.), (2., -84.)], 8., w);
        p.limb(&[(-1., -52.), (-26., -86.)], 4.5, w);
        p.limb(&[(0., -60.), (25., -92.)], 4.5, w);
        if life > 0.05 {
            let r = 0.3 + 0.7 * life;
            let cs = [0x5f9f5b, 0x74b266, 0x4d8d58, 0x8cc474];
            for (i, (x, y, q)) in [(-34., -96., 29.), (33., -100., 30.), (-14., -122., 31.), (17., -126., 28.), (0., -100., 34.)].iter().enumerate() {
                p.ell(*x, *y, q * r, q * r * 0.92, 0., mix(rgb(0xc9b27a), rgb(cs[(i + seed.unsigned_abs() as usize) % 4]), life));
            }
            for (x, y) in [(-30., -108.), (20., -138.), (36., -112.), (-8., -112.)] {
                p.d_ell(x, y, 9. * r, 5. * r, -0.5, al(WHITE, 0.17));
            }
        }
        if fruit {
            for (x, y) in [(-38., -84.), (-8., -92.), (24., -88.), (44., -98.), (-22., -112.)] {
                p.ell(x, y, 6.5, 7.5, 0.3, rgb(0xf6a93b));
            }
        }
    });
}
/// A flower seen from the front. `n` petals; `lit` of them are coloured; `open` 0 bud .. 1.
pub fn flower(at: Vec2, r: f32, n: usize, col: u32, lit: f32, open: f32, rot: f32) {
    let rows = if n > 20 { 3 } else { 1 };
    let per = if n > 20 { 18 } else { n };
    for row in 0..rows {
        let rr = r * (1. - row as f32 * 0.26);
        let wid = (rr * 2.4 / per as f32).clamp(rr * 0.14, rr * 0.46);
        for ink in [true, false] {
            for i in 0..per {
                let a = rot + (i as f32 + row as f32 * 0.5) / per as f32 * 6.2832 - 1.5708;
                let l = rr * (0.45 + 0.55 * open);
                let on = (lit * per as f32 - i as f32).clamp(0., 1.);
                let base = if n > 20 { [0xf08a8a, 0xf7c35a, 0x8fcf8a, 0x7fb8e8, 0xb79ae0][(i + row) % 5] } else { col };
                let c = mix(rgb(0xd9d0c4), rgb(base), on);
                let c = if i % 2 == 0 { c } else { mix(c, WHITE, 0.12) };
                let d = Vec2::from_angle(a);
                let e = if ink { 2.6 } else { 0. };
                let q = at + d * l * 0.58;
                ell(q.x, q.y, l * 0.5 + e, wid * (0.55 + 0.45 * open) + e, a, if ink { grey(EDGE) } else { grey(c) });
                if !ink {
                    ribbon(&[at + d * l * 0.3, at + d * l * 0.92], 1.4, 0.4, grey(mix(c, rgb(DARK), 0.18)));
                }
            }
        }
    }
    let q = r * 0.2;
    ell(at.x, at.y, q + 2.4, q + 2.4, 0., grey(EDGE));
    ell(at.x, at.y, q, q, 0., pal(0xf6c445));
}
/// The four stones of the song.
pub fn stone(at: Vec2, i: usize, lit: f32, false_light: f32) {
    let l = lit.max(false_light * 0.8);
    if l > 0. {
        glow(at.x, at.y - 60., 105., 105., al(rgb(0xffe08a), 0.75 * l));
    }
    let c = mix(rgb(0x9aa39c), rgb(0xffe9b0), l);
    let k = mix(rgb(0x66706c), rgb(0xd98a2c), l);
    toon(at + vec2(0., 4.), 1., 1., [0.02, -0.03, 0.03, -0.02][i], |p| {
        let h = [104., 118., 98., 112.][i];
        p.poly(&[(-31., 0.), (-33., -h * 0.55), (-22., -h), (4., -h - 7.), (25., -h + 4.), (33., -h * 0.5), (31., 0.)], c);
        p.d_poly(&[(16., -h + 1.), (25., -h + 4.), (33., -h * 0.5), (31., 0.), (18., 0.)], mix(c, rgb(0x55605c), 0.16));
        let y = -h * 0.55;
        match i {
            0 => {
                // frog
                p.d_ell(0., y + 6., 17., 11., 0., k);
                p.d_ell(-9., y - 6., 6., 6., 0., k);
                p.d_ell(9., y - 6., 6., 6., 0., k);
                p.d_ell(-9., y - 6., 2.4, 2.4, 0., c);
                p.d_ell(9., y - 6., 2.4, 2.4, 0., c);
                p.d_line(&[(-16., y + 12.), (-22., y + 19.)], 2.6, k);
                p.d_line(&[(16., y + 12.), (22., y + 19.)], 2.6, k);
            }
            1 => {
                // bird
                p.d_ell(-2., y + 4., 16., 10., -0.2, k);
                p.d_ell(12., y - 7., 7., 7., 0., k);
                p.d_poly(&[(18., y - 9.), (27., y - 5.), (17., y - 3.)], k);
                p.d_poly(&[(-14., y + 3.), (-28., y - 6.), (-24., y + 9.)], k);
                p.d_ell(13., y - 8., 2., 2., 0., c);
            }
            2 => {
                // fish
                p.d_ell(2., y + 2., 18., 10., 0., k);
                p.d_poly(&[(-12., y + 2.), (-27., y - 9.), (-27., y + 13.)], k);
                p.d_ell(12., y - 1., 2.2, 2.2, 0., c);
            }
            _ => {
                // snail
                p.d_ell(-3., y, 14., 13., 0., k);
                p.d_line(&[(-3., y), (1., y - 3.), (-2., y - 7.), (-9., y - 3.), (-8., y + 6.), (3., y + 6.)], 1.3, c);
                p.d_line(&[(-20., y + 14.), (17., y + 14.), (22., y + 3.)], 3.4, k);
                p.d_line(&[(22., y + 3.), (27., y - 6.)], 1.3, k);
                p.d_line(&[(20., y + 3.), (19., y - 7.)], 1.3, k);
            }
        }
    });
}
/// The friend under the hill. rise 0 (hill) .. 1 (standing), eye 0 shut .. 1 open, ear 0..1, trunk 0 down .. 1 up
pub fn elephant(at: Vec2, sc: f32, rise: f32, eye: f32, ear: f32, trunk: f32, t: f32) {
    let br = (t * 1.1).sin() * 2.;
    let up = rise * 150.;
    let skin = rgb(0xa9826a);
    let dark = rgb(0x8f6b57);
    toon(at, sc, 1., 0., |p| {
        // legs come out of the ground
        if rise > 0.02 {
            for (x, c) in [(120., dark), (-60., dark), (170., skin), (-110., skin)] {
                p.poly(&[(x - 34., -up - 40.), (x + 34., -up - 40.), (x + 32., 6.), (x - 32., 6.)], c);
                for q in 0..3 {
                    p.d_ell(x - 19. + q as f32 * 19., -9., 8., 7., 0., rgb(0xf0dcc4));
                }
            }
            p.limb(&[(258., -up - 90.), (286., -up - 40.), (278. + (t * 2.).sin() * 8., -up + 4.)], 6., dark);
        }
        p.ell(40., -up - 52. - br, 238., 152. + br, 0., skin);
        // head
        let (hx, hy) = (-196., -up - 92. - br * 0.6);
        let tr: Vec<(f32, f32)> = (0..=9)
            .map(|i| {
                let f = i as f32 / 9.;
                // down: hanging, up: lifted over the head
                let (dx, dy) = (-74. - 26. * f, 30. + 118. * f);
                let (ux, uy) = (-74. - 96. * (f * 2.2).min(1.) + 36. * (f - 0.45).max(0.), 34. + 20. * f - 250. * (f - 0.25).max(0.));
                (hx + dx + (ux - dx) * trunk, hy + dy + (uy - dy) * trunk + (t * 1.6 + f * 3.).sin() * 4. * f)
            })
            .collect();
        for i in (0..tr.len() - 1).rev() {
            p.limb(&[tr[i], tr[i + 1]], 27. - i as f32 * 1.7, skin);
        }
        p.ell(hx, hy, 104., 98., 0., skin);
        p.poly(&[(hx - 64., hy + 50.), (hx - 40., hy + 60.), (hx - 86., hy + 92.)], rgb(0xfff3dc));
        for i in 1..tr.len() - 1 {
            let (a, b) = (tr[i], 17. - i as f32);
            p.d_line(&[(a.0 - b, a.1), (a.0 + b, a.1 + 2.)], 1., dark);
        }
        // ear: folded like a slope of the hill, then open
        let f = (t * 1.7).sin() * 0.06 * ear;
        p.ell(hx + 62. + 22. * ear, hy - 4. - 8. * ear, 46. + 34. * ear, 66. + 26. * ear, 0.25 + f, dark);
        p.d_ell(hx + 64. + 22. * ear, hy - 2. - 8. * ear, 32. + 28. * ear, 50. + 22. * ear, 0.25 + f, rgb(0xd9a08c));
        // eye
        let (ex, ey) = (hx - 42., hy - 4.);
        if eye < 0.15 {
            p.d_line(&[(ex - 12., ey), (ex - 4., ey + 6.), (ex + 6., ey + 6.), (ex + 13., ey)], 2., rgb(DARK));
            for q in 0..3 {
                p.d_line(&[(ex - 7. + q as f32 * 7., ey + 7.), (ex - 9. + q as f32 * 7.5, ey + 13.)], 1.2, rgb(DARK));
            }
        } else {
            p.d_ell(ex, ey, 12., 13. * eye, 0., WHITE);
            p.d_ell(ex - 2., ey + 1., 8., 9.5 * eye, 0., rgb(DARK));
            p.d_ell(ex + 1., ey - 3., 2.8, 2.8 * eye, 0., WHITE);
        }
        p.d_ell(hx - 66., hy + 36., 13., 8., 0.3, al(rgb(0xf08a76), 0.55));
        p.d_line(&[(hx - 52., hy + 58.), (hx - 34., hy + 62.), (hx - 22., hy + 50.)], 2., dark);
    });
}
/// Grass and little flowers on its back.
pub fn meadow_back(at: Vec2, sc: f32, rise: f32, t: f32, grass: bool) {
    let br = (t * 1.1).sin() * 2.;
    let y0 = -rise * 150. - 52. - br;
    let q = |a: f32, e: f32| at + vec2(40. + a.cos() * (238. + e), y0 + a.sin() * (152. + e)) * sc;
    let mut v = vec![];
    for i in 0..=30 {
        v.push(q(3.5 + i as f32 / 30. * 2.3, 9.));
    }
    let mut w = v.clone();
    for i in (0..=30).rev() {
        let a = 3.5 + i as f32 / 30. * 2.3;
        w.push(q(a, -26. - (i as f32 * 1.9).sin() * 9.));
    }
    for i in 0..if grass { 30 } else { 0 } {
        let (a, b, c, d) = (w[i], w[i + 1], w[60 - i], w[61 - i]);
        draw_triangle(a, b, c, pal(0x86bd62));
        draw_triangle(a, c, d, pal(0x86bd62));
    }
    if grass {
        stroke(&v, 2.4, pal(0xb7dc8c));
    }
    for i in 0..5 {
        let a = 3.95 + i as f32 * 0.35;
        tree(q(a, 4.), 0.52 * sc, 1., 1., i, i % 2 == 0, t);
    }
}
/// A patch of colour with an uneven, wet edge.
pub fn wash(x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
    let id = (w * 3.) as i32 + (h * 7.) as i32;
    let p = rr_pts(x, y, w, h, r);
    // more points on the long sides, each a little off the line
    let mut v: Vec<Vec2> = vec![];
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        let n = ((b - a).length() / 26.).ceil().max(1.) as i32;
        for j in 0..n {
            let q = a.lerp(b, j as f32 / n as f32);
            let k = i as i32 * 17 + j * 5 + id;
            v.push(q + vec2(h01(k) - 0.5, h01(k + 91) - 0.5) * 2.2);
        }
    }
    fill(&v, c);
    // darker where the water dried last
    v.push(v[0]);
    ribbon(&v, 1.5, 1.5, al(dark(c, 0.34), 0.42));
    // a lighter pool inside
    ell(x + w * 0.3, y + h * 0.36, w * 0.24, h * 0.2, -0.05, al(WHITE, 0.2 * c.a));
    ell(x + w * 0.74, y + h * 0.7, w * 0.17, h * 0.15, 0.08, al(dark(c, 0.3), 0.06 * c.a));
}
/// A piece of clean paper with a soft shadow.
pub fn sheet(x: f32, y: f32, w: f32, h: f32, r: f32, a: f32) {
    for (d, q) in [(9., 0.035), (5., 0.05), (2., 0.06)] {
        rrect(x - d * 0.4, y + d * 0.4, w + d * 0.8, h + d * 0.8, r + d, al(rgb(0x4a5a70), q * a));
    }
    wash(x, y, w, h, r, al(rgb(0xfffdf6), a));
}
/// Paper label. Text is centred in it.
pub fn label(k: &K, s: &str, x: f32, y: f32, size: f32, a: f32) {
    let w = k.tw(s, size) + size * 1.7;
    let h = size * 1.8;
    sheet(x - w / 2., y - h / 2., w, h, h * 0.42, a * 0.96);
    k.ctext(s, x, y, size, al(rgb(DARK), a));
}
/// Button: a patch of wet colour that answers softly.
pub fn pbtn(k: &mut K, x: f32, y: f32, w: f32, h: f32, s: &str, c: Color) -> bool {
    let hot = (k.m.x - x).abs() < w / 2. && (k.m.y - y).abs() < h / 2. && !k.busy();
    let id = x as i32 * 1000 + y as i32;
    let g = k.glide(id, if hot && k.held { -0.7 } else if hot { 1. } else { 0. }, 13.);
    let (w2, h2) = (w * (1. + 0.035 * g), h * (1. + 0.06 * g));
    for (d, q) in [(8., 0.04), (4., 0.06)] {
        rrect(x - w2 / 2. - d * 0.3, y - h2 / 2. + d * 0.6 + g * 1.5, w2 + d * 0.6, h2 + d * 0.4, h * 0.45, al(rgb(0x4a5a70), q));
    }
    wash(x - w2 / 2., y - h2 / 2. - g * 1.5, w2, h2, h * 0.44, mix(c, WHITE, 0.16 * g.max(0.)));
    let mut sz = (h * 0.42).min(34.);
    let need = k.tw(s, sz);
    if need > w - 30. {
        sz *= (w - 30.) / need;
    }
    k.ctext(s, x, y - g * 1.5, sz, rgb(DARK));
    let hit = hot && k.click;
    if hit {
        k.click = false;
        k.play_v("pop", 0.4);
    }
    hit
}
fn sm(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// Sitting still: a light wakes at the base of the back, rises, opens at the top of the head
/// and joins the light above. `s` = seconds, `at` = the ground, `sc` = size of the child.
pub fn connect(at: Vec2, sc: f32, s: f32, t: f32, a: f32) {
    if s < 0.3 || a <= 0. {
        return;
    }
    let up = sm(0.6, 2.9, s);
    let open = sm(2.7, 4.0, s);
    let calm = sm(3.4, 6., s);
    let y = |v: f32| at.y + v * sc;
    let (base, crown) = (-9., -91.);
    // the light above comes down to meet it
    let sky = 420. * sc;
    if open > 0. {
        let n = 12;
        for i in 0..n {
            let (f0, f1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            if 1. - f1 > open {
                continue;
            }
            let w = |f: f32| (4. + 74. * f * f) * sc * (0.75 + 0.25 * calm);
            let (y0, y1) = (y(crown) - sky * f0, y(crown) - sky * f1);
            for (k, q) in [(1., 0.2), (0.55, 0.26), (0.2, 0.5)] {
                let c = al(rgb(0xfff6cf), q * open * a * (1. - f0 * f0) * (1. - f0 * 0.3));
                draw_triangle(vec2(at.x - w(f0) * k, y0), vec2(at.x + w(f0) * k, y0), vec2(at.x - w(f1) * k, y1), c);
                draw_triangle(vec2(at.x + w(f0) * k, y0), vec2(at.x + w(f1) * k, y1), vec2(at.x - w(f1) * k, y1), c);
            }
        }
    }
    // quiet light all round
    glow(at.x, y(-48.), (70. + 60. * calm) * sc, (84. + 60. * calm) * sc, al(rgb(0xffefb8), (0.2 * up + 0.16 * open) * a));
    // the line of light in the back
    let n = 26;
    let v: Vec<Vec2> = (0..=n).map(|i| { let f = i as f32 / n as f32 * up; vec2(at.x + (f * 12. - t * 3.).sin() * 2.6 * sc * (1. - open * 0.6), y(base + (crown - base) * f)) }).collect();
    // strong in the back, only a breath over the face
    let k = v.iter().position(|q| q.y < y(-54.)).unwrap_or(v.len());
    ribbon(&v[..k], 5.5 * sc, 5. * sc, al(rgb(0xffe08a), 0.4 * a));
    ribbon(&v[..k], 2.3 * sc, 2. * sc, al(rgb(0xfffdf0), 0.95 * a));
    if k < v.len() {
        ribbon(&v[k - 1..], 1.6 * sc, 1.4 * sc, al(rgb(0xfffdf0), 0.4 * a));
    }
    // seven small flowers of light wake one after another
    let cols = [0xe2574cu32, 0xf5b93a, 0x5fae62, 0xd9487a, 0x4f9fd8, 0xfffdf4, 0xf7c35a];
    let ys = [-9., -18., -27., -37., -48.5, -76., -91.];
    for i in 0..7 {
        let f = (ys[i] - base) / (crown - base);
        let o = sm(f - 0.02, f + 0.1, up);
        if o > 0. {
            let p = vec2(at.x, y(ys[i]));
            let b = 1. + 0.12 * (t * 2.6 - i as f32 * 0.7).sin();
            let q = if i == 5 { 0.6 } else { 1. };
            glow(p.x, p.y, 10. * sc * o * b, 10. * sc * o * b, al(rgb(cols[i]), 0.6 * q * a));
            ell(p.x, p.y, 3.1 * sc * o, 3.1 * sc * o, 0., al(mix(rgb(cols[i]), WHITE, 0.35), a));
        }
    }
    // the fountain at the top of the head
    if open > 0. {
        let c = vec2(at.x, y(crown));
        glow(c.x, c.y - 9. * sc, 34. * sc * open, 27. * sc * open, al(WHITE, 0.95 * a));
        glow(c.x, c.y - 30. * sc, 90. * sc * open, 70. * sc * open, al(rgb(0xfff3c0), 0.4 * a));
        for i in 0..12 {
            let sd = if i % 2 == 0 { 1. } else { -1. };
            let r = (18. + (i / 2) as f32 * 9.) * open;
            let v: Vec<Vec2> = (0..=16)
                .map(|j| {
                    let f = j as f32 / 16. * open;
                    let q = f * (2.0 + (i / 2) as f32 * 0.06);
                    c + vec2(sd * r * (1. - (q * 1.35).cos()) * 1.15, -(q * 1.75).sin() * (32. + (i / 2) as f32 * 6.) + f * f * (12. + (i / 2) as f32 * 5.)) * sc
                })
                .collect();
            ribbon(&v, 2.3 * sc, 0.4, al(rgb(0xfffbe2), 0.8 * a));
        }
        // a cool breeze: little lights go up
        for i in 0..16 {
            let f = (t * (0.24 + 0.1 * h01(i)) + h01(i + 50)).fract();
            let p = c + vec2(((f * 5. + i as f32).sin() * 9. + (h01(i + 9) - 0.5) * 30.) * (0.4 + f), -f * 190.) * sc;
            let r = (1.4 + 1.7 * h01(i + 20)) * sc * (1. - f);
            ell(p.x, p.y, r, r, 0., al(WHITE, 0.95 * open * a * (f * 6.).min(1.)));
        }
    }
}
