//! The stage: camera, light, all copies of all models, figures that move, light that floats.
use crate::gl3::*;
use crate::gl3::Mesh;
use crate::kit::{h01, K};
use crate::shaders::*;
use macroquad::miniquad::gl::*;
use macroquad::prelude::*;
use std::collections::HashMap;

pub fn sm(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub fn hex(h: u32) -> [f32; 3] {
    [((h >> 16) & 255) as f32 / 255., ((h >> 8) & 255) as f32 / 255., (h & 255) as f32 / 255.]
}
pub fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
/// light and colours of a place, first sad, then well
#[derive(Clone, Copy)]
pub struct Mood {
    pub sun: Vec3,
    pub sunc: [f32; 3],
    pub shade: [f32; 3],
    pub skyl: [f32; 3],
    pub top: [f32; 3],
    pub low: [f32; 3],
    pub disc: [f32; 3],
    pub fog: [f32; 3],
    pub fogs: [f32; 3],
    /// fog, height of the mist, how fast it ends upwards, how thick it is
    pub mist: [f32; 4],
    pub ridges: [[f32; 3]; 3],
    pub g0: [f32; 3],
    pub g1: [f32; 3],
    pub path: [f32; 3],
    pub night: f32,
    pub cloud: f32,
    pub size: f32,
    pub ridge: f32,
    pub rays: f32,
    pub snow: f32,
    pub lampc: [f32; 3],
}
impl Mood {
    pub fn mix(a: &Mood, b: &Mood, t: f32) -> Mood {
        let m = |x: [f32; 3], y: [f32; 3]| mix3(x, y, t);
        let f = |x: f32, y: f32| x + (y - x) * t;
        Mood {
            sun: a.sun.lerp(b.sun, t).normalize(), sunc: m(a.sunc, b.sunc), shade: m(a.shade, b.shade), skyl: m(a.skyl, b.skyl), top: m(a.top, b.top), low: m(a.low, b.low), disc: m(a.disc, b.disc),
            fog: m(a.fog, b.fog), fogs: m(a.fogs, b.fogs), mist: std::array::from_fn(|i| f(a.mist[i], b.mist[i])), ridges: std::array::from_fn(|i| m(a.ridges[i], b.ridges[i])), g0: m(a.g0, b.g0), g1: m(a.g1, b.g1), path: m(a.path, b.path),
            night: f(a.night, b.night), cloud: f(a.cloud, b.cloud), size: f(a.size, b.size), ridge: f(a.ridge, b.ridge), rays: f(a.rays, b.rays), snow: f(a.snow, b.snow), lampc: m(a.lampc, b.lampc),
        }
    }
}
/// how somebody holds the body
#[derive(Clone, Copy, Default)]
pub struct Pose {
    /// steps so far, and how much walking (0..1)
    pub step: f32,
    pub walk: f32,
    pub air: f32,
    pub work: f32,
    /// arms: 0 hanging, 1 up
    pub cheer: f32,
    pub carry: f32,
    pub bow: f32,
    pub look: f32,
    pub nod: f32,
    /// 0 standing, 1 crouching (on the way to sitting)
    pub low: f32,
    pub t: f32,
    pub back: f32,
    pub touch: f32,
}
pub fn bones(p: &Pose) -> Vec<f32> {
    let br = (p.t * 1.5).sin();
    let piv = |v: Vec3, q: Quat| Mat4::from_translation(v) * Mat4::from_quat(q) * Mat4::from_translation(-v);
    let e = |x: f32, y: f32, z: f32| Quat::from_euler(EulerRot::YXZ, y, x, z);
    let s = p.step.sin();
    let w = p.walk;
    // the hips sink while the legs are apart, so the feet stay on the ground
    let bob = -0.075 * s.abs() * w - 0.33 * p.low - 0.02 * p.work;
    let root = Mat4::from_translation(vec3(0., bob, 0.)) * piv(vec3(0., 0.5, 0.), e(0.05 * w + 0.10 * p.low, s * 0.09 * w, s * 0.03 * w));
    let spine = root * piv(vec3(0., 0.55, 0.), e(p.bow * 0.75 + p.work * (0.35 + 0.12 * (p.t * 7.).sin()) + 0.018 * br + 0.18 * p.low + p.back * 0.22, -s * 0.16 * w, 0.));
    let head = spine * piv(vec3(0., 1.0, 0.), e(-p.bow * 0.1 - 0.012 * br + p.nod - p.back * 0.18 - 0.16 * p.low, p.look + s * 0.05 * w, (p.t * 0.7).sin() * 0.02));
    let blink = if (p.t * 0.23 + 0.3).fract() < 0.018 || (p.t * 0.23 + 0.7).fract() < 0.018 { 0.12 } else { 1. };
    let eyes = head * Mat4::from_translation(vec3(0., 1.267, 0.)) * Mat4::from_scale(vec3(1., blink, 1.)) * Mat4::from_translation(vec3(0., -1.267, 0.));
    let arm = |k: f32| {
        // k = 1 the child's left (x > 0)
        let sw = s * k * 0.62 * w;
        let up = p.cheer * (2.35 + 0.18 * (p.t * 5. + k).sin());
        let out = 0.06 + 0.02 * br + 0.10 * p.low + p.air * 0.7 + p.touch * 0.42;
        let a = spine * piv(vec3(k * 0.185, 0.905, 0.), e(sw - p.carry * 0.55 - p.work * (0.9 + 0.35 * (p.t * 7.).sin()) - p.air * 0.3, 0., k * (out + up)));
        let b = a * piv(vec3(k * 0.25, 0.725, 0.), e(-(0.16 + 0.35 * w * (0.6 + 0.4 * s * -k)) - p.carry * 1.0 - p.work * 0.5 - p.air * 0.3, 0., k * p.cheer * 0.25));
        (a, b)
    };
    let leg = |k: f32| {
        let q = s * -k;
        let c = (p.step.cos() * -k).max(0.);
        let a = root * piv(vec3(k * 0.09, 0.48, 0.), e(-q * 0.60 * w - p.low * 1.25 - p.air * (0.35 + 0.35 * k), k * 0.35 * p.low, k * 0.25 * p.low));
        let b = a * piv(vec3(k * 0.10, 0.275, 0.), e((0.12 + 0.95 * c) * w + p.low * 1.9 + p.air * 0.75, 0., 0.));
        (a, b)
    };
    let (al, fl) = arm(1.);
    let (ar, fr) = arm(-1.);
    let (tl, sl) = leg(1.);
    let (tr, sr) = leg(-1.);
    let hair = |k: f32| head * piv(vec3(k * 0.292, 1.237, -0.02), e(-0.10 * w - p.air * 0.3 + 0.06 * (p.step * 2. - 0.7).sin() * w, 0., k * (0.05 * (p.t * 1.3 + k).sin() + 0.10 * (p.step * 2.).sin().abs() * w + p.air * 0.5)));
    let all = [root, spine, head, al, fl, ar, fr, tl, sl, tr, sr, hair(1.), hair(-1.), eyes];
    pack(&all)
}
pub fn pack(all: &[Mat4]) -> Vec<f32> {
    let mut o = Vec::with_capacity(all.len() * 12);
    for m in all {
        for r in 0..3 {
            o.extend(m.row(r).to_array());
        }
    }
    o
}
pub struct Fig {
    pub mesh: &'static str,
    pub inst: Inst,
    pub bones: Vec<f32>,
}
#[derive(Clone, Copy)]
struct Mote {
    p: Vec3,
    v: Vec3,
    r: f32,
    ph: f32,
    kind: u8,
}
#[derive(Clone, Copy)]
pub struct Cam {
    pub eye: Vec3,
    pub at: Vec3,
    pub fov: f32,
    /// the middle of the picture lies this much higher (upright phones: the page lies below)
    pub up: f32,
    pub left: f32,
    pub focus: f32,
    pub blur: f32,
}
struct Brush {
    scene: Prog,
    dark: Prog,
    sky: Prog,
    rays: Prog,
    comp: Prog,
    glow: Prog,
    full: Mesh,
}
pub struct Stage {
    b: Brush,
    mesh: HashMap<String, Mesh>,
    lists: HashMap<&'static str, Vec<Inst>>,
    figs: Vec<Fig>,
    pub ghosts: Vec<(&'static str, Inst)>,
    pub glow: Glow,
    /// drawn over everything (light inside a body)
    pub over: Glow,
    pub land: Option<Mesh>,
    pub grass: Vec<(f32, Mesh)>,
    pub cam: Cam,
    pub mood: Mood,
    pub green: [f32; 4],
    pub map: i32,
    pub hill: [f32; 4],
    pub lamps: Vec<[f32; 4]>,
    pub me: Vec3,
    pub wind: Vec3,
    pub grey: f32,
    pub t: f32,
    motes: Vec<Mote>,
    dust: i32,
    pub still: f32,
    paint: Option<(Sheet, Sheet, Sheet)>,
    shadow: Option<Sheet>,
    pub picture: Option<Texture2D>,
    /// 0 simple, 1 good, 2 best
    pub quality: usize,
    judge: Judge,
    pub vp: Mat4,
    pub first: bool,
}
/// Finds the right picture quality by itself. A browser that only shows 30 pictures a second must not make it worse.
#[derive(Default)]
struct Judge {
    sum: f32,
    n: f32,
    tried: Option<(usize, f32)>,
    settled: bool,
    wait: f32,
}
impl Judge {
    fn look(&mut self, q: &mut usize) {
        let ft = get_frame_time();
        self.wait += ft;
        if self.settled || self.wait < 3. || ft > 0.5 {
            return;
        }
        self.sum += ft;
        self.n += 1.;
        if self.sum < 2.5 {
            return;
        }
        let mean = self.sum / self.n;
        self.sum = 0.;
        self.n = 0.;
        if let Some((old, was)) = self.tried.take() {
            if mean > was * 0.86 {
                // it did not help: the picture was not the reason
                *q = old;
                self.settled = true;
                return;
            }
        }
        if mean > 0.0215 && *q > 0 {
            self.tried = Some((*q, mean));
            *q -= 1;
            self.wait = 1.5;
        }
    }
}
static MODELS: &[u8] = include_bytes!("../data/models.bin");
impl Stage {
    pub fn new() -> Stage {
        let before = Before::keep();
        let mut mesh = HashMap::new();
        let rd = |i: usize| u32::from_le_bytes(MODELS[i..i + 4].try_into().unwrap()) as usize;
        let mut at = 4;
        for _ in 0..rd(0) {
            let name = String::from_utf8_lossy(&MODELS[at..at + 16]).trim_end_matches('\0').to_string();
            let (nv, ni) = (rd(at + 16), rd(at + 20));
            at += 24;
            let v: Vec<Vert> = (0..nv).map(|i| unsafe { std::ptr::read_unaligned(MODELS[at + i * 24..].as_ptr() as *const Vert) }).collect();
            at += nv * 24;
            let ix: Vec<u32> = (0..ni).map(|i| u16::from_le_bytes([MODELS[at + i * 2], MODELS[at + i * 2 + 1]]) as u32).collect();
            at += ni * 2 + (ni % 2) * 2;
            mesh.insert(name, Mesh::new(&v, &ix));
        }
        let q = |x: f32, y: f32| Vert { p: [x, y, 0.], ..Default::default() };
        let b = Brush {
            scene: Prog::new(SCENE_V, &format!("{}{NOISE}{SHADOW}{SCENE_F2}", SCENE_F)),
            dark: Prog::new(SCENE_V, DEPTH_F),
            sky: Prog::new(FULL_V, &SKY_F.replacen("float ridge", &format!("{NOISE}float ridge"), 1)),
            rays: Prog::new(FULL_V, &format!("{RAYS_F}{NOISE}{SHADOW}{RAYS_F2}")),
            comp: Prog::new(FULL_V, COMP_F),
            glow: Prog::new(&format!("{GLOW_V}{SHADOW}{GLOW_V2}"), GLOW_F),
            full: Mesh::new(&[q(-1., -1.), q(3., -1.), q(-1., 3.)], &[0, 1, 2]),
        };
        let s = Stage {
            b, mesh, lists: HashMap::new(), figs: vec![], ghosts: vec![], glow: Glow::new(), over: Glow::new(), land: None, grass: vec![], cam: Cam { eye: vec3(0., 2., 5.), at: Vec3::ZERO, fov: 0.75, up: 0., left: 0., focus: 5., blur: 0. },
            mood: crate::valley::mood(1, 0.), green: [0.; 4], map: 1, hill: [0.; 4], lamps: vec![], me: Vec3::ZERO, wind: Vec3::ZERO, grey: 0., t: 0., motes: vec![], dust: 0, still: 0., paint: None, shadow: None, picture: None,
            quality: std::env::var("QUALITY").ok().and_then(|s| s.parse().ok()).unwrap_or(2), judge: Judge::default(), vp: Mat4::IDENTITY, first: true,
        };
        before.back();
        s
    }
    pub fn start(&mut self) {
        self.lists.values_mut().for_each(|l| l.clear());
        self.figs.clear();
        self.ghosts.clear();
        self.lamps.clear();
        self.glow.v.clear();
        self.over.v.clear();
        self.hill = [0.; 4];
    }
    /// how close a point comes to the line from the eye to the child (0 = in the way, 1 = free)
    fn free(&self, p: Vec3, r: f32) -> f32 {
        let (e, f) = (self.cam.eye, self.me + vec3(0., 0.8, 0.));
        let d = f - e;
        let l = d.length();
        let q = ((p - e).dot(d) / (l * l)).clamp(0., 1.);
        let a = self.near(p, r, q, 2.);
        a + (1. - a) * sm(0.9, 0.97, q)
    }
    /// the same for something that stands upright: any height of it can be in the way
    fn free_up(&self, p: Vec3, h: f32, r: f32) -> f32 {
        let (e, f) = (self.cam.eye, self.me + vec3(0., 0.8, 0.));
        let (d, a) = (vec2(f.x - e.x, f.z - e.z), vec2(p.x - e.x, p.z - e.z));
        let q = (a.dot(d) / d.length_squared().max(0.01)).clamp(0., 1.);
        self.free(vec3(p.x, (e.y + (f.y - e.y) * q).clamp(p.y, p.y + h), p.z), r)
    }
    fn near(&self, p: Vec3, r: f32, q: f32, cut: f32) -> f32 {
        let (e, d) = (self.cam.eye, self.me + vec3(0., 0.8, 0.) - self.cam.eye);
        if q > cut {
            return 1.;
        }
        sm(r * 0.75, r * 1.25, (p - (e + d * q)).length())
    }
    pub fn put(&mut self, n: &'static str, mut i: Inst) {
        if (i.at[0] - self.cam.at.x).abs() < 62. {
            let s = i.at[3];
            let p = vec3(i.at[0], i.at[1], i.at[2]);
            match n {
                "tree" if s > 0.3 => i.x[2] *= self.free(p + vec3(0., 3.45 * s, 0.), 2.1 * s).min(self.free_up(p, 2.4 * s, 0.55 * s)),
                "drytree" => i.x[2] *= self.free_up(p, 2.4 * s, 0.6),
                "tangle" => i.x[2] *= self.free(p, 0.6 * s),
                "treetop" | "jar" | "basket" => i.x[2] *= self.free(p + vec3(0., 1. * s, 0.), 0.7),
                "ball" | "rod" if self.map != 4 => i.x[2] *= self.free(p, 0.7),
                "bamboo" => i.x[2] *= self.free_up(p, 4., 1.5),
                "lantern" => i.x[2] *= self.free(p, 0.75),
                "arch" => i.x[2] *= self.free(p + vec3(0., 1.2 * s, 0.), 1.25 * s),
                "puff" => i.x[2] *= self.free(p, 0.95 * s),
                "bush" => i.x[2] *= self.free(p + vec3(0., 0.4 * s, 0.), 0.9 * s),
                "horn" | "hook" => i.x[2] *= self.free(vec3(p.x, self.me.y + 1., p.z), 0.5),
                _ => {}
            }
            // nothing small may come right up to the eye and cover the picture
            if s < 1.6 && matches!(n, "tangle" | "lantern" | "jar" | "basket" | "ball" | "puff") {
                i.x[2] *= sm(1.3, 2.6, (p - self.cam.eye).length());
            }
            if i.x[2] > 0.01 {
                self.lists.entry(n).or_default().push(i);
            }
        }
    }
    pub fn fig(&mut self, mesh: &'static str, mut inst: Inst, pose: &Pose) {
        // somebody who stands close behind the child, between it and the eye, fades as well
        let p = vec3(inst.at[0], inst.at[1] + 0.9 * inst.at[3], inst.at[2]);
        let (e, d) = (self.cam.eye, self.me + vec3(0., 0.8, 0.) - self.cam.eye);
        let q = (p - e).dot(d) / d.length_squared();
        let a = self.near(p, 0.62, q.max(0.), 2.);
        inst.x[2] *= a + (1. - a) * sm(0.9, 0.97, q);
        self.figs.push(Fig { mesh, inst, bones: bones(pose) });
    }
    pub fn fig_raw(&mut self, mesh: &'static str, inst: Inst, b: Vec<f32>) {
        self.figs.push(Fig { mesh, inst, bones: b });
    }
    /// a rope, a pole, a stick between two points
    pub fn rod(&mut self, a: Vec3, b: Vec3, r: f32, c: u32) {
        let d = b - a;
        let l = d.length().max(0.001);
        let mut i = Inst::new(a, r).rot(Quat::from_rotation_arc(Vec3::Y, d / l)).col(c);
        i.x[0] = l / r;
        self.put("rod", i);
    }
    pub fn set_land(&mut self, m: Mesh, grass: Vec<(f32, Vec<Inst>)>) {
        if let Some(o) = self.land.take() {
            o.free();
        }
        for (_, g) in self.grass.drain(..) {
            g.free();
        }
        self.land = Some(m);
        let (v, ix) = model("grass");
        for (x, l) in grass {
            let mut g = Mesh::new(&v, &ix);
            g.put(&l, true);
            self.grass.push((x, g));
        }
    }
    /// dust, sparks, mist, petals, feathers, star dust: `kind` = number of the place
    pub fn dust(&mut self, dt: f32, kind: i32, push: Vec3) {
        let n = [130, 230, 330][self.quality];
        if self.motes.len() != n || self.dust != kind {
            self.dust = kind;
            self.motes = (0..n)
                .map(|i| {
                    let h = |k: i32| h01(i as i32 * 7 + k);
                    Mote { p: self.cam.at + vec3(h(1) - 0.5, h(2) - 0.35, h(3) - 0.5) * vec3(15., 6.5, 15.), v: Vec3::ZERO, r: 0.6 + 0.8 * h(4), ph: h(5) * 6.28, kind: if kind == 7 { (i % 6) as u8 + 1 } else { kind as u8 } }
                })
                .collect();
        }
        let (c, t, me) = (self.cam.at, self.t, self.me + vec3(0., 0.7, 0.));
        let go = 1. - 0.985 * self.still;
        for m in &mut self.motes {
            let drift = vec3((t * 0.23 + m.ph).sin() * 0.10, (t * 0.31 + m.ph * 2.).sin() * 0.05, (t * 0.27 + m.ph * 1.7).cos() * 0.10);
            let fall = match m.kind { 2 => vec3(0., 0.20, 0.), 3 => vec3(0.05, 0.01, 0.), 4 => vec3(0.25, -0.16, 0.05), 5 => vec3(0.08, -0.05, 0.), 6 => vec3(0., 0.05, 0.), _ => Vec3::ZERO };
            let w = self.wind * 0.45;
            m.v += ((drift + fall + w) * go - m.v) * (dt * if self.still > 0.5 { 2.2 } else { 0.9 });
            let d = m.p - me;
            let l = d.length();
            if l < 1.3 {
                m.v += (push * 0.75 + d / l.max(0.1) * push.length() * 0.35) * (1. - l / 1.3) * dt * 2.6;
            }
            m.p += m.v * dt;
            for (k, half) in [(0, 7.5), (1, 3.4), (2, 7.5)] {
                let mid = c[k] + if k == 1 { 0.9 } else { 0. };
                if m.p[k] > mid + half { m.p[k] -= half * 2. } else if m.p[k] < mid - half { m.p[k] += half * 2. }
            }
        }
    }
    fn draw_dust(&mut self, right: Vec3, up: Vec3) {
        let t = self.t;
        for i in 0..self.motes.len() {
            let m = self.motes[i];
            let d = (m.p - self.cam.eye).length();
            let near = sm(0.5, 1.6, d) * (1. - sm(8.5, 12., d));
            if near <= 0. {
                continue;
            }
            let tw = 0.72 + 0.28 * (t * 1.1 * (1. - self.still) + m.ph * 3.).sin();
            let healed = self.green.iter().sum::<f32>() / 4.;
            let (r, c, a): (f32, u32, f32) = match m.kind {
                1 => (0.017, if m.ph < 6.28 * healed { 0xffe98a } else { 0xffd9a0 }, -1.0),
                2 => (0.016, 0xffb04a, 1.0),
                3 => (0.050, 0xf2fbff, -0.30),
                4 | 5 => {
                    // petals, snow, feathers and seeds are small real things
                    if i % 3 == 0 {
                        let q = Quat::from_euler(EulerRot::XYZ, m.p.x * 1.3 + m.ph, m.p.y * 2. + m.ph, m.p.z * 1.7);
                        let mut n = Inst::new(m.p, if m.kind == 4 { 0.075 } else { 0.11 } * m.r).rot(q).col(if m.kind == 4 { 0xffc4d4 } else { 0xffffff }).lit(0.4).show(near.min(1.) * 0.4 + 0.6);
                        n.x[3] = if m.kind == 5 { 0.45 } else { 0. };
                        self.lists.entry("petal").or_default().push(n);
                        continue;
                    }
                    (0.019, if m.kind == 4 { 0xffffff } else { 0xfff6d8 }, -0.75)
                }
                _ => (0.018, [0xfff3c0, 0xcfd8ff, 0xffd8ee][i % 3], 0.95),
            };
            let c = hex(c);
            self.glow.dot(m.p, r * m.r, right, up, [c[0], c[1], c[2], a * near * tw]);
            if i % 4 == 0 {
                self.glow.dot(m.p, r * m.r * 3.4, right, up, [c[0], c[1], c[2], a * near * tw * 0.16]);
            }
        }
    }
    /// Sitting still: a light wakes at the base of the back, rises, opens at the top of the head like a fountain
    /// and joins the light above, with a cool breeze going up.
    pub fn connect(&mut self, at: Vec3, sc: f32, s: f32, a: f32) {
        if s < 0.3 || a <= 0. {
            return;
        }
        let t = self.t;
        let up = sm(0.6, 2.9, s);
        let open = sm(2.7, 4.0, s);
        let calm = sm(3.4, 6., s);
        let eye = self.cam.eye;
        let f = (self.cam.at - eye).normalize();
        let r = f.cross(Vec3::Y).normalize();
        let u = r.cross(f);
        let p = |y: f32| at + vec3(0., y * sc, 0.);
        let (base, crown) = (0.12, 1.215);
        let g = |c: u32, a: f32| { let c = hex(c); [c[0], c[1], c[2], a] };
        self.glow.dot(p(0.62), (1.0 + 0.5 * calm) * sc, r, u, g(0xffe9a8, (0.16 * up + 0.10 * open) * a));
        // up to the light above
        if open > 0. {
            let top = 1. - (1. - open) * 0.9;
            for (w, q) in [(0.42, 0.09), (0.20, 0.10), (0.06, 0.20)] {
                let v: Vec<Vec3> = (0..=12).map(|i| p(crown + (6.5 * (1. - top) + 6.5 * top * i as f32 / 12.) * i as f32 / 12. * 1.0)).collect();
                self.glow.band(&v, w * 0.25 * sc, w * (1. + 1.2 * calm) * sc, eye, g(0xfff3c4, q * open * a), true);
            }
        }
        let n = 24;
        let back = -Vec3::new(f.x, 0., f.z).normalize_or_zero() * -0.0;
        let v: Vec<Vec3> = (0..=n).map(|i| { let q = i as f32 / n as f32 * up; p(base + (crown - base) * q) + back + r * ((q * 12. - t * 3.).sin() * 0.018 * sc * (1. - 0.6 * open)) }).collect();
        // strong in the back, only a breath over the face
        let k = v.iter().position(|q| q.y > at.y + 0.68 * sc).unwrap_or(v.len());
        self.over.band(&v[..k], 0.080 * sc, 0.066 * sc, eye, g(0xffd070, 0.30 * a), false);
        self.over.band(&v[..k], 0.022 * sc, 0.018 * sc, eye, g(0xfffbe6, 0.58 * a), false);
        if k < v.len() {
            self.over.band(&v[k.saturating_sub(1)..], 0.016 * sc, 0.014 * sc, eye, g(0xfffbe6, 0.17 * a), false);
        }
        let cols = [0xe2574cu32, 0xf5b93a, 0x5fbe62, 0xe9588a, 0x4fa9e8, 0xfffdf4, 0xf7c35a];
        for (i, y) in [0.12, 0.23, 0.335, 0.45, 0.60, 1.03, 1.215].into_iter().enumerate() {
            let q = (y - base) / (crown - base);
            let o = sm(q - 0.02, q + 0.1, up);
            if o > 0. {
                let b = 1. + 0.12 * (t * 2.6 - i as f32 * 0.7).sin();
                let k = if i == 5 { 0.45 } else { 1. };
                self.over.dot(p(y), 0.12 * sc * o * b, r, u, g(cols[i], 0.75 * k * a));
                self.over.dot(p(y), 0.042 * sc * o, r, u, g(0xfffdf4, 0.55 * k * a));
            }
        }
        if open > 0. {
            self.glow.dot(p(crown + 0.10), 0.42 * open * sc, r, u, g(0xffffff, 0.75 * a));
            self.glow.dot(p(crown + 0.32), 1.0 * open * sc, r, u, g(0xfff0b8, 0.28 * a));
            for i in 0..18 {
                let an = i as f32 * 2.399 + t * 0.05;
                let d = vec3(an.cos(), 0., an.sin());
                let k = (i % 3) as f32;
                let rr = 0.32 + 0.24 * k;
                let hh = 0.42 + 0.10 * k;
                let v: Vec<Vec3> = (0..=18).map(|j| { let q = j as f32 / 18. * open * 1.0; p(crown) + (d * (rr * q * (1.6 - 0.45 * q)) + Vec3::Y * (hh * 4. * q * (0.62 - q * 0.78) + 0.0)) * sc }).collect();
                self.glow.band(&v, 0.020 * sc, 0.007 * sc, eye, g(0xfffae0, 0.55 * a), true);
                let q = (t * 0.42 + i as f32 * 0.17).fract() * open;
                let w = p(crown) + (d * (rr * q * (1.6 - 0.45 * q)) + Vec3::Y * (hh * 4. * q * (0.62 - q * 0.78))) * sc;
                self.glow.dot(w, 0.035 * sc, r, u, g(0xffffff, 0.8 * a * (1. - q * q)));
            }
            // the cool breeze
            for i in 0..9 {
                let an = i as f32 * 2.399;
                let q = (t * 0.20 + i as f32 * 0.31).fract();
                let v: Vec<Vec3> = (0..=10).map(|j| { let y = q * 2.6 + j as f32 * 0.045; p(0.5 + y) + vec3((an + y * 1.5).cos(), 0., (an + y * 1.5).sin()) * (0.42 + 0.06 * y) * sc }).collect();
                self.glow.band(&v, 0.004, 0.010, eye, g(0xdff4ff, 0.42 * a * open * (q * 5.).min(1.) * (1. - q)), true);
            }
        }
        // a ring of light on the ground closes in four seconds, a second one in eight
        for (f, rr, c) in [((s / 4.).min(1.), 0.74, 0xfff0a8), (((s - 4.) / 4.).clamp(0., 1.), 0.92, 0xa9e8d4)] {
            let n = (f * 60.) as usize;
            let v: Vec<Vec3> = (0..=n).map(|j| { let a = j as f32 / 60. * std::f32::consts::TAU - 1.57; at + vec3(a.cos() * rr, 0.05, a.sin() * rr) * sc }).collect();
            if n > 1 {
                self.glow.band(&v, 0.026, 0.026, eye, g(c, 0.55 * a), false);
            }
        }
    }
    /// place on the picture (in 1280 x 720), None = behind us
    pub fn seen(&self, p: Vec3, k: &K) -> Option<Vec2> {
        let q = self.vp * p.extend(1.);
        if q.w < 0.2 {
            return None;
        }
        let (sw, sh) = (screen_width() / k.s, screen_height() / k.s);
        Some(vec2(q.x / q.w * 0.5 * sw + 640., -q.y / q.w * 0.5 * sh + 360.))
    }
    fn uniforms<'a>(&self, p: &'a Prog, vp: &Mat4, svp: &Mat4) -> &'a Prog {
        let m = &self.mood;
        p.on().m("u_vp", vp).m("u_svp", svp).f("u_time", self.t).v4("u_wind", &[self.wind.x * 0.30, self.wind.z * 0.30, 1. + self.wind.length() * 0.8 - 0.55 * self.still, 0.]).v4("u_me", &[self.me.x, self.me.y, self.me.z, 0.]);
        p.v4("u_hill", &self.hill).v3("u_eye", self.cam.eye).v3("u_sun", m.sun).v3("u_sunc", m.sunc).v3("u_shade", m.shade).v3("u_skyl", m.skyl).v3("u_fog", m.fog).v3("u_fogs", m.fogs).v4("u_mist", &m.mist);
        p.v4("u_green", &self.green).v3("u_g0", m.g0).v3("u_g1", m.g1).v3("u_path", m.path).i("u_map", self.map).f("u_snow", m.snow).v3("u_lampc", m.lampc);
        let mut l: Vec<[f32; 4]> = self.lamps.clone();
        let c = self.cam.at;
        l.sort_by(|a, b| (vec3(a[0], a[1], a[2]) - c).length_squared().total_cmp(&(vec3(b[0], b[1], b[2]) - c).length_squared()));
        l.resize(8, [0.; 4]);
        p.v4("u_lamp", &l.concat());
        p
    }
    fn props(&self, p: &Prog, bright: bool) {
        p.i("u_skin", 0);
        for (n, l) in &self.lists {
            if !l.is_empty() {
                if !bright && matches!(*n, "disc" | "crack" | "petal" | "bloom" | "flame" | "panes") {
                    continue;
                }
                self.mesh[*n].draw();
            }
        }
        p.i("u_skin", 1);
        for f in &self.figs {
            p.v4("u_bone", &f.bones);
            self.mesh[f.mesh].only(&f.inst);
            self.mesh[f.mesh].draw_one();
        }
        p.i("u_skin", 0);
    }
    /// paints the whole 3D picture into `self.picture`
    pub fn paint(&mut self, dt: f32) {
        if std::env::var("CARTOON_TEST").is_err() {
            let mut q = self.quality;
            self.judge.look(&mut q);
            self.quality = q;
        }
        let (sw, sh) = (screen_width() * miniquad::window::dpi_scale(), screen_height() * miniquad::window::dpi_scale());
        let big = [900f32, 1400., 2100.][self.quality];
        let f = (big / sw.max(sh)).min(1.);
        let (w, h) = (((sw * f) as i32).max(16), ((sh * f) as i32).max(16));
        let new = self.paint.as_ref().map(|p| p.0.w != w || p.0.h != h).unwrap_or(true);
        let mut made = None;
        if new {
            // macroquad makes the last sheet, so that it knows its size
            let t = Texture2D::from_rgba8(w as u16, h as u16, &vec![255; (w * h * 4) as usize]);
            t.set_filter(FilterMode::Linear);
            made = Some(t);
        }
        let before = Before::keep();
        if new {
            if let Some(p) = self.paint.take() {
                p.0.free();
                p.1.free();
                p.2.free();
            }
            let a = Sheet::new(w, h, true, true, false);
            let r = Sheet::new(w / 4, h / 4, true, false, false);
            let t = made.take().unwrap();
            let id = match unsafe { get_internal_gl().quad_context.texture_raw_id(t.raw_miniquad_id()) } {
                miniquad::RawId::OpenGl(i) => i,
                #[allow(unreachable_patterns)]
                _ => 0,
            };
            let o = Sheet::over(id, w, h);
            self.picture = Some(t);
            self.paint = Some((a, r, o));
        }
        let ss = [1024, 1536, 2560][self.quality];
        if self.shadow.as_ref().map(|s| s.w != ss).unwrap_or(true) {
            if let Some(s) = self.shadow.take() {
                s.free();
            }
            self.shadow = Some(Sheet::new(ss, ss, false, true, true));
        }
        let c = self.cam;
        let view = Mat4::look_at_rh(c.eye, c.at, Vec3::Y);
        let vp = Mat4::from_translation(vec3(c.left, c.up, 0.)) * Mat4::perspective_rh_gl(c.fov, sw / sh, 0.12, 260.) * view;
        self.vp = vp;
        let fwd = (c.at - c.eye).normalize();
        let right = fwd.cross(Vec3::Y).normalize();
        let up = right.cross(fwd);
        let _ = dt;
        self.draw_dust(right, up);
        // the sun's own look at the world; it moves in whole steps so that shadows do not swim
        let half = 13.5f32;
        let mid = c.at + vec3(fwd.x, 0., fwd.z) * 5.;
        let sv = Mat4::look_at_rh(mid + self.mood.sun * 40., mid, Vec3::Y);
        let step = half * 2. / ss as f32;
        let o = sv * Vec4::new(0., 0., 0., 1.);
        let fix = Mat4::from_translation(vec3((o.x / step).round() * step - o.x, (o.y / step).round() * step - o.y, 0.));
        let svp = Mat4::orthographic_rh_gl(-half, half, -half, half, 1., 90.) * fix * sv;
        for (n, l) in &self.lists {
            if !l.is_empty() {
                self.mesh.get_mut(*n).unwrap_or_else(|| panic!("no model {n}")).put(l, false);
            }
        }
        let (a, r, out) = self.paint.as_ref().unwrap();
        let shadow = self.shadow.as_ref().unwrap();
        unsafe {
            glDisable(GL_CULL_FACE);
            glEnable(GL_DEPTH_TEST);
            glDepthFunc(GL_LEQUAL);
            depth_mask(true);
            shadow.on();
            glClearDepthf(1.);
            glClear(GL_DEPTH_BUFFER_BIT);
            let p = self.uniforms(&self.b.dark, &svp, &svp);
            self.props(p, false);
            if let Some(l) = &self.land {
                l.draw();
            }
            a.on();
            glClear(GL_DEPTH_BUFFER_BIT | GL_COLOR_BUFFER_BIT);
            glDisable(GL_DEPTH_TEST);
            let m = &self.mood;
            let ivp = vp.inverse();
            self.b.sky.on().m("u_ivp", &ivp).v3("u_eye", c.eye).v3("u_sun", m.sun).v3("u_top", m.top).v3("u_low", m.low).v3("u_disc", m.disc).v3("u_r1", m.ridges[0]).v3("u_r2", m.ridges[1]).v3("u_r3", m.ridges[2]).v3("u_fog", m.fog).v3("u_fogs", m.fogs);
            self.b.sky.f("u_time", self.t).f("u_night", m.night).f("u_cloud", m.cloud).f("u_size", m.size).f("u_ridge", m.ridge);
            self.b.full.draw();
            glEnable(GL_DEPTH_TEST);
            let p = self.uniforms(&self.b.scene, &vp, &svp);
            p.tex("u_shadow", 3, shadow.depth).f("u_stex", 1. / ss as f32 * (ss as f32 / 1536.)).i("u_ghost", 0);
            self.props(p, true);
            if let Some(l) = &self.land {
                l.draw();
            }
            let far = [15., 24., 34.][self.quality];
            for (i, (x, g)) in self.grass.iter().enumerate() {
                if (x - c.eye.x).abs() < far && (self.quality > 0 || i % 2 == 0) {
                    g.draw();
                }
            }
            // light is added like wet paint that lets the paper shine through
            glEnable(GL_BLEND);
            glBlendFunc(GL_ONE, GL_ONE_MINUS_SRC_COLOR);
            glColorMask(1, 1, 1, 0);
            depth_mask(false);
            if !self.ghosts.is_empty() {
                glDisable(GL_DEPTH_TEST);
                p.i("u_ghost", 1);
                for (n, i) in &self.ghosts {
                    let el = *n == "elephant";
                    p.i("u_skin", el as i32);
                    if el {
                        p.v4("u_bone", &pack(&[Mat4::IDENTITY; 6]));
                    }
                    self.mesh[*n].only(i);
                    self.mesh[*n].draw_one();
                }
                p.i("u_ghost", 0);
                glEnable(GL_DEPTH_TEST);
            }
            self.b.glow.on().m("u_vp", &vp).m("u_svp", &svp).tex("u_shadow", 3, shadow.depth);
            self.glow.flush();
            glDisable(GL_DEPTH_TEST);
            self.over.flush();
            glColorMask(1, 1, 1, 1);
            glDisable(GL_BLEND);
            r.on();
            self.b.rays.on().m("u_ivp", &ivp).m("u_svp", &svp).v3("u_eye", c.eye).v3("u_sun", m.sun).f("u_time", self.t).v4("u_mist", &m.mist).i("u_steps", [8, 14, 22][self.quality]);
            self.b.rays.tex("u_depth", 0, a.depth).tex("u_shadow", 3, shadow.depth);
            self.b.full.draw();
            out.on();
            self.b.comp.on().tex("u_tex", 0, a.tex).tex("u_depth", 1, a.depth).tex("u_rays", 2, r.tex).v2("u_px", [1. / w as f32, 1. / h as f32]).v3("u_sunc", m.sunc).f("u_grey", self.grey).f("u_ray", m.rays);
            self.b.comp.f("u_line", 1.7 * (h as f32 / 720.).max(0.6)).f("u_blur", c.blur * h as f32 / 720.).f("u_focus", c.focus).f("u_time", self.t);
            self.b.full.draw();
        }
        before.back();
    }
    pub fn right_up(&self) -> (Vec3, Vec3) {
        let f = (self.cam.at - self.cam.eye).normalize();
        let r = f.cross(Vec3::Y).normalize();
        (r, r.cross(f))
    }
}
pub fn model(name: &str) -> (Vec<Vert>, Vec<u32>) {
    let rd = |i: usize| u32::from_le_bytes(MODELS[i..i + 4].try_into().unwrap()) as usize;
    let mut at = 4;
    for _ in 0..rd(0) {
        let n = String::from_utf8_lossy(&MODELS[at..at + 16]).trim_end_matches('\0').to_string();
        let (nv, ni) = (rd(at + 16), rd(at + 20));
        at += 24;
        if n == name {
            let v = (0..nv).map(|i| unsafe { std::ptr::read_unaligned(MODELS[at + i * 24..].as_ptr() as *const Vert) }).collect();
            at += nv * 24;
            return (v, (0..ni).map(|i| u16::from_le_bytes([MODELS[at + i * 2], MODELS[at + i * 2 + 1]]) as u32).collect());
        }
        at += nv * 24 + ni * 2 + (ni % 2) * 2;
    }
    panic!("no model {name}")
}
