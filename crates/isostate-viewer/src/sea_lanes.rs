//! The sea lanes of the Traffic map view, drawn as ships sail them.
//!
//! The simulation carries goods by sea from square to square of its water
//! grid, one of eight directions a step (the core's far.rs and traffic.rs),
//! and the record keeps what crossed each link between two squares. Drawn
//! link by link, a sound full of shipping is a lattice: straight lines along
//! the grid's eight directions, crossing one another, with a comb of short
//! feeders off every shore. The core keeps its grid, which is right for what
//! it works out; the view draws what a sailor would see (Stella's rule of 10
//! December 2026: the core runs the real thing and the viewer shows it so
//! that it reads). Nothing here changes what was carried.
//!
//! From the year's links at sea, as the record has them:
//!
//! 1. **The landings.** A short lane from a shore (at most `REACH` steps,
//!    straight on through crossings with lanes as light as itself) that joins
//!    a lane at least `FEEDER` times heavier (a landing of a few tonnes going
//!    out to the trunk) is drawn as a spur, `SPUR` long, pointing the way its
//!    goods go. The lightest go first, so that a trunk is what is left. Its
//!    tonnes are still in the trunk's width from where it joined.
//!
//!    **The threads.** A lane between two meeting places at sea lighter than a
//!    `THREAD`th of the heaviest lane at both its ends (a few tonnes crossing
//!    the trunks on the grid's diagonals, a hatching over a busy sound) is
//!    folded away, as the faintest ways have never been drawn. On planet 12 in
//!    1900 they held 0.27 per cent of the tonne-squares sailed.
//! 2. **The courses.** What is left is cut into courses between knots: the
//!    ports and landings, where the sea meets the land or a river, and the
//!    places where three or more courses meet. Each course is pulled tight
//!    over the water (the straightest line that keeps `OFFING` off the shore
//!    where the water is that wide, and never less water than the core's
//!    own path had), as a string pulled between two pins.
//! 3. **The meeting places.** Where courses meet, the meeting place moves to
//!    where the least tonne-squares are sailed (the weighted point of
//!    Fermat and Weber, found by Weiszfeld's steps), staying in the water:
//!    lanes gather where the traffic does, and two lanes that cross keep
//!    their crossing. Steps 2 and 3 are taken in turn `ROUNDS` times.
//! 4. **The curve.** Each course is rounded by cutting its corners
//!    (Chaikin's way, three times), as far as it stays `OFFING_ROUND` off
//!    the shore. A length that still crosses dry land (the core's step across
//!    a corner of the shore as it is drawn) goes round it by the water
//!    (`detour`), where there is water round it.
//!
//! Courses that shared water in the core share a course here, so the busiest
//! stand out by their width as before. Every point of a lane but those
//! within `LANDING` of its landing ashore is in water (`Clear`), so no lane
//! crosses land or a bar the core does not cross.

use bevy::math::Vec2;

/// How far off the shore a course is kept where the water is that wide, in squares.
pub const OFFING: f32 = 0.6;
/// How near the shore a rounded course may come, in squares.
const OFFING_ROUND: f32 = 0.3;
/// The least water under any point of a lane away from its landing, in squares.
const WET: f32 = 0.05;
/// How far from a landing ashore a lane may cross the shore, in squares: from the
/// landing's own square out to the water.
pub const LANDING: f32 = 0.9;
/// A lane off a shore joining one at least this many times heavier is a landing's spur.
const FEEDER: f32 = 2.0;
/// The most steps between squares a landing's way out to a heavier lane may take and still
/// be drawn as a spur: further, it is a coasting lane of its own and is drawn whole.
const REACH: usize = 8;
/// A lane between two meeting places at sea this many times lighter than the heaviest at
/// both its ends is a thread, folded away.
const THREAD: f32 = 10.0;
/// How long a spur is drawn, in squares.
pub const SPUR: f32 = 1.1;
/// How often along a segment the water is looked at, in squares.
const LOOK: f32 = 0.12;
/// How many times the courses are pulled tight and their meeting places moved.
const ROUNDS: usize = 10;
/// The spacing of the water's distance from the shore (`Clear`), in squares.
pub const CLEAR_STEP: f32 = 0.25;

/// How far each spot of the map is from dry land, in squares (less than nought on land):
/// sampled every `CLEAR_STEP` and read between the samples.
pub struct Clear {
    x0: f32,
    z0: f32,
    step: f32,
    nx: usize,
    nz: usize,
    d: Vec<f32>,
}

