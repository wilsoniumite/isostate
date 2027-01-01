//! What a finished line is made of: cuttings, banks, bridges, tunnels, locks; the earth
//! they move; and whose ground they take. Amounts, which `cost` turns into a bill.

use super::bends::Course;
use super::bill::{Cross, Held, locks_for};
use super::level::{Station, over};
use super::tracks::How;
use super::{CLOSE_M, Case, LEVEL_M, OWN_GROUND_M};
use crate::act::crossings;
use crate::given::*;
use crate::kept::in_cm;
use crate::net::Strip;
use crate::relief::MARSH;
use crate::{LinePlan, Piece, PieceWhat};
use base::geo::{Bounds, Boxed};
use base::*;
use facts::Medium;
use land::{Clears, GroundWork, SiteUse, Use, Wet};
use std::collections::BTreeMap;

/// How far a street's plots reach on each side, and its own paving.
pub(super) const PLOTS_M: f64 = 40.0;
const PAVING_M: f64 = 6.0;
/// Whatever stands today, whichever day it is.
pub(super) const NOW: Day = Day(i32::MAX);

/// A stretch of one sort, before it is written down.
#[derive(Clone, Copy)]
struct Run { what: PieceWhat, from: f64, to: f64, high: f64 }

/// Earth on its way from the cuttings to the banks: whatever is dug before it is wanted is carried
/// on, and what a bank lacks comes from the next cutting. But nobody wheels it for miles. Where
/// the next bank is too far off it is thrown out beside the cutting, and that bank is dug out of
/// the fields along its foot; for so many metres both together cost less.
#[derive(Default)]
struct Haul {
    /// Heaps that wait for a bank, or banks that wait for a heap (below nought), the last one last.
    waits: std::collections::VecDeque<(f64, f64)>,
    /// Cubic metres times metres.
    carried: f64,
    tipped: f64,
    brought: f64,
}

impl Haul {
    /// Comes to a place where so many cubic metres are over, or lacking.
    fn at(&mut self, along: f64, over: f64) {
        while let Some((_, m3)) = self.waits.front().copied().filter(|w| along - w.0 > HAUL_M.value) {
            self.leave(m3);
            self.waits.pop_front();
        }
        let mut left = over;
        while let Some(last) = self.waits.back_mut().filter(|w| w.1 * left < 0.0) {
            let moved = last.1.abs().min(left.abs());
            self.carried += moved * (along - last.0);
            left -= moved * left.signum();
            last.1 -= moved * last.1.signum();
            if last.1.abs() < 1e-6 { self.waits.pop_back(); }
            if left.abs() < 1e-6 { return; }
        }
        if left != 0.0 { self.waits.push_back((along, left)); }
    }

    fn leave(&mut self, m3: f64) { if m3 > 0.0 { self.tipped += m3 } else { self.brought -= m3 } }

    /// Cubic metres left beside the line, and brought from there.
    fn end(&mut self) -> (f64, f64) {
        while let Some((_, m3)) = self.waits.pop_front() { self.leave(m3); }
        (self.tipped, self.brought)
    }
}

