//! The heights of a finished course.
//!
//! The course is looked at every so many metres, and at each such station the way can lie at
//! any of many heights. Going from one end to the other, for every height the cheapest way
//! of having come to it is kept, no steeper than the way can be; the best of all is then
//! read back from the end. So the whole line is weighed at once: a cutting here is deeper
//! because of the valley three kilometres on. A track that wheels wear is up to twice as steep
//! where nothing else will do.
//!
//! **Cuts and banks.** What is dug on the line can be laid on the line. How much a cubic
//! metre from a cutting is worth there is not known beforehand: nothing if there is too much
//! of it, and what it costs to bring one if there is too little. So the line is weighed with
//! a guess, and again with a better one, until what is dug is what is laid.

use super::Case;
use super::bends::Course;
use super::bill::Cross;
use super::pieces::from_shore_to_shore;
use super::tracks::How;
use crate::ground::usual_deep;
use crate::given::*;
use crate::relief::{LAKE, Look, Over, SEA, WET};
use base::*;
use land::Wet;

/// A place on the course, looked at closely.
pub(crate) struct Station {
    pub at: Spot,
    pub along: f64,
    /// What lies there, its height being the ground's own with all that was dug before, or
    /// that of an old bed.
    pub look: Look,
    pub side: f64,
    /// Pounds for a square metre. More than anything where it cannot be had.
    pub land: f64,
    /// On an old way or in a street.
    pub on: Option<How>,
    pub river: Option<River>,
    pub afloat: bool,
    /// In the sea or in a lake, and so shallow that carts go through it.
    pub wades: bool,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct River { pub along: f64, pub wide: f64, pub deep: f64, pub wades: bool }

pub(crate) fn stations(c: &Case, course: &Course) -> Vec<Station> {
    let long = course.long();
    let least = if c.bill.locks { FLIGHT_LONG_M.value } else { 15.0 };
    let n = (long / (long / 300.0).clamp(least, 100.0)).ceil().max(1.0) as usize;
    let strip = crate::net::Strip { line: course.line.clone(), level: vec![0.0; course.line.len()], pieces: Vec::new() };
    let worn = c.bill.kind.worn;
    let mut out: Vec<Station> = (0..=n)
        .map(|i| {
            let along = long * i as f64 / n as f64;
            let at = strip.at(&course.along, along).0;
            let (before, after) = (strip.at(&course.along, along - 5.0).0, strip.at(&course.along, along + 5.0).0);
            let far = before.far(after).max(0.01) * geo::CM_IN_M;
            let heading = [(after.x as f64 - before.x as f64) / far, (after.y as f64 - before.y as f64) / far];
            let mut look = c.relief.look(at.x as f64, at.y as f64);
            let ground = c.land.height(at) as f64;
            let mut shoal = false;
            if worn {
                // The sheet was good enough to look for a course on, but a square of it at the shore is all wet or all
                // dry. For a cart the land itself says where the water begins, and what is no deeper than a ford
                // is ground to him, by the sea as in a river.
                let water = match c.land.wet(at) {
                    Some(Wet::Sea) => Some((SEA, 0.0)),
                    Some(Wet::Lake(l)) => c.land.lakes.get(l).map(|l| (LAKE, l.level_m as f64)),
                    _ => None,
                };
                look.what &= !WET;
                (look.high, look.deep) = (ground, 0.0);
                shoal = water.is_some_and(|w| c.bill.ford && w.1 - ground <= FORD_M.value);
                if let Some((what, level)) = water.filter(|_| !shoal) {
                    (look.what, look.high, look.deep) = (look.what | what, level, level - ground);
                }
            } else if look.what & WET == 0 {
                look.high = ground;
            }
            let mut side = (look.leans[0] * heading[1] - look.leans[1] * heading[0]).abs();
            let track = course.track_at(along).map(|(t, x)| (&c.tracks[t as usize], x));
            if let Some(high) = track.and_then(|(t, x)| t.at(x).1) {
                look.high = high;
                look.what = 0;
                side = 0.0;
                shoal = false;
            }
            let on = track.map(|t| t.0.how);
            let land = if How::is_bought(on) {
                // For all of the ground that the station stands for, half a step either way.
                let here = [c.price_on(on, at.x as f64, at.y as f64); 2];
                let half = long / n as f64 / 2.0;
                let (from, to) = (strip.at(&course.along, along - half).0, strip.at(&course.along, along + half).0);
                (c.price_along(on, from, at, here, 0.5) + c.price_along(on, at, to, here, 0.5)) / 2.0
            } else {
                0.0
            };
            // The stretches on a ferry lie one behind the other. And where carts come to water that nobody saw from
            // afar, there is a boat as well.
            let ferry = || course.afloat.get(course.afloat.partition_point(|(_, b)| *b < along)).is_some_and(|(a, _)| *a <= along);
            let afloat = look.what & WET != 0 && (worn && c.bill.ferry.is_some() || ferry());
            Station { at, along, look, side, land, on, river: None, afloat, wades: shoal }
        })
        .collect();
    // Each river is crossed at the station nearest to it.
    let nearest = |along: f64| ((along / long * n as f64).round() as usize).min(n);
    let meets = |s: &mut Station, river: River| if s.river.is_none_or(|x| x.wide < river.wide) { s.river = Some(river); };
    let mut over: Vec<Over> = Vec::new();
    for (k, w) in course.line.windows(2).enumerate() {
        c.relief.rivers(c.land, w[0], w[1], &mut over);
        for o in &over {
            let along = course.along[k] + o.at * (course.along[k + 1] - course.along[k]);
            let s = &out[nearest(along)];
            if s.on.is_some_and(|h| h != How::Street) || s.afloat { continue; }
            let r = &c.land.reaches[o.reach];
            let mut river = River { along, wide: r.wide_m as f64 * o.slant, deep: r.deep_m as f64, wades: usual_deep(r) <= FORD_M.value };
            // Out in the bay or the lake into which it runs there is no river any more for whoever wades or goes by boat. A bridge over it goes from the one shore to the
            // other, or stands in the bank on which a made way goes through the shallows.
            if matches!(c.land.wet(w[0].toward(w[1], o.at)), Some(Wet::Sea | Wet::Lake(_))) {
                let (from, to) = from_shore_to_shore(c, course, (along, along), long);
                if worn { (river.along, river.wide) = ((from + to) / 2.0, river.wide.max(to - from)); }
                let by_boat = out.iter().any(|s| s.afloat && from <= s.along && s.along <= to);
                if by_boat || matches!(c.bill.over_river(0.0, river.wide, river.deep, river.wades), Some((_, Cross::Ford | Cross::Ferry))) { continue; }
            }
            meets(&mut out[nearest(along)], river);
        }
    }
    // And of an old way those over which it has no bridge.
    for r in &course.ridden {
        for (part, river) in c.tracks[r.track as usize].rivers_between(r.part[0], r.part[1]) {
            let along = maths::lerp(r.from, r.to, part);
            meets(&mut out[nearest(along)], River { along, ..river });
        }
    }
    out
}

/// Pounds to come over a station's river at a height, and by what.
pub(crate) fn over(c: &Case, s: &Station, high: f64) -> Option<(f64, Cross)> {
    match &s.river {
        None => Some((0.0, Cross::Air)),
        Some(r) => c.bill.over_river(high - s.look.high, r.wide, r.deep, r.wades),
    }
}

/// What every height at every station costs, in the three parts that do not change with the
/// worth of earth.
struct Prices { wide: usize, base: Vec<i64>, parts: Vec<[f32; 3]> }

/// Chooses a height for every station. None where the course cannot be held at any.
pub(crate) fn choose(c: &Case, course: &Course, st: &[Station]) -> Option<Vec<f64>> {
    let n = st.len();
    if n < 2 { return None; }
    let bill = &c.bill;
    let ends = [c.ends[0].high, c.ends[1].high];
    if bill.drapes {
        // A pipe can be laid over anything it can be had over.
        if st.iter().any(|s| !s.land.is_finite()) { return None; }
        let mut out: Vec<f64> = st.iter().map(|s| s.look.high).collect();
        (out[0], out[n - 1]) = (ends[0], ends[1]);
        return Some(out);
    }
    let each = st[1].along - st[0].along;
    let most = if bill.locks { (each / FLIGHT_LONG_M.value).floor().max(1.0) * LOCK_RISE_M.value } else { each * bill.steepest };
    let step = if bill.locks { 0.4 } else { (most / 5.0).clamp(0.05, 1.0) };
    let reach = ((most / step + 1.0e-6).floor() as i64).clamp(1, 120);
    let half = (((2.0 * bill.kind.deepest_cut_m.max(2.0) + 3.0) / step).ceil() as i64).min(160);

    let guide = guide_at(course, st);
    // Wheels follow the ground and a ferry the water, whatever height the search thought of from afar: between a
    // boat and a village on a cliff it drew a straight line through the air.
    let near = |g: &f64, s: &Station| if bill.kind.worn || s.afloat { s.look.high } else { *g };
    let mut base: Vec<i64> = guide.iter().zip(st).map(|(g, s)| (near(g, s) / step).round() as i64).collect();
    (base[0], base[n - 1]) = ((ends[0] / step).round() as i64, (ends[1] / step).round() as i64);
    let wide = (2 * half + 1) as usize;
    let mut p = Prices { wide, base, parts: vec![[f32::INFINITY, 0.0, f32::INFINITY]; n * wide] };
    for (i, s) in st.iter().enumerate() {
        let first_or_last = i == 0 || i == n - 1;
        for j in 0..wide {
            let k = p.base[i] - half + j as i64;
            let high = k as f64 * step;
            let off = high - s.look.high;
            let part = &mut p.parts[i * wide + j];
            if first_or_last {
                if j as i64 == half { *part = [0.0, 0.0, f32::INFINITY]; }
                continue;
            }
            // On an old way that serves as it is, and on a ferry, there is one height only.
            if s.afloat || s.on == Some(How::There) {
                if off.abs() <= step { *part = [off.abs() as f32, 0.0, f32::INFINITY]; }
                continue;
            }
            let Some((river, by)) = over(c, s, high) else { continue };
            let x = bill.choices(off, s.side, &s.look, s.land);
            // Under a river only a tunnel goes. A cutting would be full of it.
            let earth = if by == Cross::Under { f64::INFINITY } else { x.earth * each + river };
            *part = [earth as f32, (x.net * each) as f32, (x.built * each + river) as f32];
        }
    }
    let climbs: Vec<f64> = (0..=reach).map(|d| bill.climb(d as f64 * step)).collect();

    let half_worth = 0.5 * bill.fill.min(bill.dig_soft());
    let half_worth = if half_worth.is_finite() { half_worth } else { 0.0 };
    // Where feet make the way nobody reckons cubes.
    let chosen = if bill.kind.worn || !bill.fill.is_finite() {
        match weigh(&p, half, reach, &climbs, half_worth) {
            Some(line) => line.0,
            // Where the land rises faster than a team gets up with its load, it takes half of it, goes up twice as
            // steep a slope and comes back for the rest. What is steeper than that is no way for a cart. (Nobody
            // charges him for the second turn yet: `open/ways.md`.)
            None if bill.kind.worn => {
                let reach = 2 * reach;
                let climbs: Vec<f64> = (0..=reach).map(|d| bill.climb(d as f64 * step)).collect();
                weigh(&p, half, reach, &climbs, half_worth)?.0
            }
            None => return None,
        }
    } else {
        balanced(&p, half, reach, &climbs, bill.fill)?
    };
    let mut out: Vec<f64> = chosen.iter().enumerate().map(|(i, j)| (p.base[i] - half + *j as i64) as f64 * step).collect();
    (out[0], out[n - 1]) = (ends[0], ends[1]);
    if !bill.locks {
        // No kinks where a slope begins. The mean of slopes that can be climbed can be too.
        let before = out.clone();
        for i in 1..n - 1 {
            // Over a river and under it the height was chosen for the river.
            if st[i].afloat || st[i].river.is_some() || st[i].on == Some(How::There) { continue; }
            out[i] = (before[i - 1] + 2.0 * before[i] + before[i + 1]) / 4.0;
        }
    }
    Some(out)
}

/// The heights that the search found, at every station.
fn guide_at(course: &Course, st: &[Station]) -> Vec<f64> {
    let g = &course.guide;
    let mut k = 1;
    st.iter()
        .map(|s| {
            while k + 1 < g.len() && g[k].0 < s.along { k += 1; }
            if g.len() < 2 { return g.first().map_or(s.look.high, |g| g.1); }
            let (a, b) = (g[k - 1], g[k]);
            let t = if b.0 > a.0 { ((s.along - a.0) / (b.0 - a.0)).clamp(0.0, 1.0) } else { 1.0 };
            maths::lerp(a.1, b.1, t)
        })
        .collect()
}

/// Weighs the line with one worth of earth after another until cuts and banks meet, or until
/// it is plain that there is too much or too little of it.
fn balanced(p: &Prices, half: i64, reach: i64, climbs: &[f64], bring: f64) -> Option<Vec<u16>> {
    // With earth worth nothing there are the most banks and the fewest cuttings.
    let (line, over) = weigh(p, half, reach, climbs, 0.0)?;
    if over <= 0.0 { return Some(line); }
    let mut best = (over, line);
    let (dear, short) = weigh(p, half, reach, climbs, bring)?;
    if short >= 0.0 { return Some(dear); }
    if -short < best.0 { best = (-short, dear); }
    let (mut lo, mut hi) = (0.0, bring);
    for _ in 0..4 {
        let worth = (lo + hi) / 2.0;
        let (line, over) = weigh(p, half, reach, climbs, worth)?;
        if over.abs() < best.0 { best = (over.abs(), line); }
        if over > 0.0 { lo = worth } else { hi = worth }
    }
    Some(best.1)
}

/// The cheapest heights with a cubic metre of earth worth so much, and by how much the banks
/// then take more than the cuttings give.
fn weigh(p: &Prices, half: i64, reach: i64, climbs: &[f64], worth: f64) -> Option<(Vec<u16>, f64)> {
    let (wide, n) = (p.wide, p.base.len());
    let cost = |i: usize, j: usize| {
        let [earth, net, built] = p.parts[i * wide + j];
        (earth as f64 + net as f64 * worth).min(built as f64)
    };
    let mut now = vec![f64::INFINITY; wide];
    now[half as usize] = 0.0;
    let mut next = vec![f64::INFINITY; wide];
    let mut back = vec![0i8; n * wide];
    // Level first, so that of two equal lines the smoother is taken.
    let steps: Vec<i64> = (0..=reach).flat_map(|d| if d == 0 { vec![0] } else { vec![d, -d] }).collect();
    for i in 1..n {
        let moved = p.base[i] - p.base[i - 1];
        for j in 0..wide {
            next[j] = f64::INFINITY;
            let here = cost(i, j);
            if !(here < f64::INFINITY) { continue; }
            let mut best = (f64::INFINITY, 0i64);
            for d in &steps {
                let from = j as i64 + moved - d;
                if from < 0 || from >= wide as i64 { continue; }
                let sum = now[from as usize] + climbs[d.unsigned_abs() as usize];
                if sum < best.0 { best = (sum, *d); }
            }
            next[j] = best.0 + here;
            back[i * wide + j] = best.1 as i8;
        }
        std::mem::swap(&mut now, &mut next);
    }
    let mut j = half;
    if !(now[j as usize] < f64::INFINITY) { return None; }
    let mut line = vec![0u16; n];
    let mut over = 0.0;
    for i in (0..n).rev() {
        line[i] = j as u16;
        let [earth, net, built] = p.parts[i * wide + j as usize];
        if earth as f64 + net as f64 * worth <= built as f64 { over += net as f64; }
        if i > 0 { j = j + p.base[i] - p.base[i - 1] - back[i * wide + j as usize] as i64; }
    }
    Some((line, over))
}
