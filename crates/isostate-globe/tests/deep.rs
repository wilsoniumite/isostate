//! Deep time A (docs/designs/globe.md at the tag v0.6.0, "Deep time A"): the rivers wear every
//! era of the plates. Its books balance, its spreads are `plates::blur`'s,
//! the pits the carrying makes are filled, stage 4a's uplift is off with it,
//! and with it off the planet is stage 4c's to the bit.

use isostate_globe::deep::Spread;
use isostate_globe::{Grid, Settings, Wear, make, wear};

fn small() -> Settings {
    let mut s = Settings { n: 48, eras: 5, steps: 4, wear: Wear { n_mid: 64, n_fine: 88, steps_coarse: 6, steps_mid: 4, steps_fine: 4, ..Wear::default() }, ..Settings::default() };
    s.deep.on = true;
    s
}

/// What each stretch's rivers wore off equals what they laid on the land,
/// on the shelf and lost to the deep, within 1 per cent: a full lake passes
/// on what it cannot hold, and the dust blown off dry basins is laid as
/// loess (deep time B, `deep.spill`). With the spill off (deep time A),
/// the books balance only with the dust counted, which full lakes dropped.
#[test]
fn the_books_balance() {
    for seed in [1, 4] {
        let p = make(seed, &small());
        assert_eq!(p.deep_log.len(), small().eras, "one stretch an era");
        for st in &p.deep_log {
            assert!(st.worn_km3 > 0.0, "seed {seed} era {}: nothing worn", st.era + 1);
            let books = st.land_km3 + st.shelf_km3 + st.deep_km3;
            let off = (books - st.worn_km3).abs() / st.worn_km3;
            assert!(off < 0.01, "seed {seed} era {}: worn {:.0} km3, laid and lost {:.0} ({:.2}% off)", st.era + 1, st.worn_km3, books, 100.0 * off);
            assert_eq!(st.dust_km3, 0.0, "seed {seed} era {}: dust left the books", st.era + 1);
            assert!(st.shelf_km3 > 0.0, "seed {seed} era {}: nothing laid on the shelf", st.era + 1);
        }
    }
    let mut a = small();
    a.deep.spill = false;
    let p = make(1, &a);
    for st in &p.deep_log {
        let books = st.land_km3 + st.shelf_km3 + st.deep_km3 + st.dust_km3;
        assert!((books - st.worn_km3).abs() / st.worn_km3 < 0.01, "spill off, era {}: the books with the dust do not balance", st.era + 1);
    }
    assert!(p.deep_log.iter().any(|st| st.dust_km3 > 0.0), "spill off: no dust at all");
}

/// Deep time B: the ranges rise while they wear. With `deep.rise` the last
/// era leaves a rise to the 500 m wear on continental crust only, never
/// below nothing; the 500 m wear raises it (`deep.young`, the players'
/// knob, moves the worn land); with it off there is none, as in deep time A.
#[test]
fn the_young_ranges_rise_through_the_fine_wear() {
    let s = small();
    let mut lifted = 0;
    for seed in [1, 2, 3] {
        let p = make(seed, &s);
        assert_eq!(p.rise_m.len(), p.grid.cells());
        for c in 0..p.grid.cells() {
            assert!(p.rise_m[c] >= 0.0, "seed {seed}: a rise below nothing");
            if p.rise_m[c] > 0.0 {
                assert_eq!(p.kind[c], isostate_globe::Kind::Continent, "seed {seed}: a rise off the continents");
            }
        }
        if p.rise_m.iter().any(|&v| v > 1.0) {
            lifted += 1;
            let a = wear(&p).fingerprint();
            let mut q = p.clone();
            q.settings.deep.young = 0.0;
            assert_ne!(wear(&q).fingerprint(), a, "seed {seed}: the young ranges' rise moved nothing");
        }
    }
    assert!(lifted > 0, "no seed's last era thickened a continent");
    let mut a = small();
    a.deep.rise = false;
    assert!(make(1, &a).rise_m.is_empty(), "a rise with deep.rise off");
}

