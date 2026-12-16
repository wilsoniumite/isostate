//! The railway's courses as laid, measured for the least radius
//! (`ways.rail_radius`, docs/rules/rail-course.md, "The least radius"): one
//! run of a gate area (`globeland::GATE_AREAS`, its island's words laid) under
//! the game's rules with six families, the radius set on or off, read at 1850,
//! 1900 and the run's end from the rail book (`RailBook::courses`, `made`).
//!
//! Each line it prints is one year: the links laid by then, found, laid
//! straight (found, and no corner left once samples on one straight line are
//! merged) and not found; the km of line; the km in tunnel and on viaducts;
//! the coils (a sample within 60 m of one of its own three or more samples
//! before, the measure of `tests/rail_course.rs`, the piece from or to a point
//! within a quarter square of its square's middle left out), their km, and of
//! them the spirals (one way in level between the two samples, 5 m or more
//! apart where the course passes over itself) and the knots (the rest); the
//! turns sharper than 90 degrees; the corners tighter than the least radius;
//! the tightest corner; and at the end the course search's own seconds
//! (`RailBook::secs`).
//!
//! cargo run --profile work -p isostate-core --example rail_curves -- SEED START on|off [END]

#![allow(non_snake_case)]

use isostate_core::*;
use isostate_globe::m;
use std::time::Instant;

const SHORT: f32 = 0.25 / 16.0;

fn d(p: &[f32; 3], q: &[f32; 3]) -> f32 {
    m::hypotf(p[0] - q[0], p[1] - q[1])
}

/// The course's corners once samples on one straight line are merged
/// (a turn under 2 milliradians is the rounding of f32): `[x, y]`, cells.
fn corners(s: &[[f32; 3]]) -> Vec<(f32, f32)> {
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
            if m::atan2f(cross, dot).abs() < 2e-3 {
                pts.pop();
            }
        }
        pts.push(q);
    }
    pts
}

#[derive(Default)]
struct Year {
    links: usize,
    found: usize,
    straight: usize,
    unfound: usize,
    km: f64,
    tunnel_km: f64,
    viaduct_km: f64,
    coils: usize,
    coil_km: f64,
    spirals: usize,
    knots: usize,
    knot_km: f64,
    sharp: usize,
    tight: usize,
    least: f32,
    /// the longest knot: its km, link, year and where it begins, cells
    worst: (f64, u32, i16, f32, f32),
}

