//! The murmur of a town through the ages, its harbour, its railway and its scaffolds.
//!
//! Under each lies a crowd or the far noise of streets, wide and never quite the same. What
//! can be told apart, a cart, a horse, a tram, comes by singly on top of it.

use super::signals::puff;
use super::strokes::{horse, nail, plank, rolling, sawing};
use super::{Comes, LOW, MID, Made, creatures, ground, laid, strewn};
use crate::bed::{GROWS, Ground, Strewn};
use crate::tape::*;
use base::Chance;
use std::f32::consts::TAU;

fn comes(takes: i64, many: usize, every: f32, loud: [f32; 2]) -> Comes { Comes { takes, many, every, loud, differ: 0.05 } }

fn people(luck: Chance, many: i64, loud: f32) -> Ground { ground(luck, "people", 2, loud, 0.7, |l| creatures::crowd(6.0 + GROWS, many, 90.0, l)).swaying(0.25, 0.6, 1.0) }

/// How near something is that drives by: 1 in the middle. `sharp` is how many times its
/// distance it covers on either side.
fn drives_by(long: f32, sharp: f32) -> impl Fn(f32) -> f32 + Copy {
    move |t| { let x = (t / long * 2.0 - 1.0) * sharp; (1.0 / (1.0 + x * x)).powf(0.8) * step(0.0, long * 0.2, t) * (1.0 - step(long * 0.8, long, t)) }
}

/// A cart on setts: each wheel drops from stone to stone, a dozen times a second, and shakes
/// boards and iron.
fn cart(l: Chance) -> Tape {
    let long = between(l.why("long"), 3.6, 4.8);
    let near = drives_by(long, 2.2);
    let mut out = Tape::silent(LOW, long);
    for wheel in 0..3i64 {
        let one = l.why("wheel").nth(wheel);
        let beat = between(one.why("beat"), 0.075, 0.095);
        for n in 0..(long / beat) as i64 {
            let drop = one.why("drop").nth(n);
            let at = (n as f32 + between(drop.nth(1), -0.3, 0.3)).max(0.0) * beat;
            let hard = (drop.nth(2).unit() as f32).powi(2);
            let hit = struck(LOW, &[(between(drop.nth(3), 105.0, 150.0), 0.07, 0.9), (between(drop.nth(4), 260.0, 380.0), 0.045, 0.7), (between(drop.nth(5), 900.0, 1300.0), 0.03, 0.35), (between(drop.nth(6), 1900.0, 2600.0), 0.022, 0.18)], 0.0009);
            out.lay(&hit, at, near(at) * (0.25 + 0.75 * hard));
        }
    }
    out.from_afar(35.0)
}

/// Until iron tyres are many: voices, a horse, a handcart, a dog, a hen.
pub(super) fn voices_and_hooves(luck: Chance) -> Made {
    laid(luck, vec![people(luck, 13, 0.6)], vec![
        strewn(luck, "horse", comes(3, 1, 13.0, [0.35, 0.5]), |l| horse(LOW, l, 3.0).from_afar(70.0).echoing(0.5, 18.0, 1500.0, 0.3)),
        strewn(luck, "cart", comes(2, 1, 17.0, [0.3, 0.42]), cart),
        strewn(luck, "smith", comes(2, 1, 19.0, [0.12, 0.2]), |l| nail(LOW, l).from_afar(150.0).echoing(0.5, 22.0, 1500.0, 0.4)),
        strewn(luck, "call", comes(3, 1, 23.0, [0.2, 0.32]), creatures::call),
        strewn(luck, "dog", comes(2, 1, 31.0, [0.14, 0.22]), |l| creatures::bark(l).from_afar(200.0)),
    ])
}