impl Clear {
    /// The distance from the land over the box `lo` to `hi`, from whether each spot is water.
    /// Spots outside the box read as far out at sea.
    pub fn new(lo: Vec2, hi: Vec2, step: f32, wet: impl Fn(f32, f32) -> bool) -> Clear {
        let nx = (((hi.x - lo.x) / step).ceil() as usize + 1).max(2);
        let nz = (((hi.y - lo.y) / step).ceil() as usize + 1).max(2);
        const FAR: f32 = 1e9;
        let mut d: Vec<f32> = Vec::with_capacity(nx * nz);
        for j in 0..nz {
            for i in 0..nx {
                d.push(if wet(lo.x + i as f32 * step, lo.y + j as f32 * step) { FAR } else { 0.0 });
            }
        }
        // two sweeps of the chamfer distance (1 and the root of two), in samples
        let r2 = std::f32::consts::SQRT_2;
        let fwd: [(isize, isize, f32); 4] = [(-1, -1, r2), (0, -1, 1.0), (1, -1, r2), (-1, 0, 1.0)];
        let bwd: [(isize, isize, f32); 4] = [(1, 1, r2), (0, 1, 1.0), (-1, 1, r2), (1, 0, 1.0)];
        let sweep = |d: &mut Vec<f32>, j: usize, i: usize, by: &[(isize, isize, f32); 4]| {
            let k = j * nx + i;
            for &(di, dj, w) in by {
                let (a, b) = (i as isize + di, j as isize + dj);
                if a >= 0 && b >= 0 && (a as usize) < nx && (b as usize) < nz {
                    let v = d[b as usize * nx + a as usize] + w;
                    if v < d[k] {
                        d[k] = v;
                    }
                }
            }
        };
        for j in 0..nz {
            for i in 0..nx {
                sweep(&mut d, j, i, &fwd);
            }
        }
        for j in (0..nz).rev() {
            for i in (0..nx).rev() {
                sweep(&mut d, j, i, &bwd);
            }
        }
        // (a box with no land at all is far out at sea everywhere)
        // the shore lies half a sample from the last dry one: read it so, in squares
        for v in d.iter_mut() {
            *v = if *v >= FAR { FAR } else { (*v - 0.5) * step };
        }
        Clear { x0: lo.x, z0: lo.y, step, nx, nz, d }
    }

    /// How far `p` is from dry land, in squares; less than nought on land.
    pub fn at(&self, p: Vec2) -> f32 {
        let fx = (p.x - self.x0) / self.step;
        let fz = (p.y - self.z0) / self.step;
        if fx < 0.0 || fz < 0.0 || fx > (self.nx - 1) as f32 || fz > (self.nz - 1) as f32 {
            return 1e9;
        }
        let (i, j) = ((fx as usize).min(self.nx - 2), (fz as usize).min(self.nz - 2));
        let (tx, tz) = (fx - i as f32, fz - j as f32);
        let k = j * self.nx + i;
        let d = &self.d;
        (d[k] * (1.0 - tx) + d[k + 1] * tx) * (1.0 - tz) + (d[k + self.nx] * (1.0 - tx) + d[k + self.nx + 1] * tx) * tz
    }
}

/// A square the year's sea traffic touches.
#[derive(Clone, Copy, Debug)]
pub struct Node {
    /// the square, as (column, row)
    pub sq: (i32, i32),
    /// where its lanes meet, in squares
    pub at: Vec2,
    /// whether a lane must end here: the sea meets the land or a river here
    pub pinned: bool,
    /// whether it is a square of land (a landing or a harbour), from which a lane may cross the shore
    pub land: bool,
}

/// A link between two squares the year's ships crossed, and the weight they carried over it.
#[derive(Clone, Copy, Debug)]
pub struct Link {
    pub a: usize,
    pub b: usize,
    pub w: f32,
}

/// A lane as it is drawn: its course, and the weight carried over each length of it
/// (`w[i]` from `pts[i]` to `pts[i + 1]`).
#[derive(Clone, Debug)]
pub struct Lane {
    pub pts: Vec<Vec2>,
    pub w: Vec<f32>,
    /// a landing's spur rather than a course (drawn alike; told apart by the tests)
    #[allow(dead_code)]
    pub spur: bool,
}

