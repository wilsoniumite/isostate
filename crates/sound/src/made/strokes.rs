//! What is struck, sawn, dropped or driven over: a hammer, a saw, a scaffold, hooves, wheels
//! on rails, a blast.
//!
//! A thing that is struck rings at its own pitches and dies away. How hard the hammer is
//! decides which of them wake: steel leaves timber after half a thousandth of a second and
//! wakes them up to 2,000 hertz and more, a hoof stays for two.

use super::{EVENT_LOUD, HIGH, LOW, MID, Made, short_of};
use crate::tape::*;
use base::Chance;
use std::f32::consts::{PI, TAU};

fn u(l: Chance, n: i64) -> f32 { l.nth(n).unit() as f32 }

/// A plank or a beam that lies on others: short and dull, no two the same.
pub(super) fn plank(rate: f32, hz: f32, l: Chance) -> Tape {
    let modes: Vec<Mode> = [(1.0, 0.16, 1.0), (1.62, 0.11, 0.7), (2.75, 0.085, 0.6), (4.1, 0.05, 0.4), (6.3, 0.03, 0.22)]
        .iter()
        .enumerate()
        .map(|(n, (r, ring, loud))| (hz * r * between(l.nth(n as i64), 0.94, 1.07), ring * between(l.nth(10 + n as i64), 0.7, 1.2), *loud))
        .collect();
    struck(rate, &modes, 0.0012)
}

/// One nail. It rings higher at each blow, because less of it stands out, and the last blow
/// meets the wood.
pub(super) fn nail(rate: f32, l: Chance) -> Tape {
    let many = between(l.why("many"), 4.0, 7.0) as i64;
    let beat = between(l.why("beat"), 0.30, 0.37);
    let wood = between(l.why("wood"), 185.0, 270.0);
    let first = between(l.why("nail"), 1350.0, 1700.0);
    let mut out = Tape::silent(rate, 0.02);
    let mut at = 0.0;
    for n in 0..many {
        let one = l.why("blow").nth(n);
        let x = n as f32 / (many - 1).max(1) as f32;
        let last = n == many - 1;
        let hz = first * (1.0 + 1.1 * x * x);
        let ring = 0.085 * (1.0 - 0.6 * x);
        let mut blow = plank(rate, wood * between(one.nth(1), 0.97, 1.03), one).times(0.55 + 0.35 * x);
        blow.lay_and_grow(&struck(rate, &[(hz, ring, 1.0), (hz * 1.87, ring * 0.6, 0.55), (hz * 2.9, ring * 0.35, 0.3)], 0.000_35), 0.0, if last { 0.18 } else { 0.42 });
        out.lay_and_grow(&blow, at, between(one.nth(2), 0.7, 0.95) + if last { 0.25 } else { 0.0 });
        at += beat * between(one.nth(3), 0.94, 1.07);
    }
    out
}

pub(super) fn hammer(luck: Chance) -> Made { short_of(luck, 6, EVENT_LOUD, |l| nail(HIGH, l).from_afar(35.0).echoing(0.35, 13.0, 2500.0, 0.2)) }

/// Teeth in timber: noise that is torn as often as a tooth comes by, higher and louder where
/// the arm is fastest, in the middle of the stroke. The way back is lighter.
pub(super) fn sawing(rate: f32, l: Chance) -> Tape {
    let mut out = Tape::silent(rate, 0.02);
    let mut at = 0.0;
    let teeth = between(l.why("teeth"), 170.0, 230.0);
    let board = between(l.why("board"), 340.0, 460.0);
    for n in 0..2 * between(l.why("many"), 4.0, 7.0) as i64 {
        let one = l.why("stroke").nth(n);
        let back = n % 2 == 1;
        let long = if back { 0.26 } else { 0.34 } * between(one.nth(1), 0.93, 1.08);
        let speed = move |t: f32| (PI * t / long).sin().max(0.0);
        let mut turned = 0.0f32;
        let stroke = Tape::noise(rate, long, one.why("cut"))
            .high(700.0)
            .swept(|t| 1300.0 + 1900.0 * speed(t), 0.8)
            .shaped(|t| { turned += teeth * speed(t) / rate; let tooth = 0.5 + 0.5 * (TAU * turned).sin(); speed(t).powf(0.8) * (0.35 + 0.65 * tooth * tooth) });
        // The board sings along a little.
        let body = stroke.clone().band(board, 6.0).times(1.8);
        out.lay_and_grow(&stroke.with(&body, 1.0), at, if back { 0.38 } else { 1.0 });
        at += long + if back { 0.045 } else { 0.03 };
    }
    out
}