pub(crate) fn plan(c: &Case, course: &Course, st: &[Station], levels: &[f64]) -> LinePlan {
    let bill = &c.bill;
    let long = course.long();
    let n = st.len();
    let each = long / (n - 1) as f64;
    let offs: Vec<f64> = st.iter().zip(levels).map(|(s, z)| z - s.look.high).collect();
    let held = held_by(c, st, &offs);

    // Earth, and what it is laid for
    let mut work = GroundWork::default();
    let mut cut: BTreeMap<RockId, f64> = BTreeMap::new();
    let mut dug = 0.0f64;
    let mut haul = Haul::default();
    let mut pounds = 0.0;
    let mut takes: Vec<f64> = vec![0.0; n];
    for (i, s) in st.iter().enumerate() {
        // The first and the last station stand for half a step.
        let part = if i == 0 || i == n - 1 { each / 2.0 } else { each };
        if s.on == Some(How::There) || s.afloat { continue; }
        pounds += part * bill.metre;
        if held[i] != Held::Earth {
            let x = bill.choices(offs[i], s.side, &s.look, if s.land.is_finite() { s.land } else { 0.0 });
            if x.built.is_finite() { pounds += part * x.built; }
            if held[i] == Held::Over { takes[i] = bill.buys * part; }
            continue;
        }
        let e = bill.earth(offs[i], s.side, s.look.cover);
        for (rock, m3) in [(bill.soft_rock, e.soft), (RockId(s.look.rock as u32), e.hard)] {
            if m3 > 0.0 { *cut.entry(rock).or_default() += m3 * part; }
        }
        dug += (e.soft + e.hard) * part;
        work.fill_m3 += e.bank * part;
        haul.at(s.along, (e.soft + e.hard - e.bank) * part);
        if e.wall > 0.0 {
            let high = e.wall.round().max(1.0);
            match work.walls_m.iter_mut().find(|w| w.0 == high) {
                Some(w) => w.1 += part,
                None => work.walls_m.push((high, part)),
            }
        }
        if s.look.what & MARSH != 0 { work.drained_m2 += e.wide * part; }
        takes[i] = if bill.drapes { bill.buys } else { e.wide } * part;
        pounds += part * bill.earth_price(&e, s.look.rock, 0.0) + takes[i] * if s.land.is_finite() { s.land } else { 0.0 };
    }
    work.walls_m.sort_by(|a, b| a.0.total_cmp(&b.0));
    work.cut_m3 = cut.into_iter().collect();
    let (tipped, brought) = haul.end();
    let used = (dug - tipped).min(work.fill_m3 - brought);
    work.carried_m = if used > 1e-6 { haul.carried / used } else { 0.0 };
    work.over_t = (tipped + brought) * land::FILL_T_M3.value;
    work.level_m = (levels.iter().sum::<f64>() / n as f64) as f32;
    // A bank that no cutting feeds is brought.
    if bill.fill.is_finite() { pounds += brought * bill.fill; }
    work.clears = clears(c, st, &held, &takes);

    // The pieces: first what holds it up all along, then what crosses its path
    let mut runs = all_along(st, &offs, &held, each, long);
    for (i, s) in st.iter().enumerate() {
        let (Some(r), Some((cost, by))) = (&s.river, over(c, s, levels[i])) else { continue };
        let what = match by {
            Cross::Ford => PieceWhat::Ford,
            Cross::Ferry => PieceWhat::Ferry,
            Cross::Bridge => PieceWhat::Bridge,
            Cross::Under | Cross::Air => continue,
        };
        // A tunnel or a viaduct that is there anyhow goes on over the river.
        if held[i] != Held::Earth { continue; }
        let beyond = if what == PieceWhat::Bridge { ABUT_M.value } else { 0.0 };
        let half = r.wide / 2.0 + beyond;
        let high = if what == PieceWhat::Bridge { r.deep + offs[i].max(CLEAR_M.value) } else { r.deep };
        lay_over(&mut runs, Run { what, from: (r.along - half).max(0.0), to: (r.along + half).min(long), high });
        // What waiting costs those who cross is no part of the bill.
        pounds += match what {
            PieceWhat::Bridge => cost,
            PieceWhat::Ferry => bill.ferry.unwrap_or(0.0) * crate::Ways::ferries(r.wide),
            _ => 0.0,
        };
    }
    // Where the water is deep further out the boat comes to the shore, and nobody wades to meet it.
    let mut by_boat: Vec<bool> = st.iter().map(|s| s.afloat).collect();
    for i in 1..n { by_boat[i] |= by_boat[i - 1] && st[i].wades; }
    for i in (1..n).rev() { by_boat[i - 1] |= by_boat[i] && st[i - 1].wades; }
    let waters = |of: &dyn Fn(usize) -> bool, begun: &[(f64, f64)]| {
        let mut out: Vec<(f64, f64)> = begun.to_vec();
        out.extend(st.iter().enumerate().filter(|s| of(s.0)).map(|(_, s)| ((s.along - each / 2.0).max(0.0), (s.along + each / 2.0).min(long))));
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out.dedup_by(|b, a| if b.0 <= a.1 + 1.0 { a.1 = a.1.max(b.1); true } else { false });
        out.into_iter().map(|w| from_shore_to_shore(c, course, w, each / 2.0)).collect::<Vec<_>>()
    };
    // Carts go through a shallow bay as they do through a river, with their wheels in the water, unless a bridge goes over all of it.
    let bridges: Vec<Run> = runs.iter().filter(|r| r.what == PieceWhat::Bridge).copied().collect();
    let bridged = |m: f64| bridges.iter().any(|r| r.from <= m && m <= r.to);
    for (from, to) in waters(&|i| st[i].wades && !by_boat[i] && !bridged(st[i].along), &[]) { lay_over(&mut runs, Run { what: PieceWhat::Ford, from, to, high: 0.0 }); }
    for (from, to) in waters(&|i| by_boat[i], &course.afloat) {
        lay_over(&mut runs, Run { what: PieceWhat::Ferry, from, to, high: 0.0 });
        pounds += bill.ferry.unwrap_or(0.0) * crate::Ways::ferries(to - from);
    }

    // The course with a height at each of its spots, and a spot at each station
    let mut strip = with_stations(course, st, levels);
    let mut climb = Strip { line: Vec::new(), level: levels.iter().map(|z| *z as f32).collect(), pieces: Vec::new() }.climbs();
    if bill.locks {
        for i in 1..n {
            let rise = (levels[i] - levels[i - 1]).abs();
            if rise < 0.05 { continue; }
            let count = locks_for(rise);
            for k in 0..count as usize {
                let middle = st[i - 1].along + each * (k as f64 + 0.5) / count;
                let half = (LOCK_LONG_M.value / 2.0).min(each / count / 2.0);
                lay_over(&mut runs, Run { what: PieceWhat::Lock, from: middle - half, to: middle + half, high: rise / count });
            }
            pounds += count * bill.lock.unwrap_or(0.0);
        }
        // A boat is locked up and locked down, and either takes its time.
        climb = [climb[0] + climb[1]; 2];
    }
    pounds += past_others(c, course, &strip, &mut runs);

    strip.pieces = runs
        .into_iter()
        .filter(|r| r.to - r.from > 0.05)
        .map(|r| Piece { what: r.what, from_m: r.from as f32, to_m: r.to as f32, high_m: r.high as f32, material: None, by: None })
        .collect();
    let mut on: Vec<LinkId> = course.ridden.iter().filter_map(|r| c.tracks[r.track as usize].link).filter(|l| c.ways.stands(*l)).collect();
    on.sort_unstable();
    on.dedup();
    LinePlan {
        kind: bill.ask.kind,
        length_m: long,
        line: Line(strip.line),
        level_m: strip.level,
        pieces: strip.pieces,
        climb_m: climb.map(|x| x as f32),
        work,
        on,
        in_place: false,
        via: c.via.clone(),
        guess: pounds,
    }
}

