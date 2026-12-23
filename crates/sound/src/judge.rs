//! Figures about a sound, for whoever makes sounds and cannot hear them: how loud it is to
//! an ear, how far it swings, at which pitches it lies, and whether it clicks.

use std::f32::consts::{PI, TAU};

/// How loud a sound that goes on is to an ear, in LUFS (ITU-R BS.1770-4): high notes count
/// for more and the lowest for nothing, and what is silent is left out.
pub fn loudness(samples: &[f32], rate: f32) -> f32 {
    let heard = weighted(samples, rate);
    let each = ((rate * 0.4) as usize).max(1);
    let mean = |b: &[f32]| b.iter().map(|s| s * s).sum::<f32>() / each as f32;
    if heard.len() < each { return lufs(mean(&heard)); }
    let blocks: Vec<f32> = (0..=heard.len() - each).step_by(each / 4).map(|i| mean(&heard[i..i + each])).collect();
    let over = |least: f32| {
        let loud: Vec<f32> = blocks.iter().copied().filter(|b| lufs(*b) > least).collect();
        loud.iter().sum::<f32>() / loud.len().max(1) as f32
    };
    let first = over(-70.0);
    lufs(over(lufs(first) - 10.0))
}

/// How loud a single sound is: its loudest four tenths of a second. What lies beyond its ends
/// is silence.
pub fn loudest(samples: &[f32], rate: f32) -> f32 {
    let heard = weighted(samples, rate);
    let each = ((rate * 0.4) as usize).max(1);
    let hop = (each / 40).max(1);
    let most = (0..heard.len().max(1)).step_by(hop).map(|i| heard[i..(i + each).min(heard.len())].iter().map(|s| s * s).sum::<f32>()).fold(0.0, f32::max);
    lufs(most / each as f32)
}

fn lufs(power: f32) -> f32 { -0.691 + 10.0 * power.max(1e-12).log10() }

/// As the head and the ear take it: a shelf of four decibels above 1,700 hertz, and nothing
/// below 38.
fn weighted(samples: &[f32], rate: f32) -> Vec<f32> {
    let k = (PI * 1_681.974_5 / rate).tan();
    let (q, up) = (0.707_175_2, 10f32.powf(3.999_843_8 / 20.0));
    let mid = up.powf(0.499_666_77);
    let a = 1.0 + k / q + k * k;
    let shelf = ([(up + mid * k / q + k * k) / a, 2.0 * (k * k - up) / a, (up - mid * k / q + k * k) / a], [2.0 * (k * k - 1.0) / a, (1.0 - k / q + k * k) / a]);
    let k = (PI * 38.135_47 / rate).tan();
    let q = 0.500_327;
    let a = 1.0 + k / q + k * k;
    let floor = ([1.0, -2.0, 1.0], [2.0 * (k * k - 1.0) / a, (1.0 - k / q + k * k) / a]);
    let mut out = samples.to_vec();
    for (b, a) in [shelf, floor] {
        let (mut z1, mut z2) = (0.0f32, 0.0f32);
        for s in &mut out {
            let x = *s;
            let y = b[0] * x + z1;
            z1 = b[1] * x - a[0] * y + z2;
            z2 = b[2] * x - a[1] * y;
            *s = y;
        }
    }
    out
}

pub fn decibels(swing: f32) -> f32 { 20.0 * swing.abs().max(1e-6).log10() }

/// How strong each pitch is in a stretch of sound, from nought to half the rate, in `n / 2`
/// steps; `n` is a power of two. The stretch begins and ends softly, so that its edges are
/// not heard as a click.
pub fn pitches(samples: &[f32], n: usize) -> Vec<f32> {
    let mut re: Vec<f32> = (0..n).map(|i| samples.get(i).copied().unwrap_or(0.0) * (0.5 - 0.5 * (TAU * i as f32 / n as f32).cos())).collect();
    let mut im = vec![0.0f32; n];
    turn(&mut re, &mut im);
    // A tone of full swing comes out as 1.
    let whole = 4.0 / n as f32;
    (0..n / 2).map(|i| (re[i] * re[i] + im[i] * im[i]).sqrt() * whole).collect()
}

/// The quick Fourier sum, in place.
fn turn(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    debug_assert!(n.is_power_of_two());
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 { j ^= bit; bit >>= 1; }
        j |= bit;
        if i < j { re.swap(i, j); im.swap(i, j); }
    }
    let mut long = 2;
    while long <= n {
        let half = long / 2;
        let ways: Vec<(f32, f32)> = (0..half).map(|k| { let w = -TAU * k as f32 / long as f32; (w.cos(), w.sin()) }).collect();
        for from in (0..n).step_by(long) {
            for (k, (c, s)) in ways.iter().enumerate() {
                let (a, b) = (from + k, from + k + half);
                let (x, y) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
                (re[b], im[b]) = (re[a] - x, im[a] - y);
                re[a] += x;
                im[a] += y;
            }
        }
        long *= 2;
    }
}