pub(super) fn saw(luck: Chance) -> Made { short_of(luck, 4, EVENT_LOUD, |l| sawing(HIGH, l).from_afar(30.0).echoing(0.3, 12.0, 2500.0, 0.15)) }

/// The scaffold comes down, and that is good news: poles of several lengths are laid on
/// each other. They are free bars of pine, and a hand that likes such things has cut them so
/// that they step down a scale of five notes. The last ones settle, and one long pole rolls.
pub(super) fn scaffold(luck: Chance) -> Made {
    const STEPS: [f32; 9] = [783.99, 659.26, 587.33, 523.25, 440.0, 392.0, 329.63, 293.66, 261.63];
    short_of(luck, 4, EVENT_LOUD, |l| {
        let mut out = Tape::silent(MID, 0.05);
        let mut at = 0.0;
        for (n, hz) in STEPS.iter().enumerate() {
            let one = l.why("pole").nth(n as i64);
            if n > 0 && n < 8 && u(one, 1) < 0.22 { continue; }
            let pole = struck(MID, &bar(&BAR[..3], *hz, 0.42, 1.1, 0.42), 0.0009);
            out.lay_and_grow(&pole, at, between(one.nth(2), 0.6, 0.9));
            // It bounces once on the heap.
            out.lay_and_grow(&pole, at + between(one.nth(3), 0.07, 0.12), 0.22);
            out.lay_and_grow(&plank(MID, between(one.nth(4), 170.0, 240.0), one), at, 0.35);
            at += between(one.nth(5), 0.09, 0.19) + 0.012 * n as f32;
        }
        let long = struck(MID, &bar(&BAR[..3], 392.0, 0.7, 1.0, 0.35), 0.0014);
        for (n, wait) in [0.16, 0.13, 0.10, 0.075, 0.055].iter().enumerate() {
            at += wait;
            out.lay_and_grow(&long, at, 0.34 * 0.72f32.powi(n as i32));
        }
        out.echoing(0.55, 15.0, 2600.0, 0.22)
    })
}

/// One iron shoe on a road: the hollow of the hoof gives the "clop", the iron a small click.
pub(super) fn hoof(rate: f32, l: Chance, side: bool) -> Tape {
    let hz = if side { 560.0 } else { 660.0 } * between(l.nth(1), 0.94, 1.06);
    let clop = struck(rate, &[(hz, 0.055, 1.0), (hz * 1.74, 0.045, 0.75), (hz * 2.9, 0.028, 0.32), (165.0, 0.06, 0.22)], 0.0011);
    let iron = struck(rate, &[(between(l.nth(2), 3000.0, 3900.0), 0.03, 0.10), (between(l.nth(3), 4600.0, 5600.0), 0.02, 0.06)], 0.000_25);
    clop.with(&iron, 1.0)
}

/// A horse comes by: at a walk four feet one after another, at a trot two by two.
pub(super) fn horse(rate: f32, l: Chance, seconds: f32) -> Tape {
    let trot = u(l, 1) < 0.5;
    let beat = if trot { between(l.why("beat"), 0.34, 0.39) } else { between(l.why("beat"), 0.27, 0.31) };
    let mut out = Tape::silent(rate, seconds + 0.3);
    for n in 0..(seconds / beat) as i64 {
        let one = l.why("step").nth(n);
        let at = (n as f32 + between(one.nth(1), -0.05, 0.05)).max(0.0) * beat;
        let x = at / seconds * 2.0 - 1.0;
        let near = 1.0 / (1.0 + 5.0 * x * x);
        out.lay(&hoof(rate, one, n % 2 == 0), at, near * between(one.nth(2), 0.75, 1.0));
        // At a trot the hind foot comes down with the fore one, all but.
        if trot { out.lay(&hoof(rate, one.why("hind"), n % 2 == 1), at + 0.022, near * 0.55); }
    }
    out
}