/// Where the water begins and ends on a stretch that lies in the sea or in a lake. The stations stand up to a hundred metres apart, and what
/// one of them has under it says nothing of where the shore is. As it came, where the land knows of no water there.
pub(super) fn from_shore_to_shore(c: &Case, course: &Course, (from, to): (f64, f64), beyond: f64) -> (f64, f64) {
    const STEP_M: f64 = 2.0;
    let strip = Strip { line: course.line.clone(), level: vec![0.0; course.line.len()], pieces: Vec::new() };
    let wet = |m: f64| matches!(c.land.wet(strip.at(&course.along, m).0), Some(Wet::Sea | Wet::Lake(_)));
    let shore = |mut m: f64, out: f64, other: f64| {
        let end = (m + out * beyond).clamp(0.0, course.long());
        if wet(m) { while (end - m) * out > 0.0 && wet(m) { m += out * STEP_M; } return m.clamp(0.0, course.long()); }
        while (other - m) * out < 0.0 { if wet(m) { return m; } m -= out * STEP_M; }
        f64::NAN
    };
    let (a, b) = (shore(from, -1.0, to), shore(to, 1.0, from));
    if a < b { (a, b) } else { (from, to) }
}

/// By what each station is held. A tunnel has two mouths and a viaduct two ends, and they
/// cost something, so neither comes and goes with every hump of the ground.
fn held_by(c: &Case, st: &[Station], offs: &[f64]) -> Vec<Held> {
    const ALL: [Held; 3] = [Held::Earth, Held::Over, Held::Under];
    let n = st.len();
    let each = st[1].along - st[0].along;
    let worth = 0.5 * c.bill.fill.min(c.bill.dig_soft());
    let worth = if worth.is_finite() { worth } else { 0.0 };
    let costs: Vec<[f64; 3]> = st
        .iter()
        .zip(offs)
        .enumerate()
        .map(|(i, (s, off))| {
            // At its ends every way lies on the ground, and an old bed holds what is on it.
            if i == 0 || i == n - 1 || s.afloat || s.on == Some(How::There) { return [0.0, f64::INFINITY, f64::INFINITY]; }
            let x = c.bill.choices(*off, s.side, &s.look, s.land);
            let mut out = [(x.earth + x.net * worth) * each, f64::INFINITY, f64::INFINITY];
            out[if x.held == Held::Over { 1 } else { 2 }] = x.built * each;
            // Under a river only a tunnel goes.
            if over(c, s, s.look.high + off).is_some_and(|o| o.1 == Cross::Under) { out[0] = f64::INFINITY; }
            // What the search let pass has to stand somehow.
            if out.iter().all(|o| !o.is_finite()) { out[0] = 1.0e12; }
            out
        })
        .collect();
    let turn = |of: usize, at: usize| -> f64 {
        let metre = match ALL[of] {
            Held::Earth => 0.0,
            Held::Over => c.bill.viaduct.map_or(0.0, |v| v.at(offs[at].abs())),
            Held::Under => c.bill.tunnel.map_or(0.0, |t| t.at(-offs[at])),
        };
        metre * PORTAL_M.value / 2.0
    };
    let mut now = costs[0];
    let mut back = vec![[0u8; 3]; n];
    for i in 1..n {
        let mut next = [f64::INFINITY; 3];
        for to in 0..3 {
            for from in 0..3 {
                let change = if from == to { 0.0 } else { turn(from, i - 1) + turn(to, i) };
                let sum = now[from] + change + costs[i][to];
                if sum < next[to] {
                    next[to] = sum;
                    back[i][to] = from as u8;
                }
            }
        }
        now = next;
    }
    let mut at = 0usize;
    let mut out = vec![Held::Earth; n];
    for i in (0..n).rev() {
        out[i] = ALL[at];
        at = back[i][at] as usize;
    }
    out
}