/// A paved town full of carts and cabs.
pub(super) fn wheels_on_stone(luck: Chance) -> Made {
    let streets = ground(luck, "streets", 2, 0.32, 0.9, |l| {
        let long = 5.0 + GROWS;
        let mut out = Tape::pink(LOW, long, l.why("rumble")).high(70.0).low(420.0).to_strength(0.05);
        // Many wheels, too far off to be told apart.
        for (n, at) in crate::tape::strewn(l.why("wheels"), long, 75.0).into_iter().enumerate() {
            let one = l.why("drop").nth(n as i64);
            let hit = struck(LOW, &[(between(one.nth(1), 110.0, 210.0), 0.06, 0.9), (between(one.nth(2), 280.0, 620.0), 0.04, 0.7), (between(one.nth(3), 900.0, 1900.0), 0.025, 0.28)], 0.0011);
            out.lay(&hit, at, 0.30 * (one.nth(4).unit() as f32).powi(3) + 0.03);
        }
        out.from_afar(110.0)
    }).swaying(0.3, 0.5, 1.0);
    laid(luck, vec![streets, people(luck, 16, 0.42)], vec![
        strewn(luck, "cart", comes(3, 2, 10.0, [0.35, 0.65]), cart),
        strewn(luck, "cab", comes(3, 2, 12.0, [0.3, 0.5]), |l| horse(LOW, l, 3.4).from_afar(50.0).echoing(0.5, 18.0, 1700.0, 0.3)),
        strewn(luck, "call", comes(3, 1, 18.0, [0.2, 0.32]), creatures::call),
    ])
}

/// A petrol engine: so many shots a second, each a pulse that the exhaust pipe rounds off,
/// and no two of them alike when it is old.
fn motor(rate: f32, long: f32, hz: impl FnMut(f32) -> f32, rough: f32, l: Chance) -> Tape {
    let shots = throat(rate, long, hz, rough, l.why("shots"));
    let pipe = mouth(&shots, &[(95.0, 70.0, 1.0), (190.0, 120.0, 0.7), (420.0, 260.0, 0.4), (900.0, 600.0, 0.16)]);
    let valves = Tape::noise(rate, long, l.why("valves")).high(700.0).dull(1500.0).to_strength(pipe.strength() * 0.12);
    pipe.with(&valves, 1.0)
}

/// Trams that growl and ring, motors that cough, a bulb horn.
pub(super) fn trams_and_motors(luck: Chance) -> Made {
    let streets = ground(luck, "streets", 2, 0.36, 0.9, |l| {
        let long = 6.0 + GROWS;
        let mut out = Tape::pink(LOW, long, l.why("rumble")).high(55.0).low(500.0).to_strength(0.8);
        for n in 0..5i64 {
            let one = l.why("motor").nth(n);
            let (hz, slow) = (between(one.nth(1), 24.0, 48.0), wander(one, "slow", 0.4));
            out.lay(&motor(LOW, long, |t| hz * (0.85 + 0.3 * slow.at(t)), 0.35, one).to_strength(0.35).shaped(|t| slow.at(t + 40.0)), 0.0, 1.0);
        }
        out.from_afar(100.0)
    }).swaying(0.3, 0.6, 1.0);
    laid(luck, vec![streets, people(luck, 14, 0.36)], vec![
        strewn(luck, "tram", comes(3, 1, 15.0, [0.55, 0.75]), |l| {
            let long = between(l.why("long"), 4.6, 5.6);
            let near = drives_by(long, 1.8);
            let wheels = Tape::pink(LOW, long, l.why("wheels")).high(60.0).low(330.0).to_strength(1.0);
            // The motor hangs on one pair of gears, which sing as high as the tram is fast.
            let (from, to) = (between(l.why("from"), 270.0, 330.0), between(l.why("to"), 520.0, 660.0));
            let gears = mouth(&throat(LOW, long, |t| glide(from, to, step(0.0, long * 0.8, t)), 0.06, l.why("gears")), &[(420.0, 300.0, 1.0), (1000.0, 500.0, 0.35)]).to_strength(0.34);
            let mut out = wheels.with(&gears, 1.0).shaped(near);
            let gong = struck(LOW, &[(880.0, 0.7, 1.0), (884.0, 0.7, 0.5), (1408.0, 0.35, 0.4), (2350.0, 0.25, 0.35), (3520.0, 0.15, 0.15)], 0.0006);
            for n in 0..2 { out.lay(&gong, long * 0.28 + n as f32 * 0.24, 1.6); }
            out.from_afar(40.0)
        }),
        strewn(luck, "car", comes(3, 2, 11.0, [0.3, 0.55]), |l| {
            let long = between(l.why("long"), 3.2, 4.4);
            let hz = between(l.why("hz"), 36.0, 52.0);
            motor(LOW, long, |t| hz * (1.03 - 0.06 * step(long * 0.4, long * 0.6, t)), 0.4, l).shaped(drives_by(long, 2.2)).from_afar(30.0)
        }),
        strewn(luck, "bulb horn", comes(3, 1, 21.0, [0.2, 0.3]), |l| {
            let mut out = Tape::silent(LOW, 0.05);
            let hz = between(l.why("hz"), 290.0, 370.0);
            for (n, at) in [0.0f32, 0.3].iter().enumerate() {
                let long = if n == 0 { 0.17 } else { 0.28 };
                let reed = throat(LOW, long, |t| hz * (1.03 - 0.12 * step(long * 0.6, long, t)), 0.12, l.why("reed").nth(n as i64));
                out.lay_and_grow(&mouth(&reed, &[(hz, 150.0, 0.7), (900.0, 350.0, 1.0), (1700.0, 600.0, 0.4)]).faded(0.02, 0.07), *at, 1.0);
            }
            out.from_afar(110.0).echoing(0.6, 22.0, 1500.0, 0.35)
        }),
        strewn(luck, "call", comes(2, 1, 29.0, [0.16, 0.24]), creatures::call),
    ])
}

