//! Whistles, horns, hooters and bells: what is meant to be heard from afar.

use super::{EVENT_LOUD, LOW, MID, Made, short_of};
use crate::tape::*;
use base::Chance;
use std::f32::consts::TAU;

/// A pipe that is blown: a tone with few overtones, a little unsteady, and round it the
/// breath that did not become tone. `over` are the overtones, times the pitch and how loud.
pub(super) fn blown(rate: f32, long: f32, mut hz: impl FnMut(f32) -> f32, over: &[(f32, f32)], breath: f32, l: Chance) -> Tape {
    let (pitch, force) = (wander(l, "pitch", 5.0), wander(l, "force", 9.0));
    let mut turned = 0.0f64;
    let mut line = Vec::new();
    let tone = Tape::written(rate, long, |t| {
        let hz = hz(t) * (0.996 + 0.008 * pitch.at(t));
        line.push(hz);
        turned += f64::from(hz / rate);
        over.iter().filter(|o| hz * o.0 < rate * 0.45).map(|o| o.1 * (TAU * ((turned * f64::from(o.0)).fract() as f32)).sin()).sum::<f32>() * (0.86 + 0.14 * force.at(t))
    });
    let at = |t: f32| line.get((t * rate) as usize).copied().unwrap_or(500.0);
    let near = Tape::noise(rate, long, l.why("near")).swept(at, 9.0).to_strength(0.7);
    let hiss = Tape::noise(rate, long, l.why("hiss")).high(1800.0).dull(3500.0).to_strength(0.35);
    tone.with(&near, breath).with(&hiss, breath)
}

/// What a stopped pipe has: the third and the fifth and little else.
const STOPPED: [(f32, f32); 4] = [(1.0, 1.0), (2.0, 0.07), (3.0, 0.26), (5.0, 0.08)];

/// A locomotive's whistle of three bells, C, E and G. It starts flat, because the first
/// steam is wet, and is on its note after an eighth of a second.
pub(super) fn whistle(luck: Chance) -> Made {
    short_of(luck, 5, EVENT_LOUD, |l| {
        let mut out = Tape::silent(MID, 0.02);
        let mut at = 0.0;
        // Short and long, or only long, or two short.
        let calls: &[f32] = [&[0.28f32, 0.95][..], &[1.1], &[0.25, 0.32], &[0.7, 0.25], &[0.24, 0.24, 0.8]][(l.why("call").unit() * 5.0) as usize];
        let k = between(l.why("hz"), 0.97, 1.03);
        for (c, long) in calls.iter().enumerate() {
            let call = l.why("one").nth(c as i64);
            let all = long + 0.16;
            let mut one = Tape::silent(MID, all);
            for (n, hz) in [523.25, 659.26, 783.99].into_iter().enumerate() {
                let pipe = blown(MID, all, |t| k * hz * (0.92 + 0.08 * step(0.0, 0.12, t) - 0.05 * step(*long, all, t)), &STOPPED, 0.22, call.nth(n as i64));
                one.lay(&pipe, 0.0, [0.8, 0.65, 0.7][n]);
            }
            let one = one.shaped(|t| step(0.0, 0.05, t) * (1.0 - step(*long, all, t)));
            out.lay_and_grow(&one, at, 1.0);
            at += long + 0.24;
        }
        out.from_afar(140.0).echoing(1.0, 45.0, 1800.0, 0.35)
    })
}

