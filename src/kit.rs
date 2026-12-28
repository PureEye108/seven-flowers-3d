//! Shared cartoon kit: ink-outlined drawing, text, buttons, sound, saves, screens.
use crate::synth;
use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound};
use macroquad::prelude::*;
use std::collections::{BTreeMap, HashMap};

/// Small bridge to the web page (see web/play.js).
#[cfg(target_arch = "wasm32")]
mod web {
    #[no_mangle]
    pub extern "C" fn cart_crate_version() -> u32 {
        1
    }
    extern "C" {
        fn cart_load(p: *mut u8, max: u32) -> u32;
        fn cart_save(p: *const u8, n: u32);
        fn cart_ask(p: *const u8, n: u32, out: *mut u8, max: u32) -> i32;
        pub fn cart_vi() -> i32;
        pub fn cart_lang(vi: i32);
        pub fn cart_ready();
        pub fn cart_quit();
    }
    pub fn load() -> String {
        let mut b = vec![0u8; 8192];
        let n = unsafe { cart_load(b.as_mut_ptr(), 8192) } as usize;
        b.truncate(n);
        String::from_utf8(b).unwrap_or_default()
    }
    pub fn save(s: &str) {
        unsafe { cart_save(s.as_ptr(), s.len() as u32) }
    }
    pub fn ask(s: &str) -> Option<String> {
        let mut b = vec![0u8; 256];
        let n = unsafe { cart_ask(s.as_ptr(), s.len() as u32, b.as_mut_ptr(), 256) };
        if n < 0 {
            return None;
        }
        b.truncate(n as usize);
        String::from_utf8(b).ok()
    }
}
pub const WEB: bool = cfg!(target_arch = "wasm32");

pub const W: f32 = 1280.;
pub const H: f32 = 720.;
pub const INK: Color = Color::new(0.20, 0.13, 0.19, 1.);
pub const CREAM: Color = Color::new(1.0, 0.97, 0.89, 1.);
/// Outline thickness.
pub const OW: f32 = 2.3;
/// Paper edge round every cut-out figure.
pub const EDGE: Color = Color::new(1.0, 0.99, 0.96, 1.);
static SAT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// 0 = fresh colours, 1 = grey (a tired mind sees a grey world).
pub fn set_grey(v: f32) {
    SAT.store((v * 1000.) as u32, std::sync::atomic::Ordering::Relaxed);
}
/// Colour of the world, fading with the mind.
pub fn pal(h: u32) -> Color {
    grey(rgb(h))
}
pub fn grey(c: Color) -> Color {
    let g = SAT.load(std::sync::atomic::Ordering::Relaxed) as f32 / 1000.;
    let l = c.r * 0.35 + c.g * 0.5 + c.b * 0.15;
    mix(c, Color::new(l * 0.93, l * 0.94, l, c.a), g)
}

pub fn rgb(h: u32) -> Color {
    Color::new(((h >> 16) & 255) as f32 / 255., ((h >> 8) & 255) as f32 / 255., (h & 255) as f32 / 255., 1.)
}
pub fn al(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, c.a * a)
}
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0., 1.);
    Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, a.a + (b.a - a.a) * t)
}
pub fn dark(c: Color, t: f32) -> Color {
    mix(c, Color::new(INK.r, INK.g, INK.b, c.a), t)
}
pub fn ease_back(t: f32) -> f32 {
    let t = t.clamp(0., 1.) - 1.;
    1. + 2.7 * t * t * t + 1.7 * t * t
}
/// Stable pseudo-random number 0..1 for decoration.
pub fn h01(i: i32) -> f32 {
    let mut x = (i as u32).wrapping_mul(2654435761) ^ 0x9e3779b9;
    x ^= x >> 15;
    x = x.wrapping_mul(0x85ebca6b);
    x ^= x >> 13;
    (x % 10000) as f32 / 10000.
}