/// The lanes the year's links at sea are drawn as (see the module's head), and the share of
/// the weight carried times the squares sailed that is in the threads folded away.
pub fn lanes(nodes: &[Node], links: &[Link], clear: &Clear) -> (Vec<Lane>, f32) {
    let n = nodes.len();
    let mut adj: Vec<Vec<(usize, usize)>> = vec![Vec::new(); n];
    for (l, k) in links.iter().enumerate() {
        if k.a != k.b && k.a < n && k.b < n {
            adj[k.a].push((k.b, l));
            adj[k.b].push((k.a, l));
        }
    }
    // the weight left on each link as the landings are taken off it; a link with none is gone
    let mut wt: Vec<f32> = links.iter().map(|k| if k.a != k.b && k.a < n && k.b < n { k.w } else { 0.0 }).collect();
    let pinned: Vec<bool> = (0..n).map(|i| nodes[i].pinned || adj[i].len() == 1).collect();
    let deg = |wt: &[f32], i: usize| adj[i].iter().filter(|&&(_, l)| wt[l] > 0.0).count();
    let knot = |wt: &[f32], i: usize| pinned[i] || deg(wt, i) != 2;
    let other = |l: usize, i: usize| if links[l].a == i { links[l].b } else { links[l].a };
    // from `start` out along `first`, to the next knot: the squares (with both ends) and the links
    let walk = |wt: &[f32], start: usize, first: usize| -> (Vec<usize>, Vec<usize>) {
        let (mut sq, mut ls) = (vec![start], vec![first]);
        let (mut at, mut by) = (start, first);
        loop {
            let next = other(by, at);
            sq.push(next);
            if next == start || knot(wt, next) {
                break;
            }
            let Some(&(_, l)) = adj[next].iter().find(|&&(_, l)| wt[l] > 0.0 && l != by) else { break };
            ls.push(l);
            (at, by) = (next, l);
        }
        (sq, ls)
    };
    // A landing's way out from `t` (a square with one lane), if it is a feeder: on through
    // bends, and straight on through crossings with lanes as light as itself, to where it
    // meets a lane `FEEDER` times its weight within `REACH` steps, or `THREAD` times its
    // weight however far. Its weight, squares and links.
    let feeder = |wt: &[f32], t: usize| -> Option<(f32, Vec<usize>, Vec<usize>)> {
        let &(_, l0) = adj[t].iter().find(|&&(_, l)| wt[l] > 0.0)?;
        let w = wt[l0];
        let (mut sq, mut ls) = (vec![t], vec![l0]);
        let (mut at, mut by) = (t, l0);
        for _ in 0..n {
            let next = other(by, at);
            sq.push(next);
            if next == t || pinned[next] {
                return None;
            }
            let ways: Vec<(usize, usize)> = adj[next].iter().copied().filter(|&(_, l)| wt[l] > 0.0 && l != by).collect();
            let most = ways.iter().map(|&(_, l)| wt[l]).fold(0.0, f32::max);
            if ways.is_empty() {
                return None;
            }
            if most >= THREAD * w || (most >= FEEDER * w && ls.len() <= REACH) {
                return Some((w, sq, ls));
            }
            if most >= FEEDER * w {
                // (a coasting lane of its own, joining the trunk far from its landing)
                return None;
            }
            // (a bend, or straight on through a crossing of light lanes)
            let d = (nodes[next].sq.0 - nodes[at].sq.0, nodes[next].sq.1 - nodes[at].sq.1);
            let on = if ways.len() == 1 { Some(ways[0].1) } else { ways.iter().find(|&&(m, _)| (nodes[m].sq.0 - nodes[next].sq.0, nodes[m].sq.1 - nodes[next].sq.1) == d).map(|&(_, l)| l) };
            let l = on?;
            ls.push(l);
            (at, by) = (next, l);
        }
        None
    };

    // 1. the landings: the lightest lanes off a shore into a heavier one become spurs
    let mut out: Vec<Lane> = Vec::new();
    loop {
        let mut firsts: Vec<(f32, usize)> = (0..n).filter(|&t| pinned[t] && deg(&wt, t) == 1).filter_map(|t| feeder(&wt, t).map(|f| (f.0, t))).collect();
        firsts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let mut pruned = false;
        for (_, t) in firsts {
            // (looked at again: an earlier one may have changed its way)
            if deg(&wt, t) != 1 {
                continue;
            }
            let Some((w, sq, ls)) = feeder(&wt, t) else { continue };
            for &l in &ls {
                wt[l] -= w;
                // (the record's weights are rounded to a byte: what is nearly nothing is nothing)
                if wt[l] < 0.35 * w {
                    wt[l] = 0.0;
                }
            }
            pruned = true;
            let pts: Vec<Vec2> = sq.iter().map(|&i| nodes[i].at).collect();
            let spur = spur_of(&pts, nodes[sq[0]].land, clear);
            if spur.len() >= 2 {
                out.push(Lane { w: vec![w; spur.len() - 1], pts: spur, spur: true });
            }
        }
        if !pruned {
            break;
        }
    }

    // 1b. the threads: a lane between two meeting places at sea lighter than a `THREAD`th of
    // the heaviest lane at either end (a few tonnes crossing the trunks on the grid's
    // diagonals) is folded away, lightest first, as the faintest ways are not drawn at all
    let mut folded = 0.0f32;
    loop {
        let mut threads: Vec<(f32, Vec<usize>)> = Vec::new();
        for j in 0..n {
            if pinned[j] || deg(&wt, j) < 3 {
                continue;
            }
            for &(_, l) in &adj[j] {
                if wt[l] <= 0.0 {
                    continue;
                }
                let (sq, ls) = walk(&wt, j, l);
                let e = *sq.last().unwrap_or(&j);
                // (each thread once, from its lower end)
                if e <= j || pinned[e] || deg(&wt, e) < 3 {
                    continue;
                }
                let w = ls.iter().map(|&l| wt[l]).fold(0.0, f32::max);
                let most = |i: usize, by: usize| adj[i].iter().filter(|&&(_, m)| m != by && wt[m] > 0.0).map(|&(_, m)| wt[m]).fold(0.0, f32::max);
                if w * THREAD < most(j, ls[0]).min(most(e, *ls.last().unwrap_or(&l))) {
                    threads.push((w, ls));
                }
            }
        }
        if threads.is_empty() {
            break;
        }
        threads.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1[0].cmp(&b.1[0])));
        // (lightest first; a thread whose meeting places another folded this round touched
        // waits for the next, when they are looked at again)
        let mut touched = vec![false; n];
        for (_, ls) in threads {
            let ends: Vec<usize> = ls.iter().flat_map(|&l| [links[l].a, links[l].b]).collect();
            if ends.iter().any(|&i| touched[i]) {
                continue;
            }
            for &l in &ls {
                folded += wt[l] * (nodes[links[l].a].at - nodes[links[l].b].at).length();
                wt[l] = 0.0;
            }
            ends.iter().for_each(|&i| touched[i] = true);
        }
    }

    // 2. the courses between knots
    struct Course {
        sq: Vec<usize>,
        w: Vec<f32>,
        pts: Vec<Vec2>,
    }
    let mut seen = vec![false; links.len()];
    let mut courses: Vec<Course> = Vec::new();
    let mut is_knot: Vec<bool> = (0..n).map(|i| knot(&wt, i)).collect();
    let add = |start: usize, seen: &mut Vec<bool>, courses: &mut Vec<Course>| {
        for &(_, l) in &adj[start] {
            if wt[l] <= 0.0 || seen[l] {
                continue;
            }
            let (sq, ls) = walk(&wt, start, l);
            ls.iter().for_each(|&l| seen[l] = true);
            courses.push(Course { w: ls.iter().map(|&l| wt[l]).collect(), pts: Vec::new(), sq });
        }
    };
    for i in 0..n {
        if is_knot[i] {
            add(i, &mut seen, &mut courses);
        }
    }
    // (a ring with no knot on it: one of its squares is made one)
    for l in 0..links.len() {
        if wt[l] > 0.0 && !seen[l] {
            is_knot[links[l].a] = true;
            add(links[l].a, &mut seen, &mut courses);
        }
    }
    let land = |i: usize| nodes[i].land;
    let free: Vec<bool> = (0..n).map(|i| is_knot[i] && !pinned[i]).collect();
    let mut at: Vec<Vec2> = nodes.iter().map(|q| q.at).collect();
    let pull = |at: &[Vec2], c: &Course| -> Vec<Vec2> {
        let pts: Vec<Vec2> = c.sq.iter().enumerate().map(|(k, &i)| if k == 0 || k + 1 == c.sq.len() { at[i] } else { nodes[i].at }).collect();
        tighten(&pts, land(c.sq[0]), land(*c.sq.last().unwrap_or(&0)), clear)
    };

    // 3. the meeting places, moved in turn with pulling the courses tight
    for _ in 0..ROUNDS {
        for c in courses.iter_mut() {
            c.pts = pull(&at, c);
        }
        for j in 0..n {
            if !free[j] {
                continue;
            }
            // the first point of each course out of the meeting place, and its weight there
            let mut arms: Vec<(Vec2, f32)> = Vec::new();
            for c in &courses {
                let m = c.pts.len();
                if m < 2 || c.sq[0] == *c.sq.last().unwrap_or(&0) {
                    continue;
                }
                if c.sq[0] == j {
                    arms.push((c.pts[1], c.w[0]));
                }
                if *c.sq.last().unwrap_or(&0) == j {
                    arms.push((c.pts[m - 2], *c.w.last().unwrap_or(&0.0)));
                }
            }
            if arms.len() < 2 {
                continue;
            }
            let p = at[j];
            let (mut num, mut den) = (Vec2::ZERO, 0.0);
            for &(e, w) in &arms {
                let d = (e - p).length().max(0.05);
                num += e * (w / d);
                den += w / d;
            }
            if den <= 0.0 {
                continue;
            }
            let to = num / den;
            let here = clear.at(p);
            for f in [1.0, 0.5, 0.25] {
                let q = p + (to - p) * f;
                let cq = clear.at(q);
                if cq < OFFING.min(here).max(WET) {
                    continue;
                }
                if arms.iter().all(|&(e, _)| fits(q, e, cq, clear.at(e), false, false, OFFING, clear)) {
                    at[j] = q;
                    break;
                }
            }
        }
    }

    // 4. the curve, and the weight of each length (by where it lies along the core's path)
    for c in courses.iter_mut() {
        c.pts = pull(&at, c);
        let (la, lb) = (land(c.sq[0]), land(*c.sq.last().unwrap_or(&0)));
        let mut pts = c.pts.clone();
        for _ in 0..3 {
            let round = chaikin(&pts);
            let cl: Vec<f32> = round.iter().map(|&p| clear.at(p)).collect();
            let last = round.len() - 1;
            let ok = round.windows(2).enumerate().all(|(i, s)| fits(s[0], s[1], cl[i], cl[i + 1], la && i == 0, lb && i + 1 == last, OFFING_ROUND, clear));
            if !ok {
                break;
            }
            pts = round;
        }
        // a length that still crosses dry land (a step of the core's across a corner of the
        // drawn shore) goes round by the water, if there is water round it
        let last = pts.len() - 1;
        let mut wet = vec![pts[0]];
        for (i, s) in pts.windows(2).enumerate() {
            if !dry(s[0], s[1], la && i == 0, lb && i + 1 == last, clear) {
                wet.push(s[1]);
                continue;
            }
            match detour(s[0], s[1], clear) {
                Some(way) => wet.extend(way.into_iter().skip(1)),
                None => wet.push(s[1]),
            }
        }
        let pts = wet;
        // the core's path, its knots where they now are
        let core: Vec<Vec2> = c.sq.iter().enumerate().map(|(k, &i)| if k == 0 || k + 1 == c.sq.len() { at[i] } else { nodes[i].at }).collect();
        let (pts, w) = weights_along(&core, &c.w, &pts);
        out.push(Lane { pts, w, spur: false });
    }
    let all: f32 = links.iter().map(|k| k.w * (nodes[k.a.min(n - 1)].at - nodes[k.b.min(n - 1)].at).length()).sum();
    (out, folded / all.max(1e-9))
}

