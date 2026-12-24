//! How the net gets denser.
//!
//! # A short study
//!
//! **The worry** (Stella, 22 Dec 2026). A town may grow on a very boring bit of land. The
//! first day's cutting follows streams, ridges, rock and soil, and on a plain there are
//! none, so a tract there may be two square kilometres. Then a works, a station and forty
//! streets come to stand on one corner of it, and everything that asks "what is this
//! ground?" gets one answer for the town and for the turnips behind it.
//!
//! **What needs the net to be dense, and what does not.** Three things are wanted, and
//! only one of them is a tract.
//!
//! 1. *To end a railway at a works.* A works has an outline and a gate of its own, to the
//!    centimetre, and the gate is a point on the net of ways. That was so before any tract
//!    was split. So a railway can cross a town, and go between two works, over a tract of
//!    any size. No splitting is needed for it.
//! 2. *To lie somewhere exactly.* Sites, streets, houses and rivers do so already.
//! 3. *To be one kind of ground.* Rent, crop, reach to market and colour on a map are one
//!    figure for a tract. This is what goes wrong when half of it becomes town, and this
//!    alone is what splitting mends.
//!
//! **What sets it off.** Not a size, not a year and not a number of people: a tract is
//! split when a line can be found that puts right enough ground. Take the line, and ask
//! of each half how much of it is built over, and by what. If the halves are alike the
//! line tells nothing. If one is all town and the other all field, then half of the town
//! had been reckoned as standing in the field and the other way round, and that many
//! square metres were in the wrong place. The line that puts most right is taken, if it is
//! at least [`SPLIT_FROM_M2`] (six hectares) and no half is smaller than [`CHILD_M2`]
//! (three). It stops by itself. Once a tract is town all through, or field all through, no
//! line puts anything right, so the middle of a large town is not cut to crumbs. The net
//! is dense along the edge of a town and round large works, and the edge moves outward.
//!
//! A railway by itself does not split anything, since the fields on both sides are still
//! fields. When one side is built up, which is what happens, the railway is the first line
//! tried and is preferred a little, as people prefer a border they can see.
//!
//! **What it costs.** All of this is reckoned and nothing measured. Asking about a tract on
//! which nothing is built is a glance into two drawers, a few millionths of a second. Where
//! something is built, a sum of what stands there says first whether any line could put six
//! hectares right; most tracts that are town through and through, or have one farmyard, stop
//! at that. What is left is looked at properly: a hundred and fifty spots, eight directions,
//! about a third of a thousandth of a second. A region of 1950 may have three thousand such
//! tracts. Asked every year they would take some three thousandths of a second a day, out of
//! the eight there are for everything, and that is too dear for what it is. Asked once in
//! three years, each on a day of its own, or a while after something large was built, they
//! take one. The split itself is about as dear as a look. After it there is one tract more
//! for ever: about a thousand bytes, one more turn a year for whoever farms it, one more
//! line on every page that lists tracts. Four hundred towns may make six thousand, a tenth
//! more than the first day's sixty thousand.
//!
//! **How two histories are still compared.** A tract is never moved, joined or thrown away.
//! When it is split it stays in the table with its outline, and its children say which it
//! was and since when. So:
//!
//! * the first day's tracts are the same in all histories of a region, by number, and every
//!   later tract is inside exactly one of them ([`Land::as_of`] climbs back);
//! * a figure of the finer history is brought to the coarser by adding up children, which
//!   fill their parent to the square centimetre, so nothing is lost or counted twice;
//! * a figure of the coarser history is brought to the finer by taking the parent's, which
//!   is what was known. A map of the difference is thus drawn on the finest pieces both
//!   have in common;
//! * numbers of *children* are not the same in two histories, since they are given in the
//!   order things happen. Their keys come from the parent's key and the half, and so are
//!   the same when both histories split the same tract. Whoever compares, or draws luck,
//!   goes by the key.
//!
//! **What this does badly.** A line has to start and end at corners the outline already
//! has, at most sixty metres apart, so that no neighbour's border moves by a hair. The cut
//! may therefore miss the railway by thirty metres at its ends. Fields have no place inside
//! a tract, so when it is split each half gets the same mixture of plough and meadow, even
//! if one half is the wet one. And tracts that were split for a town that has since gone
//! stay split: a ruined town leaves its net behind as it leaves its streets.
//!
//! **What I would try next.**
//!
//! 1. Run three towns on a plain, on a river and under a hill for three hundred years, and
//!    draw the net every fifty. If one can see it, the rule is wrong.
//! 2. Give fields a side. When a tract is split, put the plough on the drier and flatter
//!    half first. The fine net knows which that is.
//! 3. Split for rent and not for walls: when one half lies ten minutes from a new station
//!    and the other an hour, they are unlike though nothing stands on either. It needs a
//!    figure from `ways`, so it is for whoever asks to say, and [`GroundAct::Split`] takes
//!    any line.
//! 4. Let the unlikeness wanted grow with the number of tracts, if a run ever shows more
//!    than a hundred thousand. I would rather find out why first.
//!
//! [`SPLIT_FROM_M2`]: crate::given::SPLIT_FROM_M2
//! [`CHILD_M2`]: crate::given::CHILD_M2
//! [`GroundAct::Split`]: crate::GroundAct::Split