// ---------- raw shapes ----------
pub fn fill(pts: &[Vec2], c: Color) {
    let n = pts.len();
    if n < 3 {
        return;
    }
    let m = pts.iter().fold(Vec2::ZERO, |a, b| a + *b) / n as f32;
    for i in 0..n {
        draw_triangle(m, pts[i], pts[(i + 1) % n], c);
    }
}
pub fn ell(x: f32, y: f32, rx: f32, ry: f32, rot: f32, c: Color) {
    let n = ((rx.max(ry)).sqrt() * 5.).clamp(12., 72.) as usize;
    let (s, co) = rot.sin_cos();
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        let (px, py) = (a.cos() * rx, a.sin() * ry);
        v.push(vec2(x + px * co - py * s, y + px * s + py * co));
    }
    fill(&v, c);
}
pub fn stroke(pts: &[Vec2], r: f32, c: Color) {
    for (i, p) in pts.iter().enumerate() {
        ell(p.x, p.y, r, r, 0., c);
        if i > 0 {
            let q = pts[i - 1];
            draw_line(q.x, q.y, p.x, p.y, r * 2., c);
        }
    }
}
/// See-through line: no dots on the joints, so nothing overlaps.
pub fn ribbon(pts: &[Vec2], r0: f32, r1: f32, c: Color) {
    let n = pts.len();
    if n < 2 {
        return;
    }
    let side = |i: usize| {
        let d = (pts[(i + 1).min(n - 1)] - pts[i.saturating_sub(1)]).normalize_or_zero();
        let f = i as f32 / (n - 1) as f32;
        vec2(-d.y, d.x) * (r0 + (r1 - r0) * f)
    };
    for i in 1..n {
        let (a, b) = (side(i - 1), side(i));
        draw_triangle(pts[i - 1] + a, pts[i - 1] - a, pts[i] + b, c);
        draw_triangle(pts[i - 1] - a, pts[i] - b, pts[i] + b, c);
    }
}
pub fn rr_pts(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<Vec2> {
    let r = r.min(w / 2.).min(h / 2.).max(0.1);
    let mut v = vec![];
    for (cx, cy, a0) in [(x + w - r, y + r, -90f32), (x + w - r, y + h - r, 0.), (x + r, y + h - r, 90.), (x + r, y + r, 180.)] {
        for i in 0..=7 {
            let a = (a0 + i as f32 / 7. * 90.).to_radians();
            v.push(vec2(cx + a.cos() * r, cy + a.sin() * r));
        }
    }
    v
}
pub fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
    fill(&rr_pts(x, y, w, h, r), c);
}
/// Rounded box with ink outline.
pub fn obox(x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
    rrect(x - OW, y - OW, w + OW * 2., h + OW * 2., r + OW, INK);
    rrect(x, y, w, h, r, c);
}
pub fn vgrad(x: f32, y: f32, w: f32, h: f32, a: Color, b: Color) {
    let v = |x: f32, y: f32, c: Color| Vertex::new(x, y, 0., 0., 0., c);
    draw_mesh(&Mesh { vertices: vec![v(x, y, a), v(x + w, y, a), v(x + w, y + h, b), v(x, y + h, b)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
}
/// Soft round light: centre colour fading to nothing.
pub fn glow(x: f32, y: f32, rx: f32, ry: f32, c: Color) {
    let n = 36u16;
    let mut vs = vec![Vertex::new(x, y, 0., 0., 0., c)];
    let mut ix = vec![];
    for i in 0..n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        vs.push(Vertex::new(x + a.cos() * rx, y + a.sin() * ry, 0., 0., 0., al(c, 0.)));
        ix.extend([0, 1 + i, 1 + (i + 1) % n]);
    }
    draw_mesh(&Mesh { vertices: vs, indices: ix, texture: None });
}
pub fn star_pts(x: f32, y: f32, r: f32, rot: f32) -> Vec<Vec2> {
    (0..10)
        .map(|i| {
            let a = rot - 1.5708 + i as f32 * 0.62832;
            let q = if i % 2 == 0 { r } else { r * 0.5 };
            vec2(x + a.cos() * q, y + a.sin() * q)
        })
        .collect()
}
pub fn star(x: f32, y: f32, r: f32, rot: f32, on: bool) {
    let p = star_pts(x, y, r, rot);
    let mut q = p.clone();
    q.push(p[0]);
    stroke(&q, r * 0.17 + 1.5, INK);
    fill(&p, if on { rgb(0xffd23f) } else { rgb(0x8d8398) });
    if on {
        ell(x - r * 0.2, y - r * 0.22, r * 0.17, r * 0.1, -0.6, al(WHITE, 0.8));
    }
}

/// Draws a character twice: once in ink (bigger), once in colour, so all parts share one outline.
pub struct Pen {
    pub at: Vec2,
    pub sc: f32,
    pub fx: f32,
    pub rot: f32,
    pub sq: f32,
    ink: bool,
    pub ow: f32,
}
impl Pen {
    pub fn p(&self, x: f32, y: f32) -> Vec2 {
        let (x, y) = (x * self.fx * self.sc * (2. - self.sq), y * self.sc * self.sq);
        let (s, c) = self.rot.sin_cos();
        self.at + vec2(x * c - y * s, x * s + y * c)
    }
    fn e(&self) -> f32 {
        if self.ink { self.ow } else { 0. }
    }
    pub fn ell(&self, x: f32, y: f32, rx: f32, ry: f32, rot: f32, c: Color) {
        let q = self.p(x, y);
        let e = self.e();
        ell(q.x, q.y, rx * self.sc + e, ry * self.sc + e, rot * self.fx + self.rot, if self.ink { al(grey(EDGE), c.a) } else { grey(c) });
    }
    pub fn limb(&self, pts: &[(f32, f32)], r: f32, c: Color) {
        let v: Vec<_> = pts.iter().map(|a| self.p(a.0, a.1)).collect();
        stroke(&v, r * self.sc + self.e(), if self.ink { grey(EDGE) } else { grey(c) });
    }
    pub fn poly(&self, pts: &[(f32, f32)], c: Color) {
        let mut v: Vec<_> = pts.iter().map(|a| self.p(a.0, a.1)).collect();
        if self.ink {
            v.push(v[0]);
            stroke(&v, self.ow, grey(EDGE));
        } else {
            fill(&v, grey(c));
        }
    }
    // details: colour pass only
    pub fn d_ell(&self, x: f32, y: f32, rx: f32, ry: f32, rot: f32, c: Color) {
        if !self.ink {
            self.ell(x, y, rx, ry, rot, c);
        }
    }
    pub fn d_line(&self, pts: &[(f32, f32)], r: f32, c: Color) {
        if !self.ink {
            self.limb(pts, r, c);
        }
    }
    pub fn d_poly(&self, pts: &[(f32, f32)], c: Color) {
        if !self.ink {
            self.poly(pts, c);
        }
    }
    pub fn eye(&self, x: f32, y: f32, r: f32, shut: bool) {
        if shut {
            self.d_line(&[(x - r, y), (x, y + r * 0.6), (x + r, y)], 1.3, INK);
        } else {
            self.d_ell(x, y, r, r * 1.15, 0., INK);
            self.d_ell(x + r * 0.3, y - r * 0.4, r * 0.36, r * 0.36, 0., WHITE);
        }
    }
}
pub fn toon(at: Vec2, sc: f32, fx: f32, rot: f32, f: impl Fn(&Pen)) {
    toon_sq(at, sc, fx, rot, 1., f)
}
/// Same, with squash and stretch (sq below 1 = flatter and wider).
pub fn toon_sq(at: Vec2, sc: f32, fx: f32, rot: f32, sq: f32, f: impl Fn(&Pen)) {
    for ink in [true, false] {
        f(&Pen { at, sc, fx, rot, sq, ink, ow: OW * sc.clamp(0.55, 1.5) });
    }
}

static VI: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// is the game in Vietnamese right now
pub fn vi_now() -> bool {
    VI.load(std::sync::atomic::Ordering::Relaxed)
}
pub struct Part {
    pub p: Vec2,
    pub v: Vec2,
    pub life: f32,
    pub max: f32,
    pub r: f32,
    pub c: Color,
    pub g: f32,
    /// 0 dot, 1 star, 2 petal, 3 heart
    pub kind: u8,
}
pub struct Test {
    pub scene: i32,
    pub frames: u32,
    pub out: String,
}
/// A line of text that is written after the painting, so that it stays sharp.
struct Ink {
    s: String,
    p: Vec2,
    size: f32,
    c: Color,
    title: bool,
    cam: (f32, f32, f32),
}
pub struct K {
    rt: Option<RenderTarget>,
    /// a smaller finished painting, for slow computers and phones
    rt2: Option<RenderTarget>,
    /// how fine the painting is: 1, 0.7, 0.5
    q: f32,
    slow: (f32, f32),
    tried: Option<(f32, f32)>,
    settled: bool,
    /// a finger that has just touched one of the `pads` (round buttons), also while another finger walks
    pub tap: Option<Vec2>,
    finger: Option<u64>,
    pub pads: Vec<(Vec2, f32)>,
    /// somebody uses fingers, not a mouse
    pub fingers: bool,
    /// the walking thumb: where it came down, where it is
    pub stick: Option<(Vec2, Vec2)>,
    /// how far the other finger moved: turns the view
    pub swipe: Option<Vec2>,
    sw: Option<(u64, Vec2)>,
    st: Option<(u64, Vec2)>,
    /// a 3D picture fills the whole screen
    pub wide: bool,
    mat: Option<Material>,
    inks: std::cell::RefCell<Vec<Ink>>,
    cam: std::cell::Cell<(f32, f32, f32)>,
    off: Vec2,
    /// which part of the world the wash belongs to
    pub view: (f32, f32, f32),
    soft: HashMap<i32, f32>,
    font: Font,
    tfont: Font,
    loops: HashMap<&'static str, (Sound, f32)>,
    pub s: f32,
    pub m: Vec2,
    pub click: bool,
    pub held: bool,
    pub t: f32,
    pub dt: f32,
    snd: HashMap<&'static str, Sound>,
    music: Option<Sound>,
    pub sound_on: bool,
    /// the screen stands upright
    pub tall: bool,
    /// left, top, right and bottom edge of the picture
    pub box_: (f32, f32, f32, f32),
    /// chosen music and nature sound: 0 = the one of the land
    pub pick: [i32; 2],
    /// how loud: music, sounds, nature (0..5)
    pub loud: [i32; 3],
    /// the second string of the tanpura that plays now
    pub had: Option<char>,
    /// real recordings in the folder "flute music" beside the program (never part of the program itself)
    pub real: Vec<(String, std::path::PathBuf)>,
    /// which of them plays now
    pub plays: Option<usize>,
    pub vi: bool,
    save: BTreeMap<String, String>,
    file: Option<std::path::PathBuf>,
    pub test: Option<Test>,
    frame: u32,
    pub parts: Vec<Part>,
    trans: Option<(f32, i32, bool)>,
    pub shake: f32,
    pub ui_t: f32,
    full: bool,
    pub quit: bool,
}

/// recordings the player owns: folder "flute music" beside the program
fn real() -> Vec<(String, std::path::PathBuf)> {
    if WEB { return vec![]; }
    let dir = std::env::var("FLUTE").ok().map(std::path::PathBuf::from).or_else(|| std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("flute music"))));
    let mut l: Vec<_> = dir.and_then(|d| std::fs::read_dir(d).ok()).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().map(|e| e.eq_ignore_ascii_case("ogg")).unwrap_or(false)).map(|p| (p.file_stem().unwrap_or_default().to_string_lossy().trim_start_matches(|c: char| c.is_ascii_digit() || c == ' ').to_string(), p)).collect();
    l.sort_by(|a, b| a.1.cmp(&b.1));
    l
}
pub fn conf(title: &str, icon: Option<miniquad::conf::Icon>) -> Conf {
    let big = if std::env::var("CARTOON_BIG").is_ok() { 2 } else { 1 };
    // WIN=390x844: another shape of window, to look at the upright layout
    let win = std::env::var("WIN").ok().and_then(|w| { let (a, b) = w.split_once('x')?; Some((a.parse().ok()?, b.parse().ok()?)) }).unwrap_or((1280 * big, 720 * big));
    Conf { window_title: title.into(), window_width: win.0, window_height: win.1, high_dpi: true, sample_count: 4, icon, platform: miniquad::conf::Platform { webgl_version: miniquad::conf::WebGLVersion::WebGL2, ..Default::default() }, ..Default::default() }
}

