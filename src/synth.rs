//! All sounds and music are made here in code; there are no audio files.
const SR: f32 = 44100.;

/// Mono samples to a 16-bit stereo WAV file in memory.
pub fn wav(m: &[f32]) -> Vec<u8> {
    // the browser gets mono (half the memory)
    let ch: u32 = if cfg!(target_arch = "wasm32") { 1 } else { 2 };
    let n = m.len() as u32 * 2 * ch;
    let mut o = Vec::with_capacity(44 + n as usize);
    o.extend(b"RIFF");
    o.extend((36 + n).to_le_bytes());
    o.extend(b"WAVEfmt ");
    o.extend(16u32.to_le_bytes());
    o.extend(1u16.to_le_bytes());
    o.extend((ch as u16).to_le_bytes());
    o.extend((SR as u32).to_le_bytes());
    o.extend((SR as u32 * 2 * ch).to_le_bytes());
    o.extend((2 * ch as u16).to_le_bytes());
    o.extend(16u16.to_le_bytes());
    o.extend(b"data");
    o.extend(n.to_le_bytes());
    for s in m {
        let v = ((s.tanh()) * 30000.) as i16;
        for _ in 0..ch {
            o.extend(v.to_le_bytes());
        }
    }
    o
}
fn tri(p: f32) -> f32 {
    4. * (p.fract() - 0.5).abs() - 1.
}
fn sin(p: f32) -> f32 {
    (p.fract() * std::f32::consts::TAU).sin()
}
fn hz(m: f32) -> f32 {
    440. * 2f32.powf((m - 69.) / 12.)
}
struct Rng(u32);
impl Rng {
    fn n(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2. - 1.
    }
}
/// Sweep: frequency path f(t 0..1), volume path a(t 0..1)
fn sweep(len: f32, f: impl Fn(f32) -> f32, a: impl Fn(f32) -> f32, wave: impl Fn(f32) -> f32) -> Vec<f32> {
    let n = (len * SR) as usize;
    let mut p = 0.;
    (0..n)
        .map(|i| {
            let t = i as f32 / n as f32;
            p += f(t) / SR;
            wave(p) * a(t) * (t * 60.).min(1.) * ((1. - t) * 25.).min(1.)
        })
        .collect()
}
fn noise(len: f32, cut: impl Fn(f32) -> f32, a: impl Fn(f32) -> f32) -> Vec<f32> {
    let n = (len * SR) as usize;
    let mut r = Rng(77);
    let (mut l, mut l2) = (0., 0.);
    (0..n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let c = cut(t);
            l += (r.n() - l) * c;
            l2 += (l - l2) * c;
            l2 * a(t) * (t * 30.).min(1.) * ((1. - t) * 12.).min(1.)
        })
        .collect()
}
fn join(v: &[Vec<f32>], gap: f32) -> Vec<f32> {
    let mut o = vec![];
    for (i, x) in v.iter().enumerate() {
        let st = (i as f32 * gap * SR) as usize;
        if o.len() < st + x.len() {
            o.resize(st + x.len(), 0.);
        }
        for (j, s) in x.iter().enumerate() {
            o[st + j] += s;
        }
    }
    o
}
fn bell(m: f32, len: f32, v: f32) -> Vec<f32> {
    sweep(len, |_| hz(m), move |t| v * (-5. * t).exp(), |p| sin(p) + 0.35 * sin(p * 2.76) + 0.2 * sin(p * 4.))
}