/// Stretches by what holds the line, each station standing for the ground halfway to the
/// next on either side.
fn all_along(st: &[Station], offs: &[f64], held: &[Held], each: f64, long: f64) -> Vec<Run> {
    let mut runs: Vec<(Run, f64, usize)> = Vec::new();
    for (i, s) in st.iter().enumerate() {
        let off = if s.on == Some(How::There) { 0.0 } else { offs[i] };
        let what = match held[i] {
            Held::Over if s.look.deep > 0.0 => PieceWhat::Bridge,
            Held::Over => PieceWhat::Viaduct,
            Held::Under => PieceWhat::Tunnel,
            Held::Earth if off > LEVEL_M => PieceWhat::Bank,
            Held::Earth if off < -LEVEL_M => PieceWhat::Cutting,
            Held::Earth => PieceWhat::Level,
        };
        let high = off.abs() + if what == PieceWhat::Bridge { s.look.deep } else { 0.0 };
        let (from, to) = ((s.along - each / 2.0).max(0.0), (s.along + each / 2.0).min(long));
        match runs.last_mut() {
            Some((r, squares, count)) if r.what == what => {
                r.to = to;
                r.high = r.high.max(high);
                *squares += high * high;
                *count += 1;
            }
            _ => runs.push((Run { what, from, to, high }, high * high, 1)),
        }
    }
    runs.into_iter()
        .map(|(r, squares, count)| match r.what {
            PieceWhat::Level => Run { high: 0.0, ..r },
            // Piers grow with more than their height, so the mean that stands for all of them
            // leans towards the tall ones.
            PieceWhat::Viaduct | PieceWhat::Bridge => Run { high: maths::sqrt(squares / count as f64), ..r },
            _ => r,
        })
        .collect()
}

