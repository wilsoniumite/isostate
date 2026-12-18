//! Land (see `landform.rs` and docs/rules/land.md): the water on the finished land.
//!
//! In order: lakes are scooped where ice would have left them (ribbon lakes in
//! upland valleys, now and then a broad one in a lowland basin); the sea rises a
//! little and drowns the lower valleys into estuaries; the big rivers plane their
//! valley floors flat; rain falls by height and by the side the wind comes from;
//! a monthly water balance turns rain into runoff; runoff gathers down the
//! drainage into a flow for every reach; hollows fill to their spill points and
//! the big ones stay as lakes; and the rivers are traced as lines, the lowland
//! reaches wandering by a model of bank erosion until they loop and cut off.

use crate::landform::{CELL_M, Design, Grid, LandParams, Relief, Routing, hash01, sample};
// The maths of the water and the cells (`landcells`), the pure-Rust `libm`'s
// as all the core's is (`isostate_globe::m`), the same to the bit on every
// system. (From 14 to 15 December 2026 a switch kept the tests' frozen island
// on the system's own maths; since the economy's maths is libm's too, the
// frozen island is the same everywhere as the planet's land is.)
use isostate_globe::m as lm;

/// What a river runs into.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub enum RiverEnd {
    #[default]
    Sea,
    /// A lake, by its place in `lakes`.
    Lake(usize),
    /// A bigger river, by its place in `rivers`.
    River(usize),
    /// Nowhere on the map: on the globe's land only (globeland.rs), a river
    /// that dries away in a closed basin or runs out across the frontier.
    Land,
}

/// A river's course: a line of points from the source down, in cell units (cell
/// (x, y) covers x..x+1 by y..y+1), with what the river is like at each.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize)]
pub struct River {
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    /// Width of the water, metres.
    pub width: Vec<f32>,
    /// Height of the water above the sea, metres; it never rises downstream.
    pub level: Vec<f32>,
    /// Mean flow, cubic metres a second.
    pub flow: Vec<f32>,
    /// The river runs in several threads over gravel here.
    pub braided: Vec<bool>,
    pub end: RiverEnd,
}

/// A cut-off loop of an old course, left as a crescent of still water.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize)]
pub struct Oxbow {
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    pub width: f32,
    pub level: f32,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize)]
pub struct Lake {
    /// Height of the water above the sea, metres.
    pub level: f32,
    pub area_km2: f32,
    /// Greatest depth, metres.
    pub depth: f32,
    /// Its middle, cell units.
    pub x: f32,
    pub y: f32,
    /// Where the water leaves it, cell units.
    pub outlet: (f32, f32),
    /// Mean flow out of it, cubic metres a second.
    pub outflow: f32,
}

/// A fine node's ground by the water: dry, flood plain, or marsh and fen.
pub const WET_DRY: u8 = 0;
pub const WET_PLAIN: u8 = 1;
pub const WET_MARSH: u8 = 2;

/// The land with its water, at the fine grid's scale.
#[derive(Clone, Debug, Default)]
pub struct Water {
    pub k: usize,
    pub w: usize,
    pub h: usize,
    /// Height in metres above the sea (below 0 under it); a lake's bed under a lake.
    pub z: Vec<f64>,
    /// Open sea.
    pub sea: Vec<bool>,
    pub rt: Routing,
    /// 0, or the lake a node lies under plus 1.
    pub lake_id: Vec<u16>,
    pub lakes: Vec<Lake>,
    /// Mean flow through each node, cubic metres a second.
    pub flow: Vec<f64>,
    /// Height of each node above the water it drains to, metres.
    pub hand: Vec<f32>,
    /// `WET_*`.
    pub wet: Vec<u8>,
    /// The river line through each node, or -1.
    pub owner: Vec<i32>,
    pub rivers: Vec<River>,
    pub oxbows: Vec<Oxbow>,
    /// By cell: rain, mm a year, and runoff, mm in each month (`runoff[m * N + c]`).
    pub rain: Vec<f64>,
    pub runoff: Vec<f32>,
    /// How far the sea rose at the end, metres.
    pub drowned: f64,
}

impl Water {
    pub fn grid(&self) -> Grid {
        Grid { w: self.w, h: self.h, k: self.k }
    }
}

/// The points of one river as it is traced and moved: metres, with each point's
/// place along the first tracing so that its level and flow can be looked up.
struct Course {
    p: Vec<(f64, f64)>,
    u: Vec<f64>,
    lev: Vec<f64>,
    q: Vec<f64>,
    sl: Vec<f64>,
    sed: Vec<f64>,
}

fn lerp_at(a: &[f64], u: f64) -> f64 {
    let i = (u as usize).min(a.len() - 1);
    let j = (i + 1).min(a.len() - 1);
    a[i] + (a[j] - a[i]) * (u - i as f64).clamp(0.0, 1.0)
}

