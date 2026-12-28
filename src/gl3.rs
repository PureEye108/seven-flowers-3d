//! A small 3D painter on top of the same graphics card context that macroquad uses.
use macroquad::miniquad::gl::*;
use macroquad::prelude::{Mat4, Quat, Vec3};
use std::ffi::CString;

pub const HEAD: &str = if cfg!(any(target_arch = "wasm32", target_os = "android", target_os = "ios")) { "#version 300 es\nprecision highp float;\nprecision highp int;\nprecision highp sampler2DShadow;\n" } else { "#version 330\n" };

pub struct Prog {
    pub id: GLuint,
    loc: std::cell::RefCell<std::collections::HashMap<&'static str, GLint>>,
}
unsafe fn compile(kind: GLenum, src: &str) -> GLuint {
    let s = glCreateShader(kind);
    let c = CString::new(src).unwrap();
    let p = [c.as_ptr()];
    glShaderSource(s, 1, p.as_ptr() as _, std::ptr::null());
    glCompileShader(s);
    let mut ok = 0;
    glGetShaderiv(s, GL_COMPILE_STATUS, &mut ok);
    if ok == 0 {
        let mut n = 0;
        glGetShaderiv(s, GL_INFO_LOG_LENGTH, &mut n);
        let mut b = vec![0u8; n.max(1) as usize + 1];
        glGetShaderInfoLog(s, n, &mut n, b.as_mut_ptr() as _);
        panic!("shader: {}", String::from_utf8_lossy(&b));
    }
    s
}
pub const ATTR: [&str; 8] = ["a_pos", "a_nor", "a_col", "a_bone", "i0", "i1", "i2", "i3"];
impl Prog {
    pub fn new(v: &str, f: &str) -> Prog {
        unsafe {
            let id = glCreateProgram();
            // fixed places for the attributes, written into the text (works everywhere)
            let v = format!("{HEAD}{v}");
            let f = format!("{HEAD}{f}");
            let (a, b) = (compile(GL_VERTEX_SHADER, &v), compile(GL_FRAGMENT_SHADER, &f));
            glAttachShader(id, a);
            glAttachShader(id, b);
            glLinkProgram(id);
            let mut ok = 0;
            glGetProgramiv(id, GL_LINK_STATUS, &mut ok);
            if ok == 0 {
                let mut n = 0;
                let mut b = vec![0u8; 2000];
                glGetProgramInfoLog(id, 1999, &mut n, b.as_mut_ptr() as _);
                panic!("link: {}", String::from_utf8_lossy(&b));
            }
            Prog { id, loc: Default::default() }
        }
    }
    pub fn on(&self) -> &Prog {
        unsafe { glUseProgram(self.id) };
        self
    }
    fn at(&self, n: &'static str) -> GLint {
        *self.loc.borrow_mut().entry(n).or_insert_with(|| {
            let c = CString::new(n).unwrap();
            unsafe { glGetUniformLocation(self.id, c.as_ptr() as _) }
        })
    }
    pub fn f(&self, n: &'static str, v: f32) -> &Prog {
        let l = self.at(n);
        if l >= 0 { unsafe { glUniform1f(l, v) } }
        self
    }
    pub fn i(&self, n: &'static str, v: i32) -> &Prog {
        let l = self.at(n);
        if l >= 0 { unsafe { glUniform1i(l, v) } }
        self
    }
    pub fn v2(&self, n: &'static str, v: [f32; 2]) -> &Prog {
        let l = self.at(n);
        if l >= 0 { unsafe { glUniform2fv(l, 1, v.as_ptr()) } }
        self
    }
    pub fn v3(&self, n: &'static str, v: impl Into<[f32; 3]>) -> &Prog {
        let l = self.at(n);
        let v: [f32; 3] = v.into();
        if l >= 0 { unsafe { glUniform3fv(l, 1, v.as_ptr()) } }
        self
    }
    pub fn v4(&self, n: &'static str, v: &[f32]) -> &Prog {
        let l = self.at(n);
        if l >= 0 { unsafe { glUniform4fv(l, v.len() as i32 / 4, v.as_ptr()) } }
        self
    }
    pub fn m(&self, n: &'static str, v: &Mat4) -> &Prog {
        let l = self.at(n);
        let a = v.to_cols_array();
        if l >= 0 { unsafe { glUniformMatrix4fv(l, 1, 0, a.as_ptr()) } }
        self
    }
    pub fn tex(&self, n: &'static str, slot: u32, t: GLuint) -> &Prog {
        unsafe {
            glActiveTexture(GL_TEXTURE0 + slot);
            glBindTexture(GL_TEXTURE_2D, t);
        }
        self.i(n, slot as i32)
    }
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Vert {
    pub p: [f32; 3],
    /// normal and sway
    pub n: [i8; 4],
    /// colour and shade in the hollows
    pub c: [u8; 4],
    /// two bones, weight of the first, kind of stuff
    pub b: [u8; 4],
}
/// one copy of a thing: place+size, turn, tint+own light, more
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Inst {
    pub at: [f32; 4],
    pub q: [f32; 4],
    pub tint: [f32; 4],
    /// stretch in height, thin edge of light, dissolve, extra
    pub x: [f32; 4],
}
impl Inst {
    pub fn new(p: Vec3, s: f32) -> Inst {
        Inst { at: [p.x, p.y, p.z, s], q: [0., 0., 0., 1.], tint: [1., 1., 1., 0.], x: [1., 0., 1., 0.] }
    }
    pub fn turn(mut self, a: f32) -> Inst {
        self.q = Quat::from_rotation_y(a).into();
        self
    }
    pub fn rot(mut self, q: Quat) -> Inst {
        self.q = q.into();
        self
    }
    pub fn col(mut self, h: u32) -> Inst {
        self.tint = [((h >> 16) & 255) as f32 / 255., ((h >> 8) & 255) as f32 / 255., (h & 255) as f32 / 255., self.tint[3]];
        self
    }
    pub fn lit(mut self, v: f32) -> Inst {
        self.tint[3] = v;
        self
    }
    pub fn tall(mut self, v: f32) -> Inst {
        self.x[0] = v;
        self
    }
    /// the thin light edge around living figures
    pub fn edge(mut self) -> Inst {
        self.x[1] = 1.;
        self
    }
    /// 1 = all there, 0 = gone
    pub fn show(mut self, v: f32) -> Inst {
        self.x[2] = v;
        self
    }
    pub fn extra(mut self, v: f32) -> Inst {
        self.x[3] = v;
        self
    }
}
pub struct Mesh {
    vao: GLuint,
    ib: GLuint,
    inst: GLuint,
    pub n: i32,
    big: bool,
    pub count: i32,
}
unsafe fn buf(kind: GLenum, bytes: *const u8, n: usize, usage: GLenum) -> GLuint {
    let mut b = 0;
    glGenBuffers(1, &mut b);
    glBindBuffer(kind, b);
    glBufferData(kind, n as _, bytes as _, usage);
    b
}
impl Mesh {
    pub fn new(v: &[Vert], ix: &[u32]) -> Mesh {
        unsafe {
            let mut vao = 0;
            glGenVertexArrays(1, &mut vao);
            glBindVertexArray(vao);
            buf(GL_ARRAY_BUFFER, v.as_ptr() as _, std::mem::size_of_val(v), GL_STATIC_DRAW);
            let s = std::mem::size_of::<Vert>() as i32;
            glVertexAttribPointer(0, 3, GL_FLOAT, 0, s, std::ptr::null());
            glVertexAttribPointer(1, 4, GL_BYTE, 1, s, 12 as _);
            glVertexAttribPointer(2, 4, GL_UNSIGNED_BYTE, 1, s, 16 as _);
            glVertexAttribPointer(3, 4, GL_UNSIGNED_BYTE, 0, s, 20 as _);
            let big = v.len() > 65535;
            let ib = if big { buf(GL_ELEMENT_ARRAY_BUFFER, ix.as_ptr() as _, ix.len() * 4, GL_STATIC_DRAW) } else {
                let q: Vec<u16> = ix.iter().map(|i| *i as u16).collect();
                buf(GL_ELEMENT_ARRAY_BUFFER, q.as_ptr() as _, q.len() * 2, GL_STATIC_DRAW)
            };
            let one = Inst::new(Vec3::ZERO, 1.);
            let inst = buf(GL_ARRAY_BUFFER, &one as *const Inst as _, 64, GL_DYNAMIC_DRAW);
            for i in 0..4 {
                glVertexAttribPointer(4 + i, 4, GL_FLOAT, 0, 64, (i as usize * 16) as _);
                glVertexAttribDivisor(4 + i, 1);
            }
            for i in 0..8 {
                glEnableVertexAttribArray(i);
            }
            Mesh { vao, ib, inst, n: ix.len() as i32, big, count: 1 }
        }
    }
    pub fn put(&mut self, v: &[Inst], stay: bool) {
        unsafe {
            glBindVertexArray(self.vao);
            glBindBuffer(GL_ARRAY_BUFFER, self.inst);
            glBufferData(GL_ARRAY_BUFFER, std::mem::size_of_val(v) as _, v.as_ptr() as _, if stay { GL_STATIC_DRAW } else { GL_DYNAMIC_DRAW });
        }
        self.count = v.len() as i32;
    }
    /// draw() will show exactly this one
    pub fn only(&self, i: &Inst) {
        unsafe {
            glBindVertexArray(self.vao);
            glBindBuffer(GL_ARRAY_BUFFER, self.inst);
            glBufferData(GL_ARRAY_BUFFER, 64, i as *const Inst as _, GL_DYNAMIC_DRAW);
        }
    }
    pub fn draw_one(&self) {
        unsafe {
            glBindVertexArray(self.vao);
            glBindBuffer(GL_ELEMENT_ARRAY_BUFFER, self.ib);
            glDrawElementsInstanced(GL_TRIANGLES, self.n, if self.big { GL_UNSIGNED_INT } else { GL_UNSIGNED_SHORT }, std::ptr::null(), 1);
        }
    }
    pub fn draw(&self) {
        if self.count == 0 {
            return;
        }
        unsafe {
            glBindVertexArray(self.vao);
            glBindBuffer(GL_ELEMENT_ARRAY_BUFFER, self.ib);
            glDrawElementsInstanced(GL_TRIANGLES, self.n, if self.big { GL_UNSIGNED_INT } else { GL_UNSIGNED_SHORT }, std::ptr::null(), self.count);
        }
    }
    /// the same shape once more, with its own list of copies
    pub fn free(self) {
        unsafe {
            glDeleteBuffers(1, &self.inst);
            glDeleteBuffers(1, &self.ib);
        }
    }
}
/// soft lights, dust, ribbons: made new for every picture
pub struct Glow {
    vao: GLuint,
    vb: GLuint,
    pub v: Vec<[f32; 9]>,
}
impl Glow {
    pub fn new() -> Glow {
        unsafe {
            let mut vao = 0;
            glGenVertexArrays(1, &mut vao);
            glBindVertexArray(vao);
            let vb = buf(GL_ARRAY_BUFFER, std::ptr::null(), 0, GL_DYNAMIC_DRAW);
            glVertexAttribPointer(0, 3, GL_FLOAT, 0, 36, std::ptr::null());
            glVertexAttribPointer(1, 2, GL_FLOAT, 0, 36, 12 as _);
            glVertexAttribPointer(2, 4, GL_FLOAT, 0, 36, 20 as _);
            for i in 0..3 {
                glEnableVertexAttribArray(i);
            }
            Glow { vao, vb, v: vec![] }
        }
    }
    pub fn dot(&mut self, p: Vec3, r: f32, right: Vec3, up: Vec3, c: [f32; 4]) {
        let q = |x: f32, y: f32| { let w = p + right * (x * r) + up * (y * r); [w.x, w.y, w.z, x, y, c[0], c[1], c[2], c[3]] };
        let (a, b, d, e) = (q(-1., -1.), q(1., -1.), q(1., 1.), q(-1., 1.));
        self.v.extend([a, b, d, a, d, e]);
    }
    /// a band of light that always looks at the eye
    pub fn band(&mut self, pts: &[Vec3], r0: f32, r1: f32, eye: Vec3, c: [f32; 4], fade: bool) {
        let n = pts.len();
        if n < 2 {
            return;
        }
        let mut last = None;
        for i in 0..n {
            let d = (pts[(i + 1).min(n - 1)] - pts[i.saturating_sub(1)]).normalize_or_zero();
            let s = d.cross(eye - pts[i]).normalize_or_zero();
            let f = i as f32 / (n - 1) as f32;
            let r = r0 + (r1 - r0) * f;
            let a = if fade { (f * 8.).min(1.) * ((1. - f) * 3.).min(1.) } else { 1. };
            let e = |k: f32| { let w = pts[i] + s * (r * k); [w.x, w.y, w.z, k, 0., c[0], c[1], c[2], c[3] * a] };
            let now = (e(-1.), e(1.));
            if let Some((p, q)) = last {
                self.v.extend([p, q, now.1, p, now.1, now.0]);
            }
            last = Some(now);
        }
    }
    pub fn flush(&mut self) {
        if !self.v.is_empty() {
            unsafe {
                glBindVertexArray(self.vao);
                glBindBuffer(GL_ARRAY_BUFFER, self.vb);
                glBufferData(GL_ARRAY_BUFFER, (self.v.len() * 36) as _, self.v.as_ptr() as _, GL_DYNAMIC_DRAW);
                glDrawArrays(GL_TRIANGLES, 0, self.v.len() as i32);
            }
        }
        self.v.clear();
    }
}
/// a sheet to paint on
pub struct Sheet {
    pub fb: GLuint,
    pub tex: GLuint,
    pub depth: GLuint,
    pub w: i32,
    pub h: i32,
}
unsafe fn tex(inner: i32, w: i32, h: i32, f: GLenum, t: GLenum, linear: bool) -> GLuint {
    let mut id = 0;
    glGenTextures(1, &mut id);
    glBindTexture(GL_TEXTURE_2D, id);
    glTexImage2D(GL_TEXTURE_2D, 0, inner, w, h, 0, f, t, std::ptr::null());
    let l = if linear { GL_LINEAR } else { GL_NEAREST } as i32;
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, l);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, l);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE as i32);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE as i32);
    id
}
impl Sheet {
    pub fn new(w: i32, h: i32, color: bool, depth: bool, shadow: bool) -> Sheet {
        unsafe {
            glActiveTexture(GL_TEXTURE0);
            let mut fb = 0;
            glGenFramebuffers(1, &mut fb);
            glBindFramebuffer(GL_FRAMEBUFFER, fb);
            let (mut c, mut d) = (0, 0);
            if color {
                c = tex(0x8058, w, h, GL_RGBA, GL_UNSIGNED_BYTE, true);
                glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, c, 0);
            }
            if depth {
                d = tex(0x81A6, w, h, GL_DEPTH_COMPONENT, GL_UNSIGNED_INT, shadow);
                if shadow {
                    glTexParameteri(GL_TEXTURE_2D, 0x884C, 0x884E);
                    glTexParameteri(GL_TEXTURE_2D, 0x884D, 0x0203);
                }
                glFramebufferTexture2D(GL_FRAMEBUFFER, GL_DEPTH_ATTACHMENT, GL_TEXTURE_2D, d, 0);
            }
            if !color {
                let n = [0u32];
                glDrawBuffers(1, n.as_ptr());
            }
            Sheet { fb, tex: c, depth: d, w, h }
        }
    }
    /// paints straight into a texture of macroquad
    pub fn over(t: GLuint, w: i32, h: i32) -> Sheet {
        unsafe {
            let mut fb = 0;
            glGenFramebuffers(1, &mut fb);
            glBindFramebuffer(GL_FRAMEBUFFER, fb);
            glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, t, 0);
            Sheet { fb, tex: 0, depth: 0, w, h }
        }
    }
    pub fn on(&self) {
        unsafe {
            glBindFramebuffer(GL_FRAMEBUFFER, self.fb);
            glViewport(0, 0, self.w, self.h);
        }
    }
    pub fn free(&self) {
        unsafe {
            glDeleteFramebuffers(1, &self.fb);
            for t in [self.tex, self.depth] {
                if t != 0 {
                    glDeleteTextures(1, &t);
                }
            }
        }
    }
}
/// What macroquad had set before we painted
pub struct Before {
    g: [GLint; 12],
    t: [GLint; 5],
}
const ASK: [u32; 12] = [0x85B5, 0x8CA6, 0x8B8D, 0x8894, 0x0BE2, 0x80C9, 0x80C8, 0x80CB, 0x80CA, 0x0C11, 0x0B44, 0x0B71];
extern "C" {
    #[cfg(target_arch = "wasm32")]
    fn sf_depth_mask(on: i32);
}
pub fn depth_mask(on: bool) {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        sf_depth_mask(on as i32)
    };
    #[cfg(not(target_arch = "wasm32"))]
    unsafe {
        glDepthMask(on as u8)
    };
}
impl Before {
    pub fn keep() -> Before {
        unsafe {
            macroquad::prelude::get_internal_gl().flush();
            let mut b = Before { g: [0; 12], t: [0; 5] };
            for (i, a) in ASK.iter().enumerate() {
                glGetIntegerv(*a, &mut b.g[i]);
            }
            for i in 0..5 {
                glActiveTexture(GL_TEXTURE0 + i as u32);
                glGetIntegerv(0x8069, &mut b.t[i]);
            }
            glDisable(GL_SCISSOR_TEST);
            glDisable(GL_BLEND);
            b
        }
    }
    pub fn back(self) {
        unsafe {
            for i in 0..5 {
                glActiveTexture(GL_TEXTURE0 + i as u32);
                glBindTexture(GL_TEXTURE_2D, self.t[i] as _);
            }
            glActiveTexture(GL_TEXTURE0);
            let g = self.g;
            glBindVertexArray(g[0] as _);
            glBindFramebuffer(GL_FRAMEBUFFER, g[1] as _);
            glUseProgram(g[2] as _);
            glBindBuffer(GL_ARRAY_BUFFER, g[3] as _);
            glBlendFuncSeparate(g[5] as _, g[6] as _, g[7] as _, g[8] as _);
            glColorMask(1, 1, 1, 1);
            depth_mask(true);
            for (v, c) in [(g[4], GL_BLEND), (g[9], GL_SCISSOR_TEST), (g[10], GL_CULL_FACE), (g[11], GL_DEPTH_TEST)] {
                if v != 0 { glEnable(c) } else { glDisable(c) }
            }
        }
    }
}