use crate::given::*;
use crate::shapes::{self, turn};
use crate::{Beside, Holding, Land, Refused, SiteUse, Tract, Use, act, ask};
use base::geo::Bounds;
use base::*;
use serde::{Deserialize, Serialize};

/// A line that would part a tract into two halves unlike each other.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SplitWish {
    pub along: Line,
    /// Square metres that are reckoned in the wrong half as long as it is not split.
    pub wrong_m2: f64,
    pub why: SplitWhy,
}

/// What stands on one side more than on the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SplitWhy { Works, Streets }

// ---------------------------------------------------------------- is it wanted?

/// Kinds of ground that are told apart: open, walled, and by a street.
const OPEN: usize = 0;
const WALLED: usize = 1;
const STREET: usize = 2;

/// Spots looked at in a tract: each stands for about a hectare.
const LOOKS: usize = 150;

pub(crate) fn wanted(land: &Land, tract: TractId) -> Option<SplitWish> {
    let t = land.tracts.get(tract)?;
    if !t.into.is_empty() || (t.area_m2 as f64) < 2.0 * CHILD_M2.value { return None; }
    let around = t.edge.bounds();
    let standing: Vec<SiteId> = land.near.sites.meeting(&around).into_iter()
        .filter(|id| { let s = &land.sites[*id]; s.gone.is_none() && s.on.iter().any(|o| o.0 == tract) })
        .collect();
    let (ways, sites): (Vec<SiteId>, Vec<SiteId>) = standing.into_iter().partition(|id| matches!(land.sites[*id].what, SiteUse::Way(_)));
    let streets: Vec<StreetId> = land.near.streets.meeting(&around.grown(STREET_DEEP_M.value)).into_iter()
        .filter(|id| land.streets[*id].gone.is_none())
        .collect();
    if sites.is_empty() && streets.is_empty() { return None; }

    // Were every kind of ground gathered on a side of its own, how much would a line put
    // right? If that is too little, no real line will do.
    let whole_m2 = t.area_m2 as f64;
    let walled: f64 = sites.iter().flat_map(|id| land.sites[*id].on.iter()).filter(|o| o.0 == tract).map(|o| o.1 as f64).sum();
    let street_m: f64 = streets.iter().map(|id| &land.streets[*id].line).filter(|l| {
        let ends = [l.0.first(), l.0.get(l.0.len() / 2), l.0.last()];
        ends.into_iter().flatten().any(|s| t.edge.holds(*s))
    }).map(|l| l.length_m()).sum();
    // Streets side by side share their gardens, so by their length there is more town than
    // there is; by what the town holds there may be less, if it has not taken it yet. The
    // truth lies between, and the most a line could do is reckoned for the likeliest case.
    let walled = (walled / whole_m2).min(1.0);
    let by_length = (street_m * 2.0 * STREET_DEEP_M.value / whole_m2).min(1.0 - walled);
    let by_holding = (t.m2_of(Use::Town) as f64 / whole_m2).min(by_length);
    let town = ((1.0 - walled) / 2.0).clamp(by_holding, by_length);
    let rest = 1.0 - walled - town;
    if whole_m2 * (1.0 - walled * walled - town * town - rest * rest) < SPLIT_FROM_M2.value { return None; }

    let (spots, each) = shapes::strew(&t.edge, LOOKS);
    let kinds: Vec<usize> = spots.iter().map(|s| {
        if sites.iter().any(|id| land.sites[*id].edge.holds(*s)) { return WALLED; }
        let near = Bounds::of(&[*s]).grown(STREET_DEEP_M.value);
        let by_street = streets.iter().any(|id| {
            let line = &land.streets[*id].line;
            line.bounds().meets(&near) && shapes::off_line_m(line, *s) <= STREET_DEEP_M.value
        });
        if by_street { STREET } else { OPEN }
    }).collect();
    let n = spots.len();
    let mut whole = [0.0f64; 3];
    for k in &kinds { whole[*k] += 1.0; }
    let least = CHILD_M2.value / each.max(1e-9);

    // How many square metres stand on the wrong side, if these are the ones on the left.
    let wrong = |left: &[f64; 3]| -> Option<(f64, SplitWhy)> {
        let here: f64 = left.iter().sum();
        if here < least || n as f64 - here < least { return None; }
        let off = |k: usize| (left[k] - whole[k] * here / n as f64).abs();
        let why = if off(WALLED) >= off(STREET) { SplitWhy::Works } else { SplitWhy::Streets };
        Some(((off(OPEN) + off(WALLED) + off(STREET)) * each, why))
    };

    let mut best: Option<(f64, SplitWish)> = None;
    let mut offer = |worth: f64, wish: SplitWish| {
        if best.as_ref().is_none_or(|b| worth > b.0) { best = Some((worth, wish)); }
    };

    // Along a road or a railway that is there already
    for id in ways {
        let Some(along) = middle_line(&land.sites[id].edge) else { continue };
        let mut left = [0.0f64; 3];
        for (s, k) in spots.iter().zip(&kinds) { if on_left(&along, *s) { left[*k] += 1.0; } }
        if let Some((m2, why)) = wrong(&left) {
            // A border one can see is worth a fifth more than one nobody can.
            if m2 >= SPLIT_FROM_M2.value { offer(m2 * 1.2, SplitWish { along, wrong_m2: m2, why }); }
        }
    }

    // Straight across, in eight directions, at whatever place parts it best
    const WAYS: usize = 8;
    let (mx, my) = t.middle.m();
    for d in 0..WAYS {
        let angle = maths::PI * d as f64 / WAYS as f64;
        let (c, s) = (maths::cos(angle), maths::sin(angle));
        let mut row: Vec<(f64, usize)> = spots.iter().zip(&kinds).map(|(p, k)| {
            let (x, y) = p.m();
            ((x - mx) * c + (y - my) * s, *k)
        }).collect();
        row.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let mut left = [0.0f64; 3];
        let mut found: Option<(f64, SplitWhy, f64)> = None;
        for i in 1..row.len() {
            left[row[i - 1].1] += 1.0;
            if row[i].0 - row[i - 1].0 < 0.01 { continue; }
            if let Some((m2, why)) = wrong(&left) {
                if m2 >= SPLIT_FROM_M2.value && found.is_none_or(|f| m2 > f.0) { found = Some((m2, why, (row[i].0 + row[i - 1].0) / 2.0)); }
            }
        }
        if let Some((m2, why, off)) = found {
            offer(m2, SplitWish { along: bent(t, [mx + c * off, my + s * off], angle + maths::PI / 2.0), wrong_m2: m2, why });
        }
    }
    best.map(|b| b.1)
}

