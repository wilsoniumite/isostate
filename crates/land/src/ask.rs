//! What a spot is like, what lies below it and what stands near it.

use crate::finder::weights;
use crate::given::*;
use crate::{Land, Shape, SiteUse, Tract, Under, Wet, shapes};
use base::geo::Bounds;
use base::*;
use planet::Layer;

/// The corner of a triangle that counts most at a spot, whose rock it takes, and how much
/// each of the three counts.
fn corner_at(land: &Land, triangle: usize, at: Spot) -> (usize, [f64; 3]) {
    let t = &land.terrain.triangles[triangle];
    let w = weights(&land.terrain.points, t, at);
    let k = if w[0] >= w[1] && w[0] >= w[2] { 0 } else if w[1] >= w[2] { 1 } else { 2 };
    (t[k] as usize, w)
}

fn blend(land: &Land, triangle: usize, w: [f64; 3], of: impl Fn(usize) -> f64) -> f64 {
    let t = land.terrain.triangles[triangle];
    w[0] * of(t[0] as usize) + w[1] * of(t[1] as usize) + w[2] * of(t[2] as usize)
}

pub(crate) fn under(land: &Land, at: Spot) -> Option<Under> { seen(land, at).map(|s| s.0) }

/// The same, and how much water there is in the ground, 0 to 1.
pub(crate) fn under_and_damp(land: &Land, at: Spot) -> Option<(Under, f64)> {
    let (under, triangle, w) = seen(land, at)?;
    Some((under, blend(land, triangle, w, |v| land.terrain.damp[v] as f64 / 255.0)))
}

/// What a spot is like, with the triangle on which it lies and how much each of its corners counts.
fn seen(land: &Land, at: Spot) -> Option<(Under, usize, [f64; 3])> {
    let triangle = land.terrain.triangle_at(at);
    let tract = tract_in(land, triangle, at)?;
    let triangle = triangle?;
    let (corner, w) = corner_at(land, triangle, at);
    let natural = blend(land, triangle, w, |v| land.terrain.height_m[v] as f64);
    let (height, level) = shaped(land, at, natural);
    let [x, y] = if level { [0.0, 0.0] } else { land.terrain.leans(triangle) };
    // What was cut away is gone from the cover first; what was filled lies on top of it.
    let cover = (blend(land, triangle, w, |v| land.terrain.cover_m[v] as f64) + height - natural).max(0.0);
    let under = Under {
        tract,
        height_m: height as f32,
        slope: maths::hypot(x, y) as f32,
        falls_to: if x == 0.0 && y == 0.0 { 0.0 } else { maths::atan2(-y, -x) as f32 },
        rock: land.terrain.rock[corner],
        cover_m: cover as f32,
        wet: wet_at(land, at, triangle, height),
    };
    Some((under, triangle, w))
}

pub(crate) fn wet(land: &Land, at: Spot) -> Option<Wet> {
    let triangle = land.terrain.triangle_at(at)?;
    if land.terrain.tract[triangle] == crate::Terrain::NOWHERE { return None; }
    Some(wet_at(land, at, triangle, shaped(land, at, land.terrain.height_on(triangle, at)).0))
}

/// Water in the ground and goodness of the soil at a spot, 0 to 1.
pub(crate) fn damp_and_soil(land: &Land, at: Spot) -> Option<(f64, f64)> {
    let triangle = land.terrain.triangle_at(at)?;
    let (_, w) = corner_at(land, triangle, at);
    let of = |list: &[u8]| blend(land, triangle, w, |v| list[v] as f64 / 255.0);
    Some((of(&land.terrain.damp), of(&land.terrain.soil)))
}

fn wet_at(land: &Land, at: Spot, triangle: usize, height: f64) -> Wet {
    for id in land.near.ponds.at(at) {
        let p = &land.lakes[*id];
        if height < p.level_m as f64 && p.edge.holds(at) { return Wet::Lake(*id); }
    }
    for c in land.terrain.triangles[triangle] {
        match land.terrain.water[c as usize] {
            Wet::Sea if height < 0.0 => return Wet::Sea,
            Wet::Lake(id) if height < land.lakes[id].level_m as f64 => return Wet::Lake(id),
            _ => {}
        }
    }
    for id in land.near.reaches.at(at) {
        let r = &land.reaches[*id];
        if shapes::is_within_m(&r.line, at, r.bed_m() as f64 / 2.0) { return Wet::River(*id); }
    }
    Wet::Dry
}

