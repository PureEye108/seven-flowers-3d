//! Writes every piece of music and every sound as a WAV file, for the listening page.
use valley::music::*;
fn main() {
    let dir = std::env::args().nth(1).unwrap_or("/tmp/sounds".into());
    std::fs::create_dir_all(&dir).unwrap();
    let put = |n: &str, v: &[f32]| std::fs::write(format!("{dir}/{n}.wav"), wav(v, 1., 1.)).unwrap();
    let vol = [0.55, 0.95, 0.8, 0.85, 0.7];
    for n in 0..8 {
        let s = stems(n);
        let mix = |k: usize| -> Vec<f32> { (0..s[0].len()).map(|i| (0..k).map(|j| s[j][i] * vol[j]).sum::<f32>() * 1.25).collect() };
        put(&format!("music{n}_begin"), &mix(2));
        put(&format!("music{n}_full"), &mix(5));
        if n > 0 {
            put(&format!("place{n}"), &place(n).iter().map(|x| x * 3.).collect::<Vec<_>>());
            put(&format!("spot{n}"), &spot(n).iter().map(|x| x * 1.6).collect::<Vec<_>>());
        }
    }
    for n in 0..8 {
        let s = valley::raga::stems(n, None);
        let m = s[1].len();
        let v = [0.62, 1.0, 0.5, 0.6, 0.5];
        put(&format!("raga{n}"), &(0..m).map(|i| (0..5).map(|j| s[j][i % s[j].len()] * v[j]).sum::<f32>()).collect::<Vec<_>>());
    }
    put("sitting", &sitting());
    let f = footsteps();
    for (k, name) in ["grass", "wood", "water", "cloud"].iter().enumerate() {
        let mut v = vec![0f32; 22050 * 3];
        for i in 0..6 { for (j, x) in f[k * 3 + i % 3].1.iter().enumerate() { v[2000 + i * 10500 + j] += x * 1.3; } }
        put(&format!("steps_{name}"), &v);
    }
    for (n, v) in valley::synth::effects().into_iter().chain(valley::synth::valley_effects()) {
        if ["pop", "click", "light", "petal", "water", "dig", "munch", "hm", "whoosh", "boom", "trumpet", "bowl", "n0", "n1", "n2", "n3", "drum", "gust", "win", "plop", "squeak", "move", "back", "bump"].contains(&n) {
            std::fs::write(format!("{dir}/fx_{n}.wav"), valley::synth::wav(&v)).unwrap();
        }
    }
}
