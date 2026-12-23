//! Works by their trade, as heard from the gate. Each has one thing that keeps its time, and
//! things that people do in between.

use super::signals::puff;
use super::strokes::plank;
use super::{Comes, HIGH, LOW, MID, Made, ground, laid, strewn};
use crate::bed::{GROWS, Ground};
use crate::tape::*;
use base::Chance;
use std::f32::consts::{PI, TAU};

fn u(l: Chance, n: i64) -> f32 { l.nth(n).unit() as f32 }
fn comes(takes: i64, many: usize, every: f32, loud: [f32; 2]) -> Comes { Comes { takes, many, every, loud, differ: 0.05 } }

/// In a hall of brick, with its door open.
fn in_hall(sound: Tape) -> Tape { sound.from_afar(40.0).echoing(0.7, 24.0, 2200.0, 0.3) }

/// Shafts, belts and pulleys under a roof: a low hum that flutters.
fn shafts(luck: Chance, loud: f32) -> Ground {
    ground(luck, "shafts", 2, loud, 0.7, |l| {
        let long = 5.0 + GROWS;
        let flutter = wander(l, "flutter", 7.0);
        let low = Tape::pink(LOW, long, l.why("low")).high(90.0).low(300.0).to_strength(1.0);
        let belts = Tape::noise(LOW, long, l.why("belts")).band(520.0, 1.0).to_strength(0.45).shaped(|t| 0.4 + flutter.at(t));
        low.with(&belts, 1.0)
    })
}

/// Fire in a hearth or a furnace: a roar below 500 hertz that flickers some ten times a
/// second, and now and then a crack.
fn fire(rate: f32, long: f32, l: Chance) -> Tape {
    let (quick, slow) = (wander(l, "quick", 11.0), wander(l, "slow", 0.8));
    let mut out = Tape::pink(rate, long, l.why("roar")).high(100.0).low(480.0).to_strength(1.0).shaped(|t| (0.6 + 0.5 * quick.at(t)) * (0.7 + 0.5 * slow.at(t)));
    for (n, at) in crate::tape::strewn(l.why("cracks"), long, 2.5).into_iter().enumerate() {
        let one = l.why("crack").nth(n as i64);
        out.lay(&struck(rate, &[(between(one.nth(1), 900.0, 2600.0), 0.012, 1.0)], 0.0004), at, 1.6 * u(one, 2).powi(2));
    }
    out
}

/// Something heavy on something hard: a thud in the ground and the iron that rings with it.
fn blow(rate: f32, ground: f32, lo: f32, hi: f32, ring: f32, l: Chance) -> Tape {
    let mut modes = iron(l, lo, hi, 9, ring);
    for m in &mut modes { m.2 *= 0.45; }
    modes.push((ground, 0.16, 1.3));
    modes.push((ground * 2.3, 0.09, 0.7));
    struck(rate, &modes, 0.0011)
}

fn taps(rate: f32, l: Chance, many: [f32; 2], gap: [f32; 2], one: impl Fn(Chance) -> Tape) -> Tape {
    let mut out = Tape::silent(rate, 0.05);
    let mut at = 0.0;
    for n in 0..between(l.why("how many"), many[0], many[1]) as i64 {
        let this = l.why("tap").nth(n);
        out.lay_and_grow(&one(this), at, between(this.why("force"), 0.65, 1.0));
        at += between(this.why("gap"), gap[0], gap[1]);
    }
    out
}

/// A file on iron: noise with the pitch of its cut, forward only.
fn file(l: Chance) -> Tape {
    taps(MID, l, [3.0, 7.0], [0.42, 0.55], |l| {
        let long = between(l.nth(1), 0.24, 0.32);
        Tape::noise(MID, long, l.why("cut")).band(between(l.nth(2), 1700.0, 2300.0), 1.3).with(&Tape::noise(MID, long, l.why("sing")).band(3300.0, 9.0), 0.8).shaped(|t| (PI * t / long).sin().powf(0.7))
    })
}