fn measure(rc: &rail_course::RailBook, upto: i16) -> Year {
    let mut y = Year { least: f32::INFINITY, ..Default::default() };
    let r = rail_course::RADIUS_M;
    for (l, c) in &rc.courses {
        if c.year > upto {
            continue;
        }
        y.links += 1;
        if !c.q.found {
            y.unfound += 1;
            let (a, b) = (c.pts[0], c.pts[c.pts.len() - 1]);
            let cells = m::hypotf((a[0] as f32 - b[0] as f32) / courses::UNIT, (a[1] as f32 - b[1] as f32) / courses::UNIT);
            y.km += (cells * 2.0) as f64;
            continue;
        }
        y.found += 1;
        y.km += (c.q.length / 1000.0) as f64;
        for s in &c.q.structures {
            match s.kind {
                rail_course::TUNNEL => y.tunnel_km += (s.length / 1000.0) as f64,
                rail_course::VIADUCT => y.viaduct_km += (s.length / 1000.0) as f64,
                _ => {}
            }
        }
        let Some(s) = rc.made.get(l) else { continue };
        let pts = corners(s);
        if pts.len() <= 2 {
            y.straight += 1;
        }
        for w in pts.windows(3) {
            let (ix, iy, ox, oy) = (w[1].0 - w[0].0, w[1].1 - w[0].1, w[2].0 - w[1].0, w[2].1 - w[1].1);
            let (li, lo) = (m::hypotf(ix, iy), m::hypotf(ox, oy));
            let turn = m::atan2f(ix * oy - iy * ox, ix * ox + iy * oy).abs();
            if li < SHORT || lo < SHORT || turn <= 2e-3 {
                continue;
            }
            let rad = 0.5 * (li + lo) * 2000.0 / turn;
            y.least = y.least.min(rad);
            y.tight += (rad < r * (1.0 - 1e-3)) as usize;
            y.sharp += (turn > std::f32::consts::FRAC_PI_2) as usize;
        }
        // coils: spans [j, i] of samples, each counted once, its km the pieces inside it
        let lo = if s.len() > 2 && d(&s[0], &s[1]) < SHORT { 1 } else { 0 };
        let hi = if s.len() > 2 && d(&s[s.len() - 1], &s[s.len() - 2]) < SHORT { s.len() - 1 } else { s.len() };
        let mut i = lo;
        while i < hi {
            let mut hit = None;
            for j in lo..i.saturating_sub(2) {
                if d(&s[i], &s[j]) * 2000.0 < 60.0 {
                    hit = Some(j);
                    break;
                }
            }
            if let Some(j) = hit {
                let km: f64 = s[j..=i].windows(2).map(|w| (d(&w[0], &w[1]) * 2.0) as f64).sum();
                let dz: Vec<f32> = s[j..=i].windows(2).map(|w| w[1][2] - w[0][2]).collect();
                let one_way = dz.iter().all(|&z| z >= -0.05) || dz.iter().all(|&z| z <= 0.05);
                y.coils += 1;
                y.coil_km += km;
                if one_way && (s[i][2] - s[j][2]).abs() >= 5.0 {
                    y.spirals += 1;
                } else {
                    y.knots += 1;
                    y.knot_km += km;
                    if km > y.worst.0 {
                        y.worst = (km, *l, c.year, s[j][0], s[j][1]);
                    }
                }
            }
            i += 1;
        }
    }
    y
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let seed: u64 = args.first().and_then(|s| s.parse().ok()).expect("SEED START on|off [END]");
    let start = args.get(1).cloned().unwrap_or_else(|| "settled".into());
    let on = args.get(2).map(|s| s == "on").unwrap_or(true);
    let end: i64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(2050);
    let mut P = Rules::Game.params();
    landfall::set_start(&mut P, &start).unwrap();
    if let Some(&(_, words, _)) = globeland::GATE_AREAS.iter().find(|a| a.0 == seed) {
        if !words.is_empty() {
            island::Island::parse(words).unwrap().set(&mut P).unwrap();
        }
    }
    P.seed = seed;
    P.n_families = 6;
    P.end_year = Some(end);
    P.ways.rail_radius = on;
    let t0 = Instant::now();
    let run = sim::run_with(&P, Rules::Game.content(), false, true).expect("money is conserved");
    let wall = t0.elapsed().as_secs_f64();
    let rc = &run.state.rc;
    let arm = if on { "on" } else { "off" };
    for upto in [1850, 1900, end as i16] {
        let y = measure(rc, upto);
        println!(
            "seed={seed} start={start} radius={arm} year={upto} links={} found={} straight={} unfound={} km={:.1} tunnel_km={:.1} viaduct_km={:.1} coils={} coil_km={:.2} spirals={} knots={} knot_km={:.2} sharp={} tight={} least_m={:.0}",
            y.links, y.found, y.straight, y.unfound, y.km, y.tunnel_km, y.viaduct_km, y.coils, y.coil_km, y.spirals, y.knots, y.knot_km, y.sharp, y.tight, y.least
        );
        if y.worst.0 > 0.0 {
            println!("seed={seed} start={start} radius={arm} year={upto} worst_knot_km={:.2} link={} laid={} x={:.2} y={:.2}", y.worst.0, y.worst.1, y.worst.2, y.worst.3, y.worst.4);
        }
    }
    println!("seed={seed} start={start} radius={arm} search_s={:.2} wall_s={wall:.1} steps_refused={} sought_wider={}", rc.secs, rc.refused, rc.wider);
}
