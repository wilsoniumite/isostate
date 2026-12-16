//! Prospecting's stage 1 (docs/designs/prospecting.md, "S1. The depth handed
//! over"; `prospect.rs`): the coal and ore the world holds node by node
//! (`Landform::deposits`) are the squares' own fields, laid out over their
//! nodes, with each node's depth to the deposit's top and what of it shows.
//! No rule reads them yet, so nothing here plays a game: the land alone is
//! made, on the tests' frozen island and on a small planet's area (the
//! globe's own tests' planet, kept on disk in the full one's place).
#![allow(non_snake_case)]

use isostate_core::globeland;
use isostate_core::prospect::{Deposit, Deposits};
use isostate_core::world::World;
use isostate_core::*;
use isostate_globe::flat::SHOW_M;

/// A node the economy may hold deposit on: dry (not at sea, not under a lake) on a land square.
fn dry(w: &World, k: usize) -> bool {
    let lf = w.landform.as_deref().unwrap();
    let c = (k / lf.fw / lf.fine) * w.W + (k % lf.fw) / lf.fine;
    w.land[c] && lf.lake_id[k] == 0 && lf.height[k] >= 0.0
}

/// Every square's field is the mean of its dry nodes' grades, floored and capped as
/// the field is; every node holding some has a depth to its top, and one that
/// shows has it within the loose cover a show is seen through.
fn holds_together(what: &str, w: &World, field: &[f64], ds: &Deposits, d: &Deposit) {
    let lf = w.landform.as_deref().unwrap();
    assert_eq!((ds.fine, ds.fw, ds.fh), (lf.fine, lf.fw, lf.fh), "{what}: the deposits' grid is the land's");
    let n = ds.fw * ds.fh;
    assert!(d.grade.len() == n && d.top_m.len() == n && d.shown.len() == n);
    let mut held = 0usize;
    for c in 0..field.len() {
        let (mut sum, mut dry_n) = (0.0f64, 0usize);
        for k in ds.nodes(c, w.W) {
            if dry(w, k) {
                sum += d.grade[k] as f64;
                dry_n += 1;
            } else {
                assert!(d.grade[k] == 0.0, "{what}: node {k} holds some at sea or under a lake");
            }
        }
        let mean = if dry_n > 0 { sum / dry_n as f64 } else { 0.0 };
        let made = if mean > d.floor { mean.min(1.0) } else { 0.0 };
        // (a mean within a rounding of the floor may fall either side of it as the sums' order goes)
        assert!((made - field[c]).abs() < 1e-5 || (mean - d.floor).abs() < 1e-6, "{what}: square {c}'s field is {} and its nodes' mean {made}", field[c]);
        held += (0..16).filter(|s| ds.mask(c, w.W, |k| d.holds(k)) >> s & 1 == 1).count();
    }
    assert_eq!(held, (0..n).filter(|&k| d.holds(k)).count(), "{what}: the squares' masks hold every node that holds");
    for k in 0..n {
        let g = d.grade[k];
        assert!(g >= 0.0 && (0.0..=1.0).contains(&d.shown[k]));
        assert_eq!(g > 0.0, d.top_m[k].is_finite(), "{what}: node {k}: a depth to its top where it holds some, and only there");
        if g > 0.0 {
            assert!((0.0..=300.0).contains(&d.top_m[k]), "{what}: node {k}'s top is {} m down, beyond the mines' reach", d.top_m[k]);
        }
        if d.shows(k) {
            assert!(d.top_m[k] <= SHOW_M, "{what}: node {k} shows a top {} m down", d.top_m[k]);
        }
    }
}

#[test]
fn the_test_islands_deposits_are_its_fields_laid_over_its_nodes() {
    let mut concealed = 0;
    for seed in [2, 6] {
        let P = params::test_island();
        let w = landcells::land_alone(seed, P.W, P.H, &P.land);
        let ds = &w.landform.as_deref().unwrap().deposits;
        holds_together(&format!("island {seed}'s coal"), &w, &w.coal, ds, &ds.coal);
        holds_together(&format!("island {seed}'s ore"), &w, &w.ore, ds, &ds.ore);
        // islands 2 and 6 hide some of their coal under the vale's beds (stage 0: 15 and 16 per cent)
        let s = prospect::shares(&w.coal, w.W, ds, &ds.coal);
        assert!(s.total > 0.0 && s.hidden > 0.05 && s.hidden < 0.3, "island {seed}: {:.3} of its coal concealed", s.hidden);
        concealed += (0..ds.fw * ds.fh).filter(|&k| ds.coal.holds(k) && !ds.coal.shows(k)).count();
    }
    assert!(concealed > 0);
}

/// Where this program's tests keep their small planets, in the full ones' place.
fn small_globes() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("isostate-prospect-test-{}", std::process::id()))
}

#[test]
fn a_planets_deposits_are_handed_over_with_its_fields() {
    globeland::set_cache_dir(small_globes());
    let seed = 1;
    let P = default_params();
    if !globeland::cached(seed, &P.land.globe) {
        let a = globeland::make(seed, &globeland::small_planet()).expect("a played area on the small planet");
        globeland::keep(seed, &P.land.globe, &a).unwrap();
    }
    let a = globeland::area(seed, &P.land.globe).unwrap();
    // the area carries each node's depth and show beside its riches, and they read back to the bit
    let n = a.fw() * a.fh();
    assert!([a.coal_top_m.len(), a.iron_top_m.len(), a.coal_shown.len(), a.iron_shown.len()].iter().all(|&l| l == n));
    for (r, top, shown) in [(&a.coal, &a.coal_top_m, &a.coal_shown), (&a.iron, &a.iron_top_m, &a.iron_shown)] {
        for k in 0..n {
            assert!(shown[k] >= 0.0 && shown[k] <= r[k] && (r[k] > 0.0) == top[k].is_finite());
        }
    }
    assert_eq!(globeland::from_bytes(&globeland::to_bytes(&a)).as_ref(), Some(&a));
    // and the world keeps them, node by node, as its squares' fields
    let w = landcells::land_alone(seed, P.W, P.H, &P.land);
    let lf = w.landform.as_deref().unwrap();
    let ds = &lf.deposits;
    holds_together("the small planet's coal", &w, &w.coal, ds, &ds.coal);
    holds_together("the small planet's ore", &w, &w.ore, ds, &ds.ore);
    // none in the frontier's wild ring
    for k in 0..ds.fw * ds.fh {
        let c = (k / ds.fw / ds.fine) * w.W + (k % ds.fw) / ds.fine;
        if lf.is_wild(c) {
            assert!(ds.coal.grade[k] == 0.0 && ds.ore.grade[k] == 0.0, "node {k} in the wild ring holds some");
        }
    }
    let _ = std::fs::remove_dir_all(small_globes());
}
