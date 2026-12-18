//! Land (docs/rules/land.md): the world the economy runs on, built from a
//! piece of a planet. On the tests' land (`params::test_land`) the economy's
//! `World` is whole and water runs downhill all the way to where it goes;
//! the game's own land is held by tests/globeland.rs and the golden test.
#![allow(non_snake_case)]

use isostate_core::landcells::{Landform, generate_land};
use isostate_core::landwater::RiverEnd;
use isostate_core::world::{MOUNTAINS, SEA, World};
use isostate_core::*;

fn island(seed: u64) -> World {
    let P = params::test_land();
    generate_land(seed, P.W, P.H, 6, &P.land)
}

fn form(w: &World) -> &Landform {
    w.landform.as_ref().expect("the land keeps its landform")
}

#[test]
fn the_world_is_whole() {
    for seed in [1, 2, 5] {
        let w = island(seed);
        let lf = form(&w);
        let N = w.W * w.H;
        for c in 0..N {
            if w.land[c] {
                assert!(w.terrain[c] != SEA && !lf.lake[c], "seed {seed}: land cell {c} is water");
                assert!((0.0..=1.0).contains(&w.h[c]));
            } else {
                assert_eq!(w.terrain[c], SEA);
                assert!(!w.river[c] && !w.navigable[c] && !w.coast[c] && w.down[c] == -1);
                for f in [&w.fertility, &w.pasture, &w.forest_pot, &w.rock, &w.clay, &w.ore_or_zero("iron"), &w.ore_or_zero("coal")] {
                    assert_eq!(f[c], 0.0, "seed {seed}: a resource under water at {c}");
                }
            }
            for f in [&w.fertility, &w.pasture, &w.forest_pot, &w.rock, &w.clay, &w.ore_or_zero("iron"), &w.ore_or_zero("coal"), &w.forest0, &w.jitter] {
                assert!((0.0..=1.0).contains(&f[c]), "seed {seed}: a field out of range at {c}");
            }
        }
        // the first towns: six, apart, on land that is not mountain
        assert_eq!(w.town_sites.len(), 6);
        for (i, &a) in w.town_sites.iter().enumerate() {
            assert!(w.land[a] && w.terrain[a] != MOUNTAINS);
            for &b in &w.town_sites[..i] {
                let d = ((a / w.W) as f64 - (b / w.W) as f64).hypot((a % w.W) as f64 - (b % w.W) as f64);
                assert!(d >= 17.0, "seed {seed}: towns {d} cells apart");
            }
        }
        // there is corn land, coal and ore to run an economy on
        let sum = |f: &[f64]| f.iter().sum::<f64>();
        assert!(sum(&w.fertility) > 500.0 && sum(&w.ore_or_zero("coal")) > 40.0 && sum(&w.ore_or_zero("iron")) > 40.0, "seed {seed}: a poor land");
        assert!(w.navigable.iter().filter(|&&n| n).count() > 20, "seed {seed}: no navigable water");
    }
}

#[test]
fn water_runs_downhill() {
    for seed in [1, 6] {
        let w = island(seed);
        let lf = form(&w);
        let N = w.W * w.H;
        // every land cell's water reaches the sea, a lake, the edge or a basin without going round in a ring
        for start in 0..N {
            if !w.land[start] {
                continue;
            }
            let (mut c, mut steps) = (start, 0);
            while w.down[c] >= 0 && w.land[w.down[c] as usize] && w.down[c] as usize != c {
                c = w.down[c] as usize;
                steps += 1;
                assert!(steps <= N, "seed {seed}: the water from cell {start} goes round in a ring");
            }
        }
        // a cell's stream is smaller than the one it runs into
        for c in 0..N {
            let d = w.down[c];
            if w.land[c] && d >= 0 && w.land[d as usize] {
                assert!(lf.discharge[d as usize] >= lf.discharge[c], "seed {seed}: the flow falls from cell {c} to {d}");
            }
        }
        // a river's water never rises on its way down, and it ends where it says
        assert!(!lf.rivers.is_empty());
        for (k, r) in lf.rivers.iter().enumerate() {
            assert!(r.x.len() >= 2 && r.x.len() == r.level.len() && r.x.len() == r.width.len() && r.x.len() == r.flow.len());
            for i in 1..r.level.len() {
                assert!(r.level[i] <= r.level[i - 1] + 1e-3, "seed {seed}: river {k} rises at point {i}");
            }
            match r.end {
                RiverEnd::Sea => assert!(*r.level.last().unwrap() <= 0.01, "seed {seed}: river {k} meets the sea above it"),
                RiverEnd::Lake(l) => assert!(l < lf.lakes.len()),
                RiverEnd::River(m) => assert!(m < lf.rivers.len() && m != k),
                RiverEnd::Land => {}
            }
        }
        assert!(lf.lake_id.iter().all(|&l| l as usize <= lf.lakes.len()));
    }
}