/// Tyres on tar: noise with its hill at 900 hertz, brighter the nearer they are.
fn tyres(rate: f32, long: f32, sharp: f32, l: Chance) -> Tape {
    let near = drives_by(long, sharp);
    let far = Tape::pink(rate, long, l.why("far")).high(120.0).low(900.0).to_strength(0.8);
    let close = Tape::noise(rate, long, l.why("close")).band(950.0, 0.75).to_strength(1.0);
    far.shaped(|t| near(t).sqrt() * 0.6).with(&close.shaped(|t| near(t).powf(1.4)), 1.0).shaped(|t| step(0.0, long * 0.18, t) * (1.0 - step(long * 0.82, long, t)))
}

/// Streets full of cars. They run into one long breath, and now and then one comes nearer.
pub(super) fn traffic(luck: Chance) -> Made {
    let streets = ground(luck, "streets", 2, 0.5, 0.9, |l| {
        let long = 6.0 + GROWS;
        let (a, b) = (wander(l, "a", 0.8), wander(l, "b", 0.6));
        let low = Tape::pink(LOW, long, l.why("low")).high(45.0).low(170.0).to_strength(1.0).shaped(|t| 0.6 + 0.5 * a.at(t));
        let road = Tape::pink(LOW, long, l.why("road")).band(760.0, 0.7).to_strength(0.42).shaped(|t| 0.5 + 0.8 * b.at(t));
        low.with(&road, 1.0).from_afar(120.0)
    }).swaying(0.25, 0.5, 1.0);
    laid(luck, vec![streets, people(luck, 9, 0.12)], vec![
        strewn(luck, "car", comes(4, 3, 9.0, [0.3, 0.65]), |l| {
            let long = between(l.why("long"), 3.4, 4.8);
            let hz = between(l.why("hz"), 62.0, 88.0);
            // It sounds a little higher as it comes than as it goes (Doppler, at 50 km/h).
            let engine = motor(LOW, long, |t| hz * (1.04 - 0.08 * step(long * 0.4, long * 0.6, t)), 0.08, l).to_strength(0.4).shaped(drives_by(long, 2.4));
            tyres(LOW, long, 2.4, l).with(&engine, 1.0)
        }),
        strewn(luck, "lorry", comes(2, 1, 19.0, [0.45, 0.65]), |l| {
            let long = between(l.why("long"), 4.6, 5.8);
            let hz = between(l.why("hz"), 72.0, 92.0);
            let engine = motor(LOW, long, |t| hz * (1.03 - 0.06 * step(long * 0.4, long * 0.6, t)) * (1.0 + 0.06 * (t / long)), 0.22, l).to_strength(1.0).shaped(drives_by(long, 2.0));
            tyres(LOW, long, 2.0, l).times(0.6).with(&engine, 1.0)
        }),
        strewn(luck, "horn", comes(2, 1, 41.0, [0.12, 0.18]), |l| {
            let long = between(l.why("long"), 0.18, 0.4);
            let pair = throat(LOW, long, |_| 415.0, 0.01, l).with(&throat(LOW, long, |_| 494.0, 0.01, l.nth(2)), 1.0);
            mouth(&pair, &[(460.0, 200.0, 1.0), (1300.0, 700.0, 0.6), (2400.0, 900.0, 0.3)]).faded(0.012, 0.05).from_afar(200.0).echoing(0.8, 30.0, 1300.0, 0.5)
        }),
    ])
}

