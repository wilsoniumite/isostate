//! `ISOSTATE_WATER_MEASURE=1` (or `=DIR`, which also writes pictures there): how the water and the
//! ground as drawn meet, measured, and stop (docs/designs/water-ground.md, "Today, measured"). It
//! measures whatever is drawn: the one ground, as by default, or the ribbons, sheets and trench of
//! before it when `ISOSTATE_ONE_GROUND=0` is set beside it, by the same rules, so the two can be set
//! side by side.
//!
//! - **Joins**: along each river's line through where it meets the sea, a lake (in and out) or
//!   another river, every 4 m: whether any water is drawn there (a gap), whether two waters are
//!   drawn over each other (doubled), and every 20 m the width of the water across, from which the
//!   largest step in width between two spots 20 m apart.
//! - **The bed**: across each river every 200 m above the tide, the width of the water drawn, the
//!   width of the ground drawn more than half a metre under the ground as laid (the trench), how
//!   far past the water's edge that reaches each side and how much the reach strays; and whether
//!   the ground stands over the water at the river's middle (the water hidden).
//! - **The road worry**: every height the year's scenery asks (`world::height_at`) set against the
//!   ground as it is drawn at the same spot; and every vertex of the roads, the railway and the
//!   yards and lanes against the ground drawn under it.
//! - Pictures, with `=DIR`: a section across the great river, and the mesh seen from above, at the
//!   places named on the terminal.

use bevy::math::Vec2;

use super::one_ground::Lies;
use super::{End, NewLand, CELL_M, RELIEF};
use crate::replay::Replay;
use crate::world::{self, Ground};

/// Metres in a drawn height of 1, above the shore's stretch (and at the relief drawn, `relief`).
#[allow(non_snake_case)]
fn M() -> f32 {
    CELL_M / (RELIEF * super::relief())
}
/// A step along a line, in cells (4 m).
const STEP: f32 = 0.002;

/// What water is drawn at a spot: river ribbon 1, lake sheet 2, the sea 4, the one ground's own 8.
fn water_at(g: &Ground, ribbons: &Ribbons, x: f32, z: f32) -> u8 {
    let laid = g.laid.as_ref().expect("the new land");
    let sea = if laid.sea_shore.w > 0 { laid.sea_shore.at(x, z) < 0.0 } else { crate::terrain::mesh_height(g, x, z) < 0.0 };
    let mut out = (sea as u8) << 2;
    match &g.one {
        Some(one) => {
            if matches!(one.water(x, z), Some((_, Lies::Water))) {
                out |= 8;
            }
        }
        None => {
            if ribbons.covers(Vec2::new(x, z)) {
                out |= 1;
            }
            if laid.lake_over(crate::terrain::mesh_height(g, x, z), x, z).is_some() {
                out |= 2;
            }
        }
    }
    out
}

/// The water's surface as drawn at a spot of a river, today (the ribbon's) or on the one ground.
fn surface_at(g: &Ground, level: f32, x: f32, z: f32) -> f32 {
    match &g.one {
        Some(one) => one.water(x, z).map_or(level + super::one_ground::LIFT, |(l, _)| l),
        // (rivers::ribbons draws the water 0.009 over the river's level)
        None => level.max(0.0) + 0.009,
    }
}

/// Today's ribbons of river water, the lengths of them that are drawn, in buckets.
struct Ribbons {
    buckets: Vec<Vec<(Vec2, Vec2, f32, f32)>>,
    w: usize,
    h: usize,
}

impl Ribbons {
    fn new(g: &Ground) -> Ribbons {
        let (w, h) = (g.w * 4 + 1, g.h * 4 + 1);
        let mut buckets = vec![Vec::new(); w * h];
        for rv in &g.rivers {
            let n = rv.pts.len();
            // the runs `rivers::ribbons` draws: from a point over the tide to the first under it
            for i in 0..n.saturating_sub(1) {
                if rv.level[i] <= 0.004 {
                    continue;
                }
                let (a, b) = (rv.pts[i], rv.pts[i + 1]);
                let (lo, hi) = (a.min(b) - Vec2::splat(0.05), a.max(b) + Vec2::splat(0.05));
                for by in ((lo.y * 4.0).max(0.0) as usize)..=((hi.y * 4.0) as usize).min(h - 1) {
                    for bx in ((lo.x * 4.0).max(0.0) as usize)..=((hi.x * 4.0) as usize).min(w - 1) {
                        buckets[by * w + bx].push((a, b, rv.half[i], rv.half[i + 1]));
                    }
                }
            }
        }
        Ribbons { buckets, w, h }
    }

