//! The ball's grid (src/grid.rs): areas, neighbours, and points to cells and back.

use isostate_globe::Grid;
use isostate_globe::grid::{angle, unit};
use isostate_globe::noise::stream;

#[test]
fn the_cells_cover_the_sphere() {
    for n in [1, 2, 3, 7, 64, 255, 1100] {
        let g = Grid::new(n, 350.0);
        let sum: f64 = (0..g.cells()).map(|c| g.area_km2(c)).sum();
        let want = g.total_area_km2();
        assert!((sum / want - 1.0).abs() < 0.001, "n {n}: {sum} km2 against {want}");
        let (lo, hi) = (0..n * n).map(|c| g.area_km2(c)).fold((f64::MAX, 0.0f64), |(a, b), v| (a.min(v), b.max(v)));
        assert!(hi / lo < 1.42, "n {n}: the largest cell is {:.3} times the smallest", hi / lo);
    }
}

#[test]
fn neighbours_are_each_others() {
    for n in [1, 2, 3, 4, 5, 8, 9, 32, 33] {
        let g = Grid::new(n, 350.0);
        let mut seven = 0;
        for a in 0..g.cells() {
            let nb = g.neighbours(a);
            let all = nb.all();
            assert!(!all.contains(&(a as u32)), "n {n}: cell {a} is its own neighbour");
            for (k, &b) in all.iter().enumerate() {
                assert!(!all[..k].contains(&b), "n {n}: cell {a} lists {b} twice");
                let back = g.neighbours(b as usize);
                assert!(back.all().contains(&(a as u32)), "n {n}: {b} is a neighbour of {a} but not the other way round");
                // a side neighbour is across a side both ways
                if k < nb.sides {
                    assert!(back.sides().contains(&(a as u32)), "n {n}: {a} and {b} meet at a side one way and a corner the other");
                }
                assert!(g.distance_km(a, b as usize) < 2.0 * g.cell_km(), "n {n}: neighbours {a} and {b} are far apart");
            }
            assert_eq!(nb.sides, 4, "n {n}: cell {a} has {} sides", nb.sides);
            if n >= 2 {
                assert!(nb.len == 8 || nb.len == 7, "n {n}: cell {a} has {} neighbours", nb.len);
                if nb.len == 7 {
                    seven += 1;
                }
            }
        }
        if n >= 2 {
            // three cells round each of the cube's eight corners
            assert_eq!(seven, 24, "n {n}");
        }
    }
}

#[test]
fn a_point_goes_to_its_cell_and_back() {
    let mut r = stream(1, 99);
    for n in [1, 5, 64, 1100] {
        let g = Grid::new(n, 350.0);
        let step = std::f64::consts::FRAC_PI_2 / n as f64;
        for c in (0..g.cells()).step_by((g.cells() / 5000).max(1)) {
            assert_eq!(g.cell_of(g.centre(c)), c, "n {n}: a cell's middle is in another cell");
        }
        for _ in 0..20_000 {
            let p = r.on_sphere();
            let c = g.cell_of(p);
            let back = angle(p, g.centre(c));
            // no point of a cell is farther from its middle than half its long
            // diagonal: near the cube's corners the cells lean into rhombi whose
            // long diagonal is about 1.63 steps
            assert!(back <= step * 0.85, "n {n}: a point {back} rad from the middle of its cell");
        }
    }
}

#[test]
fn a_field_is_read_smoothly_anywhere() {
    let g = Grid::new(40, 350.0);
    let field: Vec<f32> = (0..g.cells()).map(|c| g.centre(c)[2] as f32).collect();
    for c in 0..g.cells() {
        assert!((g.sample(&field, g.centre(c)) - field[c]).abs() < 1e-5, "a cell's middle reads its own value");
    }
    let mut r = stream(2, 99);
    let step = std::f64::consts::FRAC_PI_2 / 40.0;
    // inside a face, bilinear over a smooth field is off by a small part of a
    // cell's step; near a face's edge, where the next face's cells stand at
    // other places than a regular lattice, the weights are taken from the
    // cells' true places (stage 4a's mend: before it the reading was off by up
    // to a fifth of a step there)
    let (mut inside, mut edge) = (0.0f64, 0.0f64);
    for _ in 0..50_000 {
        let p = r.on_sphere();
        let err = (g.sample(&field, p) as f64 - p[2]).abs();
        let mut a = [p[0].abs(), p[1].abs(), p[2].abs()];
        a.sort_by(f64::total_cmp);
        // how far the point is from its face's nearest edge, as an angle
        let off = std::f64::consts::FRAC_PI_4 - (a[1] / a[2]).atan();
        if off > 2.0 * step { inside = inside.max(err) } else { edge = edge.max(err) }
    }
    assert!(inside < 0.05 * step, "inside a face: off by {inside} against a step of {step}");
    assert!(edge < 0.02 * step, "near an edge: off by {edge} against a step of {step}");
    // and onto a finer grid
    let fine = Grid::new(97, 350.0);
    let up = g.resample(&field, &fine);
    for c in (0..fine.cells()).step_by(7) {
        assert!((up[c] as f64 - fine.centre(c)[2]).abs() < 0.25 * step);
    }
    let _ = unit([1.0, 0.0, 0.0]);
}

/// A field smooth across the cube's edges reads smoothly across them: walked
/// in small steps along great circles that cross edges and pass near
/// corners, the reading never jumps by more than the field itself changes
/// plus a hair: 0.0028 of a step's worth, where the face's own bilinear hands
/// over to the true quadrilateral's one cell from the edge (before stage 4a's
/// mend it was off by up to a fifth of a step at an edge).
#[test]
fn a_field_reads_smoothly_across_the_edges() {
    let g = Grid::new(24, 350.0);
    let f = |p: [f64; 3]| 0.6 * p[0] - 0.3 * p[1] + 0.75 * p[2];
    let field: Vec<f32> = (0..g.cells()).map(|c| f(g.centre(c)) as f32).collect();
    let step = std::f64::consts::FRAC_PI_2 / 24.0;
    let mut r = stream(5, 99);
    let mut worst = 0.0f64;
    for _ in 0..60 {
        let a = r.on_sphere();
        let b = r.on_sphere();
        // the great circle through a and b, walked a thousandth of a step at a time
        let axis = unit(isostate_globe::grid::cross(a, b));
        let e = unit(isostate_globe::grid::cross(axis, a));
        let ds = step / 1000.0;
        let mut last: Option<(f64, f64)> = None;
        for k in 0..(std::f64::consts::TAU / ds) as usize {
            let th = k as f64 * ds;
            let p = unit([a[0] * th.cos() + e[0] * th.sin(), a[1] * th.cos() + e[1] * th.sin(), a[2] * th.cos() + e[2] * th.sin()]);
            let (got, want) = (g.sample(&field, p) as f64, f(p));
            if let Some((g0, w0)) = last {
                worst = worst.max(((got - g0).abs() - (want - w0).abs()) / step);
            }
            last = Some((got, want));
        }
    }
    assert!(worst < 0.005, "a jump of {worst} of a step's worth where the field changes less");
}
