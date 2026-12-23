//! Air and water, and the insects that go with a warm field.

use super::{Comes, HIGH, LOW, MID, Made, ground, laid, strewn};
use crate::bed::GROWS;
use crate::tape::*;
use base::Chance;
use std::f32::consts::TAU;

/// Moving air has no sound of its own: what is heard is the edges it blows past, each at
/// 0.2 times the speed of the wind over its own thickness. So a gust is not only louder but
/// higher, and with it a thin whistle comes and goes.
pub(super) fn wind(luck: Chance) -> Made {
    let long = 5.0 + GROWS;
    let air = |name: &str, loud: f32, hz: [f32; 2]| ground(luck, name, 2, loud, 0.8, move |l| {
        let turns = wander(l, "turns", 1.1);
        Tape::pink(LOW, long, l.why("air")).swept(|t| glide(hz[0], hz[1], turns.at(t)), 0.8)
    });
    let thin = ground(luck, "thin", 2, 0.16, 0.7, |l| {
        let turns = wander(l, "turns", 0.8);
        Tape::noise(LOW, long, l.why("air")).swept(|t| glide(430.0, 1050.0, turns.at(t)), 8.0)
    });
    laid(luck, vec![
        air("low", 1.0, [150.0, 280.0]).swaying(0.3, 0.35, 1.0),
        air("high", 0.9, [380.0, 760.0]).swaying(0.3, 0.06, 1.8),
        thin.swaying(0.3, 0.0, 3.0),
    ], vec![])
}

/// Thousands of leaves that touch: noise with its middle at 3,000 hertz, that grows faster
/// than the wind does, with single leaves in it, over the lower sough of crowns and twigs.
pub(super) fn leaves(luck: Chance) -> Made {
    let long = 5.0 + GROWS;
    let rustle = ground(luck, "rustle", 2, 1.0, 0.8, |l| {
        let flutter = wander(l, "flutter", 13.0);
        let mut rustle = Tape::noise(HIGH, long, l.why("rustle")).high(900.0).dull(4200.0).bump(2900.0, 0.7, 5.0).to_strength(0.2).shaped(|t| 0.65 + 0.5 * flutter.at(t));
        // One leaf: a tick of two or three milliseconds.
        for (n, at) in strewn_at(l.why("leaf"), long, 90.0).into_iter().enumerate() {
            let one = l.why("one").nth(n as i64);
            tick(&mut rustle, at, between(one.nth(2), 1800.0, 5200.0), 0.004, 0.6 * (one.nth(1).unit() as f32).powi(3));
        }
        rustle
    });
    let sough = ground(luck, "sough", 2, 0.7, 0.8, |l| {
        let turns = wander(l, "turns", 1.3);
        Tape::pink(LOW, long, l.why("sough")).swept(|t| glide(420.0, 800.0, turns.at(t)), 0.8)
    });
    laid(luck, vec![rustle.swaying(0.35, 0.10, 1.7), sough.swaying(0.35, 0.3, 1.0)], vec![])
}

/// Drops on leaves, roofs and earth: each is a short tick, and hundreds a second run into
/// one noise. A few fall into standing water and ring there.
pub(super) fn rain(luck: Chance) -> Made {
    laid(luck, vec![ground(luck, "fall", 2, 1.0, 0.9, |l| {
        let long = 5.0 + GROWS;
        let mut fall = Tape::noise(HIGH, long, l.why("fall")).high(500.0).dull(3000.0).bump(1700.0, 0.6, 3.0).to_strength(0.32);
        for (n, at) in strewn_at(l.why("drops"), long, 320.0).into_iter().enumerate() {
            let one = l.why("drop").nth(n as i64);
            // Few drops are large: how loud one is goes by a steep root.
            let loud = 0.10 / (0.02 + one.nth(1).unit() as f32).powf(0.55);
            tick(&mut fall, at, glide(700.0, 6500.0, one.nth(2).unit() as f32), between(one.nth(3), 0.004, 0.014), loud * 0.5);
        }
        for (n, at) in strewn_at(l.why("puddle"), long, 9.0).into_iter().enumerate() {
            let one = l.why("ring").nth(n as i64);
            bubble(&mut fall, at, between(one.nth(1), 0.9, 2.6), between(one.nth(2), 0.05, 0.3), 0.06);
        }
        fall
    }).swaying(0.09, 0.25, 1.2)], vec![])
}

/// A short ring at one pitch, laid straight onto a tape. For thousands of them.
fn tick(out: &mut Tape, at: f32, hz: f32, long: f32, loud: f32) {
    let from = (at * out.rate) as usize;
    let n = (long * 1.6 * out.rate) as usize;
    let w = TAU * hz / out.rate;
    for i in 0..n {
        let Some(s) = out.s.get_mut(from + i) else { break };
        let t = i as f32 / n as f32;
        *s += loud * (1.0 - t) * (1.0 - t) * (w * i as f32).sin();
    }
}

fn strewn_at(luck: Chance, seconds: f32, a_second: f32) -> Vec<f32> { crate::tape::strewn(luck, seconds, a_second) }