/// Puts a piece over whatever was there.
fn lay_over(runs: &mut Vec<Run>, new: Run) {
    if new.to <= new.from { return; }
    let mut out = Vec::with_capacity(runs.len() + 2);
    for r in runs.iter() {
        if r.from < new.from { out.push(Run { to: r.to.min(new.from), ..*r }); }
        if r.to > new.to { out.push(Run { from: r.from.max(new.to), ..*r }); }
    }
    out.push(new);
    out.retain(|r| r.to > r.from);
    out.sort_by(|a, b| a.from.total_cmp(&b.from));
    *runs = out;
}

fn with_stations(course: &Course, st: &[Station], levels: &[f64]) -> Strip {
    let mut spots: Vec<(f64, Spot)> = course.along.iter().copied().zip(course.line.iter().copied()).collect();
    for s in st {
        let k = course.along.partition_point(|a| *a < s.along);
        let near = |k: usize| course.along.get(k).is_some_and(|a| (a - s.along).abs() < 3.0);
        if !near(k) && !(k > 0 && near(k - 1)) { spots.push((s.along, s.at)); }
    }
    spots.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut k = 1;
    let mut out = Strip::default();
    for (along, s) in spots {
        while k + 1 < st.len() && st[k].along < along { k += 1; }
        let (a, b) = (&st[k - 1], &st[k]);
        let t = ((along - a.along) / (b.along - a.along).max(0.01)).clamp(0.0, 1.0);
        out.line.push(s);
        out.level.push(in_cm(maths::lerp(levels[k - 1], levels[k], t)));
    }
    out
}

/// Ways of another sort that lie across: a canal has to be bridged by every road it cuts, a
/// railway and a motorway pass over whatever is more than a lane, and over a lane that lies well
/// below them, and a road is taken over a railway. Whoever comes later pays.
fn past_others(c: &Case, course: &Course, strip: &Strip, runs: &mut Vec<Run>) -> f64 {
    // A wire hangs over all of them and a pipe lies under them.
    if c.bill.drapes { return 0.0; }
    let w = c.ways;
    let line = Line(strip.line.clone());
    let along = strip.alongs();
    let boxes = Boxed::of(&line);
    let mine = c.bill.ask.kind;
    let mut pounds = 0.0;
    for id in w.near().links.meeting(&line.bounds()) {
        let l = &w.links[id];
        let Some(k) = w.kinds.get(l.kind) else { continue };
        if l.closed.is_some() || k.natural() || w.joins(mine, l.kind) { continue; }
        if !matches!(k.medium, Medium::Road | Medium::Rail | Medium::Canal) { continue; }
        let by_water = c.bill.locks || k.medium == Medium::Canal;
        let by_a_gate = !by_water && (k.worn || c.bill.kind.worn);
        let bridged = |p: &Piece, m: f64| p.from_m as f64 <= m && m <= p.to_m as f64 && matches!(p.what, PieceWhat::Bridge | PieceWhat::Viaduct | PieceWhat::Tunnel);
        for (here, there) in crossings(&line, &along, &boxes, &l.line) {
            if course.track_at(here).is_some() { continue; }
            let theirs = l.strip();
            let apart = (strip.at(&along, here).1 - theirs.at(&theirs.alongs(), there).1).abs() as f64;
            // Over a line of rails a lane goes on the level, with a gate. But no carter gets up a bank, and where the rails are laid on one they have to have an arch for him.
            // Carts that wear a track across a line that lies there already have nobody who builds them one: they climb to the rails as they can.
            if by_a_gate && (apart <= GATE_M.value || c.bill.bridge.is_none()) { continue; }
            let held = runs.iter().any(|r| r.from <= here && here <= r.to && matches!(r.what, PieceWhat::Bridge | PieceWhat::Viaduct | PieceWhat::Tunnel));
            if held || l.pieces.iter().any(|p| bridged(p, there)) { continue; }
            let high = apart.max(PASSES_M.value);
            let half = c.bill.wide.max(8.0) / 2.0 + ABUT_M.value;
            lay_over(runs, Run { what: PieceWhat::Bridge, from: (here - half).max(0.0), to: (here + half).min(course.long()), high });
            pounds += 2.0 * half * c.bill.bridge.map_or(0.0, |b| b.at(high));
        }
    }
    pounds
}