/// Two reeds blown by air, one after the other: the horn of a railcar.
pub(super) fn train_horn(luck: Chance) -> Made {
    short_of(luck, 3, EVENT_LOUD, |l| {
        let mut out = Tape::silent(LOW, 0.02);
        let k = between(l.why("hz"), 0.98, 1.02);
        let turned = l.nth(1).unit() < 0.35;
        let mut at = 0.0;
        for (n, long) in [0.42f32, 0.75].into_iter().enumerate() {
            let hz = if (n == 0) != turned { 370.0 } else { 311.1 } * k;
            let reed = throat(LOW, long, |t| hz * (0.97 + 0.03 * step(0.0, 0.05, t)), 0.02, l.why("reed").nth(n as i64));
            let horn = mouth(&reed, &[(hz, 160.0, 0.9), (850.0, 500.0, 0.8), (1500.0, 700.0, 0.6), (2500.0, 900.0, 0.25)]).faded(0.025, 0.09);
            out.lay_and_grow(&horn, at, 1.0);
            at += long + 0.02;
        }
        out.from_afar(170.0).echoing(0.9, 45.0, 1500.0, 0.32)
    })
}

/// A steamer that lets go of the quay. As deep as the ship is long.
pub(super) fn ship_horn(luck: Chance) -> Made {
    short_of(luck, 3, EVENT_LOUD, |l| {
        let long = between(l.why("long"), 1.7, 2.6);
        let hz = between(l.why("hz"), 104.0, 131.0);
        let slow = wander(l, "slow", 3.0);
        let reed = |hz: f32, name: &str| throat(LOW, long, |t| hz * (0.94 + 0.06 * step(0.0, 0.3, t) - 0.05 * step(long - 0.25, long, t)) * (0.997 + 0.006 * slow.at(t)), 0.03, l.why(name));
        // Two pipes a fifth apart make one broad voice.
        let both = reed(hz, "first").with(&reed(hz * 1.498, "second"), 0.5);
        let horn = mouth(&both, &[(150.0, 120.0, 1.0), (330.0, 220.0, 0.8), (620.0, 350.0, 0.5), (1050.0, 500.0, 0.25)]);
        let steam = Tape::noise(LOW, long, l.why("steam")).high(900.0).dull(1800.0).to_strength(horn.strength() * 0.07);
        horn.with(&steam, 1.0).faded(0.16, 0.3).from_afar(350.0).echoing(1.5, 80.0, 900.0, 0.4)
    })
}

/// The hooter of a works: one large steam whistle that climbs as it warms, holds its note
/// and sinks when the cord is let go.
pub(super) fn hooter(luck: Chance) -> Made {
    short_of(luck, 3, EVENT_LOUD, |l| {
        let long = between(l.why("long"), 2.6, 3.4);
        let hz = between(l.why("hz"), 285.0, 320.0);
        let line = move |t: f32| 0.68 + 0.32 * step(0.0, 0.7, t) - 0.28 * step(long - 0.65, long, t);
        let a = blown(LOW, long, |t| hz * line(t), &[(1.0, 1.0), (2.0, 0.2), (3.0, 0.34), (5.0, 0.12)], 0.2, l.why("first"));
        let b = blown(LOW, long, |t| hz * 1.26 * line(t), &[(1.0, 0.6), (3.0, 0.16)], 0.1, l.why("second"));
        a.with(&b, 0.8).shaped(|t| step(0.0, 0.5, t) * (1.0 - step(long - 0.6, long, t))).from_afar(260.0).echoing(1.2, 60.0, 1300.0, 0.35)
    })
}

/// How a church bell rings, against the note it is said to strike (the figures of a well
/// tuned bell, after Rayleigh and Simpson): hum, prime, a minor third, fifth, octave and
/// what lies above; how many seconds each lasts in a bell of a ton, and how loud it is.
const BELL: [(f32, f32, f32); 10] = [
    (0.5, 7.5, 0.42), (1.0, 5.0, 0.50), (1.2, 4.6, 0.72), (1.5, 2.6, 0.22), (2.0, 2.8, 1.0),
    (2.51, 1.5, 0.24), (3.01, 1.4, 0.52), (4.16, 0.9, 0.34), (5.43, 0.6, 0.20), (6.80, 0.4, 0.10),
];

