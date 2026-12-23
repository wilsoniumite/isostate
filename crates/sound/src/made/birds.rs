//! Birds, each by the rule its kind sings by. Most have one nearly pure tone at a time, so
//! a song is a list of notes: how long, from where to where, how often again.

use super::{Comes, HIGH, LOW, MID, Made, ground, laid, strewn};
use crate::bed::{GROWS, Strewn};
use crate::tape::*;
use base::Chance;
use std::f32::consts::TAU;

fn u(l: Chance, n: i64) -> f32 { l.nth(n).unit() as f32 }

/// From a branch some way off: the air takes a little, the wood gives a little back.
fn in_wood(song: Tape, metres: f32) -> Tape { song.from_afar(metres).echoing(0.7, 16.0, 3000.0, 0.22) }
fn in_the_open(song: Tape, metres: f32) -> Tape { song.from_afar(metres).echoing(0.25, 11.0, 2500.0, 0.10) }

/// Blackbird: four to six slow, round whistles between 1.6 and 2.9 kilohertz, never the
/// same tune, and a hurried twitter high above at the end.
fn blackbird(l: Chance) -> Tape {
    let mut notes = Vec::new();
    let mut at = 0.0;
    for n in 0..between(l.why("many"), 4.0, 7.0) as i64 {
        let one = l.why("whistle").nth(n);
        let hz = 1650.0 * 2f32.powf((u(one, 1) * 9.0).floor() / 12.0);
        let long = between(one.nth(2), 0.12, 0.34);
        let bend = between(one.nth(3), 0.86, 1.16);
        notes.push(Note { at, long, hz: [hz, hz * between(one.nth(4), 0.95, 1.12), hz * bend], loud: between(one.nth(5), 0.7, 1.0), shake: if u(one, 6) < 0.25 { (28.0, 0.05) } else { (0.0, 0.0) } });
        at += long + between(one.nth(7), 0.02, 0.09);
    }
    for n in 0..between(l.why("twitter"), 5.0, 10.0) as i64 {
        let one = l.why("high").nth(n);
        let hz = between(one.nth(1), 3800.0, 6400.0);
        let long = between(one.nth(2), 0.025, 0.06);
        notes.push(note(at, long, hz, hz * between(one.nth(3), 0.75, 1.3), 0.22));
        at += long + 0.018;
    }
    in_wood(sung(MID, &notes, 0.018, 0.05), 45.0)
}

/// Song thrush: says a thing and says it again, two to four times, before the next.
fn thrush(l: Chance) -> Tape {
    let mut notes = Vec::new();
    let mut at = 0.0;
    for m in 0..3 {
        let motif = l.why("motif").nth(m);
        let parts = 1 + (u(motif, 1) * 2.99) as i64;
        for _ in 0..2 + (u(motif, 2) * 2.6) as i64 {
            for p in 0..parts {
                let one = motif.why("part").nth(p);
                let hz = between(one.nth(1), 2000.0, 4300.0);
                let long = between(one.nth(2), 0.05, 0.15);
                notes.push(Note { at, long, hz: [hz, hz * between(one.nth(3), 0.8, 1.25), hz * between(one.nth(4), 0.75, 1.2)], loud: 0.9, shake: (0.0, 0.0) });
                at += long + 0.025;
            }
            at += 0.09;
        }
        at += 0.16;
    }
    in_wood(sung(MID, &notes, 0.010, 0.06), 60.0)
}

/// Chaffinch: a run of falling notes that comes down the stairs from 5.5 to 2.8 kilohertz,
/// a little faster at each, and trips over a flourish at the foot.
fn chaffinch(l: Chance) -> Tape {
    let mut notes = Vec::new();
    let many = between(l.why("many"), 10.0, 14.0) as i64;
    let mut at = 0.0;
    for n in 0..many {
        let x = n as f32 / many as f32;
        // Three stairs, on each of which it says the same note some times.
        let stair = (x * 3.0).floor() / 2.0;
        let top = glide(5600.0, 4000.0, stair) * between(l.why("off"), 0.95, 1.05);
        let long = 0.075 - 0.025 * x;
        notes.push(note(at, long, top, top * 0.62, 0.45 + 0.55 * x));
        at += long + 0.05 - 0.02 * x;
    }
    for (long, from, to) in [(0.05, 2900.0, 3900.0), (0.09, 4900.0, 3000.0), (0.13, 3100.0, 4600.0), (0.06, 4400.0, 3000.0)] {
        notes.push(note(at, long, from, to, 1.0));
        at += long + 0.012;
    }
    in_wood(sung(MID, &notes, 0.008, 0.07), 40.0)
}