/// Motors that hum, and people that can be heard again.
pub(super) fn quiet_traffic(luck: Chance) -> Made {
    let streets = ground(luck, "streets", 2, 0.4, 0.9, |l| Tape::pink(LOW, 5.0 + GROWS, l.why("road")).high(110.0).band(620.0, 0.55).from_afar(120.0)).swaying(0.3, 0.4, 1.0);
    laid(luck, vec![streets, people(luck, 12, 0.4)], vec![
        strewn(luck, "car", comes(4, 2, 10.0, [0.3, 0.6]), |l| {
            let long = between(l.why("long"), 3.4, 4.6);
            let near = drives_by(long, 2.4);
            // The note it has to make at walking pace so that people hear it come: two soft
            // tones a fourth apart that climb with its speed.
            let (hz, up) = (between(l.why("hz"), 330.0, 400.0), between(l.why("up"), 0.9, 1.25));
            let mut turned = 0.0f32;
            let hum = Tape::written(LOW, long, |t| { turned += hz * glide(1.0, up, t / long) * (1.03 - 0.06 * step(long * 0.4, long * 0.6, t)) / LOW; (TAU * turned).sin() + 0.6 * (TAU * turned * 1.335).sin() }).to_strength(0.10).shaped(near);
            tyres(LOW, long, 2.4, l).with(&hum, 1.0)
        }),
        strewn(luck, "bicycle bell", comes(3, 1, 23.0, [0.12, 0.2]), |l| {
            let mut out = Tape::silent(MID, 0.05);
            let ring = struck(MID, &[(2350.0, 0.6, 1.0), (2362.0, 0.6, 0.6), (4900.0, 0.3, 0.4), (7600.0, 0.15, 0.15)], 0.0004);
            for n in 0..between(l.why("many"), 5.0, 9.0) as i64 { out.lay_and_grow(&ring, n as f32 * 0.055 + if n > 3 { 0.13 } else { 0.0 }, between(l.why("one").nth(n), 0.4, 0.7)); }
            out.from_afar(60.0)
        }),
    ])
}

