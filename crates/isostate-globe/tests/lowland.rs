//! The plates' three settings of 10 December 2026 (docs/designs/globe.md at the tag v0.6.0,
//! "The lowland's rulers"): the arcs' lift (`arc_bump_m`), the roughness
//! (`rough_m`) and the first crust's spread (`crust_noise_km`). At the values
//! the code had before they were settings they leave a planet as it was, to
//! the bit; turned, each moves it.

use isostate_globe::{Settings, Wear, make, wear};

/// The small planet of the globe's tests, worn small: seconds where the full one takes a minute.
fn small() -> Settings {
    Settings { n: 48, eras: 5, steps: 4, wear: Wear { n_mid: 72, n_fine: 96, steps_coarse: 10, steps_mid: 4, steps_fine: 2, ..Wear::default() }, ..Settings::default() }
}

/// The plates' fingerprint, the rock's and the worn land's.
fn prints(s: &Settings) -> [u64; 3] {
    let p = make(3, s);
    [p.fingerprint(), p.rock_fingerprint(), wear(&p).fingerprint()]
}

/// Taken from main before the three were settings (10 December 2026, at
/// main's da98fe69): a change to how a planet is made moves them, and must
/// say so here. The worn land's was taken again on 14 December 2026, when the
/// planet's maths became `libm`'s (src/m.rs): it was 0x4ac4_328a_7794_6560
/// with Windows' own; the plates' and the rock's did not move.
const BEFORE: [u64; 3] = [0x5d06_4858_ac81_d2b3, 0x4925_8e23_0085_57a0, 0xf8a1_1006_269c_8e4b];

#[test]
fn the_three_at_todays_values_leave_the_planet_as_it_was() {
    let s = small();
    assert_eq!((s.arc_bump_m, s.rough_m, s.crust_noise_km), (1200.0, 350.0, 5.0));
    assert_eq!(prints(&s), BEFORE, "the small planet moved");
}

#[test]
fn each_of_the_three_turned_moves_the_planet() {
    let s = small();
    let base = prints(&s);
    for (name, value) in [("arc_bump_m", "0"), ("rough_m", "0"), ("crust_noise_km", "0")] {
        let mut t = s.clone();
        t.set(name, value).unwrap();
        assert_ne!(prints(&t)[0], base[0], "{name} at {value} moved nothing");
    }
}

/// The delta's front in the 500 m wear (`wear.delta`, lowland-b): off, the
/// planet is as it was (the first test, with it off as the game comes), and
/// its books say where today's load goes; on, it moves the worn land and not
/// the plates or the rock, and every cubic metre brought to the sea is on
/// the front or in the deep.
#[test]
fn the_delta_moves_only_the_worn_land_and_keeps_its_books() {
    let s = small();
    assert!(!s.wear.delta && s.wear.front_deg == 3.0);
    let p = make(3, &s);
    let off = wear(&p);
    let mut t = s.clone();
    t.set("wear.delta", "true").unwrap();
    let q = make(3, &t);
    assert_eq!((q.fingerprint(), q.rock_fingerprint()), (p.fingerprint(), p.rock_fingerprint()), "the delta moved the plates or the rock");
    let on = wear(&q);
    assert_ne!(on.fingerprint(), off.fingerprint(), "the delta moved nothing");
    for (name, w) in [("off", &off), ("on", &on)] {
        assert_eq!(w.books.len(), w.levels.len() + 1, "{name}: a line of books for each grid and the flats");
        for b in &w.books[..w.levels.len()] {
            let out = b.front_km3 + b.deep_km3;
            assert!(b.to_sea_km3 > 0.0 && b.worn_km3 > 0.0, "{name}: {b:?}");
            assert!((out - b.to_sea_km3).abs() <= 1e-6 * b.to_sea_km3, "{name}: brought to the sea {} km³, on the front and in the deep {out}: {b:?}", b.to_sea_km3);
        }
    }
    // (off, the sea's first cell is filled to 1 m under the sea even over
    // the ocean floor, so it can hold more than a front that ends at the
    // shelf's edge: the two are not compared)
    assert!(on.books.iter().all(|b| b.front_km3 >= 0.0) && on.books.iter().map(|b| b.front_km3).sum::<f64>() > 0.0, "the front laid nothing");
}

/// The delta's front in deep time (`deep.delta`, lowland-c): off, the planet
/// is as it was (the first test); on, it moves the plates' land (deep time's
/// wear goes into the crust), each era's books still balance (worn = kept on
/// land + on the front + to the deep + dust, within 1 per cent), and the
/// front lays something in every era.
#[test]
fn the_delta_in_deep_time_moves_the_land_and_keeps_its_books() {
    let s = small();
    assert!(s.deep.on && !s.deep.delta);
    let p = make(3, &s);
    let mut t = s.clone();
    t.set("deep.delta", "true").unwrap();
    let q = make(3, &t);
    assert_ne!(q.fingerprint(), p.fingerprint(), "the delta in deep time moved nothing");
    assert_eq!(q.deep_log.len(), s.eras, "one stretch an era");
    for st in &q.deep_log {
        let books = st.land_km3 + st.shelf_km3 + st.deep_km3 + st.dust_km3;
        let off = (books - st.worn_km3).abs() / st.worn_km3;
        assert!(st.worn_km3 > 0.0 && off < 0.01, "era {}: worn {:.0} km³, laid and lost {:.0} ({:.2}% off)", st.era + 1, st.worn_km3, books, 100.0 * off);
        assert!(st.shelf_km3 > 0.0, "era {}: the front laid nothing", st.era + 1);
    }
    // the 500 m wear runs on the land deep time left
    assert_ne!(wear(&q).fingerprint(), wear(&p).fingerprint(), "the 500 m wear did not see deep time's deltas");
}

