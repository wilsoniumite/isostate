//! Whatever has a throat and is no songbird: beasts of the yard, gulls, a dog, and people.
//!
//! A throat is a buzz behind a pipe. How fast the cords swing gives the pitch, and the
//! length of the pipe the resonances: one of 40 centimetres, a cow's, at 215, 640 and 1,070
//! hertz (an odd number of quarter waves), a man's of 17 at 500, 1,500 and 2,500.

use super::{Comes, EVENT_LOUD, LOW, MID, Made, laid, short_of, strewn};
use crate::tape::*;
use base::Chance;
use std::f32::consts::{PI, TAU};

fn u(l: Chance, n: i64) -> f32 { l.nth(n).unit() as f32 }

/// The first resonances of a pipe that is shut at the cords and open at the mouth.
fn pipe(cm: f32, wide: f32, loud: &[f32]) -> Vec<(f32, f32, f32)> {
    loud.iter().enumerate().map(|(n, l)| { let hz = 34_300.0 / (4.0 * cm) * (2 * n + 1) as f32; (hz, wide * (1.0 + 0.5 * n as f32) * hz.sqrt() / 20.0, *l) }).collect()
}

/// Begins behind a shut mouth, opens, and sinks at the end.
fn cow(l: Chance) -> Tape {
    let long = between(l.why("long"), 1.3, 2.1);
    let hz = between(l.why("hz"), 105.0, 140.0);
    let shake = wander(l, "shake", 7.0);
    let buzz = throat(LOW, long, |t| { let x = t / long; hz * (0.78 + 0.34 * step(0.0, 0.35, x) - 0.24 * step(0.65, 1.0, x)) * (0.985 + 0.03 * shake.at(t)) }, 0.16, l.why("cords"));
    let opens = move |t: f32| step(0.12, 0.45, t / long) * (1.0 - 0.6 * step(0.75, 1.0, t / long));
    let shut = mouth(&buzz, &[(230.0, 90.0, 1.0), (640.0, 160.0, 0.08)]).shaped(|t| 1.0 - 0.6 * opens(t));
    let open = mouth(&buzz, &pipe(38.0, 90.0, &[0.9, 0.8, 0.45, 0.2, 0.08])).shaped(opens);
    shut.with(&open, 1.0).faded(0.09, 0.28).from_afar(70.0).echoing(0.4, 14.0, 1800.0, 0.14)
}

/// The bleat is broken eight or nine times a second.
fn sheep(l: Chance) -> Tape {
    let long = between(l.why("long"), 0.65, 1.1);
    let lamb = u(l, 1) < 0.35;
    let hz = if lamb { between(l.why("hz"), 330.0, 400.0) } else { between(l.why("hz"), 165.0, 215.0) };
    let beat = between(l.why("beat"), 7.8, 9.4);
    let buzz = throat(MID, long, |t| hz * (1.05 - 0.13 * t / long + 0.045 * (TAU * beat * t).sin()), 0.28, l.why("cords"));
    let cm = if lamb { 14.0 } else { 19.0 };
    mouth(&buzz, &pipe(cm, 110.0, &[0.6, 1.0, 0.6, 0.25])).shaped(|t| 0.62 + 0.38 * (TAU * beat * t).sin()).faded(0.05, 0.16).from_afar(60.0).echoing(0.35, 14.0, 2200.0, 0.12)
}

/// "Bok, bok, bok", and now and then the long one after an egg.
fn hen(l: Chance) -> Tape {
    let mut out = Tape::silent(MID, 0.05);
    let mut at = 0.0;
    let egg = u(l, 1) < 0.3;
    for n in 0..between(l.why("many"), 3.0, 7.0) as i64 {
        let one = l.why("bok").nth(n);
        let last = egg && n == 2;
        let long = if last { 0.38 } else { between(one.nth(1), 0.06, 0.11) };
        let hz = between(one.nth(2), 330.0, 420.0);
        let buzz = throat(MID, long, |t| { let x = t / long; if last { hz * (1.2 + 0.7 * step(0.0, 0.3, x) - 0.35 * step(0.6, 1.0, x)) } else { hz * (0.9 + 0.25 * (PI * x).sin()) } }, 0.2, one.why("cords"));
        let bok = mouth(&buzz, &pipe(11.0, 160.0, &[1.0, 0.55, 0.2])).faded(0.012, 0.035);
        out.lay_and_grow(&bok, at, if last { 0.85 } else { between(one.nth(3), 0.4, 0.75) });
        at += long + between(one.nth(4), 0.09, 0.28);
    }
    out.from_afar(25.0)
}

