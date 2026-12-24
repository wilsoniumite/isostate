//! What it takes to make ground ready: earth cut and filled, piles, walls, drains, and
//! who stands there. Amounts only. Hours are reckoned here for one purpose, to find the
//! level at which the least work is done; what the work costs is for `cost` to say.

use crate::ask;
use crate::given::*;
use crate::{Clears, GroundWork, Land, Party, SiteUse, Use, shapes};
use base::*;
use facts::Catalogue;

/// How many spots of a plot are looked at. A hundred find the earth to within a few
/// parts in a hundred.
const LOOKS: usize = 110;

/// One spot of a plot, and the ground under it.
struct Look { at: Spot, high: f64, cover: f64, rock: RockId, damp: f64 }

/// What a rock is to a digger.
struct Digging { hours: f64, bears: f64 }

fn digging(all: &Catalogue, rock: RockId) -> Digging {
    all.rocks.get(rock).map_or(Digging { hours: 3.0, bears: SOFT_BEARS.value }, |r| Digging { hours: r.dig_hours_m3.max(0.1), bears: r.bears_t_m2.max(0.1) })
}

/// What lies loose over the rock is dug like the loosest ground there is.
pub(crate) fn loosest(all: &Catalogue) -> Option<RockId> {
    all.rocks.iter().min_by(|a, b| a.1.dig_hours_m3.total_cmp(&b.1.dig_hours_m3).then(a.0.cmp(&b.0))).map(|r| r.0)
}

pub(crate) fn ground_work(land: &Land, edge: &Ring, weighs_t_m2: f64, all: &Catalogue) -> GroundWork {
    let Some(edge) = shapes::tidy(edge) else { return GroundWork::default() };
    let (spots, each) = shapes::strew(&edge, LOOKS);
    let looks: Vec<Look> = spots
        .iter()
        .filter_map(|at| {
            let u = ask::under(land, *at)?;
            let damp = ask::damp_and_soil(land, *at).map_or(0.0, |d| d.0);
            Some(Look { at: *at, high: u.height_m as f64, cover: u.cover_m as f64, rock: u.rock, damp })
        })
        .collect();
    if looks.is_empty() { return GroundWork::default(); }
    let loose = loosest(all);
    let hours_of: Vec<[f64; 2]> = looks
        .iter()
        .map(|l| {
            let rock = digging(all, l.rock).hours;
            [loose.map_or(rock, |r| digging(all, r).hours.min(rock)), rock]
        })
        .collect();

    let dug_near = loose.map_or(0.0, |r| digging(all, r).hours);
    // The best level: the least hours for digging, filling, and carting what is over.
    let hours_at = |level: f64| {
        let (mut hours, mut cut, mut fill) = (0.0, 0.0, 0.0);
        for (l, h) in looks.iter().zip(&hours_of) {
            let off = l.high - level;
            if off > 0.0 {
                let soft = off.min(l.cover);
                hours += soft * h[0] + (off - soft) * h[1];
                cut += off;
            } else {
                hours -= off * FILL_HOURS.value;
                fill -= off;
            }
        }
        // What the bank lacks has to be dug somewhere else.
        (hours + (cut - fill).abs() * FILL_T_M3.value * OVER_HOURS_T.value + (fill - cut).max(0.0) * dug_near) * each
    };
    let (mut lo, mut hi) = looks.iter().fold((f64::MAX, f64::MIN), |(lo, hi), l| (lo.min(l.high), hi.max(l.high)));
    // Either way from the best level the hours only grow, so a third can be dropped each time.
    for _ in 0..24 {
        if hi - lo < 0.02 { break; }
        let (a, b) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
        if hours_at(a) <= hours_at(b) { hi = b } else { lo = a }
    }
    let level = (lo + hi) / 2.0;

    // The amounts at that level
    let mut work = GroundWork { level_m: level as f32, ..GroundWork::default() };
    let (mut cut, mut fill) = (0.0f64, 0.0f64);
    let (mut from, mut to) = ([0.0f64; 2], [0.0f64; 2]);
    let mut by_rock: Vec<(RockId, f64)> = Vec::new();
    let mut add = |rock: RockId, m3: f64| {
        if m3 <= 0.0 { return; }
        match by_rock.iter_mut().find(|r| r.0 == rock) {
            Some(r) => r.1 += m3,
            None => by_rock.push((rock, m3)),
        }
    };
    for l in &looks {
        let off = (l.high - level) * each;
        let (x, y) = l.at.m();
        if off > 0.0 {
            let soft = off.min(l.cover * each);
            add(loose.unwrap_or(l.rock), soft);
            add(l.rock, off - soft);
            cut += off;
            from = [from[0] + x * off, from[1] + y * off];
        } else {
            fill -= off;
            to = [to[0] - x * off, to[1] - y * off];
        }
    }
    by_rock.sort_by_key(|r| r.0);
    work.cut_m3 = by_rock;
    work.fill_m3 = fill;
    if cut > 0.0 && fill > 0.0 {
        work.carried_m = maths::hypot(from[0] / cut - to[0] / fill, from[1] / cut - to[1] / fill);
    }
    work.over_t = (cut - fill).abs() * FILL_T_M3.value;

    // Piles, where the ground under the floor gives way under the weight. They go down to
    // the rock, or as far as their own sides can hold them, whichever is less.
    if weighs_t_m2 > 0.0 {
        for l in &looks {
            let off = l.high - level;
            // Loose ground left under the floor, and filling on top of it.
            let soft = (l.cover - off).max(0.0);
            if soft < 0.5 { continue; }
            let firm = loose.map_or(SOFT_BEARS.value, |r| digging(all, r).bears);
            // Wet ground carries half as much, and filling no more than wet ground.
            let bears = if off < 0.0 || l.damp > DRAIN_FROM.value { firm / 2.0 } else { firm };
            if weighs_t_m2 <= bears.min(digging(all, l.rock).bears) { continue; }
            let long = soft.min(PILE_T.value / PILE_T_M.value);
            work.piles_m += weighs_t_m2 * each / PILE_T.value * long;
        }
    }

    // Walls, where the step at the edge is too high for a bank.
    let round = edge.round_m();
    let step = (round / 48.0).max(2.0);
    let mut walls: Vec<(f64, f64)> = Vec::new();
    for (a, b) in shapes::sides(&edge) {
        let long = a.far(b);
        let n = (long / step).ceil().max(1.0) as i32;
        for i in 0..n {
            let at = a.toward(b, (i as f64 + 0.5) / n as f64);
            let high = (ask::height(land, at) - level).abs();
            if high < WALL_FROM_M.value { continue; }
            // By whole metres of height: a mason does not ask closer.
            let high = high.round().max(1.0);
            match walls.iter_mut().find(|w| w.0 == high) {
                Some(w) => w.1 += long / n as f64,
                None => walls.push((high, long / n as f64)),
            }
        }
    }
    walls.sort_by(|a, b| a.0.total_cmp(&b.0));
    work.walls_m = walls;

    work.drained_m2 = looks.iter().filter(|l| l.damp > DRAIN_FROM.value).count() as f64 * each;
    work.clears = clears(land, &edge);
    work
}