/// The ice-age sea's sawtooth (`ice.sawtooth`, lowland-d): off, the sea
/// stands its whole fall in every glacial step; on, it falls a share at a
/// time and stands its whole fall only in a phase's last step. Over the
/// middle grid's schedule as the game comes (12 steps, 2 cycles, three
/// quarters glacial) it stands on average half its fall below today's.
#[test]
fn the_sawtooth_lowers_the_sea_a_step_at_a_time() {
    use isostate_globe::ice::{falls, schedule};
    let sched = schedule(8, 2, 0.75);
    assert_eq!(sched, [true, true, true, false, true, true, true, false]);
    assert_eq!(falls(&sched, 120.0, false), [120.0, 120.0, 120.0, 0.0, 120.0, 120.0, 120.0, 0.0]);
    assert_eq!(falls(&sched, 120.0, true), [40.0, 80.0, 120.0, 0.0, 40.0, 80.0, 120.0, 0.0]);
    let f = falls(&schedule(12, 2, 0.75), 120.0, true);
    assert_eq!(f.iter().sum::<f64>() / f.len() as f64, 60.0);
}

/// The drowned valleys filled by their rivers (`ice.river_fill`) and the
/// sawtooth (lowland-d): off, the planet is as it was (the first test); each
/// on, with the delta's front, moves the worn land and not the plates or the
/// rock, and the books still balance.
#[test]
fn the_river_fill_and_the_sawtooth_move_only_the_worn_land() {
    let s = small();
    assert!(!s.ice.river_fill && !s.ice.sawtooth);
    let mut d = s.clone();
    d.set("wear.delta", "true").unwrap();
    // glacial phases of three steps on the middle grid (the small wear's
    // phases are a step long, where the sawtooth has nothing to do)
    d.set("wear.steps_mid", "8").unwrap();
    let p = make(3, &d);
    let base = wear(&p);
    for name in ["ice.river_fill", "ice.sawtooth"] {
        let mut t = d.clone();
        t.set(name, "true").unwrap();
        let q = make(3, &t);
        assert_eq!((q.fingerprint(), q.rock_fingerprint()), (p.fingerprint(), p.rock_fingerprint()), "{name} moved the plates or the rock");
        let w = wear(&q);
        assert_ne!(w.fingerprint(), base.fingerprint(), "{name} moved nothing");
        for b in &w.books[..w.levels.len()] {
            let out = b.front_km3 + b.deep_km3;
            assert!((out - b.to_sea_km3).abs() <= 1e-6 * b.to_sea_km3, "{name}: brought to the sea {} km³, on the front and in the deep {out}: {b:?}", b.to_sea_km3);
        }
    }
}

/// A riding continent shortens over its trench (`shorten`, docs/designs/
/// globe.md, "The high mountains by their cause"): off as the game comes,
/// with its three numbers at today's values, so the planet is as it was (the
/// first test); on, the margins fold, so the plates' land moves and its
/// floating crust holds more than without.
#[test]
fn the_margins_shortening_moves_the_plates_and_thickens_the_floating_crust() {
    let s = small();
    assert!(!s.shorten && (s.shorten_share, s.shorten_km, s.shorten_width_km) == (0.14, 108.0, 11.0) && !s.arc_whole);
    let mut t = s.clone();
    t.set("shorten", "true").unwrap();
    let (p, q) = (make(3, &s), make(3, &t));
    assert_ne!(q.fingerprint(), p.fingerprint(), "the shortening moved nothing");
    let held = |p: &isostate_globe::Planet| (0..p.grid.cells()).filter(|&c| p.kind[c].floats()).map(|c| p.thickness_km[c] as f64 * p.grid.area_km2(c)).sum::<f64>();
    assert!(held(&q) > held(&p), "floating crust {} km³ with the shortening, {} without", held(&q), held(&p));
}

/// The arcs' magma laid behind the whole trench (`arc_whole`, docs/designs/
/// globe.md, "The fold's second try"): off as the game comes; on, the arcs'
/// crust is laid under the volcanoes, and next to none of it on the trench's
/// own edge, where the nearest-cell spreading laid the front rows' yield.
#[test]
fn the_arcs_laid_behind_the_whole_trench_leave_the_trenchs_edge() {
    let s = small();
    assert!(!s.arc_whole);
    let mut t = s.clone();
    t.set("arc_whole", "true").unwrap();
    let (p, q) = (make(3, &s), make(3, &t));
    let edge = |p: &isostate_globe::Planet| p.log.iter().map(|l| l.arc_edge_km3).sum::<f64>() / p.log.iter().map(|l| l.arc_km3).sum::<f64>().max(1e-9);
    eprintln!("the arcs' crust within 40 km of the trench: {:.3} off, {:.3} on", edge(&p), edge(&q));
    assert!(edge(&q) < 0.1 && edge(&q) < 0.5 * edge(&p), "the arcs' crust within 40 km of the trench: {} off, {} on", edge(&p), edge(&q));
}