/// Four cries: two short, a high one, and a long one that sinks.
fn cock(l: Chance) -> Tape {
    let mut out = Tape::silent(MID, 0.05);
    let k = between(l.why("hz"), 0.93, 1.07);
    let mut at = 0.0;
    for (n, (long, from, top, to, loud)) in [(0.17, 420.0, 560.0, 540.0, 0.6), (0.13, 600.0, 680.0, 650.0, 0.7), (0.34, 700.0, 900.0, 830.0, 1.0), (0.80, 800.0, 860.0, 520.0, 0.95)].into_iter().enumerate() {
        let buzz = throat(MID, long, |t| { let x = t / long; k * if x < 0.35 { glide(from, top, x / 0.35) } else { glide(top, to, ((x - 0.35) / 0.65).powf(1.6)) } }, 0.14, l.why("cords").nth(n as i64));
        let cry = mouth(&buzz, &[(820.0, 420.0, 0.8), (1700.0, 600.0, 1.0), (2700.0, 800.0, 0.7), (3900.0, 900.0, 0.25)]).faded(0.02, if n == 3 { 0.25 } else { 0.04 });
        out.lay_and_grow(&cry, at, loud);
        at += long + 0.045;
    }
    out.from_afar(90.0).echoing(0.5, 18.0, 2200.0, 0.2)
}

/// Pulses so slow that each is heard by itself.
fn pig(l: Chance) -> Tape {
    let mut out = Tape::silent(LOW, 0.05);
    let mut at = 0.0;
    for n in 0..between(l.why("many"), 2.0, 5.0) as i64 {
        let one = l.why("grunt").nth(n);
        let long = between(one.nth(1), 0.14, 0.30);
        let hz = between(one.nth(2), 55.0, 80.0);
        let buzz = throat(LOW, long, |_| hz, 0.6, one.why("cords"));
        let breath = Tape::noise(LOW, long, one.why("breath")).times(0.35);
        let grunt = mouth(&buzz.with(&breath, 1.0), &[(300.0, 140.0, 1.0), (850.0, 300.0, 0.6), (1700.0, 500.0, 0.2)]).faded(0.02, 0.07);
        out.lay_and_grow(&grunt, at, between(one.nth(3), 0.6, 1.0));
        at += long + between(one.nth(4), 0.12, 0.5);
    }
    out.from_afar(40.0)
}

pub(super) fn farmyard(luck: Chance) -> Made {
    let comes = |takes, many, every, loud| Comes { takes, many, every, loud, differ: 0.05 };
    laid(luck, vec![], vec![
        strewn(luck, "hen", comes(5, 3, 7.0, [0.22, 0.6]), hen),
        strewn(luck, "cow", comes(3, 2, 21.0, [0.45, 0.9]), cow),
        strewn(luck, "sheep", comes(4, 3, 14.0, [0.3, 0.7]), sheep),
        strewn(luck, "cock", comes(2, 1, 37.0, [0.55, 0.7]), cock),
        strewn(luck, "pig", comes(3, 1, 13.0, [0.35, 0.6]), pig),
    ])
}