/// Great tit: two notes, high and low, over and over like a small pump.
fn great_tit(l: Chance) -> Tape {
    let (high, low) = (between(l.why("high"), 5200.0, 6000.0), between(l.why("low"), 3700.0, 4200.0));
    let turned = u(l, 1) < 0.4;
    let beat = between(l.why("beat"), 0.33, 0.42);
    let mut notes = Vec::new();
    for n in 0..between(l.why("many"), 4.0, 8.0) as i64 {
        let at = n as f32 * beat;
        let (a, b) = if turned { (low, high) } else { (high, low) };
        notes.push(note(at, 0.11, a, a * 0.97, 0.8));
        notes.push(note(at + beat * 0.46, 0.15, b, b * 1.01, 1.0));
    }
    in_wood(sung(MID, &notes, 0.012, 0.05), 35.0)
}

/// Chiffchaff: says its name, two notes in no strict order, three a second.
fn chiffchaff(l: Chance) -> Tape {
    let mut notes = Vec::new();
    for n in 0..between(l.why("many"), 9.0, 14.0) as i64 {
        let high = u(l.why("which"), n) < 0.5;
        let top = if high { 6300.0 } else { 5300.0 };
        let foot = if high { 4300.0 } else { 3700.0 };
        notes.push(Note { at: n as f32 * 0.31 + 0.02 * u(l.why("late"), n), long: 0.10, hz: [top, foot, foot * 1.03], loud: if high { 1.0 } else { 0.85 }, shake: (0.0, 0.0) });
    }
    in_wood(sung(MID, &notes, 0.008, 0.05), 50.0)
}

/// Wren: far too loud for its size. Quick figures at 4 to 7 kilohertz with a rattle in the
/// middle.
fn wren(l: Chance) -> Tape {
    let mut notes = Vec::new();
    let mut at = 0.0;
    for part in 0..4i64 {
        let one = l.why("part").nth(part);
        let trill = part == 2;
        let (many, long, gap) = if trill { (18, 0.024, 0.022) } else { (3 + (u(one, 1) * 4.0) as i64, 0.05, 0.03) };
        let (a, b) = (between(one.nth(2), 4600.0, 6900.0), between(one.nth(3), 3800.0, 5600.0));
        for _ in 0..many {
            notes.push(note(at, long, a, b, if trill { 0.9 } else { 0.8 }));
            at += long + gap;
        }
        at += 0.03;
    }
    in_wood(sung(MID, &notes, 0.006, 0.05), 35.0)
}

/// Cuckoo: a third apart, from about 670 down to 545 hertz, once in a second and a quarter.
/// It lowers its voice as the summer comes on; this is one in May.
fn cuckoo(l: Chance) -> Tape {
    let mut notes = Vec::new();
    let beat = between(l.why("beat"), 1.15, 1.3);
    for n in 0..between(l.why("many"), 3.0, 6.0) as i64 {
        let at = n as f32 * beat;
        notes.push(Note { at, long: 0.17, hz: [640.0, 685.0, 660.0], loud: 1.0, shake: (0.0, 0.0) });
        notes.push(Note { at: at + 0.36, long: 0.26, hz: [535.0, 548.0, 535.0], loud: 0.9, shake: (0.0, 0.0) });
    }
    in_wood(sung(LOW, &notes, 0.035, 0.10), 220.0)
}