/// The outline as it is reckoned with, if any ground of the region lies in it.
fn on_the_sheet(land: &Land, edge: &Ring) -> Option<Ring> {
    let edge = shapes::tidy(edge)?;
    shapes::strew(&edge, LOOKS).0.into_iter().any(|at| ask::under(land, at).is_some()).then_some(edge)
}

/// The same as [`ground_work`] tells, for whoever moves no earth.
pub(crate) fn only_clears(land: &Land, edge: &Ring) -> Vec<Clears> { on_the_sheet(land, edge).map_or_else(Vec::new, |edge| clears(land, &edge)) }

/// Of those only whose fields it takes.
pub(crate) fn only_fields(land: &Land, edge: &Ring) -> Vec<Clears> {
    let mut out = Vec::new();
    if let Some(edge) = on_the_sheet(land, edge) { fields(land, &edge, &mut out); }
    out
}

/// Whoever would have to go.
fn clears(land: &Land, edge: &Ring) -> Vec<Clears> {
    let mut out = Vec::new();
    let near = land.near.sites.meeting(&edge.bounds());
    for id in near {
        let s = &land.sites[id];
        if s.gone.is_none() && shapes::common_m2(edge, &s.edge) > 0.5 { out.push(Clears::Site(id)); }
    }
    let beside = edge.bounds().grown(DEEPEST_M);
    for id in land.near.streets.meeting(&beside) {
        let s = &land.streets[id];
        if s.gone.is_some() || s.houses.is_empty() { continue; }
        let share = street_share(land, id, edge);
        let count: u32 = s.houses.iter().map(|h| h.count).sum();
        let gone = (count as f64 * share).ceil() as u32;
        if gone > 0 { out.push(Clears::Houses { street: id, count: gone.min(count) }); }
    }
    fields(land, edge, &mut out);
    out
}