impl Course {
    /// Points every `ds` metres along the line, the two ends kept.
    fn resample(&mut self, ds: f64) {
        let n = self.p.len();
        if n < 3 {
            return;
        }
        let (mut p, mut u) = (vec![self.p[0]], vec![self.u[0]]);
        let mut need = ds;
        for i in 1..n {
            let (a, b) = (self.p[i - 1], self.p[i]);
            let seg = lm::hypot(b.0 - a.0, b.1 - a.1);
            let mut at = 0.0;
            while seg - at >= need {
                at += need;
                let t = at / seg;
                p.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
                u.push(self.u[i - 1] + (self.u[i] - self.u[i - 1]) * t);
                need = ds;
            }
            need -= seg - at;
        }
        let last = *p.last().unwrap();
        if lm::hypot(last.0 - self.p[n - 1].0, last.1 - self.p[n - 1].1) < 0.4 * ds && p.len() > 1 {
            p.pop();
            u.pop();
        }
        p.push(self.p[n - 1]);
        u.push(self.u[n - 1]);
        self.p = p;
        self.u = u;
    }

    fn smooth(&mut self, passes: usize) {
        for _ in 0..passes {
            let old = self.p.clone();
            for i in 1..old.len().saturating_sub(1) {
                self.p[i] = (0.25 * old[i - 1].0 + 0.5 * old[i].0 + 0.25 * old[i + 1].0, 0.25 * old[i - 1].1 + 0.5 * old[i].1 + 0.25 * old[i + 1].1);
            }
        }
    }
}

/// Width of a river's water in metres from its mean flow. Wider than the
/// textbook's hydraulic geometry (about 4.5 sqrt Q) by a factor of two and a
/// half, so that a river and its bends can be seen on a map of 2 km cells.
pub fn river_width(q: f64) -> f64 {
    11.0 * q.max(0.0).sqrt()
}

/// How freely a reach of mean flow `q` and fall `sl` can wander: not at all
/// for a stream under 1 cubic metre a second or a fall of 4 in 1,000, freely
/// on the level, and in proportion between.
fn mobile(q: f64, sl: f64) -> f64 {
    if q < 1.0 { 0.0 } else { (1.0 - sl / 0.004).clamp(0.0, 1.0) }
}