/// Wood pigeon: five coos, the second long and loud, said three times and broken off.
fn pigeon(l: Chance) -> Tape {
    let hz = between(l.why("hz"), 455.0, 500.0);
    let mut notes = Vec::new();
    let mut at = 0.0;
    for _ in 0..2 + (u(l, 1) * 1.9) as i64 {
        for (long, high, loud, gap) in [(0.22, 0.97, 0.6, 0.06), (0.52, 1.06, 1.0, 0.07), (0.42, 1.0, 0.85, 0.22), (0.17, 1.03, 0.6, 0.08), (0.26, 0.98, 0.7, 0.32)] {
            notes.push(Note { at, long, hz: [hz * high * 0.94, hz * high, hz * high * 0.95], loud, shake: (19.0, 0.012) });
            at += long + gap;
        }
    }
    let song = sung(LOW, &notes, 0.05, 0.16);
    let breath = Tape::noise(LOW, song.seconds(), l.why("breath")).band(hz * 1.05, 5.0);
    // The breath goes with the notes.
    let mut follow = 0.0f32;
    let breath = Tape { rate: LOW, s: breath.s.iter().zip(&song.s).map(|(b, s)| { follow += (s.abs() - follow) * 0.004; b * follow }).collect() };
    in_wood(song.with(&breath, 1.4), 90.0)
}

/// Skylark: minutes without a breath, high over the field: ripples of the same few notes,
/// each said some times and left for another, between two and six kilohertz.
fn skylark(l: Chance) -> Tape {
    let mut notes = Vec::new();
    let mut at = 0.0;
    let mut n = 0;
    while at < 6.0 {
        let one = l.why("figure").nth(n);
        n += 1;
        let long = between(one.nth(1), 0.03, 0.09);
        let from = between(one.nth(2), 2300.0, 5200.0);
        let to = (from * between(one.nth(3), 0.65, 1.5)).clamp(2000.0, 6200.0);
        let gap = between(one.nth(4), 0.012, 0.035);
        let shake = if u(one, 5) < 0.2 { (45.0, 0.06) } else { (0.0, 0.0) };
        for _ in 0..between(one.nth(6), 2.0, 9.0) as i64 {
            notes.push(Note { at, long, hz: [from, (from * to).sqrt(), to], loud: between(one.nth(7), 0.6, 1.0), shake });
            at += long + gap;
        }
        at += 0.02;
    }
    in_the_open(sung(MID, &notes, 0.008, 0.04), 80.0).faded(0.5, 0.8)
}

/// Yellowhammer: "a little bit of bread and no cheese": eight or ten quick notes that grow
/// louder, a high one, and a long one lower.
fn yellowhammer(l: Chance) -> Tape {
    let mut notes = Vec::new();
    let mut at = 0.0;
    let many = between(l.why("many"), 7.0, 11.0) as i64;
    for n in 0..many {
        notes.push(note(at, 0.07, 5400.0, 4400.0, 0.35 + 0.6 * n as f32 / many as f32));
        at += 0.125;
    }
    notes.push(note(at, 0.16, 6300.0, 6100.0, 0.7));
    notes.push(Note { at: at + 0.2, long: 0.55, hz: [4300.0, 4250.0, 4150.0], loud: 0.9, shake: (70.0, 0.01) });
    in_the_open(sung(MID, &notes, 0.010, 0.05), 50.0)
}

/// Quail: three drops of water in the corn.
fn quail(l: Chance) -> Tape {
    let mut notes = Vec::new();
    for n in 0..between(l.why("many"), 3.0, 6.0) as i64 {
        let at = n as f32 * 1.05;
        for (off, long, loud) in [(0.0, 0.06, 0.8), (0.17, 0.045, 0.7), (0.29, 0.09, 1.0)] { notes.push(Note { at: at + off, long, hz: [1500.0, 1950.0, 1650.0], loud, shake: (0.0, 0.0) }); }
    }
    in_the_open(sung(MID, &notes, 0.012, 0.08), 70.0)
}