/// The middle of a strip of road, from its outline: the two sides were laid out in pairs.
fn middle_line(strip: &Ring) -> Option<Line> {
    let p = &strip.0;
    let n = p.len();
    if n < 4 || n % 2 != 0 { return None; }
    Some(Line((0..n / 2).map(|i| shapes::halfway(p[i], p[n - 1 - i])).collect()))
}

fn on_left(line: &Line, s: Spot) -> bool {
    let nearest = line.0.windows(2).min_by(|a, b| shapes::off_stretch_m(a[0], a[1], s).total_cmp(&shapes::off_stretch_m(b[0], b[1], s)));
    nearest.is_some_and(|w| turn(w[0], w[1], s) > 0)
}

/// A line right across a tract, straight at large and a little crooked, as a hedge is.
fn bent(t: &Tract, at: [f64; 2], angle: f64) -> Line {
    const PARTS: i64 = 10;
    let b = t.edge.bounds();
    let far = b.lo.far(b.hi);
    let (c, s) = (maths::cos(angle), maths::sin(angle));
    let luck = Chance::new(t.key.0).why("a hedge between two halves");
    Line((-PARTS / 2..=PARTS / 2).map(|i| {
        let along = far * i as f64 / PARTS as f64;
        let aside = far * 0.012 * luck.nth(i).between(-1.0, 1.0);
        Spot::from_m(at[0] + c * along - s * aside, at[1] + s * along + c * aside)
    }).collect())
}