/// Meander migration on one course (Howard and Knutson, 1984): each point's bank
/// erodes at a rate set by the curvature there and, more strongly, by the
/// curvature upstream of it, so bends grow, travel downstream, and at last touch
/// and cut themselves off. Steep reaches and small streams are left alone, and a
/// bend cannot climb the valley side: the ground must lie near the water's level.
fn meander(c: &mut Course, g: Grid, z: &[f64], P: &LandParams, ds: f64, oxbows: &mut Vec<Oxbow>) {
    // (with the island's setting `wander` laid on them)
    let steps = P.meander_count();
    let (mut r0, mut w, mut mob, mut fade) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    // the stretch of the course that can move, found again whenever the points are re-laid
    let (mut lo, mut hi, mut fresh) = (0usize, 0usize, true);
    for step in 0..steps {
        let n = c.p.len();
        if n < 8 {
            break;
        }
        if fresh {
            w.clear();
            mob.clear();
            fade.clear();
            (lo, hi) = (n, 0);
            for i in 0..n {
                let (q, sl) = (lerp_at(&c.q, c.u[i]), lerp_at(&c.sl, c.u[i]));
                let wi = river_width(q);
                let m = mobile(q, sl) * ((i.min(n - 1 - i)) as f64 / 4.0).min(1.0);
                if m > 0.0 {
                    lo = lo.min(i);
                    hi = i + 1;
                }
                w.push(wi);
                mob.push(m);
                // the pull of a bend upstream fades over a width and a half
                fade.push(lm::exp(-ds / (1.5 * wi.max(1.0))));
            }
            if hi == 0 {
                return;
            }
            lo = lo.saturating_sub(7).max(1);
            hi = hi.min(n - 1);
            fresh = false;
        }
        r0.clear();
        r0.resize(n, 0.0);
        for i in lo..hi {
            let (a, b) = ((c.p[i].0 - c.p[i - 1].0, c.p[i].1 - c.p[i - 1].1), (c.p[i + 1].0 - c.p[i].0, c.p[i + 1].1 - c.p[i].1));
            let (la, lb) = (lm::hypot(a.0, a.1).max(1.0), lm::hypot(b.0, b.1).max(1.0));
            // curvature times width: how tight the bend is for a river of this size
            r0[i] = (a.0 * b.1 - a.1 * b.0) / (la * lb) / (0.5 * (la + lb)) * w[i];
        }
        let old = c.p.clone();
        for i in lo..hi {
            if mob[i] <= 0.0 {
                continue;
            }
            let (mut acc, mut tot, mut gk) = (0.0, 0.0, 1.0);
            let mut j = i;
            while j > 1 && i - j < 6 {
                j -= 1;
                gk *= fade[i];
                acc += r0[j] * gk;
                tot += gk;
            }
            let r1 = -r0[i] + if tot > 0.0 { 2.5 * acc / tot } else { 0.0 };
            let (tx, ty) = (old[i + 1].0 - old[i - 1].0, old[i + 1].1 - old[i - 1].1);
            let tl = lm::hypot(tx, ty).max(1e-6);
            // a left-hand bend eats into its right bank
            let rate = (0.3 * w[i] * r1 * mob[i]).clamp(-0.3 * ds, 0.3 * ds);
            let cand = (old[i].0 + ty / tl * rate, old[i].1 - tx / tl * rate);
            let bank = sample(z, g, cand.0 / CELL_M, cand.1 / CELL_M) - lerp_at(&c.lev, c.u[i]);
            let room = 1.0 - ((bank - 3.0) / 5.0).clamp(0.0, 1.0);
            c.p[i] = (old[i].0 + (cand.0 - old[i].0) * room, old[i].1 + (cand.1 - old[i].1) * room);
        }
        // a bend may grow longer and wider, but not tighter than `bend_radius` widths
        if P.bend_radius > 0.0 {
            ease_bends(&mut c.p, &w, &mob, lo, hi, P.bend_radius, 1.5 * ds, 1);
        }
        if step % 3 == 2 {
            // necks: two parts of the course that have met
            let mut i = lo.saturating_sub(1);
            while i + 8 < c.p.len() && i < hi {
                let reach = (P.neck * w[i.min(w.len() - 1)]).max(0.9 * ds);
                let mut cut = None;
                // (the squares of the distance and the reach: no root to take, a
                // hundred million times in making the land)
                for j in (i + 6..(i + 130).min(c.p.len())).rev() {
                    let (dx, dy) = (c.p[i].0 - c.p[j].0, c.p[i].1 - c.p[j].1);
                    if dx * dx + dy * dy < reach * reach {
                        cut = Some(j);
                        break;
                    }
                }
                if let Some(j) = cut {
                    // the loops cut off lately are still water; the older ones have silted up
                    if j - i >= 8 && step * 10 >= steps * 6 {
                        oxbows.push(Oxbow {
                            x: c.p[i + 2..j - 1].iter().map(|p| (p.0 / CELL_M) as f32).collect(),
                            y: c.p[i + 2..j - 1].iter().map(|p| (p.1 / CELL_M) as f32).collect(),
                            width: (0.8 * river_width(lerp_at(&c.q, c.u[i]))) as f32,
                            level: lerp_at(&c.lev, c.u[i]) as f32,
                        });
                    }
                    c.p.drain(i + 1..j);
                    c.u.drain(i + 1..j);
                    hi = hi.saturating_sub(j - i - 1);
                }
                i += 1;
            }
            if step % 6 == 5 {
                c.resample(ds);
            }
            fresh = true;
        }
    }
    c.smooth(1);
    if P.bend_radius <= 0.0 {
        return;
    }
    // and last, any bend still too tight is opened out wherever it is, steep
    // reaches and short steps in the fall among them; the points are laid
    // evenly again between rounds, so that a bend is read over the same
    // length all along it and easing one does not crowd its points together
    for _ in 0..40 {
        c.resample(ds);
        let n = c.p.len();
        if n < 3 {
            break;
        }
        let w: Vec<f64> = (0..n).map(|i| river_width(lerp_at(&c.q, c.u[i]))).collect();
        ease_bends(&mut c.p, &w, &vec![1.0; n], 1, n - 1, P.bend_radius, 1.5 * ds, 4);
    }
    c.resample(ds);
}