/// A standing steam engine: a turn a second, two strokes of the exhaust in it, a valve that
/// clicks, a flywheel, and steam that escapes where it can.
pub(super) fn engine(luck: Chance) -> Made {
    let beat = ground(luck, "beat", 2, 1.0, 0.0, |l| {
        let long = 4.0 + GROWS;
        let wheel = Tape::pink(LOW, long, l.why("wheel")).high(45.0).low(190.0).to_strength(0.32).shaped(|t| 0.75 + 0.35 * (TAU * t).sin());
        let mut out = wheel;
        for n in 0..10i64 {
            let one = l.why("stroke").nth(n);
            let at = n as f32 * 0.5;
            // The far end of the cylinder has the longer pipe.
            out.lay(&puff(LOW, 0.40, if n % 2 == 0 { 230.0 } else { 205.0 }, one), at + 0.02, if n % 2 == 0 { 1.0 } else { 0.82 } * between(one, 0.9, 1.0));
            out.lay(&struck(LOW, &[(between(one.nth(1), 1150.0, 1250.0), 0.03, 0.8), (2650.0, 0.02, 0.4), (320.0, 0.05, 0.5)], 0.0007), at + 0.27, 0.35);
        }
        out
    });
    let steam = ground(luck, "steam", 2, 0.22, 0.9, |l| Tape::noise(LOW, 4.0 + GROWS, l.why("steam")).high(1400.0).dull(3000.0)).swaying(0.6, 0.2, 1.0);
    laid(luck, vec![beat, steam], vec![
        strewn(luck, "valve", comes(3, 1, 17.0, [0.2, 0.32]), |l| { let long = between(l.why("long"), 0.9, 2.0); Tape::noise(LOW, long, l.why("blow")).high(1100.0).dull(2600.0).shaped(|t| step(0.0, 0.06, t) * (1.0 - step(long * 0.6, long, t))) }),
        strewn(luck, "shovel", comes(3, 1, 13.0, [0.2, 0.35]), |l| in_hall(shovel(LOW, l))),
    ])
}

/// Coal or gravel off a shovel: a scrape and a rattle.
fn shovel(rate: f32, l: Chance) -> Tape {
    let mut out = Tape::noise(rate, 0.32, l.why("scrape")).band(1900.0, 1.4).to_strength(0.4).shaped(|t| (PI * (t / 0.32)).sin().max(0.0));
    rubble(&mut out, 0.42, 0.55, 90.0, l);
    out.lay_and_grow(&struck(rate, &iron(l.why("blade"), 700.0, 3200.0, 5, 0.12), 0.0006), 0.30, 0.18);
    out
}

/// Stones, coal or ore that roll over each other from this second on.
fn rubble(out: &mut Tape, at: f32, long: f32, a_second: f32, l: Chance) {
    for (n, t) in crate::tape::strewn(l.why("rubble"), long, a_second).into_iter().enumerate() {
        let one = l.why("stone").nth(n as i64);
        let hz = glide(480.0, 2300.0, u(one, 1));
        let stone = struck(out.rate, &[(hz, 0.028, 1.0), (hz * 1.7, 0.018, 0.5)], 0.0007);
        out.lay_and_grow(&stone, at + t, 0.42 * u(one, 2).powi(2) * (1.0 - t / long * 0.8) + 0.04);
    }
}

pub(super) fn any(luck: Chance) -> Made {
    laid(luck, vec![shafts(luck, 0.2)], vec![
        strewn(luck, "taps", comes(4, 1, 7.0, [0.35, 0.6]), |l| { let hz = between(l.why("hz"), 420.0, 700.0); in_hall(taps(MID, l, [3.0, 8.0], [0.24, 0.42], |l| struck(MID, &[(hz, 0.06, 1.0), (hz * 2.1, 0.05, 0.6), (hz * 4.6, 0.05, 0.3)], 0.0009).times(between(l.nth(4), 0.8, 1.0)))) }),
        strewn(luck, "file", comes(3, 1, 11.0, [0.22, 0.36]), |l| in_hall(file(l))),
        strewn(luck, "knock", comes(4, 1, 9.0, [0.35, 0.6]), |l| in_hall(plank(MID, between(l.nth(1), 150.0, 240.0), l))),
        strewn(luck, "clank", comes(3, 1, 15.0, [0.2, 0.34]), |l| in_hall(blow(MID, 130.0, 600.0, 3000.0, 0.22, l))),
    ])
}