// ---------------------------------------------------------------- the cut

pub(crate) fn split(land: &mut Land, tract: TractId, along: &Line, day: Day) -> Result<Vec<TractId>, Refused> {
    let mut id = tract;
    let t = land.tracts.get(tract).ok_or(Refused::NotHeld)?;
    if !t.into.is_empty() {
        // Split already since somebody asked. The line is for the child it goes through.
        let mut children = Vec::new();
        ask::in_use_of(land, tract, &mut children);
        let longest = children.into_iter()
            .map(|c| (shapes::line_inside_m(along, &land.tracts[c].edge), c))
            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
        id = longest.filter(|l| l.0 > 0.0).ok_or(Refused::Gone)?.1;
    }
    let parent = land.tracts[id].clone();
    let halves = cut(&parent.edge, along).ok_or(Refused::OutsideRegion)?;
    let first = shapes::whole_m2(&halves[0]).clamp(0, parent.area_m2);
    let area = [first, parent.area_m2 - first];
    if area[0] < 1 || area[1] < 1 { return Err(Refused::OutsideRegion); }

    let ids = [land.tracts.next_id(), TractId(land.tracts.next_id().0 + 1)];
    let rivers = rivers_by(land, &parent.edge);
    let banks = [banks(&halves[0], &rivers), banks(&halves[1], &rivers)];
    let (held, sites) = share_held(land, id, &parent, &halves, area, &banks);

    // Who lies beside each half
    let mut beside: [Vec<Beside>; 2] = [Vec::new(), Vec::new()];
    for b in &parent.beside {
        let other = land.tracts[b.tract].edge.clone();
        let mut told = Vec::new();
        for h in 0..2 {
            let common = shapes::shared(&halves[h], &other);
            let border_m = shapes::length_m(&common) as f32;
            if common.is_empty() { continue; }
            let over = between(&common, &rivers);
            beside[h].push(Beside { tract: b.tract, border_m, over });
            told.push(Beside { tract: ids[h], border_m, over });
        }
        let theirs = &mut land.tracts[b.tract].beside;
        theirs.retain(|x| x.tract != id);
        theirs.extend(told);
    }
    let seam = shapes::length_m(&shapes::shared(&halves[0], &halves[1])) as f32;
    for h in 0..2 { beside[h].push(Beside { tract: ids[1 - h], border_m: seam, over: None }); }

    let [left, right] = halves;
    let [held_left, held_right] = held;
    let [beside_left, beside_right] = beside;
    for (h, (edge, held, beside)) in [(left, held_left, beside_left), (right, held_right, beside_right)].into_iter().enumerate() {
        let child = like(land, id, &parent, edge, area[h], held, beside, &banks[h], h as u64, day);
        land.near.put_holders(ids[h], &child);
        land.tracts.add(child);
    }
    land.tracts[id].into = ids.to_vec();
    // The farmhouses stand where the fields are.
    let farmed = ids.map(|h| land.tracts[h].farmed_m2().max(1));
    for h in std::mem::take(&mut land.tracts[id].homes) {
        let of = |n: u32| ((n as i64 * farmed[0] + (farmed[0] + farmed[1]) / 2) / (farmed[0] + farmed[1])) as u32;
        let first = crate::Houses { count: of(h.count), empty: of(h.empty), own: of(h.own), ..h };
        let first = crate::Houses { empty: first.empty.min(first.count), own: first.own.min(first.count - first.empty.min(first.count)), ..first };
        let (empty, count) = (h.empty - first.empty, h.count - first.count);
        let empty = empty.min(count);
        let second = crate::Houses { count, empty, own: (h.own - first.own).min(count - empty), ..h };
        for (t, h) in ids.iter().zip([first, second]) { if h.count > 0 { land.tracts[*t].homes.push(h); } }
    }
    for (site, m2) in sites {
        let on = &mut land.sites[site].on;
        on.retain(|o| o.0 != id);
        for h in 0..2 { if m2[h] > 0 { on.push((ids[h], m2[h])); } }
        if let Some(t) = act::mostly_on(on) { land.sites[site].tract = t; }
    }
    // A way on the bed of another has no ground counted for it, but lies somewhere all the same.
    for site in land.near.sites.meeting(&parent.edge.bounds()) {
        let s = &land.sites[site];
        if s.gone.is_some() || s.tract != id { continue; }
        let in_first = land.tracts[ids[0]].edge.holds(shapes::inner_spot(&s.edge));
        land.sites[site].tract = if in_first { ids[0] } else { ids[1] };
    }
    Ok(ids.to_vec())
}