pub fn effects() -> Vec<(&'static str, Vec<f32>)> {
    let bark = || sweep(0.13, |t| 520. - 280. * t + 160. * (t * 9.).sin(), |t| 0.8 * (1. - t), |p| tri(p) + 0.5 * tri(p * 2.02));
    vec![
        ("click", sweep(0.07, |t| 500. + 500. * t, |t| 0.5 * (1. - t), sin)),
        ("pop", sweep(0.12, |t| 300. + 900. * t * t, |t| 0.7 * (1. - t), sin)),
        ("bark", join(&[bark(), bark()], 0.17)),
        ("squeak", join(&[sweep(0.16, |t| 1300. + 900. * (t * 3.1).sin(), |_| 0.5, tri), sweep(0.2, |t| 1750. - 800. * t, |t| 0.5 * (1. - t), tri)], 0.17)),
        ("caught", join(&[sweep(0.26, |_| 311., |_| 0.5, tri), sweep(0.26, |_| 293., |_| 0.5, tri), sweep(0.26, |_| 277., |_| 0.5, tri), sweep(0.8, |t| 262. + 9. * (t * 40.).sin() - 30. * t, |t| 0.6 * (1. - t), tri)], 0.28)),
        ("chime", join(&[bell(76., 0.5, 0.35), bell(79., 0.5, 0.35), bell(84., 0.8, 0.4)], 0.08)),
        ("win", join(&[bell(72., 0.6, 0.35), bell(76., 0.6, 0.35), bell(79., 0.6, 0.35), bell(84., 0.6, 0.35), bell(79., 0.5, 0.3), bell(84., 0.7, 0.35), bell(88., 1.4, 0.45)], 0.13)),
        ("star", bell(88., 0.6, 0.35)),
        ("whoosh", noise(0.42, |t| 0.05 + 0.25 * (t * 3.14).sin(), |t| 2.6 * (t * 3.14).sin())),
        ("gust", noise(0.9, |t| 0.03 + 0.07 * (t * 3.14).sin(), |t| 3.4 * (t * 3.14).sin())),
        ("snore", join(&[noise(1.0, |t| 0.02 + 0.05 * t, |t| 2.6 * (t * 3.14).sin() * (0.6 + 0.4 * (t * 190.).sin())), sweep(0.8, |t| 420. - 150. * t, |t| 0.05 * (t * 3.14).sin(), sin)], 1.1)),
        ("hm", sweep(0.34, |t| 150. + 110. * t * t, |t| 0.8 * (t * 3.14).sin(), |p| tri(p) + 0.4 * tri(p * 2.))),
        ("move", sweep(0.09, |t| 210. + 160. * t, |t| 0.55 * (1. - t), sin)),
        ("bump", sweep(0.12, |t| 170. - 90. * t, |t| 0.8 * (1. - t), sin)),
        ("bloom", join(&[bell(83., 0.3, 0.14), bell(88., 0.35, 0.12)], 0.05)),
        ("mail", join(&[noise(0.12, |_| 0.5, |t| 0.7 * (1. - t)), bell(79., 0.5, 0.3), bell(86., 0.7, 0.35)], 0.09)),
        ("back", sweep(0.12, |t| 600. - 300. * t, |t| 0.4 * (1. - t), sin)),
        ("drop", sweep(0.09, |t| 900. + 700. * t, |t| 0.25 * (1. - t), sin)),
    ]
}