/// Whether the straight line from `p` to `q` is sea enough: every point of it at least
/// `need` off the shore, or as far as the line from `p`'s distance to `q`'s if that is
/// less (where the core's own path ran that close), and never less than `WET`; but within
/// `LANDING` of an end on land (`lp`, `lq`), where a lane comes ashore.
#[allow(clippy::too_many_arguments)]
fn fits(p: Vec2, q: Vec2, cp: f32, cq: f32, lp: bool, lq: bool, need: f32, clear: &Clear) -> bool {
    let len = (q - p).length();
    let steps = ((len / LOOK).ceil() as usize).max(1);
    (0..=steps).all(|i| {
        let t = i as f32 / steps as f32;
        let s = p + (q - p) * t;
        if (lp && t * len < LANDING) || (lq && (1.0 - t) * len < LANDING) {
            return true;
        }
        let want = need.min(cp.max(0.0) * (1.0 - t) + cq.max(0.0) * t).max(WET);
        clear.at(s) >= want
    })
}

/// Whether the straight line from `p` to `q` crosses dry land anywhere but within `LANDING`
/// of an end on land (`lp`, `lq`).
fn dry(p: Vec2, q: Vec2, lp: bool, lq: bool, clear: &Clear) -> bool {
    let len = (q - p).length();
    let steps = ((len / LOOK).ceil() as usize).max(1);
    (0..=steps).any(|i| {
        let t = i as f32 / steps as f32;
        !((lp && t * len < LANDING) || (lq && (1.0 - t) * len < LANDING)) && clear.at(p + (q - p) * t) < 0.0
    })
}