/// Does the line run inside an outline anywhere from halfway before a station to halfway
/// after it?
fn comes_through(st: &[Station], i: usize, edge: &Ring) -> bool {
    let at = st[i].at;
    let beside = [i.checked_sub(1), Some(i + 1)].into_iter().flatten().filter_map(|k| st.get(k));
    edge.holds(at)
        || beside.map(|o| o.at).any(|o| {
            let n = (at.far(o) / 2.0 / CLOSE_M).ceil().max(1.0) as i32;
            (1..=n).any(|k| edge.holds(at.toward(o, 0.5 * k as f64 / n as f64)))
        })
}

/// Whoever has to be bought out: fields by the measure, houses where the line cuts through
/// their plots, and yards.
fn clears(c: &Case, st: &[Station], held: &[Held], takes: &[f64]) -> Vec<Clears> {
    let land = c.land;
    let mut out = Vec::new();
    let mut by_tract: BTreeMap<TractId, f64> = BTreeMap::new();
    let bought = |i: usize| takes[i] > 0.0 && held[i] != Held::Under && How::is_bought(st[i].on);
    // Where an old track has become a street neither its houses nor their gardens have to go.
    let open: Vec<bool> = (0..st.len()).map(|i| bought(i) && !(st[i].on == Some(How::Worn) && c.is_street(st[i].at))).collect();
    for (i, s) in st.iter().enumerate() {
        if !open[i] { continue; }
        if let Some(t) = land.tract_at(s.at) { *by_tract.entry(t).or_default() += takes[i]; }
    }
    let around = Bounds::of(&st.iter().map(|s| s.at).collect::<Vec<_>>());
    for id in land.sites_in(&around.grown(c.bill.wide), NOW) {
        let site = &land.sites[id];
        if matches!(site.what, SiteUse::Way(_)) { continue; }
        let own = c.ends.iter().any(|e| e.at.far(site.gate) <= OWN_GROUND_M);
        // As closely as its price was asked, or a small yard between two stations would be
        // paid for and never told of.
        let near = site.edge.bounds().grown(st[1].along - st[0].along);
        if !own && (0..st.len()).any(|i| near.holds(st[i].at) && bought(i) && comes_through(st, i, &site.edge)) { out.push(Clears::Site(id)); }
    }
    for id in land.streets_in(&around.grown(PLOTS_M), NOW) {
        let street = &land.streets[id];
        let houses: u32 = street.houses.iter().map(|h| h.count).sum();
        let long = street.line.length_m();
        if houses == 0 || long <= 0.0 { continue; }
        let on_plots: f64 = (0..st.len())
            .filter(|i| open[*i])
            .filter(|i| street.line.nearest(st[*i].at).is_some_and(|n| n.2 > PAVING_M && n.2 < PLOTS_M))
            .map(|i| takes[i])
            .sum();
        let count = (on_plots * houses as f64 / (long * 2.0 * PLOTS_M)).ceil() as u32;
        if on_plots > 0.0 && count > 0 { out.push(Clears::Houses { street: id, count: count.min(houses) }); }
    }
    for (id, m2) in by_tract {
        // Of the ground on which no wall stands the way takes the same part of everybody's.
        let is_open = |u: Use| !matches!(u, Use::Site | Use::Way | Use::Water | Use::Town);
        let t = &land.tracts[id];
        let open: i64 = t.held.iter().filter(|h| is_open(h.what)).map(|h| h.m2).sum();
        if open <= 0 { continue; }
        let part = (m2 / open as f64).min(1.0);
        for h in t.held.iter().filter(|h| is_open(h.what) && h.holder != Party::Nobody) {
            let m2 = (h.m2 as f64 * part).round() as i64;
            if m2 > 0 { out.push(Clears::Field { tract: id, what: h.what, m2, holder: h.holder }); }
        }
    }
    out
}