/// What a half is like: its parent, looked at again where it lies.
#[allow(clippy::too_many_arguments)]
fn like(land: &Land, id: TractId, parent: &Tract, edge: Ring, area_m2: i64, held: Vec<Holding>, beside: Vec<Beside>, banks: &[(ReachId, f64)], half: u64, day: Day) -> Tract {
    let ground = &land.terrain;
    let (spots, _) = shapes::strew(&edge, 30);
    let (mut n, mut high, mut damp, mut soil) = (0.0f64, 0.0, 0.0, 0.0);
    let mut slopes = Vec::with_capacity(spots.len());
    let mut rocks: Vec<(RockId, u32)> = Vec::new();
    for s in &spots {
        let Some(t) = ground.triangle_at(*s) else { continue };
        let Some((d, g)) = ask::damp_and_soil(land, *s) else { continue };
        n += 1.0;
        damp += d;
        soil += g;
        high += ground.height_at(*s).unwrap_or(parent.height_m as f64);
        let [x, y] = ground.leans(t);
        slopes.push(maths::hypot(x, y) as f32);
        for c in ground.triangles[t] {
            let r = ground.rock[c as usize];
            match rocks.iter_mut().find(|x| x.0 == r) {
                Some(x) => x.1 += 1,
                None => rocks.push((r, 1)),
            }
        }
    }
    slopes.sort_by(f32::total_cmp);
    let mean = |x: f64, was: f32| if n > 0.0 { (x / n) as f32 } else { was };
    let height_m = mean(high, parent.height_m);
    let colder = LAPSE_C_KM.value as f32 * (height_m - parent.height_m) / 1000.0;
    let water = ask::lies_under_water(land, parent);
    Tract {
        key: parent.key.and(half + 1),
        middle: shapes::inner_spot(&edge),
        edge,
        area_m2,
        rock: rocks.iter().max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0))).map_or(parent.rock, |r| r.0),
        // Dead water has no soil and no slope to speak of, whatever the bed is like.
        soil: if water { parent.soil } else { mean(soil, parent.soil) },
        slope: slopes.get(slopes.len() / 2).copied().unwrap_or(parent.slope),
        height_m: if water { parent.height_m } else { height_m },
        wet: mean(damp, parent.wet),
        warmth_c: if water { parent.warmth_c } else { parent.warmth_c.map(|w| w - colder) },
        rain_mm: parent.rain_mm,
        river: banks.iter().max_by(|a, b| land.reaches[a.0].wide_m.total_cmp(&land.reaches[b.0].wide_m).then(b.0.cmp(&a.0))).map(|b| b.0),
        by_sea: parent.by_sea && (water || beside.iter().any(|b| land.tracts.get(b.tract).is_some_and(|o| o.by_sea && ask::lies_under_water(land, o)))),
        old_land: parent.old_land,
        beside,
        held,
        homes: Vec::new(),
        from: Some(id),
        since: day,
        into: Vec::new(),
    }
}

// ---------------------------------------------------------------- the outline

