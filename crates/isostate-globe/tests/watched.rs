//! A planet watched as it forms (`progress::watch`; Stella's note to Lexi of 17
//! December 2026, "The planet seen forming, era by era, while it is being
//! made") is the same planet to the bit, and is sent a picture after every step
//! of every era, the eras' ends its own film's; and the crust moved a share of
//! the way from one picture to the next (`Turn::part`, by the rule a step moves
//! it by) comes to stand where the next picture has it. And so for its wear
//! (`wear::shown::watch`): watched, the land is worn the same to the bit, and
//! is sent after every step of every grid. In a file of its own:
//! the watcher is the program's one, and no other test's planet may reach it.

use std::sync::{Arc, Mutex};

use isostate_globe::plates::Frame;
use isostate_globe::wear::{Worn, shown};
use isostate_globe::{Settings, Turn, make, progress, wear};

/// One planet at a time in this file: the watcher would be sent the other test's pictures.
static ONE: Mutex<()> = Mutex::new(());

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
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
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

/// A making held (`shown::Hold`; Lexi 214, "it'd be nice if you could easily pause it"): stood
/// still in its plates and in its wear and gone on with, it makes the same planet; given up, in
/// either, it makes none, and what is made and watched after it is not touched by that.
#[test]
fn a_making_held_makes_the_same_planet_and_one_given_up_makes_none() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, Instant};
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = Settings { n: 48, eras: 3, steps: 4, ..Settings::default() };
    (s.wear.n_mid, s.wear.n_fine) = (64, 96);
    let plain = wear(&make(3, &s));
    // the pictures counted, and `then` told of each
    let made = |hold: &shown::Hold, then: &(dyn Fn(usize) + Sync)| {
        let seen = Arc::new(AtomicUsize::new(0));
        std::thread::scope(|sc| {
            let (a, b) = (seen.clone(), seen.clone());
            progress::watch(move |_| {
                a.fetch_add(1, Ordering::SeqCst);
            });
            shown::watch(12.0, move |_| {
                b.fetch_add(1, Ordering::SeqCst);
            });
            let t = sc.spawn(|| hold.under(|| wear(&make(3, &s))));
            let mut last = usize::MAX;
            while !t.is_finished() {
                let n = seen.load(Ordering::SeqCst);
                if n != last {
                    then(n);
                    last = n;
                }
                std::thread::sleep(Duration::from_micros(200));
            }
            let worn = t.join().unwrap();
            progress::unwatch();
            shown::unwatch();
            (worn, seen.load(Ordering::SeqCst))
        })
    };
    // stood still a while in the plates and in the wear: no picture comes while it stands
    let hold = shown::Hold::default();
    let stood = AtomicUsize::new(0);
    let plates = s.eras * s.steps + 1;
    let (worn, all) = made(&hold, &|n| {
        let due = [3, plates + 2][stood.load(Ordering::SeqCst).min(1)];
        if n >= due && stood.load(Ordering::SeqCst) < 2 {
            hold.wait();
            let t = Instant::now();
            while !hold.stands() && t.elapsed() < Duration::from_secs(30) {
                std::thread::sleep(Duration::from_millis(1));
            }
            assert!(hold.stands(), "asked to wait, it does not");
            std::thread::sleep(Duration::from_millis(30));
            assert!(hold.stands());
            stood.fetch_add(1, Ordering::SeqCst);
            hold.go();
        }
    });
    let worn = worn.expect("a planet that only stood still is made");
    assert_eq!((stood.load(Ordering::SeqCst), all), (2, plates + s.wear.steps_coarse + s.wear.steps_mid + s.wear.steps_fine));
    assert!(written(worn) == written(plain.clone()), "a planet that stood still is not the planet that did not");
    // given up in the plates, in the wear, and before it began; the last word on it
    for at in [2, plates + 1] {
        let hold = shown::Hold::default();
        let (worn, seen) = made(&hold, &|n| {
            if n >= at {
                hold.stop();
                hold.go();
            }
        });
        assert!(worn.is_none() && hold.stopped() && seen < all, "given up at picture {at}, it went on to {seen} of {all}");
    }
    // and the next is made, watched and whole
    let (worn, seen) = made(&shown::Hold::default(), &|_| ());
    assert!(seen == all && worn.is_some_and(|w| w.fingerprint() == plain.fingerprint()));
}

/// Everything a worn planet holds, written out, but what its making took on the clock: each number
/// as the shortest that reads back to the same bits, so that two planets written alike are alike.
fn written(mut w: Worn) -> String {
    w.times.clear();
    format!("{w:?}")
}

/// A planet made and worn with both watchers on, as the globe's page has them, is the planet made
/// and worn with none, in everything it holds, on two planets, the grids with ice and the one
/// without; and its wear is seen after every step in order, on the film's grid, with the rivers
/// asked for. The planet's key leaves out the wear's showing on the strength of this test
/// (the core's `globeland/maker.rs`, `WATCHING`): do not narrow it.
#[test]
fn a_wear_watched_is_the_same_and_is_seen_after_every_step() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    for seed in [3, 8] {
        a_wear_watched(seed);
    }
}

fn a_wear_watched(seed: u64) {
    let mut s = Settings { n: 48, eras: 3, steps: 4, ..Settings::default() };
    (s.wear.n_mid, s.wear.n_fine) = (64, 96);
    let plain = wear(&make(seed, &s));
    let got = Arc::new(Mutex::new(Vec::new()));
    let g = got.clone();
    progress::watch(|_| ());
    shown::watch(12.0, move |shot| g.lock().unwrap().push(shot));
    let p = make(seed, &s);
    let watched = wear(&p);
    shown::unwatch();
    progress::unwatch();
    assert_eq!(plain.fingerprint(), watched.fingerprint(), "planet {seed}");
    // (not `assert_eq`, which would print both planets)
    assert!(written(plain) == written(watched.clone()), "planet {seed} watched holds something else than unwatched");
    let shots = got.lock().unwrap();
    let steps = [s.wear.steps_coarse, s.wear.steps_mid, s.wear.steps_fine];
    let want: Vec<(usize, usize)> = steps.iter().enumerate().flat_map(|(g, &n)| (1..=n).map(move |k| (g + 1, k))).collect();
    assert_eq!(shots.iter().map(|x| (x.grid, x.step)).collect::<Vec<_>>(), want);
    for x in shots.iter() {
        assert_eq!((x.grids, x.steps, x.height_m.len()), (3, steps[x.grid - 1], p.frame_grid.cells()));
        assert!(x.rivers.iter().all(|r| r.q >= 12.0));
    }
    assert!(shots.iter().any(|x| x.ice_age) && !shots.last().unwrap().rivers.is_empty());
    // what is seen last is the land as it came out: its cells' means are of the worn heights
    let mean = |v: &[i16]| v.iter().map(|&h| h as f64).sum::<f64>() / v.len() as f64;
    let worn = watched.height_m.iter().map(|&h| h as f64).sum::<f64>() / watched.height_m.len() as f64;
    assert!((mean(&shots.last().unwrap().height_m) - worn).abs() < 60.0, "{} against {worn}", mean(&shots.last().unwrap().height_m));
}