/// A way from `p` to `q` by the water round whatever dry land lies between them: the
/// shortest over `Clear`'s samples with water under them, within `DETOUR` squares of the
/// straight line, kept off the shore where it can be, then pulled tight. None where there is
/// no such way (a bar the core crosses that the drawing has no water through).
fn detour(p: Vec2, q: Vec2, clear: &Clear) -> Option<Vec<Vec2>> {
    const DETOUR: f32 = 3.0;
    let st = clear.step;
    let lo = (p.min(q) - Vec2::splat(DETOUR) - Vec2::new(clear.x0, clear.z0)) / st;
    let hi = (p.max(q) + Vec2::splat(DETOUR) - Vec2::new(clear.x0, clear.z0)) / st;
    let (i0, j0) = (lo.x.floor().max(0.0) as usize, lo.y.floor().max(0.0) as usize);
    let (i1, j1) = ((hi.x.ceil() as usize).min(clear.nx - 1), (hi.y.ceil() as usize).min(clear.nz - 1));
    if i1 <= i0 || j1 <= j0 {
        return None;
    }
    let (w, h) = (i1 - i0 + 1, j1 - j0 + 1);
    let spot = |k: usize| Vec2::new(clear.x0 + (i0 + k % w) as f32 * st, clear.z0 + (j0 + k / w) as f32 * st);
    let wet = |k: usize| clear.d[(j0 + k / w) * clear.nx + i0 + k % w] >= WET;
    // the wet samples nearest each end
    let near = |e: Vec2| (0..w * h).filter(|&k| wet(k)).min_by(|&a, &b| (spot(a) - e).length().total_cmp(&(spot(b) - e).length()));
    let (a, b) = (near(p)?, near(q)?);
    if (spot(a) - p).length() > 1.5 || (spot(b) - q).length() > 1.5 {
        return None;
    }
    let mut cost = vec![f32::INFINITY; w * h];
    let mut from = vec![usize::MAX; w * h];
    let mut heap = std::collections::BinaryHeap::new();
    cost[a] = 0.0;
    heap.push((std::cmp::Reverse(0u32), a));
    while let Some((std::cmp::Reverse(c), k)) = heap.pop() {
        if k == b {
            break;
        }
        if (c as f32) / 1000.0 > cost[k] + 1e-3 {
            continue;
        }
        let (x, z) = ((k % w) as isize, (k / w) as isize);
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let (nx, nz) = (x + dx, z + dz);
            if nx < 0 || nz < 0 || nx as usize >= w || nz as usize >= h {
                continue;
            }
            let m = nz as usize * w + nx as usize;
            if !wet(m) {
                continue;
            }
            // (a step near the shore costs more, so the way keeps off it where it can)
            let d = clear.d[(j0 + m / w) * clear.nx + i0 + m % w];
            let step = st * ((dx * dx + dz * dz) as f32).sqrt() * (1.0 + 2.0 * (OFFING_ROUND - d).max(0.0) / OFFING_ROUND);
            if cost[k] + step < cost[m] {
                cost[m] = cost[k] + step;
                from[m] = k;
                heap.push((std::cmp::Reverse((cost[m] * 1000.0) as u32), m));
            }
        }
    }
    if from[b] == usize::MAX && a != b {
        return None;
    }
    let mut way = vec![q];
    let mut k = b;
    while k != usize::MAX {
        way.push(spot(k));
        k = if k == a { usize::MAX } else { from[k] };
    }
    way.push(p);
    way.reverse();
    // pulled tight over the water, its ends as they are
    let c: Vec<f32> = way.iter().map(|&s| clear.at(s)).collect();
    let last = way.len() - 1;
    let mut out = vec![way[0]];
    let mut i = 0;
    while i < last {
        let mut j = i + 1;
        while j < last && fits(way[i], way[j + 1], c[i], c[j + 1], false, false, OFFING_ROUND, clear) {
            j += 1;
        }
        out.push(way[j]);
        i = j;
    }
    Some(out)
}