/// How the strength of a whole sound is spread over the pitches: the sum of the squares in
/// each of `n / 2` steps, over the length of it.
pub fn spread(samples: &[f32], n: usize) -> Vec<f32> {
    let mut all = vec![0.0f32; n / 2];
    let mut at = 0;
    while at < samples.len() {
        for (a, p) in all.iter_mut().zip(pitches(&samples[at..], n)) { *a += p * p; }
        at += n / 2;
    }
    all
}

/// The pitch below which this share of the strength lies, hertz.
pub fn below(spread: &[f32], rate: f32, share: f32) -> f32 {
    let all: f32 = spread.iter().sum();
    let mut sum = 0.0;
    for (i, p) in spread.iter().enumerate() {
        sum += p;
        if sum >= all * share { return (i as f32 + 0.5) * rate * 0.5 / spread.len() as f32; }
    }
    rate * 0.5
}

/// Which share of the strength lies between two pitches.
pub fn between(spread: &[f32], rate: f32, from: f32, to: f32) -> f32 {
    let hz = rate * 0.5 / spread.len() as f32;
    let all: f32 = spread.iter().sum();
    spread.iter().enumerate().filter(|(i, _)| (from..=to).contains(&((*i as f32 + 0.5) * hz))).map(|p| p.1).sum::<f32>() / all.max(1e-20)
}

/// What is left of a sound out of the loudspeaker of a small computer, which gives almost
/// nothing below two hundred hertz.
pub fn small(samples: &[f32], rate: f32) -> Vec<f32> {
    let mut out = samples.to_vec();
    // Twelve decibels an octave, twice.
    let w = TAU * 200.0 / rate;
    let (c, a) = (w.cos(), w.sin() / (2.0 * 0.707));
    let (b0, b1, a1, a2) = ((1.0 + c) / 2.0 / (1.0 + a), -(1.0 + c) / (1.0 + a), -2.0 * c / (1.0 + a), (1.0 - a) / (1.0 + a));
    for _ in 0..2 {
        let (mut z1, mut z2) = (0.0f32, 0.0f32);
        for s in &mut out {
            let x = *s;
            let y = b0 * x + z1;
            z1 = b1 * x - a1 * y + z2;
            z2 = b0 * x - a2 * y;
            *s = y;
        }
    }
    out
}

/// Seconds at which a sound is cut off: a corner far sharper than all that came just before,
/// after which there is less than there was. A blow has a sharp corner too, but there is
/// more after it.
pub fn cuts(samples: &[f32], rate: f32) -> Vec<f32> {
    let near = (rate * 0.008) as usize;
    if samples.len() < near * 3 { return Vec::new(); }
    let bend: Vec<f32> = samples.windows(3).map(|w| (w[2] - 2.0 * w[1] + w[0]).powi(2)).collect();
    // Sums from the beginning, so that any stretch can be had at once.
    let sums = |of: &mut dyn Iterator<Item = f32>| { let mut all = vec![0.0f64]; for x in of { all.push(all[all.len() - 1] + f64::from(x)); } all };
    let (bends, loud) = (sums(&mut bend.iter().copied()), sums(&mut samples.iter().map(|s| s * s)));
    let mean = |s: &[f64], a: usize, b: usize| ((s[b] - s[a]) / (b - a) as f64) as f32;
    let mut out: Vec<f32> = Vec::new();
    for i in near..bend.len() - near {
        // The step of a sixteen-bit number is no corner.
        if bend[i] < 1e-7 { continue; }
        let (before, after) = (mean(&bends, i - near, i - 2), mean(&bends, i + 3, i + near));
        if bend[i] > 200.0 * before.max(after) && mean(&loud, i + 2, i + near) < 0.6 * mean(&loud, i - near, i) {
            let at = i as f32 / rate;
            if out.last().is_none_or(|last| at - last > 0.01) { out.push(at); }
        }
    }
    out
}

/// How sharp the sharpest corner near a place is against the corners round about, as a
/// ratio. In noise the sharpest of a few hundred is four or five times the usual one. A
/// click, where one sound is cut and another begins, is twenty times it or more.
pub fn corner(samples: &[f32], at: usize, near: usize) -> f32 {
    let from = at.saturating_sub(near).max(1);
    let to = (at + near).min(samples.len().saturating_sub(1));
    if from >= to { return 0.0; }
    let bend = |i: usize| (samples[i + 1] - 2.0 * samples[i] + samples[i - 1]).abs();
    let sharpest = (from..to).map(bend).fold(0.0, f32::max);
    let (a, b) = (at.saturating_sub(near * 12).max(1), (at + near * 12).min(samples.len() - 1));
    let usual = ((a..b).filter(|i| !(from..to).contains(i)).map(|i| { let b = bend(i); b * b }).sum::<f32>() / (b - a).saturating_sub(to - from).max(1) as f32).sqrt();
    // The step of a sixteen-bit number is no corner.
    sharpest / usual.max(4.0 / 32768.0)
}
