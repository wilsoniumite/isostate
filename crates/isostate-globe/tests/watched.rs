//! A planet watched as it forms (`progress::watch`; Stella's note to Lexi of 17
//! December 2026, "The planet seen forming, era by era, while it is being
//! made") is the same planet to the bit, and is sent a picture after every step
//! of every era, the eras' ends its own film's; and the crust moved a share of
//! the way from one picture to the next (`Turn::part`, by the rule a step moves
//! it by) comes to stand where the next picture has it. In a file of its own:
//! the watcher is the program's one, and no other test's planet may reach it.

use std::sync::{Arc, Mutex};

use isostate_globe::plates::Frame;
use isostate_globe::{Settings, Turn, make, progress};

/// How many cells of `a` hold the plate `b` has there, as a share.
fn alike(a: &[u16], b: &[u16]) -> f64 {
    a.iter().zip(b).filter(|(x, y)| x == y).count() as f64 / a.len() as f64
}

/// The share of cells whose plate stands as the next picture has it, without
/// the move and with the whole of it; and whether, with none of it, the land is
/// the picture before's: its heights, and its plates but where one split as the
/// era began (`Turn::from`), its new part then numbered as it moves, and where
/// one is welded to another in the move (`Turn::to`), numbered as that one.
fn moved(turn: &Turn, grid: &isostate_globe::Grid, a: &Frame, b: &Frame) -> (f64, f64, bool) {
    let (h0, p0) = turn.part(grid, 0.0, (&a.height_m, &a.plate), (&b.height_m, &b.plate));
    let (_, p1) = turn.part(grid, 1.0, (&a.height_m, &a.plate), (&b.height_m, &b.plate));
    let as_before = p0.iter().zip(&a.plate).all(|(&now, &was)| now == turn.label(was) || turn.from.iter().any(|&(old, new)| old == was && turn.label(new) == now));
    (alike(&p0, &b.plate), alike(&p1, &b.plate), h0 == a.height_m && as_before)
}

#[test]
fn a_planet_watched_is_the_same_and_is_sent_a_picture_after_every_step() {
    let s = Settings { n: 48, eras: 5, steps: 4, ..Settings::default() };
    let plain = make(3, &s);
    let got = Arc::new(Mutex::new(Vec::new()));
    let g = got.clone();
    progress::watch(move |shot| g.lock().unwrap().push(shot));
    let watched = make(3, &s);
    progress::unwatch();
    // the same planet to the bit, its film and its turns with it
    assert_eq!(plain.fingerprint(), watched.fingerprint());
    assert_eq!(plain.rock_fingerprint(), watched.rock_fingerprint());
    assert_eq!(plain.turns, watched.turns);
    assert_eq!(plain.turns.len(), s.eras);
    assert!(plain.frames.iter().zip(&watched.frames).all(|(a, b)| a.height_m == b.height_m && a.plate == b.plate));
    // a picture after every step, in order, the start first; each era's end the film's own
    let shots = got.lock().unwrap();
    assert_eq!(shots.len(), s.eras * s.steps + 1);
    for (i, sh) in shots.iter().enumerate() {
        assert_eq!((sh.eras, sh.steps), (s.eras, s.steps));
        assert_eq!(i, sh.era * s.steps + sh.step, "the {i}th picture is era {} step {}", sh.era, sh.step);
        assert_eq!(sh.turn.is_none(), i == 0);
        if sh.step == s.steps {
            let f = &watched.frames[sh.era + 1];
            assert!(sh.frame.height_m == f.height_m && sh.frame.plate == f.plate, "era {}'s end is not the film's", sh.era);
        }
    }
    // each step's turn a step's share of its era's, for the plates moving in it
    // (one welded to another moves no more)
    for sh in shots.iter().skip(1) {
        let (step, era) = (sh.turn.as_ref().unwrap(), &watched.turns[sh.era]);
        for (k, a) in step.spin.iter().enumerate() {
            if let Some(a) = a {
                let b = era.spin[k].expect("a plate moving in a step moves in its era");
                assert!((0..3).all(|i| (a[i] * s.steps as f32 - b[i]).abs() < 1e-5));
            }
        }
    }
    // moved the whole way, the crust stands as the next picture has it, far
    // more nearly than where it stood; moved none of it, it is the picture before
    let grid = &watched.frame_grid;
    let (mut still, mut whole) = (0.0, 0.0);
    for k in 1..shots.len() {
        let (s0, s1, none) = moved(shots[k].turn.as_ref().unwrap(), grid, &shots[k - 1].frame, &shots[k].frame);
        assert!(none, "picture {k}: no share of the move is not the picture before");
        assert!(s1 > 0.99, "picture {k}: {s1:.3} of the cells stand as the next picture has them");
        still += s0;
        whole += s1;
    }
    assert!(whole > still + 0.02 * (shots.len() - 1) as f64, "moved {whole:.2}, still {still:.2}");
    // and from era to era, by the eras' turns (a plate welded to another in an
    // era moves with its own turn until then, and is taken here with the one
    // it moved with as the era began)
    for e in 0..s.eras {
        let (s0, s1, none) = moved(&watched.turns[e], grid, &watched.frames[e], &watched.frames[e + 1]);
        assert!(none && s1 > 0.97 && s1 > s0 + 0.1, "era {e}: moved {s1:.3}, still {s0:.3}");
    }
}