#[derive(Clone, Copy, PartialEq)]
enum I {
    Pizz,
    Bass,
    Bell,
    Uke,
    Pad,
    Snap,
    Flute,
}
struct Song {
    b: Vec<f32>,
    beat: f32,
}
impl Song {
    fn new(bpm: f32, beats: f32) -> Song {
        let beat = 60. / bpm;
        Song { b: vec![0.; (beats * beat * SR) as usize], beat }
    }
    fn note(&mut self, at: f32, len: f32, m: f32, i: I, v: f32) {
        let st = (at * self.beat * SR) as usize;
        let (dur, dec) = match i {
            I::Pizz => (0.5, 9.),
            I::Bass => (0.7, 5.),
            I::Bell => (1.6, 3.2),
            I::Uke => (0.9, 5.5),
            I::Pad => (len * self.beat + 0.8, 0.),
            I::Snap => (0.09, 45.),
            I::Flute => (len * self.beat + 0.25, 0.),
        };
        let n = (dur * SR) as usize;
        let f = hz(m);
        let mut r = Rng(12345 + st as u32);
        let l = self.b.len();
        for j in 0..n {
            let t = j as f32 / SR;
            let p = t * f;
            let env = (t * 300.).min(1.) * (-dec * t).exp() * ((dur - t) * 40.).min(1.);
            let s = match i {
                I::Pizz => tri(p) * 0.8 + sin(p * 2.) * 0.3 * (-20. * t).exp(),
                I::Bass => sin(p) + 0.35 * tri(p) + 0.2 * sin(p * 3.) * (-18. * t).exp(),
                I::Bell => sin(p) * 0.8 + 0.25 * sin(p * 3.01) * (-6. * t).exp() + 0.1 * sin(p * 5.4) * (-12. * t).exp(),
                I::Uke => tri(p) * 0.6 + 0.3 * tri(p * 2.003) + 0.2 * sin(p * 3.) * (-10. * t).exp(),
                I::Pad => (sin(p) + 0.5 * sin(p * 1.004) + 0.2 * tri(p * 2.)) * (t * 1.4).min(1.) * ((dur - t) * 1.2).min(1.) * 0.6,
                I::Snap => r.n(),
                I::Flute => {
                    // breath, a slow vibrato that comes late, soft start
                    let vib = (t * 5.1 * std::f32::consts::TAU).sin() * 0.012 * (t * 1.2).min(1.);
                    let q = p + vib * f * 0.12;
                    let e = (t * 9.).min(1.) * ((dur - t) * 5.).clamp(0., 1.);
                    (sin(q) + 0.28 * sin(q * 2.) + 0.1 * sin(q * 3.) + r.n() * 0.035) * e
                }
            };
            self.b[(st + j) % l] += s * env * v; // wraps, so the loop has no gap
        }
    }
    /// "A4 1 C5 .5 - 1": note name, length in beats
    fn line(&mut self, mut at: f32, s: &str, i: I, v: f32) {
        let w: Vec<&str> = s.split_whitespace().collect();
        for c in w.chunks(2) {
            let len: f32 = c[1].parse().unwrap();
            if c[0] != "-" {
                self.note(at, len, name(c[0]), i, v);
            }
            at += len;
        }
    }
    fn done(mut self, echo: f32, mixv: f32) -> Vec<f32> {
        let d = (echo * self.beat * SR) as usize;
        let l = self.b.len();
        let dry = self.b.clone();
        for k in 1..4 {
            let g = mixv.powi(k as i32);
            for j in 0..l {
                self.b[j] += dry[(j + l * 4 - d * k) % l] * g;
            }
        }
        self.b
    }
}
fn name(s: &str) -> f32 {
    let b = s.as_bytes();
    let base = [9, 11, 0, 2, 4, 5, 7][(b[0] - b'A') as usize] as f32;
    let (acc, o) = match b[1] {
        b'#' => (1., b[2]),
        b'b' => (-1., b[2]),
        _ => (0., b[1]),
    };
    base + acc + ((o - b'0') as f32 + 1.) * 12.
}