/// A mill: stones that turn twice a second and more, and a shaken shoe that lets the grain
/// in, four taps to a turn. Bakers and brewers have the same roof here.
pub(super) fn food(luck: Chance) -> Made {
    let stones = ground(luck, "stones", 2, 1.0, 0.0, |l| {
        const TURN: f32 = 0.5;
        let long = 5.0 + GROWS;
        let mut out = Tape::pink(LOW, long, l.why("stones")).high(55.0).low(480.0).to_strength(0.30).shaped(|t| 0.8 + 0.22 * (TAU * t / TURN).sin());
        for n in 0..(long / TURN * 4.0) as i64 {
            let one = l.why("tap").nth(n);
            let hz = between(l.why("damsel"), 480.0, 560.0);
            out.lay(&struck(LOW, &[(hz, 0.035, 1.0), (hz * 2.3, 0.025, 0.55)], 0.0011), (n as f32 + between(one.nth(1), 0.0, 0.10)) * TURN / 4.0, [1.6, 0.9, 1.2, 0.9][(n % 4) as usize] * between(one, 0.7, 1.0));
        }
        out
    });
    let bran = ground(luck, "bran", 2, 0.25, 0.9, |l| Tape::noise(LOW, 4.0 + GROWS, l.why("bran")).high(900.0).dull(1800.0)).swaying(0.8, 0.3, 1.0);
    laid(luck, vec![stones, bran], vec![
        strewn(luck, "sack", comes(3, 1, 11.0, [0.4, 0.6]), |l| { let long = 0.5; Tape::noise(LOW, long, l.why("cloth")).low(500.0).shaped(|t| step(0.0, 0.01, t) * (-t * 13.0).exp()).with(&struck(LOW, &[(95.0, 0.14, 1.0)], 0.008), 0.6).echoing(0.4, 14.0, 1200.0, 0.2) }),
        strewn(luck, "grain", comes(3, 1, 13.0, [0.2, 0.34]), |l| { let long = between(l.why("long"), 1.6, 2.6); Tape::noise(MID, long, l.why("grain")).high(1500.0).dull(3200.0).shaped(|t| (PI * t / long).sin().powf(0.6)) }),
    ])
}

/// Two at the anvil, a heavier hammer behind them, a hearth, and iron put into water.
pub(super) fn metal(luck: Chance) -> Made {
    let hearth = ground(luck, "hearth", 2, 0.24, 0.8, |l| fire(LOW, 5.0 + GROWS, l)).swaying(0.4, 0.6, 1.0);
    laid(luck, vec![hearth], vec![
        strewn(luck, "anvil", comes(4, 2, 7.5, [0.22, 0.5]), |l| {
            // One anvil has its own notes; hot iron on it takes the edge off each blow.
            let face = iron(l.why("face"), 1100.0, 5200.0, 8, 0.75);
            let heavy = struck(HIGH, &face, 0.0004);
            let light = struck(HIGH, &face, 0.0003);
            let thud = struck(HIGH, &[(210.0, 0.05, 1.0), (520.0, 0.04, 0.7), (1240.0, 0.03, 0.4)], 0.0010);
            let mut out = Tape::silent(HIGH, 0.05);
            let beat = between(l.why("beat"), 0.50, 0.62);
            for n in 0..between(l.why("many"), 3.0, 7.0) as i64 {
                let one = l.why("blow").nth(n);
                let at = n as f32 * beat;
                out.lay_and_grow(&heavy, at, 0.32 * between(one, 0.7, 1.0));
                out.lay_and_grow(&thud, at, 0.8);
                // The smith lets the hammer dance on the bare anvil while he turns the piece.
                if u(one, 1) < 0.6 { out.lay_and_grow(&light, at + beat * 0.52, 0.16); }
                if u(one, 1) < 0.3 { out.lay_and_grow(&light, at + beat * 0.70, 0.10); }
            }
            in_hall(out)
        }),
        strewn(luck, "heavy hammer", comes(3, 1, 12.0, [0.5, 0.75]), |l| {
            let beat = between(l.why("beat"), 0.72, 0.9);
            let mut out = taps(LOW, l, [3.0, 6.0], [beat, beat * 1.03], |l| blow(LOW, 85.0, 380.0, 2400.0, 0.3, l));
            // Steam lifts it again.
            for n in 0..(out.seconds() / beat) as i64 { out.lay(&puff(LOW, 0.3, 420.0, l.why("steam").nth(n)), (n as f32 + 0.42) * beat, 0.16); }
            in_hall(out)
        }),
        strewn(luck, "quench", comes(3, 1, 17.0, [0.2, 0.3]), |l| { let long = between(l.why("long"), 0.9, 1.6); Tape::noise(MID, long, l.why("hiss")).swept(|t| 3600.0 * (-t * 1.3).exp() + 700.0, 0.6).shaped(|t| step(0.0, 0.03, t) * (-t * 2.8).exp()) }),
    ])
}