/// Swallow: a hurried chatter at 2 to 6 kilohertz with a dry rattle at its end.
fn swallow(l: Chance) -> Tape {
    let mut notes = Vec::new();
    let mut at = 0.0;
    for n in 0..between(l.why("many"), 12.0, 20.0) as i64 {
        let one = l.why("note").nth(n);
        let hz = between(one.nth(1), 2600.0, 5600.0);
        let long = between(one.nth(2), 0.03, 0.08);
        notes.push(Note { at, long, hz: [hz, hz * between(one.nth(3), 0.9, 1.4), hz * between(one.nth(4), 0.7, 1.1)], loud: between(one.nth(5), 0.5, 1.0), shake: (0.0, 0.0) });
        at += long + between(one.nth(6), 0.01, 0.045);
    }
    for n in 0..14 { notes.push(note(at + n as f32 * 0.028, 0.014, 3600.0, 2900.0, 0.55)); }
    in_the_open(sung(MID, &notes, 0.006, 0.12), 25.0)
}

/// A bee goes by: some two hundred and thirty strokes of the wing a second.
fn bee(l: Chance) -> Tape {
    let long = between(l.why("long"), 1.6, 2.6);
    let (hz, sway) = (between(l.why("hz"), 205.0, 250.0), wander(l, "sway", 2.5));
    let buzz = throat(LOW, long, |t| hz * (0.94 + 0.12 * sway.at(t)), 0.15, l.why("wing"));
    mouth(&buzz, &[(hz, 200.0, 0.7), (520.0, 400.0, 0.5), (1250.0, 900.0, 0.3)]).shaped(|t| { let x = t / long * 2.0 - 1.0; (1.0 - x * x).max(0.0).powi(2) })
}

/// Robin: thin silver, also in winter. High notes at 5 to 7 kilohertz that fall into slow
/// clear ones at 2.5 to 4, with long thoughts between.
fn robin(l: Chance) -> Tape {
    let mut notes = Vec::new();
    let mut at = 0.0;
    for n in 0..between(l.why("many"), 5.0, 9.0) as i64 {
        let one = l.why("note").nth(n);
        if u(one, 1) < 0.4 {
            let hz = between(one.nth(2), 4600.0, 6700.0);
            let many = 2 + (u(one, 3) * 4.0) as i64;
            for _ in 0..many { notes.push(note(at, 0.032, hz, hz * 0.88, 0.45)); at += 0.05; }
        } else {
            let hz = between(one.nth(2), 2500.0, 4100.0);
            let long = between(one.nth(3), 0.10, 0.28);
            notes.push(Note { at, long, hz: [hz * between(one.nth(4), 0.9, 1.25), hz, hz * between(one.nth(5), 0.85, 1.15)], loud: 0.9, shake: if u(one, 6) < 0.3 { (32.0, 0.03) } else { (0.0, 0.0) } });
            at += long;
        }
        at += between(one.nth(7), 0.03, 0.12);
    }
    in_wood(sung(MID, &notes, 0.014, 0.04), 30.0)
}

/// Rook: a flat, torn caw of a third of a second out of a throat of some eight centimetres.
fn rook(l: Chance) -> Tape {
    let mut out = Tape::silent(LOW, 0.1);
    let mut at = 0.0;
    for n in 0..between(l.why("many"), 1.0, 4.0) as i64 {
        let one = l.why("caw").nth(n);
        let long = between(one.nth(1), 0.22, 0.36);
        let hz = between(one.nth(2), 285.0, 340.0);
        let buzz = throat(LOW, long, |t| hz * (1.0 - 0.12 * t / long), 0.75, one.why("buzz"));
        let caw = mouth(&buzz, &[(900.0, 350.0, 0.9), (1500.0, 420.0, 1.0), (2600.0, 700.0, 0.35)]).shaped(|t| step(0.0, 0.03, t) * (1.0 - 0.45 * t / long)).faded(0.005, 0.07);
        out.lay_and_grow(&caw, at, between(one.nth(3), 0.7, 1.0));
        at += long + between(one.nth(4), 0.18, 0.4);
    }
    // So small a body gives nothing deep.
    in_the_open(out.high(380.0), 130.0)
}