pub(crate) fn height(land: &Land, at: Spot) -> f64 {
    let Some(natural) = land.terrain.height_at(at) else { return 0.0 };
    shaped(land, at, natural).0
}

/// What people have made of a height, in the order they did it, and whether the spot was
/// made level.
fn shaped(land: &Land, at: Spot, natural: f64) -> (f64, bool) {
    let mut h = natural;
    let mut level = false;
    for (i, reaches) in land.near.shaped.at(at) {
        if !reaches.holds(at) { continue; }
        let s = &land.shaped[*i as usize];
        let inside = s.edge.holds(at);
        match s.to {
            Shape::Level(to) if inside => {
                h = to as f64;
                level = true;
            }
            // Round a level place the ground is brought up or down to it by a bank. Where
            // somebody levelled ground before, there is a wall instead.
            Shape::Level(to) if !level => {
                let room = shapes::off_edge_m(&s.edge, at) / BATTER.value;
                h = h.clamp(to as f64 - room, to as f64 + room);
            }
            Shape::Raise(by) if inside => h += by as f64,
            Shape::Smooth if inside => {
                // As high as the land round about is in the mean.
                const ROUND_M: f64 = 60.0;
                let (mut sum, mut n) = (h, 1.0);
                for k in 0..8 {
                    if let Some(o) = land.terrain.height_at(at.step(maths::TAU * k as f64 / 8.0, ROUND_M)) {
                        // Only the lie of the land is evened, not what was dug before.
                        sum += o + (h - natural);
                        n += 1.0;
                    }
                }
                h = sum / n;
            }
            _ => {}
        }
    }
    (h, level)
}

// ---------------------------------------------------------------- tracts

/// Was this open water before anybody came? Asked of the ground and not of who holds it,
/// so a harbour or a mole on it changes nothing.
pub(crate) fn lies_under_water(land: &Land, t: &Tract) -> bool {
    let Some(k) = land.terrain.triangle_at(t.middle) else { return false };
    let mean = land.terrain.heights(k).iter().sum::<f64>() / 3.0;
    land.terrain.triangles[k].iter().any(|c| match land.terrain.water[*c as usize] {
        Wet::Sea => mean < 0.0,
        Wet::Lake(l) => mean < land.lakes[l].level_m as f64,
        _ => false,
    })
}

pub(crate) fn tract_at(land: &Land, at: Spot) -> Option<TractId> { tract_in(land, land.terrain.triangle_at(at), at) }

/// The same for whoever knows already on which triangle a spot lies, if there is one.
fn tract_in(land: &Land, triangle: Option<usize>, at: Spot) -> Option<TractId> {
    let first = triangle.map(|t| land.terrain.tract[t]).filter(|id| land.tracts.get(*id).is_some_and(|t| t.edge.holds(at)));
    // Smoothing took a little off some triangles and gave it to the neighbour.
    let first = first.or_else(|| land.near.tracts.at(at).iter().copied().find(|id| land.tracts[*id].edge.holds(at)))?;
    Some(youngest(land, first, at))
}

/// The child of a child of a tract that a spot lies in.
pub(crate) fn youngest(land: &Land, tract: TractId, at: Spot) -> TractId {
    let mut id = tract;
    loop {
        let into = &land.tracts[id].into;
        let Some(any) = into.first() else { return id };
        id = into.iter().copied().find(|c| land.tracts[*c].edge.holds(at)).unwrap_or(*any);
    }
}

/// Everything in use that came of a tract; itself if it was never split.
pub(crate) fn in_use_of(land: &Land, tract: TractId, out: &mut Vec<TractId>) {
    match land.tracts.get(tract) {
        Some(t) if t.into.is_empty() => out.push(tract),
        Some(t) => for c in &t.into { in_use_of(land, *c, out); },
        None => {}
    }
}

pub(crate) fn tracts_in(land: &Land, edge: &Ring) -> Vec<TractId> {
    fn look(land: &Land, id: TractId, edge: &Ring, out: &mut Vec<TractId>) {
        let t: &Tract = &land.tracts[id];
        if !shapes::meet(&t.edge, edge) { return; }
        if t.into.is_empty() { out.push(id); }
        for c in &t.into { look(land, *c, edge, out); }
    }
    let mut out = Vec::new();
    for id in land.near.tracts.meeting(&edge.bounds()) { look(land, id, edge, &mut out); }
    out.sort_unstable();
    out
}

