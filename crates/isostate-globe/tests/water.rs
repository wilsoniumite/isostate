//! Stage 4a: the water lines up by construction. On a small planet worn by
//! the rain: every land cell drains to the sea, a lake or a closed basin; a
//! lake that spills has one outlet, at the lowest point of its rim, and a
//! closed lake none; the water's surface never rises downstream; every river
//! ends in the sea, a lake or a closed basin; a river's mouth meets the coast
//! (`Worn::faults` checks each). And water routed over a field that slopes
//! smoothly across the cube's edges carries on over them with no break, no
//! pool and no turn.

use isostate_globe::grid::{Grid, cross, dot, unit};
use isostate_globe::wear::{NONE, Wander, centres, route};
use isostate_globe::{Settings, Wear, make, wear};

/// A small planet and a short wear: the plates on 48 cells a side, the
/// wear on 48, 72 and 96.
fn small() -> Settings {
    Settings { n: 48, eras: 5, steps: 4, wear: Wear { n_mid: 72, n_fine: 96, steps_coarse: 10, steps_mid: 4, steps_fine: 2, ..Wear::default() }, ..Settings::default() }
}

#[test]
fn the_water_lines_up_on_a_worn_planet() {
    for seed in [1, 2, 3] {
        let p = make(seed, &small());
        let w = wear(&p);
        assert_eq!(w.grid.n, 96, "seed {seed}: the finest grid");
        let bad = w.faults();
        assert!(bad.is_empty(), "seed {seed}: {}", bad.join("; "));
        let n = w.grid.cells();
        // rivers there are, and they reach the sea
        let mouths = (0..n).filter(|&c| w.is_river(c) && w.water.rcv[c] != NONE && !w.is_land(w.water.rcv[c] as usize)).count();
        assert!(mouths > 0, "seed {seed}: no river reaches the sea");
        // the discharge never falls downstream over dry land
        for c in 0..n {
            let r = w.water.rcv[c];
            if w.is_land(c) && !w.is_lake(c) && r != NONE && w.is_land(r as usize) && !w.is_lake(r as usize) {
                assert!(w.water.q[r as usize] >= w.water.q[c] * 0.999, "seed {seed}: the water falls from {} to {} m3/s", w.water.q[c], w.water.q[r as usize]);
            }
        }
        // the land was worn: heights fell on the whole, and every number is a number
        let (mut before, mut after) = (0.0, 0.0);
        for c in 0..n {
            assert!(w.height_m[c].is_finite() && w.worn_m[c].is_finite() && w.laid_m[c].is_finite() && w.water.q[c].is_finite());
            if w.is_land(c) {
                before += w.before_m[c].max(0.0) as f64;
                after += w.height_m[c] as f64;
            }
        }
        assert!(after < before, "seed {seed}: the land stands higher after the wear ({after} against {before})");
    }
}

/// A closed lake keeps its water below its rim and has no outlet; a lake
/// that spills sends it all out through one cell.
#[test]
fn closed_lakes_lie_below_their_rims() {
    let mut s = small();
    // a dry world, so that hollows stay closed
    s.climate.rain = 0.2;
    let p = make(4, &s);
    let w = wear(&p);
    assert!(w.faults().is_empty(), "{}", w.faults().join("; "));
    for l in &w.water.lakes {
        if l.outlet == NONE {
            assert!(l.level_m <= l.rim_m + 1e-6, "a closed lake at {} above its rim {}", l.level_m, l.rim_m);
            assert!(l.outflow == 0.0);
        } else {
            assert!((l.level_m - l.rim_m).abs() < 1e-6, "a lake that spills stands at its rim");
            assert!(!l.salt && !l.playa);
        }
    }
}

/// A smooth slope over the whole ball, falling toward one point which is
/// sea: the water from every cell reaches the sea, no lake forms, and where a
/// river crosses a cube's edge it keeps its heading as well as it does inside
/// a face.
#[test]
fn water_crosses_the_cube_edges_with_no_break() {
    let g = Grid::new(64, 350.0);
    let centre = centres(&g);
    // falling toward a point that is on no face's axis, so that the flow
    // crosses edges at many angles
    let low = unit([-0.62, 0.48, -0.55]);
    let n = g.cells();
    let z: Vec<f64> = (0..n).map(|c| 2000.0 * (1.0 + dot(g.centre(c), low))).collect();
    let sea: Vec<bool> = (0..n).map(|c| dot(g.centre(c), low) < -0.97).collect();
    let runoff = vec![1.0f32; n];
    let evap = vec![0.0f32; n];
    let r = route(&g, &centre, &z, &sea, &runoff, &evap, 0.1, Wander::NONE);
    assert!(r.lakes.is_empty(), "{} pools on a smooth slope", r.lakes.len());
    // every land cell reaches the sea
    let land = (0..n).filter(|&c| !sea[c]).count();
    assert_eq!(r.order.len(), land, "every land cell is on a way to the sea");
    for c in 0..n {
        if !sea[c] {
            assert!(r.rcv[c] != NONE, "cell {c} drains nowhere");
        }
    }
    // the heading of each step against the true way down, inside a face and across an edge
    let face = |c: usize| c / (64 * 64);
    let (mut inside, mut across) = (0.0f64, 0.0f64);
    let mut crossings = 0;
    for c in 0..n {
        if sea[c] {
            continue;
        }
        let rc = r.rcv[c] as usize;
        let p = g.centre(c);
        // the way down: toward `low` along the great circle
        let down = unit(cross(cross(p, low), p));
        if dot(p, low) > 0.97 {
            continue;
        }
        let q = g.centre(rc);
        let step = unit([q[0] - p[0], q[1] - p[1], q[2] - p[2]]);
        let ang = dot(step, down).clamp(-1.0, 1.0).acos().to_degrees();
        if face(c) == face(rc) {
            inside = inside.max(ang);
        } else {
            across = across.max(ang);
            crossings += 1;
        }
    }
    assert!(crossings > 100, "only {crossings} steps cross an edge");
    assert!(across <= inside + 5.0, "a step across an edge turns {across:.1} degrees from the way down, inside a face at most {inside:.1}");
    // the water's surface falls along every way
    for c in 0..n {
        if !sea[c] {
            let rc = r.rcv[c] as usize;
            let below = if sea[rc] { 0.0 } else { r.surface[rc] };
            assert!(below < r.surface[c], "the surface rises from {c} to {rc}");
        }
    }
}