/// One loom: a stick throws the shuttle across, it lands, and the reed beats the thread
/// home; then the same from the other side.
fn loom(rate: f32, long: f32, beat: f32, l: Chance) -> Tape {
    let mut out = Tape::silent(rate, long);
    // No two looms are of the same wood and iron, and each part of one has a note of its own.
    let k: [f32; 5] = std::array::from_fn(|n| glide(0.66, 1.5, u(l.why("k"), n as i64)));
    let begin = u(l, 1) * beat;
    for n in 0..(long / beat) as i64 + 1 {
        let one = l.why("pick").nth(n);
        let at = begin + (n as f32 + between(one.nth(1), -0.015, 0.015)) * beat;
        let side = if n % 2 == 0 { 1.0 } else { 1.09 };
        let throw = struck(rate, &[(540.0 * k[0] * side, 0.045, 1.0), (1180.0 * k[1] * side, 0.035, 0.8), (2350.0 * k[2], 0.02, 0.5)], 0.0008);
        let home = struck(rate, &[(190.0 * k[3], 0.07, 1.0), (360.0 * k[4], 0.05, 0.7), (3100.0 * k[2], 0.018, 0.15)], 0.0022);
        out.lay(&throw, at.max(0.0), 0.7 * between(one.nth(2), 0.75, 1.0));
        out.lay(&throw, at.max(0.0) + 0.105, 0.34 * between(one.nth(3), 0.75, 1.0));
        out.lay(&home, at.max(0.0) + beat * 0.52, 0.8 * between(one.nth(4), 0.8, 1.0));
    }
    out
}

pub(super) fn cloth(luck: Chance) -> Made {
    let shed = ground(luck, "shed", 2, 1.0, 0.8, |l| {
        let long = 6.0 + GROWS;
        let mut out = Tape::pink(LOW, long, l.why("belts")).high(70.0).low(500.0).to_strength(0.045);
        for n in 0..9i64 { let one = l.why("loom").nth(n); out.lay(&loom(LOW, long, between(one.why("beat"), 0.30, 0.40), one), 0.0, between(one.why("near"), 0.3, 0.9)); }
        out.from_afar(45.0).under_a_roof(0.8, 28.0, 1800.0, 0.35)
    });
    laid(luck, vec![shed], vec![
        strewn(luck, "near loom", comes(3, 1, 9.0, [0.35, 0.5]), |l| loom(LOW, 3.6, between(l.why("beat"), 0.33, 0.37), l).faded(0.7, 0.9).echoing(0.6, 24.0, 2000.0, 0.2)),
        strewn(luck, "bobbins", comes(3, 1, 13.0, [0.14, 0.24]), |l| taps(MID, l, [5.0, 12.0], [0.03, 0.12], |l| struck(MID, &bar(&BAR[..3], between(l.nth(1), 900.0, 1500.0), 0.08, 1.0, 0.4), 0.0006)).echoing(0.5, 20.0, 2500.0, 0.25)),
    ])
}

/// A frame saw, two strokes a second and driven by a wheel; a round blade that whines, sinks
/// in the cut and rises again; planks.
pub(super) fn wood(luck: Chance) -> Made {
    let frame = ground(luck, "frame", 2, 0.75, 0.0, |l| {
        const STROKE: f32 = 0.5;
        let long = 5.0 + GROWS;
        let mut turned = 0.0f32;
        let speed = |t: f32| (TAU * t / STROKE).sin();
        let cut = Tape::noise(MID, long, l.why("cut")).high(500.0).swept(|t| 800.0 + 1300.0 * speed(t).max(0.0), 0.8).to_strength(1.0).shaped(|t| {
            turned += 120.0 * speed(t).abs() / MID;
            // It cuts on the way down and slides on the way up.
            let v = speed(t);
            (if v > 0.0 { v.powf(0.8) } else { 0.16 * -v }) * (0.55 + 0.45 * (TAU * turned).sin())
        });
        let mut out = cut.with(&Tape::pink(MID, long, l.why("wheel")).high(90.0).low(300.0).to_strength(0.14), 1.0);
        for n in 0..(long / STROKE) as i64 { let one = l.why("crank").nth(n); out.lay(&plank(MID, 150.0, one), (n as f32 + 0.75) * STROKE, 0.55 * between(one, 0.8, 1.0)); }
        out.from_afar(45.0)
    });
    laid(luck, vec![frame, shafts(luck, 0.12)], vec![
        strewn(luck, "round saw", comes(3, 1, 12.0, [0.28, 0.42]), |l| {
            let long = between(l.why("long"), 2.4, 3.4);
            let hz = between(l.why("teeth"), 640.0, 780.0);
            let (from, to) = (0.5, long - 0.7);
            // The blade slows while it cuts, and the pitch of its teeth tells it.
            let load = move |t: f32| step(from, from + 0.25, t) * (1.0 - step(to, to + 0.2, t));
            let whine = mouth(&throat(MID, long, |t| hz * (1.0 - 0.09 * load(t)), 0.05, l.why("blade")), &[(hz, 120.0, 1.0), (hz * 2.0, 200.0, 0.45), (hz * 3.0, 300.0, 0.25)]).to_strength(0.30);
            let cut = Tape::noise(MID, long, l.why("cut")).band(2300.0, 0.7).to_strength(1.0).shaped(move |t| 0.05 + load(t));
            in_hall(whine.shaped(move |t| 0.45 + 0.55 * load(t)).with(&cut, 0.65).faded(0.4, 0.5))
        }),
        strewn(luck, "planks", comes(4, 1, 8.0, [0.35, 0.6]), |l| { let hz = between(l.why("hz"), 180.0, 300.0); in_hall(taps(MID, l, [2.0, 5.0], [0.12, 0.34], |l| plank(MID, hz, l))) }),
    ])
}