pub(crate) fn as_of(land: &Land, tract: TractId, day: Day) -> TractId {
    let mut id = tract;
    while let Some(t) = land.tracts.get(id) {
        match t.from {
            Some(parent) if t.since > day => id = parent,
            _ => break,
        }
    }
    id
}

// ---------------------------------------------------------------- what stands there

pub(crate) fn sites_in(land: &Land, around: &Bounds, day: Day) -> Vec<SiteId> {
    let ring = shapes::box_ring(around);
    let mut out = land.near.sites.meeting(around);
    out.retain(|id| {
        let s = &land.sites[*id];
        s.since <= day && s.gone.is_none_or(|g| g > day) && shapes::meet(&s.edge, &ring)
    });
    out
}

pub(crate) fn streets_in(land: &Land, around: &Bounds, day: Day) -> Vec<StreetId> {
    let ring = shapes::box_ring(around);
    let mut out = land.near.streets.meeting(around);
    out.retain(|id| {
        let s = &land.streets[*id];
        s.laid <= day && s.gone.is_none_or(|g| g > day) && shapes::line_meets(&s.line, &ring)
    });
    out
}

/// Two yards may have a wall in common, and outlines are whole centimetres.
const WALL_M2: f64 = 0.5;
/// A road comes up to a gate, and there a corner of it lies over the wall: so near to the
/// gate, and so much.
const AT_GATE_M: f64 = 12.0;
const AT_GATE_M2: f64 = 50.0;

/// How many square metres a way and a yard with this gate may have in common.
pub(crate) fn may_share_m2(way: &Ring, gate: Spot) -> f64 {
    if way.holds(gate) || shapes::off_edge_m(way, gate) <= AT_GATE_M { AT_GATE_M2 } else { WALL_M2 }
}

/// The first standing site on this ground that whoever asks may not build over. Two ways
/// may cross, by a bridge or on the level, and a way may come to a gate; nothing else may
/// share ground.
pub(crate) fn stands_on(land: &Land, edge: &Ring, what: Option<SiteUse>, but: impl Fn(SiteId) -> bool) -> Option<SiteId> {
    let way = matches!(what, Some(SiteUse::Way(_)));
    land.near.sites.meeting(&edge.bounds()).into_iter().find(|id| {
        let s = &land.sites[*id];
        if s.gone.is_some() || but(*id) || (way && matches!(s.what, SiteUse::Way(_))) { return false; }
        let common = shapes::common_m2(edge, &s.edge);
        common > WALL_M2 && !(way && common <= may_share_m2(edge, s.gate))
    })
}

// ---------------------------------------------------------------- water

pub(crate) fn river_from(land: &Land, at: Spot) -> Option<(ReachId, f64)> {
    land.near.reaches.nearest(at, |r| Some(from_bank(land, r, at)))
}

pub(crate) fn from_bank(land: &Land, reach: ReachId, at: Spot) -> f64 {
    let r = &land.reaches[reach];
    (shapes::off_line_m(&r.line, at) - r.bed_m() as f64 / 2.0).max(0.0)
}