/// Water under a quay, wood that rubs on wood, tackle that taps a mast, a call.
pub(super) fn harbour(luck: Chance) -> Made {
    let water = ground(luck, "water", 2, 0.3, 0.9, |l| {
        let long = 5.0 + GROWS;
        let slow = wander(l, "slow", 0.8);
        let mut out = Tape::pink(MID, long, l.why("low")).high(120.0).low(700.0).to_strength(0.08).shaped(|t| 0.4 + slow.at(t));
        for (n, at) in crate::tape::strewn(l.why("lap"), long, 45.0).into_iter().enumerate() {
            let one = l.why("bubble").nth(n as i64);
            if one.nth(1).unit() as f32 > slow.at(at) { continue; }
            bubble(&mut out, at, glide(2.5, 11.0, one.nth(2).unit() as f32), 0.10 * one.nth(3).unit() as f32, 0.12);
        }
        out.dull(2500.0)
    });
    laid(luck, vec![water], vec![
        strewn(luck, "slap", comes(4, 2, 6.0, [0.3, 0.65]), |l| {
            // A small wave under the planks: a hollow knock, and water that runs off.
            let mut out = Tape::noise(MID, 1.4, l.why("splash")).swept(|t| 900.0 * (-t * 1.6).exp() + 260.0, 0.9).dull(1800.0).to_strength(0.3).shaped(|t| step(0.0, 0.11, t) * (-t * 3.6).exp());
            out.lay(&struck(MID, &[(between(l.nth(1), 150.0, 210.0), 0.16, 0.9), (between(l.nth(2), 330.0, 420.0), 0.09, 0.4)], 0.006), 0.03, 0.7);
            for n in 0..14 { let one = l.why("drop").nth(n); bubble(&mut out, 0.08 + 0.9 * one.unit() as f32, between(one.nth(1), 1.8, 6.0), 0.12, 0.15); }
            out
        }),
        strewn(luck, "creak", comes(4, 2, 9.0, [0.25, 0.5]), |l| {
            // It sticks and slips, faster as the pull grows, and the hull is its sounding board.
            let long = between(l.why("long"), 0.7, 1.4);
            let (from, to) = (between(l.why("from"), 24.0, 38.0), between(l.why("to"), 44.0, 85.0));
            let slips = throat(LOW, long, |t| glide(from, to, (std::f32::consts::PI * t / long).sin()), 0.5, l.why("slips"));
            let k = between(l.why("wood"), 0.85, 1.2);
            mouth(&slips, &[(310.0 * k, 50.0, 0.9), (570.0 * k, 70.0, 1.0), (930.0 * k, 110.0, 0.7), (1650.0 * k, 260.0, 0.25)]).shaped(|t| (std::f32::consts::PI * t / long).sin().powf(1.3)).echoing(0.3, 11.0, 1500.0, 0.2)
        }),
        strewn(luck, "tackle", comes(4, 2, 8.0, [0.10, 0.24]), |l| {
            let mut out = Tape::silent(MID, 0.05);
            let hz = between(l.why("hz"), 1900.0, 2700.0);
            let mut at = 0.0;
            for n in 0..between(l.why("many"), 2.0, 6.0) as i64 {
                let one = l.why("tap").nth(n);
                out.lay_and_grow(&struck(MID, &[(hz, 0.22, 1.0), (hz * 1.48, 0.16, 0.6), (hz * 2.2, 0.09, 0.3), (hz * 0.31, 0.06, 0.5)], 0.0005), at, between(one, 0.4, 1.0));
                at += between(one.nth(1), 0.16, 0.6);
            }
            out.from_afar(40.0)
        }),
        strewn(luck, "crate", comes(3, 1, 13.0, [0.3, 0.5]), |l| {
            let mut out = plank(MID, between(l.nth(1), 130.0, 180.0), l).times(1.2);
            out.lay_and_grow(&plank(MID, between(l.nth(2), 190.0, 260.0), l.nth(3)), between(l.nth(4), 0.09, 0.2), 0.7);
            out.from_afar(50.0).echoing(0.5, 18.0, 1700.0, 0.25)
        }),
        strewn(luck, "call", comes(3, 1, 17.0, [0.25, 0.4]), creatures::call),
    ])
}

/// Wagons are put together: a roll, and a row of buffers that takes the push from one to
/// the next.
fn yard(luck: Chance) -> (Ground, Vec<Strewn>) {
    let roll = ground(luck, "yard", 2, 0.5, 0.8, |l| {
        let rattle = wander(l, "rattle", 5.0);
        Tape::pink(LOW, 5.0 + GROWS, l.why("roll")).low(700.0).shaped(|t| 0.7 + 0.5 * rattle.at(t))
    }).swaying(0.3, 0.25, 1.0);
    let buffers = strewn(luck, "buffers", comes(4, 1, 11.0, [0.4, 0.65]), |l| {
        let mut out = Tape::silent(MID, 0.05);
        let mut at = 0.0;
        for n in 0..between(l.why("many"), 4.0, 9.0) as i64 {
            let one = l.why("pair").nth(n);
            let mut modes = iron(one, 320.0, 2600.0, 9, 0.28);
            modes.push((95.0, 0.12, 1.1));
            out.lay_and_grow(&struck(MID, &modes, 0.0012), at, 0.5 * 0.86f32.powi(n as i32) * between(one.nth(99), 0.7, 1.0));
            at += between(one.nth(98), 0.10, 0.17);
        }
        out.from_afar(110.0).echoing(0.6, 24.0, 2000.0, 0.25)
    });
    let wagons = strewn(luck, "wagons", comes(2, 1, 23.0, [0.3, 0.45]), |l| rolling(LOW, l, 9.0, 2).from_afar(120.0));
    (roll, vec![buffers, wagons])
}