/// The wash is always there. Every few seconds a breaker comes in at one place or another:
/// it swells, falls over with a boom and a burst of foam, and runs back hissing.
pub(super) fn sea(luck: Chance) -> Made {
    let wash = ground(luck, "wash", 2, 0.55, 0.9, |l| {
        let long = 5.0 + GROWS;
        let low = Tape::pink(MID, long, l.why("low")).low(420.0).to_strength(1.0);
        let foam = Tape::noise(MID, long, l.why("foam")).high(500.0).dull(1300.0).to_strength(0.42);
        low.with(&foam, 1.0)
    }).swaying(0.3, 0.45, 1.0);
    let breakers = strewn(luck, "breaker", Comes { takes: 3, many: 2, every: 11.0, loud: [0.7, 1.0], differ: 0.08 }, |l| {
        let long = 7.0;
        let falls = between(l.why("falls"), 1.6, 2.1);
        let after = move |t: f32| (t - falls).max(0.0);
        // Before it falls the water is only heard to gather itself.
        let boom = Tape::pink(MID, long, l.why("boom")).low(260.0).to_strength(1.0).shaped(|t| 0.55 * step(0.0, falls, t).powi(2) * (-after(t) * 1.0).exp() + 0.65 * step(falls - 0.25, falls + 0.2, t) * (-after(t) * 1.5).exp());
        // The foam opens upward as it bursts and closes slowly as it runs back.
        let burst = Tape::noise(MID, long, l.why("burst")).swept(|t| 350.0 + 1500.0 * step(falls - 0.5, falls + 0.6, t) * (-after(t) * 0.35).exp(), 0.6).to_strength(1.0).shaped(|t| step(falls - 0.55, falls + 0.35, t) * (0.6 * (-after(t) * 1.15).exp() + 0.4 * (-after(t) * 0.5).exp()));
        let fizz = wander(l, "fizz", 30.0);
        let hiss = Tape::noise(MID, long, l.why("hiss")).high(1800.0).dull(3500.0).to_strength(0.30).shaped(|t| step(falls - 0.1, falls + 1.2, t) * (-after(t) * 0.75).exp() * (0.6 + 0.6 * fizz.at(t)));
        boom.with(&burst, 0.8).with(&hiss, 1.0).faded(0.3, 1.6)
    });
    laid(luck, vec![wash], vec![breakers])
}

/// Running water is heard by the air it swallows. Each bubble rings at the pitch of its
/// size, so a brook is a crowd of small bells, and only a little noise.
pub(super) fn river(luck: Chance) -> Made {
    laid(luck, vec![ground(luck, "water", 2, 1.0, 0.8, |l| {
        let long = 6.0 + GROWS;
        let babble = wander(l, "babble", 4.0);
        let mut water = Tape::pink(MID, long, l.why("rush")).high(220.0).low(1100.0).to_strength(0.010);
        for (n, at) in strewn_at(l.why("bubbles"), long, 230.0).into_iter().enumerate() {
            let one = l.why("bubble").nth(n as i64);
            // They come in clusters, where the water folds over a stone.
            if one.nth(3).unit() as f32 > 0.25 + babble.at(at) { continue; }
            // Many small ones and few large.
            let size = glide(1.15, 6.5, (one.nth(1).unit() as f32).powf(2.4));
            // A large one rings longer, and would drown the small ones if it were as loud.
            let loud = 0.02 / size.sqrt() / (0.05 + one.nth(2).unit() as f32).powf(0.5);
            bubble(&mut water, at, size, loud, 0.10 * one.nth(4).unit() as f32);
        }
        water.dull(3800.0)
    })], vec![])
}

/// A field cricket draws a file of some hundred and forty teeth over the other wing four
/// times, forty milliseconds apart, and does that three times a second. The tone is nearly
/// pure. A grasshopper only rasps.
pub(super) fn crickets(luck: Chance) -> Made {
    let field = ground(luck, "grass", 2, 0.16, 0.9, |l| {
        let quick = wander(l, "quick", 9.0);
        Tape::noise(HIGH, 3.0 + GROWS, l.why("noise")).high(5000.0).band(8200.0, 1.6).shaped(|t| 0.25 + quick.at(t))
    }).swaying(0.5, 0.2, 1.0);
    let chirps = strewn(luck, "cricket", Comes { takes: 3, many: 3, every: 5.2, loud: [0.2, 0.7], differ: 0.045 }, |l| {
        let mut notes = Vec::new();
        let pace = between(l.why("pace"), 0.29, 0.36);
        for c in 0..between(l.why("many"), 6.0, 10.0) as i64 {
            let begin = c as f32 * pace * between(l.why("late").nth(c), 0.97, 1.03);
            for n in 0..4 {
                // Each stroke is a little louder than the last, and falls a little.
                let loud = [0.45, 0.8, 1.0, 0.95][n as usize];
                notes.push(note(begin + n as f32 * 0.041, 0.021, 4850.0, 4700.0, loud));
            }
        }
        sung(HIGH, &notes, 0.005, 0.05).echoing(0.35, 9.0, 5000.0, 0.25)
    });
    let rasps = strewn(luck, "grasshopper", Comes { takes: 3, many: 2, every: 6.0, loud: [0.10, 0.28], differ: 0.1 }, |l| {
        let mut out = Tape::silent(HIGH, 0.05);
        for n in 0..between(l.why("many"), 4.0, 8.0) as i64 {
            let one = Tape::noise(HIGH, 0.17, l.why("rasp").nth(n)).high(5500.0).band(9000.0, 1.8).shaped(|t| (0.5 - 0.5 * (TAU * 55.0 * t).cos()) * step(0.0, 0.06, t)).faded(0.01, 0.03);
            out.lay_and_grow(&one, n as f32 * between(l.why("gap"), 0.26, 0.42), 1.0);
        }
        out
    });
    laid(luck, vec![field], vec![chirps, rasps])
}