/// An outline as far as one gets from a spot inside it with dry feet: each corner that lies beyond a bank comes back to it, and where a side runs
/// through water it is led along the bank. None where the spot itself lies in water.
pub(crate) fn up_to_the_water(land: &Land, from: Spot, edge: &Ring) -> Option<Ring> {
    /// How close to the bank one goes, how long a side may be that nobody looks along, and how often one is halved. Where the bank hides the far end of a side from the near one it
    /// does not become shorter by that, and one halved it for ever.
    const STEP_M: f64 = 1.0;
    const SIDE_M: f64 = 25.0;
    const HALVED: usize = 8;
    let dry = |at: Spot| wet(land, at).is_none_or(|w| w == Wet::Dry);
    if !dry(from) { return None; }
    let around = edge.bounds();
    let rivers = land.near.reaches.meeting(&around);
    let still = !land.near.shore.meeting(&around).is_empty() || !land.near.ponds.meeting(&around).is_empty();
    if rivers.is_empty() && !still { return Some(edge.clone()); }
    // So far one goes without looking down: to a step before the nearest river. Where there is a lake or the sea every step is looked at.
    let sure_m = |at: Spot| if still { STEP_M } else { rivers.iter().map(|r| from_bank(land, *r, at) - STEP_M).fold(f64::MAX, f64::min).max(STEP_M) };
    let back = |to: Spot| {
        let long = from.far(to);
        let (mut gone, mut last) = (0.0, from);
        while gone < long {
            gone = (gone + sure_m(last)).min(long);
            let at = from.toward(to, gone / long);
            if !dry(at) { return Some(last); }
            last = at;
        }
        None
    };
    fn along(a: Spot, b: Spot, halved: usize, back: &dyn Fn(Spot) -> Option<Spot>, out: &mut Vec<Spot>) {
        if a.far(b) < SIDE_M || halved == HALVED { return; }
        let middle = shapes::halfway(a, b);
        let m = back(middle);
        along(a, m.unwrap_or(middle), halved + 1, back, out);
        out.extend(m);
        along(m.unwrap_or(middle), b, halved + 1, back, out);
    }
    let corners: Vec<Spot> = edge.0.iter().map(|s| back(*s).unwrap_or(*s)).collect();
    let mut out = Vec::with_capacity(corners.len());
    for (i, a) in corners.iter().enumerate() {
        out.push(*a);
        along(*a, corners[(i + 1) % corners.len()], 0, &back, &mut out);
    }
    Some(Ring(out))
}

/// The same outline moved outward from its middle until it holds so many square metres. It stops at the water, and what a bank keeps from it on one side it takes on the
/// others. None where that gives it nothing.
pub(crate) fn widened(land: &Land, edge: &Ring, m2: f64) -> Option<Ring> {
    /// So often one sees what the bank has left of it.
    const TRIES: usize = 4;
    let middle = edge.middle();
    let mut out = edge.clone();
    for _ in 0..TRIES {
        let wider = maths::sqrt(m2 / out.area_m2().max(1.0));
        let next = up_to_the_water(land, middle, &Ring(out.0.iter().map(|s| middle.toward(*s, wider)).collect()))?;
        // In a narrow bend one does not see all of it from the middle, and it can come out less than it was. Then the fence stays where it stands.
        if next.area_m2() <= out.area_m2() { break; }
        out = next;
        if out.area_m2() > m2 * 0.99 { break; }
    }
    (out.area_m2() > edge.area_m2()).then_some(out)
}

/// Does a river run through this ground?
pub(crate) fn river_through(land: &Land, edge: &Ring) -> bool { land.near.reaches.meeting(&edge.bounds()).into_iter().any(|r| shapes::line_meets(&land.reaches[r].line, edge)) }

pub(crate) fn carries_boats(land: &Land, reach: ReachId) -> bool {
    let r = &land.reaches[reach];
    r.deep_m as f64 >= BOATS_DEEP_M.value && r.wide_m as f64 >= BOATS_WIDE_M.value
}

pub(crate) fn boats_within(land: &Land, at: Spot, most_m: f64) -> Option<(Wet, f64)> {
    let river = land.near.reaches.nearest_within(at, most_m, |r| carries_boats(land, r).then(|| from_bank(land, r, at)));
    let shore = land.near.shore.nearest_within(at, most_m, |s| Some(s.far(at)));
    let of_shore = |s: Spot| {
        // The shore is an outline of the net: ask a corner of the triangle there.
        let t = land.terrain.triangle_at(s)?;
        land.terrain.triangles[t].iter().map(|c| land.terrain.water[*c as usize]).find(|w| matches!(w, Wet::Sea | Wet::Lake(_)))
    };
    let found = match (river, shore) {
        (Some((r, a)), Some((_, b))) if a <= b => Some((Wet::River(r), a)),
        (_, Some((s, b))) => Some((of_shore(s).unwrap_or(Wet::Sea), b)),
        (Some((r, a)), None) => Some((Wet::River(r), a)),
        (None, None) => None,
    };
    found.filter(|f| f.1 <= most_m)
}

// ---------------------------------------------------------------- below

/// The spot over the middle of a bed, on the sheet or beyond it.
pub(crate) fn middle_of(bed: &planet::Bed, edge: &Ring, region: &planet::Region, radius_km: f64) -> Spot { region.to_spot(bed.middle, radius_km).unwrap_or_else(|| edge.middle()) }