/// Cuts an outline in two along a line, exactly. The half to the left of the line comes
/// first. The line is lengthened to reach the outline, and begins and ends at corners the
/// outline has, so nobody else's border changes. None when the line parts nothing.
fn cut(ring: &Ring, along: &Line) -> Option<[Ring; 2]> {
    let p = &ring.0;
    let n = p.len();
    let line = across(ring, along)?;
    let hits = crossings(ring, &line);
    // The longest stretch that runs inside. A line may leave a crooked outline and come in
    // again; one cut is made at a time.
    let (_, first, last) = hits
        .windows(2)
        .filter(|w| ring.holds(at(&line, (w[0].0 + w[1].0) / 2.0)))
        .map(|w| (length_between(&line, w[0].0, w[1].0), w[0], w[1]))
        .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.0.total_cmp(&a.1.0)))?;
    let nearest = |hit: (f64, usize)| {
        let s = at(&line, hit.0);
        let (i, j) = (hit.1, (hit.1 + 1) % n);
        if p[i].far(s) <= p[j].far(s) { i } else { j }
    };
    let (a, b) = (nearest(first), nearest(last));
    let inner = path(&line, first.0, last.0);
    // The way as asked, then plainer ones, then from corners a little further along. In a
    // tract with a narrow neck the first may graze the border.
    for shift in 0..5 {
        for (sa, sb) in shifts(shift) {
            let moved = |i: usize, by: i64| (i as i64 + by).rem_euclid(n as i64) as usize;
            let (a, b) = (moved(a, sa), moved(b, sb));
            for thin in [1usize, 2, usize::MAX] {
                let way: Vec<Spot> = if thin == usize::MAX { Vec::new() } else { inner.iter().copied().skip(thin - 1).step_by(thin).collect() };
                if let Some(halves) = halves(p, a, b, &way) { return Some(halves); }
            }
        }
    }
    None
}

/// Ways to move the two ends round the outline when the farther goes by so many corners.
fn shifts(by: i64) -> Vec<(i64, i64)> {
    let mut out = Vec::new();
    for x in -by..=by {
        for y in -by..=by {
            if x.abs().max(y.abs()) == by { out.push((x, y)); }
        }
    }
    out
}

fn halves(p: &[Spot], a: usize, b: usize, way: &[Spot]) -> Option<[Ring; 2]> {
    if a == b { return None; }
    let n = p.len();
    let round = |from: usize, to: usize| {
        let steps = (to + n - from) % n;
        (0..=steps).map(move |i| p[(from + i) % n])
    };
    // On the left the outline goes from the end of the line back to its beginning, and the
    // line itself closes it. On the right it is the other way about.
    let left: Vec<Spot> = round(b, a).chain(way.iter().copied()).collect();
    let right: Vec<Spot> = round(a, b).chain(way.iter().rev().copied()).collect();
    let halves = [Ring(left), Ring(right)];
    let sound = halves.iter().all(|h| h.0.len() >= 3 && h.twice_area() > 0 && !shapes::tangled(h) && h.0.windows(2).all(|w| w[0] != w[1]));
    sound.then_some(halves)
}

/// The line, long enough to come in on one side of the outline and go out on another.
fn across(ring: &Ring, along: &Line) -> Option<Vec<Spot>> {
    let mut line: Vec<Spot> = Vec::with_capacity(along.0.len() + 2);
    for s in &along.0 { if line.last() != Some(s) { line.push(*s); } }
    if line.len() < 2 { return None; }
    let b = ring.bounds();
    let far = b.lo.far(b.hi) + 10.0;
    let beyond = |from: Spot, to: Spot| to.step(maths::atan2(to.y as f64 - from.y as f64, to.x as f64 - from.x as f64), far);
    if ring.holds(line[0]) { line.insert(0, beyond(line[1], line[0])); }
    let n = line.len();
    if ring.holds(line[n - 1]) { line.push(beyond(line[n - 2], line[n - 1])); }
    Some(line)
}