/// The yard while engines burn coal: a hiss, and a few strokes of a small one.
pub(super) fn railway(luck: Chance) -> Made {
    let (roll, mut single) = yard(luck);
    single.push(strewn(luck, "steam", comes(3, 1, 14.0, [0.14, 0.24]), |l| {
        let long = between(l.why("long"), 1.4, 2.6);
        Tape::noise(MID, long, l.why("hiss")).high(1300.0).dull(3000.0).shaped(|t| step(0.0, 0.09, t) * (-t / long * 2.4).exp()).faded(0.0, long * 0.4).from_afar(70.0)
    }));
    single.push(strewn(luck, "shunter", comes(3, 1, 17.0, [0.4, 0.6]), |l| {
        let mut out = Tape::silent(LOW, 0.05);
        let gap = between(l.why("gap"), 0.36, 0.5);
        for n in 0..between(l.why("many"), 4.0, 9.0) as i64 { let one = l.why("stroke").nth(n); out.lay_and_grow(&puff(LOW, 0.36, 240.0, one), n as f32 * gap, between(one, 0.7, 1.0)); }
        out.from_afar(140.0).echoing(0.6, 26.0, 1500.0, 0.3)
    }));
    laid(luck, vec![roll], single)
}

/// And after them: a diesel that takes up its load, and the air of the brakes.
pub(super) fn railway_later(luck: Chance) -> Made {
    let (roll, mut single) = yard(luck);
    single.push(strewn(luck, "diesel", comes(3, 1, 14.0, [0.45, 0.65]), |l| {
        let long = between(l.why("long"), 4.0, 5.5);
        let hz = between(l.why("hz"), 31.0, 40.0);
        let load = move |t: f32| step(0.4, 1.4, t) * (1.0 - step(long - 1.5, long - 0.4, t));
        motor(LOW, long, |t| hz * (1.0 + 0.5 * load(t)), 0.12, l).bump(450.0, 0.7, 8.0).shaped(|t| 0.45 + 0.55 * load(t)).faded(0.6, 0.8).from_afar(110.0)
    }));
    single.push(strewn(luck, "brakes", comes(3, 1, 18.0, [0.12, 0.2]), |l| {
        let long = between(l.why("long"), 0.5, 1.1);
        Tape::noise(MID, long, l.why("air")).high(1500.0).dull(3200.0).shaped(|t| step(0.0, 0.03, t) * (-t / long * 3.2).exp()).faded(0.0, long * 0.3).from_afar(70.0)
    }));
    laid(luck, vec![roll], single)
}

/// A building site, from over the road: nails, a saw, a mallet, planks, somebody who calls.
pub(super) fn building(luck: Chance) -> Made {
    let off = |sound: Tape| sound.from_afar(70.0).echoing(0.45, 17.0, 2000.0, 0.3);
    laid(luck, vec![], vec![
        strewn(luck, "nails", comes(4, 2, 6.5, [0.3, 0.7]), move |l| off(nail(MID, l))),
        strewn(luck, "saw", comes(3, 1, 11.0, [0.3, 0.45]), move |l| off(sawing(MID, l))),
        strewn(luck, "mallet", comes(3, 1, 8.0, [0.35, 0.55]), move |l| {
            let mut out = Tape::silent(MID, 0.05);
            let hz = between(l.why("hz"), 380.0, 520.0);
            let mut at = 0.0;
            for n in 0..between(l.why("many"), 4.0, 9.0) as i64 {
                let one = l.why("tap").nth(n);
                let tap = struck(MID, &[(hz, 0.06, 1.0), (hz * 1.7, 0.04, 0.6), (hz * 3.3, 0.02, 0.3), (2900.0, 0.05, 0.10)], 0.0011);
                out.lay_and_grow(&tap, at, between(one, 0.6, 1.0));
                at += between(one.nth(1), 0.27, 0.40);
            }
            off(out)
        }),
        strewn(luck, "plank", comes(4, 1, 9.0, [0.35, 0.6]), move |l| {
            let mut out = Tape::silent(MID, 0.05);
            let hz = between(l.why("hz"), 170.0, 260.0);
            for (n, at) in [0.0f32, 0.11, 0.17, 0.21].iter().enumerate() { out.lay_and_grow(&plank(MID, hz, l.nth(n as i64)), *at, 0.8 * 0.5f32.powi(n as i32)); }
            off(out)
        }),
        strewn(luck, "call", comes(3, 1, 19.0, [0.2, 0.34]), creatures::call),
    ])
}