pub(crate) fn lode_top_m(land: &Land, bed: BedId, at: Spot) -> Option<f64> {
    let l = land.beds.get(bed)?;
    // A heap lies on whatever ground there is.
    if l.heap.is_some() { return Some(0.0); }
    let middle = middle_of(&l.bed, &l.edge, &land.region, land.radius_km);
    let ((ax, ay), (mx, my)) = (at.km(), middle.km());
    let dips_to = l.bed.dips_to as f64;
    let along_km = (ax - mx) * maths::cos(dips_to) + (ay - my) * maths::sin(dips_to);
    // The bed is a tilted sheet; the hills above it are not.
    let top = l.level_m - l.bed.dips_m_km as f64 * along_km;
    Some((height(land, at) - top).max(0.0))
}

pub(crate) fn layers(land: &Land, at: Spot) -> Vec<Layer> {
    let strata = &land.terrain.strata;
    let Some(t) = strata.finder.find(&strata.points, &strata.triangles, at) else { return Vec::new() };
    let corners = strata.triangles[t];
    let w = weights(&strata.points, &corners, at);
    // Each layer is known by its age, its rock and which of its like it is. Where a column
    // lacks it, it has no thickness there, and so it thins out towards that column.
    let mut all: Vec<(u8, usize, RockId, f64)> = Vec::new();
    for (k, c) in corners.iter().enumerate() {
        let column = &strata.layers[*c as usize];
        // Where the layer above this one was put.
        let mut last: Option<usize> = None;
        for (i, l) in column.iter().enumerate() {
            let nth = column[..i].iter().filter(|o| o.age == l.age && o.rock == l.rock).count();
            let thick = (l.to_m - l.from_m).max(0.0) as f64 * w[k].max(0.0);
            let known = all.iter().position(|a| a.0 == l.age && a.1 == nth && a.2 == l.rock);
            let place = known.unwrap_or_else(|| {
                // Below what lies above it here, and below everything younger.
                (last.map_or(0, |p| p + 1)..all.len()).find(|p| all[*p].0 <= l.age).unwrap_or(all.len())
            });
            if known.is_some() { all[place].3 += thick; } else { all.insert(place, (l.age, nth, l.rock, thick)); }
            last = Some(place);
        }
    }
    let mut from = 0.0;
    let mut out = Vec::with_capacity(all.len());
    for (age, _, rock, thick) in all {
        // Thinner than a hand is not a layer.
        if thick < 0.1 { continue; }
        out.push(Layer { rock, from_m: from as f32, to_m: (from + thick) as f32, age });
        from += thick;
    }
    out
}

/// Tracts between which one can go over dry ground have the same number, and what is no ground has none. As long as a landing was judged by all the
/// land that lies round it as the crow flies an islet of two hectares was as good as the shore across the water, and with one kind of luck in six
/// four thousand people went ashore on one (planet 7, 120 by 160 km), had not a single field, and starved.
pub(crate) fn lands(land: &Land) -> Vec<Option<TractId>> {
    let dry = |id: TractId| land.tracts[id].into.is_empty() && !land.tracts[id].is_water();
    let mut isle = vec![None; land.tracts.len()];
    for (first, _) in land.in_use().filter(|(id, _)| dry(*id)) {
        if isle[first.index()].is_some() { continue; }
        isle[first.index()] = Some(first);
        let mut goes_on = vec![first];
        while let Some(id) = goes_on.pop() {
            for b in &land.tracts[id].beside {
                if isle.get(b.tract.index()).is_none_or(|n| n.is_some()) || !dry(b.tract) { continue; }
                isle[b.tract.index()] = Some(first);
                goes_on.push(b.tract);
            }
        }
    }
    isle
}

pub(crate) fn large_lands(land: &Land) -> Vec<Option<TractId>> {
    let mut isle = lands(land);
    let mut m2 = std::collections::BTreeMap::new();
    for (id, t) in land.in_use() { if let Some(l) = isle[id.index()] { *m2.entry(l).or_insert(0i64) += t.area_m2; } }
    let whole: i64 = m2.values().sum();
    for l in &mut isle { *l = l.filter(|l| m2[l] * 20 > whole); }
    isle
}