/// Where a line meets the sides of an outline: how far along, in stretches, and which side.
fn crossings(ring: &Ring, line: &[Spot]) -> Vec<(f64, usize)> {
    let mut hits = Vec::new();
    for (i, w) in line.windows(2).enumerate() {
        for (j, (u, v)) in shapes::sides(ring).enumerate() {
            // A corner that lies on the line is counted to one of its two sides, so that
            // coming in and going out always take turns.
            if (turn(w[0], w[1], u) > 0) == (turn(w[0], w[1], v) > 0) { continue; }
            let (d0, d1) = (turn(u, v, w[0]), turn(u, v, w[1]));
            if (d0 > 0) == (d1 > 0) { continue; }
            hits.push((i as f64 + d0 as f64 / (d0 as f64 - d1 as f64), j));
        }
    }
    hits.sort_by(|a: &(f64, usize), b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    hits
}

/// The spot so many stretches along a line.
fn at(line: &[Spot], along: f64) -> Spot {
    let i = (along.max(0.0) as usize).min(line.len() - 2);
    line[i].toward(line[i + 1], (along - i as f64).clamp(0.0, 1.0))
}

fn length_between(line: &[Spot], from: f64, to: f64) -> f64 {
    let mut last = at(line, from);
    let mut sum = 0.0;
    for i in from.floor() as usize + 1..=to.floor() as usize {
        let s = at(line, i as f64);
        sum += last.far(s);
        last = s;
    }
    sum + last.far(at(line, to))
}

/// Corners for the new border: the line's own and enough between them, but none so near
/// the outline that a third border would come out beside the second.
fn path(line: &[Spot], from: f64, to: f64) -> Vec<Spot> {
    const STEP_M: f64 = 40.0;
    const CLEAR_M: f64 = 12.0;
    let (begin, end) = (at(line, from), at(line, to));
    let mut stops = vec![from];
    stops.extend((from.floor() as usize + 1..=to.floor() as usize).map(|i| i as f64));
    stops.push(to);
    let mut out: Vec<Spot> = Vec::new();
    for w in stops.windows(2) {
        let (a, b) = (at(line, w[0]), at(line, w[1]));
        let parts = (a.far(b) / STEP_M).ceil().max(1.0) as i32;
        for k in 1..=parts {
            let s = a.toward(b, k as f64 / parts as f64);
            if s.far(begin) < CLEAR_M || s.far(end) < CLEAR_M || out.last().is_some_and(|l| l.far(s) < 1.0) { continue; }
            out.push(s);
        }
    }
    out
}

// ---------------------------------------------------------------- what lies where

/// The rivers near an outline, each with its corners in order for looking up.
fn rivers_by(land: &Land, edge: &Ring) -> Vec<(ReachId, Vec<Spot>)> {
    land.near.reaches.meeting(&edge.bounds()).into_iter().map(|r| {
        let mut spots = land.reaches[r].line.0.clone();
        spots.sort_unstable();
        (r, spots)
    }).collect()
}

fn along_m<'a>(stretches: impl Iterator<Item = &'a (Spot, Spot)>, river: &[Spot]) -> f64 {
    stretches.filter(|(p, q)| river.binary_search(p).is_ok() && river.binary_search(q).is_ok()).map(|(p, q)| p.far(*q)).sum()
}

/// Metres of an outline that are the bank of each river.
fn banks(ring: &Ring, rivers: &[(ReachId, Vec<Spot>)]) -> Vec<(ReachId, f64)> {
    let all: Vec<(Spot, Spot)> = shapes::sides(ring).collect();
    rivers.iter().map(|(r, spots)| (*r, along_m(all.iter(), spots))).filter(|b| b.1 > 0.0).collect()
}

/// The river that runs along at least half of a common border.
fn between(common: &[(Spot, Spot)], rivers: &[(ReachId, Vec<Spot>)]) -> Option<ReachId> {
    let whole = shapes::length_m(common);
    rivers.iter()
        .map(|(r, spots)| (*r, along_m(common.iter(), spots)))
        .filter(|b| b.1 > 0.0 && b.1 * 2.0 >= whole)
        .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
        .map(|b| b.0)
}

/// Something with a place, and how much of it lies in each half.
struct Part { what: Use, holder: Party, since: Day, site: Option<SiteId>, m2: [i64; 2] }

type Shared = ([Vec<Holding>; 2], Vec<(SiteId, [i64; 2])>);