pub(super) fn hooves(luck: Chance) -> Made { short_of(luck, 5, EVENT_LOUD, |l| horse(MID, l, between(l.why("long"), 2.6, 3.8)).faded(0.15, 0.4).from_afar(30.0).echoing(0.4, 16.0, 2200.0, 0.2)) }

/// A train goes over the joints of its rails. Every axle strikes each joint, two close
/// together under each end of a wagon, so it goes "da-dum, da-dum". One joint lies before
/// us and more on both sides, 18 metres apart.
pub(super) fn rolling(rate: f32, l: Chance, speed: f32, wagons: i64) -> Tape {
    const WAGON: f32 = 13.0;
    const AXLES: [f32; 4] = [1.2, 3.4, 9.6, 11.8];
    let long = (wagons as f32 * WAGON + 70.0) / speed;
    let mut out = Tape::silent(rate, long);
    for joint in -2..=2i64 {
        let off = joint as f32 * 18.0;
        let near = 1.0 / (1.0 + (off / 7.0).powi(2));
        let rail = l.why("rail").nth(joint);
        let ring = between(rail.nth(1), 0.92, 1.08);
        for w in 0..wagons {
            for (a, place) in AXLES.iter().enumerate() {
                let at = (w as f32 * WAGON + place + off + 35.0) / speed;
                let one = l.why("axle").nth(w * 4 + a as i64);
                let hit = struck(rate, &[(88.0, 0.10, 0.8), (185.0, 0.09, 0.9), (430.0 * ring, 0.05, 0.6), (910.0 * ring, 0.07, 0.36), (1720.0 * ring, 0.05, 0.2)], 0.0016);
                out.lay(&hit, at, near * between(one, 0.7, 1.0));
            }
        }
    }
    let passes = move |t: f32| { let x = (t / long * 2.0 - 1.0) * 1.35; step(1.3, 0.35, x.abs()) };
    let roll = Tape::pink(rate, long, l.why("roll")).high(110.0).low(900.0).to_strength(0.045).shaped(passes);
    out.with(&roll, 1.0).faded(0.25, 0.5)
}

pub(super) fn rails(luck: Chance) -> Made { short_of(luck, 4, EVENT_LOUD, |l| rolling(LOW, l, between(l.why("speed"), 13.0, 17.0), between(l.why("wagons"), 4.0, 7.0) as i64).from_afar(45.0).echoing(0.5, 20.0, 1500.0, 0.15)) }

/// Powder or dynamite behind a rock face, half a mile off. The ground carries the deep end,
/// the hills send it back twice, duller each time, and stones come down.
pub(super) fn blast(luck: Chance) -> Made {
    short_of(luck, 3, EVENT_LOUD, |l| {
        let long = 3.8;
        let mut out = Tape::silent(LOW, long);
        // Several holes, one after another, a few hundredths of a second apart.
        for n in 0..between(l.why("holes"), 2.0, 5.0) as i64 {
            let one = l.why("hole").nth(n);
            let boom = Tape::noise(LOW, 1.6, one).low(260.0).dull(110.0).to_strength(1.0).shaped(|t| step(0.0, 0.012, t) * (0.8 * (-t * 7.0).exp() + 0.2 * (-t * 2.4).exp())).faded(0.0, 0.5);
            out.lay(&boom, n as f32 * between(one.nth(1), 0.05, 0.13), between(one.nth(2), 0.6, 1.0));
        }
        let dry = out.clone();
        for (at, dull, loud) in [(0.62, 220.0, 0.34), (1.15, 150.0, 0.2), (1.7, 110.0, 0.12)] { out.lay(&dry.clone().low(dull), at * between(l.why("hill"), 0.85, 1.2), loud); }
        for (n, at) in strewn(l.why("stones"), 1.6, 26.0).into_iter().enumerate() {
            let one = l.why("stone").nth(n as i64);
            out.lay(&struck(LOW, &[(between(one.nth(1), 500.0, 1400.0), 0.03, 1.0), (between(one.nth(2), 1400.0, 2600.0), 0.02, 0.5)], 0.0008), 0.45 + at, 0.05 * u(one, 3) * (1.0 - at / 1.7));
        }
        out.faded(0.004, 0.9)
    })
}