/// Quarry and yard: chisels that ring, a crusher that growls, stones that slide.
pub(super) fn stone(luck: Chance) -> Made {
    let crusher = ground(luck, "crusher", 2, 0.2, 0.8, |l| {
        let long = 5.0 + GROWS;
        let jaw = wander(l, "jaw", 6.0);
        let mut out = Tape::pink(LOW, long, l.why("low")).high(90.0).low(380.0).to_strength(0.10).shaped(|t| 0.5 + jaw.at(t));
        for (n, at) in crate::tape::strewn(l.why("crack"), long, 28.0).into_iter().enumerate() {
            let one = l.why("one").nth(n as i64);
            let hz = glide(230.0, 1300.0, u(one, 1));
            out.lay(&struck(LOW, &[(hz, 0.03, 1.0), (hz * 1.9, 0.02, 0.5)], 0.0009), at, 0.25 * u(one, 2).powi(2));
        }
        out.from_afar(90.0)
    });
    laid(luck, vec![crusher], vec![
        strewn(luck, "chisel", comes(5, 3, 7.0, [0.22, 0.6]), |l| {
            let steel = iron(l.why("steel"), 1900.0, 5200.0, 4, 0.10);
            in_hall(taps(HIGH, l, [5.0, 12.0], [0.33, 0.46], |l| {
                let k = between(l.nth(7), 0.98, 1.02);
                let modes: Vec<Mode> = steel.iter().map(|m| (m.0 * k, m.1, m.2 * 0.55)).chain([(720.0, 0.022, 0.8), (1450.0, 0.016, 0.6)]).collect();
                struck(HIGH, &modes, 0.0003)
            }))
        }),
        strewn(luck, "slide", comes(3, 1, 13.0, [0.3, 0.5]), |l| { let mut out = Tape::silent(MID, 0.05); rubble(&mut out, 0.0, between(l.why("long"), 0.9, 1.7), 70.0, l); in_hall(out) }),
    ])
}

/// Vats that seethe, a pump, a valve that lets go.
pub(super) fn chemical(luck: Chance) -> Made {
    let vats = ground(luck, "vats", 2, 0.9, 0.8, |l| {
        let long = 6.0 + GROWS;
        let mut out = Tape::pink(LOW, long, l.why("low")).high(70.0).low(330.0).to_strength(0.045);
        for (n, at) in crate::tape::strewn(l.why("bubbles"), long, 38.0).into_iter().enumerate() {
            let one = l.why("bubble").nth(n as i64);
            bubble(&mut out, at, glide(5.0, 19.0, u(one, 1)), 0.05 + 0.16 * u(one, 2).powi(2), 0.10 * u(one, 3));
        }
        out
    });
    let pump = ground(luck, "pump", 2, 0.4, 0.0, |l| {
        let mut out = Tape::silent(LOW, 4.5 + GROWS);
        for n in 0..7i64 {
            let one = l.why("stroke").nth(n);
            let at = n as f32 * 0.9;
            out.lay(&Tape::noise(LOW, 0.42, one.why("draw")).band(520.0, 1.6).shaped(|t| (PI * t / 0.42).sin().max(0.0)), at, 0.5);
            out.lay(&struck(LOW, &[(120.0, 0.09, 1.0), (290.0, 0.06, 0.6), (980.0, 0.03, 0.2)], 0.0028), at + 0.45, 0.9);
        }
        out
    });
    laid(luck, vec![vats, pump], vec![
        strewn(luck, "valve", comes(3, 1, 12.0, [0.16, 0.28]), |l| { let long = between(l.why("long"), 0.8, 2.2); Tape::noise(MID, long, l.why("hiss")).high(1300.0).dull(3200.0).shaped(|t| step(0.0, 0.05, t) * (-t / long * 2.2).exp()).faded(0.0, long * 0.35) }),
        strewn(luck, "clank", comes(3, 1, 16.0, [0.2, 0.32]), |l| in_hall(blow(MID, 140.0, 500.0, 2600.0, 0.35, l))),
    ])
}