/// Small birds in a hedge that keep in touch.
fn tits(l: Chance) -> Tape {
    let mut notes = Vec::new();
    let mut at = 0.0;
    for n in 0..between(l.why("many"), 3.0, 7.0) as i64 {
        let one = l.why("see").nth(n);
        let hz = between(one.nth(1), 6300.0, 7600.0);
        notes.push(note(at, 0.07, hz, hz * 0.96, between(one.nth(2), 0.5, 1.0)));
        at += between(one.nth(3), 0.10, 0.26);
    }
    in_wood(sung(HIGH, &notes, 0.012, 0.02), 25.0)
}

/// A dove of the warm lands: soft, low, in threes.
fn dove(l: Chance) -> Tape {
    let hz = between(l.why("hz"), 560.0, 660.0);
    let mut notes = Vec::new();
    for n in 0..2 {
        let at = n as f32 * 1.5;
        for (off, long, high, loud) in [(0.0, 0.16, 1.0, 0.7), (0.24, 0.16, 1.05, 0.8), (0.48, 0.55, 1.0, 1.0)] { notes.push(Note { at: at + off, long, hz: [hz * high * 0.93, hz * high, hz * high * 0.9], loud, shake: (24.0, 0.02) }); }
    }
    in_wood(sung(LOW, &notes, 0.04, 0.12), 60.0)
}

/// A barbet: a small hammer on copper, two a second, always the same.
fn barbet(l: Chance) -> Tape {
    let hz = between(l.why("hz"), 780.0, 980.0);
    let notes: Vec<Note> = (0..between(l.why("many"), 7.0, 13.0) as i64).map(|n| Note { at: n as f32 * 0.46, long: 0.11, hz: [hz * 0.95, hz, hz * 0.97], loud: 1.0, shake: (0.0, 0.0) }).collect();
    in_wood(sung(LOW, &notes, 0.02, 0.15), 120.0)
}

/// A bulbul: four or five liquid notes that turn over themselves.
fn bulbul(l: Chance) -> Tape {
    let mut notes = Vec::new();
    let mut at = 0.0;
    for n in 0..between(l.why("many"), 3.0, 6.0) as i64 {
        let one = l.why("note").nth(n);
        let hz = between(one.nth(1), 1700.0, 2700.0);
        let long = between(one.nth(2), 0.09, 0.2);
        notes.push(Note { at, long, hz: [hz * 0.8, hz * 1.2, hz * between(one.nth(3), 0.75, 1.0)], loud: 0.9, shake: (0.0, 0.0) });
        at += long + 0.03;
    }
    in_wood(sung(MID, &notes, 0.016, 0.12), 35.0)
}

/// A parrot across the clearing: harsh, two or three times.
fn parrot(l: Chance) -> Tape {
    let mut out = Tape::silent(MID, 0.1);
    for n in 0..between(l.why("many"), 2.0, 4.0) as i64 {
        let one = l.why("cry").nth(n);
        let long = between(one.nth(1), 0.16, 0.28);
        let hz = between(one.nth(2), 1050.0, 1350.0);
        let buzz = throat(MID, long, |t| hz * (1.12 - 0.3 * t / long), 0.55, one.why("buzz"));
        let cry = mouth(&buzz, &[(2300.0, 900.0, 0.9), (3400.0, 900.0, 0.8), (5200.0, 1200.0, 0.3)]).faded(0.012, 0.06);
        out.lay_and_grow(&cry, n as f32 * between(l.why("gap"), 0.33, 0.45), 1.0);
    }
    in_wood(out.high(700.0), 140.0)
}

fn comes(takes: i64, many: usize, every: f32, loud: [f32; 2]) -> Comes { Comes { takes, many, every, loud, differ: 0.035 } }