/// Herring gull: a cry that leaps up and sinks, with a throat that lets the overtones at
/// two to four kilohertz through. One, a few, or the long laugh that quickens.
fn gull(l: Chance) -> Tape {
    let laugh = u(l, 1) < 0.4;
    let many = if laugh { between(l.why("many"), 6.0, 9.0) } else { between(l.why("many"), 1.0, 4.0) } as i64;
    let k = between(l.why("hz"), 0.92, 1.1);
    let mut out = Tape::silent(MID, 0.05);
    let mut at = 0.0;
    for n in 0..many {
        let one = l.why("cry").nth(n);
        let x = n as f32 / many.max(2) as f32;
        let long = if laugh { 0.30 - 0.12 * x } else { between(one.nth(1), 0.30, 0.55) };
        let (from, top, to) = if laugh { (850.0, 1250.0 - 200.0 * x, 780.0) } else { (760.0, between(one.nth(2), 1250.0, 1500.0), 820.0) };
        let buzz = throat(MID, long, |t| { let x = t / long; k * if x < 0.28 { glide(from, top, step(0.0, 0.28, x)) } else { glide(top, to, ((x - 0.28) / 0.72).powf(0.9)) } }, 0.10, one.why("cords"));
        let cry = mouth(&buzz, &[(1150.0, 600.0, 0.9), (2500.0, 900.0, 0.9), (3600.0, 1000.0, 0.45)]).faded(0.025, long * 0.35);
        out.lay_and_grow(&cry, at, if laugh { 0.6 + 0.4 * (PI * x).sin() } else { between(one.nth(3), 0.7, 1.0) });
        at += long + if laugh { 0.05 } else { between(one.nth(4), 0.12, 0.5) };
    }
    out.from_afar(110.0).echoing(0.5, 22.0, 2500.0, 0.13)
}

pub(super) fn gulls(luck: Chance) -> Made { short_of(luck, 6, EVENT_LOUD, gull) }

/// A bark is torn: the cords do not close in order. A sixth of a second, and mostly in twos
/// and threes.
pub(super) fn bark(l: Chance) -> Tape {
    let mut out = Tape::silent(LOW, 0.05);
    let size = between(l.why("size"), 0.85, 1.2);
    let mut at = 0.0;
    for n in 0..between(l.why("many"), 1.0, 4.0) as i64 {
        let one = l.why("bark").nth(n);
        let long = between(one.nth(1), 0.13, 0.19);
        let buzz = throat(LOW, long, |t| { let x = t / long; size * (380.0 + 190.0 * (PI * (x * 1.15).min(1.0)).sin()) }, 0.5, one.why("cords"));
        let breath = Tape::noise(LOW, long, one.why("breath")).times(0.3);
        let bark = mouth(&buzz.with(&breath, 1.0), &[(560.0 * size, 260.0, 0.9), (1250.0 * size, 420.0, 1.0), (2300.0 * size, 700.0, 0.35)]).faded(0.012, 0.07);
        out.lay_and_grow(&bark, at, between(one.nth(3), 0.75, 1.0));
        at += long + between(one.nth(4), 0.12, 0.34);
    }
    out.from_afar(120.0).echoing(0.45, 20.0, 1800.0, 0.22)
}

pub(super) fn dog(luck: Chance) -> Made { short_of(luck, 5, EVENT_LOUD, bark) }

// -------------------------------------------------------------------- people

/// Where the first three resonances of a man's mouth lie for some vowels (Peterson and
/// Barney, 1952). A woman's lie a sixth higher.
const VOWELS: [[f32; 3]; 9] = [
    [270.0, 2290.0, 3010.0], [390.0, 1990.0, 2550.0], [530.0, 1840.0, 2480.0], [660.0, 1720.0, 2410.0], [730.0, 1090.0, 2440.0],
    [570.0, 840.0, 2410.0], [440.0, 1020.0, 2240.0], [300.0, 870.0, 2240.0], [640.0, 1190.0, 2390.0],
];