/// Shares out who holds what. Walls go where they stand, streets where they run, water
/// along its banks. What has no place of its own fills the rest, in each half in the same
/// mixture. The shares of each half add up to its area, and those of each holder to what
/// they had.
fn share_held(land: &Land, id: TractId, parent: &Tract, halves: &[Ring; 2], area: [i64; 2], banks: &[Vec<(ReachId, f64)>; 2]) -> Shared {
    let larger = if area[0] >= area[1] { 0 } else { 1 };
    let by = |m2: i64, weights: [f64; 2]| -> [i64; 2] {
        if weights[0] + weights[1] > 0.0 {
            let s = share_out(m2, &weights);
            [s[0], s[1]]
        } else if larger == 0 { [m2, 0] } else { [0, m2] }
    };
    let even = [area[0] as f64, area[1] as f64];
    let around = parent.edge.bounds();

    let mut parts: Vec<Part> = Vec::new();
    // By what each site is counted for and not by where it lies: a few metres that were wanting in
    // one tract are found in the next, so a site can stand on a tract that its outline does not
    // touch, and it must not be forgotten there.
    for (s, site) in land.sites.iter() {
        if site.gone.is_some() { continue; }
        let m2: i64 = site.on.iter().filter(|o| o.0 == id).map(|o| o.1).sum();
        if m2 == 0 { continue; }
        let lies = [shapes::common_m2(&halves[0], &site.edge), shapes::common_m2(&halves[1], &site.edge)];
        parts.push(Part { what: act::use_of(site.what), holder: site.holder, since: site.since, site: Some(s), m2: by(m2, lies) });
    }
    let mut open: Vec<(Use, Party, Day, i64)> = Vec::new();
    for h in &parent.held {
        let staked: i64 = parts.iter().filter(|p| p.site.is_some() && p.what == h.what && p.holder == h.holder).map(|p| p.m2[0] + p.m2[1]).sum();
        let rest = h.m2 - staked;
        if rest <= 0 { continue; }
        let lies = match h.what {
            Use::Water => {
                let wide = |b: &Vec<(ReachId, f64)>| b.iter().map(|(r, m)| m * land.reaches[*r].wide_m as f64 / 2.0).sum::<f64>();
                let mut w = [wide(&banks[0]), wide(&banks[1])];
                for p in land.near.ponds.meeting(&around) {
                    for i in 0..2 { w[i] += shapes::common_m2(&halves[i], &land.lakes[p].edge); }
                }
                Some(if w[0] + w[1] > 0.0 { w } else { even })
            }
            Use::Town => {
                let mut w = [0.0f64; 2];
                for s in land.near.streets.meeting(&around) {
                    let street = &land.streets[s];
                    if street.gone.is_some() { continue; }
                    for i in 0..2 { w[i] += shapes::line_inside_m(&street.line, &halves[i]); }
                }
                Some(if w[0] + w[1] > 0.0 { w } else { even })
            }
            _ => None,
        };
        match lies {
            Some(w) => parts.push(Part { what: h.what, holder: h.holder, since: h.since, site: None, m2: by(rest, w) }),
            None => open.push((h.what, h.holder, h.since, rest)),
        }
    }

    // More may want to stand in a half than it has room for: streets on its border, or a
    // metre from rounding. It moves over, gardens first and walls last.
    parts.sort_by_key(|p| p.site.is_some());
    for i in 0..2 {
        let mut over = parts.iter().map(|p| p.m2[i]).sum::<i64>() - area[i];
        for p in &mut parts {
            if over <= 0 { break; }
            let n = over.min(p.m2[i]);
            p.m2[i] -= n;
            p.m2[1 - i] += n;
            over -= n;
        }
    }

    let room = area[0] - parts.iter().map(|p| p.m2[0]).sum::<i64>();
    let all: i64 = open.iter().map(|o| o.3).sum();
    let mut left: Vec<i64> = open.iter().map(|o| (o.3 as i128 * room as i128 / all.max(1) as i128) as i64).collect();
    let mut short = room - left.iter().sum::<i64>();
    for (l, o) in left.iter_mut().zip(&open) {
        let n = short.clamp(0, o.3 - *l);
        *l += n;
        short -= n;
    }

    let mut held: [Vec<Holding>; 2] = [Vec::new(), Vec::new()];
    let mut put = |i: usize, what: Use, holder: Party, since: Day, m2: i64| {
        if m2 <= 0 { return; }
        let list = &mut held[i];
        match list.binary_search_by_key(&(what, holder), |h: &Holding| (h.what, h.holder)) {
            Ok(k) => {
                list[k].m2 += m2;
                list[k].since = list[k].since.min(since);
            }
            Err(k) => list.insert(k, Holding { what, m2, holder, since }),
        }
    };
    for p in &parts { for i in 0..2 { put(i, p.what, p.holder, p.since, p.m2[i]); } }
    for (o, l) in open.iter().zip(&left) {
        put(0, o.0, o.1, o.2, *l);
        put(1, o.0, o.1, o.2, o.3 - l);
    }
    let sites = parts.iter().filter_map(|p| p.site.map(|s| (s, p.m2))).collect();
    (held, sites)
}