/// The core's path `pts` pulled tight: from each point, on to the farthest point after it
/// that a straight line reaches over water (`fits`); never worse than the path itself, since
/// the next point is always taken.
fn tighten(pts: &[Vec2], land_a: bool, land_b: bool, clear: &Clear) -> Vec<Vec2> {
    if pts.len() <= 2 {
        return pts.to_vec();
    }
    let c: Vec<f32> = pts.iter().map(|&p| clear.at(p)).collect();
    let last = pts.len() - 1;
    let mut out = vec![pts[0]];
    let mut i = 0;
    while i < last {
        let mut j = i + 1;
        while j < last && fits(pts[i], pts[j + 1], c[i], c[j + 1], land_a && i == 0, land_b && j + 1 == last, OFFING, clear) {
            j += 1;
        }
        out.push(pts[j]);
        i = j;
    }
    out
}

/// One cut of each corner (Chaikin's), the ends kept.
fn chaikin(pts: &[Vec2]) -> Vec<Vec2> {
    if pts.len() < 3 {
        return pts.to_vec();
    }
    let mut out = vec![pts[0]];
    for (i, s) in pts.windows(2).enumerate() {
        let (a, b) = (s[0], s[1]);
        if i > 0 {
            out.push(a.lerp(b, 0.25));
        }
        if i + 2 < pts.len() {
            out.push(a.lerp(b, 0.75));
        }
    }
    out.push(*pts.last().unwrap_or(&pts[0]));
    out
}

/// `drawn` with a point put in wherever the weight on the core's path `core` (`w[i]` from
/// `core[i]` to `core[i + 1]`) changes, at the same share of the way along, and the weight
/// of each length of it read off the core's path so.
fn weights_along(core: &[Vec2], w: &[f32], drawn: &[Vec2]) -> (Vec<Vec2>, Vec<f32>) {
    let cum = |p: &[Vec2]| -> Vec<f32> {
        let mut s = vec![0.0];
        for q in p.windows(2) {
            s.push(s.last().unwrap_or(&0.0) + (q[1] - q[0]).length());
        }
        s
    };
    let ck = cum(core);
    let tk = ck.last().copied().unwrap_or(0.0).max(1e-6);
    // where along the drawn course (as a share) the weight changes
    let mut cuts: Vec<f32> = (1..w.len()).filter(|&i| w[i] != w[i - 1]).map(|i| ck[i] / tk).collect();
    let cd = cum(drawn);
    let td = cd.last().copied().unwrap_or(0.0).max(1e-6);
    let mut pts = vec![drawn[0]];
    for (i, s) in drawn.windows(2).enumerate() {
        let (a, b) = (cd[i] / td, cd[i + 1] / td);
        while let Some(&f) = cuts.first() {
            if f >= b {
                break;
            }
            cuts.remove(0);
            if f > a && b > a {
                pts.push(s[0].lerp(s[1], (f - a) / (b - a)));
            }
        }
        pts.push(s[1]);
    }
    let cp = cum(&pts);
    let tp = cp.last().copied().unwrap_or(0.0).max(1e-6);
    let ws = (0..pts.len().saturating_sub(1))
        .map(|i| {
            let mid = 0.5 * (cp[i] + cp[i + 1]) / tp * tk;
            let k = ck.windows(2).position(|s| mid <= s[1]).unwrap_or(w.len().saturating_sub(1));
            w.get(k).copied().unwrap_or(0.0)
        })
        .collect();
    (pts, ws)
}