/// Tip-toe jazz in A minor.
pub fn heist_music() -> Vec<f32> {
    let mut s = Song::new(116., 64.);
    let bars = ["A2 C3 E3 G3", "A2 G2 E2 G2", "D3 F3 A3 F3", "D3 C3 B2 A2", "A2 C3 E3 G3", "F2 A2 C3 E3", "B2 D3 F3 D3", "E2 G#2 B2 E2"];
    for r in 0..2 {
        for (i, b) in bars.iter().enumerate() {
            for (j, n) in b.split(' ').enumerate() {
                s.note((r * 32 + i * 4 + j) as f32, 1., name(n), I::Bass, 0.34);
            }
            for b in [1., 3.] {
                s.note((r * 32 + i * 4) as f32 + b, 0.2, 60., I::Snap, 0.09);
            }
        }
    }
    let a = "- .5 A4 .5 C5 .5 - .5 E5 .5 D#5 .5 E5 .5 - .5  - .5 G5 .5 E5 .5 - .5 C5 1 A4 1  - .5 D5 .5 F5 .5 - .5 A5 .5 G#5 .5 A5 .5 - .5  - .5 F5 .5 D5 .5 - .5 B4 1 A4 1
             - .5 A4 .5 C5 .5 - .5 E5 .5 D#5 .5 E5 .5 - .5  - .5 A5 .5 G5 .5 E5 .5 F5 1 C5 1  - .5 D5 .5 B4 .5 D5 .5 F5 .5 - .5 D5 1  E5 .5 - .5 G#4 .5 - .5 E4 1 - 1";
    s.line(0., a, I::Pizz, 0.3);
    s.line(32., a, I::Pizz, 0.22);
    s.line(32., "E6 2 C6 2 D6 2 E6 2 F6 2 D6 2 C6 2 B5 2 E6 2 C6 2 A5 2 C6 2 B5 2 F5 2 G#5 2 B5 2", I::Bell, 0.12);
    s.done(0.75, 0.22)
}
/// Slow, airy, D pentatonic.
pub fn wind_music() -> Vec<f32> {
    let mut s = Song::new(76., 64.);
    let ch = [["D3", "A3", "F#4"], ["B2", "F#3", "D4"], ["G2", "D3", "B3"], ["A2", "E3", "C#4"], ["D3", "A3", "F#4"], ["G2", "B3", "D4"], ["E3", "B3", "G4"], ["A2", "E3", "A3"]];
    for r in 0..2 {
        for (i, c) in ch.iter().enumerate() {
            let at = (r * 32 + i * 4) as f32;
            for n in c {
                s.note(at, 4., name(n), I::Pad, 0.13);
            }
            for (j, q) in [0, 1, 2, 1].iter().enumerate() {
                s.note(at + j as f32, 1., name(c[*q]) + 12., I::Uke, 0.09);
            }
        }
    }
    s.line(0., "F#5 1.5 E5 .5 D5 2 - 1 B4 1 D5 2 E5 1.5 D5 .5 B4 2 A4 3 - 1 F#5 1.5 A5 .5 B5 2 A5 1 F#5 1 D5 2 E5 1.5 F#5 .5 G5 1 E5 1 A5 3 - 1", I::Bell, 0.2);
    s.line(32., "D6 1 B5 1 A5 2 F#5 1 A5 1 B5 2 - 1 B5 1 D6 1 B5 1 A5 3 - 1 F#5 1 E5 1 D5 2 B4 1 D5 1 G5 2 E5 1.5 D5 .5 E5 1 F#5 1 D5 3 - 1", I::Bell, 0.17);
    s.done(1.5, 0.34)
}
/// A small bouncy waltz in F.
pub fn snail_music() -> Vec<f32> {
    let mut s = Song::new(126., 96.);
    let ch = [("F2", ["A3", "C4", "F4"]), ("C2", ["G3", "C4", "E4"]), ("D2", ["A3", "D4", "F4"]), ("A2", ["A3", "C4", "E4"]), ("Bb2", ["Bb3", "D4", "F4"]), ("F2", ["A3", "C4", "F4"]), ("G2", ["B3", "D4", "F4"]), ("C2", ["Bb3", "C4", "E4"])];
    for r in 0..4 {
        for (i, (b, c)) in ch.iter().enumerate() {
            let at = (r * 24 + i * 3) as f32;
            s.note(at, 1., name(b) + 12., I::Bass, 0.3);
            for q in [1., 2.] {
                for (j, n) in c.iter().enumerate() {
                    s.note(at + q + j as f32 * 0.03, 1., name(n), I::Uke, 0.1);
                }
            }
        }
    }
    let a = "C5 1 A4 1 C5 1 E5 2 C5 1 F5 1 E5 1 D5 1 C5 3 D5 1 F5 1 Bb5 1 A5 2 F5 1 G5 1 F5 1 D5 1 C5 2 - 1";
    let b = "A5 1 G5 1 F5 1 G5 2 E5 1 F5 1 E5 1 D5 1 E5 1 C5 2 D5 1.5 E5 .5 F5 1 C5 2 A4 1 B4 1 D5 1 G5 1 E5 2 - 1";
    s.line(0., a, I::Bell, 0.2);
    s.line(24., b, I::Bell, 0.2);
    s.line(48., a, I::Pizz, 0.26);
    s.line(72., b, I::Bell, 0.2);
    s.done(1., 0.2)
}