    fn covers(&self, p: Vec2) -> bool {
        let (bx, by) = ((p.x * 4.0) as usize, (p.y * 4.0) as usize);
        if p.x < 0.0 || p.y < 0.0 || bx >= self.w || by >= self.h {
            return false;
        }
        self.buckets[by * self.w + bx].iter().any(|&(a, b, ha, hb)| {
            let ab = b - a;
            let t = ((p - a).dot(ab) / ab.length_squared().max(1e-12)).clamp(0.0, 1.0);
            p.distance(a + ab * t) <= ha + (hb - ha) * t
        })
    }
}

fn pct(v: &mut [f32], q: f32) -> f32 {
    if v.is_empty() {
        return f32::NAN;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    v[((v.len() - 1) as f32 * q).round() as usize]
}

/// A line's point and its direction at arc length `s`, run on straight past either end.
fn along(pts: &[Vec2], cum: &[f32], s: f32) -> (Vec2, Vec2) {
    let n = pts.len();
    let i = cum.partition_point(|&c| c < s).clamp(1, n - 1);
    let dir = (pts[i] - pts[i - 1]).normalize_or(Vec2::X);
    let f = s - cum[i - 1];
    (pts[i - 1] + dir * f, dir)
}

/// The width of the water drawn across a spot, in cells, looking either way along `across` up to
/// `most` each way; nought if none is drawn at the spot.
fn width_across(g: &Ground, rb: &Ribbons, p: Vec2, across: Vec2, most: f32) -> f32 {
    if water_at(g, rb, p.x, p.y) == 0 {
        return 0.0;
    }
    let mut w = 0.0;
    for side in [1.0, -1.0] {
        let mut d = STEP;
        while d < most && water_at(g, rb, p.x + side * across.x * d, p.y + side * across.y * d) != 0 {
            d += STEP;
        }
        w += d;
    }
    w
}

#[derive(Default)]
struct JoinSum {
    n: usize,
    gapped: usize,
    gap: Vec<f32>,
    doubled: f32,
    step: Vec<f32>,
    worst: Option<(f32, Vec2)>,
}

/// The rivers drawn, each with the core's line it is drawn from.
fn lines_of(l: &NewLand) -> Vec<usize> {
    l.lines
        .iter()
        .enumerate()
        .filter_map(|(i, line)| {
            let from = line.flow.iter().position(|&q| q >= super::ground::MIN_FLOW)?;
            (line.pts.len() - from >= 2).then_some(i)
        })
        .collect()
}

/// `ISOSTATE_WATER_MEASURE`: the measures, and stop. True if they were asked for.
pub fn maybe(r: &Replay, g: &Ground, slots: &crate::scatter::Slots, cen: &[(f32, f32)]) -> bool {
    let Ok(ask) = std::env::var("ISOSTATE_WATER_MEASURE") else { return false };
    let (Some(l), Some(_laid)) = (r.land.as_deref(), g.laid.as_ref()) else {
        println!("water measure: this run has none of the new land");
        return true;
    };
    let pictures = (!ask.is_empty() && ask != "1").then_some(ask);
    let what = if g.one.is_some() { "the one ground" } else { "today's ground" };
    println!("water measure: {what}, island of {} by {} cells", r.w, r.h);
    let rb = Ribbons::new(g);
    let of_line = lines_of(l);
    // `ISOSTATE_WATER_PROBE=x,z;...`: what the water and the ground are at some spots
    if let Ok(spots) = std::env::var("ISOSTATE_WATER_PROBE") {
        for s in spots.split(';') {
            let v: Vec<f32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            if v.len() < 2 {
                continue;
            }
            let (x, z) = (v[0], v[1]);
            let field = g.one.as_ref().map(|o| format!("{:?} {:?}", o.water.at(x, z), o.water(x, z)));
            println!("water measure: probe {x:.3},{z:.3}: drawn {:.4}, asked {:.4}, water {:#06b}, the sea's shore {:.4}; {}", crate::terrain::mesh_height(g, x, z), world::height_at(g, x, z), water_at(g, &rb, x, z), _laid.sea_shore.at(x, z), field.unwrap_or_default());
        }
    }
    joins(g, l, &rb, &of_line);
    if let Some(one) = &g.one {
        // the mesh against the one function between its vertices: what the core would be told
        // if it read the function while the viewer reads the mesh (docs/designs/water-ground.md)
        let mut off = Vec::new();
        for k in 0..200_000u32 {
            let x = isostate_core::crossings::hash2(k as i32, 1, 91) * (r.w as f32 - 0.01);
            let z = isostate_core::crossings::hash2(k as i32, 2, 91) * (r.h as f32 - 0.01);
            let s = one.water.at(x, z);
            let f = one.water.ground(x, z, &s);
            if f > 0.02 {
                off.push((one.height(x, z) - f).abs() * M());
            }
        }
        println!("water measure: the mesh against the one function between its vertices, at {} spots on land: half under {:.2} m, 90% under {:.2} m, 99% under {:.2} m, the most {:.1} m", off.len(), pct(&mut off, 0.5), pct(&mut off, 0.9), pct(&mut off, 0.99), pct(&mut off, 1.0));
    }
    let worst = beds(g, &rb, &of_line, l);
    road_worry(r, g, slots, cen);
    if let Some(dir) = pictures {
        let _ = std::fs::create_dir_all(&dir);
        for (k, (p, across)) in worst.iter().enumerate() {
            let path = format!("{dir}/section-{k}.png");
            println!("water measure: picture {path}: a section across the river at {:.3},{:.3}", p.x, p.y);
            if let Err(e) = section(g, &rb, *p, *across, &path) {
                println!("water measure: {e}");
            }
            let path = format!("{dir}/mesh-{k}.png");
            if let Err(e) = mesh_picture(g, &rb, *p, 0.4, &path) {
                println!("water measure: {e}");
            }
        }
        if let Ok(spots) = std::env::var("ISOSTATE_WATER_MESH_AT") {
            for (k, s) in spots.split(';').enumerate() {
                let v: Vec<f32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                if v.len() >= 2 {
                    let path = format!("{dir}/mesh-at-{k}.png");
                    println!("water measure: picture {path}: the mesh from above at {},{}", v[0], v[1]);
                    if let Err(e) = mesh_picture(g, &rb, Vec2::new(v[0], v[1]), v.get(2).copied().unwrap_or(0.4), &path) {
                        println!("water measure: {e}");
                    }
                }
            }
        }
    }
    true
}

/// The joins, measured along each river's line through them.
fn joins(g: &Ground, l: &NewLand, rb: &Ribbons, of_line: &[usize]) {
    let laid = g.laid.as_ref().unwrap();
    let mut sums: [JoinSum; 4] = Default::default();
    let names = ["into the sea", "into a lake", "out of a lake", "into another river"];
    for (r, rv) in g.rivers.iter().enumerate() {
        let line = &l.lines[of_line[r]];
        let n = rv.pts.len();
        if n < 3 {
            continue;
        }
        let mut cum = vec![0.0f32; n];
        for i in 1..n {
            cum[i] = cum[i - 1] + rv.pts[i].distance(rv.pts[i - 1]);
        }
        let total = cum[n - 1];
        // where each join is along the line, in cells, and which kind
        let mut at: Vec<(usize, f32)> = Vec::new();
        match line.end {
            End::Sea => {
                // where the sea's shore is first crossed going down
                if let Some(i) = (0..n).find(|&i| laid.sea_shore.w > 0 && laid.sea_shore.at(rv.pts[i].x, rv.pts[i].y) < 0.0) {
                    at.push((0, cum[i]));
                }
            }
            End::Lake(_) => at.push((1, total)),
            End::River(_) => at.push((3, total)),
            // a river that ends on the land has no join to measure
            End::Land => {}
        }
        // a river that leaves a lake begins at its outlet
        if l.lakes.iter().any(|lk| Vec2::new(lk.outlet.0, lk.outlet.1).distance(rv.pts[0]) < 0.15) {
            at.push((2, 0.0));
        }
        for (kind, s0) in at {
            let sum = &mut sums[kind];
            sum.n += 1;
            let (mut gap, mut doubled, mut widths) = (0.0f32, 0.0f32, Vec::new());
            // the window along the line: up to 0.8 km either side of the join, but never past
            // the end of the line itself into ground it does not run over (a river that ends
            // in another or in a lake has no line past its end; a lake's outflow none before
            // its outlet, only a little of the lake behind it)
            let (from, to) = match kind {
                0 => (s0 - 0.4, s0 + 0.4),
                1 => (s0 - 0.4, s0 + 0.05),
                2 => (s0 - 0.05, s0 + 0.4),
                _ => (s0 - 0.4, s0),
            };
            let (from, to) = (from.max(0.0), to.min(total));
            let mut s = from;
            let mut k = 0;
            while s <= to {
                let (p, dir) = along(&rv.pts, &cum, s);
                let w = water_at(g, rb, p.x, p.y);
                if w == 0 {
                    gap += STEP;
                }
                if w.count_ones() >= 2 {
                    doubled += STEP;
                }
                if k % 5 == 0 {
                    widths.push((width_across(g, rb, p, dir.perp(), 0.3), p));
                }
                s += STEP;
                k += 1;
            }
            let step = widths.windows(2).map(|w| ((w[1].0 - w[0].0).abs(), w[1].1)).fold((0.0f32, Vec2::ZERO), |a, b| if b.0 > a.0 { b } else { a });
            if gap >= 0.005 {
                sum.gapped += 1;
            }
            sum.gap.push(gap * CELL_M);
            sum.doubled += doubled * CELL_M;
            sum.step.push(step.0 * CELL_M);
            if sum.worst.is_none_or(|w| gap * CELL_M > w.0) && gap > 0.0 {
                let (p, _) = along(&rv.pts, &cum, s0);
                sum.worst = Some((gap * CELL_M, p));
            }
        }
    }
    for (k, s) in sums.iter_mut().enumerate() {
        if s.n == 0 {
            println!("water measure: joins {}: none", names[k]);
            continue;
        }
        let total: f32 = s.gap.iter().sum();
        let (mx, p50s, mxs) = (s.gap.iter().copied().fold(0.0, f32::max), pct(&mut s.step, 0.5), s.step.iter().copied().fold(0.0, f32::max));
        println!(
            "water measure: joins {}: {} of them, {} with a gap of 10 m or more in the water along the line (0.8 km either side of the join, to the line's end), {total:.0} m of gap in all, the longest {mx:.0} m{}; water drawn twice over {:.0} m; the largest step in the water's width between spots 20 m apart, half of them under {p50s:.0} m, the largest {mxs:.0} m",
            names[k],
            s.n,
            s.gapped,
            s.worst.map_or(String::new(), |(_, p)| format!(" (at {:.2},{:.2})", p.x, p.y)),
            s.doubled
        );
    }
}

/// The beds, measured across each river every 200 m above the tide; the three places where the
/// lowered ground reaches furthest past the water, with the way across there, for pictures.
///
/// The trench is told by what was done to the ground, not by the water: it is the ground drawn
/// more than half a metre under the ground as laid (the nodes' surface, before any bed is cut),
/// out from the river's middle each way. How far it reaches past the water's edge, side by side,
/// is the trench's wall; how much that reach strays from one place to the next is the stray.
fn beds(g: &Ground, rb: &Ribbons, of_line: &[usize], l: &NewLand) -> Vec<(Vec2, Vec2)> {
    let laid = g.laid.as_ref().unwrap();
    let (mut water_w, mut cut_w, mut past, mut hidden, mut count) = (Vec::new(), Vec::new(), Vec::new(), 0usize, 0usize);
    let mut ratio = Vec::new();
    let mut places: Vec<(f32, Vec2, Vec2, f32)> = Vec::new();
    let deep = super::ground::rise(0.5);
    for (r, rv) in g.rivers.iter().enumerate() {
        let _ = of_line[r];
        let mut last = Vec2::splat(-9.0);
        for i in 1..rv.pts.len().saturating_sub(1) {
            let p = rv.pts[i];
            if rv.level[i] <= 0.004 || p.distance(last) < 0.1 {
                continue;
            }
            // (not in a lake, nor where the sea is drawn)
            if laid.sea_shore.w > 0 && laid.sea_shore.at(p.x, p.y) < 0.05 {
                continue;
            }
            if l.lake[l.node_at(p.x, p.y)] > 0 {
                continue;
            }
            last = p;
            count += 1;
            let across = (rv.pts[i + 1] - rv.pts[i - 1]).normalize_or(Vec2::X).perp();
            let top = surface_at(g, rv.level[i], p.x, p.y);
            let at = |d: f32| p + across * d;
            let ground = |d: f32| crate::terrain::mesh_height(g, at(d).x, at(d).y);
            let laid_h = |d: f32| super::ground::units(laid.metres_grid_at(at(d).x, at(d).y));
            if ground(0.0) > top {
                hidden += 1;
            }
            let mut ww = 0.0;
            let mut cw = 0.0;
            for side in [1.0f32, -1.0] {
                // the water's edge this side
                let mut dw = 0.0;
                while dw < 0.3 && water_at(g, rb, at(side * (dw + STEP)).x, at(side * (dw + STEP)).y) != 0 {
                    dw += STEP;
                }
                // the lowered ground's edge this side
                let mut dc = 0.0;
                while dc < 0.3 && ground(side * (dc + STEP)) < laid_h(side * (dc + STEP)) - deep {
                    dc += STEP;
                }
                ww += dw;
                cw += dc;
                past.push(((dc - dw) * CELL_M).max(0.0));
            }
            water_w.push(ww * CELL_M);
            cut_w.push(cw * CELL_M);
            ratio.push(cw / (2.0 * rv.half[i]).max(1e-4));
            let beyond = (0.5 * (cw - ww)).max(0.0);
            places.push((beyond * (rv.half[i] * 2.0), p, across, rv.half[i]));
        }
    }
    let wide = |v: &mut Vec<f32>| format!("half under {:.0} m, 90% under {:.0} m, the most {:.0} m", pct(v, 0.5), pct(v, 0.9), pct(v, 1.0));
    println!("water measure: beds: {count} places across the rivers above the tide, every 200 m; the water drawn across: {}", wide(&mut water_w));
    println!("water measure: beds: the ground lowered more than 0.5 m under the ground as laid, across: {}; that width over the river's own: half under {:.1}, 90% under {:.1}", wide(&mut cut_w), pct(&mut ratio, 0.5), pct(&mut ratio, 0.9));
    let (p10, p90) = (pct(&mut past, 0.1), pct(&mut past, 0.9));
    println!("water measure: beds: how far the lowered ground reaches past the water's edge, each side: {}; its stray (the 90th less the 10th in a hundred) {:.0} m; the ground over the water at the river's middle, hiding it, at {hidden} places ({:.1}%)", wide(&mut past), p90 - p10, 100.0 * hidden as f32 / count.max(1) as f32);
    // the places to look: past the edge the most, on the widest rivers
    places.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut out: Vec<(Vec2, Vec2)> = Vec::new();
    for (_, p, a, _) in places {
        if out.iter().all(|(q, _)| q.distance(p) > 3.0) {
            out.push((p, a));
        }
        if out.len() == 3 {
            break;
        }
    }
    out
}

/// The road worry: the heights asked set against the ground as drawn.
fn road_worry(r: &Replay, g: &Ground, slots: &crate::scatter::Slots, cen: &[(f32, f32)]) {
    let year = std::env::var("ISOSTATE_WATER_MEASURE_YEAR").ok().and_then(|y| y.parse::<i32>().ok()).unwrap_or(1850);
    let k = ((year - r.y0).max(0) as usize).min(r.filled.saturating_sub(1).min(r.ny - 1));
    let lk = crate::look::Look::standard();
    let lod = crate::scatter::Lod::all(isostate_gen::houses::Detail::Play);
    let report = |what: &str, asked: Vec<[f32; 3]>| {
        let (mut d, mut water) = (Vec::with_capacity(asked.len()), 0usize);
        for [x, z, h] in asked {
            // (a spot asked about in the water is told its depth, on purpose)
            if h < 0.0 {
                water += 1;
                continue;
            }
            d.push((h - crate::terrain::mesh_height(g, x, z)).abs() * M());
        }
        let over = d.iter().filter(|&&v| v > 0.5).count();
        println!(
            "water measure: road worry, {what} in {}: {} heights asked on land ({water} more in the water); how far each stands from the ground drawn there: half under {:.2} m, 90% {:.2} m, 99% {:.2} m, the most {:.1} m; {:.1}% more than half a metre",
            r.y0 + k as i32,
            d.len(),
            pct(&mut d, 0.5),
            pct(&mut d, 0.9),
            pct(&mut d, 0.99),
            pct(&mut d, 1.0),
            100.0 * over as f32 / d.len().max(1) as f32
        );
    };
    world::record_asked(true);
    let land = world::year_land(r, g, k);
    let mut ym = crate::scatter::build_year_on(r, g, slots, cen, k, &lk, &lod, &land);
    report("the year's scenery (houses, works, trees, yards, farmsteads)", world::record_asked(true));
    let nets = crate::network::year_nets(r, g, cen, k, &lk);
    report("the roads and the railway", world::record_asked(true));
    let rounds = crate::trains::year_rounds(r, g, cen, k);
    report("the carters' rounds", world::record_asked(false));
    // the flat meshes' vertices against the ground under them
    let lanes = std::mem::take(&mut ym.lanes);
    for (what, b) in [("roads", &nets.roads), ("railway", &nets.rails), ("yards and lanes", &lanes)] {
        let mut d: Vec<f32> = b.pos.iter().map(|p| p[1] - crate::terrain::mesh_height(g, p[0], p[2])).collect();
        let total = d.len();
        // (what stands on a bridge, a bank or a viaduct is meant to stand over the ground)
        d.retain(|v| v.abs() < 0.02);
        let lift = pct(&mut d.clone(), 0.5);
        let under = d.iter().filter(|&&v| v < 0.0).count();
        let mut off: Vec<f32> = d.iter().map(|v| (v - lift).abs() * M()).collect();
        println!(
            "water measure: road worry, the {what}' vertices: {total}, of which {} within 13 m of the ground drawn; they lie {:.1} m over it at the middle, and stray from that by half under {:.2} m, 90% {:.2} m, 99% {:.2} m; {} ({:.2}%) under the ground drawn, where they are hidden",
            d.len(),
            lift * M(),
            pct(&mut off, 0.5),
            pct(&mut off, 0.9),
            pct(&mut off, 0.99),
            under,
            100.0 * under as f32 / d.len().max(1) as f32
        );
    }
    // the carts ride their rounds' points: each against the ground drawn
    let d: Vec<f32> = rounds.iter().flat_map(|p| p.pts.iter()).map(|p| p.y - crate::terrain::mesh_height(g, p.x, p.z)).filter(|v| v.abs() < 0.02).collect();
    let lift = pct(&mut d.clone(), 0.5);
    let under = d.iter().filter(|&&v| v < 0.0).count();
    let mut off: Vec<f32> = d.iter().map(|v| (v - lift).abs() * M()).collect();
    println!(
        "water measure: road worry, the carters' rounds' points: {} near the ground, {:.1} m over it at the middle, straying by half under {:.2} m, 99% {:.2} m; {under} under the ground drawn",
        d.len(),
        lift * M(),
        pct(&mut off, 0.5),
        pct(&mut off, 0.99)
    );
}

/// A section across a river at `p`, along `across`, 0.4 cells either way: the ground drawn (dark
/// green), the ground as laid through the core's nodes (grey), and the water drawn (blue), with
/// the height raised as it is drawn and then five times again.
fn section(g: &Ground, rb: &Ribbons, p: Vec2, across: Vec2, path: &str) -> Result<(), String> {
    let laid = g.laid.as_ref().unwrap();
    let (w, h) = (800usize, 300usize);
    let reach = 0.4;
    let at = |t: f32| p + across * t;
    let ground: Vec<f32> = (0..w).map(|i| crate::terrain::mesh_height(g, at(-reach + 2.0 * reach * i as f32 / w as f32).x, at(-reach + 2.0 * reach * i as f32 / w as f32).y)).collect();
    let laid_h: Vec<f32> = (0..w).map(|i| {
        let q = at(-reach + 2.0 * reach * i as f32 / w as f32);
        super::ground::units(laid.metres_grid_at(q.x, q.y))
    }).collect();
    let wet: Vec<bool> = (0..w).map(|i| {
        let q = at(-reach + 2.0 * reach * i as f32 / w as f32);
        water_at(g, rb, q.x, q.y) != 0
    }).collect();
    let mid = ground[w / 2];
    // 2 * reach cells across w pixels; heights five times as tall again as drawn
    let scale = w as f32 / (2.0 * reach) * 5.0;
    let y = |v: f32| ((h as f32 * 0.55) - (v - mid) * scale).round() as isize;
    let mut rgb = vec![255u8; w * h * 3];
    let mut put = |x: usize, yy: isize, c: [u8; 3]| {
        if yy >= 0 && (yy as usize) < h {
            let k = (yy as usize * w + x) * 3;
            rgb[k..k + 3].copy_from_slice(&c);
        }
    };
    let level = match &g.one {
        Some(one) => one.water(p.x, p.y).map_or(mid, |(l, _)| l),
        None => g.rivers.iter().flat_map(|rv| rv.pts.iter().zip(&rv.level)).min_by(|a, b| a.0.distance_squared(p).total_cmp(&b.0.distance_squared(p))).map_or(0.0, |(_, &l)| l.max(0.0) + 0.009),
    };
    for x in 0..w {
        let (gy, ly) = (y(ground[x]), y(laid_h[x]));
        if wet[x] {
            for yy in y(level)..gy {
                put(x, yy, [93, 159, 196]);
            }
        }
        for yy in gy..h as isize {
            put(x, yy, [196, 214, 170]);
        }
        put(x, ly, [150, 150, 150]);
        put(x, gy, [40, 90, 40]);
        put(x, gy + 1, [40, 90, 40]);
    }
    crate::plan::write_picture(path, w, h, &rgb)
}

/// The ground's mesh from straight above round a spot, `reach` cells either way: its edges dark,
/// the water drawn blue, land pale.
fn mesh_picture(g: &Ground, rb: &Ribbons, p: Vec2, reach: f32, path: &str) -> Result<(), String> {
    let n = 800usize;
    let px = |x: f32, z: f32| (((x - p.x + reach) / (2.0 * reach) * n as f32), ((z - p.y + reach) / (2.0 * reach) * n as f32));
    let mut rgb = vec![0u8; n * n * 3];
    for j in 0..n {
        for i in 0..n {
            let (x, z) = (p.x - reach + 2.0 * reach * (i as f32 + 0.5) / n as f32, p.y - reach + 2.0 * reach * (j as f32 + 0.5) / n as f32);
            let w = water_at(g, rb, x, z);
            let c = if w & 4 != 0 { [120, 160, 205] } else if w != 0 { [93, 159, 196] } else { [232, 236, 214] };
            rgb[(j * n + i) * 3..(j * n + i) * 3 + 3].copy_from_slice(&c);
        }
    }
    let mut line = |a: (f32, f32), b: (f32, f32), c: [u8; 3]| {
        let steps = ((b.0 - a.0).abs().max((b.1 - a.1).abs()) as usize).max(1);
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            if x >= 0.0 && y >= 0.0 && (x as usize) < n && (y as usize) < n {
                let k = (y as usize * n + x as usize) * 3;
                rgb[k..k + 3].copy_from_slice(&c);
            }
        }
    };
    let res = crate::world::VRES as f32;
    match &g.one {
        Some(one) => {
            for t in &one.tris {
                let v = t.map(|v| one.verts[v as usize]);
                if v.iter().all(|q| (q.x - p.x).abs() > reach + 0.2 || (q.z - p.y).abs() > reach + 0.2) {
                    continue;
                }
                for e in 0..3 {
                    let (a, b) = (v[e], v[(e + 1) % 3]);
                    line(px(a.x, a.z), px(b.x, b.z), [70, 70, 70]);
                }
            }
        }
        None => {
            let (i0, i1) = (((p.x - reach) * res).floor() as i32, ((p.x + reach) * res).ceil() as i32);
            let (j0, j1) = (((p.y - reach) * res).floor() as i32, ((p.y + reach) * res).ceil() as i32);
            for j in j0..=j1 {
                for i in i0..=i1 {
                    let (x, z) = (i as f32 / res, j as f32 / res);
                    let s = 1.0 / res;
                    line(px(x, z), px(x + s, z), [70, 70, 70]);
                    line(px(x, z), px(x, z + s), [70, 70, 70]);
                    line(px(x + s, z), px(x, z + s), [70, 70, 70]);
                }
            }
        }
    }
    crate::plan::write_picture(path, n, n, &rgb)
}