/// A wood in May, an hour after sunrise, but thinned out: it is to be lived with.
pub(super) fn spring(luck: Chance) -> Made {
    let all: Vec<Strewn> = vec![
        strewn(luck, "blackbird", comes(4, 2, 8.5, [0.45, 1.0]), blackbird),
        strewn(luck, "thrush", comes(3, 1, 11.0, [0.4, 0.6]), thrush),
        strewn(luck, "chaffinch", comes(2, 2, 13.0, [0.35, 0.75]), chaffinch),
        strewn(luck, "great tit", comes(2, 1, 12.0, [0.35, 0.6]), great_tit),
        strewn(luck, "chiffchaff", comes(2, 1, 16.0, [0.3, 0.5]), chiffchaff),
        strewn(luck, "wren", comes(2, 1, 17.0, [0.3, 0.55]), wren),
        strewn(luck, "cuckoo", comes(2, 1, 29.0, [0.22, 0.34]), cuckoo),
    ];
    laid(luck, vec![], all)
}

/// Fewer sing in July, and later in the day: pigeons, swallows, and bees between them.
pub(super) fn summer(luck: Chance) -> Made {
    let air = ground(luck, "air", 2, 0.05, 0.9, |l| { let slow = wander(l, "slow", 0.5); Tape::noise(LOW, 4.0 + GROWS, l.why("air")).high(900.0).dull(2500.0).shaped(|t| 0.5 + slow.at(t)) });
    laid(luck, vec![air], vec![
        strewn(luck, "pigeon", comes(3, 2, 24.0, [0.3, 0.55]), pigeon),
        strewn(luck, "swallow", comes(4, 2, 9.0, [0.3, 0.75]), swallow),
        strewn(luck, "yellowhammer", comes(2, 1, 13.0, [0.35, 0.6]), yellowhammer),
        strewn(luck, "blackbird", comes(2, 1, 15.0, [0.4, 0.6]), blackbird),
        strewn(luck, "bee", comes(3, 1, 13.0, [0.10, 0.18]), bee),
    ])
}

/// Over ploughland and corn there is a lark.
pub(super) fn fields(luck: Chance) -> Made {
    laid(luck, vec![], vec![
        strewn(luck, "skylark", comes(3, 2, 8.5, [0.4, 0.9]), skylark),
        strewn(luck, "yellowhammer", comes(2, 1, 14.0, [0.35, 0.55]), yellowhammer),
        strewn(luck, "quail", comes(2, 1, 19.0, [0.35, 0.5]), quail),
    ])
}

/// Bare trees: rooks, a robin, small voices in a hedge, and much silence.
pub(super) fn winter(luck: Chance) -> Made {
    laid(luck, vec![], vec![
        strewn(luck, "rook", comes(4, 2, 12.0, [0.25, 0.5]), rook),
        strewn(luck, "robin", comes(4, 1, 10.0, [0.5, 0.75]), robin),
        strewn(luck, "tits", comes(3, 2, 10.0, [0.25, 0.5]), tits),
    ])
}

/// Woods where no winter comes. A cicada bends a plate some hundred and fifty times a
/// second, and a tree full of them is a band of noise that swells and sinks.
pub(super) fn warm(luck: Chance) -> Made {
    let cicadas = ground(luck, "cicadas", 2, 0.32, 0.8, |l| {
        let long = 7.0 + GROWS;
        let swell = wander(l, "swell", 0.35);
        let hz = between(l.why("hz"), 4300.0, 5200.0);
        let one = Tape::noise(MID, long, l.why("one")).band(hz, 9.0).band(hz * 1.02, 6.0).shaped(|t| (0.55 + 0.45 * (TAU * 148.0 * t).sin()) * (0.15 + swell.at(t).powi(2)));
        let rest = Tape::noise(MID, long, l.why("rest")).band(hz * 1.2, 5.0);
        one.to_strength(1.0).with(&rest.to_strength(0.35), 1.0)
    });
    laid(luck, vec![cicadas], vec![
        strewn(luck, "dove", comes(2, 2, 13.0, [0.4, 0.8]), dove),
        strewn(luck, "barbet", comes(2, 1, 19.0, [0.35, 0.5]), barbet),
        strewn(luck, "bulbul", comes(5, 2, 7.0, [0.35, 0.9]), bulbul),
        strewn(luck, "parrot", comes(3, 1, 21.0, [0.25, 0.45]), parrot),
    ])
}
