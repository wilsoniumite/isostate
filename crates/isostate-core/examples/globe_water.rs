//! The water of a piece of a globe as the game keeps it (docs/designs/globe.md,
//! "The globe's water in the game"): the pools of sea the open sea does not
//! reach, the rivers' ends at the map's edge, their levels at the sea, and the
//! steps in their levels.
//!
//!     cargo run --profile work -p isostate-core --example globe_water -- SEEDS [NAME=VALUE,...] [--list]
//!
//! SEEDS is `3` or `1-8`; the settings are the island's, said after `globe=1`.
//! Each planet is read from where it is kept (`globeland::cache_dir`), or made
//! and kept (a minute). With `--list` every pool and every river's end is named.
//!
//! - Pools: the nodes the drawing takes for sea (under the tide and under no
//!   lake), in pieces joined side to side or corner to corner, that do not
//!   reach the map's edge: how many, how many nodes, and the largest; and how
//!   many of their nodes the area keeps as the planet's sea and how many as
//!   land under the tide.
//! - Ends: the rivers that run out across the frontier (their water goes no
//!   further on the map, within a cell of its edge) and how far their last
//!   point stands from the edge, in metres; and the rivers that come in at the
//!   edge and how far their first point is from it.
//! - Mouths: each river that ends in the sea, the level of its last point on
//!   the land, metres.
//! - Steps: between neighbouring points of a line, the drops of 4 m or more,
//!   and of those the steep ones (over one in eight, the viewer's waterfall).
#![allow(non_snake_case)]
use isostate_core::globeland;
use isostate_core::island::Island;
use isostate_core::landwater::RiverEnd;
use isostate_core::params::default_params;

fn seeds(s: &str) -> Vec<u64> {
    match s.split_once('-') {
        Some((a, b)) => (a.parse().unwrap()..=b.parse().unwrap()).collect(),
        None => s.split(',').map(|v| v.parse().unwrap()).collect(),
    }
}

fn quart(v: &mut [f64]) -> String {
    if v.is_empty() {
        return "-".into();
    }
    v.sort_by(f64::total_cmp);
    let at = |p: f64| v[((v.len() - 1) as f64 * p).round() as usize];
    format!("{:.0}/{:.0}/{:.0}", at(0.0), at(0.5), at(1.0))
}

/// The most a line turns within any `window` metres of it, between its points
/// `from` and `to`, in degrees: the greatest angle between the ways of two of
/// its steps no more than `window` apart.
fn most_turn(x: &[f32], y: &[f32], from: usize, to: usize, window: f32) -> f32 {
    let mut steps: Vec<(f32, f32, f32)> = Vec::new(); // way, where it starts and ends along the line, m
    let mut s = 0.0f32;
    for i in from..to {
        let (dx, dy) = (x[i + 1] - x[i], y[i + 1] - y[i]);
        let l = dx.hypot(dy) * 2000.0;
        if l > 1.0 {
            steps.push((dy.atan2(dx), s, s + l));
        }
        s += l;
    }
    let mut most = 0.0f32;
    for i in 0..steps.len() {
        for j in i + 1..steps.len() {
            if steps[j].1 - steps[i].2 > window {
                break;
            }
            let mut d = (steps[j].0 - steps[i].0).abs();
            if d > std::f32::consts::PI {
                d = 2.0 * std::f32::consts::PI - d;
            }
            most = most.max(d.to_degrees());
        }
    }
    most
}