/// The pits the carrying broke into the land are filled before the wear:
/// fewer of the land's cells lie in hollows after the fill, and none at all
/// with no cap.
#[test]
fn the_carrying_pits_are_filled() {
    let s = small();
    let p = make(2, &s);
    for st in p.deep_log.iter().skip(1) {
        assert!(st.hollow_before <= st.hollow_carried, "era {}: the fill made hollows ({} > {})", st.era + 1, st.hollow_before, st.hollow_carried);
    }
    assert!(p.deep_log.iter().any(|st| st.hollow_before < st.hollow_carried), "the fill filled nothing");
    let mut all = small();
    all.deep.pit_m = 1e9;
    for st in make(2, &all).deep_log.iter() {
        assert_eq!(st.hollow_before, 0.0, "era {}: a hollow left with no cap", st.era + 1);
    }
}

/// The last era's wear stops short of today by the 500 m wear's years.
#[test]
fn the_last_era_leaves_the_fine_wear_its_years() {
    let s = small();
    let p = make(3, &s);
    let fine = s.wear.myr_coarse + s.wear.myr_mid + s.wear.myr_fine;
    let last = p.deep_log.last().unwrap();
    assert!((last.myr - (s.era_myr - fine)).abs() < 1e-9, "the last era wore {} Myr", last.myr);
    assert!((p.deep_log[0].myr - s.era_myr).abs() < 1e-9, "the first era wore {} Myr", p.deep_log[0].myr);
}

/// With deep time on, stage 4a's uplift of the young ranges is off: its
/// rate moves nothing.
#[test]
fn no_uplift_shortcut_with_deep_time() {
    let p = make(5, &small());
    let a = wear(&p).fingerprint();
    let mut q = p.clone();
    q.settings.wear.uplift = 40.0;
    q.settings.wear.uplift_max = 400.0;
    assert_eq!(wear(&q).fingerprint(), a, "the uplift moved a planet with deep time");
    let mut r = p.clone();
    r.settings.deep.on = false;
    let b = wear(&r).fingerprint();
    r.settings.wear.uplift = 40.0;
    assert_ne!(wear(&r).fingerprint(), b, "the uplift moved nothing without deep time");
}

/// The spread is `plates::blur`'s: on a smooth field and on a patchy one
/// the two agree to within a few per cent of the field's range, and a field
/// spread within a mask keeps a constant.
#[test]
fn the_spread_is_the_blur() {
    let g = Grid::new(96, 350.0);
    let smooth: Vec<f32> = (0..g.cells()).map(|c| { let p = g.centre(c); (100.0 * p[0] + 50.0 * p[1] * p[2]) as f32 }).collect();
    let patchy: Vec<f32> = (0..g.cells()).map(|c| { let p = g.centre(c); if (7.0 * p[0]).sin() * (5.0 * p[1]).cos() > 0.2 { 100.0 } else { 0.0 } }).collect();
    for km in [30.0, 40.0, 80.0] {
        let sp = Spread::new(&g, km);
        for (name, f) in [("smooth", &smooth), ("patchy", &patchy)] {
            let a = isostate_globe::plates::blur(&g, f, km);
            let b = sp.apply(&g, &[f.as_slice()]).remove(0);
            let worst = a.iter().zip(&b).map(|(x, y)| (x - y).abs()).fold(0.0f32, f32::max);
            assert!(worst < 3.0, "{name} at {km} km: off by {worst} of a range of 100");
        }
        let mask: Vec<bool> = patchy.iter().map(|&v| v > 50.0).collect();
        let seven = vec![7.0f32; g.cells()];
        for (c, v) in sp.within(&g, &seven, &mask).into_iter().enumerate() {
            if mask[c] {
                assert!((v - 7.0).abs() < 1e-3, "a constant spread within a mask came out {v}");
            } else {
                assert_eq!(v, 0.0);
            }
        }
    }
}