/// Coke, gas, oil and current: ovens in a row, coal down a chute.
pub(super) fn fuel(luck: Chance) -> Made {
    let ovens = ground(luck, "ovens", 2, 0.4, 0.8, |l| fire(LOW, 6.0 + GROWS, l).bump(150.0, 1.0, 3.0)).swaying(0.3, 0.6, 1.0);
    laid(luck, vec![ovens], vec![
        strewn(luck, "chute", comes(3, 1, 10.0, [0.35, 0.55]), |l| { let mut out = Tape::silent(MID, 0.05); rubble(&mut out, 0.0, between(l.why("long"), 1.2, 2.2), 110.0, l); in_hall(out.dull(2600.0)) }),
        strewn(luck, "shovel", comes(4, 1, 7.0, [0.25, 0.45]), |l| in_hall(shovel(MID, l))),
        strewn(luck, "door", comes(3, 1, 15.0, [0.35, 0.5]), |l| in_hall(blow(MID, 105.0, 330.0, 2200.0, 0.4, l))),
        strewn(luck, "steam", comes(2, 1, 21.0, [0.14, 0.22]), |l| { let long = between(l.why("long"), 1.2, 2.4); Tape::noise(LOW, long, l.why("hiss")).high(1200.0).dull(2600.0).shaped(|t| step(0.0, 0.08, t) * (-t / long * 2.4).exp()).faded(0.0, long * 0.4) }),
    ])
}

/// A hum of coils: twice the beat of the current and its overtones. All of them are in step,
/// so it hardly moves.
fn hum(rate: f32, long: f32, l: Chance) -> Tape {
    let slow = wander(l, "slow", 0.8);
    Tape::written(rate, long, |t| {
        let x = (100.0 * t).fract();
        let a = |n: f32| (TAU * n * x).sin();
        (a(1.0) + 0.55 * a(2.0) + 0.32 * a(3.0) + 0.12 * a(4.0) + 0.14 * a(6.0)) * (0.85 + 0.3 * slow.at(t))
    })
}

pub(super) fn machine(luck: Chance) -> Made {
    // Whole tenths of a second of hum: one take grows out of the other in step.
    let lathes = ground(luck, "lathes", 2, 0.4, 0.0, |l| {
        let long = 4.0 + GROWS;
        let gears = mouth(&throat(LOW, long, |_| 220.0, 0.08, l.why("gears")), &[(440.0, 200.0, 0.8), (1100.0, 400.0, 0.4)]).to_strength(0.16);
        hum(LOW, long, l).to_strength(0.3).with(&gears, 1.0).with(&Tape::pink(LOW, long, l.why("low")).high(70.0).low(700.0).to_strength(0.55), 1.0)
    }).alike();
    laid(luck, vec![lathes, shafts(luck, 0.12)], vec![
        strewn(luck, "file", comes(3, 1, 9.0, [0.28, 0.45]), |l| in_hall(file(l))),
        strewn(luck, "drill", comes(3, 1, 13.0, [0.2, 0.34]), |l| {
            let long = between(l.why("long"), 1.3, 2.3);
            let load = move |t: f32| step(0.2, 0.45, t) * (1.0 - step(long - 0.4, long - 0.15, t));
            let turn = mouth(&throat(MID, long, |t| 310.0 * (1.0 - 0.13 * load(t)), 0.12, l.why("turn")), &[(620.0, 260.0, 0.9), (1500.0, 500.0, 0.6)]).to_strength(0.4);
            let chip = Tape::noise(MID, long, l.why("chip")).band(2600.0, 1.2).to_strength(0.6).shaped(load);
            in_hall(turn.with(&chip, 1.0).faded(0.15, 0.25))
        }),
        strewn(luck, "clink", comes(4, 1, 7.0, [0.2, 0.4]), |l| { let set = iron(l.why("set"), 900.0, 4200.0, 6, 0.3); in_hall(taps(MID, l, [1.0, 4.0], [0.14, 0.4], |_| struck(MID, &set, 0.0005))) }),
    ])
}

/// Plates are riveted: a burst of quick blows, a dozen a second, and the whole hull or
/// carriage rings with them.
pub(super) fn vehicle(luck: Chance) -> Made {
    laid(luck, vec![shafts(luck, 0.18)], vec![
        strewn(luck, "rivets", comes(4, 2, 9.0, [0.25, 0.5]), |l| {
            let plate = iron(l.why("plate"), 280.0, 3400.0, 11, 0.32);
            let gap = between(l.why("gap"), 0.075, 0.095);
            in_hall(taps(MID, l, [8.0, 17.0], [gap * 0.97, gap * 1.03], |_| struck(MID, &plate, 0.0006)))
        }),
        strewn(luck, "sheet", comes(3, 1, 11.0, [0.25, 0.42]), |l| in_hall(blow(MID, 90.0, 240.0, 2600.0, 0.6, l))),
        strewn(luck, "wrench", comes(3, 1, 9.0, [0.16, 0.28]), |l| in_hall(taps(MID, l, [6.0, 14.0], [0.05, 0.065], |l| struck(MID, &[(1500.0, 0.03, 0.7), (2700.0 * between(l, 0.98, 1.02), 0.03, 1.0), (4100.0, 0.02, 0.5)], 0.0003)))),
        strewn(luck, "taps", comes(3, 1, 8.0, [0.3, 0.5]), |l| { let set = iron(l.why("set"), 420.0, 2800.0, 7, 0.22); in_hall(taps(MID, l, [3.0, 6.0], [0.3, 0.42], |_| struck(MID, &set, 0.0008))) }),
    ])
}

