//! The railway's course (`docs/rules/rail-course.md`): switched off, the
//! book stays empty and the record has no rail log; switched on, nothing in
//! the economy, the books or the news moves with it; every cell of line has
//! its point, every course runs from the point of its link's own cell to its
//! neighbour's at the levels those points keep, no course climbs steeper than
//! the grade its search held, and the rail log read back is the book.
//!
//! The case is planet 3's piece of a globe to 1850, played under the game's
//! rules with six families and the switches it leans on set by name
//! (`railways`, whose promoters lay the lines, and `courses`, `squares` and
//! `traffic`, whose ground and town's squares the railway reads); the rule
//! is read by no other, so no other switch matters.
#![allow(non_snake_case)]

use isostate_core::cli::{events_json, series_csv};
use isostate_core::courses::{self, CourseBook};
use isostate_core::*;

fn params(on: bool) -> Params {
    let mut P = test_params();
    P.seed = 3;
    P.n_families = 6;
    P.end_year = Some(1850);
    P.railways.enabled = true;
    P.courses.enabled = true;
    P.squares.enabled = true;
    P.traffic.enabled = true;
    P.ways.rail_course = on;
    // (round the water, on in the game since 15 December 2026, and the least radius, since 16
    // December 2026, act only where the course is laid: off with it, so that the run without
    // the course has every way's switch off)
    P.ways.rail_round_water = on;
    P.ways.rail_radius = on;
    P
}

/// Each corner of a formation `s` (`[x, y, level]`, cells and metres), its
/// samples along a straight piece merged (a turn under 2 milliradians is the
/// rounding of f32): the radius it turns at, metres
/// (half its two pieces over its turn), where both pieces are a quarter
/// square (31 m) or longer.
fn corner_radii(s: &[[f32; 3]]) -> Vec<f32> {
    let mut pts: Vec<(f32, f32)> = Vec::new();
    for p in s {
        let q = (p[0], p[1]);
        if pts.last() == Some(&q) {
            continue;
        }
        if pts.len() >= 2 {
            let (a, b) = (pts[pts.len() - 2], pts[pts.len() - 1]);
            let cross = (b.0 - a.0) * (q.1 - b.1) - (b.1 - a.1) * (q.0 - b.0);
            let dot = (b.0 - a.0) * (q.0 - b.0) + (b.1 - a.1) * (q.1 - b.1);
            if cross.atan2(dot).abs() < 2e-3 {
                pts.pop();
            }
        }
        pts.push(q);
    }
    let short = 0.25 / 16.0;
    pts.windows(3)
        .filter_map(|w| {
            let (ix, iy, ox, oy) = (w[1].0 - w[0].0, w[1].1 - w[0].1, w[2].0 - w[1].0, w[2].1 - w[1].1);
            let (li, lo) = (ix.hypot(iy), ox.hypot(oy));
            let turn = (ix * oy - iy * ox).atan2(ix * ox + iy * oy).abs();
            (li >= short && lo >= short && turn > 2e-3).then(|| 0.5 * (li + lo) * 2000.0 / turn)
        })
        .collect()
}
