//! Music and sounds of the valley, all played by code: a bamboo flute, soft strings, bells, a low drone;
//! water, wind, birds, crickets. No recordings are used.
use std::f32::consts::TAU;
pub const R: f32 = 22050.;

pub fn hz(m: f32) -> f32 {
    440. * 2f32.powf((m - 69.) / 12.)
}
fn note(s: &str) -> f32 {
    let b = s.as_bytes();
    let base = match b[0] { b'C' => 0, b'D' => 2, b'E' => 4, b'F' => 5, b'G' => 7, b'A' => 9, _ => 11 };
    let (k, o) = match b[1] { b'#' => (1, b[2]), b'b' => (-1, b[2]), _ => (0, b[1]) };
    (base + k + 12 * ((o - b'0') as i32 + 1)) as f32
}
pub struct Rng(pub u32);
impl Rng {
    pub fn u(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32
    }
    pub fn n(&mut self) -> f32 {
        self.u() * 2. - 1.
    }
}
/// a round tape: what rings over the end is heard again at the beginning
pub struct Tape {
    pub v: Vec<f32>,
}
impl Tape {
    fn new(sec: f32) -> Tape {
        Tape { v: vec![0.; (sec * R) as usize] }
    }
    pub fn add(&mut self, at: f32, x: impl Iterator<Item = f32>) {
        let n = self.v.len();
        let mut i = (at * R) as usize % n;
        for s in x {
            self.v[i] += s;
            i += 1;
            if i == n {
                i = 0;
            }
        }
    }
    /// a large quiet room
    fn room(mut self, wet: f32) -> Vec<f32> {
        let n = self.v.len();
        let mut out = vec![0f32; n];
        for (d, g) in [(1187usize, 0.80f32), (1361, 0.78), (1559, 0.765), (1777, 0.75)] {
            let mut b = vec![0f32; d];
            let (mut p, mut lp) = (0, 0f32);
            // twice around: the second time the tail is already there
            for round in 0..2 {
                for i in 0..n {
                    let y = b[p];
                    lp += (y - lp) * 0.38;
                    b[p] = self.v[i] + lp * g;
                    p = (p + 1) % d;
                    if round == 1 {
                        out[i] += y * 0.25;
                    }
                }
            }
        }
        for (d, g) in [(241usize, 0.6f32), (83, 0.6)] {
            let mut b = vec![0f32; d];
            let mut p = 0;
            let src = out.clone();
            for round in 0..2 {
                for i in 0..n {
                    let x = src[i];
                    let y = b[p] - g * x;
                    b[p] = x + g * y;
                    p = (p + 1) % d;
                    if round == 1 {
                        out[i] = y;
                    }
                }
            }
        }
        for i in 0..n {
            self.v[i] = self.v[i] * (1. - wet * 0.45) + out[i] * wet;
        }
        self.v
    }
}
pub fn tape(sec: f32) -> Tape {
    Tape::new(sec)
}
pub fn room(t: Tape, wet: f32) -> Vec<f32> {
    t.room(wet)
}
/// "D5 2 E5 1 - 3": notes and rests in beats
fn read(s: &str) -> Vec<(Option<f32>, f32)> {
    let w: Vec<&str> = s.split_whitespace().collect();
    w.chunks(2).map(|c| (if c[0] == "-" { None } else { Some(note(c[0])) }, c[1].parse().unwrap())).collect()
}
/// The bamboo flute. Notes that follow each other are bound, with a small slide.
fn flute(t: &mut Tape, beat: f32, tune: &str, v: f32, seed: u32) {
    let l = read(tune);
    let mut r = Rng(seed | 1);
    let mut at = 0.;
    let mut i = 0;
    while i < l.len() {
        if l[i].0.is_none() {
            at += l[i].1 * beat;
            i += 1;
            continue;
        }
        // one breath
        let mut j = i;
        let mut parts = vec![];
        let mut len = 0.;
        while j < l.len() && l[j].0.is_some() {
            parts.push((len, l[j].0.unwrap()));
            len += l[j].1 * beat;
            j += 1;
        }
        let n = ((len + 0.35) * R) as usize;
        let (mut p, mut f) = (0f32, parts[0].1 - 0.7);
        let (mut b1, mut b2, mut amp) = (0f32, 0f32, 0f32);
        let mut k = 0;
        let mut since = 0f32;
        let mut buf = Vec::with_capacity(n);
        for q in 0..n {
            let s = q as f32 / R;
            while k + 1 < parts.len() && s >= parts[k + 1].0 {
                k += 1;
                since = 0.;
            }
            since += 1. / R;
            f += (parts[k].1 - f) * (1. - (-1. / (R * 0.038)).exp());
            let vib = 0.16 * ((since - 0.45) / 0.8).clamp(0., 1.) * (TAU * 4.7 * s).sin();
            let h = hz(f + vib);
            p = (p + h / R).fract();
            let want = if s < len { 0.86 + 0.14 * (TAU * 4.7 * s + 0.6).sin() * ((since - 0.5) / 0.9).clamp(0., 1.) - 0.16 * (-since * 9.).exp() } else { 0. };
            amp += (want - amp) * (1. - (-1. / (R * if want > amp { 0.085 } else { 0.11 })).exp());
            // breath: noise that sings a little with the note
            let w = TAU * h / R;
            b1 += w * (r.n() - b2 - b1 * 0.42);
            b2 += w * b1;
            let a = p * TAU;
            let tone = a.sin() + 0.26 * (2. * a).sin() * amp + 0.10 * (3. * a + 0.4).sin() * amp + 0.03 * (4. * a).sin();
            buf.push(v * amp * (tone * 0.72 + b1 * 0.055 + r.n() * 0.010));
        }
        t.add(at, buf.into_iter());
        at += len;
        i = j;
    }
}
/// Soft strings: several voices, slowly swelling
pub fn strings(t: &mut Tape, at: f32, len: f32, m: f32, v: f32) {
    let n = ((len + 2.2) * R) as usize;
    let f = hz(m);
    let mut ph = [0.1f32, 0.37, 0.71];
    let mut lp = 0.;
    t.add(at, (0..n).map(|i| {
        let s = i as f32 / R;
        let e = (s / 1.7).min(1.) * ((len + 2.2 - s) / 2.2).clamp(0., 1.);
        let e = e * e * (3. - 2. * e);
        let mut x = 0.;
        for (k, d) in [(0usize, 0.9972f32), (1, 1.), (2, 1.0031)] {
            ph[k] = (ph[k] + f * d * (1. + 0.0012 * (TAU * (4.1 + k as f32 * 0.5) * s).sin()) / R).fract();
            let a = ph[k] * TAU;
            x += a.sin() + 0.42 * (2. * a).sin() + 0.24 * (3. * a).sin() + 0.12 * (4. * a).sin() + 0.06 * (5. * a).sin();
        }
        lp += (x - lp) * 0.28;
        lp * e * v * 0.30
    }));
}
/// a small piano that is almost a bell
fn bell(t: &mut Tape, at: f32, m: f32, v: f32, dark: f32) {
    let f = hz(m);
    let len = 4.2;
    let n = (len * R) as usize;
    t.add(at, (0..n).map(|i| {
        let s = i as f32 / R;
        let a = TAU * f * s;
        let e = (s * 260.).min(1.) * (-s * 1.25).exp();
        v * (e * a.sin() + 0.34 * (-s * (2.4 + dark)).exp() * (2.001 * a).sin() * (s * 260.).min(1.) + 0.16 * (-s * (4.2 + dark)).exp() * (3.01 * a).sin() + (0.10 - 0.03 * dark) * (-s * 7.).exp() * (5.43 * a).sin()) * ((len - s) * 3.).min(1.)
    }));
}
/// a plucked string, like a small harp
pub fn harp(t: &mut Tape, at: f32, m: f32, v: f32, r: &mut Rng) {
    let d = (R / hz(m)) as usize;
    let mut b: Vec<f32> = (0..d).map(|_| r.n()).collect();
    for _ in 0..3 {
        for i in 0..d {
            b[i] = 0.5 * (b[i] + b[(i + 1) % d]);
        }
    }
    let n = (3.2 * R) as usize;
    let mut p = 0;
    let buf: Vec<f32> = (0..n).map(|i| {
        let q = (p + 1) % d;
        let y = b[p];
        b[p] = 0.4982 * (b[p] + b[q]);
        p = q;
        y * v * 1.7 * ((n - i) as f32 / R * 2.).min(1.)
    }).collect();
    t.add(at, buf.into_iter());
}
fn drone(t: &mut Tape, len: f32, notes: &[(&str, f32)]) {
    // whole waves fit into the loop, so there is no seam
    let n = t.v.len();
    for (k, (s, v)) in notes.iter().enumerate() {
        let f = (hz(note(s)) * len).round() / len;
        let slow = (1 + k % 3) as f32 * (len / 13.).round().max(1.) / len;
        for i in 0..n {
            let s = i as f32 / R;
            let a = TAU * (f * s).fract();
            let sw = 0.62 + 0.38 * (TAU * slow * s + k as f32 * 2.1).sin();
            t.v[i] += v * sw * (a.sin() + 0.30 * (2. * a).sin() * sw + 0.13 * (3. * a).sin() * sw + 0.07 * (5. * a).sin() * sw * sw);
        }
    }
}
pub struct Piece {
    pub beat: f32,
    pub beats: f32,
    pub drone: &'static [(&'static str, f32)],
    /// four or eight chords for the strings
    pub chords: &'static [&'static [&'static str]],
    pub flute: &'static str,
    pub bells: &'static str,
    pub second: &'static str,
}
/// One melody for each place. Much space between the notes.
pub const PIECES: [Piece; 8] = [
    // the first pages
    Piece { beat: 1.0, beats: 40., drone: &[("G2", 0.10), ("D3", 0.06), ("G3", 0.03)], chords: &[&["G3", "B3", "D4"], &["E3", "B3", "E4"], &["C3", "G3", "E4"], &["D3", "A3", "D4"], &["G3", "B3", "D4"]],
        flute: "- 2 D5 2 E5 1 G5 3 - 3 B4 1 D5 1 E5 3 - 3 G5 1 A5 1 G5 1 E5 1 D5 3 - 3 E5 1 D5 1 B4 1 A4 1 G4 4 - 3", bells: "G4 4 D5 4 B4 4 E5 4 C5 4 G5 4 A4 4 D5 4 B4 4 G5 4", second: "" },
    // 1 earth: warm, simple, near the ground
    Piece { beat: 1.05, beats: 40., drone: &[("D2", 0.12), ("A2", 0.08), ("D3", 0.05)], chords: &[&["D3", "A3", "D4"], &["G3", "B3", "D4"], &["D3", "A3", "F#4"], &["A2", "E3", "A3"], &["D3", "A3", "D4"]],
        flute: "- 1 A4 2 D5 3 - 2 E5 1 F#5 1 E5 1 D5 3 - 2 B4 1 D5 1 A4 4 - 3 D5 1 E5 1 F#5 2 A5 2 F#5 1 E5 3 - 1", bells: "D4 3 A4 5 F#4 3 D5 5 E4 3 B4 5 A4 3 E5 5 D4 3 F#5 5", second: "D3 1 A3 1 D4 2 F#4 1 D4 1 A3 2 G3 1 D4 1 G4 2 B4 1 G4 1 D4 2 D3 1 A3 1 D4 2 A4 1 F#4 1 D4 2 A2 1 E3 1 A3 2 C#4 1 A3 1 E3 2 D3 1 A3 1 D4 2 F#4 4" },
    // 2 fire: evening, small lights
    Piece { beat: 0.95, beats: 40., drone: &[("A2", 0.10), ("E3", 0.06), ("A3", 0.03)], chords: &[&["A3", "C4", "E4"], &["F3", "A3", "C4"], &["C3", "G3", "E4"], &["G3", "B3", "D4"], &["A3", "C4", "E4"]],
        flute: "- 2 E5 2 D5 1 C5 1 A4 3 - 3 C5 1 D5 1 E5 1 G5 3 - 2 A5 1 G5 1 E5 1 D5 1 C5 3 - 2 D5 1 E5 1 C5 1 A4 5 - 2", bells: "A4 2 E5 2 C5 4 A5 2 C5 2 F5 4 G5 2 E5 2 C5 4 B4 2 D5 2 G5 4 E5 2 C5 2 A4 4", second: "A3 1 E4 1 C5 1 E4 5 F3 1 C4 1 A4 1 C4 5 C4 1 G4 1 E5 1 G4 5 G3 1 D4 1 B4 1 D4 5 A3 1 E4 1 A4 1 E4 5" },
    // 3 water: rocking slowly
    Piece { beat: 0.80, beats: 48., drone: &[("F2", 0.11), ("C3", 0.07), ("F3", 0.03)], chords: &[&["F3", "A3", "C4"], &["Bb3", "D4", "F4"], &["F3", "C4", "A4"], &["C3", "G3", "E4"]],
        flute: "- 3 C5 3 F5 2 E5 1 D5 3 - 3 A4 2 C5 1 D5 2 F5 1 C5 5 - 4 F5 2 G5 1 A5 3 G5 2 F5 1 D5 2 C5 4 - 3", bells: "F4 3 C5 3 A5 6 D5 3 F5 3 Bb4 6 A4 3 C5 3 F5 6 G4 3 E5 3 C5 6", second: "F3 1 C4 1 A4 1 C4 1 A4 1 C4 1 F3 1 C4 1 A4 3 - 1 Bb3 1 F4 1 D5 1 F4 1 D5 1 F4 1 Bb3 1 F4 1 D5 3 - 1 A3 1 C4 1 F4 1 C4 1 F4 1 C4 1 A3 1 C4 1 F4 3 - 1 C3 1 G3 1 E4 1 G3 1 E4 1 G3 1 C3 1 G3 1 E4 3 - 1" },
    // 4 wind: long lines over the mountains
    Piece { beat: 1.1, beats: 40., drone: &[("D2", 0.11), ("A2", 0.08), ("E3", 0.025)], chords: &[&["D3", "A3", "F4"], &["C3", "G3", "E4"], &["Bb2", "F3", "D4"], &["A2", "E3", "C4"], &["D3", "A3", "D4"]],
        flute: "- 1 D5 1 F5 1 A5 4 - 3 G5 1 E5 1 C5 1 D5 4 - 3 F5 2 D5 1 Bb4 1 A4 4 - 3 C5 1 D5 1 F5 1 E5 1 D5 4 - 1", bells: "A5 4 D5 4 G5 4 C5 4 F5 4 D5 4 E5 4 A4 4 D5 4 A5 4", second: "D4 2 A4 2 F5 4 C4 2 G4 2 E5 4 Bb3 2 F4 2 D5 4 A3 2 E4 2 C5 4 D4 2 A4 2 D5 4" },
    // 5 sky: open and light, bird calls in it
    Piece { beat: 0.92, beats: 40., drone: &[("C3", 0.09), ("G3", 0.05), ("C4", 0.02)], chords: &[&["C3", "G3", "E4"], &["G3", "B3", "D4"], &["A3", "C4", "E4"], &["F3", "A3", "C4"], &["C3", "G3", "E4"]],
        flute: "- 1 G5 1 E5 1 C6 3 - 3 B5 1 G5 1 D5 3 - 3 C5 1 E5 1 A5 3 - 2 G5 1 F5 1 E5 1 C5 3 - 3 D5 1 E5 1 G5 4 - 1", bells: "E5 2 G5 2 C6 4 D5 2 G5 2 B5 4 C5 2 E5 2 A5 4 A4 2 C5 2 F5 4 G4 2 E5 2 C6 4", second: "C4 1 G4 1 E5 2 G4 4 G3 1 D4 1 B4 2 D4 4 A3 1 E4 1 C5 2 E4 4 F3 1 C4 1 A4 2 C4 4 C4 1 G4 1 E5 2 C5 4" },
    // 6 light: almost nothing
    Piece { beat: 1.25, beats: 36., drone: &[("E2", 0.10), ("B2", 0.08), ("E3", 0.05), ("F#4", 0.010)], chords: &[&["E3", "B3", "G4"], &["C3", "G3", "E4"], &["A2", "E3", "C4"], &["B2", "F#3", "D4"], &["E3", "B3", "E4"], &["E3", "B3", "G4"]],
        flute: "- 3 B4 2 E5 3 - 4 G5 1 F#5 1 E5 4 - 4 D5 1 E5 1 B4 5 - 4 E5 3", bells: "B5 3 G5 5 E5 3 C6 5 A5 3 E5 5 F#5 3 B5 5 E5 4", second: "E4 6 C4 6 A3 6 B3 6 E4 6 G4 6" },
    // 7 home: everything comes together
    Piece { beat: 1.0, beats: 40., drone: &[("G2", 0.11), ("D3", 0.07), ("G3", 0.04)], chords: &[&["G3", "B3", "D4"], &["C3", "G3", "E4"], &["G3", "D4", "B4"], &["D3", "A3", "F#4"], &["G3", "B3", "D4"]],
        flute: "- 1 D5 1 G5 2 B5 3 - 2 A5 1 G5 1 E5 1 G5 3 - 3 D5 1 E5 1 G5 1 A5 1 B5 3 - 2 A5 1 F#5 1 D5 2 G5 5 - 2", bells: "D5 2 B4 2 G5 4 E5 2 C5 2 G5 4 D5 2 B4 2 B5 4 F#5 2 A4 2 D5 4 G4 2 D5 2 G5 4", second: "G3 1 D4 1 B4 1 D4 1 G4 4 C4 1 G4 1 E5 1 G4 1 C5 4 G3 1 D4 1 B4 1 G4 1 D5 4 D3 1 A3 1 F#4 1 A3 1 D4 4 G3 1 D4 1 B4 1 D4 1 G4 4" },
];
/// The five instruments of a place: drone, flute, strings, bells, harp. All have the same length.
pub fn stems(n: usize) -> Vec<Vec<f32>> {
    let p = &PIECES[n];
    let len = p.beat * p.beats;
    let mut o = vec![];
    let mut t = Tape::new(len);
    drone(&mut t, len, p.drone);
    o.push(t.v);
    let mut t = Tape::new(len);
    flute(&mut t, p.beat, p.flute, 0.30, 77 + n as u32);
    o.push(t.room(0.62));
    let mut t = Tape::new(len);
    let bar = len / p.chords.len() as f32;
    for (i, c) in p.chords.iter().enumerate() {
        for (k, m) in c.iter().enumerate() {
            strings(&mut t, i as f32 * bar, bar - 0.4, note(m), [0.13, 0.10, 0.09][k]);
        }
    }
    o.push(t.room(0.5));
    let mut t = Tape::new(len);
    let mut at = 0.;
    for (i, (m, b)) in read(p.bells).into_iter().enumerate() {
        if let Some(m) = m {
            bell(&mut t, at * p.beat + 0.02 * (i % 3) as f32, m, 0.17 - 0.03 * (i % 2) as f32, 0.4);
        }
        at += b;
    }
    o.push(t.room(0.65));
    let mut t = Tape::new(len);
    let mut r = Rng(4242 + n as u32);
    at = 0.;
    for (m, b) in read(p.second) {
        if let Some(m) = m {
            harp(&mut t, at * p.beat + 0.018 * r.u(), m, 0.15 + 0.03 * r.u(), &mut r);
        }
        at += b;
    }
    o.push(t.room(0.5));
    o
}
/// Heard only while somebody sits: one flute and a low, steady tone.
pub fn sitting() -> Vec<f32> {
    let len = 60.;
    let mut t = Tape::new(len);
    flute(&mut t, 1.25, "- 1 D5 3 E5 1 G5 4 - 4 A5 1 G5 1 E5 1 D5 4 - 4 B4 1 D5 1 E5 1 D5 4 - 4 G4 1 A4 1 B4 1 D5 5 - 5", 0.30, 9);
    let mut v = t.room(0.8);
    let mut d = Tape::new(len);
    drone(&mut d, len, &[("G2", 0.085), ("D3", 0.05), ("G3", 0.022)]);
    for (a, b) in v.iter_mut().zip(&d.v) {
        *a += b;
    }
    v
}
fn seam(mut v: Vec<f32>, k: usize) -> Vec<f32> {
    // the end melts into the beginning
    let n = v.len() - k;
    for i in 0..k {
        let f = i as f32 / k as f32;
        v[i] = v[i] * f.sqrt() + v[n + i] * (1. - f).sqrt();
    }
    v.truncate(n);
    v
}
fn wind(sec: f32, seed: u32, low: f32, high: f32, sharp: f32, v: f32) -> Vec<f32> {
    let mut r = Rng(seed);
    let (mut a, mut b) = (0f32, 0f32);
    let n = (sec * R) as usize + 22050;
    seam((0..n).map(|i| {
        let s = i as f32 / R;
        let g = 0.5 + 0.28 * (s * 0.41 + seed as f32).sin() + 0.22 * (s * 0.93 + 1.3).sin();
        let f = TAU * (low + (high - low) * g) / R;
        a += f * (r.n() - b - a * sharp);
        b += f * a;
        b * v * (0.35 + 0.65 * g)
    }).collect(), 22050)
}
fn chirp(t: &mut Tape, at: f32, f0: f32, f1: f32, len: f32, v: f32) {
    let n = (len * R) as usize;
    let mut p = 0f32;
    let buf: Vec<f32> = (0..n).map(|i| {
        let q = i as f32 / n as f32;
        p = (p + (f0 + (f1 - f0) * q + 90. * (q * 38.).sin()) / R).fract();
        (p * TAU).sin() * v * (q * std::f32::consts::PI).sin().powi(2)
    }).collect();
    t.add(at, buf.into_iter());
}
/// The quiet sound of a place (a loop)
pub fn place(n: usize) -> Vec<f32> {
    let sec = 24.;
    let mut r = Rng(900 + n as u32 * 77);
    let mut t = Tape::new(sec);
    match n {
        1 | 5 | 7 => {
            t.v = wind(sec, 31 + n as u32, 220., 620., 1.3, 0.10);
            for k in 0..if n == 1 { 7 } else { 12 } {
                let at = (k as f32 + r.u() * 0.8) * sec / if n == 1 { 7. } else { 12. };
                let f = 2100. + 1500. * r.u();
                let c = 2 + (r.u() * 3.) as i32;
                let v = 0.016 + 0.022 * r.u();
                for j in 0..c {
                    chirp(&mut t, at + j as f32 * (0.13 + 0.05 * r.u()), f * (1. + 0.12 * r.n()), f * (0.86 + 0.3 * r.u()), 0.07 + 0.07 * r.u(), v);
                }
            }
        }
        2 | 6 => {
            t.v = wind(sec, 51 + n as u32, 160., 420., 1.2, if n == 6 { 0.13 } else { 0.06 });
            // crickets
            for k in 0..if n == 2 { 26 } else { 9 } {
                let at = (k as f32 + 0.5 * r.u()) * sec / if n == 2 { 26. } else { 9. };
                let f = [3900., 4250., 3600.][k % 3];
                let v = 0.010 + 0.008 * r.u();
                for j in 0..5 { chirp(&mut t, at + j as f32 * 0.052, f, f * 1.01, 0.036, v); }
            }
        }
        3 => {
            t.v = stream(sec, 7, 0.10);
            for k in 0..8 { let at = (k as f32 + 0.6 * r.u()) * 3.; let f = 1900. + 900. * r.u(); for j in 0..3 { chirp(&mut t, at + 0.16 * j as f32, f, f * 1.12, 0.09, 0.014); } }
        }
        4 => {
            t.v = wind(sec, 91, 190., 760., 0.75, 0.17);
        }
        _ => {}
    }
    t.room(0.35)
}
/// running water
pub fn stream(sec: f32, seed: u32, v: f32) -> Vec<f32> {
    let mut o = wind(sec, seed, 420., 900., 1.6, v * 1.1);
    let mut t = Tape { v: std::mem::take(&mut o) };
    let mut r = Rng(seed * 991 + 5);
    for _ in 0..(sec * 9.) as i32 {
        let f = 420. + 900. * r.u() * r.u();
        let at = r.u() * sec;
        let l = 0.03 + 0.05 * r.u();
        chirp(&mut t, at, f, f * (1.25 + 0.5 * r.u()), l, v * (0.12 + 0.3 * r.u()));
    }
    t.v
}
/// one sound that stands at a certain spot in each place
pub fn spot(n: usize) -> Vec<f32> {
    let sec = 12.;
    match n {
        1 | 3 => stream(sec, 13 + n as u32, 0.30),
        2 => {
            // the oven: a small fire
            let mut t = Tape { v: wind(sec, 5, 120., 300., 1.1, 0.30) };
            let mut r = Rng(65);
            for _ in 0..90 {
                let at = r.u() * sec;
                let v = 0.05 + 0.18 * r.u() * r.u();
                let l = (R * (0.004 + 0.012 * r.u())) as usize;
                let mut q = Rng((at * 9999.) as u32 | 1);
                t.add(at, (0..l).map(move |i| q.n() * v * (1. - i as f32 / l as f32).powi(2)));
            }
            t.v
        }
        4 => {
            let mut t = Tape::new(sec);
            let mut r = Rng(17);
            for k in 0..16 { let m = [74., 77., 81., 84., 79.][(r.u() * 4.99) as usize]; bell(&mut t, k as f32 * 0.72 + r.u() * 0.5, m, 0.05 + 0.05 * r.u(), 0.); }
            t.room(0.7)
        }
        _ => {
            // bamboo that knocks softly in the wind
            let mut t = Tape::new(sec);
            let mut r = Rng(29);
            for k in 0..9 { let f = 330. + 260. * r.u(); let v = 0.10 + 0.08 * r.u(); t.add(k as f32 * 1.3 + r.u(), (0..4400).map(move |i| { let s = i as f32 / R; (TAU * f * s).sin() * v * (-s * 26.).exp() * (s * 900.).min(1.) })); }
            t.room(0.5)
        }
    }
}
fn steps(kind: usize, seed: u32) -> Vec<f32> {
    let mut r = Rng(seed * 733 + 11);
    let n = (R * [0.16, 0.12, 0.2, 0.14][kind]) as usize;
    let (mut l, mut h) = (0f32, 0f32);
    let (c, k, v) = [(0.34, 0.10, 0.36), (0.16, 0.02, 0.8), (0.12, 0.02, 0.6), (0.2, 0.05, 0.34)][kind];
    let f = 95. + 40. * r.u();
    (0..n).map(|i| {
        let q = i as f32 / n as f32;
        let x = r.n();
        l += (x - l) * c;
        h += (l - h) * k;
        let e = (q * 9.).min(1.) * (1. - q).powi(2);
        let knock = if kind == 1 { 0.35 * (TAU * f * i as f32 / R).sin() * (-q * 7.).exp() } else { 0. };
        ((l - h) * v * (0.7 + 0.3 * r.u()) + knock) * e
    }).collect()
}
/// grass, wood, water, cloud: three steps of each
pub fn footsteps() -> Vec<(&'static str, Vec<f32>)> {
    let l = ["g0", "g1", "g2", "w0", "w1", "w2", "p0", "p1", "p2", "c0", "c1", "c2"];
    l.iter().enumerate().map(|(i, n)| (*n, steps(i / 3, i as u32 + 1))).collect()
}
/// 16-bit WAV. `left`, `right`: how loud on each side
pub fn wav(m: &[f32], left: f32, right: f32) -> Vec<u8> {
    let up = if cfg!(target_arch = "wasm32") { 1 } else { 2 };
    let rate = R as u32 * up;
    let ch: u32 = if cfg!(target_arch = "wasm32") && left == right { 1 } else { 2 };
    let n = m.len() as u32 * up * 2 * ch;
    let mut o = Vec::with_capacity(44 + n as usize);
    o.extend(b"RIFF");
    o.extend((36 + n).to_le_bytes());
    o.extend(b"WAVEfmt ");
    o.extend(16u32.to_le_bytes());
    o.extend(1u16.to_le_bytes());
    o.extend((ch as u16).to_le_bytes());
    o.extend(rate.to_le_bytes());
    o.extend((rate * 2 * ch).to_le_bytes());
    o.extend((2 * ch as u16).to_le_bytes());
    o.extend(16u16.to_le_bytes());
    o.extend(b"data");
    o.extend(n.to_le_bytes());
    for i in 0..m.len() {
        for k in 0..up {
            let s = m[i] + (m[(i + 1) % m.len()] - m[i]) * k as f32 / up as f32;
            let s = s.tanh() * 30000.;
            if ch == 1 { o.extend(((s * left) as i16).to_le_bytes()); } else { o.extend(((s * left) as i16).to_le_bytes()); o.extend(((s * right) as i16).to_le_bytes()); }
        }
    }
    o
}
#[cfg(test)]
#[test]
fn music_is_clean_and_has_no_seam() {
    let mut all: Vec<(String, Vec<f32>)> = vec![("sitting".into(), sitting())];
    for n in 0..8 {
        let p = &PIECES[n];
        for (w, s) in [("flute", p.flute), ("bells", p.bells), ("harp", p.second)] {
            let b: f32 = read(s).iter().map(|x| x.1).sum();
            println!("place {n} {w}: {b} of {} beats", p.beats);
            assert!(b <= p.beats + 0.01, "{n} {w} too long");
        }
        let t = std::time::Instant::now();
        for (i, s) in stems(n).into_iter().enumerate() { all.push((format!("{n}-{i}"), s)); }
        println!("made in {:?}", t.elapsed());
        if n > 0 { all.push((format!("place {n}"), place(n))); all.push((format!("spot {n}"), spot(n))); }
    }
    for (n, v) in all {
        let peak = v.iter().fold(0f32, |a, b| a.max(b.abs()));
        let rms = (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt();
        let jump = (v[0] - v[v.len() - 1]).abs();
        let big = v.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0f32, f32::max);
        println!("{n}: peak {peak:.2} rms {rms:.3} seam {jump:.4} largest step {big:.3}");
        assert!(v.iter().all(|x| x.is_finite()) && peak < 1.3, "{n}");
        assert!(jump <= big * 1.2 + 0.01, "{n} seam");
    }
}