/// Where telegraphs, radios and computers are put together it is nearly quiet: air that is
/// kept clean, tweezers and small screws, a driver that whirrs, and a thing that is tried and
/// answers with two notes.
pub(super) fn message(luck: Chance) -> Made {
    let air = ground(luck, "air", 2, 0.45, 0.8, |l| Tape::pink(LOW, 5.0 + GROWS, l.why("air")).band(480.0, 0.5)).swaying(0.2, 0.7, 1.0);
    laid(luck, vec![air], vec![
        strewn(luck, "tweezers", comes(5, 2, 5.0, [0.16, 0.34]), |l| in_hall(taps(MID, l, [3.0, 9.0], [0.12, 0.36], |l| struck(MID, &[(between(l.nth(1), 1700.0, 2600.0), 0.03, 1.0), (between(l.nth(2), 3000.0, 4300.0), 0.02, 0.6), (620.0, 0.02, 0.4)], 0.0004)))),
        strewn(luck, "driver", comes(4, 1, 8.0, [0.22, 0.36]), |l| {
            let long = between(l.why("long"), 0.5, 0.9);
            // It takes hold at the end, and slows.
            let bites = long * 0.72;
            let motor = throat(MID, long, |t| 410.0 * step(-0.05, 0.12, t).max(0.2) * (1.0 - 0.35 * step(bites, long, t)), 0.10, l.why("motor"));
            in_hall(mouth(&motor, &[(820.0, 300.0, 1.0), (1900.0, 600.0, 0.6), (3300.0, 900.0, 0.3)]).faded(0.02, 0.05))
        }),
        strewn(luck, "tried", comes(3, 1, 19.0, [0.10, 0.17]), |l| {
            let hz = between(l.why("hz"), 0.97, 1.03);
            in_hall(sung(MID, &[note(0.0, 0.09, 1046.5 * hz, 1046.5 * hz, 0.9), note(0.13, 0.16, 1396.9 * hz, 1396.9 * hz, 1.0)], 0.012, 0.12))
        }),
        strewn(luck, "drawer", comes(2, 1, 14.0, [0.25, 0.4]), |l| in_hall(plank(MID, between(l.nth(1), 220.0, 320.0), l))),
    ])
}

/// A printing works: paper in, a thud, paper out, a little faster than once a second, and
/// type that is set by hand.
pub(super) fn press(luck: Chance) -> Made {
    let press = ground(luck, "press", 2, 0.9, 0.0, |l| {
        const TURN: f32 = 0.8;
        let long = 6.0 * TURN + GROWS;
        let mut out = Tape::pink(LOW, long, l.why("drive")).high(100.0).low(420.0).to_strength(0.035);
        for n in 0..8i64 {
            let one = l.why("turn").nth(n);
            let at = n as f32 * TURN;
            out.lay(&struck(LOW, &[(115.0, 0.10, 1.0), (260.0, 0.07, 0.7), (640.0, 0.04, 0.35)], 0.0025), at, 0.8 * between(one, 0.9, 1.0));
            for (off, hz, loud) in [(0.16, 1750.0, 0.3), (0.22, 2300.0, 0.22), (0.52, 1350.0, 0.34), (0.60, 2050.0, 0.2)] { out.lay(&struck(LOW, &[(hz, 0.03, 1.0), (hz * 1.7, 0.02, 0.5)], 0.0006), at + off, loud * between(one.nth(1), 0.8, 1.0)); }
            // The sheet.
            out.lay(&Tape::noise(LOW, 0.2, one.why("sheet")).high(1500.0).dull(3000.0).shaped(|t| (PI * t / 0.2).sin().max(0.0).powi(2)), at + 0.30, 0.13);
        }
        out.under_a_roof(0.4, 16.0, 1800.0, 0.15)
    });
    laid(luck, vec![press], vec![
        strewn(luck, "type", comes(4, 2, 6.0, [0.12, 0.26]), |l| in_hall(taps(MID, l, [6.0, 16.0], [0.09, 0.26], |l| struck(MID, &[(between(l.nth(1), 1900.0, 3000.0), 0.02, 1.0), (between(l.nth(2), 3300.0, 4600.0), 0.014, 0.6)], 0.0004)))),
        strewn(luck, "drawer", comes(2, 1, 14.0, [0.25, 0.4]), |l| in_hall(plank(MID, between(l.nth(1), 220.0, 320.0), l))),
    ])
}

