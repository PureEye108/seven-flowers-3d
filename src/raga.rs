//! Eight ragas for a bamboo flute, played by code: slow lines, slides between the notes (meend), a tanpura below.
//! The melodies are our own. Every phrase uses only the notes of its raga (there is a test for this).
//! S r R g G m M P d D n N: small letters are the low notes, M is the high Ma. , = lower octave, ' = upper octave.
//! ~ = a long slide into the note, % = a slow swing (andolan), as in Bhairav.
use crate::music::{hz, room, tape, Rng, Tape, R};
use std::f32::consts::TAU;
pub struct Raga {
    pub name: &'static str,
    pub notes: &'static str,
    /// second string of the tanpura
    pub fifth: char,
    pub line: &'static str,
    /// the low flute
    pub low: &'static str,
}
pub const BEAT: f32 = 1.12;
pub const RAGAS: [Raga; 8] = [
    Raga { name: "Bhupali", notes: "SRGPD", fifth: 'P', low: "S 8 - 6 ,P 6 - 5 ,D 5 - 6 S 8 - 6 G 6 - 5 R 5 - 4 S 9 - 5",
        line: "- 2 ,D 1 S 3 - 1 S 1 R 1 G 4 - 2 G 1 R 1 G 1 P~ 3 G 1 R 1 S 4 - 3 G 1 P 1 D 3 P 2 - 2 G 1 P 1 D 1 S'~ 5 - 2 S' 1 D 1 P 1 G 2 R 1 G 3 - 2 P 1 G 1 R 1 S 1 ,D 2 S 5 - 4" },
    Raga { name: "Durga", notes: "SRmPD", fifth: 'P', low: "S 8 - 6 ,D 6 - 5 ,P 5 - 6 S 8 - 6 m 6 - 5 R 5 - 4 S 9 - 5",
        line: "- 2 S 1 R 1 m~ 3 R 2 S 1 ,D 1 S 4 - 3 R 1 m 1 P 4 - 2 m 1 P 1 D~ 3 m 2 R 3 - 2 m 1 P 1 D 1 S'~ 5 - 2 S' 1 D 2 P 1 D 1 m 3 R 2 - 2 m 1 R 1 P 2 m 1 R 1 ,D 2 S 5 - 4" },
    Raga { name: "Malkauns", notes: "SgmdnS", fifth: 'm', low: "S 8 - 6 ,m 6 - 5 ,d 5 - 6 S 8 - 6 m 6 - 5 g 5 - 4 S 9 - 5",
        line: "- 2 ,n 1 S 2 g 1 m~ 4 - 3 g 1 m 1 g 1 S 3 - 2 ,n 1 S 1 ,d 2 ,n 1 S 4 - 3 S 1 g 1 m 2 d~ 4 m 2 - 2 g 1 m 1 d 1 n 1 S'~ 5 - 2 S' 1 n 1 d 2 m 2 - 2 g 1 m 1 g 1 S 5 - 4" },
    Raga { name: "Kafi", notes: "SRgmPDn", fifth: 'P', low: "S 8 - 6 ,P 6 - 5 ,n 5 - 6 S 8 - 6 g 6 - 5 R 5 - 4 S 9 - 5",
        line: "- 2 S 1 R 1 g 2 m 1 P 4 - 2 m 1 P 1 g~ 2 R 3 - 2 R 1 g 1 m 1 P 1 D 1 P 3 - 2 m 1 P 1 D 1 n 1 S'~ 4 - 2 S' 1 n 1 D 1 P 3 - 2 D 1 P 1 m 1 P 1 g~ 2 R 2 - 2 R 1 g 1 R 1 ,n 1 S 5 - 4" },
    Raga { name: "Bhimpalasi", notes: "SRgmPDn", fifth: 'P', low: "S 8 - 6 ,P 6 - 5 ,n 5 - 6 S 8 - 6 m 6 - 5 g 5 - 4 S 9 - 5",
        line: "- 2 ,n 1 S 2 g~ 1 m 4 - 2 P 1 g~ 1 m 3 - 2 g 1 R 1 S 4 - 3 ,n 1 S 1 g 1 m 1 P 4 - 2 g 1 m 1 P 1 n 1 S'~ 5 - 2 n 1 D 1 P 3 - 2 m 1 P 1 g~ 2 m 1 g 1 R 1 S 5 - 4" },
    Raga { name: "Yaman", notes: "SRGMPDN", fifth: 'P', low: "S 8 - 6 ,P 6 - 5 ,N 5 - 6 S 8 - 6 G 6 - 5 R 5 - 4 S 9 - 5",
        line: "- 2 ,N 1 R 1 G 4 - 2 R 1 G 1 M 1 P~ 4 - 2 M 1 G 2 R 1 G 3 - 2 ,N 1 R 1 S 4 - 3 G 1 M 1 D 1 N~ 3 D 1 P 3 - 2 M 1 D 1 N 1 S'~ 5 - 2 N 1 D 1 P 2 M 1 G 3 - 2 G 1 R 1 ,N 1 R 1 S 5 - 4" },
    Raga { name: "Bhairav", notes: "SrGmPdN", fifth: 'P', low: "S 8 - 6 ,P 6 - 5 ,d 5 - 6 S 8 - 6 m 6 - 5 G 5 - 4 S 9 - 5",
        line: "- 2 S 1 G 1 m 2 r% 3 S 4 - 2 ,N 1 S 1 G 1 m 1 P 4 - 2 G 1 m 1 d% 3 P 3 - 3 m 1 P 1 d 1 N 1 S'~ 5 - 2 S' 1 N 1 d% 2 P 3 - 2 m 1 P 1 G 1 m 1 r% 3 S 5 - 4" },
    Raga { name: "Bhairavi", notes: "SrgmPdn", fifth: 'P', low: "S 8 - 6 ,P 6 - 5 ,d 5 - 6 S 8 - 6 m 6 - 5 g 5 - 4 S 9 - 5",
        line: "- 2 S 1 r 1 g 2 m 3 - 2 g 1 m 1 P 1 d~ 2 P 3 - 2 m 1 g~ 1 m 1 g 1 r 1 S 4 - 3 g 1 m 1 d 1 n 1 S'~ 5 - 2 S' 1 n 1 d 1 P 3 - 2 d 1 P 1 m 1 g~ 2 r 1 S 2 - 2 ,n 1 S 1 g 1 r 1 S 5 - 4" },
];
/// Sa of the big flute (an E bansuri)
const SA: f32 = 64.;
fn half(c: char) -> f32 {
    "SrRgGmMPdDnN".find(c).expect("a note of the scale") as f32
}
/// (note above Sa in half tones, beats, how it is reached)
fn read(s: &str) -> Vec<(Option<f32>, f32, u8)> {
    let w: Vec<&str> = s.split_whitespace().collect();
    w.chunks(2).map(|c| {
        let b = c[1].parse().unwrap();
        if c[0] == "-" { return (None, b, 0); }
        let mut m = 0.;
        let mut how = 0;
        for q in c[0].chars() { match q { ',' => m -= 12., '\'' => m += 12., '~' => how = 1, '%' => how = 2, q => m += half(q) } }
        (Some(m), b, how)
    }).collect()
}
pub fn seconds(r: &Raga) -> f32 {
    read(r.line).iter().map(|x| x.1).sum::<f32>() * BEAT
}
/// A long bamboo flute. One breath from rest to rest.
fn bansuri(t: &mut Tape, line: &str, sa: f32, v: f32, seed: u32) {
    let l = read(line);
    let mut r = Rng(seed | 1);
    let (mut at, mut i) = (0., 0);
    while i < l.len() {
        if l[i].0.is_none() {
            at += l[i].1 * BEAT;
            i += 1;
            continue;
        }
        let mut parts = vec![];
        let mut len = 0.;
        while i < l.len() && l[i].0.is_some() {
            parts.push((len, sa + l[i].0.unwrap(), l[i].2, l[i].1 * BEAT));
            len += l[i].1 * BEAT;
            i += 1;
        }
        let n = ((len + 0.5) * R) as usize;
        // the breath comes from just below the first note
        let (mut p, mut f) = (0f32, parts[0].1 - 1.0);
        let (mut b1, mut b2, mut amp, mut k, mut since) = (0f32, 0f32, 0f32, 0usize, 0f32);
        let mut buf = Vec::with_capacity(n);
        for q in 0..n {
            let s = q as f32 / R;
            while k + 1 < parts.len() && s >= parts[k + 1].0 {
                k += 1;
                since = 0.;
            }
            since += 1. / R;
            let (_, to, how, long) = parts[k];
            let slow = match how { 1 => 0.19, 2 => 0.13, _ => 0.055 };
            f += (to - f) / (R * slow);
            // the longer the note, the more it lives
            let live = ((since - 0.7) / 1.4).clamp(0., 1.) * (long / 3.).min(1.);
            let vib = 0.13 * live * (TAU * 4.6 * s).sin() + if how == 2 { 0.42 * (since * 1.6).min(1.) * (TAU * 0.95 * since).sin() } else { 0. };
            let h = hz(f + vib);
            p = (p + h / R).fract();
            // every breath swells and gets thinner at its end
            let arc = 0.78 + 0.22 * (std::f32::consts::PI * (s / len).min(1.)).sin();
            let want = if s < len { arc * (0.93 + 0.07 * (TAU * 4.6 * s + 0.6).sin() * live) - 0.07 * (-since * 8.).exp() } else { 0. };
            amp += (want - amp) / (R * if want > amp { 0.13 } else { 0.17 });
            let w = TAU * h / R;
            b1 += w * (r.n() - b2 - b1 * 0.42);
            b2 += w * b1;
            let a = p * TAU;
            let tone = a.sin() + (0.30 * (2. * a + 0.2).sin() + 0.13 * (3. * a + 0.4).sin()) * amp + 0.035 * (4. * a).sin() * amp * amp;
            buf.push(v * amp * (tone * 0.72 + b1 * 0.060 + r.n() * 0.012 * (1. + 2. * (-since * 14.).exp())));
        }
        t.add(at, buf.into_iter());
        at += len;
    }
}
/// Four strings, one after another; each string opens like a small fan of overtones.
fn tanpura(fifth: char) -> Vec<f32> {
    let step = 1.4;
    let mut t = tape(step * 4. * 4.);
    let low = SA - 24.;
    let l = [low + half(fifth), low + 12., low + 12., low];
    for k in 0..16 {
        let m = l[k % 4] + if k % 4 == 2 { 0.035 } else { 0. };
        let v = [0.085, 0.080, 0.080, 0.105][k % 4];
        let n = (6.5 * R) as usize;
        let mut buf = vec![0f32; n];
        for h in 1..=16 {
            let f = hz(m) * h as f32 * (1. + 0.00006 * (h * h) as f32);
            if f > 7000. { break; }
            // turning pointer instead of a sine for each step: quick on phones
            let (s0, c0) = (TAU * f / R).sin_cos();
            let (mut x, mut y) = (1f32, 0f32);
            let late = 0.018 * h as f32;
            let top = 1. / (h as f32).powf(0.72);
            for (i, b) in buf.iter_mut().enumerate() {
                let q = i as f32 / R;
                let e = (q / (0.006 + late)).min(1.) * (-q * (0.42 + 0.055 * h as f32)).exp();
                *b += y * e * top;
                (x, y) = (x * c0 - y * s0, x * s0 + y * c0);
            }
        }
        for (i, b) in buf.iter_mut().enumerate() { *b *= v * ((n - i) as f32 / R).min(1.); }
        t.add(k as f32 * step, buf.into_iter());
    }
    room(t, 0.35)
}
/// The five instruments: tanpura, flute, soft strings, a small harp (swarmandal), a low flute.
/// `had`: the tanpura that already plays; if it is the right one, it and the strings simply go on (empty here).
pub fn stems(n: usize, had: Option<char>) -> Vec<Vec<f32>> {
    let g = &RAGAS[n.min(7)];
    let goes_on = had == Some(g.fifth);
    let mut o = vec![if goes_on { vec![] } else { tanpura(g.fifth) }];
    let mut t = tape(seconds(g));
    bansuri(&mut t, g.line, SA, 0.32, 501 + n as u32);
    o.push(room(t, 0.60));
    // strings hold only the two tones of the tanpura
    if goes_on { o.push(vec![]) } else {
    let mut t = tape(24.);
    for (k, m) in [(0, SA - 12.), (1, SA - 12. + half(g.fifth)), (2, SA), (3, SA - 12. + half(g.fifth))] {
        crate::music::strings(&mut t, k as f32 * 6., 6.4, m, 0.10);
        crate::music::strings(&mut t, k as f32 * 6., 6.4, SA - 24., 0.06);
    }
    o.push(room(t, 0.5));
    }
    let mut t = tape(30.);
    let mut r = Rng(88 + n as u32);
    for (j, at) in [1.5f32, 11., 19.5].into_iter().enumerate() {
        let l: Vec<f32> = [0., 12.].iter().flat_map(|o| g.notes.chars().map(move |c| half(c) + o)).collect();
        let l = &l[j..(j + 8 + j).min(l.len())];
        for (i, m) in l.iter().enumerate() {
            let i = if j == 1 { l.len() - 1 - i } else { i };
            crate::music::harp(&mut t, at + i as f32 * (0.15 + 0.02 * r.u()), SA + m, 0.10 + 0.03 * r.u(), &mut r);
        }
    }
    o.push(room(t, 0.6));
    let mut t = tape(read(g.low).iter().map(|x| x.1).sum::<f32>() * BEAT);
    bansuri(&mut t, g.low, SA - 12., 0.17, 911 + n as u32);
    o.push(room(t, 0.65));
    o
}
#[cfg(test)]
#[test]
fn ragas_are_clean() {
    for (n, g) in RAGAS.iter().enumerate() {
        for l in [g.line, g.low] {
            for w in l.split_whitespace().step_by(2).filter(|w| *w != "-") {
                let c = w.chars().find(|c| c.is_alphabetic()).unwrap();
                assert!(g.notes.contains(c), "{}: {w} is not in the raga", g.name);
            }
        }
        assert!(g.notes.contains(g.fifth), "{}", g.name);
        let t = std::time::Instant::now();
        let s = stems(n, None);
        println!("{} {:.0} s, made in {:?}", g.name, seconds(g), t.elapsed());
        for (i, v) in s.iter().enumerate() {
            let peak = v.iter().fold(0f32, |a, b| a.max(b.abs()));
            let rms = (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt();
            let jump = (v[0] - v[v.len() - 1]).abs();
            let big = v.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0f32, f32::max);
            println!("  {i}: {:.0} s peak {peak:.2} rms {rms:.3} seam {jump:.4} step {big:.3}", v.len() as f32 / R);
            assert!(v.iter().all(|x| x.is_finite()) && peak < 1.2 && peak > 0.02, "{} {i}", g.name);
            assert!(jump <= big * 1.2 + 0.01);
        }
        if let Ok(d) = std::env::var("WAVS") {
            let m = s.iter().map(|v| v.len()).max().unwrap();
            let mix: Vec<f32> = (0..m).map(|i| s[0][i % s[0].len()] * 0.5 + s[1][i % s[1].len()] * 0.95 + s[2][i % s[2].len()] * 0.5 + s[3][i % s[3].len()] * 0.6 + s[4][i % s[4].len()] * 0.6).collect();
            std::fs::write(format!("{d}/{n}.wav"), crate::music::wav(&mix, 1., 1.)).unwrap();
        }
    }
}