fn fields(land: &Land, edge: &Ring, out: &mut Vec<Clears>) {
    for id in ask::tracts_in(land, edge) {
        let t = &land.tracts[id];
        let common = shapes::common_m2(edge, &t.edge);
        // Of the ground in a tract that no wall stands on, the plot takes the same part of
        // everybody's.
        let open: i64 = t.held.iter().filter(|h| is_open(h.what)).map(|h| h.m2).sum();
        if open <= 0 { continue; }
        let part = (common / open as f64).min(1.0);
        for h in &t.held {
            if h.holder == Party::Nobody || !is_open(h.what) { continue; }
            let m2 = (h.m2 as f64 * part).round() as i64;
            if m2 > 0 { out.push(Clears::Field { tract: id, what: h.what, m2, holder: h.holder }); }
        }
    }
}

/// Ground that is used by the measure and has no outline of its own.
pub(crate) fn is_open(what: Use) -> bool { !matches!(what, Use::Site | Use::Way | Use::Water | Use::Town) }

/// No plot reaches further back from its street than this.
pub(crate) const DEEPEST_M: f64 = 120.0;

/// What part of a street's houses stands on some ground: by how much of the plots on
/// both sides of the street the ground covers.
pub(crate) fn street_share(land: &Land, street: StreetId, edge: &Ring) -> f64 {
    let s = &land.streets[street];
    let (mut looks, mut hits) = (0u32, 0u32);
    for w in s.line.0.windows(2) {
        let n = (w[0].far(w[1]) / 10.0).ceil().max(1.0) as i32;
        let along = maths::atan2(w[1].y as f64 - w[0].y as f64, w[1].x as f64 - w[0].x as f64);
        for i in 0..n {
            let at = w[0].toward(w[1], (i as f64 + 0.5) / n as f64);
            for aside in [-0.7, -0.3, 0.3, 0.7f64] {
                looks += 1;
                let far = s.half_m as f64 + aside.abs() * s.deep_m as f64;
                if edge.holds(at.step(along + maths::PI / 2.0, far * aside.signum())) { hits += 1; }
            }
        }
    }
    if looks == 0 { 0.0 } else { hits as f64 / looks as f64 }
}

/// Hours to carry a cubic metre of earth so far: a stage by barrow, and what is left by cart.
pub fn carry_hours(givens: &Givens, metres: f64) -> f64 {
    let wheeled = metres.clamp(0.0, givens.get(&STAGE_M));
    (wheeled * givens.get(&WHEEL_HOURS) + (metres - wheeled).max(0.0) * givens.get(&CART_HOURS)) / 100.0
}

/// Hours of work in all this, to put plots in order.
pub(crate) fn hours(work: &GroundWork, all: &Catalogue, mine: Option<Party>, land: &Land) -> f64 {
    let cut: f64 = work.cut_m3.iter().map(|(r, m3)| digging(all, *r).hours * m3).sum();
    let cut_m3: f64 = work.cut_m3.iter().map(|c| c.1).sum();
    let carried = cut_m3.min(work.fill_m3) * carry_hours(&Givens::default(), work.carried_m);
    // A wall twice as high has to be twice as thick at its foot.
    let walls: f64 = work.walls_m.iter().map(|(high, long)| high * long * WALL_HOURS_M2.value * high.max(1.0)).sum();
    let clears: f64 = work
        .clears
        .iter()
        .map(|c| match c {
            Clears::Houses { count, .. } => *count as f64 * HOUSE_HOURS.value,
            // Nobody can be made to take down a works; what is one's own comes down.
            Clears::Site(id) if mine != Some(land.sites[*id].holder) && !matches!(land.sites[*id].what, SiteUse::Way(_)) => f64::INFINITY,
            Clears::Site(_) | Clears::Field { .. } => 0.0,
        })
        .sum();
    let dug_near = loosest(all).map_or(0.0, |r| digging(all, r).hours);
    cut + work.fill_m3 * FILL_HOURS.value
        + carried
        + (work.fill_m3 - cut_m3).max(0.0) * dug_near
        + walls
        + work.over_t * OVER_HOURS_T.value
        + work.piles_m * PILE_HOURS_M.value
        + work.drained_m2 * DRAIN_HOURS.value
        + clears
}