/// Down a shaft everything has a long echo. A pump sighs and thuds eight times a minute and
/// more, water drips, picks strike in turn, a tub rolls by, the bell for the cage.
pub(super) fn mine(luck: Chance) -> Made {
    let deep = |sound: Tape| sound.echoing(1.5, 34.0, 1300.0, 0.5);
    let pump = ground(luck, "pump", 2, 0.75, 0.0, |l| {
        const STROKE: f32 = 3.5;
        let long = 2.0 * STROKE + GROWS;
        let mut out = Tape::pink(LOW, long, l.why("deep")).high(45.0).low(170.0).to_strength(0.16);
        for n in 0..3i64 {
            let one = l.why("stroke").nth(n);
            let at = n as f32 * STROKE;
            out.lay(&Tape::pink(LOW, 1.7, one.why("draw")).band(210.0, 1.0).to_strength(0.34).shaped(|t| (PI * t / 1.7).sin().max(0.0).powi(2)), at + 0.1, 1.0);
            out.lay(&struck(LOW, &[(58.0, 0.28, 1.0), (124.0, 0.18, 0.7), (310.0, 0.08, 0.25)], 0.006), at + 1.85, 1.0);
            out.lay(&Tape::noise(LOW, 1.2, one.why("water")).band(650.0, 0.9).to_strength(0.16).shaped(|t| step(0.0, 0.2, t) * (-t * 2.6).exp()), at + 1.95, 1.0);
        }
        out
    });
    laid(luck, vec![pump], vec![
        strewn(luck, "pick", comes(4, 2, 7.0, [0.35, 0.65]), move |l| { let hz = between(l.why("hz"), 620.0, 900.0); deep(taps(LOW, l, [3.0, 7.0], [0.62, 0.85], |l| { let mut out = struck(LOW, &[(hz, 0.04, 1.0), (hz * 2.05, 0.05, 0.6), (hz * 3.4, 0.04, 0.3), (170.0, 0.06, 0.6)], 0.0006); rubble(&mut out, 0.03, 0.22, 40.0, l); out })) }),
        strewn(luck, "drip", comes(4, 2, 5.0, [0.12, 0.26]), move |l| { let mut out = Tape::silent(LOW, 0.3); bubble(&mut out, 0.01, between(l.why("size"), 1.9, 3.6), 0.8, 0.22); deep(out) }),
        strewn(luck, "tub", comes(3, 1, 15.0, [0.35, 0.5]), move |l| deep(super::strokes::rolling(LOW, l, between(l.why("speed"), 21.0, 26.0), 1).dull(900.0))),
        strewn(luck, "cage bell", comes(2, 1, 29.0, [0.12, 0.18]), move |l| deep(taps(LOW, l, [2.0, 4.0], [0.38, 0.42], |_| struck(LOW, &[(1180.0, 0.5, 1.0), (1186.0, 0.5, 0.5), (2790.0, 0.25, 0.4), (4600.0, 0.12, 0.2)], 0.0005)))),
    ])
}

/// After the shafts: a motor at every machine, fans in the roof, a compressor that comes on
/// and goes off.
pub(super) fn motors(luck: Chance) -> Made {
    let coils = ground(luck, "coils", 2, 0.55, 0.0, |l| hum(LOW, 3.0 + GROWS, l)).alike();
    let fans = ground(luck, "fans", 2, 0.8, 0.8, |l| {
        let long = 5.0 + GROWS;
        // Five blades, twenty-four turns a second, a little of it in the noise.
        Tape::pink(LOW, long, l.why("air")).high(90.0).band(420.0, 0.5).shaped(|t| 0.9 + 0.12 * (TAU * 120.0 * t).sin())
    });
    laid(luck, vec![coils, fans], vec![strewn(luck, "compressor", comes(2, 1, 19.0, [0.3, 0.4]), |l| {
        let long = between(l.why("long"), 4.0, 5.5);
        let beats = throat(LOW, long, |t| 24.5 * (0.7 + 0.3 * step(0.0, 0.7, t) - 0.5 * step(long - 0.8, long, t)), 0.12, l.why("beats"));
        mouth(&beats, &[(130.0, 80.0, 1.0), (290.0, 160.0, 0.6), (700.0, 400.0, 0.2)]).faded(0.5, 0.7)
    })])
}