/// Open out the bends on `p[lo..hi]` tighter than `radius` widths (`w` at
/// each point) where the course can move (`mob`): a point on such a bend is
/// moved half the way to the middle of the chord between the points a width
/// (and at least `span` metres) either side of it along the line, up to
/// `passes` times over. The ends stay put. It is the same reading of a bend
/// as `river_shape` makes.
fn ease_bends(p: &mut [(f64, f64)], w: &[f64], mob: &[f64], lo: usize, hi: usize, radius: f64, span: f64, passes: usize) {
    let n = p.len();
    let hi = hi.min(n.saturating_sub(1)).min(w.len());
    for _ in 0..passes {
        let mut moved = false;
        for i in lo.max(1)..hi {
            if mob[i] <= 0.0 {
                continue;
            }
            // the points exactly a width (or `span`) either side, along the line
            let d = w[i].max(span);
            let (mut a, mut run) = (i, 0.0);
            let mut pa = None;
            while a > 0 {
                let seg = lm::hypot(p[a].0 - p[a - 1].0, p[a].1 - p[a - 1].1);
                if run + seg >= d {
                    let t = (d - run) / seg.max(1e-9);
                    pa = Some((p[a].0 + (p[a - 1].0 - p[a].0) * t, p[a].1 + (p[a - 1].1 - p[a].1) * t));
                    break;
                }
                run += seg;
                a -= 1;
            }
            let (mut b, mut run) = (i, 0.0);
            let mut pb = None;
            while b + 1 < n {
                let seg = lm::hypot(p[b + 1].0 - p[b].0, p[b + 1].1 - p[b].1);
                if run + seg >= d {
                    let t = (d - run) / seg.max(1e-9);
                    pb = Some((p[b].0 + (p[b + 1].0 - p[b].0) * t, p[b].1 + (p[b + 1].1 - p[b].1) * t));
                    break;
                }
                run += seg;
                b += 1;
            }
            let (Some(pa), Some(pb)) = (pa, pb) else { continue };
            let (u, v) = ((p[i].0 - pa.0, p[i].1 - pa.1), (pb.0 - p[i].0, pb.1 - p[i].1));
            let den = lm::hypot(u.0, u.1) * lm::hypot(v.0, v.1) * lm::hypot(pb.0 - pa.0, pb.1 - pa.1);
            let cross = (u.0 * v.1 - u.1 * v.0).abs();
            if den <= 0.0 || cross <= 0.0 {
                continue;
            }
            let r = den / (2.0 * cross);
            if r < radius * w[i] {
                let mid = (0.5 * (pa.0 + pb.0), 0.5 * (pa.1 + pb.1));
                let f = 0.5;
                p[i] = (p[i].0 + (mid.0 - p[i].0) * f, p[i].1 + (mid.1 - p[i].1) * f);
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
}

/// Every node's height above the water it drains to (a lake, the sea, or the
/// first stream of 1.5 cubic metres a second it meets), and its ground by the
/// water: marsh where it is level and within 0.9 m of a lake or the sea, or low
/// by the sea, or on a slack planed floor (`floor`); else flood plain on a
/// planed floor or within 3 m of a stream. Whether the water a node drains to
/// is still is kept as a mark of its own: a stream is a stream however big it
/// is, and the ground beside the largest river is judged as beside any other.
fn wet_ground(g: Grid, z: &[f64], sea: &[bool], rt: &Routing, lake_id: &[u16], flow: &[f64], floor: &[bool]) -> (Vec<f32>, Vec<u8>) {
    let n = g.n();
    let mut hand = vec![0.0f32; n];
    let mut wet = vec![WET_DRY; n];
    let mut level = vec![0.0f64; n];
    // the water this node drains to is still: a lake or the sea
    let mut still = vec![false; n];
    for &c in &rt.order {
        let c = c as usize;
        let r = rt.rcv[c] as usize;
        // (r == c: on the globe, water that goes no further on the map, read as a stream's)
        if lake_id[c] > 0 || flow[c] >= 1.5 || r == c {
            level[c] = rt.fill[c];
            still[c] = lake_id[c] > 0;
        } else if sea[r] {
            level[c] = 0.0;
            still[c] = true;
        } else {
            level[c] = level[r];
            still[c] = still[r];
        }
        hand[c] = (z[c] - level[c]).max(0.0) as f32;
        if lake_id[c] > 0 {
            continue;
        }
        let slope = (rt.fill[c] - if sea[r] { 0.0 } else { rt.fill[r] }) / g.step_m(c, r);
        if hand[c] <= 0.9 && slope <= 0.002 && (z[c] < 6.0 || still[c] || (floor[c] && slope < 0.0004)) {
            wet[c] = WET_MARSH;
        } else if floor[c] || (hand[c] <= 3.0 && !still[c]) {
            wet[c] = WET_PLAIN;
        }
    }
    (hand, wet)
}

/// The second half of `make_water`, which the globe's land (globeland.rs)
/// calls too on water routed by the planet: every node's height above the
/// water it drains to and its ground by the water (`wet_ground`); the rivers
/// traced as lines from `stream_flow`, smoothed, wobbled, meandered and eased,
/// with their oxbows; and the ground under each new course cut down to its
/// water. `wt` holds the ground, the sea, the routing, the lakes and the flow;
/// this fills `hand`, `wet`, `owner`, `rivers` and `oxbows` and cuts `z`.
/// `lake_level` is each lake's level and `floor` the planed valley floors.
///
/// On the globe a land node whose water goes no further on the map (a closed
/// lake or basin, or the frontier, where it leaves the map) drains to itself
/// (`rt.rcv[c] == c`), and a river that ends there ends `RiverEnd::Land`. On
/// the island every land node drains to a lower one, so the island is as it
/// was to the bit.
pub fn draw_water(d: &Design, P: &LandParams, relief: &Relief, wt: &mut Water, lake_level: &[f64], floor: &[bool]) {
    let g = wt.grid();
    let n = g.n();
    let (z, sea, rt, lake_id, flow) = (&mut wt.z, &wt.sea, &wt.rt, &wt.lake_id, &wt.flow);

    // height above the water each node drains to; flood plain and marsh
    let (hand, wet) = wet_ground(g, z, sea, rt, lake_id, flow, floor);

    // the rivers as lines
    let is_river = |c: usize| !sea[c] && lake_id[c] == 0 && flow[c] >= P.stream_flow;
    let mut main_up = vec![u32::MAX; n];
    for &c in &rt.order {
        let c = c as usize;
        let r = rt.rcv[c] as usize;
        if r != c && is_river(c) && is_river(r) && (main_up[r] == u32::MAX || flow[c] > flow[main_up[r] as usize]) {
            main_up[r] = c as u32;
        }
    }
    let mut owner = vec![-1i32; n];
    let mut traced: Vec<(Vec<usize>, RiverEnd, usize)> = Vec::new(); // nodes, end, the node it ends on
    for &c in rt.order.iter().rev() {
        let c = c as usize;
        if !is_river(c) || main_up[c] != u32::MAX {
            continue;
        }
        let id = traced.len() as i32;
        let mut nodes = vec![c];
        let mut cur = c;
        owner[c] = id;
        let (end, on) = loop {
            let r = rt.rcv[cur] as usize;
            if r == cur {
                // the globe's: its water goes no further on the map
                break (RiverEnd::Land, r);
            }
            if sea[r] {
                break (RiverEnd::Sea, r);
            }
            if lake_id[r] > 0 {
                break (RiverEnd::Lake(lake_id[r] as usize - 1), r);
            }
            if main_up[r] as usize != cur {
                break (RiverEnd::River(usize::MAX), r);
            }
            nodes.push(r);
            owner[r] = id;
            cur = r;
        };
        traced.push((nodes, end, on));
    }
    for t in traced.iter_mut() {
        if let RiverEnd::River(_) = t.1 {
            t.1 = RiverEnd::River(owner[t.2] as usize);
        }
    }
    // the biggest first, so that a tributary can be led to where its river now runs
    let mut by_size: Vec<usize> = (0..traced.len()).collect();
    by_size.sort_by(|&a, &b| {
        let (qa, qb) = (flow[*traced[a].0.last().unwrap()], flow[*traced[b].0.last().unwrap()]);
        qb.total_cmp(&qa).then(a.cmp(&b))
    });
    let mut rivers: Vec<River> = vec![River::default(); traced.len()];
    let mut done: Vec<Vec<(f64, f64)>> = vec![Vec::new(); traced.len()];
    let mut oxbows: Vec<Oxbow> = Vec::new();
    let metres = |c: usize| {
        let (x, y) = g.xy(c);
        (x * CELL_M, y * CELL_M)
    };
    for &id in &by_size {
        let (nodes, end, on) = &traced[id];
        let m = nodes.len();
        let mut c = Course { p: Vec::new(), u: Vec::new(), lev: Vec::new(), q: Vec::new(), sl: Vec::new(), sed: Vec::new() };
        for (k, &nd) in nodes.iter().enumerate() {
            c.p.push(metres(nd));
            c.u.push(k as f64);
            c.lev.push(rt.fill[nd]);
            c.q.push(flow[nd]);
            c.sed.push(relief.sed[nd]);
        }
        // the last point: the sea or lake it enters, or the bigger river where that now runs
        let mut last = metres(*on);
        let mut last_lev = match end {
            RiverEnd::Sea => 0.0,
            _ => rt.fill[*on].min(c.lev[m - 1]),
        };
        if let RiverEnd::River(main) = end {
            let line = &done[*main];
            if let Some(best) = line.iter().min_by(|a, b| lm::hypot(a.0 - last.0, a.1 - last.1).total_cmp(&lm::hypot(b.0 - last.0, b.1 - last.1))) {
                last = *best;
            }
        }
        last_lev = last_lev.min(c.lev[m - 1]);
        c.p.push(last);
        c.u.push(m as f64);
        c.lev.push(last_lev);
        c.q.push(flow[nodes[m - 1]]);
        c.sed.push(relief.sed[nodes[m - 1]]);
        // the fall of each reach, taken over a few nodes
        for k in 0..=m {
            let (a, b) = (k.saturating_sub(2), (k + 2).min(m));
            let mut len = 0.0;
            for j in a..b {
                len += lm::hypot(c.p[j + 1].0 - c.p[j].0, c.p[j + 1].1 - c.p[j].1);
            }
            c.sl.push(if len > 0.0 { (c.lev[a] - c.lev[b]) / len } else { 0.0 });
        }
        let mut widths: Vec<f64> = c.q.iter().map(|&q| river_width(q)).collect();
        widths.sort_by(|a, b| a.total_cmp(b));
        let ds = (1.25 * widths[widths.len() / 2]).clamp(40.0, 200.0);
        c.smooth(3);
        c.resample(ds);
        // no bank is quite straight: a wobble of a fraction of the width for the bends to grow from
        for i in 1..c.p.len().saturating_sub(1) {
            let (tx, ty) = (c.p[i + 1].0 - c.p[i - 1].0, c.p[i + 1].1 - c.p[i - 1].1);
            let tl = lm::hypot(tx, ty).max(1e-6);
            let wob = 0.3 * river_width(lerp_at(&c.q, c.u[i])) * (hash01(i as i64, id as i64, d.seeds[1] ^ 0x3EA) - 0.5);
            c.p[i] = (c.p[i].0 - ty / tl * wob, c.p[i].1 + tx / tl * wob);
        }
        meander(&mut c, g, &z, P, ds, &mut oxbows);
        let r = &mut rivers[id];
        r.end = *end;
        for i in 0..c.p.len() {
            let (q, sl, lev) = (lerp_at(&c.q, c.u[i]), lerp_at(&c.sl, c.u[i]), lerp_at(&c.lev, c.u[i]));
            // gravel, a slope a river of this size cannot hold to one channel on (Leopold and Wolman)
            let braided = q >= 1.5 && lerp_at(&c.sed, c.u[i]) > 1.5 && sl > 0.0044 * lm::powf(q, -0.44);
            r.x.push((c.p[i].0 / CELL_M) as f32);
            r.y.push((c.p[i].1 / CELL_M) as f32);
            r.width.push((river_width(q) * if braided { 2.2 } else { 1.0 }) as f32);
            r.level.push(lev as f32);
            r.flow.push(q as f32);
            r.braided.push(braided);
        }
        done[id] = c.p;
    }
    // the ground under a river's new course is cut down to its water, but not
    // a lake's shore below the lake's water: a course smoothed round the corner
    // by an outlet would cut a second, lower lip beside it
    let off = g.offsets();
    for r in &rivers {
        for i in 0..r.x.len() {
            let (fi, fj) = ((r.x[i] as f64 * g.k as f64) as usize, (r.y[i] as f64 * g.k as f64) as usize);
            if fi < g.w && fj < g.h {
                let c = fj * g.w + fi;
                if !sea[c] && lake_id[c] == 0 && z[c] > r.level[i] as f64 {
                    // (a node on the map's edge, which only the globe's land has, reads no shore)
                    let rim = fi == 0 || fj == 0 || fi + 1 == g.w || fj + 1 == g.h;
                    let shore = if rim { f64::NEG_INFINITY } else { off.iter().map(|&o| lake_id[(c as isize + o) as usize]).filter(|&id| id > 0).map(|id| lake_level[id as usize - 1]).fold(f64::NEG_INFINITY, f64::max) };
                    z[c] = z[c].min((r.level[i] as f64).max(shore));
                }
            }
        }
    }
    (wt.hand, wt.wet, wt.owner, wt.rivers, wt.oxbows) = (hand, wet, owner, rivers, oxbows);
}

/// The shape of a river's bends, for measuring: what `river_shape` finds on the
/// stretches of a line it is asked about, added up over as many lines as are
/// given it. Every length is in widths of the river where it is measured.
#[derive(Clone, Debug, Default)]
pub struct Shape {
    /// Length along the channel, and along the valley (the sum of straight
    /// chords over pieces of the channel 30 widths long).
    pub channel: f64,
    pub valley: f64,
    /// Each bend between two inflections: its tightest radius of curvature,
    /// and where that is.
    pub radius: Vec<f64>,
    pub apex: Vec<(f64, f64)>,
    /// Each pair of bends: the straight distance from the first's start to the second's end.
    pub wavelength: Vec<f64>,
    /// Places where the channel comes back within two widths of itself after
    /// running at least eight widths away: loops near cutting themselves off.
    pub necks: usize,
}

impl Shape {
    pub fn sinuosity(&self) -> f64 {
        if self.valley > 0.0 { self.channel / self.valley } else { 0.0 }
    }

    pub fn add(&mut self, o: &Shape) {
        self.channel += o.channel;
        self.valley += o.valley;
        self.radius.extend_from_slice(&o.radius);
        self.apex.extend_from_slice(&o.apex);
        self.wavelength.extend_from_slice(&o.wavelength);
        self.necks += o.necks;
    }
}

/// Measure the bends of one line (`pts` and `width` in the same units, a
/// river's points from the source down) over the stretches where `keep` is
/// true. Curvature is read through three points a width apart along the
/// channel (a segment and a half of the line, where its points lie further
/// apart than a width), so a wiggle smaller than the river is not a bend; a
/// bend begins where the curvature changes side and grows to a radius of 25
/// widths or less.
pub fn river_shape(pts: &[(f64, f64)], width: &[f64], keep: &[bool]) -> Shape {
    let mut out = Shape::default();
    let n = pts.len();
    let mut i = 0;
    while i < n {
        if !keep[i] {
            i += 1;
            continue;
        }
        let a = i;
        while i < n && keep[i] {
            i += 1;
        }
        if i - a >= 3 {
            out.add(&stretch_shape(&pts[a..i], &width[a..i]));
        }
    }
    out
}

fn stretch_shape(pts: &[(f64, f64)], width: &[f64]) -> Shape {
    let mut s = Shape::default();
    // the stretch resampled every quarter of its narrowest width
    let wmin = width.iter().cloned().fold(f64::INFINITY, f64::min).max(1e-9);
    let h = 0.25 * wmin;
    let (mut p, mut w) = (vec![pts[0]], vec![width[0]]);
    let mut need = h;
    for k in 1..pts.len() {
        let (a, b) = (pts[k - 1], pts[k]);
        let seg = lm::hypot(b.0 - a.0, b.1 - a.1);
        let mut at = 0.0;
        while seg - at >= need {
            at += need;
            let t = at / seg;
            p.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
            w.push(width[k - 1] + (width[k] - width[k - 1]) * t);
            need = h;
        }
        need -= seg - at;
    }
    let m = p.len();
    let wmean = w.iter().sum::<f64>() / m as f64;
    if (m as f64) * h < 4.0 * wmean {
        return s;
    }
    // sinuosity: channel over chords, pieces of 30 widths (a last piece under 10 left out)
    let mut start = 0;
    let mut run = 0.0;
    for k in 1..m {
        run += h / w[k];
        if run >= 30.0 || k == m - 1 {
            if run >= 10.0 {
                let chord = lm::hypot(p[k].0 - p[start].0, p[k].1 - p[start].1);
                let wm = w[start..=k].iter().sum::<f64>() / (k - start + 1) as f64;
                s.channel += run;
                s.valley += chord / wm;
            }
            start = k;
            run = 0.0;
        }
    }
    // signed curvature times width, through points a width either side, or a
    // segment and a half of the line where its points lie further apart than
    // that (a corner of the line is not a bend)
    let mut segs: Vec<f64> = pts.windows(2).map(|q| lm::hypot(q[1].0 - q[0].0, q[1].1 - q[0].1)).collect();
    segs.sort_by(|a, b| a.total_cmp(b));
    let seg = segs[segs.len() / 2];
    let mut kw = vec![0.0f64; m];
    for k in 0..m {
        let off = ((w[k].max(1.5 * seg) / h).round() as usize).max(1);
        if k < off || k + off >= m {
            continue;
        }
        let (a, b, c) = (p[k - off], p[k], p[k + off]);
        let (ux, uy, vx, vy) = (b.0 - a.0, b.1 - a.1, c.0 - b.0, c.1 - b.1);
        let (la, lb, lc) = (lm::hypot(ux, uy), lm::hypot(vx, vy), lm::hypot(c.0 - a.0, c.1 - a.1));
        if la * lb * lc > 0.0 {
            kw[k] = 2.0 * (ux * vy - uy * vx) / (la * lb * lc) * w[k];
        }
    }
    // bends: a change of side counts once the new side's curvature reaches 1/25
    let mut infl: Vec<usize> = Vec::new();
    let (mut side, mut zero) = (0.0f64, 0usize);
    for k in 1..m {
        if kw[k] * kw[k - 1] <= 0.0 {
            zero = k;
        }
        if kw[k].abs() >= 0.04 && kw[k].signum() != side {
            if side != 0.0 {
                infl.push(zero);
            }
            side = kw[k].signum();
        }
    }
    for j in 1..infl.len() {
        let at = (infl[j - 1]..infl[j]).max_by(|&a, &b| kw[a].abs().total_cmp(&kw[b].abs())).unwrap_or(infl[j]);
        s.radius.push(1.0 / kw[at].abs().max(1e-9));
        s.apex.push(p[at]);
        if j >= 2 {
            let (a, b) = (p[infl[j - 2]], p[infl[j]]);
            let wm = w[infl[j - 2]..=infl[j]].iter().sum::<f64>() / (infl[j] - infl[j - 2] + 1) as f64;
            s.wavelength.push(lm::hypot(b.0 - a.0, b.1 - a.1) / wm);
        }
    }
    // necks: a point that has run 8 widths or more along the channel and is back within 2 of an earlier one
    let mut along = vec![0.0f64; m];
    for k in 1..m {
        along[k] = along[k - 1] + h / w[k];
    }
    let mut k = 0;
    while k < m {
        let mut found = None;
        for j in (k + 1)..m {
            if along[j] - along[k] < 8.0 {
                continue;
            }
            if along[j] - along[k] > 200.0 {
                break;
            }
            if lm::hypot(p[j].0 - p[k].0, p[j].1 - p[k].1) < 2.0 * w[k] {
                found = Some(j);
                break;
            }
        }
        match found {
            Some(j) => {
                s.necks += 1;
                k = j;
            }
            None => k += 1,
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A valley on a 16 by 16 grid of nodes (four cells by four), two nodes of
    /// sea all round: a stream down column 8 falling `fall` metres a node to the
    /// sea at the bottom, its banks rising `side` metres a node either side of
    /// it, the whole of it 10 m and more above the sea. A bank node drains on
    /// the diagonal to the stream one node down where `side` lies between 0.41
    /// and 2.41 times `fall`.
    fn valley(fall: f64, side: f64) -> (Grid, Vec<f64>, Vec<bool>, Routing) {
        let g = Grid { w: 16, h: 16, k: 4 };
        let sea: Vec<bool> = (0..g.n()).map(|c| c % g.w < 2 || c / g.w < 2 || c % g.w > 13 || c / g.w > 13).collect();
        let z: Vec<f64> = (0..g.n())
            .map(|c| {
                let (x, y) = ((c % g.w) as f64, (c / g.w) as f64);
                if sea[c] { -5.0 } else { 10.0 + fall * (13.0 - y) + side * (x - 8.0).abs() }
            })
            .collect();
        let rt = Routing::steepest(g, &z, &sea);
        (g, z, sea, rt)
    }

    /// A flow of `q` down the valley's stream and a trickle everywhere else.
    fn stream(g: Grid, q: f64) -> Vec<f64> {
        (0..g.n()).map(|c| if c % g.w == 8 { q } else { 0.1 }).collect()
    }

    #[test]
    fn a_big_river_s_banks_are_judged_as_a_small_one_s() {
        // a bank node 0.65 m above the stream it drains to, nearly level, 10 m
        // and more above the sea: flood plain by a stream, and marsh only by a
        // lake or the sea. A stream of 150 cubic metres a second is still a
        // stream (the rule once marked "a lake or the sea" by a flow of 99).
        let (g, z, sea, rt) = valley(0.25, 0.4);
        let (lake, floor) = (vec![0u16; g.n()], vec![false; g.n()]);
        let bank = 5 * g.w + 7;
        assert_eq!(rt.rcv[bank] as usize, 6 * g.w + 8, "the bank drains on the diagonal to the stream");
        let (hand, small) = wet_ground(g, &z, &sea, &rt, &lake, &stream(g, 50.0), &floor);
        assert!((hand[bank] - 0.65).abs() < 1e-4, "the bank stands {} m above its stream", hand[bank]);
        assert_eq!(small[bank], WET_PLAIN);
        let (_, big) = wet_ground(g, &z, &sea, &rt, &lake, &stream(g, 150.0), &floor);
        assert_eq!(big, small, "a river of 150 cubic metres a second makes marsh where one of 50 makes flood plain");
    }

    #[test]
    fn a_fall_on_the_diagonal_is_read_over_the_diagonal() {
        let g = Grid { w: 16, h: 16, k: 4 };
        assert_eq!(g.step_m(17, 18), 500.0);
        assert_eq!(g.step_m(17, 33), 500.0);
        assert!((g.step_m(17, 34) - 500.0 * std::f64::consts::SQRT_2).abs() < 1e-9);
        // a planed floor 0.25 m above its stream, draining to it on the
        // diagonal: 0.25 m over 707 m is a fall of 3.5 in 10,000, slack enough
        // for a fen (less than 4); read over 500 m it was 5, and flood plain
        let (g, z, sea, rt) = valley(0.1, 0.15);
        let bank = 5 * g.w + 7;
        assert_eq!(rt.rcv[bank] as usize, 6 * g.w + 8, "the bank drains on the diagonal to the stream");
        let mut floor = vec![false; g.n()];
        floor[bank] = true;
        let (hand, wet) = wet_ground(g, &z, &sea, &rt, &vec![0u16; g.n()], &stream(g, 50.0), &floor);
        assert!((hand[bank] - 0.25).abs() < 1e-4, "the bank stands {} m above its stream", hand[bank]);
        assert_eq!(wet[bank], WET_MARSH);
    }
}

// kept in a saved game (state_file.rs)
crate::state_file::keep_variants!(RiverEnd { Sea, Lake(i), River(i), Land });
