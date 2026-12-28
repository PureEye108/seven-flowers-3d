//! The seven places in three dimensions: ground, light, everything that stands and moves in them.
use crate::art::label;
use crate::earth_sim as es;
use crate::earth_sim::{side, Song, What, World};
use crate::friends::great_bird;
use crate::gl3::*;
use crate::gl3::Mesh;
use crate::kit::*;
use crate::lands::*;
use crate::stage::*;
use macroquad::prelude::*;

/// one step of the rules in metres of the valley
pub const U: f32 = 0.014;
const PI: f32 = std::f32::consts::PI;

pub fn mood(n: usize, g: f32) -> Mood {
    let m = |sun: (f32, f32), sunc: u32, sb: f32, shade: u32, skyl: u32, top: u32, low: u32, disc: u32, fog: u32, fogs: u32, mist: [f32; 4], r: [u32; 3], g: [u32; 3], x: [f32; 6]| {
        let s = hex(sunc);
        Mood {
            sun: vec3(sun.0.cos() * sun.1.cos(), sun.1.sin(), sun.0.sin() * sun.1.cos()), sunc: [s[0] * sb, s[1] * sb, s[2] * sb], shade: hex(shade), skyl: hex(skyl), top: hex(top), low: hex(low), disc: hex(disc), fog: hex(fog), fogs: hex(fogs), mist,
            ridges: r.map(hex), g0: hex(g[0]), g1: hex(g[1]), path: hex(g[2]), night: x[0], cloud: x[1], size: x[2], ridge: x[3], rays: x[4], snow: x[5], lampc: hex(0xffa850),
        }
    };
    let (a, b) = match n {
        1 => (
            m((-0.75, 0.52), 0xffe6c0, 0.98, 0xa08a92, 0xd8c4ae, 0xe6c493, 0xf8e8c8, 0xfff4d0, 0xf0d8b0, 0xffe8bc, [0.016, 0.1, 0.75, 0.020], [0xdcb98c, 0xcfa574, 0xc09466], [0xd8b27c, 0x8cbf5a, 0xe6cfa2], [0., 0.75, 0.085, 1., 0.62, 0.]),
            m((-0.75, 0.46), 0xffecc6, 1.02, 0x8494ac, 0xc4dcd8, 0x8fcbe4, 0xf8efd2, 0xfff4cc, 0xdfe9d2, 0xfff0c0, [0.013, 0.1, 0.7, 0.026], [0xa9cfc4, 0x8fc2a4, 0x78b088], [0xd8b27c, 0x86bf55, 0xe3cb9c], [0., 0.9, 0.085, 1., 0.80, 0.]),
        ),
        2 => (
            m((0.55, 0.60), 0xa7b4e6, 0.72, 0x5a5a88, 0x7a7cb0, 0x262c52, 0x4d4a74, 0xf4efdc, 0x4a4a72, 0x6a688e, [0.026, 0.1, 0.9, 0.030], [0x3d4263, 0x363a58, 0x2e324c], [0x6d6a86, 0x767a92, 0x8b8298], [1., 0.45, 0.062, 1., 0.42, 0.]),
            m((0.55, 0.60), 0xbdb6e6, 0.80, 0x6d5f8c, 0x9a84b0, 0x34336a, 0xb0708a, 0xf8efd8, 0x7a5a80, 0xb07a86, [0.018, 0.1, 0.9, 0.026], [0x5c5488, 0x4c4474, 0x403a62], [0x7d7286, 0x748a72, 0xa8918c], [1., 0.5, 0.062, 1., 0.50, 0.]),
        ),
        3 => (
            m((-0.35, 0.30), 0xffe4c0, 0.94, 0x8c9a98, 0xc6d0c0, 0xc8cbb6, 0xf0e6cc, 0xfff3c8, 0xdfe0cc, 0xfff0cc, [0.026, -0.7, 0.55, 0.055], [0xb4bfa8, 0xa0ae96, 0x8c9c84], [0xb9a47c, 0x7f9c8c, 0xd0bd96], [0., 0.6, 0.095, 0.9, 0.85, 0.]),
            m((-0.35, 0.32), 0xffe8c4, 1.0, 0x84a0b0, 0xc2e2dc, 0x9fd8dc, 0xfbeed0, 0xfff3c8, 0xdceee2, 0xfff2cc, [0.017, -0.7, 0.6, 0.050], [0x9fd0ae, 0x83c096, 0x67ad7e], [0xbda878, 0x5fb0ac, 0xdcc89c], [0., 0.8, 0.095, 0.9, 0.95, 0.]),
        ),
        4 => (
            m((-0.55, 0.44), 0xf4ecf0, 0.98, 0x8088a6, 0xb4bed4, 0x94a4c4, 0xd6d4de, 0xfff0e4, 0xc4c9dc, 0xeadfe4, [0.020, -4.5, 0.30, 0.030], [0x9aa4c2, 0x8892b2, 0x78829f], [0x9a9a8e, 0x9ab27c, 0xc6bba8], [0., 1., 0.075, 1.75, 0.55, 0.55]),
            m((-0.55, 0.40), 0xffe8dc, 1.12, 0x8290bc, 0xc4d2ee, 0x9cc8ee, 0xfde2e2, 0xfff0e4, 0xdcdcf0, 0xffe6de, [0.014, -4.5, 0.30, 0.034], [0xb3bfe0, 0xa3b0d4, 0x94a2c8], [0xa49c88, 0x9ccb78, 0xdccdb4], [0., 1., 0.075, 1.75, 0.72, 0.45]),
        ),
        5 => (
            m((-0.65, 0.62), 0xffeed6, 0.96, 0x8a9aae, 0xb8cad6, 0x8fb0c8, 0xdcdcd4, 0xfff6d8, 0xc8d4d8, 0xf4ecd8, [0.013, 0.1, 0.8, 0.016], [0x9ab0bc, 0x8ba0a8, 0x7e949a], [0xb4ab80, 0x92ba66, 0xdac8a0], [0., 1., 0.066, 0.85, 0.42, 0.]),
            m((-0.65, 0.58), 0xfff0d4, 1.03, 0x84a0c4, 0xbcdcf0, 0x5fb0ea, 0xe4f2f6, 0xfff8dc, 0xd0e6ee, 0xfff4d8, [0.010, 0.1, 0.8, 0.016], [0xa3cfe4, 0x8cc0d4, 0x7ab4b8], [0xb4ab80, 0x86c45e, 0xe6d3a6], [0., 1.15, 0.066, 0.85, 0.52, 0.]),
        ),
        6 => (
            m((-0.42, 0.40), 0xb4bcf0, 0.80, 0x5a5c94, 0x7e80bc, 0x1c2048, 0x4a4880, 0xfffbe8, 0x54568e, 0x8a88be, [0.020, -1.0, 0.7, 0.050], [0x3a3c70, 0x34366a, 0x2e3062], [0x7678b0, 0x9c9ed0, 0xa8a8dc], [1., 0.3, 0.10, 0.55, 0.62, 0.]),
            m((-0.42, 0.36), 0xe6dcf6, 0.98, 0x7c7cbc, 0xb4b0e0, 0x3c4a90, 0xe0c8e4, 0xfffbec, 0xb4aede, 0xf0dcf0, [0.015, -1.0, 0.7, 0.050], [0x7f86c0, 0x8a8ec8, 0x9696d0], [0xb4b0e2, 0xf0ecfa, 0xf6f0ff], [0.85, 0.5, 0.10, 0.55, 0.85, 0.]),
        ),
        _ => (
            m((-0.50, 0.25), 0xffdaa8, 1.04, 0x9a80a0, 0xd8bcb4, 0xf0b98c, 0xfde8c4, 0xfff2cc, 0xf4d4ac, 0xffe4b0, [0.014, 0.1, 0.7, 0.030], [0xd6c39c, 0xbcc08a, 0x9fb87a], [0xc4b478, 0x9cc460, 0xecd2a2], [0., 0.5, 0.10, 1., 1.0, 0.]),
            m((-0.50, 0.22), 0xffdcac, 1.08, 0x9680a8, 0xe0c4b8, 0xf6bc88, 0xffeac0, 0xfff4d0, 0xf8dab0, 0xffe8b4, [0.012, 0.1, 0.7, 0.030], [0xd8cc9c, 0xc0c88c, 0xa4c07c], [0xc4b478, 0x98c85c, 0xf0d8a8], [0., 0.5, 0.10, 1., 1.15, 0.]),
        ),
    };
    Mood::mix(&a, &b, g)
}
fn vn(x: f32, z: f32) -> f32 {
    let (i, j) = (x.floor(), z.floor());
    let (f, g) = (x - i, z - j);
    let (f, g) = (f * f * (3. - 2. * f), g * g * (3. - 2. * g));
    let h = |a: f32, b: f32| h01((a as i32).wrapping_mul(7349).wrapping_add((b as i32).wrapping_mul(9151)));
    let (a, b) = (h(i, j) + (h(i + 1., j) - h(i, j)) * f, h(i, j + 1.) + (h(i + 1., j + 1.) - h(i, j + 1.)) * f);
    a + (b - a) * g
}
fn line(n: usize, x: f32) -> f32 {
    // the rules' own ground, upside down and in metres; softer outside the walking part
    let s = x / U;
    let y = if n == 1 { es::ground(s.clamp(-300., 5900.)) } else { Land::land(n, s.clamp(-300., LEN[n] + 300.)) };
    (556. - y) * U
}
/// height of the ground
pub fn high(n: usize, x: f32, z: f32) -> f32 {
    let s = x / U;
    let path = side(n, s.clamp(0., 5700.)) * U;
    let d = (z - path).abs();
    let mut y = line(n, x) * (1. - sm(3., 15., d) * 0.55);
    let edge = z.abs();
    let hills = sm(7.5, 24., edge) * (1.5 + 4.2 * vn(x * 0.07 + 5., z * 0.07)) + sm(20., 46., edge) * 3.5;
    let small = (vn(x * 0.5, z * 0.5) - 0.5) * 0.34 * sm(0.9, 3.5, d);
    let end = if n == 1 { 5700. } else { LEN[n] } * U;
    let ends = (sm(-2., -16., x) + sm(end + 2., end + 18., x)) * 3.0 * vn(x * 0.09, z * 0.09 + 9.);
    match n {
        3 => {
            let (a, b) = (SHORE.0 * U, SHORE.1 * U);
            let river = sm(a - 0.9, a + 0.5, x) * (1. - sm(b - 0.5, b + 0.9, x));
            y = y * (1. - river) - 2.4 * river * (1. - sm(10., 13.5, edge)) + small * (1. - river) + sm(10., 26., edge) * (0.5 + 3.8 * vn(x * 0.08, z * 0.08)) + ends;
            y
        }
        4 => {
            let (a, b) = (CLIFF.0 * U, CLIFF.1 * U);
            let wob = (vn(z * 0.4, 3.) - 0.5) * 2.2 * sm(1.4, 4., edge);
            let gap = sm(a + wob - 0.10, a + wob + 1.1, x) * (1. - sm(b - wob - 1.1, b - wob + 0.10, x));
            (y + small + hills * 1.5 + ends) * (1. - gap) - 26. * gap
        }
        6 => {
            let fall = sm(1.7, 4.2, d);
            y + 0.10 * (vn(x * 1.1, z * 1.1) - 0.5) - fall * 2.6 + (vn(x * 0.35, z * 0.35) - 0.5) * 1.1 * fall
        }
        2 => y + small * 0.5 * sm(3.5, 6., d) + hills * 0.9 * sm(11., 24., edge) + ends,
        5 => y + small + hills * 0.7 + ends,
        _ => y + small + hills + ends,
    }
}
/// a place beside the path: x and distance to the side in the units of the rules
pub fn at(n: usize, x: f32, dz: f32) -> Vec3 {
    let (wx, wz) = (x * U, (side(n, x) + dz) * U);
    vec3(wx, high(n, wx, wz), wz)
}
/// what the camera and the figures need to know about the child
pub struct Me {
    pub p: Vec2,
    pub z: f32,
    pub v: Vec2,
    pub walk: f32,
    pub sit: Option<f32>,
    pub sat: f32,
    pub aura: f32,
    pub air: bool,
    pub swim: bool,
    pub nap: f32,
    pub work: bool,
    pub over: bool,
    pub mind: f32,
    pub floor: Option<f32>,
    pub last: bool,
}
#[derive(Clone, Copy)]
struct Still {
    n: &'static str,
    i: Inst,
    /// grows with the health of the place
    grow: bool,
    base: f32,
}
pub struct Valley {
    /// the hands of the child in the garden inside
    hand: [Vec3; 2],
    /// which flowers are already open (first page)
    pub done: [bool; 7],
    /// wide pictures: the child stands this much to the left, beside a page
    pub aside: f32,
    pub s: Stage,
    n: usize,
    things: Vec<Still>,
    pub yaw: f32,
    pub pitch: f32,
    dist: f32,
    free: f32,
    face: f32,
    down: f32,
    air: f32,
    walkk: f32,
    cheer: f32,
    look: f32,
    focus: Vec3,
    old: Vec3,
    calm: [f32; 4],
    /// upright pictures: how much wider, how much higher, how much to the side
    pub frame_: (f32, f32, f32),
    /// where the little lights lead to
    pub to: Option<f32>,
    gap: [Vec3; 3],
    pub solid: Vec<(f32, f32, f32)>,
    pub kid: Vec3,
    pub dt: f32,
    g: f32,
    pub drag: Option<Vec2>,
    pub film: f32,
    pub pick: Option<bool>,
    sparks: Vec<(Vec3, Vec3, f32, u32)>,
}
const PET: [u32; 7] = [0xe2574c, 0xf5b93a, 0x7cc877, 0xd9487a, 0x4f9fd8, 0xf8f5ea, 0xf7c35a];
const WELLC: [u32; 6] = [0xf6a6b8, 0xfff0d0, 0xf7c35a, 0xb9a5e6, 0xffffff, 0xf08a76];
const PEOPLE: [&str; 6] = ["man", "woman", "elder", "farmer", "girl", "post"];
fn arrive(a: f32, b: f32, k: f32) -> f32 {
    let mut d = (b - a) % (2. * PI);
    if d > PI { d -= 2. * PI } else if d < -PI { d += 2. * PI }
    a + d * k
}
fn ele(t: f32, trunk: f32, ear: f32) -> Vec<f32> {
    let piv = |v: Vec3, q: Quat| Mat4::from_translation(v) * Mat4::from_quat(q) * Mat4::from_translation(-v);
    let e = |x: f32, y: f32, z: f32| Quat::from_euler(EulerRot::YXZ, y, x, z);
    let body = Mat4::from_scale(vec3(1. + 0.006 * (t * 1.1).sin(), 1. + 0.008 * (t * 1.1).sin(), 1.));
    let head = body * piv(vec3(0., 0.78, 0.42), e(-0.14 * trunk + 0.03 * (t * 0.8).sin(), 0.06 * (t * 0.5).sin(), 0.));
    let t1 = head * piv(vec3(0., 0.68, 0.80), e(-0.95 * trunk + 0.10 * (t * 0.9).sin(), 0.10 * (t * 0.7).sin(), 0.));
    let t2 = t1 * piv(vec3(0., 0.40, 0.94), e(-0.85 * trunk + 0.14 * (t * 0.9 - 0.8).sin(), 0.14 * (t * 0.7 - 0.6).sin(), 0.));
    let f = 0.25 * (t * 1.7).sin() * ear;
    pack(&[body, head, t1, t2, head * piv(vec3(0.2, 0.85, 0.48), e(0., -f - 0.2 * ear, 0.)), head * piv(vec3(-0.2, 0.85, 0.48), e(0., f + 0.2 * ear, 0.))])
}
impl Valley {
    pub fn new() -> Valley {
        Valley { hand: [Vec3::ZERO; 2], done: [false; 7], aside: 0., s: Stage::new(), n: 0, things: vec![], yaw: 0., pitch: 0.2, dist: 5., free: 0., face: PI / 2., down: 0., air: 0., walkk: 0., cheer: 0., look: 0., focus: Vec3::ZERO, old: Vec3::ZERO, calm: [0.; 4], frame_: (1.5, 0., 0.), to: None, gap: [Vec3::ZERO; 3], solid: vec![], kid: Vec3::ZERO, dt: 0.016, g: 0., drag: None, film: 0., pick: None, sparks: vec![] }
    }
    /// builds the ground and everything that does not move
    pub fn enter(&mut self, n: usize) {
        if self.n == n {
            self.s.first = true;
            return;
        }
        self.n = n;
        self.s.map = n as i32;
        self.things.clear();
        self.solid.clear();
        self.yaw = 0.;
        self.pitch = 0.2;
        self.s.first = true;
        let len = if n == 1 { es::LEN } else { LEN[n] } * U;
        // ---- the ground, finer near the path
        let xs: Vec<f32> = { let mut v = vec![]; let mut x = -46.; while x < len + 46. { v.push(x); x += if x < -6. || x > len + 6. { 1.6 } else { 0.36 }; } v };
        let zs: Vec<f32> = { let mut v = vec![]; let mut z: f32 = -58.; while z < 58. { v.push(z); let a = z.abs(); z += if a < 9. { 0.36 } else if a < 20. { 0.9 } else { 3. }; } v };
        let wide = [0., 0.52, 1.25, 0.55, 0.5, 0.55, 0.0, 0.6][n];
        let mut v = vec![];
        for x in &xs {
            for z in &zs {
                let e = 0.12;
                let y = high(n, *x, *z);
                let nn = vec3(high(n, x - e, *z) - high(n, x + e, *z), 2. * e, high(n, *x, z - e) - high(n, *x, z + e)).normalize();
                let sx = (x / U).clamp(0., 5700.);
                let d = (z - side(n, sx) * U).abs().max(0.) + sm(-1., -6., *x) * 9. + sm(len + 1., len + 6., *x) * 9.;
                let w = if n == 3 && sx > SHORE.0 - 60. && sx < SHORE.1 + 60. { 0. } else { wide };
                v.push(Vert { p: [*x, y, *z], n: [(nn.x * 127.) as i8, (nn.y * 127.) as i8, (nn.z * 127.) as i8, 0], c: [255, (w * 40.) as u8, ((d.min(9.9) + 10.) / 20. * 255.) as u8, 255], b: [0, 0, 255, if n == 6 { 7 } else { 5 }] });
            }
        }
        let q = zs.len() as u32;
        let mut ix = vec![];
        for i in 0..xs.len() as u32 - 1 {
            for j in 0..q - 1 {
                let a = i * q + j;
                ix.extend([a, a + 1, a + q, a + 1, a + q + 1, a + q]);
            }
        }
        // ---- grass in bunches, so that only the near ones are drawn
        let mut grass: Vec<(f32, Vec<Inst>)> = vec![];
        if n != 6 {
            let mut c = -2.;
            let mut id = 0;
            while c < len + 4. {
                for half in 0..2 {
                    let mut l = vec![];
                    for _ in 0..if n == 2 { 170 } else { 430 } {
                        id += 1;
                        let r = |k: i32| h01(id * 5 + k);
                        let x = c + r(1) * 4.;
                        let u = r(2) * 2. - 1.;
                        let sx = (x / U).clamp(0., 5700.);
                        let path = side(n, sx) * U;
                        let z = path + u.signum() * (wide * 0.8 + u.abs().powf(1.5) * 11.);
                        if n == 3 && x > SHORE.0 * U - 0.7 && x < SHORE.1 * U + 0.7 || n == 4 && x > CLIFF.0 * U - 0.5 && x < CLIFF.1 * U + 0.5 {
                            continue;
                        }
                        let d = (z - path).abs();
                        let s = (0.50 + 0.62 * r(3)) * (0.42 + 0.58 * sm(wide, wide + 1.3, d)) * if n == 4 { 0.8 } else { 1. } * (0.6 + 0.8 * vn(x * 0.3, z * 0.3));
                        let mut i = Inst::new(vec3(x, high(n, x, z) - 0.02, z), s).turn(r(4) * 6.28);
                        i.x[0] = 0.8 + 0.6 * vn(x * 0.21 + 3., z * 0.21);
                        i.tint = [1., 1., 1., -2. - r(5)];
                        l.push(i);
                    }
                    let _ = half;
                    if !l.is_empty() {
                        grass.push((c + 2., l));
                    }
                }
                c += 4.;
            }
        }
        // macroquad must find its own settings again afterwards
        let before = Before::keep();
        self.s.set_land(Mesh::new(&v, &ix), grass);
        before.back();
        self.scatter(n, len);
    }
    fn put_still(&mut self, name: &'static str, p: Vec3, s: f32, turn: f32, tint: u32, grow: bool) {
        self.things.push(Still { n: name, i: Inst::new(p, s).turn(turn).col(tint), grow, base: s });
    }
    fn wall(&mut self, p: Vec3, r: f32) {
        self.solid.push((p.x / U, p.z / U, r / U));
    }
    fn house(&mut self, p: Vec3, turn: f32, i: usize, s: f32) {
        let w = [0xf6dcb0, 0xe8cfc4, 0xd9d3e6, 0xf3e3c8, 0xdfe6d2, 0xf0d0b8][i % 6];
        let r = [0xb8583f, 0x5f78a8, 0x9c6a4a, 0x6d5f94, 0xb0503f, 0x4f7fa0][i % 6];
        self.put_still("house", p, s, turn, w, false);
        self.put_still("roof", p, s, turn, r, false);
        self.put_still("frames", p, s, turn, 0xffffff, false);
        self.put_still("panes", p, s, turn, 0xffe39a, false);
        self.wall(p, 1.75 * s);
    }
    fn scatter(&mut self, n: usize, len: f32) {
        let mut id = n as i32 * 1000;
        let mut r = move || { id += 1; h01(id * 3 + 1) };
        let clear = |n: usize, p: Vec3| -> bool {
            let sx = p.x / U;
            match n { 3 => (sx < SHORE.0 - 40. || sx > SHORE.1 + 40.) || p.z.abs() > 12.5, 4 => sx < CLIFF.0 - 90. || sx > CLIFF.1 + 90., _ => true }
        };
        // trees, bushes, stones and flowers beside the path
        let (nt, nb, nr, nf) = match n { 1 => (30, 34, 40, 320), 2 => (22, 26, 16, 90), 3 => (46, 60, 24, 160), 4 => (34, 30, 60, 160), 5 => (30, 36, 30, 420), 6 => (0, 0, 0, 0), _ => (34, 50, 24, 520) };
        for i in 0..nt {
            let x = r() * (len + 24.) - 12.;
            let u = if i % 2 == 0 { 1. } else { -1. };
            let z = u * ((if n == 3 { 13.5 } else if n == 2 { 11. } else { 7.6 }) + r() * r() * 22.);
            let p = vec3(x, high(n, x, z) - 0.05, z);
            if clear(n, p) {
                let s = 0.7 + 0.6 * r();
                self.put_still("tree", p, s * if n == 4 { 0.72 } else { 0.95 }, r() * 6.28, if n == 7 && i % 4 == 0 { 0xffe0a8 } else { 0xffffff }, false);
                if z.abs() < 9.5 { self.wall(p, 0.5); }
            }
        }
        for _ in 0..nb {
            let x = r() * (len + 16.) - 8.;
            let u = if r() > 0.5 { 1. } else { -1. };
            let z = side(n, (x / U).clamp(0., 5700.)) * U * 0.6 + u * (if n == 3 && x > 6. && x < 60. { 11.5 } else { 4.2 } + r() * 11.);
            let p = vec3(x, high(n, x, z) - 0.05, z);
            if clear(n, p) && (n != 2 || z.abs() > 6.8) {
                self.put_still("bush", p, 0.5 + 0.7 * r(), r() * 6.28, 0xffffff, true);
            }
        }
        for _ in 0..nr {
            let x = r() * len;
            let u = if r() > 0.5 { 1. } else { -1. };
            let z = side(n, x / U) * U + u * (1.9 + r() * 9.);
            let p = vec3(x, high(n, x, z) - 0.06, z);
            if clear(n, p) && (n != 2 || z.abs() > 6.) {
                self.put_still("rock", p, 0.25 + 0.55 * r() * r(), r() * 6.28, if n == 4 { 0xe4e6f4 } else { 0xf4ece0 }, false);
            }
        }
        for _ in 0..nf {
            let x = r() * len;
            let u = if r() > 0.5 { 1. } else { -1. };
            let z = side(n, x / U) * U + u * (0.9 + r() * r() * 8.);
            // flowers like company
            let (x, z) = if r() > 0.4 { ((x * 0.5).floor() * 2. + r() * 1.3, z) } else { (x, z) };
            let y = high(n, x, z);
            let p = vec3(x, y + 0.12 + 0.13 * r(), z);
            if clear(n, p) && n != 6 {
                self.put_still("bloom", p, 0.9 + 0.7 * r(), r() * 6.28, WELLC[(r() * 5.99) as usize], true);
            }
        }
        let bam: &[f32] = if n == 1 { &es::BAMBOO } else { MUSIC[n] };
        for b in bam {
            for (k, d) in [(0., -150.), (46., -190.), (-54., -185.)] {
                let p = at(n, b + k, d);
                self.put_still("bamboo", p - vec3(0., 0.05, 0.), 0.95 + 0.1 * (k * 0.02), k, 0xffffff, false);
            }
            let p = at(n, *b, -168.);
            self.wall(p, 0.55);
        }
        match n {
            1 => {
                let p = at(1, 40., -390.);
                self.house(p, 0.75, 0, 1.05);
                for t in es::TREES {
                    let p = at(1, t + 20., 88.);
                    self.put_still("tree", p - vec3(0., 0.05, 0.), 0.86, t, 0xffffff, false);
                    self.wall(p, 0.42);
                }
                let p = at(1, es::CART + 10., 62.);
                self.put_still("cart", p, 1., 0.5, 0xffffff, false);
                let p = at(1, es::HORN, -48.);
                self.put_still("horn", p, 1., 0.4, 0xffffff, false);
            }
            2 => {
                for (i, x) in HOUSES.iter().enumerate() {
                    let z = -1.; 
                    let p = at(2, *x, 0.) * vec3(1., 0., 1.) + vec3(-0.4, 0., z * 3.35);
                    let p = vec3(p.x, high(2, p.x, p.z + 1.) - 0.02, p.z);
                    self.house(p, 0., i, 1.);
                    let q = at(2, x + 170., 0.) + vec3(0.4, 0., 4.1);
                    self.house(vec3(q.x, high(2, q.x, q.z - 1.) - 0.02, q.z), PI, i + 3, 1.0);
                }
                for x in [150., 2300., 2660., 3960.] {
                    let q = at(2, x, 0.) + vec3(0., 0., if x < 200. || x > 3900. { -4.2 } else { 4.3 });
                    self.house(vec3(q.x, high(2, q.x, q.z) - 0.02, q.z), if q.z < 0. { 0. } else { PI }, (x as usize / 100) % 6, 0.95);
                }
                for t in FRUIT[2] { let p = at(2, t + 20., 92.); self.put_still("tree", p, 0.62, *t, 0xffffff, false); self.wall(p, 0.35); }
                for (i, x) in PAPER.iter().enumerate() {
                    let p = at(2, *x, -46.);
                    self.put_still("table", p, 0.62, 0., [0xffffff, 0xf4e8ff, 0xe8f4ff][i], false);
                }
                let p = at(2, BENCH, -56.);
                self.put_still("table", p, 1., 0.05, 0xffffff, false);
                let p = at(2, OVEN, -90.);
                self.put_still("oven", p, 1.1, 0.15, 0xffffff, false);
                self.wall(p, 0.75);
            }
            3 => {
                for t in FRUIT[3] { if clear(3, at(3, *t, 90.)) { let p = at(3, t + 20., 95.); self.put_still("tree", p, 0.8, *t, 0xffffff, false); self.wall(p, 0.4); } }
                // green islands on the water, lotus, reeds
                for _ in 0..70 {
                    let x = SHORE.0 * U + r() * (SHORE.1 - SHORE.0) * U;
                    let z = if r() > 0.5 { 1. } else { -1. } * (2.6 + r() * 8.5);
                    let s = 0.3 + 0.4 * r();
                    self.things.push(Still { n: "bush", i: Inst::new(vec3(x, -0.80, z), s).turn(r() * 6.28).tall(0.42), grow: false, base: s });
                    if r() > 0.35 {
                        self.put_still("bloom", vec3(x + 0.2, -0.52, z), 1.6, r() * 6.28, if r() > 0.5 { 0xf6a6c8 } else { 0xfff6f0 }, true);
                    }
                }
                for q in [SHORE.0 - 20., SHORE.1 + 20.] {
                    for j in 0..5 {
                        let x = (q + (j as f32 - 2.) * 22.) * U;
                        self.put_still("board", vec3(x, 0.02 + high(3, q * U + if q < 1000. { -0.8 } else { 0.8 }, 0.) * 0.5, side(3, q) * U), 1.05, 0., 0xb98f60, false);
                    }
                }
            }
            4 => {
                for t in FRUIT[4] { let p = at(4, t + 20., 92.); self.put_still("tree", p, 0.7, *t, 0xffffff, false); self.wall(p, 0.4); }
                for j in 0..5 {
                    let p = at(4, WOOD + j as f32 * 6. - 10., -44.);
                    self.put_still("board", p + vec3(0., 0.06 + 0.075 * j as f32, 0.), 0.95, 0.1 * j as f32 - 0.2, [0xc99a62, 0xb98a56][j % 2], false);
                }
                let p = at(4, CHIMEBOX, -40.);
                self.put_still("basket", p, 1.6, 0., 0xffffff, false);
                for _ in 0..60 {
                    // clouds down in the gorge
                    let x = CLIFF.0 * U + 1. + r() * ((CLIFF.1 - CLIFF.0) * U - 2.);
                    let z = r() * 60. - 30.;
                    let s = 1.8 + 2.6 * r();
                    self.put_still("puff", vec3(x, -6.5 - 4. * r() - z.abs() * 0.02, z), s, r() * 6.28, 0xffffff, false);
                }
            }
            5 => {
                for (e, s) in [(ELDER[0], -1.), (ELDER[1], 1.)] {
                    for (i, (dx, dz, t)) in [(-250., -200., 0.35f32), (40., -260., 0.), (260., 250., PI - 0.2), (-90., 270., PI)].into_iter().enumerate() {
                        let p = at(5, e + dx * s * -1., dz);
                        self.house(p - vec3(0., 0.05, 0.), t, i * 2 + if s > 0. { 1 } else { 0 }, 0.92);
                    }
                }
                for t in FRUIT[5] { let p = at(5, t + 20., 92.); self.put_still("tree", p, 0.8, *t, 0xffffff, false); self.wall(p, 0.4); }
                for x in PERCH { let p = at(5, x, -34.); self.put_still("perch", p, 1., 0.3, 0xffffff, false); }
                let p = at(5, WELL, -78.);
                self.put_still("well", p, 0.95, 0.2, 0xffffff, false);
                self.wall(p, 0.68);
            }
            6 => {
                for j in 0..190 {
                    let x = -14. + r() * (len + 28.);
                    let sx = (x / U).clamp(0., 5700.);
                    let far = r();
                    let z = side(6, sx) * U + if j % 2 == 0 { 1. } else { -1. } * (2.6 + far * far * 30.);
                    let s = 0.7 + 1.6 * r() + far * 1.4;
                    self.put_still("puff", vec3(x, high(6, x.clamp(0., len), side(6, sx) * U) - 0.9 - far * 1.2 - s * 0.12, z), s, r() * 6.28, 0xffffff, false);
                }
                for x in FRUIT[6] { let p = at(6, *x, 78.); self.put_still("tree", p - vec3(0., 0.1, 0.), 0.55, *x, 0xcfd4ff, false); }
            }
            _ => {
                let p = at(7, 40., -390.);
                self.house(p, 0.75, 0, 1.05);
                let p = at(7, GUIDE[7] + 44., -40.);
                self.put_still("table", p, 0.55, 0.2, 0xffffff, false);
                self.put_still("teapot", p + vec3(0., 0.43, 0.), 0.9, 0.4, 0xffffff, false);
            }
        }
    }
    // ------------------------------------------------------------------ small helpers
    /// a flower head made of petals; `open` 0 closed .. 1 open, `lit` how many petals have colour
    pub fn head(&mut self, p: Vec3, r: f32, n: usize, col: u32, lit: f32, open: f32, look: Quat, spin: f32) {
        let rows: Vec<(usize, f32, f32, f32)> = if n > 100 { (0..7).map(|i| (12 + i * 2, 0.30 + 0.118 * i as f32, 1.12 - 0.175 * i as f32, 0.40)).collect() } else if n == 2 { vec![(2, 1., 0.12, -0.35)] } else if n > 9 { vec![(n, 1., 0.06, 0.52), (n / 2, 0.62, 0.42, 0.45)] } else if n == 4 { vec![(4, 1., 0.34, -0.10)] } else { vec![(n, 1., 0.14, 0.10)] };
        let grey = mix(rgb(0xd8cfc2), rgb(col), 0.12);
        let mut id = 0;
        for (row, (m, len, up, thin)) in rows.into_iter().enumerate() {
            for i in 0..m {
                let a = (i as f32 + row as f32 * 0.5) / m as f32 * 2. * PI + spin;
                let on = (i as f32 + 0.5) / m as f32 <= lit + 0.001;
                let tilt = up + (1.32 - up) * (1. - open);
                let q = look * Quat::from_rotation_y(a) * Quat::from_rotation_x(-tilt);
                let c = if n > 100 { mix(rgb(PET[(i + row) % 7]), WHITE, 0.18) } else if on { mix(rgb(col), WHITE, 0.10 * row as f32) } else { grey };
                let mut k = Inst::new(p + look * vec3(0., 0.012 * (6 - row.min(6)) as f32 * r, 0.), r * len).rot(q);
                let l = 1.04 + if i % 2 == 0 { 0.045 } else { -0.045 };
                k.tint = [c.r * l, c.g * l, c.b * l, 0.];
                k.x = [1. + 0.3 * (1. - open), 1., 1., thin];
                self.s.put("petal", k);
                id += 1;
            }
        }
        let _ = id;
        let c = Inst::new(p + look * vec3(0., 0.05 * r, 0.), r * 0.19).rot(look).col(if lit > 0.1 { 0xf7c040 } else { 0xb9a98c }).tall(0.62).edge();
        self.s.put("ball", c);
    }
    /// the flower of a place, on its stem
    pub fn flower(&mut self, base: Vec3, h: f32, r: f32, i: usize, lit: f32, open: f32) -> Vec3 {
        let t = self.s.t;
        let (n, c) = ([4, 6, 10, 12, 16, 2, 1000][i], PET[i]);
        let b = (t * 0.9 + i as f32).sin() * 0.05;
        self.s.put("stem", Inst::new(base, h).turn(0.6).edge());
        let to = (self.s.cam.eye - base) * vec3(1., 0., 1.);
        let d = (to.normalize_or_zero() * (0.62 + 0.25 * open) + Vec3::Y * 0.75 + vec3(b, 0., b)).normalize();
        let top = base + vec3(b * h, h * 1.0, b * h * 0.6);
        // an open flower turns slowly
        let spin = if lit > 0.99 { t * 0.32 * sm(0.8, 1., open) } else { 0. };
        self.head(top, r, n, c, lit, open, Quat::from_rotation_arc(Vec3::Y, d), spin + if n == 4 { 0.785 } else { 0. });
        if lit > 0.99 {
            let (rr, u) = self.s.right_up();
            let c = hex(c);
            self.s.glow.dot(top, r * (2.0 + 1.4 * open), rr, u, [c[0] * 0.6 + 0.4, c[1] * 0.6 + 0.35, c[2] * 0.6 + 0.2, 0.22 + 0.20 * open]);
        }
        top
    }
    pub fn person(&mut self, who: usize, p: Vec3, yaw: f32, s: f32, pose: Pose) {
        self.s.fig(PEOPLE[who % 6], Inst::new(p, s).turn(yaw).edge(), &pose);
    }
    fn to_me(&self, p: Vec3, idle: f32) -> f32 {
        let d = self.kid - p;
        let near = 1. - sm(3., 6., d.length());
        arrive(idle, d.x.atan2(d.z), near)
    }
    fn tangle(&mut self, p: Vec3, s: f32, i: usize) {
        let t = self.s.t + i as f32 * 2.;
        let to = self.s.cam.eye - p;
        let q = Quat::from_rotation_y(to.x.atan2(to.z)) * Quat::from_rotation_z((t * 2.1).sin() * 0.25);
        self.s.put("tangle", Inst::new(p, s * (1. + 0.05 * (t * 9.).sin())).rot(q).edge());
    }
    fn butterfly(&mut self, p: Vec3, i: usize) {
        let t = self.s.t * 1.0 + i as f32;
        let f = 0.35 + 0.75 * (t * 11.).sin().abs();
        let q = Quat::from_rotation_y(t * 0.7) * Quat::from_rotation_x(-0.3);
        for k in [0., PI] {
            let w = q * Quat::from_rotation_y(k) * Quat::from_rotation_z(f);
            let mut i_ = Inst::new(p, 0.95).rot(w).col([0xf6a93b, 0x7fb8e8, 0xf08fb0, 0xb79ae0][i % 4]).edge();
            if k > 0. { i_.at[3] = 0.95; }
            self.s.put("fly", i_);
        }
    }
    pub fn bird(&mut self, p: Vec3, yaw: f32, s: f32, c: u32, fly: bool, ph: f32) {
        let t = self.s.t * if fly { 9. } else { 0. } + ph;
        let q = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(if fly { 0. } else { -0.25 });
        self.s.put("bird", Inst::new(p, s).rot(q).col(c).edge());
        for k in [1., -1.] {
            let a = if fly { 0.15 + 0.75 * t.sin() } else { -1.25 };
            let w = q * if k > 0. { Quat::IDENTITY } else { Quat::from_rotation_z(PI) } * Quat::from_rotation_z(a) * if fly { Quat::IDENTITY } else { Quat::from_rotation_y(0.9 * k) };
            self.s.put("bwing", Inst::new(p + q * vec3(0.06 * k, 0.03, 0.) * s, s).rot(w).col(c).edge());
        }
    }
    pub fn crane(&mut self, p: Vec3, yaw: f32, s: f32, bank: f32) {
        let t = self.s.t * 2.1;
        let q = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(bank);
        self.s.put("crane", Inst::new(p, s).rot(q).edge());
        for k in [1., -1.] {
            let a = 0.10 + 0.42 * t.sin();
            let w = q * if k > 0. { Quat::IDENTITY } else { Quat::from_rotation_z(PI) } * Quat::from_rotation_z(a);
            self.s.put("cwing", Inst::new(p + q * vec3(0.12 * k, 0.06, 0.10) * s, s).rot(w).edge());
        }
    }
    /// a companion never stands inside the child or in front of it: it steps softly to the side
    fn aside(&mut self, i: usize, p: Vec3, r: f32) -> Vec3 {
        let rel = vec2(p.x - self.kid.x, p.z - self.kid.z);
        let c = vec2(self.s.cam.eye.x - self.kid.x, self.s.cam.eye.z - self.kid.z).normalize_or_zero();
        let s = vec2(-c.y, c.x);
        let (a, b) = (rel.dot(s), rel.dot(c));
        let mut to = Vec3::ZERO;
        if a.abs() < r && b > -r && b < 2.4 {
            // how far it has to go sideways: all the way beside the child, less when it is well behind
            let want = r * (1. - (b.min(0.) / r).powi(2)).max(0.).sqrt();
            let side = if (a + self.gap[i].dot(vec3(s.x, 0., s.y))) < 0. { -1. } else { 1. };
            let d = s * (side * want.max(a.abs()) - a);
            to = vec3(d.x, 0., d.y);
        }
        let e = 1. - (-self.dt * 3.5).exp();
        self.gap[i] += (to - self.gap[i]) * e;
        p + self.gap[i]
    }
    fn goat(&mut self, p: Vec3, yaw: f32, s: f32, walk: f32, low: f32) {
        let q = Quat::from_rotation_y(yaw);
        let p = p - vec3(0., 0.36 * low * s, 0.);
        self.s.put("goat", Inst::new(p, s).rot(q).edge());
        for (i, (x, z)) in [(0.11, 0.20), (-0.11, 0.20), (0.11, -0.26), (-0.11, -0.26)].into_iter().enumerate() {
            let a = (walk + if i == 0 || i == 3 { 0. } else { PI }).sin() * 0.5 * (1. - low) + low * if i < 2 { -1.4 } else { 1.4 };
            self.s.put("gleg", Inst::new(p + q * vec3(x, 0.50, z) * s, s).rot(q * Quat::from_rotation_x(a)).edge());
        }
    }
    /// the dragon of lanterns along a line in the air; gives back where the neck is
    pub fn dragon(&mut self, f: impl Fn(f32) -> Vec3, s: f32, show: f32, ghost: bool) -> (Vec3, f32) {
        let n = 22;
        let t = self.s.t;
        let col = [0xf0614f, 0xf6c445, 0x7cc877, 0x6fb4e8, 0xb79ae0, 0xf6a6c8, 0xfff0c8];
        for i in 1..n {
            let q = i as f32 * 0.046;
            if q > show {
                break;
            }
            let p = f(q);
            let r = s * (1.12 - 0.72 * (i as f32 / n as f32).powf(1.5));
            let k = Inst::new(p, r).turn(t * 0.2 + i as f32).col(col[i % 7]).lit(0.62);
            if ghost { self.s.ghosts.push(("lantern", k.show(0.6))) } else {
                self.s.put("lantern", k.edge());
                let (rr, u) = self.s.right_up();
                let c = hex(col[i % 7]);
                self.s.glow.dot(p, r * 0.8, rr, u, [c[0], c[1] * 0.8, c[2] * 0.5, 0.28]);
            }
        }
        let p = f(0.);
        let d = (f(0.) - f(0.03)).normalize_or_zero();
        let yaw = d.x.atan2(d.z);
        let q = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-d.y.asin() * 0.7);
        let k = Inst::new(p, s * 1.25).rot(q).col(0xffffff).edge();
        if ghost { self.s.ghosts.push(("dhead", Inst::new(p, s * 1.25).rot(q).col(0xffb070).show(0.7))) } else { self.s.put("dhead", k) }
        (p, yaw)
    }
    pub fn elephant(&mut self, p: Vec3, yaw: f32, s: f32, trunk: f32, ear: f32) {
        let t = self.s.t;
        self.s.fig_raw("elephant", Inst::new(p, s).turn(yaw).edge(), ele(t, trunk, ear));
        let q = Quat::from_rotation_y(yaw);
        for (x, z, r) in [(0.02, -0.36, 0.062), (0.12, -0.12, 0.07), (-0.13, -0.16, 0.06), (0.05, 0.12, 0.066), (-0.08, 0.26, 0.055)] {
            self.s.put("tree", Inst::new(p + q * vec3(x, 0.88 - x.abs() * 0.4, z) * s, s * r).turn(x * 40.).edge());
        }
    }
    pub fn text(&self, k: &K, p: Vec3, s: &str, size: f32, a: f32) {
        if let Some(q) = self.s.seen(p, k) {
            let (l, t, r, b) = k.box_;
            if q.x > l + 30. && q.x < r - 30. && q.y > t + 128. && q.y < b - 20. {
                // stays inside the picture
                let half = k.tw(s, size) / 2. + size * 0.85 + 6.;
                let x = if k.tall { q.x.clamp(l + half.min(300.), r - half.min(300.)) } else { q.x };
                label(k, s, x, q.y, size, a);
            }
        }
    }
    /// little lights that fly from the child to the next thing to do
    pub fn lead(&mut self, x: f32, a: f32) {
        let to = x * U;
        let d = to - self.kid.x;
        if a <= 0. || d.abs() < 0.9 { return; }
        let (r, u) = self.s.right_up();
        let t = self.s.t;
        let n = 7;
        for j in 0..n {
            let q = (t * 0.16 + j as f32 / n as f32).fract();
            let go = 0.5 + q * 5.2;
            if go > d.abs() { continue; }
            let px = self.kid.x + d.signum() * go;
            let path = side(self.n, px / U) * U;
            let pz = self.kid.z + (path - self.kid.z) * sm(0.2, 2.6, go) + 0.10 * (t * 1.3 + j as f32 * 2.).sin();
            let y = if self.wooden(px / U) { self.kid.y } else { high(self.n, px, pz) } + 0.34 + 0.09 * (t * 1.7 + j as f32 * 1.9).sin();
            let f = a * sm(0., 0.12, q) * (1. - sm(0.75, 1., q));
            // they start beside the child, not behind its back
            let p = vec3(px, y, pz) + r * (0.62 * (1. - sm(0.8, 3.6, go)));
            self.s.over.dot(p, 0.21, r, u, [1., 0.66, 0.10, 0.50 * f]);
            self.s.over.dot(p, 0.075, r, u, [1., 0.97, 0.74, f]);
            self.s.glow.dot(p, 0.32, r, u, [1., 0.80, 0.36, 0.35 * f]);
        }
    }
    fn lamp(&mut self, p: Vec3, r: f32, bright: f32) {
        let (rr, u) = self.s.right_up();
        self.s.lamps.push([p.x, p.y, p.z, r]);
        self.s.glow.dot(p, r * 0.42, rr, u, [1., 0.66, 0.30, 0.42 * bright]);
        self.s.glow.dot(p, r * 0.13, rr, u, [1., 0.86, 0.56, 0.6 * bright]);
    }
    fn wide(&mut self, pts: &[Vec3], r: f32, c: u32, a: f32) {
        let e = self.s.cam.eye;
        let c = hex(c);
        self.s.over.band(pts, r * 2.6, r * 2.6, e, [c[0], c[1], c[2], a * 0.35], true);
        self.s.over.band(pts, r, r, e, [c[0], c[1], c[2], a], true);
    }
    /// turning the camera: right mouse button, or a finger on the free side
    pub fn turn(&mut self, d: Vec2) {
        self.yaw += d.x * 0.0052;
        self.pitch = (self.pitch + d.y * 0.0036).clamp(-0.05, 0.85);
        self.free = 3.;
    }
    /// what the arrows mean, seen from the camera
    pub fn way(&self, x: f32, y: f32) -> Vec2 {
        let f = vec2(self.yaw.cos(), self.yaw.sin());
        let r = vec2(-self.yaw.sin(), self.yaw.cos());
        f * y + r * x
    }
    // ------------------------------------------------------------------ one picture
    fn begin(&mut self, k: &K, m: &Me, g: f32, dt: f32) {
        self.dt = dt;
        self.g = g;
        let n = self.n;
        self.s.start();
        self.s.t += dt;
        let t = self.s.t;
        let sit = m.sit.is_some();
        let x = m.p.x * U;
        let z = m.z * U;
        // the height: on the ground of the valley, or on a boat, a bridge
        let ground = if m.floor.is_some() && self.wooden(m.p.x) { (556. - m.floor.unwrap()) * U } else { high(n, x, z) };
        let y = if m.swim || m.floor.is_none() { (556. - m.p.y) * U } else { ground + (m.floor.unwrap() - m.p.y).max(0.) * U };
        let p = vec3(x, y, z);
        let first = self.s.first;
        self.s.first = false;
        if first {
            self.kid = p;
            self.focus = p + vec3(0., 1., 0.);
            self.old = p;
            self.dist = 5.2;
            self.down = if sit { 1. } else { 0. };
        }
        self.kid = vec3(p.x, self.kid.y + (p.y - self.kid.y) * if m.air { 1. } else { 1. - (-dt * 18.).exp() }, p.z);
        let sp = m.v.length() * U;
        let e = |k: f32| 1. - (-dt * k).exp();
        self.walkk += ((sp / 1.7).min(1.15) * (!m.air) as i32 as f32 - self.walkk) * e(7.);
        self.air += (m.air as i32 as f32 - self.air) * e(8.);
        self.down += (sit as i32 as f32 - self.down) * e(3.4);
        if sp > 0.25 && !sit {
            self.face = arrive(self.face, m.v.x.atan2(m.v.y), e(5.5));
        }
        if sit {
            // turns softly, so that we can see the hands and the quiet face
            let d = self.s.cam.eye - self.kid;
            self.face = arrive(self.face, d.x.atan2(d.z) - 0.30, e(2.2));
        }
        // ---- camera
        self.free = (self.free - dt).max(0.);
        if sp > 0.6 && self.free <= 0. && !sit {
            let want = m.v.y.atan2(m.v.x);
            let mut d = (want - self.yaw) % (2. * PI);
            if d > PI { d -= 2. * PI } else if d < -PI { d += 2. * PI }
            if d.abs() < 1.9 { self.yaw += d * e(0.42) * (1. - d.abs() / 2.2); }
            self.pitch += (0.20 - self.pitch) * e(0.4);
        }
        let near = if sit { sm(0.1, 3., m.sat) } else { 0. };
        let deep = if m.last { 0. } else { sm(10., 13., m.sat) } * sit as i32 as f32;
        // sitting down and getting up again: never a jump, always a slow glide
        let ease = if first { 1. } else { e(if sit { 3.6 } else { 2.2 }) };
        self.calm[0] += (near - self.calm[0]) * ease;
        self.calm[1] += (deep - self.calm[1]) * ease;
        self.calm[2] += (self.calm[0] - self.calm[2]) * ease;
        self.calm[3] += (self.calm[1] - self.calm[3]) * ease;
        let (near, deep) = (self.calm[2], self.calm[3]);
        let want = 5.1 - 2.15 * near + 2.9 * deep + if n == 7 && m.last && sit { 4.2 * sm(6., 16., m.sat) } else if m.last && sit { 0.5 } else { 0. };
        self.dist += (want - self.dist) * e(1.5);
        let tall = 1.12 - 0.42 * near + 0.35 * deep + if n == 7 && m.last && sit { 0.75 * sm(6., 16., m.sat) } else { 0. };
        let to = self.kid + vec3(0., tall, 0.);
        self.focus += (to - self.focus) * vec3(e(5.), e(3.), e(5.));
        let lift = self.pitch - 0.10 * near * (1. - deep) + 0.16 * deep;
        let yaw = self.yaw + if n == 3 || n == 4 { 0.42 } else { 0.13 } + 0.02 * (t * 0.21).sin();
        let dir = vec3(yaw.cos() * lift.cos(), -lift.sin(), yaw.sin() * lift.cos());
        let mut dist = self.dist;
        // never through a wall
        for (sx, sz, sr) in &self.solid {
            if *sr < 60. { continue; }
            let c = vec2(sx * U, sz * U) - vec2(self.focus.x, self.focus.z);
            let b = -vec2(dir.x, dir.z).normalize();
            let along = c.dot(b);
            let off = (c - b * along).length();
            let r = sr * U * 1.18;
            if along > 0. && off < r {
                dist = dist.min((along - (r * r - off * off).sqrt() - 0.25).max(2.9));
            }
        }
        let mut eye = self.focus - dir * dist;
        // close to a wall the eye goes up instead, and looks over the child
        eye.y += (self.dist - dist).max(0.) * 0.42;
        let floor = high(n, eye.x, eye.z).max(if n == 3 { -0.67 } else { -3. }) + 0.42;
        if eye.y < floor { eye.y = floor; }
        let eye = if first { eye } else { self.s.cam.eye + (eye - self.s.cam.eye) * e(9.) };
        let side = vec3(-yaw.sin(), 0., yaw.cos()) * 0.35 * (1. - near);
        self.s.cam.eye = eye;
        self.s.cam.at = self.focus + side + vec3(0., 0.02, 0.);
        self.s.cam.fov = 0.80 - 0.06 * near;
        self.s.cam.focus = (self.kid + vec3(0., 0.8, 0.) - eye).length();
        self.s.cam.blur = 0.25 + 0.75 * near * (1. - deep);
        // ---- light, wind, dust
        self.s.mood = mood(n, g);
        self.s.me = self.kid;
        self.s.green = [g; 4];
        let gust = 0.35 + 0.35 * (t * 0.31).sin() + 0.2 * (t * 0.83 + 1.).sin();
        self.s.wind = vec3(0.32, 0., 0.14) * gust.max(0.05) * if n == 4 { 1.8 } else { 1. };
        self.s.still += ((if sit { sm(2., 6., m.sat) } else { 0. }) - self.s.still) * e(2.);
        let push = (self.kid - self.old) / dt.max(0.001);
        self.old = self.kid;
        self.s.grey += (((55. - m.mind) / 55.).clamp(0., 1.) * 0.9 - self.s.grey) * e(3.);
        self.look += ((t * 0.43).sin() * (t * 0.17).cos() * 0.7 * (1. - self.walkk.min(1.)) - self.look) * e(2.);
        let _ = k;
        self.s.dust(dt, n as i32, push.clamp_length_max(4.));
        for q in self.things.clone() {
            let mut i = q.i;
            if q.grow {
                let l = if n == 1 { self.green_at(i.at[0] / U) } else { g };
                let h = (i.at[0] * 7.3).fract().abs() * 0.4;
                let f = sm(0.25 + h, 0.65 + h, l);
                if f <= 0.02 { continue; }
                i.at[3] = q.base * f;
                if q.n == "bloom" { i.at[1] -= 0.12 * (1. - f); }
            }
            if n == 1 && q.n == "tree" { let l = self.green_at(i.at[0] / U); i.tint = [0.93 + 0.25 * (1. - l), 0.86 + 0.14 * l, 0.62 + 0.38 * l, 0.]; }
            if q.n == "panes" { i.tint = if n == 2 { [0.36, 0.38, 0.52, 0.] } else { [1., 0.92, 0.70, 0.] }; }
            self.s.put(q.n, i);
        }
    }
    fn green_at(&self, x: f32) -> f32 {
        let g = &self.s.green;
        let mut v = g[0];
        v += (g[1] - v) * sm(2000., 2250., x);
        v += (g[2] - v) * sm(3130., 3330., x);
        v += (g[3] - v) * sm(4350., 4560., x);
        v.max(1. - sm(350., 720., x)).clamp(0., 1.)
    }
    fn wooden(&self, x: f32) -> bool {
        self.n == 3 && x > SHORE.0 && x < SHORE.1 || self.n == 4 && x > CLIFF.0 && x < CLIFF.1
    }
    /// the child, standing, walking, sitting
    fn child(&mut self, m: &Me, girl: bool, p: Vec3, carry: f32) {
        let t = self.s.t;
        let (a, b) = if girl { ("an", "an_sit") } else { ("bach", "bach_sit") };
        let d = self.down;
        self.cheer *= 1. - self.dt * 2.;
        let nap = if m.nap > 0. { 1. } else { 0. };
        if d < 0.93 {
            let pose = Pose { step: m.walk * 1.35, walk: self.walkk * (1. - d), air: self.air, work: m.work as i32 as f32, carry, look: self.look, nod: 0.06 * (t * 0.6).sin() + nap * 0.5 + m.over as i32 as f32 * 0.25, low: sm(0., 0.8, d).max(nap * 0.55), t, touch: 0.55 * self.walkk * (carry < 0.1) as i32 as f32, bow: m.over as i32 as f32 * 0.25, ..Default::default() };
            let y = if m.swim { -0.62 } else { 0. };
            self.s.fig(a, Inst::new(p + vec3(0., y, 0.), 1.).turn(self.face).edge().show(1. - sm(0.45, 0.9, d)), &pose);
        }
        // in a boat the child sits on the seat board, so that both hands can be seen
        let up = if self.n == 3 && self.wooden(m.p.x) && !m.swim { 0.36 } else { 0. };
        let p = p + vec3(0., up * sm(0.3, 0.9, d), 0.);
        if d > 0.45 && up > 0. {
            for q in [-0.17, 0.17] {
                let o = vec3(self.face.sin(), 0., self.face.cos()) * q;
                self.s.put("board", Inst::new(p + o - vec3(0., 0.05, 0.), 0.72).turn(self.face + PI / 2.).col(0xb98f60).show(sm(0.45, 0.8, d)));
            }
        }
        if d > 0.45 {
            let br = 1. + 0.007 * (t * 1.5).sin();
            let mut i = Inst::new(p, 1.).turn(self.face).edge().show(sm(0.5, 0.95, d));
            i.x[0] = br;
            self.s.fig_raw(b, i, rest(t));
        }
        if m.aura > 0. {
            self.s.connect(p, 1., m.sat * 0.5, m.aura);
        }
    }
    fn worries(&mut self, l: &[(Vec2, f32, u8, usize)]) {
        for (p, z, st, i) in l {
            let q = vec3(p.x * U, 0., z * U);
            let y = if self.wooden(p.x) { 0. } else { high(self.n, q.x, q.z) - line(self.n, q.x) };
            let q = vec3(q.x, (556. - p.y) * U + y, q.z);
            if *st == 2 { self.butterfly(q, *i) } else { self.tangle(q, if *st == 1 { 0.85 } else { 1.15 }, *i) }
        }
    }
    pub fn earth(&mut self, k: &K, w: &World, g: [f32; 4], see: f32, sat: f32, aura: f32, girl: bool, talk: bool, end: f32, dt: f32) {
        let last = w.petals.iter().all(|p| *p) && w.far(es::FLOWER) < 190.;
        let m = Me { p: w.p, z: w.z, v: vec2(w.v.x, w.vz), walk: w.walk, sit: w.sit, sat, aura, air: w.air, swim: false, nap: w.nap, work: w.doing.map(|d| World::time_for(d.0) > 0.).unwrap_or(false), over: w.over, mind: w.mind, floor: Some(es::ground(w.p.x)), last };
        let all = g.iter().sum::<f32>() / 4.;
        self.s.green = g;
        self.begin(k, &m, all, dt);
        self.s.green = g;
        let t = self.s.t;
        // ---- Granny, fruit
        let p = at(1, es::GRANNY + 6., -58.);
        let yaw = self.to_me(p, 0.8);
        self.s.fig("granny", Inst::new(p, 0.96).turn(yaw).edge(), &Pose { t, bow: 0.10, nod: if talk { 0.08 * (t * 5.).sin() } else { 0. }, cheer: 0., touch: 0.2 + if talk { 0.4 } else { 0. }, ..Default::default() });
        for i in 0..4 {
            let p = at(1, es::TREES[i] + 20., 88.);
            for j in 0..7 {
                let a = j as f32 * 2.4 + i as f32;
                if w.fruit[i] <= 0. {
                    self.s.put("ball", Inst::new(p + vec3(a.cos() * 1.25, 2.35 + 0.35 * (a * 3.).sin(), a.sin() * 1.25), 0.10).col(0xf6a030).tall(1.25));
                    self.s.rod(p + vec3(a.cos() * 1.25, 2.45 + 0.35 * (a * 3.).sin(), a.sin() * 1.25), p + vec3(a.cos() * 1.2, 2.85, a.sin() * 1.2), 0.012, 0x6f8a4a);
                }
            }
        }
        // ---- things lying about
        for (i, r) in w.rub.iter().enumerate() {
            let p = at(1, r.x, 0.);
            if r.z > 0. {
                let q = at(1, r.x + 6., 26.);
                self.s.put("drytree", Inst::new(q, 1.0).turn(i as f32));
                if g[0] > 0.1 { self.s.put("treetop", Inst::new(q, 0.2 + 0.8 * g[0]).turn(i as f32)); }
            }
            if r.st == 0 {
                let n = ["bottle", "bag", "can", "tyre"][i % 4];
                let n = if r.z > 0. { "bag" } else { n };
                self.s.put(n, Inst::new(p + vec3(0., r.z * U + 0.01, 0.), 1.25).turn(i as f32 * 1.7).edge());
            }
        }
        let c = at(1, es::CART + 10., 62.);
        for i in 0..w.cleaned() {
            self.s.put(["bottle", "bag", "can", "bag"][i % 4], Inst::new(c + vec3(h01(i as i32) * 0.7 - 0.35, 0.55 + 0.06 * (i / 3) as f32, h01(i as i32 + 9) * 0.4 - 0.2), 0.9).turn(i as f32 * 2.));
        }
        if w.horn {
            // noise you can see
            let h = at(1, es::HORN, -48.) + vec3(0., 2.85, 0.);
            let (r, u) = self.s.right_up();
            let q = Quat::from_rotation_y(0.4);
            for s in [-1., 1.] {
                for j in 0..3 {
                    let f = (t * 0.9 + j as f32 / 3.).fract();
                    let v: Vec<Vec3> = (0..=18).map(|a| { let a = a as f32 / 18. * 2. * PI; h + q * vec3(s * (0.8 + f * 2.2), a.cos() * (0.4 + f * 0.9), a.sin() * (0.4 + f * 0.9)) }).collect();
                    let e = self.s.cam.eye;
                    self.s.glow.band(&v, 0.02, 0.02, e, [1., 0.45, 0.36, 0.5 * (1. - f)], false);
                }
            }
            let _ = (r, u);
        }
        // ---- dry earth, water, young trees
        for i in 0..5 {
            let p = at(1, es::CRACKS[i], 0.);
            if w.holes[i] {
                if i == es::WATER {
                    let f = w.spring;
                    self.s.put("disc", Inst::new(p + vec3(0., 0.05, 0.), 0.35 + 1.5 * f));
                    for j in 0..9 { let a = j as f32 * 0.7; self.s.put("rock", Inst::new(p + vec3(a.cos(), -0.02, a.sin()) * vec3(0.4 + 1.5 * f, 1., 0.4 + 1.5 * f), 0.22 + 0.08 * (a * 5.).sin()).turn(a)); }
                    let (r, u) = self.s.right_up();
                    for j in 0..26 {
                        let a = (t * 0.75 + j as f32 * 0.0385).fract();
                        let d = j as f32 * 2.399;
                        let q = p + vec3(d.cos() * a * 0.75, (a * PI).sin() * 1.35 * f + 0.08, d.sin() * a * 0.75);
                        self.s.glow.dot(q, 0.05, r, u, [0.75, 0.93, 1., 0.75]);
                    }
                } else {
                    self.s.put("mound", Inst::new(p, 0.8));
                    for j in 0..4 { let a = j as f32 * 1.6; self.s.put("rock", Inst::new(p + vec3(a.cos() * 0.6, 0.02, a.sin() * 0.6), 0.16).turn(a)); }
                }
            } else if w.spring == 0. {
                self.s.put("crack", Inst::new(p, 1.2).turn(i as f32 * 1.3));
            }
            let p = at(1, es::SOIL[i], 0.) + vec3(0., 0., if i % 2 == 0 { 0.55 } else { -0.55 });
            let down = vec3(0., self.s.hill[3] * -0.6, 0.);
            if w.soil[i] < 2 {
                self.s.put("mound", Inst::new(p, 0.72).col(0xffffff));
                if w.soil[i] == 1 { self.s.put("ball", Inst::new(p + vec3(0., 0.10, 0.), 0.06).col(0xe0b264)); }
            } else {
                let g = 0.08 + 0.5 * ease_back(w.grow[i]);
                self.s.put("tree", Inst::new(p + down, g).turn(i as f32 * 2.));
            }
        }
        // ---- the four stones and the drum
        for i in 0..4 {
            let p = at(1, es::STONES[i], -52.);
            let false_ = if w.muddled() && matches!(w.song, Song::Show(_)) { ((t * 5. + i as f32 * 1.7).sin() - 0.55).max(0.) } else { 0. };
            let l = w.lit[i].max(g[3] * 0.3 * (0.6 + 0.4 * (t * 1.4 + i as f32).sin())).max(false_ * 0.6);
            self.s.put(["stone0", "stone1", "stone2", "stone3"][i], Inst::new(p, 1.).turn(-0.12 + 0.08 * i as f32).tall(1.0).edge());
            if l > 0.01 {
                let (r, u) = self.s.right_up();
                let c = hex([0xff9a6a, 0xffd86a, 0x8fe0a0, 0x8fc8ff][i]);
                self.s.glow.dot(p + vec3(0., 0.95, 0.15), 1.35, r, u, [c[0], c[1], c[2], 0.6 * l]);
            }
        }
        self.s.put("drum", Inst::new(at(1, es::DRUM, -44.), 1.0).edge());
        // ---- the red flower
        let n = w.petals.iter().filter(|p| **p).count() as f32;
        let op = if end > 0. { sm(0., 2.4, end) } else { 0. };
        self.flower(at(1, es::FLOWER, 0.), 1.75, 0.66 + 0.25 * op, 0, n / 4., 0.16 + 0.84 * op);
        // ---- what a quiet eye sees under the ground
        if see > 0.01 {
            let v: Vec<Vec3> = (0..=40).map(|j| { let f = j as f32 / 40.; let x = es::CRACKS[es::WATER] - 560. + f * 820.; at(1, x, 60. * (f * 7. + 0.4).sin() * (1. - f) * 2.) + vec3(0., -0.6 + 0.05 * (f * 26. + t * 2.).sin(), 0.) }).collect();
            if (self.kid.x - v[20].x).abs() < 14. {
                self.wide(&v, 0.16, 0x6fd0ff, 0.75 * see);
                let p = at(1, es::CRACKS[es::WATER], 0.);
                let (r, u) = self.s.right_up();
                self.s.over.dot(p, 1.3 + 0.1 * (t * 2.).sin(), r, u, [0.55, 0.88, 1., 0.55 * see]);
            }
            let hill = es::SOIL[2];
            if (w.p.x - hill).abs() < 900. {
                // something very big sleeps in the hill
                let f = (self.s.cam.at - self.s.cam.eye) * vec3(1., 0., 1.);
                let f = f.normalize_or_zero();
                let p = self.kid + f * 3.4;
                self.s.ghosts.push(("elephant", Inst::new(p - vec3(0., 1.9 - 0.05 * (t * 1.85).sin(), 0.), 3.7).turn(f.x.atan2(f.z) + 1.75).col(0xffd890).show(0.62 * see)));
            }
            // roots of light
            let grow = w.sit.map(|q| ((q - es::SEE) / 6.).clamp(0., 1.)).unwrap_or(see);
            self.roots(see, grow);
        }
        let l: Vec<_> = w.tangles.iter().enumerate().map(|(i, g)| (g.p, g.z, g.st, i)).collect();
        self.worries(&l);
        let kid = self.kid;
        self.child(&m, girl, kid, if w.carried() + w.bucket as usize > 0 { 0.8 } else { 0. });
        let f = vec3(self.face.sin(), 0., self.face.cos());
        if w.carried() > 0 && w.sit.is_none() {
            let q = kid + f * 0.42 + vec3(0., 0.56, 0.);
            self.s.put("basket", Inst::new(q, 0.95).turn(self.face).edge());
            for i in 0..w.carried() { self.s.put(["bottle", "can", "bag"][i % 3], Inst::new(q + vec3(h01(i as i32) * 0.2 - 0.1, 0.14 + 0.05 * i as f32, 0.), 0.62).turn(i as f32 * 2.)); }
        } else if w.bucket > 0 && w.sit.is_none() {
            self.s.put("bucket", Inst::new(kid + f * 0.42 + vec3(0., 0.52, 0.), 0.95).turn(self.face).edge());
        }
    }
    fn roots(&mut self, see: f32, grow: f32) {
        let k = self.kid;
        for i in 0..9 {
            let a = i as f32 * 0.698 + 0.3;
            let l = (1.7 + h01(i + 3) * 1.6) * grow;
            let v: Vec<Vec3> = (0..=14).map(|j| { let f = j as f32 / 14.; let b = a + (f * 5. + i as f32).sin() * 0.25; let q = k + vec3(b.cos(), 0., b.sin()) * (0.35 + l * f); vec3(q.x, high(self.n, q.x, q.z).min(k.y + 0.4) - 0.02 - f * 0.12, q.z) }).collect();
            self.wide(&v, 0.022, 0xffe6a0, 0.7 * see);
        }
    }
    pub fn land(&mut self, k: &K, w: &Land, g: f32, see: f32, sat: f32, aura: f32, girl: bool, talk: bool, end: f32, gather: f32, dt: f32) {
        let n = w.n;
        let m = Me { p: w.p, z: w.z, v: vec2(w.v.x, w.vz), walk: w.walk, sit: w.sit, sat, aura, air: w.air, swim: w.swim, nap: w.nap, work: w.doing.map(|d| d.0.time > 0.).unwrap_or(false), over: w.over, mind: w.mind, floor: w.under(w.p.x), last: w.at_flower() };
        let g = if n == 7 { 0.62 + 0.38 * g } else { g };
        self.begin(k, &m, g, dt);
        let t = self.s.t;
        let (r, u) = self.s.right_up();
        let _ = (r, u);
        // the guide
        let p = at(n, GUIDE[n] + 6., -58.);
        let yaw = self.to_me(p, 0.9);
        let who = ["", "", "elder", "woman", "farmer", "post", "man", "granny"][n];
        self.s.fig(who, Inst::new(p, 0.98).turn(yaw).edge(), &Pose { t, nod: if talk { 0.08 * (t * 5.).sin() } else { 0. }, touch: if talk { 0.5 } else { 0.15 }, ..Default::default() });
        for (i, x) in FRUIT[n].iter().enumerate() {
            if w.fruit[i] <= 0. && n != 3 || n == 3 && w.fruit[i] <= 0. && !self.wooden(*x) {
                let (c, s) = if n == 6 { (0xe8e4ff, 0.62) } else { (0xf6a030, [0.86, 0.62, 0.62, 0.8, 0.7, 0.8, 0.5, 1.][n]) };
                let p = at(n, x + if n == 6 { 0. } else { 20. }, if n == 6 { 78. } else { 92. });
                for j in 0..6 { let a = j as f32 * 2.4; self.s.put("ball", Inst::new(p + vec3(a.cos() * 1.35, 2.65 + 0.3 * (a * 3.).sin(), a.sin() * 1.35) * s, 0.10).col(c).tall(1.2)); }
            } else if n == 3 && w.fruit[i] <= 0. {
                let b = ((x - 700.) / 300.).round().clamp(0., 11.) as usize;
                self.s.put("good0", Inst::new(vec3(x * U, (556. - w.deck(b)) * U + 0.02, 0.3), 1.));
            }
        }
        match n {
            2 => self.town(k, w, see),
            3 => self.river(k, w, see),
            4 => self.bridge(k, w, see),
            5 => self.sky(k, w, see),
            6 => self.clouds(k, w, see),
            _ => self.garden(k, w, gather),
        }
        let op = if end > 0. { sm(0., 2.4, end) } else { 0. };
        let done = w.petals.iter().filter(|p| **p).count() as f32 / w.petals.len() as f32;
        if n == 7 {
            let open = 0.25 + 0.5 * done + 0.25 * op;
            self.flower(at(7, FLOWER[7], 0.), 2.5, 1.35 + 0.3 * op, 6, 1., open);
        } else {
            self.flower(at(n, FLOWER[n], 0.), 1.75, 0.66 + 0.25 * op, n - 1, done, 0.16 + 0.84 * op);
        }
        if see > 0.01 && n != 4 && n != 3 {
            let grow = w.sit.map(|q| ((q - es::SEE) / 6.).clamp(0., 1.)).unwrap_or(see);
            self.roots(see, grow);
        }
        let l: Vec<_> = w.tangles.iter().enumerate().map(|(i, g)| (g.p, g.z, g.st, i)).collect();
        self.worries(&l);
        let kid = self.kid;
        let hands = if w.sit.is_some() { 0. } else if w.carry.is_empty() && w.flame <= 0. && w.fold.is_none() { 0. } else { 0.8 };
        self.child(&m, girl, kid, hands);
        // what the child carries
        let f = vec3(self.face.sin(), 0., self.face.cos());
        let hold = kid + if w.sit.is_some() { f * 0.62 + vec3(0.45, 0.02, 0.) } else { f * 0.44 + vec3(0., 0.62, 0.) };
        for (i, c) in w.carry.iter().enumerate() {
            let q = hold + vec3(0., 0.17 * i as f32, 0.);
            match (n, c) {
                (2, c) => { let made = *c >= 10; let sh = (*c % 10) as usize; self.s.put(["lant0", "lant1", "lant2"][sh], Inst::new(q + vec3(0., 0.16, 0.), if made { 0.62 } else { 0.5 }).turn(self.face).col([0xf0875a, 0xf6c445, 0xf4ecd0][sh]).edge()); }
                (3, c) => self.s.put(["good0", "good1", "good2", "good3", "good4", "good5", "good6", "good7"][*c as usize % 8], Inst::new(q, 0.95).turn(self.face + 0.4).edge()),
                (4, 1) => self.s.put("board", Inst::new(q, 0.8).turn(self.face + 1.57).col(0xc99a62).edge()),
                (4, _) => self.s.put("chime", Inst::new(q + vec3(0., 0.35, 0.), 0.9).edge()),
                _ => {}
            }
        }
        if w.flame > 0. {
            let q = hold + vec3(0., 0.02, 0.);
            let s = 0.25 + 0.75 * w.flame;
            self.s.put("flame", Inst::new(q, 0.62 * s));
            self.lamp(q + vec3(0., 0.2, 0.), 1.4 + 2.4 * s, 0.6 + 0.4 * s);
        }
        if n == 6 && w.stones() > 0 {
            let s = 0.6 + 0.16 * w.stones() as f32;
            let q = if w.sit.is_some() { kid + vec3(0.62, 0.22 * s, -0.1) } else { kid - f * (0.20 + 0.12 * s) + vec3(0., 0.80, 0.) };
            self.s.put("bagp", Inst::new(q, s).turn(self.face).edge());
        }
        if n == 5 && w.msg > 0 {
            let q = kid + vec3(0., 1.95 + 0.05 * (t * 2.).sin() - if w.sit.is_some() { 0.2 } else { 0. }, 0.);
            if w.msg == 1 {
                self.s.put("tangle", Inst::new(q, 1.0 + 0.08 * (t * 9.).sin()).turn(t).col(0xff7a5a).lit(0.4).edge());
            } else {
                self.s.put("ball", Inst::new(q, 0.17).col(0x8fd0ff).lit(0.5).edge());
                self.s.glow.dot(q, 0.8, r, u, [0.7, 0.9, 1., 0.55]);
            }
        }
    }
    fn town(&mut self, _k: &K, w: &Land, see: f32) {
        let t = self.s.t;
        let (r, u) = self.s.right_up();
        let cols = [0xf0875a, 0xf6c445, 0xf4ecd0];
        for i in 0..6 {
            let x = HOUSES[i];
            let base = at(2, x, 0.);
            let hook = vec3(base.x + 0.62, high(2, base.x + 0.62, base.z - 1.15), base.z - 1.15);
            self.s.put("hook", Inst::new(hook, 0.92).turn(0.3));
            let l = hook + Quat::from_rotation_y(0.3) * vec3(0.55, 2.02, 0.) + vec3(0.03 * (t * 1.1 + i as f32).sin(), 0., 0.);
            let sh = w.want[i] as usize;
            if w.hung[i] {
                let on = w.lit[i];
                self.s.put(["lant0", "lant1", "lant2"][sh], Inst::new(l, 0.95).turn(0.15 * (t * 0.8 + i as f32).sin() + 0.2).col(cols[sh]).lit(if on { 0.85 } else { 0.05 }).edge());
                if on {
                    self.lamp(l, 5.4, 0.9);
                    let p = base + vec3(-0.4, 0., -3.35);
                    let p = vec3(p.x, high(2, p.x, p.z + 1.) - 0.02, p.z);
                    self.s.put("panes", Inst::new(p, 1.003).col(0xffd884).lit(0.9));
                }
            } else if see > 0.01 {
                self.s.ghosts.push((["lant0", "lant1", "lant2"][sh], Inst::new(base + vec3(-0.4, 3.9 + 0.08 * (t + i as f32).sin(), -2.6), 1.7).col(cols[sh]).show(see)));
                self.s.over.dot(base + vec3(-0.4, 3.9, -2.6), 1.3, r, u, [1., 0.85, 0.5, 0.35 * see]);
            }
            let p = vec3(base.x - 0.95, high(2, base.x - 0.95, base.z - 1.2), base.z - 1.2);
            let yaw = self.to_me(p, 0.2 * i as f32 - 0.4);
            self.person(i, p, yaw, 0.95, Pose { t: t + i as f32 * 3., cheer: if w.lit[i] { 0.75 + 0.25 * (t * 1.3 + i as f32).sin() } else { 0. }, touch: if w.lit[i] { 0. } else { 0.4 }, nod: if w.lit[i] { -0.1 } else { 0.22 }, ..Default::default() });
        }
        // strings of small lanterns over the street wake up with the town
        for i in 0..7 {
            let x = 860. + i as f32 * 420.;
            let a = at(2, x, 0.);
            let (p, q) = (a + vec3(0., 3.75, -2.6), a + vec3(0.3, 3.85, 3.));
            let mut last = p;
            for j in 1..=8 {
                let f = j as f32 / 8.;
                let c = p.lerp(q, f) - vec3(0., (f * PI).sin() * 0.55, 0.);
                self.s.rod(last, c, 0.010, 0x5a5068);
                last = c;
                if j < 8 {
                    let on = sm(0.55 + 0.05 * i as f32, 0.7 + 0.05 * i as f32, self.g);
                    let co = [0xe2574c, 0xf6c445, 0x7cc877, 0x6fb4e8, 0xf6a6c8][(i + j) % 5];
                    self.s.put("lantern", Inst::new(c - vec3(0., 0.16, 0.), 0.42).turn(j as f32).col(co).lit(0.08 + 0.72 * on));
                    if on > 0.1 { let h = hex(co); self.s.glow.dot(c - vec3(0., 0.16, 0.), 0.42, r, u, [h[0], h[1], h[2], 0.35 * on]); }
                }
            }
        }
        for i in 0..3 {
            let p = at(2, PAPER[i], -46.) + vec3(0., 0.50, 0.);
            for j in 0..3 { self.s.put(["lant0", "lant1", "lant2"][i], Inst::new(p + vec3(0.12 * j as f32 - 0.12, 0.05 * j as f32, 0.), 0.42).rot(Quat::from_rotation_y(0.4 * j as f32) * Quat::from_rotation_x(1.45)).col([0xf0a080, 0xf6d878, 0xf6f0dc][i])); }
            self.text_later(p);
        }
        let b = at(2, BENCH, -56.) + vec3(0., 0.80, 0.);
        self.lamp(b + vec3(0.55, 0.22, 0.), 2.6, 0.45);
        self.s.put("good2", Inst::new(b + vec3(0.55, 0., 0.), 0.8));
        if let Some(f) = w.fold {
            let s = f.shape as usize;
            let q = Quat::from_rotation_y(0.3 * f.ph.sin()) * Quat::from_rotation_x(1.4 - 0.45 * f.hits as f32);
            self.s.put(["lant0", "lant1", "lant2"][s], Inst::new(b + vec3(0., 0.12 + 0.08 * f.hits as f32, 0.12), 0.62 + 0.1 * f.flash).rot(q).col(cols[s]).lit(0.15 + 0.5 * f.heat).edge());
        }
        let o = at(2, OVEN, -90.);
        self.s.put("flame", Inst::new(o + vec3(0.09, 0.22, 0.62), 1.0));
        self.lamp(o + vec3(0.1, 0.6, 0.95), 4.6, 0.8);
        if see > 0.01 {
            let c = self.kid;
            let (tt, y) = (t, c.y - 1.1);
            self.dragon(move |f| vec3(c.x + 5. - f * 11., y + 0.35 * (f * 9. - tt * 0.8).sin(), 0.4 + 1.5 * (f * 6.).sin()), 1.3, 1., true);
        }
    }
    fn text_later(&self, _p: Vec3) {}
    fn river(&mut self, _k: &K, w: &Land, see: f32) {
        let t = self.s.t;
        self.s.put("disc", Inst::new(vec3(self.kid.x, (556. - RIVER) * U, 0.), 60.));
        let hull = [0x5f7fae, 0x9c5a3c, 0x7f9a6a, 0xb0703f, 0x4f7f8c, 0xc08a50];
        for i in 0..BOATS {
            let y = (556. - w.deck(i)) * U;
            let x = boat(i) * U;
            let q = Quat::from_rotation_z(0.022 * (t * 0.9 + i as f32).sin()) * Quat::from_rotation_x(0.03 * (t * 1.1 + i as f32 * 2.).sin());
            self.s.put("boat", Inst::new(vec3(x, y - 0.155, 0.), 1.0).extra(0.24).rot(q).col(hull[i % 6]).edge());
            // a roof of woven bamboo, or a pole with a small flag
            if i % 3 == 1 {
                for a in [0.98, -0.98] { self.s.rod(vec3(x + a, y, 0.62), vec3(x + a, y + 0.55, 0.62), 0.02, 0x8c6038); self.s.rod(vec3(x + a, y, -0.62), vec3(x + a, y + 0.55, -0.62), 0.02, 0x8c6038); }
            }
            let _ = q;
        }
        for (j, h) in HEAVY.iter().enumerate() {
            let y = (556. - w.deck(*h)) * U;
            let p = vec3(boat(*h) * U - 0.80, y, -0.40);
            let light = w.stock[j].is_empty();
            let yaw = self.to_me(p, 0.4);
            self.person(j + 1, p, yaw, 0.92, Pose { t: t + j as f32, cheer: if light { 0.8 } else { 0.35 + 0.35 * (t * 2.2 + j as f32).sin().max(0.) }, ..Default::default() });
            for (a, g) in w.stock[j].iter().enumerate() {
                self.s.put(GOODS[*g as usize], Inst::new(vec3(boat(*h) * U + 0.25 + 0.42 * a as f32, y + 0.32, -0.36), 1.15).turn(a as f32).edge());
            }
            let full = w.stock[j].len();
            for a in 0..full * 4 {
                self.s.put(if a % 3 == 0 { "basket" } else { "jar" }, Inst::new(vec3(boat(*h) * U + 0.05 + 0.24 * (a % 4) as f32, y + 0.02 + 0.28 * (a / 4) as f32, -0.46 + 0.12 * (a % 2) as f32), 0.42).turn(a as f32).col([0xd8a878, 0xb98f6a, 0xc8b090][a % 3]));
            }
        }
        for (j, h) in NEEDY.iter().enumerate() {
            let y = (556. - w.deck(*h)) * U;
            let p = vec3(boat(*h) * U - 0.55, y, -0.40);
            let yaw = self.to_me(p, -0.4);
            let ok = w.given[j];
            self.person(j + 2, p, yaw, 0.92, Pose { t: t + j as f32 * 2., cheer: if ok { 0.7 } else { 0. }, bow: if ok { 0. } else { 0.25 }, ..Default::default() });
            let g = GOODS[w.need[j] as usize];
            if ok {
                self.s.put(g, Inst::new(p + vec3(0.62, 0.02, 0.), 1.1));
            } else if see > 0.01 {
                let q = p + vec3(0., 2.15 + 0.06 * (t * 1.2 + j as f32).sin(), 0.);
                let (r, u) = self.s.right_up();
                self.s.over.dot(q, 0.75, r, u, [1., 0.95, 0.8, 0.6 * see]);
                self.s.put(g, Inst::new(q - vec3(0., 0.15, 0.), 1.25 * see).turn(t * 0.4).lit(0.35).edge());
            }
        }
        let y = (556. - w.deck(POT)) * U;
        let p = vec3(boat(POT) * U, y + 0.0, -0.28);
        self.s.put("pot", Inst::new(p + vec3(0.25, 0., -0.05), 0.72).edge());
        self.person(1, p + vec3(-0.72, -0.04, -0.12), self.to_me(p, 0.6), 0.92, Pose { t, carry: 0.6, ..Default::default() });
        for i in 0..w.pot { self.s.put(["good5", "good6", "good7"][i], Inst::new(p + vec3(0.12 + 0.13 * i as f32, 0.36, -0.05), 0.5)); }
        let (r, u) = self.s.right_up();
        for i in 0..7 { let f = (t * 0.22 + i as f32 / 7.).fract(); self.s.glow.dot(p + vec3(0.25 + 0.15 * (f * 5. + i as f32).sin(), 0.7 + f * 1.4, -0.05), 0.16 + 0.35 * f, r, u, [1., 1., 1., 0.22 * (1. - f) * (f * 5.).min(1.)]); }
        if see > 0.01 {
            let f = (self.s.cam.at - self.s.cam.eye) * vec3(1., 0., 1.);
            let f = f.normalize_or_zero();
            let p = self.kid + f * 4.2;
            self.s.ghosts.push(("turtle", Inst::new(vec3(p.x, -3.4 + 0.08 * (t * 0.8).sin(), p.z), 3.1).turn(f.x.atan2(f.z) + 1.9).col(0x8fe8b8).show(0.7 * see)));
        }
    }
    fn bridge(&mut self, _k: &K, w: &Land, see: f32) {
        let t = self.s.t;
        let blow = w.blowing();
        self.s.wind = self.s.wind * (1. + 0.6 * w.warning() as i32 as f32) + vec3(-1.7, 0., 0.3) * blow;
        let y = |x: f32| (556. - w.bridge(x)) * U;
        let (a, b) = (CLIFF.0 + 6., CLIFF.1 - 6.);
        let n = ((b - a) / 25.) as i32;
        for i in 0..=n {
            let x = a + (b - a) * i as f32 / n as f32;
            if (0..4).any(|g| !w.mended[g] && (x - GAPS[g]).abs() < GAPW) { continue; }
            let new = (0..4).any(|g| w.mended[g] && (x - GAPS[g]).abs() < GAPW);
            let sl = (y(x + 5.) - y(x - 5.)) / (10. * U);
            self.s.put("board", Inst::new(vec3(x * U, y(x), 0.), 0.98).rot(Quat::from_rotation_z(sl.atan() + 0.02 * (t * 1.6 + x).sin())).col(if new { 0xe6bd80 } else { [0xb08a66, 0xa07a58, 0xba9670][i as usize % 3] }));
        }
        for z in [-0.66f32, 0.66] {
            let seg = 22;
            for i in 0..seg {
                let (x0, x1) = (a - 12. + (b - a + 24.) * i as f32 / seg as f32, a - 12. + (b - a + 24.) * (i + 1) as f32 / seg as f32);
                let (p, q) = (vec3(x0 * U, y(x0), z), vec3(x1 * U, y(x1), z));
                self.s.rod(p, q, 0.022, 0x9c7a50);
                self.s.rod(p + vec3(0., 0.82, 0.), q + vec3(0., 0.82, 0.), 0.026, 0xb89464);
                self.s.rod(p + vec3(0., 0.42, 0.), q + vec3(0., 0.42, 0.), 0.014, 0xb89464);
                self.s.rod(p, p + vec3(0., 0.82, 0.), 0.014, 0xb89464);
            }
            for x in [CLIFF.0 - 8., CLIFF.1 + 8.] {
                let p = vec3(x * U, high(4, x * U, z) - 0.2, z * 1.1);
                self.s.rod(p, p + vec3(0., 1.65, 0.), 0.075, 0x8c6844);
            }
        }
        for i in 0..3 {
            let x = POSTS[i];
            let p = vec3(x * U, y(x), -0.68);
            self.s.rod(p, p + vec3(0., 1.95, 0.), 0.035, 0x8c6844);
            self.s.rod(p + vec3(0., 1.9, 0.), p + vec3(0., 1.9, 0.42), 0.028, 0x8c6844);
            if w.chime[i] {
                let q = Quat::from_rotation_z((t * (1.4 + 5. * blow) + i as f32).sin() * (0.05 + 0.3 * blow + 0.12 * w.warning() as i32 as f32));
                self.s.put("chime", Inst::new(p + vec3(0., 1.86, 0.38), 0.85).rot(q).edge());
            }
        }
        // friends on the way
        for i in 0..3 {
            let q = w.pals[i];
            let on = self.wooden(q.x);
            let z = if on { [-0.22, 0.2, -0.2][i] } else { (side(4, q.x) + [-34., 30., -30.][i]) * U };
            let p = vec3(q.x * U, if on { y(q.x) } else { high(4, q.x * U, z) }, z);
            let p = if on { p } else { let a = self.aside(i, p, if w.sit.is_some() { 1.15 } else { 0.85 }); vec3(a.x, high(4, a.x, a.z), a.z) };
            let mv = (q.v.abs() / 60.).min(1.);
            let yaw = if q.v.abs() > 8. { if q.v > 0. { PI / 2. } else { -PI / 2. } } else { self.to_me(p, 0.6) };
            if i == 1 {
                self.goat(p, yaw, 1.0, q.x * 0.11, q.scared as i32 as f32);
            } else {
                let name = ["girl", "goat", "elder"][i];
                if q.scared {
                    self.s.fig_raw(["girl_sit", "", "elder_sit"][i], Inst::new(p, [0.78, 1., 0.96][i]).turn(yaw).edge(), rest(t));
                } else {
                    self.s.fig(name, Inst::new(p, [0.78, 1., 0.96][i]).turn(yaw).edge(), &Pose { t: t + i as f32, step: q.x * 0.07 * if i == 0 { 1.2 } else { 1. }, walk: mv * 0.8, bow: if i == 2 { 0.18 } else { 0. }, cheer: if q.over { 0.5 } else { 0. }, touch: 0.2, ..Default::default() });
                }
            }
            if w.follow == Some(i) || see > 0.3 {
                // the heart: a small light in the chest
                let (r, u) = self.s.right_up();
                let c = p + vec3(0., [0.62, 0.7, 0.78][i], 0.);
                let h = q.heart;
                self.s.over.dot(c, 0.16 + 0.34 * h, r, u, [1., 0.55, 0.66, 0.35 + 0.4 * h]);
                let me = self.kid + vec3(0., if w.sit.is_some() { 0.5 } else { 0.8 }, 0.);
                let k = if w.follow == Some(i) && w.sit.is_some() { 1. } else { see };
                if k > 0. && (me - c).length() < 7. {
                    let v: Vec<Vec3> = (0..=12).map(|j| { let f = j as f32 / 12.; me.lerp(c, f) + vec3(0., (f * PI).sin() * 0.25 + 0.03 * (f * 9. - t * 3.).sin(), 0.) }).collect();
                    self.wide(&v, 0.014, 0xffb8c8, 0.7 * k);
                }
            }
        }
        // the wind one can see
        let e = self.s.cam.eye;
        let a = blow.max(0.10);
        for i in 0..14 {
            let f = (t * (0.10 + 0.45 * blow) + i as f32 * 0.37).fract();
            let c = self.kid + vec3(7. - 14. * f, 0.2 + 3.2 * h01(i), h01(i + 40) * 8. - 4.);
            let v: Vec<Vec3> = (0..=14).map(|j| { let q = j as f32 / 14.; c + vec3(-q * 2.6, 0.16 * (q * 6. + i as f32).sin() + if i % 4 == 0 { 0.5 * (q * q) } else { 0. }, 0.1 * (q * 4.).cos()) }).collect();
            self.s.glow.band(&v, 0.004, 0.018, e, [0.94, 0.97, 1., 0.55 * a * (f * 4.).min(1.) * (1. - f)], true);
        }
        if see > 0.01 {
            let c = self.kid;
            self.crane_ghost(c + vec3(9., 3.2 + 0.3 * (t * 0.5).sin(), 2.5), 3.6, see);
        }
    }
    fn crane_ghost(&mut self, p: Vec3, s: f32, a: f32) {
        let q = Quat::from_rotation_y(-1.1);
        self.s.ghosts.push(("crane", Inst::new(p, s).rot(q).col(0xffffff).show(a)));
        for k in [1., -1.] {
            let w = q * if k > 0. { Quat::IDENTITY } else { Quat::from_rotation_z(PI) } * Quat::from_rotation_z(0.15 + 0.3 * (self.s.t * 1.4).sin());
            self.s.ghosts.push(("cwing", Inst::new(p + q * vec3(0.12 * k, 0.06, 0.1) * s, s).rot(w).col(0xe8f0ff).show(a)));
        }
    }
    fn sky(&mut self, _k: &K, w: &Land, see: f32) {
        let t = self.s.t;
        let (r, u) = self.s.right_up();
        let calm = w.round as f32 / 4.;
        for (j, e) in ELDER.iter().enumerate() {
            for (i, (dx, dz)) in [(0., -56.), (-70., -84.), (64., -90.), (-46., 74.), (80., 80.)].into_iter().enumerate() {
                let p = at(5, e + dx, dz);
                let away = if j == 0 { PI / 2. } else { -PI / 2. };
                let yaw = self.to_me(p, away + 0.2 * i as f32 - 0.3);
                let angry = 1. - calm;
                self.person(i + j * 2 + 1, p, yaw, if i == 4 { 0.72 } else { 0.95 }, Pose { t: t + i as f32 * 1.7, cheer: angry * (0.35 + 0.4 * (t * 3. + i as f32 * 2.).sin().max(0.)) + if w.petals[0] { 0.6 } else { 0. }, back: angry * 0.5 * (t * 3. + i as f32).sin().max(0.), ..Default::default() });
            }
            if w.round < 4 && w.round % 2 == j && w.msg == 0 || w.round < 4 && w.round % 2 != j && w.msg > 0 {
                let p = at(5, *e, -56.) + vec3(0., 2.35 + 0.12 * (t * 2.4).sin(), 0.);
                self.s.put("ball", Inst::new(p, 0.10).col(0x5fb4f0).lit(0.6).tall(1.7).edge());
                self.s.glow.dot(p, 0.6, r, u, [0.5, 0.8, 1., 0.5]);
            }
        }
        // angry words fly over the field
        if calm < 1. {
            for i in 0..5 {
                let f = (t * 0.055 + i as f32 * 0.2).fract();
                let d = i % 2 == 0;
                let (a, b) = if d { (ELDER[0], ELDER[1]) } else { (ELDER[1], ELDER[0]) };
                let x = a + (b - a) * f;
                let p = vec3(x * U, 2.4 + 3.6 * (f * PI).sin(), (i as f32 - 2.) * 1.6);
                self.s.put("tangle", Inst::new(p, (1.5 - calm) * (f * 8.).min(1.) * ((1. - f) * 8.).min(1.)).turn(t * 2. + i as f32).col(0xff6a50).lit(0.35).edge());
            }
        }
        let col = [0xe8705a, 0xf6c445, 0x6fb8f0, 0x8fd08a, 0xc79ae8];
        for i in 0..5 {
            let b = w.birds[i];
            let sit = b.st == 0 || b.st == 2 && w.sit.is_some();
            let x = b.p.x * U;
            let (z, yy) = match b.st {
                0 => { let q = at(5, PERCH[i], -34.); (q.z, q.y + 1.28) }
                1 => { let q = at(5, PERCH[i], -34.); (q.z + (b.t * 1.3).cos(), q.y + 1.28 + (w.perch(i).y - b.p.y).max(0.) * U) }
                _ => if w.sit.is_some() { let a = i as f32 * 1.05 - 0.6 + self.face; let q = self.kid + vec3(a.sin(), 0., a.cos()) * (0.95 + 0.12 * (i % 2) as f32); (q.z, high(5, q.x, q.z) + 0.14) } else { (self.kid.z + (b.t * 1.1 + i as f32 * 1.256).sin() * 0.9, self.kid.y + 2.0 + 0.3 * (b.t * 1.1 + i as f32).sin()) },
            };
            let x = if b.st == 2 && w.sit.is_some() { let a = i as f32 * 1.05 - 0.6 + self.face; self.kid.x + a.sin() * (0.95 + 0.12 * (i % 2) as f32) } else if b.st == 2 { self.kid.x + (b.t * 1.1 + i as f32 * 1.256).cos() * 0.9 } else { x };
            let p = vec3(x, yy, z);
            let yaw = if sit { self.to_me(p, i as f32) } else { b.t * -1.1 - i as f32 * 1.256 };
            self.bird(p, yaw, 1.15, col[i], !sit, i as f32 * 1.7);
        }
        for i in 0..3 {
            let p = at(5, POTS[i], -40.);
            self.s.put("jar", Inst::new(p, 0.85 + 0.12 * (2 - i) as f32).col([0xc07a5a, 0xd8a060, 0x7fa8b8][i]).edge());
            if w.ring[i] > 0. { self.s.glow.dot(p + vec3(0., 0.5, 0.), 1.2, r, u, [0.75, 0.9, 1., 0.7 * w.ring[i]]); }
            if see > 0.01 && w.eround < 3 && w.tune[w.hole] as usize == i {
                self.s.over.dot(p + vec3(0., 0.45, 0.), 1.0 + 0.1 * (t * 3.).sin(), r, u, [0.6, 0.85, 1., 0.8 * see]);
            }
        }
        // the song of the well: five lights, one is missing
        if w.eround < 3 && (w.play.is_some() || w.ask) {
            let p = at(5, WELL, -78.) + vec3(0., 2.4, 0.);
            for i in 0..5 {
                let q = p + r * (i as f32 * 0.42 - 0.84) + vec3(0., 0.26 * w.tune[i] as f32, 0.);
                let miss = i == w.hole;
                let now = w.play.map(|a| (a / 0.5).floor() as i32 == i as i32).unwrap_or(false);
                if miss {
                    let v: Vec<Vec3> = (0..=16).map(|j| { let a = j as f32 / 16. * 2. * PI; p + r * (i as f32 * 0.42 - 0.84 + a.cos() * 0.11) + vec3(0., 0.26 + a.sin() * 0.11, 0.) }).collect();
                    let e = self.s.cam.eye;
                    self.s.glow.band(&v, 0.012, 0.012, e, [1., 1., 1., 0.8], false);
                } else {
                    self.s.put("ball", Inst::new(q, if now { 0.14 } else { 0.10 }).col([0xc07a5a, 0xd8a060, 0x7fa8b8][w.tune[i] as usize]).lit(if now { 0.8 } else { 0.2 }).edge());
                }
            }
        }
        if see > 0.01 {
            let (a, b) = (at(5, ELDER[0], -56.) + vec3(0., 1., 0.), at(5, ELDER[1], -56.) + vec3(0., 1., 0.));
            for i in 0..5 {
                let v: Vec<Vec3> = (0..=40).map(|j| { let f = j as f32 / 40.; let p = a.lerp(b, f); vec3(p.x, p.y + 0.6 + 0.5 * i as f32 * (f * PI).sin() + 0.1 * (f * 30. - t * 2. + i as f32).sin(), p.z + (i as f32 - 2.) * 0.7 * (f * PI).sin()) }).collect();
                self.wide(&v, 0.02, 0xbfe6ff, 0.5 * see);
            }
        }
    }
    fn clouds(&mut self, _k: &K, w: &Land, see: f32) {
        let t = self.s.t;
        let (r, u) = self.s.right_up();
        for i in 0..5 {
            let soft = w.soft[i];
            let p = at(6, MEMO[i], -84.);
            if !w.gone[i] {
                let c = mix(rgb(0x8f94c8), rgb(0xffe6c0), soft);
                let tint = |k: Inst| { let mut k = k; k.tint = [c.r, c.g, c.b, 0.35 + 0.3 * soft]; k.edge() };
                let b = vec3(0., 0.05 * (t * 0.8 + i as f32).sin(), 0.);
                self.s.put("puff", tint(Inst::new(p + vec3(0., -0.1, 0.), 0.95)));
                match i {
                    0 => { self.s.put("kite", tint(Inst::new(p + b + vec3(0., 1.35, 0.), 1.3).rot(Quat::from_rotation_z(0.5 * (1. - soft)) * Quat::from_rotation_y(0.3)))); self.ghostly("bach", p + vec3(-0.55, 0.12, 0.), 0.7, 0.4, c, soft, Pose { t, bow: 0.4 * (1. - soft), ..Default::default() }) }
                    1 => for j in 0..3 { self.ghostly(["girl", "man", "woman"][j], p + vec3(j as f32 * 0.62 - 0.62, 0.12, -0.1 * (j % 2) as f32), 0.62, 0.2 * j as f32 - 0.2, c, soft, Pose { t: t + j as f32, cheer: 0.3 * (1. - soft), ..Default::default() }) },
                    2 => { self.s.put("table", tint(Inst::new(p + vec3(0.3, 0.14, 0.), 0.7))); self.s.put("good0", tint(Inst::new(p + vec3(0.3, 0.68, 0.), 0.8))); self.ghostly("an", p + vec3(-0.62, 0.12, 0.), 0.7, 0.8, c, soft, Pose { t, bow: 0.3 * (1. - soft), ..Default::default() }) }
                    3 => { self.ghostly("granny", p + vec3(0.35, 0.12, 0.), 0.85, -0.4, c, soft, Pose { t, touch: soft, ..Default::default() }); self.ghostly("an", p + vec3(-0.5, 0.12, 0.), 0.62, 0.9, c, soft, Pose { t, back: 0.5 * (1. - soft), ..Default::default() }) }
                    _ => { self.s.put("cup", tint(Inst::new(p + b + vec3(0., 0.42, 0.), 1.5))); self.s.put("step", tint(Inst::new(p + vec3(0., 0.28, 0.), 1.2))); }
                }
                self.s.glow.dot(p + vec3(0., 0.8, 0.), 1.7, r, u, [c.r, c.g, c.b, 0.12 + 0.3 * soft]);
            }
        }
        for (i, d) in DOORS.iter().enumerate() {
            let p = vec3(d * U, high(6, d * U, 0.), side(6, *d) * U);
            let s = 1.12 - 0.155 * i as f32;
            let ok = if i == 4 { w.bowed } else { w.stones() <= 4 - i };
            self.s.put("arch", Inst::new(p, s).col(if ok { 0xfff0d0 } else { 0xa8a4e0 }).lit(if ok { 0.35 } else { 0.12 }).edge());
            let a = if ok { 0.16 } else { 0.42 };
            self.s.glow.dot(p + vec3(0., 1.0 * s, 0.), 1.3 * s, r, u, if ok { [1., 0.92, 0.7, a] } else { [0.6, 0.6, 1., a * 0.6] });
            // clouds on both sides, nobody walks around a door
            for (k, z) in [(1., 1.75), (-1., 1.75), (1., 3.2), (-1., 3.2)] {
                self.s.put("puff", Inst::new(p + vec3(0.1 * k, 0.15 + 0.25 * s, k * (z + 0.1 * (t * 0.5 + d).sin())), 1.0).turn(1.57 + 0.2 * k));
            }
        }
        for i in 0..5 {
            if w.all() { break; }
            let x = w.roamer(i);
            let p = at(6, x, 0.) + vec3(0., 0.95 + 0.1 * (t * 1.3 + i as f32).sin(), 0.);
            let to = self.s.cam.eye - p;
            let q = Quat::from_rotation_y(to.x.atan2(to.z));
            self.s.put("puff", Inst::new(p, 0.62).rot(q).col(if i % 2 == 0 { 0x8f9ce0 } else { 0xf0b0b8 }).lit(0.25).edge());
            for k in [-0.13, 0.13] {
                self.s.put("ball", Inst::new(p + q * vec3(k, 0.06, 0.32), 0.062).col(0xffffff).lit(0.6));
                self.s.put("ball", Inst::new(p + q * vec3(k + if i % 2 == 0 { -0.015 } else { 0.015 }, 0.055, 0.365), 0.032).col(0x3c3a5c));
            }
            self.s.put("ball", Inst::new(p + q * vec3(0., -0.09, 0.33), 0.045).col(0x4a466c));
        }
        if let Some(q) = w.throw {
            let f = q / 1.5;
            let h = (f * PI).sin();
            self.s.put("rock", Inst::new(self.kid + vec3(5. * h, 1.2 + 2.2 * h, 0.8 * h), 0.42).turn(t * 5.).col(0xb8b8d8).edge());
        }
        // the shadow sits with you
        if see > 0.01 {
            let p = self.kid + r * 1.2;
            let p = vec3(p.x, high(6, p.x, p.z).max(self.kid.y - 0.3), p.z);
            let mut k = Inst::new(p, 1.).turn(self.face + 0.2).show(see).lit(0.75);
            k.tint = [0.55, 0.55, 0.86, 2.];
            self.s.fig_raw("an_sit", k, rest(t));
        }
    }
    fn ghostly(&mut self, m: &'static str, p: Vec3, s: f32, yaw: f32, c: Color, soft: f32, pose: Pose) {
        let mut i = Inst::new(p, s).turn(yaw).edge();
        i.tint = [c.r, c.g, c.b, 2.];
        self.s.fig(m, i, &pose);
    }
    pub fn shadow(&mut self, p: Vec3, yaw: f32, light: f32, a: f32) {
        let t = self.s.t;
        let (r, u) = self.s.right_up();
        let mut k = Inst::new(p, 1.).turn(yaw).show(a).edge();
        let c = mix(rgb(0x7f80b8), rgb(0xfff2c0), light);
        k.tint = [c.r, c.g, c.b, 2.];
        self.s.fig_raw("an_sit", k, rest(t));
        self.s.glow.dot(p + vec3(0., 0.6, 0.), 1.5, r, u, [1., 0.93, 0.7, 0.42 * light * a]);
    }
    fn garden(&mut self, _k: &K, w: &Land, gather: f32) {
        let t = self.s.t;
        for i in 0..6 {
            let p = at(7, bed(i), -64.);
            self.flower(p, 1.45, 0.52, i, 1., 0.96);
        }
        let f = at(7, FLOWER[7], 0.);
        let c = |i: usize| w.come[i];
        let come = |a: Vec3, b: Vec3, i: usize| a.lerp(b, sm(0., 1., gather)) + vec3(0., 0., -7. * (1. - sm(0., 1., c(i))));
        let put = |n: usize, x: f32, z: f32| { let p = vec3(x, 0., z); vec3(p.x, high(n, p.x, p.z), p.z) };
        if c(0) > 0. {
            let p = come(at(7, bed(0), -250.), put(7, f.x + 8.5, f.z - 3.6), 0);
            self.elephant(vec3(p.x, high(7, p.x, p.z) - 0.05, p.z), 0.3 - 1.5 * gather, 3.1, 0.3 + 0.3 * (t * 0.5).sin(), 1.);
        }
        if c(1) > 0. {
            let k = at(7, bed(1), 0.).lerp(f, gather);
            let show = c(1);
            self.dragon(move |q| { let a = t * 0.32 - q * 5.2; k + vec3(a.cos() * 6.5, 5.0 + 0.8 * (a * 2.3).sin() + 5. * (1. - show), a.sin() * 5.) }, 1.15, 1., false);
        }
        if c(2) > 0. {
            let p = come(at(7, bed(2), 170.), put(7, f.x + 5.2, f.z + 3.6), 2);
            self.s.put("turtle", Inst::new(vec3(p.x, high(7, p.x, p.z) + 0.22, p.z), 1.15).turn(PI + 0.6 - 1.2 * gather).edge());
        }
        if c(3) > 0. {
            let k = at(7, bed(3), 0.).lerp(f, gather);
            let a = -t * 0.28;
            self.crane(k + vec3(a.cos() * 8., 5.6 + 5. * (1. - c(3)), a.sin() * 6.5), PI - a, 1.7, 0.25);
        }
        if c(4) > 0. {
            let k = at(7, bed(4), 0.).lerp(f, gather);
            for i in 0..46 {
                let a = t * 0.25 + 1.8;
                let o = great_bird(i, 46, t) * 0.011;
                let q = Quat::from_rotation_y(-a) * vec3(o.x, -o.y * 0.35, o.y);
                self.bird(k + vec3(a.cos() * 9., 6.8 + 5. * (1. - c(4)), a.sin() * 7.) + q, -a + PI, 0.8, [0x5fa8e8, 0x7fc0f0, 0x4f8fd0][i % 3], true, i as f32);
            }
        }
        if c(5) > 0. {
            let p = at(7, bed(5), 86.).lerp(put(7, f.x - 1.3, f.z + 1.5), gather);
            self.shadow(vec3(p.x, high(7, p.x, p.z), p.z), -1.4 - 0.3 * gather, 0.9, sm(0., 1., c(5)));
        }
        if gather > 0.02 {
            // everybody sits down together, in a half circle around the last flower
            let l = ["granny_sit", "elder_sit", "woman_sit", "man_sit", "farmer_sit", "girl_sit", "post_sit"];
            for (i, m) in l.iter().enumerate() {
                let a = -1.55 + i as f32 * 0.5167;
                let p = put(7, f.x + 0.4 + 1.9 * a.cos(), f.z + 3.3 * a.sin());
                let d = self.s.cam.eye - p;
                self.s.fig_raw(m, Inst::new(p, if i == 5 { 0.78 } else { 0.95 }).turn(d.x.atan2(d.z)).show(sm(0.02 + 0.08 * i as f32, 0.4 + 0.08 * i as f32, gather)).edge(), rest(t));
            }
            self.goat(put(7, f.x + 3.4, f.z + 1.6), 4.4, 1., 0., 1.);
        }
    }
    /// The last pictures of a place: the friend comes. True when the page may be turned.
    pub fn finale(&mut self, girl: bool, t: f32, dt: f32) {
        let n = self.n;
        let e = |k: f32| 1. - (-dt * k).exp();
        self.s.start();
        self.s.t += dt;
        let st = self.s.t;
        self.s.mood = mood(n, 1.);
        self.s.green = [1.; 4];
        self.s.grey *= 1. - e(3.);
        self.s.still *= 1. - e(1.);
        self.s.wind = vec3(0.12, 0., 0.05);
        let kid = if girl { "an_sit" } else { "bach_sit" };
        let base = at(n, FLOWER[n], 0.);
        let (r, u) = self.s.right_up();
        let mut ride: Option<(Vec3, f32)> = None;
        let mut light = (t - 4.).max(0.);
        let (eye, look);
        let ease = |a: f32, b: f32| sm(a, b, t);
        match n {
            1 => {
                // the hill breathes, looks, and gets up
                let c = at(1, es::SOIL[2], 0.);
                let rise = ease(5., 9.5);
                self.s.hill = [c.x, c.z, 13., 1.5 * rise + 0.02];
                let foot = high(1, c.x, c.z) - 1.5;
                let shake = 0.02 * (t * 31.).sin() * ease(4.6, 5.2) * (1. - ease(8., 9.));
                let p = vec3(c.x + shake, foot - 4.4 * (1. - rise), c.z);
                let yaw = 1.15;
                self.elephant(p, yaw, 4.9, ease(9.6, 12.), ease(8.5, 10.));
                let q = Quat::from_rotation_y(yaw);
                let up = ease(11.4, 13.6);
                let head = p + q * vec3(0., 1.02, 0.56) * 4.9;
                let from = vec3(c.x - 5.5, high(1, c.x - 5.5, c.z + 3.) - 0.1, c.z + 3.);
                ride = Some((from.lerp(head, up) + vec3(0., (up * PI).sin() * 1.4, 0.), 0.7));
                light = if t < 6. { 9. } else { (t - 13.).max(0.) };
                if ease(11., 12.5) > 0. {
                    let tip = p + q * vec3(0., 1.18, 1.35) * 4.9;
                    for i in 0..60 {
                        let f = (st * 0.42 + h01(i)).fract();
                        let a = h01(i + 40) * 6.28;
                        let w = tip + vec3(a.cos() * f * 3.6, 1.6 * f - 6. * f * f, a.sin() * f * 3.6);
                        self.s.glow.dot(w, 0.06, r, u, [0.75, 0.93, 1., 0.8 * ease(11., 12.5) * (1. - f)]);
                    }
                }
                if (4.8..9.).contains(&t) {
                    for i in 0..40 { let a = i as f32 * 2.4; let f = (t * 0.5 + h01(i)).fract(); self.s.glow.dot(c + vec3(a.cos() * (3. + 3. * h01(i + 9)), -2.2 + 2.2 * f, a.sin() * (3. + 2. * h01(i + 9))), 0.5 + f, r, u, [0.85, 0.72, 0.52, 0.18 * (1. - f)]); }
                }
                eye = vec3(c.x + 7.5 - 2. * ease(6., 16.), foot + 2.6 + 1.0 * ease(5., 10.), c.z + 12.5 - 1.5 * ease(8., 16.));
                look = vec3(c.x + 1.4, foot + 2.4 + 0.9 * rise, c.z);
            }
            2 => {
                let c = at(2, 3300., 0.);
                let f = ease(2., 7.);
                let tt = st;
                let (p, yaw) = self.dragon(move |q| { let a = tt * 0.22 - q * 3.6; c + vec3(a.cos() * 7.0, 5.6 + 0.9 * (a * 2.6).sin() - 5.5 * (1. - f), a.sin() * 3.6) }, 1.5, 1., false);
                for i in 0..6 {
                    let b = at(2, HOUSES[i], 0.);
                    let sh = i % 3;
                    let l = vec3(b.x + 1.1, high(2, b.x, b.z) + 2.0, b.z - 1.15);
                    self.s.put("hook", Inst::new(l - vec3(0.5, 2.0, 0.), 0.92));
                    self.s.put(["lant0", "lant1", "lant2"][sh], Inst::new(l, 0.95).col([0xf0875a, 0xf6c445, 0xf4ecd0][sh]).lit(0.85).edge());
                    self.lamp(l, 5.4, 0.9);
                    let q = vec3(b.x - 0.4, high(2, b.x - 0.4, b.z - 2.35) - 0.02, b.z - 3.35);
                    self.s.put("panes", Inst::new(q, 1.003).col(0xffd884).lit(0.9));
                    self.person(i, vec3(b.x - 0.9, high(2, b.x - 0.9, b.z - 1.1), b.z - 1.1), 0.3, 0.95, Pose { t: st + i as f32, cheer: 0.9, back: 0.6, ..Default::default() });
                }
                self.s.lamps.push([p.x, p.y, p.z, 7.]);
                ride = Some((p - vec3(yaw.sin(), 0., yaw.cos()) * 0.62 + vec3(0., 0.36, 0.), yaw));
                eye = c + vec3(-11.0 + 1.6 * ease(0., 16.), 3.3, 1.5);
                look = c + vec3(2.0, 4.3, 0.);
            }
            3 => {
                let c = vec3(34., -0.67, 0.);
                self.s.put("disc", Inst::new(vec3(c.x, -0.67, 0.), 60.));
                let up = ease(2., 8.);
                let y = -3.6 + 3.45 * up + 0.10 * (st * 0.7).sin();
                let yaw = PI / 2. + 0.5;
                let p = vec3(c.x + (t - 8.).max(0.) * 0.16, y, 0.);
                self.s.put("turtle", Inst::new(p, 4.4).turn(yaw).edge());
                let q = Quat::from_rotation_y(yaw);
                for (i, (x, z)) in [(0., -0.42), (0.38, 0.02), (-0.38, 0.05), (0.05, 0.42)].into_iter().enumerate() {
                    let h = 0.60 * (1. - (x * x * 0.9f32 + z * z * 0.7)).max(0.).sqrt();
                    let w = p + q * vec3(x, h, z) * 4.4;
                    self.s.put("boat", Inst::new(w + vec3(0., 0.05, 0.), 0.62).turn(yaw + PI / 2. + i as f32 * 0.3).col([0x5f7fae, 0x9c5a3c, 0x7f9a6a, 0xb0703f][i]).edge());
                    self.person(i + 1, w + vec3(0., 0.18, 0.), 0.7, 0.85, Pose { t: st + i as f32, cheer: 0.85 * up, ..Default::default() });
                }
                ride = Some((p + q * vec3(0., 0.655, 1.72) * 4.4, 1.0));
                for i in 0..40 { let a = i as f32 * 0.157; self.s.glow.dot(vec3(p.x, -0.62, 0.) + q * vec3(a.cos() * 4.6, 0., a.sin() * 5.6), 0.5, r, u, [1., 1., 1., 0.20 * up]); }
                eye = c + vec3(9.6 - 1.4 * ease(6., 18.), 2.4, 9.6);
                look = c + vec3(1.6, 0.9, 0.);
            }
            4 => {
                let c = vec3(30., 4.5, 0.);
                for i in 0..46 { let s = 2. + 2.4 * h01(i); self.s.put("puff", Inst::new(c + vec3(h01(i + 7) * 44. - 22. - (st * 0.35) % 6., -4.6 - 2. * h01(i + 3), h01(i + 90) * 34. - 24.), s).turn(i as f32)); }
                let a = ease(1.5, 8.);
                let p = c + vec3(-10. * (1. - a) + 0.8 * (st * 0.35).sin(), 0.35 * (st * 0.8).sin() - 2. * (1. - a), 0.);
                self.crane(p, PI / 2. - 0.25, 2.5, 0.06 * (st * 0.5).sin());
                ride = Some((p + vec3(-0.15, 0.36, 0.), PI / 2. - 0.9));
                eye = c + vec3(5.4 - 1.5 * ease(5., 18.), 1.5, 7.2);
                look = c + vec3(1.2, 0.35, 0.);
            }
            5 => {
                let c = base;
                let a = ease(2., 9.);
                for i in 0..100 {
                    let o = great_bird(i, 100, st) * 0.020;
                    let far = vec3((h01(i as i32) - 0.5) * 40., 9. + 6. * h01(i as i32 + 200), -14. - 10. * h01(i as i32 + 100));
                    let q = c + vec3(0.6, 7.4, -9.) + vec3(o.x, -o.y, 0.8 * (o.x * 0.5).cos());
                    self.bird(far.lerp(q, sm(0., 1., (a * 1.6 - 0.6 * h01(i as i32 + 50)).clamp(0., 1.))) + vec3(0., 0.1 * (st * 2. + i as f32).sin(), 0.), 0.4, 1.35, [0x5fa8e8, 0x7fc0f0, 0x4f8fd0, 0x9fd4ff][i as usize % 4], true, i as f32 * 0.7);
                }
                for j in 0..8 { let s = if j < 4 { -1. } else { 1. }; let p = c + vec3(s * (2.7 + 0.8 * (j % 4) as f32), 0., -0.6 - 0.5 * (j % 2) as f32); self.person(j, vec3(p.x, high(5, p.x, p.z), p.z), PI, 0.95, Pose { t: st + j as f32, cheer: 0.8, back: 0.8, ..Default::default() }); }
                let k = c + vec3(-1.3, 0., 0.3);
                ride = Some((vec3(k.x, high(5, k.x, k.z), k.z), 0.3));
                light = 9. + t;
                self.flower(c, 1.75, 0.9, 4, 1., 1.);
                eye = c + vec3(-1.4 + 0.8 * ease(0., 14.), 1.5, 9.4);
                look = c + vec3(1.2, 1.9 * ease(2., 7.) + 1., 0.);
            }
            6 => {
                let c = base;
                let k = c + vec3(-1.35, 0., 0.2);
                let k = vec3(k.x, high(6, k.x, k.z), k.z);
                ride = Some((k, 0.5));
                light = 9. + t;
                self.flower(c, 1.75, 0.9, 5, 1., 1.);
                let a = ease(1.5, 6.);
                let p = k + vec3(-1.5 - 4. * (1. - a), 0., 0.1);
                self.shadow(vec3(p.x, k.y - 0.02, p.z), 0.7, ease(5., 9.), 1.);
                if t > 7. { self.s.connect(vec3(p.x, k.y, p.z), 1., t - 7., 0.9); }
                eye = c + vec3(-1.2, 1.35, 6.4 - 1.0 * ease(4., 14.));
                look = c + vec3(-0.4, 1.0, 0.);
            }
            _ => {
                eye = Vec3::ZERO;
                look = Vec3::ZERO;
            }
        }
        if n == 7 {
            return;
        }
        for q in self.things.clone() {
            let mut i = q.i;
            if n == 1 && q.n == "tree" && (i.at[0] - at(1, es::SOIL[2], 0.).x).abs() < 7. && i.at[2].abs() < 7. { continue; }
            if n == 4 && t > 0. && q.n == "puff" { continue; }
            if q.n == "panes" { i.tint = if n == 2 { [1., 0.84, 0.5, 0.6] } else { [1., 0.92, 0.7, 0.] }; }
            self.s.put(q.n, i);
        }
        let first = self.film == 0.;
        self.film += dt;
        self.s.cam.eye = if first { eye } else { self.s.cam.eye + (eye - self.s.cam.eye) * e(1.6) };
        self.s.cam.at = if first { look } else { self.s.cam.at + (look - self.s.cam.at) * e(1.6) };
        self.s.cam.fov = 0.80;
        self.s.cam.focus = (eye - look).length();
        self.s.cam.blur = 0.15;
        self.s.me = vec3(0., -90., 0.);
        self.s.dust(dt, n as i32, Vec3::ZERO);
        if let Some((p, yaw)) = ride {
            let mut i = Inst::new(p, 1.).turn(yaw).edge();
            i.x[0] = 1. + 0.007 * (st * 1.5).sin();
            self.s.fig_raw(kid, i, rest(st));
            self.s.connect(p, 1., light, 0.85);
        }
        self.s.first = true;
    }
    /// small sparks where something good happened
    pub fn pop(&mut self, p: Vec2, z: f32, c: u32) {
        let y = if self.wooden(p.x) { 0. } else { high(self.n, p.x * U, z * U) - line(self.n, p.x * U) };
        let q = vec3(p.x * U, (556. - p.y) * U + y + 0.3, z * U);
        for i in 0..14 {
            let a = i as f32 * 2.399;
            self.sparks.push((q, vec3(a.cos(), 0.9 + 0.8 * h01(i), a.sin()) * (0.5 + 0.7 * h01(i + 30)), 1.6 + h01(i + 7), c));
        }
    }
    /// paints the valley into the picture of this moment
    pub fn show(&mut self, k: &mut K) {
        if let Some(x) = self.to.take() { self.lead(x, 1.); }
        // upright: a wider look, so that there is enough to see on both sides
        self.s.cam.up = 0.;
        self.s.cam.left = 0.;
        if k.tall {
            let (m, up, left) = self.frame_;
            self.s.cam.fov = 2. * ((self.s.cam.fov * 0.5).tan() * m * (0.462 / (screen_width() / screen_height())).clamp(0.7, 1.2)).atan();
            self.s.cam.up = up;
            self.s.cam.left = left;
        }
        if !k.tall { self.s.cam.left = -self.aside; }
        self.aside = 0.;
        self.frame_ = (1.5, 0., 0.);
        let (r, u) = self.s.right_up();
        let dt = self.dt;
        for s in &mut self.sparks {
            s.0 += s.1 * dt;
            s.1 *= 1. - 1.6 * dt;
            s.1.y -= 0.35 * dt;
            s.2 -= dt;
        }
        self.sparks.retain(|s| s.2 > 0.);
        for s in &self.sparks {
            let c = hex(s.3);
            self.s.glow.dot(s.0, 0.055, r, u, [c[0], c[1], c[2], s.2.min(1.) * 0.9]);
            self.s.glow.dot(s.0, 0.16, r, u, [c[0], c[1], c[2], s.2.min(1.) * 0.2]);
        }
        self.s.paint(dt);
        k.wide = true;
        k.view = (0., 0., 1.);
        let (sw, sh) = (screen_width() / k.s, screen_height() / k.s);
        if let Some(t) = &self.s.picture {
            draw_texture_ex(t, 640. - sw / 2., 360. - sh / 2., WHITE, DrawTextureParams { dest_size: Some(vec2(sw, sh)), flip_y: true, ..Default::default() });
        }
    }
    /// moves camera and child without painting (for test pictures)
    pub fn ghost_step(&mut self, w: &World, l: Option<&Land>, dt: f32) {
        self.dt = dt;
        let _ = (w, l);
    }
    /// first page, choosing the child, the map, the story: the garden in the evening sun
    pub fn cover(&mut self, k: &mut K, mode: i32, girl: bool) {
        self.enter(7);
        let dt = k.dt;
        self.dt = dt;
        let t0 = self.s.t;
        self.s.start();
        self.s.t = t0 + dt;
        let t = self.s.t;
        self.s.mood = mood(7, if mode == 11 { 0.2 } else { 1. });
        self.s.green = [if mode == 11 { 0.35 } else { 1. }; 4];
        self.s.grey += ((if mode == 11 { 0.45 } else { 0. }) - self.s.grey) * (dt * 2.).min(1.);
        self.s.still *= 1. - dt;
        self.s.wind = vec3(0.2, 0., 0.06) * (0.6 + 0.4 * (t * 0.4).sin());
        let c = at(7, 1700., 0.);
        let f = |x: f32, z: f32| { let p = c + vec3(x, 0., z); vec3(p.x, high(7, p.x, p.z), p.z) };
        self.s.cam = Cam { eye: c + vec3(0.25 * (t * 0.11).sin(), 1.75, 7.4), at: c + vec3(0., if mode == 0 { 1.55 } else { 1.25 }, 0.), fov: 0.78, up: 0., left: 0., focus: 7.4, blur: 0.25 };
        self.s.me = vec3(0., -90., 0.);
        self.s.dust(dt, 7, Vec3::ZERO);
        for q in self.things.clone() {
            if (q.i.at[0] - c.x).abs() < 5. && q.i.at[2] > c.z + 1.6 && q.n != "bloom" { continue; }
            if q.i.at[2] > c.z + 0.6 && q.n == "bamboo" { continue; }
            self.s.put(q.n, q.i);
        }
        let shut = if mode == 11 { 0.75 * sm(0.3, 3., k.ui_t) } else { 0. };
        let (a, b) = if girl { ("an", "an_sit") } else { ("bach", "bach_sit") };
        let pose = Pose { t, look: 0.3 * (t * 0.5).sin(), touch: 0.2, ..Default::default() };
        let stand = |v: &mut Valley, m: &'static str, p: Vec3, yaw: f32, s: f32, q: Pose| v.s.fig(m, Inst::new(p, s).turn(yaw).edge(), &q);
        let row = mode == 0 || mode == 10 || mode == 11;
        if row {
            for i in 0..7usize {
                let wide = if mode == 0 { 1.32 } else { 0.92 };
                let x = (i as f32 - 3.) * wide + if mode == 0 { 0. } else { -2.35 };
                let p = f(x, 0.7 - 0.12 * (i as f32 - 3.).powi(2) * 0.4 + if mode == 0 && i == 3 { -0.9 } else { 0. });
                let o = if mode == 0 { sm(0.4 + 0.25 * i as f32, 1.8 + 0.25 * i as f32, k.ui_t).max(if k.ui_t > 9. { 1. } else { 0. }) } else { 1. - shut };
                self.flower(p, if mode == 0 { 1.12 } else { 1.5 } + 0.12 * (i as f32 * 1.9).sin(), if i == 6 { 0.50 } else { 0.40 }, i, if mode == 11 { 1. - shut } else { 1. }, 0.12 + 0.88 * o * if mode == 0 && !self.done[i] { 0. } else { 1. });
            }
            if mode == 11 { for i in 0..5 { let p = f(-4.4 + i as f32 * 1.1, 0.9) + vec3(0., 2.35 + 0.15 * (t * 1.4 + i as f32 * 2.).sin(), 0.); self.tangle(p, 1.2, i); } }
        }
        match mode {
            0 => { let p = f(0., 2.7); self.s.me = p; self.s.fig_raw(b, Inst::new(p, 1.0).turn(0.08).edge(), rest(t)); self.s.connect(p, 1.0, k.ui_t.max(1.) + 1., 0.7); }
            1 => {
                for (g, x) in if k.tall { [(true, -1.12), (false, 1.12)] } else { [(true, -1.45), (false, 1.45)] } {
                    let hot = self.pick == Some(g);
                    let q = Pose { cheer: 0., touch: if hot { 0.7 } else { 0.15 }, back: if hot { 0.25 } else { 0. }, t: t + x, look: 0.2 * (t * 0.6 + x).sin(), ..Default::default() };
                    stand(self, if g { "an" } else { "bach" }, f(x, 2.0), -x * 0.10, if hot { 1.24 } else { 1.18 }, q);
                }
            }
            6 | 7 => { let p = f(if k.tall { 0. } else { -1.75 }, 2.0); stand(self, a, p, 0.12, 1.3, Pose { touch: 0.3, cheer: 0.25 * (t * 0.8).sin().max(0.).powi(4), ..pose }); }
            2 => {}
            12 => { let q = (t * 0.55).sin(); let p = f(if k.tall { -1.35 + 0.55 * q } else { -2.1 + 1.5 * q }, 1.6); let dirn = if (t * 0.55).cos() > 0. { 1.3 } else { -1.3 }; self.face = arrive(self.face, dirn, (dt * 5.).min(1.)); let y = self.face; stand(self, a, p, y, 1.2, Pose { step: t * 8., walk: 1. * (t * 0.55).cos().abs().sqrt(), ..pose }); }
            13 => { let (gx, cx) = if k.tall { (-1.95, -0.72) } else { (-3.1, -1.45) }; stand(self, "granny", f(gx, 1.6), 0.7, 1.15, pose); stand(self, a, f(cx, 1.7), -0.6, 1.15, Pose { cheer: 0.8 + 0.2 * (t * 2.).sin(), ..pose }); }
            14 => { let (gx, cx) = if k.tall { (-2.0, -0.75) } else { (-3.2, -1.6) }; stand(self, "granny", f(gx, 1.3), 0.5, 1.15, Pose { touch: 0.5, nod: 0.06 * (t * 2.).sin(), ..pose }); let p = f(cx, 1.8); self.s.fig_raw(b, Inst::new(p, 1.2).turn(-0.1).edge(), rest(t)); self.s.connect(p, 1.2, k.ui_t, 0.85); }
            _ => {}
        }
        self.show(k);
    }
    /// a first look at a place while its page is being read
    pub fn chapter(&mut self, k: &mut K, w: &Land, n: usize, girl: bool) {
        let x = [0., 0., 1000., 900., 1120., 800., 640., 900.][n];
        self.land(k, w, 0., 0., 0., 0., girl, false, 0., 0., k.dt);
        let c = at(n, x, 0.) + vec3(0., if n == 3 { 0.9 - at(n, x, 0.).y } else { 0. }, 0.);
        let t = k.ui_t;
        let q = 1. - (-t * 0.25).exp();
        self.s.cam.eye = c + if n == 2 { vec3(-5.2 + 1.4 * q, 1.9, 0.9) } else { vec3(-5.6 + 1.2 * q, 2.3, 5.4 - 0.5 * q) };
        self.s.cam.at = c + if n == 2 { vec3(3.2, 1.75, 1.5) } else { vec3(3.2, 1.3, -1.6 + 0.4 * q) };
        self.s.cam.blur = 0.1;
        self.s.cam.focus = 6.;
        self.show(k);
        self.s.first = true;
    }
    /// where a label for the thing at x belongs
    pub fn tag(&self, x: f32) -> Vec3 {
        let y = if self.wooden(x) { self.kid.y } else { at(self.n, x, 0.).y };
        vec3(x * U, y + 1.95, side(self.n, x) * U)
    }
    pub fn n(&self) -> usize {
        self.n
    }
}
pub const GOODS: [&str; 8] = ["good0", "good1", "good2", "good3", "good4", "good5", "good6", "good7"];
/// a quiet body: only the breath and the hair move
fn rest(t: f32) -> Vec<f32> {
    let piv = |v: Vec3, q: Quat| Mat4::from_translation(v) * Mat4::from_quat(q) * Mat4::from_translation(-v);
    let br = 0.012 * (t * 1.5).sin();
    let up = piv(vec3(0., 0.2, 0.), Quat::from_rotation_x(br * 0.6));
    let head = up * piv(vec3(0., 0.62, 0.), Quat::from_rotation_x(-br * 0.5));
    let h = |k: f32| head * piv(vec3(k * 0.292, 0.862, -0.02), Quat::from_rotation_z(k * 0.03 * (t * 1.1 + k).sin()));
    // everything of the sitting body hangs on bone 0 except head and hair
    pack(&[Mat4::IDENTITY, up, head, up, up, up, up, Mat4::IDENTITY, Mat4::IDENTITY, Mat4::IDENTITY, Mat4::IDENTITY, h(1.), h(-1.), head])
}
pub fn hint(w: What, k: &K) -> (f32, &'static str) {
    let t = |a: &'static str, b: &'static str| if k.vi { b } else { a };
    match w {
        What::Granny => (es::GRANNY, t("Talk", "Hỏi bà")),
        What::Eat(i) => (es::TREES[i], t("Eat a mango", "Ăn xoài")),
        What::Horn => (es::HORN, t("Switch it off", "Tắt loa")),
        What::Dig(i) => (es::CRACKS[i], t("Dig", "Đào")),
        What::Spring => (es::CRACKS[es::WATER], t("Drink, fill the bucket", "Uống và múc nước")),
        What::Plant(i) => (es::SOIL[i], t("Plant a seed", "Gieo hạt")),
        What::Water(i) => (es::SOIL[i], t("Give water", "Tưới nước")),
        What::Drum => (es::DRUM, t("Beat the drum and listen", "Gõ trống và lắng nghe")),
        What::Stone(i) => (es::STONES[i], t("Touch", "Chạm")),
    }
}
#[cfg(test)]
#[test]
fn ground_is_ground() {
    for n in 1..=7 {
        let (mut lo, mut hi, mut bad) = (1e9f32, -1e9f32, 0);
        let mut x = -46.;
        while x < 130. {
            let mut z = -58.;
            while z < 58. {
                let y = high(n, x, z);
                if !y.is_finite() { bad += 1; if bad < 3 { println!("{n}: {x} {z}"); } } else { lo = lo.min(y); hi = hi.max(y); }
                z += 0.7;
            }
            x += 0.7;
        }
        println!("map {n}: ground from {lo:.1} to {hi:.1}, bad {bad}");
        assert_eq!(bad, 0);
    }
}
/// the sitting child with free arms: where the left and the right hand are (measured from the seat)
fn arms(t: f32, hands: [Vec3; 2]) -> Vec<f32> {
    let piv = |v: Vec3, q: Quat| Mat4::from_translation(v) * Mat4::from_quat(q) * Mat4::from_translation(-v);
    let br = 0.012 * (t * 1.5).sin();
    let up = piv(vec3(0., 0.2, 0.), Quat::from_rotation_x(br * 0.6));
    let head = up * piv(vec3(0., 0.62, 0.), Quat::from_rotation_x(-br * 0.5));
    let h = |k: f32| head * piv(vec3(k * 0.292, 0.862, -0.02), Quat::from_rotation_z(k * 0.03 * (t * 1.1 + k).sin()));
    let arm = |k: f32, to: Vec3| {
        let (s, e0, h0) = (vec3(k * 0.185, 0.53, 0.), vec3(k * 0.25, 0.35, 0.), vec3(k * 0.312, 0.07, 0.04));
        let (a0, b0) = ((e0 - s).length(), (h0 - e0).length());
        let d = (to - s).length().max(0.12);
        // short arms, big head: the arm grows a little when it has to go over the head
        let b = b0 * (d / (a0 + b0)).clamp(1., 1.28);
        let a = a0.max(d * 1.03 - b);
        let x = ((a * a - b * b + d * d) / (2. * d)).clamp(-a, a);
        let y = (a * a - x * x).max(0.).sqrt();
        let dir = (to - s) / d;
        let pole = vec3(k, -0.55, 0.15);
        let side = (pole - dir * pole.dot(dir)).normalize_or_zero();
        let e = s + dir * x + side * y;
        let bone = |from: Vec3, d0: Vec3, at: Vec3, d1: Vec3, f: f32| {
            let q = Quat::from_rotation_arc(Vec3::Y, d0);
            Mat4::from_translation(at) * Mat4::from_quat(Quat::from_rotation_arc(d0, d1) * q) * Mat4::from_scale(vec3(1., f, 1.)) * Mat4::from_quat(q.inverse()) * Mat4::from_translation(-from)
        };
        let m = up * bone(s, (e0 - s) / a0, s, (e - s).normalize_or_zero(), a / a0);
        let n = up * bone(e0, (h0 - e0) / b0, e, (to - e).normalize_or_zero(), b / b0);
        (m, n)
    };
    let (al, fl) = arm(1., hands[0]);
    let (ar, fr) = arm(-1., hands[1]);
    let i = Mat4::IDENTITY;
    pack(&[i, up, head, al, fl, ar, fr, i, i, i, i, h(1.), h(-1.), head])
}
/// how high the seven flowers stand inside the sitting child, and how far in front
const IN_Y: [f32; 7] = [0.15, 0.235, 0.34, 0.46, 0.605, 1.035, 1.215];
const IN_Z: [f32; 7] = [0.40, 0.255, 0.225, 0.215, 0.245, 0.325, 0.02];
fn spine_z(y: f32) -> f32 {
    for i in 0..6 { if y < IN_Y[i + 1] { let q = ((y - IN_Y[i]) / (IN_Y[i + 1] - IN_Y[i])).clamp(0., 1.); return IN_Z[i] + (IN_Z[i + 1] - IN_Z[i]) * q; } }
    IN_Z[6]
}
impl Valley {
    /// where the right hand is on its way over the head: 0 the child's left hip, 1 the right hip
    fn over_head(q: f32, r: f32) -> Vec3 {
        let a = q * PI;
        vec3(0.60 * a.cos() * r, 0.16 + 1.30 * a.sin() * r, 0.26 - 0.10 * a.sin())
    }
    /// The garden inside: seven flowers in the sitting child. `open` = how far each is open. `w` = the last place.
    pub fn inside(&mut self, k: &mut K, girl: bool, open: [f32; 7], w: Option<&crate::inner::Inner>) {
        use crate::inner::*;
        self.enter(7);
        let dt = k.dt;
        self.dt = dt;
        let t0 = self.s.t;
        self.s.start();
        self.s.t = t0 + dt;
        let t = self.s.t;
        let all = open.iter().sum::<f32>() / 7.;
        self.s.mood = mood(7, 0.35 + 0.65 * all);
        self.s.green = [0.5 + 0.5 * all; 4];
        self.s.grey *= 1. - dt.min(1.);
        self.s.still *= 1. - dt.min(1.);
        self.s.wind = vec3(0.2, 0., 0.06) * (0.6 + 0.4 * (t * 0.4).sin());
        let c = at(7, 1700., 0.);
        let p = { let q = c + vec3(0., 0., 2.7); vec3(q.x, high(7, q.x, q.z), q.z) };
        let sc = 1.15;
        let far = w.map(|w| match w.part { Part::Storm => sm(0., 2., w.storm), Part::Rest => 1. - 0.6 * sm(0., 6., w.rest), _ => 0. }).unwrap_or(0.);
        self.s.cam = Cam { eye: p + vec3(0.10 * (t * 0.13).sin(), 1.02, 3.75 + 0.9 * far), at: p + vec3(0., 0.88 + 0.03 * far, 0.), fov: 0.62, up: 0., left: 0., focus: 3.6 + 0.9 * far, blur: 0.5 };
        self.s.me = p;
        self.s.dust(dt, 7, Vec3::ZERO);
        for q in self.things.clone() {
            if (q.i.at[0] - c.x).abs() < 5. && q.i.at[2] > c.z + 1.0 && q.n != "bloom" { continue; }
            if q.i.at[2] > c.z + 0.6 && q.n == "bamboo" { continue; }
            self.s.put(q.n, q.i);
        }
        let (r, u) = self.s.right_up();
        let eye = self.s.cam.eye;
        let g = |c: u32, a: f32| { let c = hex(c); [c[0], c[1], c[2], a] };
        let on = |v: Vec3| p + v * sc;
        let (sit, free) = if girl { ("an_sit", "an_lift") } else { ("bach_sit", "bach_lift") };
        // ---- the child
        let knee = |k: f32| vec3(k * 0.44, 0.27, 0.30);
        let mut hands = [knee(1.), knee(-1.)];
        let mut calm = 1.;
        if let Some(w) = w {
            let hy = 0.17 + 1.20 * w.y;
            let hz_ = if hy < 1.0 { 0.37 + 0.09 * sm(0.55, 0.85, hy) } else { 0.46 - 0.22 * sm(1.0, 1.36, hy) };
            let l = vec3(0.03, hy, hz_);
            let round = l + vec3(-0.05 + 0.05 * w.ang.cos(), 0.115 * w.ang.sin(), 0.10 * w.ang.cos() + 0.02);
            let apart = vec3(-0.30, 0.10, 0.02) * sm(0.02, 0.35, w.down) ;
            match w.part {
                Part::Lift | Part::Knot => {
                    let q = if w.part == Part::Knot { 1. } else { 0. };
                    let a = w.tie * TAU_;
                    let kn = [vec3(0.075 * a.cos(), 1.40 + 0.055 * a.sin(), 0.24), vec3(-0.075 * a.cos(), 1.40 - 0.055 * a.sin(), 0.27)];
                    hands = [l.lerp(kn[0], q) - apart, round.lerp(kn[1], q) + apart];
                }
                Part::Bow => {
                    let q = sm(0., 1., 1. - w.down);
                    hands = [l.lerp(knee(1.), q), (round + apart).lerp(Self::over_head(w.bow, 1.0), q)];
                }
                Part::Storm => hands = [knee(1.), Self::over_head(0., 1.).lerp(knee(-1.), sm(0., 1.6, w.storm))],
                Part::Rest => {}
            }
            calm = match w.part { Part::Rest => sm(0.2, 1.4, w.rest), _ => 0. };
        }
        // hands never jump
        let e = 1. - (-dt * 9.).exp();
        for i in 0..2 { self.hand[i] = if self.s.first { hands[i] } else { self.hand[i] + (hands[i] - self.hand[i]) * e }; }
        self.s.first = false;
        if calm < 1. { self.s.fig_raw(free, Inst::new(p, sc).edge().show(1. - sm(0.3, 1., calm)), arms(t, self.hand)); }
        if calm > 0. { self.s.fig_raw(sit, Inst::new(p, sc).edge().show(sm(0., 0.7, calm)), rest(t)); }
        // ---- the inner spring
        if let Some(w) = w {
            let hy = 0.17 + 1.20 * w.y;
            let full = w.round.min(3) as f32;
            let line = |a: f32, b: f32, wave: f32| -> Vec<Vec3> { (0..=26).map(|i| { let y = a + (b - a) * i as f32 / 26.; on(vec3(wave * (y * 15. - t * 3.2).sin(), y, spine_z(y) - 0.02)) }).collect() };
            if full > 0. {
                let v = line(0.06, 1.24, 0.012);
                self.s.over.band(&v, 0.010 + 0.012 * full, 0.008 + 0.010 * full, eye, g(0x9fdcff, 0.30), false);
                self.s.over.band(&v, 0.006 * full, 0.005 * full, eye, g(0xf4fdff, 0.60), false);
            }
            if w.part == Part::Lift && w.y > 0.01 && w.down <= 0. {
                let v = line(0.06, hy.min(1.27), 0.016);
                self.s.over.band(&v, 0.055, 0.060, eye, g(0x8fd4ff, 0.40), false);
                self.s.over.band(&v, 0.022, 0.026, eye, g(0xf4fdff, 0.80), false);
                let top = on(vec3(0., hy.min(1.27), spine_z(hy) + 0.02));
                self.s.glow.dot(top, 0.26, r, u, g(0xcdefff, 0.55));
                for i in 0..10 { let q = (t * 0.8 + i as f32 * 0.137).fract(); let a = i as f32 * 2.4 + t; self.s.glow.dot(top + vec3(a.cos() * 0.16 * q, 0.10 * q - 0.26 * q * q, 0.05), 0.022, r, u, g(0xe8faff, 0.9 * (1. - q))); }
            }
            if w.spill > 0. {
                for i in 0..26 { let q = (t * 0.9 + i as f32 * 0.0387).fract(); let a = i as f32 * 2.399; self.s.glow.dot(on(vec3(a.cos() * 0.62 * q, hy + 0.32 * q - 1.0 * q * q, 0.42 + 0.2 * a.sin() * q)), 0.032, r, u, g(0xaee4ff, 0.85 * (1. - q) * (w.spill / 2.2).min(1.))); }
            }
            // the knots above the head
            let tied = (0..w.round.min(3)).map(|q| q + 1).sum::<usize>() + if w.part == Part::Knot { w.knots } else { 0 };
            for i in 0..tied.min(6) {
                let a = t * 0.5 + i as f32 * TAU_ / 6.;
                let q = on(vec3(0.12 * a.cos(), 1.56 + 0.012 * (t * 2. + i as f32).sin(), 0.10 + 0.12 * a.sin()));
                self.s.glow.dot(q, 0.13, r, u, g(0xffe9a8, 0.55));
                self.s.over.dot(q, 0.032, r, u, g(0xfffbe6, 0.95));
            }
            if w.tie > 0. { self.s.glow.dot(on(vec3(0., 1.42, 0.25)), 0.5 * (1. - w.tie) + 0.12, r, u, g(0xfff3c4, 0.7 * w.tie)); }
            // ---- the bow of protection: one coloured line for each round, together a round house of light
            let done = if w.part == Part::Bow { w.bows() } else if w.half > 0 { 7 } else { 0 };
            let whole = if w.part == Part::Bow || w.half == 0 { 0. } else { 1. };
            for i in 0..done {
                let turn = whole * (t * 0.12 + i as f32 * PI / 7.);
                let rr = 1.02 + 0.035 * i as f32 * (1. - whole) + 0.10 * whole;
                let v: Vec<Vec3> = (0..=40).map(|j| { let q = Self::over_head(j as f32 / 40., rr) - vec3(0., 0., 0.2 * whole); let x = q.x; on(vec3(x * turn.cos() - q.z * turn.sin() * 0.2, q.y, x * turn.sin() * 0.9 + q.z)) }).collect();
                let c = [0xf0655a, 0xf5b93a, 0x5fbe62, 0xf07aa6, 0x5fb4f0, 0xfffdf4, 0xf7d36a][i];
                self.s.over.band(&v, 0.030, 0.030, eye, g(c, 0.34), true);
                for j in (0..40).step_by(2) { self.s.rod(v[j], v[j + 2], 0.009 * sc, c); }
            }
            if w.part == Part::Bow && w.down <= 0. {
                let (a, b) = if w.half % 2 == 0 { (0., w.bow) } else { (1., w.bow) };
                let v: Vec<Vec3> = (0..=30).map(|j| on(Self::over_head(a + (b - a) * j as f32 / 30., 1.03))).collect();
                self.s.glow.band(&v, 0.03, 0.10, eye, g(0xfff0b8, 0.65), false);
                self.s.over.band(&v, 0.006, 0.018, eye, g(0xfffdf0, 0.9), false);
                self.s.glow.dot(on(Self::over_head(w.bow, 1.03)), 0.26, r, u, g(0xfff3c4, 0.7));
            }
            if whole > 0. { self.s.glow.dot(on(vec3(0., 0.72, 0.)), 1.5, r, u, g(0xfff0c8, 0.16)); }
            // ---- worries: they fly around, and find no door
            for i in 0..FLY {
                let an = [2.7, 0.5, 1.9, 1.2, 2.2, 0.15, 1.55, 3.0, 0.85][i] + 0.12 * (t * 0.7 + i as f32).sin();
                let d = |q: f32| on(vec3(an.cos() * q, 0.45 + an.sin() * q * 1.05, 0.30));
                match w.part {
                    Part::Bow if i < 4 => { let q = d(1.55 + 0.12 * (t * 0.9 + i as f32 * 2.).sin()); self.tangle(q, 0.75, i); }
                    Part::Storm => {
                        let hit = 1.6 + i as f32 * 0.75;
                        let q = ((hit - w.storm) / 1.7).max(0.);
                        if w.bump[i] <= 0. { let v = d(1.0 + 1.7 * q.min(1.4)); self.tangle(v, 0.8, i); }
                        else {
                            let b = w.bump[i];
                            self.s.glow.dot(d(0.98), 0.25 + 0.5 * b, r, u, g(0xfff3c4, (0.8 - b).max(0.)));
                            let v = d(1.0 + 0.10 * b) + vec3(0.12 * (b * 2. + i as f32).sin(), 0.10 * b, 0.);
                            self.butterfly(v, i);
                        }
                    }
                    Part::Rest if i % 3 == 0 => { let a = t * 0.25 + i as f32; let v = on(vec3(1.25 * a.cos(), 0.75 + 0.25 * (t * 0.6 + i as f32).sin(), 0.5 * a.sin())); self.butterfly(v, i); }
                    _ => {}
                }
            }
            if w.part == Part::Rest { self.s.connect(p, sc, 1.5 + w.rest * 0.5, 0.75 * sm(0., 2., w.rest)); }
        }
        // ---- the seven flowers
        for i in 0..7 {
            let o = open[i].clamp(0., 1.);
            let n = [4, 6, 10, 12, 16, 2, 1000][i];
            let top = i == 6;
            let size = if top { 0.17 + 0.07 * o } else if i == 5 { 0.115 + 0.055 * o } else { 0.108 + 0.016 * o } * (1. + 0.02 * (t * 1.3 + i as f32).sin());
            let q = on(vec3(0., IN_Y[i] + if top { 0.03 } else { -0.03 * (1. - o) }, IN_Z[i] + 0.03));
            // a bud looks up; an open flower looks at you and turns slowly
            let d = if top { vec3(0., 1., 0.55 * o + 0.1) } else { vec3(0., 1. - 0.98 * o, 0.30 + 0.70 * o) }.normalize();
            self.head(q, size * sc, n, PET[i], 1., 0.06 + 0.94 * o, Quat::from_rotation_arc(Vec3::Y, d), if i == 5 { PI / 2. + 0.45 * (t * 0.5).sin() * o } else { t * 0.45 * if i % 2 == 0 { 1. } else { -1. } * sm(0.75, 1., o) });
            if o > 0.02 {
                let c = hex(PET[i]);
                self.s.glow.dot(q, size * sc * (1.6 + 1.6 * o), r, u, [c[0] * 0.6 + 0.4, c[1] * 0.6 + 0.35, c[2] * 0.6 + 0.2, 0.42 * o]);
            }
        }
        self.show(k);
    }
}
const TAU_: f32 = 2. * PI;