/// The point of a line `metres` back from its end (or in from its head).
fn back(x: &[f32], y: &[f32], metres: f32, head: bool) -> usize {
    let m = x.len();
    let mut s = 0.0;
    for i in 0..m - 1 {
        let (a, b) = if head { (i, i + 1) } else { (m - 1 - i, m - 2 - i) };
        s += (x[a] - x[b]).hypot(y[a] - y[b]) * 2000.0;
        if s >= metres {
            return b;
        }
    }
    if head { m - 1 } else { 0 }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let list = a.iter().any(|s| s == "--list");
    let a: Vec<String> = a.into_iter().filter(|s| s != "--list").collect();
    let seeds = seeds(a.first().map_or("3", String::as_str));
    let words = a.get(1).cloned().unwrap_or_default();
    for seed in seeds {
        let mut P = default_params();
        P.seed = seed;
        Island::parse(&format!("globe=1,{words}")).and_then(|i| i.set(&mut P)).unwrap();
        let area = globeland::area(seed, &P.land.globe).unwrap();
        let w = globeland::build(&area, seed, P.W, P.H, P.n_towns, &P.land);
        let lf = w.landform.as_deref().unwrap();
        let (fw, fh, fine) = (lf.fw, lf.fh, lf.fine);
        let n = fw * fh;
        // the drawing's sea: under the tide and under no lake
        let wet = |k: usize| lf.height[k] < 0.0 && lf.lake_id[k] == 0;
        let mut piece = vec![u32::MAX; n];
        let mut pools: Vec<(usize, usize, usize, f64, f64)> = Vec::new(); // nodes, of the area's sea, land under the tide, x, y
        let mut np = 0u32;
        for s in 0..n {
            if !wet(s) || piece[s] != u32::MAX {
                continue;
            }
            let mut stack = vec![s];
            piece[s] = np;
            let mut nodes = Vec::new();
            let mut edge = false;
            while let Some(k) = stack.pop() {
                nodes.push(k);
                let (i, j) = ((k % fw) as isize, (k / fw) as isize);
                if i == 0 || j == 0 || i + 1 == fw as isize || j + 1 == fh as isize {
                    edge = true;
                }
                for dj in -1..=1 {
                    for di in -1..=1 {
                        let (x, y) = (i + di, j + dj);
                        if x < 0 || y < 0 || x >= fw as isize || y >= fh as isize {
                            continue;
                        }
                        let m = y as usize * fw + x as usize;
                        if wet(m) && piece[m] == u32::MAX {
                            piece[m] = np;
                            stack.push(m);
                        }
                    }
                }
            }
            np += 1;
            if !edge {
                let of_sea = nodes.iter().filter(|&&k| area.sea[k]).count();
                let (sx, sy) = nodes.iter().fold((0.0, 0.0), |(x, y), &k| (x + (k % fw) as f64, y + (k / fw) as f64));
                let m = nodes.len() as f64;
                pools.push((nodes.len(), of_sea, nodes.len() - of_sea, (sx / m + 0.5) / fine as f64, (sy / m + 0.5) / fine as f64));
            }
        }
        // the cells the economy takes for sea that are not joined to the edge's sea by water
        let (W, H) = (w.W, w.H);
        let mut open = vec![false; W * H];
        let mut stack: Vec<usize> = (0..W * H).filter(|&c| (c % W == 0 || c / W == 0 || c % W == W - 1 || c / W == H - 1) && !w.land[c] && !lf.lake[c]).collect();
        for &c in &stack {
            open[c] = true;
        }
        while let Some(c) = stack.pop() {
            for (dy, dx) in isostate_core::world::NEIGH8 {
                let (y, x) = ((c / W) as isize + dy, (c % W) as isize + dx);
                if y >= 0 && y < H as isize && x >= 0 && x < W as isize {
                    let m = y as usize * W + x as usize;
                    if !open[m] && !w.land[m] && !lf.lake[m] {
                        open[m] = true;
                        stack.push(m);
                    }
                }
            }
        }
        let shut_cells: Vec<usize> = (0..W * H).filter(|&c| !w.land[c] && !lf.lake[c] && !open[c]).collect();
        let pool_nodes: usize = pools.iter().map(|p| p.0).sum();
        // the planet's sea that does not reach the map's edge, and the lakes it is made
        let pockets = globeland::pockets(&area);
        let mended = globeland::Mended::of(&area, P.land.globe.settings().map_or(globeland::EARTH_TILT_DEG, |s| s.climate.tilt_deg));
        println!(
            "        the planet's sea not reaching the map's edge: {} pockets of {} nodes; lakes on the map {} ({} of them those pockets)",
            pockets.len(),
            pockets.iter().map(|p| p.len()).sum::<usize>(),
            lf.lakes.len(),
            mended.from_sea
        );
        let spill = mended.pockets.iter().filter(|p| p.spills).count();
        println!(
            "        of those lakes: spilling {spill}, closed {} (of them standing at the sea's level where their water would stand lower {})",
            mended.pockets.len() - spill,
            mended.pockets.iter().filter(|p| !p.spills && p.balance_m < 0.0).count()
        );
        if list {
            for (p, l) in mended.pockets.iter().zip(&mended.lakes[mended.lakes.len() - mended.from_sea..]) {
                let (x, y) = (l.x, l.y);
                println!(
                    "  pocket of {} nodes about ({x:.2}, {y:.2}), cell ({}, {}): {} at {:.1} m ({} nodes, {:.1} m deep; its sill {:.1} m with {:.1} km²; by its water {:.1} m); in {:.2} m³/s, rain {:.0} mm, evaporation {:.0} mm; out {:.2} m³/s, to the air {:.2} m³/s",
                    p.nodes,
                    x as usize,
                    y as usize,
                    if p.spills { "spills" } else { "closed" },
                    p.level_m,
                    p.lake_nodes,
                    l.depth_m,
                    p.sill_m,
                    p.sill_km2,
                    p.balance_m,
                    p.inflow,
                    p.rain_mm,
                    p.evaporation_mm,
                    p.outflow,
                    p.to_air
                );
            }
        }
        println!(
            "seed {seed}: pools {} of {pool_nodes} nodes (the largest {}; of the area's sea {}, land under the tide {}); sea cells not joined to the edge's sea {}",
            pools.len(),
            pools.iter().map(|p| p.0).max().unwrap_or(0),
            pools.iter().map(|p| p.1).sum::<usize>(),
            pools.iter().map(|p| p.2).sum::<usize>(),
            shut_cells.len()
        );
        if list {
            for p in &pools {
                println!("  pool of {} nodes at ({:.2}, {:.2}): {} of the area's sea, {} land under the tide", p.0, p.3, p.4, p.1, p.2);
            }
            for &c in &shut_cells {
                println!("  sea cell ({}, {}) not joined to the edge's sea", c % W, c / W);
            }
        }
        // the ends at the map's edge
        let (wc, hc) = (W as f64, H as f64);
        let to_edge = |x: f64, y: f64| x.min(y).min(wc - x).min(hc - y);
        let (mut out_d, mut in_d, mut mouth) = (Vec::new(), Vec::new(), Vec::new());
        let mut near_mouth = 0.0f64;
        let (mut drops, mut steep, mut drop_m, mut steep_m) = (0usize, 0usize, Vec::new(), Vec::new());
        for (r, rv) in lf.rivers.iter().enumerate() {
            let m = rv.x.len();
            if m < 2 {
                continue;
            }
            let (x0, y0, x1, y1) = (rv.x[0] as f64, rv.y[0] as f64, rv.x[m - 1] as f64, rv.y[m - 1] as f64);
            if rv.end == RiverEnd::Land && to_edge(x1, y1) < 1.0 {
                out_d.push(to_edge(x1, y1) * 2000.0);
                if list {
                    println!("  river {r} runs out at ({x1:.2}, {y1:.2}), {:.0} m from the edge, at {:.1} m", to_edge(x1, y1) * 2000.0, rv.level[m - 1]);
                }
            }
            if to_edge(x0, y0) < 1.0 && rv.flow[0] > 1.0 {
                in_d.push(to_edge(x0, y0) * 2000.0);
                if list {
                    println!("  river {r} comes in at ({x0:.2}, {y0:.2}), {:.0} m from the edge, {:.1} m³/s", to_edge(x0, y0) * 2000.0, rv.flow[0]);
                }
            }
            if rv.end == RiverEnd::Sea {
                // the last point is the sea's; the one before it the last on the land
                mouth.push(rv.level[m - 2] as f64);
                // and the highest within 250 m of the sea's point
                let mut s = 0.0;
                for i in (0..m - 1).rev() {
                    s += ((rv.x[i + 1] - rv.x[i]) as f64).hypot((rv.y[i + 1] - rv.y[i]) as f64) * 2000.0;
                    if s > 250.0 {
                        break;
                    }
                    near_mouth = near_mouth.max(rv.level[i] as f64);
                }
                if list && rv.level[m - 2] > 2.0 {
                    println!("  river {r} meets the sea at ({x1:.2}, {y1:.2}) from {:.1} m", rv.level[m - 2]);
                }
            }
            for i in 0..m - 1 {
                let d = (rv.level[i] - rv.level[i + 1]) as f64;
                if d >= 4.0 {
                    drops += 1;
                    drop_m.push(d);
                    let run = (((rv.x[i + 1] - rv.x[i]) as f64).hypot((rv.y[i + 1] - rv.y[i]) as f64) * 2000.0).max(0.1);
                    if d / run >= 1.0 / 8.0 {
                        steep += 1;
                        steep_m.push(d);
                        if list && std::env::var("GLOBE_WATER_STEEP").is_ok() && rv.flow[i] >= 1.0 {
                            println!("  steep: river {r} at ({:.2}, {:.2}) falls {d:.0} m in {run:.0} m, {:.0} m³/s", rv.x[i], rv.y[i], rv.flow[i]);
                        }
                    }
                }
            }
        }
        // how the ends at the map's edge turn: the most in any 500 m of their last (or first)
        // kilometre, against the most in any 500 m of the core's own line, before it was carried to the edge (its own bends; 10 degrees where it is straighter)
        let (mut edge_n, mut sharp, mut short, mut end_turn, mut own_turn) = (0usize, 0usize, 0usize, Vec::new(), Vec::new());
        for (r, rv) in lf.rivers.iter().enumerate() {
            let m = rv.x.len();
            if m < 2 {
                continue;
            }
            let out = rv.end == RiverEnd::Land && to_edge(rv.x[m - 1] as f64, rv.y[m - 1] as f64) < 1e-3;
            let came = rv.flow[0] > 1.0 && to_edge(rv.x[0] as f64, rv.y[0] as f64) < 1e-3;
            for (head, at) in [(false, out), (true, came)] {
                if !at {
                    continue;
                }
                edge_n += 1;
                let k = back(&rv.x, &rv.y, 1000.0, head);
                // the core's own line: up to its last point (from its first) at a node's middle, where
                // the core's lines end and begin; what lies beyond is carried to the edge
                let mid = |i: usize| [rv.x[i], rv.y[i]].iter().all(|&v| ((v * fine as f32 - 0.5) - (v * fine as f32 - 0.5).round()).abs() < 1e-3);
                let (j0, j1) = ((0..m).find(|&i| mid(i)).unwrap_or(0), (0..m).rev().find(|&i| mid(i)).unwrap_or(m - 1));
                let j = if head { j0 } else { j1 };
                let own_m: f32 = (j0 + 1..=j1.max(j0)).map(|i| (rv.x[i] - rv.x[i - 1]).hypot(rv.y[i] - rv.y[i - 1]) * 2000.0).sum();
                let last = if head { most_turn(&rv.x, &rv.y, 0, k, 500.0) } else { most_turn(&rv.x, &rv.y, k, m - 1, 500.0) };
                let own = if head { most_turn(&rv.x, &rv.y, j, m - 1, 500.0) } else { most_turn(&rv.x, &rv.y, 0, j, 500.0) };
                // (a line of its own shorter than 500 m has no way of its own to judge by)
                if own_m < 500.0 {
                    short += 1;
                    continue;
                }
                end_turn.push(last as f64);
                own_turn.push(own as f64);
                if last > own.max(10.0) + 0.5 {
                    sharp += 1;
                    if list {
                        let (x, y) = if head { (rv.x[0], rv.y[0]) } else { (rv.x[m - 1], rv.y[m - 1]) };
                        println!("  river {r} {} at ({x:.2}, {y:.2}) turns {last:.0} degrees in its {} km, its own bends {own:.0}", if head { "comes in" } else { "runs out" }, if head { "first" } else { "last" });
                        if std::env::var("GLOBE_WATER_POINTS").is_ok() {
                            println!("    {}", (0..m).map(|i| format!("({:.3},{:.3})", rv.x[i], rv.y[i])).collect::<Vec<_>>().join(" "));
                        }
                    }
                }
            }
        }
        println!("        ends at the map's edge {edge_n} ({short} too short to judge): turning more in their kilometre at the edge than their own bends {sharp}; degrees turned there {}, their own bends {}", quart(&mut end_turn), quart(&mut own_turn));
        let high = mouth.iter().filter(|&&v| v > 2.0).count();
        if list {
            // the five biggest rivers that reach the sea, and the lakes, for pointing a camera at
            let mut big: Vec<&isostate_core::landwater::River> = lf.rivers.iter().filter(|r| r.end == RiverEnd::Sea && r.x.len() >= 2).collect();
            big.sort_by(|a, b| b.flow.last().unwrap().total_cmp(a.flow.last().unwrap()));
            for r in big.iter().take(5) {
                let m = r.x.len();
                println!("  a mouth at ({:.2}, {:.2}), {:.0} m³/s, its last point on the land at {:.1} m", r.x[m - 1], r.y[m - 1], r.flow[m - 1], r.level[m - 2]);
            }
            for l in &lf.lakes {
                println!("  a lake at ({:.2}, {:.2}), {:.1} m, {:.2} km², {:.0} m deep", l.x, l.y, l.level, l.area_km2, l.depth);
            }
        }
        println!(
            "        rivers {}; out at the edge {} (from it, m, least/median/most {}); in at the edge {} ({}); mouths {} (over 2 m above the sea {high}; levels {}; the highest within 250 m of the sea {near_mouth:.1} m); drops of 4 m or more {drops} (m {}), steep {steep} ({})",
            lf.rivers.len(),
            out_d.len(),
            quart(&mut out_d),
            in_d.len(),
            quart(&mut in_d),
            mouth.len(),
            quart(&mut mouth),
            quart(&mut drop_m),
            quart(&mut steep_m)
        );
    }
}