/// Very slow and soft, no beat: for the quiet games.
pub fn quiet_music() -> Vec<f32> {
    let mut s = Song::new(50., 64.);
    let ch = [["D3", "A3", "E4"], ["G2", "D3", "B3"], ["B2", "F#3", "D4"], ["A2", "E3", "B3"], ["D3", "A3", "F#4"], ["G2", "D3", "A3"], ["E3", "B3", "G4"], ["A2", "E3", "A3"]];
    for (i, c) in ch.iter().enumerate() {
        for (j, n) in c.iter().enumerate() {
            s.note((i * 8) as f32 + j as f32 * 0.7, 8., name(n), I::Pad, 0.13);
        }
    }
    s.line(4., "F#5 4 E5 2 D5 6 - 4 B4 4 A4 8 - 4 D5 3 E5 5 - 4 A4 6 - 6 F#5 2", I::Bell, 0.11);
    s.done(2., 0.4)
}
/// Warm evening walk, for the lamp and the mountain.
pub fn lamp_music() -> Vec<f32> {
    let mut s = Song::new(66., 64.);
    let ch = [["D3", "A3", "D4"], ["B2", "F#3", "D4"], ["G2", "D3", "B3"], ["A2", "E3", "A3"]];
    for r in 0..4 {
        for (i, c) in ch.iter().enumerate() {
            let at = (r * 16 + i * 4) as f32;
            for n in c {
                s.note(at, 4., name(n), I::Pad, 0.1);
            }
            for (j, q) in [0, 1, 2, 1].iter().enumerate() {
                s.note(at + j as f32, 1., name(c[*q]) + 12., I::Uke, 0.07);
            }
        }
    }
    s.line(0., "A4 2 B4 1 D5 1 E5 3 - 1 D5 2 B4 2 A4 3 - 1 F#4 1 A4 1 B4 2 D5 3 - 1 E5 2 D5 1 B4 1 A4 3 - 1", I::Bell, 0.15);
    s.line(32., "D5 2 E5 1 F#5 1 A5 3 - 1 F#5 2 E5 2 D5 3 - 1 B4 1 D5 1 E5 2 F#5 3 - 1 E5 2 D5 1 E5 1 D5 3 - 1", I::Bell, 0.13);
    s.done(1.5, 0.34)
}
/// Extra sounds for the quiet games.
pub fn quiet_effects() -> Vec<(&'static str, Vec<f32>)> {
    let mut v = vec![
        ("bowl", sweep(4.5, |_| 220., |t| 0.6 * (-3.2 * t).exp(), |p| sin(p) + 0.5 * sin(p * 2.71) * 0.7 + 0.25 * sin(p * 5.1) + 0.3 * sin(p * 1.003))),
        ("plip", sweep(0.16, |t| 420. + 700. * t * t, |t| 0.35 * (1. - t), sin)),
        ("plop", sweep(0.24, |t| 170. + 260. * t * t, |t| 0.6 * (1. - t), sin)),
        ("croak", sweep(0.3, |t| 130. + 30. * t, |t| 0.6 * (t * 3.14).sin() * (0.5 + 0.5 * (t * 90.).sin()), |p| tri(p) + 0.5 * tri(p * 2.))),
        ("dice", join(&[noise(0.05, |_| 0.6, |t| 0.8 * (1. - t)), noise(0.05, |_| 0.4, |t| 0.8 * (1. - t)), noise(0.06, |_| 0.5, |t| 0.7 * (1. - t))], 0.09)),
        ("light", join(&[bell(81., 0.7, 0.2), bell(88., 1.1, 0.2)], 0.1)),
    ];
    for (n, m) in [("n0", 62.), ("n1", 66.), ("n2", 69.), ("n3", 74.)] {
        v.push((n, bell(m, 1.1, 0.42)));
    }
    v
}