/// Somebody talks, and says nothing: four or five vowels a second with lips and tongue
/// between them, in sentences of one to three seconds whose tune sinks, and pauses.
pub(super) fn talk(rate: f32, seconds: f32, l: Chance) -> Tape {
    let woman = u(l, 1) < 0.5;
    let (base, k) = if woman { (between(l.why("hz"), 180.0, 235.0), 1.17) } else { (between(l.why("hz"), 95.0, 140.0), 1.0) };
    // What is said: when each vowel begins, how long it is, which it is and how high.
    let mut said: Vec<(f32, f32, usize, f32)> = Vec::new();
    let mut at = u(l, 2) * 1.2 - 0.8;
    let mut n = 0i64;
    while at < seconds {
        let many = 4 + (u(l.why("words"), n) * 9.0) as i64;
        for m in 0..many {
            let one = l.why("vowel").nth(n * 100 + m);
            let long = between(one.nth(1), 0.12, 0.27);
            let x = m as f32 / many as f32;
            said.push((at, long, (u(one, 2) * VOWELS.len() as f32) as usize, base * (1.14 - 0.26 * x) * between(one.nth(3), 0.9, 1.14)));
            at += long;
        }
        n += 1;
        at += between(l.why("pause").nth(n), 0.35, 1.8);
    }
    let mut which = 0;
    let mut hz = base;
    let buzz = throat(rate, seconds, |t| {
        while which + 1 < said.len() && said[which + 1].0 <= t { which += 1; }
        hz += (said[which].3 - hz) * 0.0012 * 16_000.0 / rate;
        hz
    }, 0.12, l.why("cords")).dull(700.0);
    let breath = Tape::noise(rate, seconds, l.why("breath")).times(0.05);
    let buzz = buzz.with(&breath, 1.0);
    let mut out = Tape::silent(rate, seconds);
    for room in 0..3 {
        let mut which = 0;
        let mut now = 500.0 * (2 * room + 1) as f32;
        let formant = buzz.clone().swept(|t| {
            while which + 1 < said.len() && said[which + 1].0 <= t { which += 1; }
            now += (VOWELS[said[which].2][room] * k - now) * 0.02;
            now
        }, [5.0, 9.0, 12.0][room]);
        out.lay(&formant, 0.0, [1.0, 0.65, 0.35][room]);
    }
    let mut which = 0;
    out.shaped(move |t| {
        while which + 1 < said.len() && said[which + 1].0 <= t { which += 1; }
        let (from, long, _, _) = said[which];
        let x = (t - from) / long;
        if !(0.0..=1.0).contains(&x) { return 0.0; }
        // Lips and tongue: every vowel comes out of a small silence.
        (0.12 + 0.88 * step(0.0, 0.3, x) * (1.0 - 0.55 * step(0.7, 1.0, x))) * if x > 0.98 { 0.5 } else { 1.0 }
    }).dull(3500.0)
}

/// Many of them, from across a square. No word of it can be made out.
pub(super) fn crowd(seconds: f32, many: i64, metres: f32, l: Chance) -> Tape {
    let mut out = Tape::silent(LOW, seconds);
    for n in 0..many {
        let one = l.why("person").nth(n);
        out.lay(&talk(LOW, seconds, one).to_strength(0.2), 0.0, between(one.why("near"), 0.35, 1.0));
    }
    let long = out.s.len();
    let mut out = out.from_afar(metres).echoing(0.8, 26.0, 1500.0, 0.5);
    out.s.truncate(long);
    out
}

/// A call over the water or across a yard: two long vowels, the second higher or lower.
pub(super) fn call(l: Chance) -> Tape {
    let base = between(l.why("hz"), 170.0, 260.0);
    let up = if u(l, 1) < 0.5 { 1.26 } else { 0.8 };
    let (a, b) = (between(l.why("a"), 0.16, 0.26), between(l.why("b"), 0.4, 0.75));
    let shake = wander(l, "shake", 6.0);
    let buzz = throat(LOW, a + b, |t| base * (if t < a { 1.0 } else { glide(1.0, up, (t - a) / 0.09) }) * (0.98 + 0.04 * shake.at(t)) * (1.0 - 0.06 * t), 0.08, l.why("cords")).dull(1400.0);
    let one = mouth(&buzz, &[(540.0, 120.0, 1.0), (900.0, 150.0, 0.8), (2450.0, 260.0, 0.35)]).shaped(|t| step(0.0, 0.05, t) * (1.0 - 0.65 * step(a - 0.05, a, t) * (1.0 - step(a, a + 0.06, t))));
    one.faded(0.02, 0.2).from_afar(110.0).echoing(0.7, 28.0, 1700.0, 0.3)
}