/// A landing's spur: the first `SPUR` of the way its goods went, as far as it is sea.
fn spur_of(pts: &[Vec2], land: bool, clear: &Clear) -> Vec<Vec2> {
    let mut out = vec![pts[0]];
    let mut left = SPUR;
    for s in pts.windows(2) {
        let len = (s[1] - s[0]).length();
        if len <= 0.0 {
            continue;
        }
        let take = len.min(left);
        let steps = ((take / LOOK).ceil() as usize).max(1);
        for i in 1..=steps {
            let p = s[0] + (s[1] - s[0]) * (take * i as f32 / steps as f32 / len);
            if !(land && (p - pts[0]).length() < LANDING) && clear.at(p) < WET {
                return out;
            }
            if i == steps {
                out.push(p);
            }
        }
        left -= take;
        if left <= 1e-4 {
            break;
        }
    }
    out
}

/// A line of what the ribbons at sea are, for setting the drawing before and after side by
/// side (`ISOSTATE_SEA_STATS`): of `lines` (each a ribbon's course and whether each end is a
/// square of land), how many there are, their length, the share of it that runs along one of
/// the grid's eight directions (within a degree), and how much of it, out of the landings,
/// lies over dry land.
pub fn stats(lines: &[(Vec<Vec2>, bool, bool)], clear: &Clear) -> String {
    let (mut len, mut grid, mut dry) = (0.0f32, 0.0f32, 0.0f32);
    for (pts, la, lb) in lines {
        let total: f32 = pts.windows(2).map(|s| (s[1] - s[0]).length()).sum();
        let mut along = 0.0;
        for s in pts.windows(2) {
            let d = s[1] - s[0];
            let l = d.length();
            if l <= 0.0 {
                continue;
            }
            len += l;
            let deg = d.y.atan2(d.x).to_degrees().rem_euclid(45.0);
            if deg.min(45.0 - deg) < 1.0 {
                grid += l;
            }
            let n = (l / 0.05).ceil() as usize;
            for i in 0..n {
                let at = along + l * (i as f32 + 0.5) / n as f32;
                if (*la && at < LANDING) || (*lb && total - at < LANDING) {
                    continue;
                }
                if clear.at(s[0] + d * ((i as f32 + 0.5) / n as f32)) < 0.0 {
                    dry += l / n as f32;
                }
            }
            along += l;
        }
    }
    format!("sea ribbons {}, {:.1} squares long, {:.1} per cent along the grid's eight directions, {:.2} squares over dry land", lines.len(), len, 100.0 * grid / len.max(1e-6), dry)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Open sea over 40 by 40 squares, with land where `dry` says.
    fn sea(dry: impl Fn(f32, f32) -> bool) -> Clear {
        Clear::new(Vec2::ZERO, Vec2::splat(40.0), CLEAR_STEP, |x, z| !dry(x, z))
    }

    /// A path on the grid from `a` to `b`: diagonal steps, then straight ones, as the core's are.
    fn staircase(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
        let (mut x, mut z) = a;
        let mut out = vec![a];
        while (x, z) != b {
            x += (b.0 - x).signum();
            z += (b.1 - z).signum();
            out.push((x, z));
        }
        out
    }

    fn graph(paths: &[(Vec<(i32, i32)>, f32)], land: &[(i32, i32)]) -> (Vec<Node>, Vec<Link>) {
        let mut nodes: Vec<Node> = Vec::new();
        let mut index = std::collections::HashMap::new();
        let mut links: std::collections::BTreeMap<(usize, usize), f32> = Default::default();
        for (p, w) in paths {
            let ids: Vec<usize> = p
                .iter()
                .map(|&q| {
                    *index.entry(q).or_insert_with(|| {
                        nodes.push(Node { sq: q, at: Vec2::new(q.0 as f32 + 0.5, q.1 as f32 + 0.5), pinned: land.contains(&q), land: land.contains(&q) });
                        nodes.len() - 1
                    })
                })
                .collect();
            for s in ids.windows(2) {
                *links.entry((s[0].min(s[1]), s[0].max(s[1]))).or_insert(0.0) += w;
            }
        }
        (nodes, links.into_iter().map(|((a, b), w)| Link { a, b, w }).collect())
    }

    #[test]
    fn a_staircase_over_open_water_is_drawn_as_one_straight_course() {
        let clear = sea(|_, _| false);
        let (nodes, links) = graph(&[(staircase((5, 5), (30, 14)), 3.0)], &[]);
        let (ls, _) = lanes(&nodes, &links, &clear);
        assert_eq!(ls.len(), 1);
        assert_eq!(ls[0].pts.len(), 2, "{:?}", ls[0].pts);
        assert!(ls[0].w.iter().all(|&w| w == 3.0));
    }

    #[test]
    fn a_course_round_a_headland_keeps_to_the_water() {
        // a headland from the south edge up to row 20, between x 18 and 22
        let dry = |x: f32, z: f32| (18.0..22.0).contains(&x) && z > 20.0;
        let clear = sea(dry);
        let mut path = staircase((5, 30), (17, 18));
        path.extend(staircase((17, 18), (23, 18)).into_iter().skip(1));
        path.extend(staircase((23, 18), (35, 30)).into_iter().skip(1));
        let (nodes, links) = graph(&[(path, 1.0)], &[]);
        let (ls, _) = lanes(&nodes, &links, &clear);
        assert_eq!(ls.len(), 1);
        let pts = &ls[0].pts;
        assert!(pts.len() >= 3, "it bends round the headland: {pts:?}");
        for s in pts.windows(2) {
            for i in 0..=50 {
                let p = s[0].lerp(s[1], i as f32 / 50.0);
                assert!(!dry(p.x, p.y), "{p} is on the headland");
            }
        }
    }

    #[test]
    fn the_landings_off_a_shore_are_spurs_and_the_trunk_is_one_course() {
        // a trunk up the middle from a harbour at (20, 38) to one at (20, 2), with five
        // landings off a shore to the west (column 12) each going diagonally out to it
        let shore: Vec<(i32, i32)> = (0..5).map(|i| (12, 12 + 5 * i)).collect();
        let mut land = shore.clone();
        land.extend([(20, 38), (20, 2)]);
        let mut paths = vec![(staircase((20, 38), (20, 2)), 10.0)];
        for &s in &shore {
            let mut p = staircase(s, (20, s.1 - 8));
            p.extend(staircase((20, s.1 - 8), (20, 2)).into_iter().skip(1));
            paths.push((p, 1.0));
        }
        let (nodes, links) = graph(&paths, &land);
        let (ls, _) = lanes(&nodes, &links, &sea(|_, _| false));
        let spurs: Vec<&Lane> = ls.iter().filter(|l| l.spur).collect();
        assert_eq!(spurs.len(), 5);
        for s in &spurs {
            let len: f32 = s.pts.windows(2).map(|q| (q[1] - q[0]).length()).sum();
            assert!(len <= SPUR + 1e-3, "a spur of {len}");
        }
        // what is left is the trunk, straight, and widest at its northern end
        let trunk: Vec<&Lane> = ls.iter().filter(|l| !l.spur).collect();
        assert!(trunk.iter().all(|l| l.pts.windows(2).all(|s| (s[1].x - s[0].x).abs() < 1e-3)), "{trunk:?}");
        let most = trunk.iter().flat_map(|l| l.w.iter().copied()).fold(0.0, f32::max);
        assert_eq!(most, 15.0);
    }

    #[test]
    fn a_step_across_a_corner_of_the_shore_goes_round_by_the_water_and_threads_are_folded() {
        // a step of the core's straight over a rock two squares wide goes round it
        let dry = |x: f32, z: f32| (10.0..12.0).contains(&x) && (10.0..12.0).contains(&z);
        let clear = sea(dry);
        let nodes = [Node { sq: (9, 10), at: Vec2::new(9.5, 11.0), pinned: true, land: false }, Node { sq: (12, 10), at: Vec2::new(12.5, 11.0), pinned: true, land: false }];
        let (ls, _) = lanes(&nodes, &[Link { a: 0, b: 1, w: 1.0 }], &clear);
        assert!(ls[0].pts.len() > 2, "{:?}", ls[0].pts);
        for s in ls[0].pts.windows(2) {
            for i in 0..=40 {
                let p = s[0].lerp(s[1], i as f32 / 40.0);
                assert!(!dry(p.x, p.y), "{p} is on the rock");
            }
        }
        // two heavy lanes, west to east along rows 10 and 20, and a thread of a hundredth of
        // their weight between them: the thread is not drawn, and a hundredth of a part is folded
        let mut paths = vec![(staircase((2, 10), (30, 10)), 100.0), (staircase((2, 20), (30, 20)), 100.0)];
        paths.push((staircase((16, 10), (16, 20)), 1.0));
        let land = [(2, 10), (30, 10), (2, 20), (30, 20)];
        let (nodes, links) = graph(&paths, &land);
        let (ls, folded) = lanes(&nodes, &links, &sea(|_, _| false));
        assert!(ls.iter().all(|l| l.pts.iter().all(|p| (p.y - 10.5).abs() < 1e-3 || (p.y - 20.5).abs() < 1e-3)), "{ls:?}");
        assert!(folded > 0.0 && folded < 0.01, "{folded}");
    }
}
