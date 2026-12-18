//! Prospecting's stage 1 (docs/designs/prospecting.md, "S1. The depth handed
//! over"; `prospect.rs`): every ground the world holds node by node
//! (`Landform::deposits`: coal, iron and the rest matter's crust lays, goods.md,
//! piece 4) is the squares' own field, laid out over their nodes, with each
//! node's depth to the deposit's top and what of it shows. Nothing here plays a
//! game: the land alone is made, on the tests' land and on a small planet's area
//! (the globe's own tests' planet, kept on disk in the full one's place).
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
    assert!(d.grade.len() == d.nodes.len() && d.top_m.len() == d.nodes.len() && d.shown.len() == d.nodes.len());
    assert!(d.nodes.windows(2).all(|p| p[0] < p[1]) && d.nodes.last().is_none_or(|&k| (k as usize) < n), "{what}: its nodes in order, on the grid");
    // a well reaches deeper than a mine (isostate_matter::crust::reach_m)
    let reach = isostate_matter::crust::deposit_types().iter().filter(|t| t.ground == d.ground).map(isostate_matter::crust::reach_m).fold(0.0f32, f32::max);
    let mut held = 0usize;
    for c in 0..field.len() {
        let (mut sum, mut dry_n) = (0.0f64, 0usize);
        for k in ds.nodes(c, w.W) {
            if dry(w, k) {
                sum += d.grade(k) as f64;
                dry_n += 1;
            } else {
                assert!(d.grade(k) == 0.0, "{what}: node {k} holds some at sea or under a lake");
            }
        }
        let mean = if dry_n > 0 { sum / dry_n as f64 } else { 0.0 };
        let made = if mean > d.floor { mean.min(1.0) } else { 0.0 };
        // (a mean within a rounding of the floor may fall either side of it as the sums' order goes;
        // the field of a square on the wild ring or taken for water is none, whatever its nodes hold)
        assert!((made - field[c]).abs() < 1e-5 || (mean - d.floor).abs() < 1e-6 || (field[c] == 0.0 && (lf.is_wild(c) || !w.land[c])), "{what}: square {c}'s field is {} and its nodes' mean {made}", field[c]);
        held += (0..16).filter(|s| ds.mask(c, w.W, |k| d.holds(k)) >> s & 1 == 1).count();
    }
    assert_eq!(held, (0..n).filter(|&k| d.holds(k)).count(), "{what}: the squares' masks hold every node that holds");
    for k in 0..n {
        let g = d.grade(k);
        assert!(g >= 0.0 && (0.0..=1.0).contains(&d.shown(k)));
        assert_eq!(g > 0.0, d.top_m(k).is_finite(), "{what}: node {k}: a depth to its top where it holds some, and only there");
        if g > 0.0 {
            assert!((0.0..=reach).contains(&d.top_m(k)), "{what}: node {k}'s top is {} m down, beyond a working's reach", d.top_m(k));
        }
        if d.shows(k) {
            assert!(d.top_m(k) <= SHOW_M, "{what}: node {k} shows a top {} m down", d.top_m(k));
        }
    }
}

/// Every ground the world holds holds together; returns their names.
fn every_ground(what: &str, w: &World) -> Vec<String> {
    let ds = &w.landform.as_deref().unwrap().deposits;
    assert_eq!(ds.kinds.len(), w.ores.len(), "{what}: a ground node by node for each ground with a field");
    for o in &w.ores {
        let d = ds.kind(&o.ground).unwrap_or_else(|| panic!("{what}: {} has a field and no nodes", o.ground));
        holds_together(&format!("{what}'s {}", o.ground), w, &o.field, ds, d);
    }
    w.ores.iter().map(|o| o.ground.clone()).collect()
}

#[test]
fn the_test_lands_deposits_are_its_fields_laid_over_its_nodes() {
    let P = params::test_land();
    let w = landcells::land_alone(7, P.W, P.H, &P.land);
    let ds = &w.landform.as_deref().unwrap().deposits;
    let grounds = every_ground("the tests' land", &w);
    assert!(["coal", "iron"].iter().all(|g| grounds.iter().any(|x| x == g)), "the tests' land holds coal and iron: {grounds:?}");
    assert!(grounds.len() >= 4, "the tests' land holds more than coal and iron: {grounds:?}");
    // some of its coal shows at the surface and most lies hidden under the cover
    let coal = ds.kind("coal").unwrap();
    let s = prospect::shares(w.ore_field("coal").unwrap(), w.W, ds, coal);
    assert!(s.total > 0.0 && s.hidden > 0.5 && s.hidden < 1.0, "{:.3} of its coal concealed", s.hidden);
    assert!((0..ds.fw * ds.fh).any(|k| coal.holds(k) && !coal.shows(k)));
    assert!((0..ds.fw * ds.fh).any(|k| coal.shows(k)));
}

/// Where this program's tests keep their small planets, in the full ones' place.
fn small_globes() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("isostate-prospect-test-{}", std::process::id()))
}

#[test]
fn a_planets_deposits_are_handed_over_with_its_fields() {
    globeland::set_cache_dir(small_globes());
    let seed = 1;
    let P = test_params();
    if !globeland::cached(seed, &P.land.globe) {
        let a = globeland::make(seed, &globeland::small_planet()).expect("a played area on the small planet");
        globeland::keep(seed, &P.land.globe, &a).unwrap();
    }
    let a = globeland::area(seed, &P.land.globe).unwrap();
    // the area carries each node's deposits, each type once, with its depth and show, and they read
    // back to the bit
    let n = a.fw() * a.fh();
    assert_eq!(a.dep_first.len(), n + 1);
    assert_eq!(a.kinds.len(), isostate_matter::crust::deposit_types().len());
    for k in 0..n {
        let d = a.deposits_at(k);
        assert!(d.windows(2).all(|p| p[0].ty < p[1].ty), "node {k}: each type once, in order");
        for x in d {
            assert!(x.x > 0.0 && x.x <= 1.0 && x.shown >= 0.0 && x.shown <= x.x * (1.0 + 1e-6) && x.top_m.is_finite() && x.top_m >= 0.0, "node {k}: {x:?}");
        }
    }
    assert_eq!(globeland::from_bytes(&globeland::to_bytes(&a)).as_ref(), Some(&a));
    // and the world keeps them, node by node, as its squares' fields
    let w = landcells::land_alone(seed, P.W, P.H, &P.land);
    let lf = w.landform.as_deref().unwrap();
    let ds = &lf.deposits;
    every_ground("the small planet", &w);
    // none in the frontier's wild ring
    for d in &ds.kinds {
        for &k in &d.nodes {
            let k = k as usize;
            let c = (k / ds.fw / ds.fine) * w.W + (k % ds.fw) / ds.fine;
            assert!(!lf.is_wild(c), "node {k} in the wild ring holds {}", d.ground);
        }
    }
    let _ = std::fs::remove_dir_all(small_globes());
}