/// Walking tune of the valley: bamboo and plucked strings, G pentatonic.
pub fn valley_music() -> Vec<f32> {
    let mut s = Song::new(96., 64.);
    let ch = [("G2", ["B3", "D4"]), ("E2", ["B3", "E4"]), ("C3", ["C4", "E4"]), ("D3", ["A3", "D4"])];
    for r in 0..4 {
        for (i, (b, c)) in ch.iter().enumerate() {
            let at = (r * 16 + i * 4) as f32;
            s.note(at, 1., name(b), I::Bass, 0.22);
            s.note(at + 2.5, 1., name(b) + 7., I::Bass, 0.13);
            for (j, q) in [0.5, 1.5, 3., 3.5].iter().enumerate() {
                s.note(at + q, 0.5, name(c[j % 2]), I::Uke, 0.08);
            }
            s.note(at + 1., 0.2, 60., I::Snap, 0.03);
            s.note(at + 3., 0.2, 60., I::Snap, 0.03);
        }
    }
    s.line(0., "D5 1 E5 .5 G5 .5 E5 1 D5 1 B4 1.5 D5 .5 E5 2 G5 1 A5 .5 G5 .5 E5 1 D5 1 A4 1 B4 1 D5 2 - 32", I::Pizz, 0.2);
    s.line(16., "G5 .5 A5 .5 B5 1 A5 .5 G5 .5 E5 1 G5 1.5 E5 .5 D5 2 E5 .5 G5 .5 A5 1 G5 1 E5 1 D5 1 B4 .5 A4 .5 D5 2", I::Pizz, 0.2);
    s.line(32., "B4 1 D5 1 E5 2 G5 1 E5 1 D5 2 C5 1 E5 1 G5 2 A5 1 G5 1 D5 2", I::Bell, 0.13);
    s.line(48., "D5 1 E5 .5 G5 .5 E5 1 D5 1 B4 1.5 D5 .5 E5 2 G5 1 A5 .5 B5 .5 A5 1 G5 1 D5 1 E5 .5 D5 .5 G4 2", I::Pizz, 0.2);
    s.done(0.75, 0.25)
}
/// A walking tune for each place: 2 fire, 3 water, 4 wind, 5 sky, 6 light, 7 home.
pub fn land_music(n: usize) -> Vec<f32> {
    // (speed, beats in a bar, chords: bass and two notes, who plays, tune)
    let (bpm, bar, ch, lead, tune): (f32, usize, [(&str, [&str; 2]); 4], I, &str) = match n {
        2 => (112., 4, [("A2", ["C4", "E4"]), ("G2", ["B3", "D4"]), ("F2", ["A3", "C4"]), ("E2", ["B3", "E4"])], I::Pizz,
            "A4 .5 C5 .5 E5 .5 D5 .5 C5 1 A4 1 G4 .5 A4 .5 D5 1 B4 1 G4 1 A4 .5 C5 .5 F5 1 E5 .5 D5 .5 C5 1 E5 1.5 D5 .5 B4 1 - 1 E5 .5 G5 .5 A5 1 G5 .5 E5 .5 C5 1 D5 .5 B4 .5 G4 1 D5 1 B4 1 C5 .5 A4 .5 C5 .5 F5 .5 E5 1 C5 1 B4 1 D5 1 A4 2"),
        3 => (118., 3, [("F2", ["A3", "C4"]), ("D3", ["F3", "A3"]), ("Bb2", ["D4", "F4"]), ("C3", ["E3", "G3"])], I::Bell,
            "C5 2 A4 1 F5 2 E5 1 D5 1 F5 1 D5 1 C5 3 A4 1 C5 1 F5 1 D5 2 A4 1 Bb4 1 D5 1 G5 1 E5 3 F5 2 C5 1 A5 2 F5 1 G5 1 F5 1 D5 1 E5 2 C5 1 C5 1 A4 1 C5 1 D5 2 F5 1 F5 1 D5 1 Bb4 1 C5 3"),
        4 => (80., 4, [("D2", ["A3", "D4"]), ("C3", ["G3", "C4"]), ("Bb2", ["F3", "D4"]), ("A2", ["E3", "A3"])], I::Flute,
            "D5 1.5 F5 .5 A5 2 G5 1 E5 1 C5 2 D5 1 F5 1 D5 1 Bb4 1 A4 3 - 1 F5 1.5 G5 .5 A5 1 D6 1 C6 1 G5 1 E5 2 F5 1 D5 1 Bb4 1 D5 1 E5 1 C5 1 A4 1 - 1"),
        5 => (102., 4, [("C3", ["E4", "G4"]), ("G2", ["D4", "G4"]), ("A2", ["C4", "E4"]), ("F2", ["A3", "C4"])], I::Uke,
            "E5 .5 G5 .5 C6 1 - 1 G4 .5 C5 .5 D5 .5 G5 .5 B5 1 - 1 G4 .5 D5 .5 E5 .5 A5 .5 C6 1 B5 .5 A5 .5 G5 1 A5 1 F5 1 C5 1 - 1 C6 .5 G5 .5 E5 1 - 1 C5 .5 E5 .5 D5 1 B4 1 - 1 D5 1 C5 .5 E5 .5 A5 1 G5 .5 E5 .5 C5 1 F5 1 A5 1 G5 1 - 1"),
        6 => (58., 4, [("E2", ["B3", "G4"]), ("C3", ["G3", "E4"]), ("A2", ["E3", "C4"]), ("B2", ["F#3", "D4"])], I::Bell,
            "- 1 B5 1 G5 2 - 1 E5 1 G5 2 - 1 A5 1 E5 2 F#5 3 - 1 - 1 G5 1 B5 2 E6 2 D6 1 B5 1 - 1 C6 1 A5 2 B5 3 - 1"),
        _ => (72., 4, [("G2", ["B3", "D4"]), ("E3", ["G3", "B3"]), ("C3", ["E3", "G3"]), ("D3", ["F#3", "A3"])], I::Bell,
            "D5 1 G5 2 B5 1 A5 1 G5 1 E5 2 E5 1 G5 1 C6 2 B5 1 A5 1 D5 2 G5 1 B5 2 D6 1 B5 1 G5 1 E5 2 C5 1 E5 1 G5 1 E5 1 A5 1 F#5 1 G5 2"),
    };
    let b = bar as f32;
    let mut s = Song::new(bpm, b * 16.);
    for i in 0..16 {
        let at = i as f32 * b;
        let (r, c) = &ch[i % 4];
        s.note(at, b, name(r), I::Bass, 0.2);
        match n {
            2 => for (j, q) in [0.5, 1., 1.5, 2.5, 3., 3.5].iter().enumerate() {
                s.note(at + q, 0.4, name(c[j % 2]), I::Uke, 0.07);
                if j % 3 == 1 { s.note(at + q, 0.2, 60., I::Snap, 0.05); }
            },
            3 => for q in [1., 2.] { for m in c { s.note(at + q, 1., name(m), I::Uke, 0.07); } },
            5 => for (j, q) in [0., 0.5, 1., 1.5, 2., 2.5, 3., 3.5].iter().enumerate() { s.note(at + q, 0.4, name(c[j % 2]), I::Pizz, 0.05); },
            4 => {
                for m in c { s.note(at, b, name(m), I::Pad, 0.07); }
                for (j, q) in [1., 2., 2.5, 3.].iter().enumerate() { s.note(at + q, 0.8, name(c[j % 2]) + 12., I::Uke, 0.05); }
            }
            _ => for (j, m) in c.iter().enumerate() {
                s.note(at, b, name(m), I::Pad, 0.09);
                s.note(at + 1. + j as f32, 1., name(m) + 12., I::Uke, 0.05);
            },
        }
    }
    s.line(0., tune, lead, 0.17);
    if n != 3 {
        s.line(b * 8., tune, if lead == I::Bell { I::Uke } else { I::Bell }, 0.13);
    }
    s.done(if n == 2 || n == 5 { 0.75 } else { 1.5 }, 0.28)
}
/// Heard only while you sit: one flute over a low, steady tone.
pub fn flute_music() -> Vec<f32> {
    let mut s = Song::new(56., 48.);
    for i in 0..6 {
        for (n, v) in [("G2", 0.12), ("D3", 0.09), ("G3", 0.05)] {
            s.note(i as f32 * 8., 8., name(n), I::Pad, v);
        }
    }
    s.line(1., "D5 3 E5 1 G5 4 - 1 A5 2 G5 1 E5 1 D5 4 - 1 B4 2 D5 1 E5 1 D5 5 - 2 G4 2 A4 1 B4 1 D5 5 - 2 E5 1 D5 1 B4 1 A4 1 G4 5", I::Flute, 0.2);
    s.done(1.5, 0.42)
}
/// The worry sound of the tangles.
pub fn buzz_loop() -> Vec<f32> {
    let n = (SR * 2.) as usize;
    (0..n).map(|i| { let t = i as f32 / SR; let w = 1. + 0.02 * sin(t * 3.) + 0.012 * sin(t * 7.); (tri(t * 146. * w) * 0.3 + tri(t * 155. * w) * 0.25) * (0.55 + 0.45 * sin(t * 11.)) * ((t * 20.).min(1.)) * (((2. - t) * 20.).min(1.)) }).collect()
}
pub fn valley_effects() -> Vec<(&'static str, Vec<f32>)> {
    let mut v = vec![
        ("bowl", sweep(4.5, |_| 196., |t| 0.55 * (-3.2 * t).exp(), |p| sin(p) + 0.35 * sin(p * 2.71) + 0.2 * sin(p * 5.1) + 0.3 * sin(p * 1.003))),
        ("step", noise(0.07, |_| 0.16, |t| 0.8 * (1. - t))),
        ("dig", join(&[noise(0.13, |_| 0.22, |t| 1.6 * (1. - t)), noise(0.1, |_| 0.4, |t| 0.8 * (1. - t))], 0.1)),
        ("water", join(&[sweep(0.14, |t| 380. + 600. * t * t, |t| 0.4 * (1. - t), sin), sweep(0.16, |t| 300. + 700. * t * t, |t| 0.4 * (1. - t), sin), sweep(0.18, |t| 460. + 500. * t * t, |t| 0.35 * (1. - t), sin), noise(0.4, |_| 0.3, |t| 0.5 * (1. - t))], 0.09)),
        ("boom", sweep(0.9, |t| 62. - 14. * t, |t| 1.1 * (-4. * t).exp(), |p| sin(p) + 0.3 * tri(p))),
        ("light", join(&[bell(79., 0.7, 0.2), bell(86., 1.1, 0.2)], 0.1)),
        ("petal", join(&[bell(67., 0.9, 0.3), bell(71., 0.9, 0.3), bell(74., 0.9, 0.3), bell(79., 1.6, 0.36)], 0.16)),
        ("drum", sweep(0.4, |t| 120. - 50. * t, |t| 1.1 * (-6. * t).exp(), |p| sin(p) + 0.4 * tri(p * 1.5))),
        ("munch", join(&[noise(0.06, |_| 0.45, |t| 1.1 * (1. - t)), noise(0.06, |_| 0.4, |t| 1.1 * (1. - t)), noise(0.07, |_| 0.35, |t| 1. * (1. - t))], 0.16)),
        ("trumpet", join(&[sweep(0.35, |t| 310. + 190. * t, |t| 0.5 * (t * 3.14).sin(), |p| tri(p) + 0.5 * tri(p * 2.01)), sweep(1.0, |t| 520. + 60. * (t * 3.14).sin() + 14. * (t * 50.).sin(), |t| 0.55 * (t * 3.14).sin(), |p| tri(p) + 0.5 * tri(p * 2.01) + 0.2 * tri(p * 3.))], 0.3)),
    ];
    for (n, m) in [("n0", 62.), ("n1", 67.), ("n2", 71.), ("n3", 74.)] {
        v.push((n, bell(m, 1.1, 0.45)));
    }
    v
}
#[cfg(test)]
#[test]
fn sounds_are_clean() {
    for (n, v) in valley_effects().into_iter().chain([("valley", valley_music()), ("flute", flute_music()), ("buzz", buzz_loop()), ("fire", land_music(2)), ("water", land_music(3)), ("wind", land_music(4)), ("sky", land_music(5)), ("light", land_music(6)), ("home", land_music(7))]) {
        let peak = v.iter().fold(0f32, |a, b| a.max(b.abs()));
        println!("{n}: peak {peak:.2}");
        assert!(v.iter().all(|x| x.is_finite()) && peak > 0.02 && peak < 1.9, "{n} {peak}");
    }
}