impl K {
    pub async fn new(name: &str, music: fn() -> Vec<f32>) -> K {
        // CARTOON_TEST=scene,frames,file.png plays by itself and saves one picture (used to check the games)
        rand::srand(macroquad::miniquad::date::now() as u64);
        let test = std::env::var("CARTOON_TEST").ok().and_then(|v| {
            let p: Vec<_> = v.split(',').collect();
            Some(Test { scene: p.first()?.parse().ok()?, frames: p.get(1)?.parse().ok()?, out: p.get(2)?.to_string() })
        });
        let dir = std::env::var_os("APPDATA").map(std::path::PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".local/share")));
        let file = dir.map(|d| d.join("SevenFlowers")).filter(|_| test.is_none()).and_then(|d| {
            std::fs::create_dir_all(&d).ok()?;
            Some(d.join(format!("{name}.txt")))
        });
        let mut save = BTreeMap::new();
        #[cfg(target_arch = "wasm32")]
        let text = Some(web::load());
        #[cfg(not(target_arch = "wasm32"))]
        let text = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok());
        if let Some(s) = text {
            for l in s.lines() {
                if let Some((a, b)) = l.split_once('=') {
                    save.insert(a.to_string(), b.to_string());
                }
            }
        }
        let mut font = load_ttf_font_from_bytes(include_bytes!("../assets/text.ttf")).unwrap();
        font.set_filter(FilterMode::Linear);
        let mut tfont = load_ttf_font_from_bytes(include_bytes!("../assets/title.ttf")).unwrap();
        tfont.set_filter(FilterMode::Linear);
        let mut snd = HashMap::new();
        let mut mus = None;
        if test.is_none() {
            for (n, b) in synth::effects().into_iter().chain(synth::valley_effects()).map(|(n, b)| (n, synth::wav(&b))).chain(crate::music::footsteps().into_iter().map(|(n, b)| (n, crate::music::wav(&b, 1., 1.)))) {
                if let Ok(s) = load_sound_from_bytes(&b).await {
                    snd.insert(n, s);
                }
            }
            mus = load_sound_from_bytes(&synth::wav(&music())).await.ok();
        }
        // the web page knows the visitor's language; on a PC the first start is in Vietnamese
        #[cfg(target_arch = "wasm32")]
        let vi = unsafe { web::cart_vi() } != 0;
        #[cfg(not(target_arch = "wasm32"))]
        let vi = if test.is_some() { std::env::var("CARTOON_VI").is_ok() } else { save.get("lang").map(|s| s == "vi").unwrap_or(true) };
        let sound_on = save.get("sound").map(|s| s != "0").unwrap_or(true);
        if let Some(m) = &mus {
            play_sound(m, PlaySoundParams { looped: true, volume: if sound_on { 0.42 } else { 0. } });
        }
        let mat = load_material(
            ShaderSource::Glsl { vertex: crate::water::VERT, fragment: crate::water::FRAG },
            MaterialParams { uniforms: vec![UniformDesc::new("view", UniformType::Float4), UniformDesc::new("size", UniformType::Float4)], ..Default::default() },
        )
        .map_err(|e| eprintln!("no watercolour here: {e:?}"))
        .ok()
        .filter(|_| std::env::var("NO_WATERCOLOUR").is_err());
        let loud = ["music", "noise", "air"].map(|n| save.get(n).and_then(|s| s.parse().ok()).unwrap_or(4));
        let pick = ["tune", "nature"].map(|n| save.get(n).and_then(|s| s.parse().ok()).unwrap_or(0));
        K { pick, had: None, plays: None, real: real(), tall: false, box_: (0., 0., W, H), loud, rt2: None, q: 1., slow: (0., 0.), tried: None, settled: false, tap: None, finger: None, pads: vec![], fingers: false, stick: None, swipe: None, sw: None, st: None, wide: false, rt: None, mat, inks: Default::default(), cam: std::cell::Cell::new((1., 640., 360.)), off: Vec2::ZERO, view: (640., 360., 1.), soft: HashMap::new(), font, tfont, loops: HashMap::new(), s: 1., m: Vec2::ZERO, click: false, held: false, t: 0., dt: 0., snd, music: mus, sound_on, vi, save, file, test, frame: 0, parts: vec![], trans: None, shake: 0., ui_t: 0., full: false, quit: false }
    }
    /// The game is loaded: the web page takes its waiting picture away.
    pub fn ready(&self) {
        #[cfg(target_arch = "wasm32")]
        unsafe {
            web::cart_ready()
        };
    }
    /// The language was changed in the game: the web page follows.
    pub fn told(&self) {
        #[cfg(target_arch = "wasm32")]
        unsafe {
            web::cart_lang(self.vi as i32)
        };
    }
    pub fn tr<'a>(&self, en: &'a str, vi: &'a str) -> &'a str {
        if self.vi { vi } else { en }
    }
    pub fn get(&self, k: &str) -> Option<&String> {
        self.save.get(k)
    }
    pub fn num(&self, k: &str) -> i32 {
        self.get(k).and_then(|s| s.parse().ok()).unwrap_or(0)
    }
    pub fn set(&mut self, k: &str, v: impl ToString) {
        self.save.insert(k.into(), v.to_string().replace('\n', " "));
        let s: String = self.save.iter().map(|(a, b)| format!("{a}={b}\n")).collect();
        #[cfg(target_arch = "wasm32")]
        web::save(&s);
        if let Some(f) = &self.file {
            let _ = std::fs::write(f, s);
        }
    }
    /// Leaves the game: closes the program, or goes back to the website.
    pub fn leave(&mut self) {
        #[cfg(target_arch = "wasm32")]
        unsafe {
            web::cart_quit()
        };
        self.quit = !WEB;
    }
    /// Web only: a text box from the browser, so phones show their keyboard.
    #[allow(unused_variables)]
    pub fn ask(&self, old: &str) -> Option<String> {
        #[cfg(target_arch = "wasm32")]
        return web::ask(old);
        #[cfg(not(target_arch = "wasm32"))]
        None
    }
    /// what was written in the text box, once
    pub fn asked(&self) -> Option<String> {
        self.ask("\u{1}")
    }
    pub fn play(&self, n: &str) {
        self.play_v(n, 0.6)
    }
    pub fn play_v(&self, n: &str, v: f32) {
        if self.sound_on {
            if let Some(s) = self.snd.get(n) {
                play_sound(s, PlaySoundParams { looped: false, volume: v * self.loud[1] as f32 / 4. * 0.8 });
            }
        }
    }
    pub fn begin(&mut self) {
        self.dt = if self.test.is_some() { 1. / 60. } else { get_frame_time().min(0.05) };
        self.t += self.dt;
        self.ui_t += self.dt;
        self.shake = (self.shake - self.dt * 2.5).max(0.);
        let (sw, sh) = (screen_width(), screen_height());
        // an upright phone gets its own layout: 620 wide, as high as the screen; the middle stays at 640, 360
        self.tall = sw < sh * 0.85;
        self.s = if self.tall { sw / 620. } else { (sw / W).min(sh / H) }.max(0.05);
        self.box_ = if self.tall { (330., 360. - sh / self.s / 2., 950., 360. + sh / self.s / 2.) } else { (0., 0., W, H) };
        let q = self.shake * self.shake * 14.;
        let sh_off = vec2((self.t * 71.).sin(), (self.t * 57.).cos()) * q;
        self.off = sh_off;
        if self.mat.is_some() {
            // really slow for a while: a coarser painting, in the end none. If that does not help, the painting
            // was not the reason (a browser that shows only 30 pictures a second, a busy computer): back again.
            let ft = get_frame_time();
            if self.test.is_none() && self.t > 4. && ft < 0.5 && !self.settled {
                self.slow.0 += ft;
                self.slow.1 += 1.;
                if self.slow.0 > 2.5 {
                    let mean = self.slow.0 / self.slow.1;
                    self.slow = (0., 0.);
                    if let Some((q, was)) = self.tried.take().filter(|t| mean > t.1 * 0.85) {
                        let _ = was;
                        self.q = q;
                        self.settled = true;
                    } else if mean > 0.045 {
                        let q = if self.q > 0.9 { 0.7 } else if self.q > 0.6 { 0.5 } else if mean > 0.06 { 0. } else { self.q };
                        if q != self.q {
                            self.tried = Some((self.q, mean));
                            self.q = q;
                        }
                    }
                }
            }
            if self.q == 0. {
                self.rt = None;
                self.rt2 = None;
            }
        }
        if self.mat.is_some() && self.q > 0. {
            // as fine as the screen, but never more than a full HD picture
            let d = miniquad::window::dpi_scale();
            let d = d.min(1920. / sw.max(sh)).max(1.) * if let Ok(q) = std::env::var("FINE") { q.parse().unwrap_or(1.) } else { self.q };
            let (w, h) = ((sw * d).max(8.) as u32, (sh * d).max(8.) as u32);
            if (d - miniquad::window::dpi_scale()).abs() > 0.01 {
                let ok = self.rt2.as_ref().map(|r| r.texture.width() as u32 == w && r.texture.height() as u32 == h).unwrap_or(false);
                if !ok {
                    let r = render_target(w, h);
                    r.texture.set_filter(FilterMode::Linear);
                    self.rt2 = Some(r);
                }
            } else {
                self.rt2 = None;
            }
            let ok = self.rt.as_ref().map(|r| r.texture.width() as u32 == w && r.texture.height() as u32 == h).unwrap_or(false);
            if !ok {
                // an old browser has only the first WebGL: no smooth edges there
                let fine = !WEB || unsafe { get_internal_gl() }.quad_context.info().glsl_support.v300es;
                let r = render_target_ex(w, h, RenderTargetParams { sample_count: if fine { 4 } else { 1 }, depth: false });
                r.texture.set_filter(FilterMode::Linear);
                self.rt = Some(r);
            }
        }
        self.wide = false;
        VI.store(self.vi, std::sync::atomic::Ordering::Relaxed);
        self.inks.borrow_mut().clear();
        self.view = (W / 2., H / 2., 1.);
        self.look(1., W / 2., H / 2.);
        let (mx, my) = mouse_position();
        self.m = vec2((mx - sw / 2.) / self.s + W / 2., (my - sh / 2.) / self.s + H / 2.);
        let busy = self.trans.is_some();
        self.click = is_mouse_button_pressed(MouseButton::Left) && !busy;
        self.held = is_mouse_button_down(MouseButton::Left) && !busy;
        // fingers: one may walk while another one presses a round button
        self.tap = None;
        let d = miniquad::window::dpi_scale();
        let at = |p: Vec2| vec2((p.x / d - sw / 2.) / self.s + W / 2., (p.y / d - sh / 2.) / self.s + H / 2.);
        let all: Vec<Touch> = touches().into_iter().filter(|t| t.phase != TouchPhase::Ended && t.phase != TouchPhase::Cancelled).collect();
        self.stick = None;
        self.swipe = None;
        if !all.is_empty() {
            self.fingers = true;
        } else if is_mouse_button_pressed(MouseButton::Right) || is_key_pressed(KeyCode::W) || is_key_pressed(KeyCode::Up) {
            self.fingers = false;
        }
        if !self.pads.is_empty() {
            let pad = |p: Vec2| self.pads.iter().any(|b| b.0.distance(p) < b.1);
            if self.st.map(|f| all.iter().all(|t| t.id != f.0)).unwrap_or(false) { self.st = None; }
            if self.sw.map(|f| all.iter().all(|t| t.id != f.0)).unwrap_or(false) { self.sw = None; }
            for t in all.iter().filter(|t| t.phase == TouchPhase::Started) {
                let p = at(t.position);
                if pad(p) || p.y < self.box_.1 + if self.tall { 150. } else { 90. } { continue; }
                if p.x < W * 0.5 { if self.st.is_none() { self.st = Some((t.id, p)); } } else if self.sw.is_none() { self.sw = Some((t.id, p)); }
            }
            if let Some((id, from)) = self.st { if let Some(t) = all.iter().find(|t| t.id == id) { self.stick = Some((from, at(t.position))); } }
            if let Some((id, from)) = self.sw { if let Some(t) = all.iter().find(|t| t.id == id) { let p = at(t.position); self.swipe = Some(p - from); self.sw = Some((id, p)); } }
        } else {
            self.st = None;
            self.sw = None;
        }
        if !all.is_empty() && !self.pads.is_empty() {
            let pad = |p: Vec2| self.pads.iter().any(|b| b.0.distance(p) < b.1);
            if self.finger.map(|f| all.iter().all(|t| t.id != f)).unwrap_or(false) {
                self.finger = None;
            }
            if let Some(t) = all.iter().find(|t| t.phase == TouchPhase::Started && pad(at(t.position))) {
                self.tap = Some(at(t.position)).filter(|_| !busy);
            }
            let mut new = false;
            if self.finger.is_none() {
                if let Some(t) = all.iter().find(|t| t.phase == TouchPhase::Started && !pad(at(t.position))) {
                    self.finger = Some(t.id);
                    new = true;
                }
            }
            if let Some(t) = all.iter().find(|t| Some(t.id) == self.finger) {
                self.m = at(t.position);
                self.held = !busy;
                self.click = new && !busy;
            } else {
                // only buttons are touched: nobody walks
                self.m = vec2(-900., -900.);
                self.held = false;
                self.click = false;
            }
        } else {
            self.finger = None;
        }
        self.pads.clear();
        if !WEB && is_key_pressed(KeyCode::F11) {
            self.full = !self.full;
            set_fullscreen(self.full);
        }
        let dt = self.dt;
        for p in &mut self.parts {
            p.life -= dt;
            p.v.y += p.g * dt;
            p.v *= 1. - 1.2 * dt;
            p.p += p.v * dt;
        }
        self.parts.retain(|p| p.life > 0.);
    }
    pub fn burst(&mut self, p: Vec2, n: usize, c: Color, sp: f32, kind: u8) {
        for i in 0..n {
            let a = i as f32 / n as f32 * 6.283 + rand::gen_range(-0.3, 0.3);
            let l = rand::gen_range(0.4, 0.9);
            self.parts.push(Part { p, v: vec2(a.cos(), a.sin()) * sp * rand::gen_range(0.4, 1.), life: l, max: l, r: rand::gen_range(4., 9.), c, g: 120., kind });
        }
    }
    pub fn draw_parts(&self) {
        for p in &self.parts {
            let f = (p.life / p.max).min(1.);
            let r = p.r * f.sqrt();
            match p.kind {
                1 => star(p.p.x, p.p.y, r * 1.3, p.life * 4., true),
                2 => ell(p.p.x, p.p.y, r * 1.2, r * 0.6, p.life * 5., p.c),
                3 => heart(p.p.x, p.p.y, r * 1.3, p.c),
                _ => {
                    ell(p.p.x, p.p.y, r + 2., r + 2., 0., al(EDGE, p.c.a));
                    ell(p.p.x, p.p.y, r, r, 0., p.c)
                }
            }
        }
    }
    /// Close the iris, switch to `scene`, open again.
    pub fn go(&mut self, scene: i32) {
        if self.trans.is_none() {
            self.trans = Some((0., scene, false));
            self.play_v("whoosh", 0.35);
        }
    }
    pub fn busy(&self) -> bool {
        self.trans.is_some()
    }
    /// Finish the frame. Returns a scene number when it is time to switch.
    pub async fn end(&mut self) -> Option<i32> {
        let mut out = None;
        let mut clear = false;
        if let Some((t, sc, sw)) = &mut self.trans {
            *t += self.dt / 0.55;
            if *t >= 1. {
                if *sw {
                    clear = true;
                } else {
                    out = Some(*sc);
                    *t = 0.;
                    *sw = true;
                    self.ui_t = 0.;
                    self.parts.clear();
                }
            }
        }
        if clear {
            self.trans = None;
        }
        // bars outside the 16:9 picture
        for (x, y, w, h) in if self.wide { vec![] } else { vec![(-3000., -3000., 3000., 7000.), (W, -3000., 3000., 7000.), (-3000., -3000., 7000., 3000.), (-3000., H, 7000., 3000.)] } {
            draw_rectangle(x, y, w, h, rgb(0xfdf9f0));
        }
        let fade = self.fade_now();
        self.paint(fade);
        self.frame += 1;
        if self.test.is_some() {
            if let Ok(p) = std::env::var("FILM") {
                if self.frame % 2 == 0 && self.frame > 4 {
                    use std::io::Write;
                    let im = get_screen_data();
                    if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(p) {
                        let _ = f.write_all(&im.bytes);
                    }
                }
            }
        }
        if let Some(t) = &self.test {
            if self.frame == t.frames {
                let mut im = get_screen_data();
                im.bytes.chunks_mut(4).for_each(|p| p[3] = 255);
                im.export_png(&t.out);
                self.quit = true;
            }
        }
        next_frame().await;
        out
    }

    // ---------- text ----------
    pub fn tw(&self, s: &str, size: f32) -> f32 {
        let f = (size * self.s).max(4.) as u16;
        measure_text(s, Some(&self.font), f, size / f as f32).width
    }
    pub fn text(&self, s: &str, x: f32, y: f32, size: f32, c: Color) {
        self.ink(s, vec2(x, y + size * 0.32), size, c, false);
    }
    /// Centred text; y is the middle of the line.
    pub fn ctext(&self, s: &str, x: f32, y: f32, size: f32, c: Color) {
        self.text(s, x - self.tw(s, size) / 2., y, size, c);
    }
    pub fn otext(&self, s: &str, x: f32, y: f32, size: f32, c: Color) {
        let x = x - self.tw(s, size) / 2.;
        let o = (size * 0.075).max(2.5);
        for i in 0..12 {
            let a = i as f32 * 0.5236;
            self.text(s, x + a.cos() * o, y + a.sin() * o, size, INK);
        }
        self.text(s, x, y + o * 1.3, size, INK);
        self.text(s, x, y, size, c);
    }
    /// Bouncy title, each letter its own height.
    pub fn title(&self, s: &str, x: f32, y: f32, size: f32, cols: &[Color]) {
        let one: f32 = s.chars().map(|c| if c == ' ' { size * 0.26 } else { self.tw(&c.to_string(), size) + size * 0.05 }).sum();
        let size = size * (1130. / one).min(1.);
        let wd = |ch: char| if ch == ' ' { size * 0.26 } else { self.tw(&ch.to_string(), size) + size * 0.05 };
        let mut cx = x - s.chars().map(wd).sum::<f32>() / 2.;
        for (i, ch) in s.chars().enumerate() {
            let w = wd(ch);
            let pop = ease_back((self.ui_t * 2.2 - i as f32 * 0.09).clamp(0., 1.));
            let yy = y + (self.t * 2.2 + i as f32 * 0.6).sin() * 5. - (1. - pop) * 300.;
            self.otext(&ch.to_string(), cx + w / 2., yy, size, cols[i % cols.len()]);
            cx += w;
        }
    }
    pub fn button(&mut self, x: f32, y: f32, w: f32, h: f32, label: &str, c: Color) -> bool {
        let hot = (self.m.x - x).abs() < w / 2. && (self.m.y - y).abs() < h / 2. && !self.busy();
        let down = hot && self.held;
        let g = if hot { 3. } else { 0. };
        let dy = if down { 5. } else { 0. };
        let (l, t) = (x - w / 2. - g, y - h / 2. - g);
        let (w2, h2) = (w + g * 2., h + g * 2.);
        obox(l, t + 7., w2, h2, 20., dark(c, 0.35));
        obox(l, t + dy, w2, h2, 20., if hot { mix(c, WHITE, 0.18) } else { c });
        rrect(l + 12., t + dy + 6., w2 - 24., h2 * 0.16, 8., al(WHITE, 0.3));
        let mut sz = (h * 0.5).min(36.);
        let need = self.tw(label, sz);
        if need > w - 24. {
            sz *= (w - 24.) / need;
        }
        self.ctext(label, x, y + dy + 1., sz, INK);
        let hit = hot && self.click;
        if hit {
            self.play("click");
            self.click = false;
        }
        hit
    }
    /// Language + sound buttons, bottom right corner.
    pub fn corner(&mut self) {
        let l = if self.vi { "Tiếng Việt" } else { "English" };
        if self.button(W - 262., H - 44., 150., 48., l, rgb(0xbfe3ff)) {
            self.vi = !self.vi;
            self.set("lang", if self.vi { "vi" } else { "en" });
            #[cfg(target_arch = "wasm32")]
            unsafe {
                web::cart_lang(self.vi as i32)
            };
        }
        let on = self.sound_on;
        let lab = if on { self.tr("Sound on", "Có tiếng") } else { self.tr("Sound off", "Tắt tiếng") };
        if self.button(W - 98., H - 44., 150., 48., lab, if on { rgb(0xc9f2c0) } else { rgb(0xd5ccd8) }) {
            self.toggle_sound();
        }
    }
    /// A tune that always runs; its loudness is changed with `vol`.
    pub async fn add_loop(&mut self, n: &'static str, b: Vec<f32>) {
        if self.test.is_none() {
            if let Ok(s) = load_sound_from_bytes(&synth::wav(&b)).await {
                play_sound(&s, PlaySoundParams { looped: true, volume: 0. });
                if let Some((old, _)) = self.loops.get(n) {
                    stop_sound(old);
                }
                self.loops.insert(n, (s, 0.));
            }
        }
    }
    /// the instruments and the sounds of a place; all begin in the same moment
    pub async fn band(&mut self, n: usize) {
        if self.test.is_some() {
            return;
        }
        let mut l: Vec<(&'static str, Vec<u8>)> = vec![];
        let r = self.real.len();
        let rec = if r > 0 && self.pick[0] == 0 { Some(n.min(7) % r) } else if self.pick[0] >= 10 && r > 0 { Some((self.pick[0] as usize - 10).min(r - 1)) } else { None };
        let same = rec.is_some() && rec == self.plays;
        // 0 = a flute raga for each land, 1 to 8 = this raga everywhere, 9 = the little songs of the lands
        let p = self.pick[0];
        let which = if p > 0 { p as usize - 1 } else { n.min(7) };
        let stems = if rec.is_some() { vec![] } else if p == 9 { crate::music::stems(n.min(7)) } else { crate::raga::stems(which, self.had) };
        self.had = if p == 9 || rec.is_some() { None } else { Some(crate::raga::RAGAS[which.min(7)].fifth) };
        let air = if self.pick[1] > 0 { self.pick[1] as usize } else { n }.min(7);
        for (i, s) in stems.into_iter().enumerate().filter(|s| !s.1.is_empty()) {
            l.push((["m0", "m1", "m2", "m3", "m4"][i], crate::music::wav(&s, 1., 1.)));
        }
        if air > 0 {
            l.push(("place", crate::music::wav(&crate::music::place(air), 1., 1.)));
        }
        if n > 0 {
            let s = crate::music::spot(n);
            l.push(("spot_l", crate::music::wav(&s, 1., 0.)));
            l.push(("spot_r", crate::music::wav(&s, 0., 1.)));
        }
        if let Some(i) = rec.filter(|_| !same) {
            if let Ok(b) = std::fs::read(&self.real[i].1) { l.push(("m1", b)); }
        }
        self.plays = rec;
        let mut new = vec![];
        for (n, b) in l {
            if let Ok(s) = load_sound_from_bytes(&b).await {
                new.push((n, s));
            }
        }
        let mut was = HashMap::new();
        for n in ["m0", "m1", "m2", "m3", "m4", "place", "spot_l", "spot_r"] {
            // the same recording, or a tanpura that fits, simply goes on
            if n == "m1" && same { continue; }
            if ((n == "m0" || n == "m2") && self.had.is_some()) && !new.iter().any(|(q, _)| *q == n) { continue; }
            if let Some((old, v)) = self.loops.remove(n) {
                stop_sound(&old);
                was.insert(n, v);
            }
        }
        for (n, s) in new {
            play_sound(&s, PlaySoundParams { looped: true, volume: 0. });
            self.loops.insert(n, (s, was.get(n).copied().unwrap_or(0.) * 0.3));
        }
    }
    pub async fn add_wav(&mut self, n: &'static str, b: Vec<u8>) {
        if self.test.is_none() {
            if let Ok(s) = load_sound_from_bytes(&b).await {
                play_sound(&s, PlaySoundParams { looped: true, volume: 0. });
                self.loops.insert(n, (s, 0.));
            }
        }
    }
    pub fn vol(&mut self, n: &str, v: f32) {
        let on = self.sound_on as i32 as f32;
        let mus = n.starts_with('m') || n == "flute";
        let k = (self.dt * if mus { 0.85 } else { 2.2 }).min(1.);
        let v = v * self.loud[if mus { 0 } else if n == "buzz" { 1 } else { 2 }] as f32 / 4.;
        if let Some((s, a)) = self.loops.get_mut(n) {
            *a += (v * on - *a) * k;
            set_sound_volume(s, a.max(0.));
        }
    }
    pub fn ttw(&self, s: &str, size: f32) -> f32 {
        let f = (size * self.s).max(4.) as u16;
        measure_text(s, Some(&self.tfont), f, size / f as f32).width
    }
    /// Title letters, centred.
    pub fn ttext(&self, s: &str, x: f32, y: f32, size: f32, c: Color) {
        self.ink(s, vec2(x - self.ttw(s, size) / 2., y + size * 0.3), size, c, true);
    }
    pub fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        self.set("sound", self.sound_on as i32);
        if let Some(m) = &self.music {
            set_sound_volume(m, if self.sound_on { 0.42 } else { 0. });
        }
    }
    /// Level picker. Stars are saved as "s<level>"; a level opens when the one before has a star.
    pub fn level_grid(&mut self, n: usize, cols: usize, y0: f32, c: Color) -> Option<usize> {
        let mut out = None;
        let (cw, ch) = (124., 116.);
        for i in 0..n {
            let row = i / cols;
            let inrow = cols.min(n - row * cols);
            let x = W / 2. + ((i % cols) as f32 - (inrow as f32 - 1.) / 2.) * (cw + 26.);
            let y = y0 + row as f32 * (ch + 24.);
            let st = self.num(&format!("s{i}"));
            let open = i == 0 || self.num(&format!("s{}", i - 1)) > 0;
            let pop = ease_back((self.ui_t * 2.5 - i as f32 * 0.05).clamp(0.01, 1.));
            let hot = open && (self.m.x - x).abs() < cw / 2. && (self.m.y - y).abs() < ch / 2. && !self.busy();
            let g = pop * if hot { 1.07 } else { 1. };
            let (w, h) = (cw * g, ch * g);
            let col = if !open { rgb(0x9b93a8) } else if st > 0 { c } else { CREAM };
            obox(x - w / 2., y - h / 2. + 6., w, h, 22., dark(col, 0.35));
            obox(x - w / 2., y - h / 2., w, h, 22., col);
            if open {
                self.ctext(&format!("{}", i + 1), x, y - 16., 52. * g, INK);
                for s in 0..3 {
                    star(x + (s as f32 - 1.) * 34., y + 34., 13., 0., (s as i32) < st);
                }
            } else {
                toon(vec2(x, y), 1., 1., 0., |p| {
                    p.limb(&[(-11., -4.), (-11., -16.), (-5., -23.), (5., -23.), (11., -16.), (11., -4.)], 3., rgb(0xcfc7da));
                    p.poly(&[(-20., -6.), (20., -6.), (20., 22.), (-20., 22.)], rgb(0xe8c268));
                    p.d_ell(0., 6., 5., 5., 0., INK);
                });
            }
            if hot && self.click {
                self.click = false;
                self.play("click");
                out = Some(i);
            }
        }
        out
    }
    pub fn panel(&self, w: f32, h: f32) {
        draw_rectangle(0., 0., W, H, Color::new(0.1, 0.06, 0.12, 0.5));
        let g = ease_back((self.ui_t * 3.).clamp(0.05, 1.));
        let (w, h) = (w * g, h * g);
        obox(W / 2. - w / 2., H / 2. - h / 2. + 9., w, h, 36., rgb(0xc9a98a));
        obox(W / 2. - w / 2., H / 2. - h / 2., w, h, 36., CREAM);
    }
    /// Pause panel: 1 continue, 2 restart, 3 level list
    pub fn pause_panel(&mut self) -> i32 {
        self.panel(460., 430.);
        self.ctext(self.tr("Paused", "Tạm dừng"), W / 2., 205., 54., INK);
        let mut r = 0;
        let l = self.tr("Continue", "Chơi tiếp");
        if self.button(W / 2., 300., 300., 66., l, rgb(0x9be08a)) {
            r = 1
        }
        let l = self.tr("Start again", "Chơi lại màn này");
        if self.button(W / 2., 388., 300., 66., l, rgb(0xffd166)) {
            r = 2
        }
        let l = self.tr("Level list", "Danh sách màn");
        if self.button(W / 2., 476., 300., 66., l, rgb(0x9ad4ff)) {
            r = 3
        }
        r
    }
    /// Win panel: 1 next, 2 again, 3 list
    pub fn win_panel(&mut self, head: &str, stars: i32, lines: &[String], last: bool) -> i32 {
        self.panel(620., 470.);
        let mut sz = 50.;
        if self.tw(head, sz) > 560. {
            sz *= 560. / self.tw(head, sz);
        }
        self.ctext(head, W / 2., 182., sz, INK);
        for i in 0..3 {
            let on = i < stars;
            let q = (self.ui_t * 2.4 - 0.5 - i as f32 * 0.45).clamp(0., 1.);
            let x = W / 2. + (i as f32 - 1.) * 120.;
            let y = 285. - if i == 1 { 16. } else { 0. };
            star(x, y, 46., 0., false);
            if on && q > 0. {
                star(x, y, 46. * ease_back(q), (1. - q) * 2., true);
            }
        }
        for (i, l) in lines.iter().enumerate() {
            self.ctext(l, W / 2., 372. + i as f32 * 34., 27., rgb(0x6b5563));
        }
        let mut r = 0;
        let l = self.tr("List", "Danh sách");
        if self.button(W / 2. - 190., 512., 160., 64., l, rgb(0x9ad4ff)) {
            r = 3
        }
        let l = self.tr("Again", "Chơi lại");
        if self.button(W / 2., 512., 160., 64., l, rgb(0xffd166)) {
            r = 2
        }
        let l = if last { self.tr("The end!", "Kết thúc!") } else { self.tr("Next", "Tiếp") };
        if self.button(W / 2. + 190., 512., 160., 64., l, rgb(0x9be08a)) || is_key_pressed(KeyCode::Enter) {
            r = 1
        }
        r
    }
    /// Zoomed view for the game world: `z` times bigger, with (cx, cy) in the middle of the screen.
    pub fn zoom(&self, z: f32, cx: f32, cy: f32) {
        self.look(z, cx, cy);
    }
    fn look(&self, z: f32, cx: f32, cy: f32) {
        self.cam.set((z, cx, cy));
        set_camera(&self.lens(z, cx, cy, self.rt.clone()));
    }
    fn lens(&self, z: f32, cx: f32, cy: f32, rt: Option<RenderTarget>) -> Camera2D {
        Camera2D { target: vec2(cx, cy) + self.off / z, zoom: vec2(2. * self.s * z / screen_width(), 2. * self.s * z / screen_height()), render_target: rt, ..Default::default() }
    }
    /// Words that were written so far disappear (something is laid over them).
    pub fn wipe(&self) {
        self.inks.borrow_mut().clear();
    }
    /// A value that glides to its goal: for buttons and gauges.
    pub fn glide(&mut self, id: i32, goal: f32, speed: f32) -> f32 {
        let dt = self.dt;
        let v = self.soft.entry(id).or_insert(goal);
        *v += (goal - *v) * (1. - (-speed * dt).exp());
        *v
    }
    /// Paints the picture and writes the words on it. `fade` 0..1 = back to white paper.
    fn paint(&mut self, fade: f32) {
        let (sw, sh) = (screen_width(), screen_height());
        if let (Some(rt), Some(m)) = (&self.rt, &self.mat) {
            let over = Camera2D { target: vec2(sw / 2., sh / 2.), zoom: vec2(2. / sw, 2. / sh), render_target: self.rt2.clone(), ..Default::default() };
            if self.rt2.is_some() { set_camera(&over) } else { set_default_camera() }
            clear_background(rgb(0xfdf9f0));
            m.set_uniform("view", (self.view.0, self.view.1, self.view.2, fade));
            m.set_uniform("size", (sw, sh, self.s, self.wide as i32 as f32));
            gl_use_material(m);
            draw_texture_ex(&rt.texture, 0., 0., WHITE, DrawTextureParams { dest_size: Some(vec2(sw, sh)), ..Default::default() });
            gl_use_default_material();
            if let Some(r) = &self.rt2 {
                set_default_camera();
                draw_texture_ex(&r.texture, 0., 0., WHITE, DrawTextureParams { dest_size: Some(vec2(sw, sh)), ..Default::default() });
            }
            let mut last = (0., 0., 0.);
            for i in self.inks.borrow().iter() {
                if i.cam != last {
                    last = i.cam;
                    set_camera(&self.lens(last.0, last.1, last.2, None));
                }
                self.write(&i.s, i.p, i.size, al(i.c, (1. - fade * 1.6).max(0.)), i.title);
            }
            set_camera(&self.lens(1., W / 2., H / 2., None));
        } else if fade > 0. {
            draw_rectangle(-3000., -3000., 9000., 9000., al(rgb(0xfdf9f0), fade));
        }
    }
    fn write(&self, s: &str, p: Vec2, size: f32, c: Color, title: bool) {
        let f = (size * self.s).max(4.) as u16;
        draw_text_ex(s, p.x, p.y, TextParams { font: Some(if title { &self.tfont } else { &self.font }), font_size: f, font_scale: size / f as f32, color: c, ..Default::default() });
    }
    fn ink(&self, s: &str, p: Vec2, size: f32, c: Color, title: bool) {
        if self.rt.is_some() {
            self.inks.borrow_mut().push(Ink { s: s.into(), p, size, c, title, cam: self.cam.get() });
        } else {
            self.write(s, p, size, c, title);
        }
    }
    pub fn painting(&self) -> bool {
        self.rt.is_some()
    }
    pub fn fade_now(&self) -> f32 {
        self.trans.map(|(t, _, sw)| { let f = if sw { 1. - t } else { t }.clamp(0., 1.); f * f * (3. - 2. * f) }).unwrap_or(0.)
    }
    /// Back to the normal view for buttons and text.
    pub fn ui(&self) {
        self.zoom(1., W / 2., H / 2.);
    }
    /// Splits a text into lines that fit `maxw`.
    pub fn wrap(&self, s: &str, size: f32, maxw: f32) -> Vec<String> {
        let mut out = vec![String::new()];
        for w in s.split(' ') {
            let cur = out.last_mut().unwrap();
            let t = if cur.is_empty() { w.to_string() } else { format!("{cur} {w}") };
            if self.tw(&t, size) > maxw && !cur.is_empty() {
                out.push(w.to_string());
            } else {
                *cur = t;
            }
        }
        out
    }
    /// Story card between chapters. True when the player wants to go on.
    pub fn story(&mut self, title: &str, lines: &[&str]) -> bool {
        self.panel(940., 500.);
        self.ctext(title, W / 2., 158., 42., INK);
        let mut y = 222.;
        for l in lines {
            let talk = l.contains(": ");
            for (i, w) in self.wrap(l, 25., 800.).iter().enumerate() {
                self.text(w, 240. + if i > 0 && talk { 26. } else { 0. }, y, 25., if talk { INK } else { rgb(0x7a5c66) });
                y += 31.;
            }
            y += 9.;
        }
        let l = self.tr("Let's go", "Đi thôi");
        self.button(W / 2., 560., 240., 60., l, rgb(0x9be08a)) || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)
    }
    /// A button that is true for as long as it is held down.
    pub fn hold(&mut self, x: f32, y: f32, w: f32, h: f32, label: &str, c: Color) -> bool {
        let hot = (self.m.x - x).abs() < w / 2. && (self.m.y - y).abs() < h / 2. && !self.busy();
        let down = hot && self.held;
        obox(x - w / 2., y - h / 2. + 6., w, h, 18., dark(c, 0.35));
        obox(x - w / 2., y - h / 2. + if down { 5. } else { 0. }, w, h, 18., if hot { mix(c, WHITE, 0.2) } else { c });
        self.ctext(label, x, y + if down { 6. } else { 1. }, h * 0.5, INK);
        if hot {
            self.click = false;
        }
        down
    }
    /// Small text strip at the bottom of the screen.
    pub fn tip(&self, s: &str) {
        if !s.is_empty() {
            let w = self.tw(s, 25.) + 44.;
            rrect(W / 2. - w / 2., H - 47., w, 40., 18., al(INK, 0.82));
            self.ctext(s, W / 2., H - 27., 25., CREAM);
        }
    }
    pub fn pause_button(&mut self) -> bool {
        let r = self.button(W - 44., 40., 54., 50., "", CREAM);
        rrect(W - 55., 28., 8., 24., 3., INK);
        rrect(W - 41., 28., 8., 24., 3., INK);
        r || is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P)
    }
    /// Speech bubble with its tail pointing down at (x, y).
    pub fn bubble(&self, s: &str, x: f32, y: f32, size: f32, c: Color) {
        let w = self.tw(s, size) + 32.;
        let h = size * 1.35;
        let by = (y - h - 16.).max(8.);
        let bx = (x - w / 2.).clamp(if by < 100. { 178. } else { 12. }, W - w - if by < 80. { 84. } else { 12. });
        let tail = [vec2(x - 10., by + h - 2.), vec2(x + 10., by + h - 2.), vec2(x, y)];
        stroke(&[tail[0], tail[2], tail[1]], OW, INK);
        obox(bx, by, w, h, h / 2.2, c);
        fill(&tail, c);
        self.ctext(s, bx + w / 2., by + h / 2. + 1., size, INK);
    }
}
pub fn heart(x: f32, y: f32, r: f32, c: Color) {
    let pts: Vec<Vec2> = (0..24)
        .map(|i| {
            let a = i as f32 / 24. * 6.2832;
            let s = a.sin();
            vec2(x + r * 1.05 * s * s * s, y - r * (0.85 * a.cos() - 0.33 * (2. * a).cos() - 0.13 * (3. * a).cos()))
        })
        .collect();
    let mut q = pts.clone();
    q.push(pts[0]);
    stroke(&q, 2.2, INK);
    fill(&pts, c);
}
/// Confetti for wins.
pub fn confetti(k: &mut K) {
    for i in 0..70 {
        let l = rand::gen_range(1.4, 2.6);
        let c = [rgb(0xff6b6b), rgb(0xffd23f), rgb(0x6bcb77), rgb(0x4d96ff), rgb(0xff9ff3)][i % 5];
        k.parts.push(Part { p: vec2(rand::gen_range(0., W), rand::gen_range(-160., -10.)), v: vec2(rand::gen_range(-60., 60.), rand::gen_range(120., 320.)), life: l, max: l, r: rand::gen_range(6., 11.), c, g: 60., kind: 2 });
    }
}