/// One stroke. No bell is quite round, so every note is two that lie a hair apart, and beats.
fn rung(rate: f32, hz: f32, lasts: f32, hard: f32, l: Chance) -> Tape {
    let mut modes = Vec::new();
    for (n, (ratio, ring, loud)) in BELL.iter().enumerate() {
        let one = l.why("partial").nth(n as i64);
        let off = between(one, 0.12, 0.5);
        let loud = loud * if *ratio > 2.0 { hard } else { 1.0 };
        modes.push((hz * ratio - off, ring * lasts, loud * 0.62));
        modes.push((hz * ratio + off, ring * lasts, loud * 0.38));
    }
    struck(rate, &modes, 0.0009)
}

/// The bell of the largest church, C, once, and in some years once more and softer.
pub(super) fn town_bell(luck: Chance) -> Made {
    short_of(luck, 3, EVENT_LOUD, |l| {
        // The same bell every year: only the pull on the rope differs.
        let mut out = Tape::silent(LOW, 5.6);
        let bell = luck.why("the bell");
        out.lay(&rung(LOW, 523.25, 0.8, between(l.why("hard"), 0.55, 1.0), bell), 0.0, 1.0);
        if l.nth(1).unit() < 0.4 { out.lay_and_grow(&rung(LOW, 523.25, 0.8, 0.5, bell), 1.9, 0.45); }
        out.from_afar(130.0).echoing(1.3, 50.0, 1500.0, 0.25).faded(0.0, 2.6)
    })
}

/// A ship's bell: a pair of quick strokes, and in some takes a second pair or a single one.
pub(super) fn ship_bell(luck: Chance) -> Made {
    short_of(luck, 3, EVENT_LOUD, |l| {
        let bell = luck.why("the bell");
        let mut out = Tape::silent(MID, 2.6);
        let more = (l.nth(1).unit() * 3.0) as usize;
        for at in [&[0.0f32, 0.36][..], &[0.0, 0.36, 1.05], &[0.0, 0.36, 1.05, 1.41]][more] {
            let one = l.why("stroke").nth((at * 100.0) as i64);
            out.lay_and_grow(&rung(MID, 987.77, 0.36, 0.8, bell), *at, between(one, 0.75, 1.0));
        }
        out.from_afar(90.0).echoing(0.6, 30.0, 2500.0, 0.15).faded(0.0, 0.8)
    })
}

/// One stroke of steam out of a chimney: noise that opens quickly and closes slowly. The
/// chimney is a pipe and holds to one pitch.
pub(super) fn puff(rate: f32, long: f32, hz: f32, l: Chance) -> Tape {
    let body = Tape::noise(rate, long, l.why("body")).band(hz, 0.9).to_strength(1.0);
    let edge = Tape::noise(rate, long, l.why("edge")).high(900.0).dull(1600.0).to_strength(0.30);
    body.with(&edge, 1.0).shaped(|t| step(0.0, 0.022, t) * (-t / long * 4.2).exp()).faded(0.0, long * 0.3)
}

/// A train draws out: four strokes to a turn of the wheels, slow at first, one of the four
/// a little stronger, and all of them softer as the driver shuts off steam.
pub(super) fn puffing(luck: Chance) -> Made {
    short_of(luck, 4, EVENT_LOUD, |l| {
        let mut out = Tape::silent(LOW, 0.05);
        let mut at = 0.05;
        let hz = between(l.why("hz"), 210.0, 280.0);
        let many = between(l.why("many"), 12.0, 18.0) as i64;
        for n in 0..many {
            let one = l.why("stroke").nth(n);
            let x = n as f32 / many as f32;
            let gap = 1.0 / (1.5 + 3.4 * x);
            let loud = [1.0, 0.78, 0.86, 0.74][(n % 4) as usize] * between(one, 0.88, 1.0) * (1.0 - 0.55 * x);
            out.lay_and_grow(&puff(LOW, (gap * 0.95).min(0.42), hz * (1.0 + 0.25 * x), one), at, loud);
            at += gap;
        }
        out.from_afar(120.0).echoing(0.7, 35.0, 1500.0, 0.25)
    })
}
