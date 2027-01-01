//! Everything that can be done to the ground. Each act is looked at first and carried out
//! only if all of it can be: a refusal has changed nothing.
//!
//! Ground is counted by who holds how much of a tract for what. What has an outline is
//! counted twice over, as a site and in the shares of the tracts below it, and the two are
//! kept the same by keeping with each site how much it takes of which tract.

use crate::cells::Near;
use crate::given::*;
use crate::{
    Fallen, GroundAct, GroundDone, Holding, Houses, OnFarm, Land, Lode, Pond, Refused, Row, Shape, Shaping, Site, SiteUse, Street, StreetPlan, Tract, Use, Wet, ask,
    shapes, split,
};
use base::*;
use std::sync::Arc;

type Answer = Result<GroundDone, Refused>;

pub(crate) fn act(land: &mut Land, act: GroundAct, day: Day) -> Answer {
    match act {
        GroundAct::Turn { tract, from, to, m2 } => turn(land, tract, from, to, m2, day),
        GroundAct::Take { holder, what, edge, gate, level_m, town } => take(land, holder, what, &edge, gate, level_m, town, day),
        GroundAct::Hand { site, to } => hand(land, site, to, day),
        GroundAct::Grow { site, edge } => grow(land, site, &edge, day),
        GroundAct::PassOn { from, to } => pass_on(land, from, to, day),
        GroundAct::Leave { site, to } => leave(land, site, to, day),
        GroundAct::Split { tract, along } => split::split(land, tract, &along, day).map(GroundDone::Split),
        GroundAct::LayStreet { town, line, plan, half_m, deep_m } => lay_street(land, town, line, plan, [half_m, deep_m], day),
        GroundAct::House { street, houses } => house(land, street, houses),
        GroundAct::Unhouse { street, row, count } => unhouse(land, street, row, count),
        GroundAct::Wear { street, row, by } => wear(land, street, row, by),
        GroundAct::Fall { street, row, count } => fall(land, street, row, count, day),
        GroundAct::Empty { street, row, empty } => empty_houses(land, street, row, empty),
        GroundAct::LivesIn { street, row, own } => {
            let s = standing(land, street)?;
            let h = s.houses.iter_mut().find(|h| h.row() == row).ok_or(Refused::NotHeld)?;
            h.own = own.min(h.count);
            if h.own + h.empty > h.count { set_empty(h, h.count - h.own); }
            Ok(GroundDone::Done)
        }
        GroundAct::OnFarm { tract, what } => on_farm(land, tract, what),
        GroundAct::EndStreet { street } => {
            let s = standing(land, street)?;
            s.gone = Some(day);
            s.houses.clear();
            s.fallen.clear();
            s.built_m = 0.0;
            Ok(GroundDone::Done)
        }
        GroundAct::HomesPass { street, row, count, to } => homes_pass(land, street, row, count, to),
        GroundAct::HandHouses { street, row, count, to } => hand_houses(land, street, row, count, to),
        GroundAct::StreetTo { street, town } => street_to(land, street, town),
        GroundAct::Shape { edge, to } => {
            let edge = shapes::tidy(&edge).ok_or(Refused::OutsideRegion)?;
            let sound = match to {
                Shape::Level(m) | Shape::Raise(m) => m.is_finite(),
                Shape::Smooth => true,
            };
            if !sound || ask::tract_at(land, shapes::inner_spot(&edge)).is_none() { return Err(Refused::OutsideRegion); }
            shape(land, edge, to, day);
            Ok(GroundDone::Done)
        }
        GroundAct::Dig { bed, tonnes } => {
            let lode = land.beds.get_mut(bed).ok_or(Refused::NotHeld)?;
            let mut out = [Amount::NONE; 3];
            for i in 0..3 {
                out[i] = tonnes[i].at_least_none().min(lode.left[i]);
                lode.left[i] -= out[i];
            }
            Ok(GroundDone::Tonnes(out))
        }
        GroundAct::Lay { bed, edge } => {
            let edge = shapes::tidy(&edge).ok_or(Refused::OutsideRegion)?;
            if ask::tract_at(land, shapes::inner_spot(&edge)).is_none() { return Err(Refused::OutsideRegion); }
            let lode = Lode::lying(*bed, edge, 1.0, &land.region, land.radius_km, |s| land.terrain.height_at(s).unwrap_or(0.0));
            Ok(GroundDone::Bed(land.beds.add(lode)))
        }
        // The land only knows where a heap lies; what is in it, and what a door weighs, the world knows.
        GroundAct::Pile { .. } | GroundAct::TakeUp { .. } => Ok(GroundDone::Done),
        GroundAct::Flood { dam, edge, level_m } => flood(land, dam, &edge, level_m, day),
    }
}

// ---------------------------------------------------------------- shares of a tract

/// Adds to what somebody holds of a tract for a use.
pub(crate) fn give(land: &mut Land, id: TractId, what: Use, holder: Party, m2: i64, day: Day) {
    if m2 <= 0 { return; }
    let held = &mut land.tracts[id].held;
    match held.binary_search_by_key(&(what, holder), |h| (h.what, h.holder)) {
        Ok(i) => {
            let h = &mut held[i];
            // What grows up on it is as old as its hectares are on the mean, and not all as old as the first.
            h.since = if matches!(what, Use::Planted | Use::Idle) { Day(((h.since.0 as i64 * h.m2 + day.0 as i64 * m2) / (h.m2 + m2)) as i32) } else { h.since.min(day) };
            h.m2 += m2;
        }
        Err(i) => {
            held.insert(i, Holding { what, m2, holder, since: day });
            land.near.put_holder(holder, id);
        }
    }
}

/// Takes from what somebody holds of a tract, as much as is there, and says how much.
fn draw(tract: &mut Tract, what: Use, holder: Party, m2: i64) -> i64 {
    let Ok(i) = tract.held.binary_search_by_key(&(what, holder), |h| (h.what, h.holder)) else { return 0 };
    let n = m2.clamp(0, tract.held[i].m2);
    tract.held[i].m2 -= n;
    if tract.held[i].m2 == 0 { tract.held.remove(i); }
    n
}

/// Hands what somebody holds of a tract to somebody else, for the same use. It has been used so for as long as before: when a village went to
/// sell in another town, its plantations were seedlings the next morning, its hedges gone and its farmhouses new.
fn pass(land: &mut Land, id: TractId, what: Use, from: Party, to: Party, m2: i64, day: Day) -> i64 {
    let since = land.tracts[id].held.iter().find(|h| (h.what, h.holder) == (what, from)).map_or(day, |h| h.since);
    let n = draw(&mut land.tracts[id], what, from, m2);
    give(land, id, what, to, n, since);
    n
}

/// Under which use a site is counted in its tract.
pub(crate) fn use_of(what: SiteUse) -> Use {
    match what {
        SiteUse::Way(_) => Use::Way,
        _ => Use::Site,
    }
}

/// How much of what somebody holds of a tract for a use lies in standing outlines. By what each of them
/// is counted for and not by where it lies, as in `split`: a few metres that were wanting in one tract
/// are found in the next, and whoever lies on the bed of an old way takes over a part of it in every
/// tract that it came through. Looked up by place those were forgotten, and turned into a field.
pub(crate) fn staked_m2(land: &Land, tract: TractId, what: Use, holder: Party) -> i64 {
    land.sites
        .iter()
        .map(|(_, s)| s)
        .filter(|s| s.gone.is_none() && s.holder == holder && use_of(s.what) == what)
        .flat_map(|s| s.on.iter())
        .filter(|o| o.0 == tract)
        .map(|o| o.1)
        .sum()
}

fn turn(land: &mut Land, tract: TractId, from: (Use, Party), to: (Use, Party), m2: i64, day: Day) -> Answer {
    if land.tracts.get(tract).is_none() { return Err(Refused::Gone); }
    // Walls are staked out and given up by their outline, not by the measure.
    if from.0 == Use::Site {
        let near = land.near.sites.meeting(&land.tracts[tract].edge.bounds());
        let stands = near.into_iter().find(|id| land.sites[*id].gone.is_none() && land.sites[*id].holder == from.1 && use_of(land.sites[*id].what) == Use::Site);
        return Err(stands.map_or(Refused::NotHeld, Refused::Stands));
    }
    if to.0 == Use::Site { return Err(Refused::NotHeld); }
    if m2 <= 0 || from == to { return Ok(GroundDone::M2(0)); }
    let mut tracts = Vec::new();
    ask::in_use_of(land, tract, &mut tracts);
    let mut done = 0;
    for id in tracts {
        let mut most = m2 - done;
        if from.0 == Use::Way {
            let held: i64 = land.tracts[id].held.iter().filter(|h| (h.what, h.holder) == from).map(|h| h.m2).sum();
            most = most.min(held - staked_m2(land, id, Use::Way, from.1));
        }
        done += if from.0 == to.0 { pass(land, id, to.0, from.1, to.1, most, day) } else {
            let n = draw(&mut land.tracts[id], from.0, from.1, most);
            give(land, id, to.0, to.1, n, day);
            n
        };
        if done == m2 { break; }
    }
    if done == 0 { Err(Refused::NotHeld) } else { Ok(GroundDone::M2(done)) }
}

/// Makes room in a tract for something with an outline. First goes what the taker holds
/// there, then what nobody does, then fields and woods by their size, then gardens and
/// yards of a town, and open water last. Standing outlines keep theirs. How each of them
/// is paid is for whoever takes.
fn make_room(tract: &mut Tract, m2: i64, taker: Party) -> i64 {
    let rank = |h: &Holding| match h.what {
        Use::Site | Use::Way => None,
        Use::Water => Some(5),
        _ if h.holder == taker => Some(0),
        Use::Wild | Use::Idle if h.holder == Party::Nobody => Some(1),
        Use::Wild | Use::Idle => Some(2),
        Use::Town => Some(4),
        _ => Some(3),
    };
    let mut left = m2;
    for r in 0..=5 {
        if left == 0 { break; }
        let these: Vec<usize> = (0..tract.held.len()).filter(|i| rank(&tract.held[*i]) == Some(r)).collect();
        let there: i64 = these.iter().map(|i| tract.held[*i].m2).sum();
        let mut now = left.min(there);
        left -= now;
        let weights: Vec<f64> = these.iter().map(|i| tract.held[*i].m2 as f64).collect();
        let shares = share_out(now, &weights);
        for (i, n) in these.iter().zip(shares) {
            let n = n.min(tract.held[*i].m2);
            tract.held[*i].m2 -= n;
            now -= n;
        }
        // A metre that rounding gave to somebody who had none left.
        for i in these {
            let n = now.min(tract.held[i].m2);
            tract.held[i].m2 -= n;
            now -= n;
        }
    }
    tract.held.retain(|h| h.m2 > 0);
    m2 - left
}

// ---------------------------------------------------------------- sites

/// May something stand here? And how much of which tract would it take? `old` is the site
/// that grows, whose own ground counts as free.
fn room_for(land: &Land, what: SiteUse, edge: &Ring, old: Option<SiteId>) -> Result<Vec<(TractId, i64)>, Refused> {
    if edge.0.iter().any(|s| ask::tract_at(land, *s).is_none()) { return Err(Refused::OutsideRegion); }
    if let Some(id) = ask::stands_on(land, edge, Some(what), |id| Some(id) == old) { return Err(Refused::Stands(id)); }
    if !matches!(what, SiteUse::Harbour | SiteUse::Way(_) | SiteUse::Reservoir | SiteUse::Public(_)) {
        let (looks, _) = shapes::strew(edge, 12);
        let wet = looks.iter().filter(|s| ask::under(land, **s).is_some_and(|u| matches!(u.wet, Wet::Sea | Wet::Lake(_)))).count();
        if wet * 2 > looks.len() { return Err(Refused::UnderWater); }
    }
    // Where a way crosses another the ground is counted once, for the one that was there.
    let mut whole = shapes::whole_m2(edge);
    if matches!(what, SiteUse::Way(_)) {
        let crossed: f64 = land
            .near
            .sites
            .meeting(&edge.bounds())
            .into_iter()
            .filter(|id| Some(*id) != old && land.sites[*id].gone.is_none())
            .map(|id| shapes::common_m2(edge, &land.sites[id].edge))
            .sum();
        whole -= crossed.round() as i64;
    }
    // A road laid on the bed of an older one takes nothing that is not a way's already.
    if whole <= 0 { return if matches!(what, SiteUse::Way(_)) { Ok(Vec::new()) } else { Err(Refused::NotHeld) }; }

    let tracts = ask::tracts_in(land, edge);
    let weights: Vec<f64> = tracts.iter().map(|t| shapes::common_m2(edge, &land.tracts[*t].edge)).collect();
    let mut on: Vec<(TractId, i64)> = tracts.iter().copied().zip(share_out(whole, &weights)).collect();
    // Shares are whole metres and outlines are not, so in a tract built over to its last
    // corner a few metres can be wanting. They are found in the tract beside it.
    let free = |t: TractId| {
        let open: i64 = land.tracts[t].held.iter().filter(|h| !matches!(h.what, Use::Site | Use::Way)).map(|h| h.m2).sum();
        let own: i64 = old.map_or(0, |o| land.sites[o].on.iter().filter(|x| x.0 == t).map(|x| x.1).sum());
        open + own
    };
    let mut short = 0;
    for o in &mut on {
        let over = o.1 - free(o.0);
        if over > 0 {
            o.1 -= over;
            short += over;
        }
    }
    if short > 0 {
        for o in &mut on {
            let n = short.min(free(o.0) - o.1);
            o.1 += n;
            short -= n;
        }
    }
    // Somebody holds a way here by the measure, or the ground is simply not there.
    if short * 50 > whole + 200 { return Err(Refused::NotHeld); }
    on.retain(|o| o.1 > 0);
    if on.is_empty() { Err(Refused::NotHeld) } else { Ok(on) }
}

/// The tract that a site takes most of.
pub(crate) fn mostly_on(on: &[(TractId, i64)]) -> Option<TractId> {
    on.iter().max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0))).map(|o| o.0)
}

/// The tract a new outline is said to lie in: by what it takes, or by its middle if it takes
/// nothing.
fn lies_in(land: &Land, on: &[(TractId, i64)], edge: &Ring) -> Result<TractId, Refused> {
    mostly_on(on).or_else(|| ask::tract_at(land, shapes::inner_spot(edge))).ok_or(Refused::OutsideRegion)
}

fn occupy(land: &mut Land, on: &[(TractId, i64)], what: Use, holder: Party, day: Day) {
    for (t, m2) in on {
        let n = make_room(&mut land.tracts[*t], *m2, holder);
        give(land, *t, what, holder, n, day);
    }
}

#[allow(clippy::too_many_arguments)]
fn take(land: &mut Land, holder: Party, what: SiteUse, edge: &Ring, gate: Spot, level_m: f32, town: Option<TownId>, day: Day) -> Answer {
    let edge = shapes::tidy(edge).ok_or(Refused::OutsideRegion)?;
    let on = room_for(land, what, &edge, None)?;
    let tract = lies_in(land, &on, &edge)?;
    occupy(land, &on, use_of(what), holder, day);
    let id = land.sites.next_id();
    let at = shapes::inner_spot(&edge);
    land.near.put_site(id, what, &edge);
    land.near.put_yard(holder, id);
    if is_levelled(what) && level_m.is_finite() { shape(land, edge.clone(), Shape::Level(level_m), day); }
    land.sites.add(Site {
        // The same thing begun on the same day at the same place is the same thing in two
        // histories, whatever else was founded in between.
        key: key_of("site").and(at.x as i64 as u64).and(at.y as i64 as u64).and(day.0 as i64 as u64).and(use_of(what) as u64),
        holder,
        what,
        edge,
        gate,
        level_m,
        tract,
        on,
        town,
        since: day,
        gone: None,
    });
    Ok(GroundDone::Site(id))
}

/// A way has its own level at every spot, a park keeps the hill it was laid out on, and
/// what is dammed is a valley.
fn is_levelled(what: SiteUse) -> bool { !matches!(what, SiteUse::Way(_) | SiteUse::Park | SiteUse::Reservoir) }

fn shape(land: &mut Land, edge: Ring, to: Shape, day: Day) {
    land.near.put_shape(land.shaped.len() as u32, &edge);
    land.shaped.push(Shaping { day, edge, to });
}

fn there(land: &Land, site: SiteId) -> Result<&Site, Refused> {
    let s = land.sites.get(site).ok_or(Refused::NotHeld)?;
    if s.gone.is_some() { Err(Refused::Gone) } else { Ok(s) }
}

fn hand(land: &mut Land, site: SiteId, to: Party, day: Day) -> Answer {
    let s = there(land, site)?;
    let (from, what, on) = (s.holder, use_of(s.what), s.on.clone());
    if from == to { return Ok(GroundDone::Done); }
    for (t, m2) in on { pass(land, t, what, from, to, m2, day); }
    land.sites[site].holder = to;
    land.near.put_yard(to, site);
    Ok(GroundDone::Done)
}

fn grow(land: &mut Land, site: SiteId, edge: &Ring, day: Day) -> Answer {
    let edge = shapes::tidy(edge).ok_or(Refused::OutsideRegion)?;
    let s = there(land, site)?;
    let (holder, what, level, before) = (s.holder, s.what, s.level_m, s.on.clone());
    let on = room_for(land, what, &edge, Some(site))?;
    let tract = lies_in(land, &on, &edge)?;
    // The old ground is laid open and the new staked out, in one go. What the new outline
    // leaves out stays with the holder, idle.
    for (t, m2) in before {
        let n = draw(&mut land.tracts[t], use_of(what), holder, m2);
        give(land, t, Use::Idle, holder, n, day);
    }
    occupy(land, &on, use_of(what), holder, day);
    land.near.put_site(site, what, &edge);
    if is_levelled(what) && level.is_finite() { shape(land, edge.clone(), Shape::Level(level), day); }
    let s = &mut land.sites[site];
    s.edge = edge;
    s.on = on;
    s.tract = tract;
    Ok(GroundDone::Site(site))
}

fn leave(land: &mut Land, site: SiteId, to: (Use, Party), day: Day) -> Answer {
    let s = there(land, site)?;
    let (holder, what, on) = (s.holder, use_of(s.what), s.on.clone());
    // Ground given back has no walls on it.
    let to = if to.0 == Use::Site { (Use::Idle, to.1) } else { to };
    // What another way lies on as well is that one's from now on.
    let weights: Vec<f64> = on.iter().map(|o| o.1 as f64).collect();
    let heirs = if what == Use::Way { laid_over(land, site) } else { Vec::new() };
    let heirs: Vec<(SiteId, Vec<i64>)> = heirs.into_iter().map(|(id, m2)| (id, share_out(m2, &weights))).collect();
    for (i, (t, m2)) in on.into_iter().enumerate() {
        let mut n = draw(&mut land.tracts[t], what, holder, m2);
        for (id, shares) in &heirs {
            let part = shares[i].min(n);
            if part <= 0 { continue; }
            n -= part;
            let heir = &mut land.sites[*id];
            match heir.on.iter_mut().find(|o| o.0 == t) {
                Some(o) => o.1 += part,
                None => heir.on.push((t, part)),
            }
            let who = heir.holder;
            give(land, t, what, who, part, day);
        }
        give(land, t, to.0, to.1, n, day);
    }
    land.sites[site].gone = Some(day);
    Ok(GroundDone::Done)
}

/// The other ways on the ground of one, across it or along its bed, and how many square
/// metres each of them was never counted for because this one was there first.
fn laid_over(land: &Land, site: SiteId) -> Vec<(SiteId, i64)> {
    let edge = &land.sites[site].edge;
    let near = land.near.sites.meeting(&edge.bounds());
    near.into_iter()
        .filter_map(|id| {
            let o = &land.sites[id];
            if id == site || o.gone.is_some() || use_of(o.what) != Use::Way { return None; }
            let lacks = shapes::whole_m2(&o.edge) - o.on.iter().map(|x| x.1).sum::<i64>();
            if lacks <= 0 { return None; }
            let m2 = lacks.min(shapes::common_m2(edge, &o.edge).round() as i64);
            (m2 > 0).then_some((id, m2))
        })
        .collect()
}

fn pass_on(land: &mut Land, from: Party, to: Party, day: Day) -> Answer {
    if from == to || from == Party::Nobody { return Ok(GroundDone::Done); }
    let tracts = land.near.held_by(from);
    for t in &tracts {
        // A tract that was split keeps on record who held it that day.
        if !land.tracts[*t].into.is_empty() { continue; }
        let theirs: Vec<(Use, i64)> = land.tracts[*t].held.iter().filter(|h| h.holder == from).map(|h| (h.what, h.m2)).collect();
        for (what, m2) in theirs { pass(land, *t, what, from, to, m2, day); }
    }
    let who = Arc::make_mut(&mut land.near.who);
    for t in tracts { who.remove(&(from, t)); }
    let (yards, streets) = (Near::all_of(&land.near.yards, from), Near::all_of(&land.near.houses, from));
    for id in yards {
        Arc::make_mut(&mut land.near.yards).remove(&(from, id));
        let s = &mut land.sites[id];
        if s.gone.is_some() || s.holder != from { continue; }
        s.holder = to;
        land.near.put_yard(to, id);
    }
    for id in streets {
        Arc::make_mut(&mut land.near.houses).remove(&(from, id));
        let s = &mut land.streets[id];
        if s.gone.is_some() || !s.houses.iter().any(|h| h.owner == from) { continue; }
        for h in std::mem::take(&mut s.houses) {
            let owner = if h.owner == from { to } else { h.owner };
            let own = if matches!(owner, Party::Group(_)) { h.own } else { 0 };
            put_houses(&mut s.houses, Houses { owner, own, ..h });
        }
        land.near.put_houses(to, id);
    }
    Ok(GroundDone::Done)
}

// ---------------------------------------------------------------- streets

fn standing(land: &mut Land, street: StreetId) -> Result<&mut Street, Refused> {
    let s = land.streets.get_mut(street).ok_or(Refused::NotHeld)?;
    if s.gone.is_some() { Err(Refused::Gone) } else { Ok(s) }
}

fn lay_street(land: &mut Land, town: TownId, line: Line, plan: StreetPlan, [half_m, deep_m]: [f32; 2], day: Day) -> Answer {
    let long = line.length_m();
    if line.0.len() < 2 || long < 1.0 || line.0.iter().any(|s| ask::tract_at(land, *s).is_none()) { return Err(Refused::OutsideRegion); }
    let wet = line.0.iter().filter(|s| ask::under(land, **s).is_some_and(|u| matches!(u.wet, Wet::Sea | Wet::Lake(_)))).count();
    if wet * 2 > line.0.len() { return Err(Refused::UnderWater); }
    // Never through a yard or a pit. It may cross a way, and skirt a wall.
    const SKIRTS_M: f64 = 6.0;
    for id in land.near.sites.meeting(&line.bounds()) {
        let s = &land.sites[id];
        if s.gone.is_some() || matches!(s.what, SiteUse::Way(_) | SiteUse::Park) { continue; }
        if shapes::line_inside_m(&line, &s.edge) > SKIRTS_M { return Err(Refused::Stands(id)); }
    }
    let id = land.streets.next_id();
    Arc::make_mut(&mut land.near.streets).put_line(&line.0, 0.0, id);
    let (a, b) = (line.0[0], line.0[line.0.len() - 1]);
    land.streets.add(Street {
        key: key_of("street").and(a.x as i64 as u64).and(a.y as i64 as u64).and(b.x as i64 as u64).and(b.y as i64 as u64).and(day.0 as i64 as u64),
        town,
        plan,
        half_m: half_m.max(1.0),
        deep_m: deep_m.max(0.0),
        laid: day,
        gone: None,
        front_m: long as f32 * plan.sides() as f32,
        built_m: 0.0,
        houses: Vec::new(),
        fallen: Vec::new(),
        line,
    });
    Ok(GroundDone::Street(id))
}

/// Farmhouses and cabins of a tract. What was cut into two since is asked piece by piece; a new
/// house stands on the piece with the most fields.
fn on_farm(land: &mut Land, tract: TractId, what: OnFarm) -> Answer {
    let mut tracts = Vec::new();
    ask::in_use_of(land, tract, &mut tracts);
    if let OnFarm::Put(houses) = what {
        let id = tracts.into_iter().max_by(|a, b| land.tracts[*a].farmed_m2().cmp(&land.tracts[*b].farmed_m2()).then(b.cmp(a))).ok_or(Refused::NotHeld)?;
        if houses.count > 0 { put_houses(&mut land.tracts[id].homes, Houses { empty: houses.empty.min(houses.count), ..houses }); }
        return Ok(GroundDone::Done);
    }
    let mut done = 0;
    let mut left = if let OnFarm::Fall { count, .. } = what { count } else { 0 };
    for id in tracts {
        let homes = &mut land.tracts[id].homes;
        if let OnFarm::To(owner) = what {
            // Rows that were told apart by their owner alone are one from now on.
            for h in std::mem::take(homes) { put_houses(homes, Houses { owner, ..h }); }
            done += 1;
            continue;
        }
        for h in homes.iter_mut() {
            match what {
                OnFarm::Wear { row, by } if h.row() == row => for i in 0..2 { h.worn[i] = (h.worn[i] as i32 + by[i]).clamp(0, MOST_WORN) as u16; },
                OnFarm::Empty { row, empty } if h.row() == row => {
                    set_empty(h, empty);
                    h.own = h.own.min(h.count - h.empty);
                }
                OnFarm::Fall { row, .. } if h.row() == row => {
                    let n = left.min(h.empty);
                    if n == 0 { continue; }
                    h.worn[1] = (h.worn[1] as f64 - Houses::UNLIKE * n as f64 / h.empty as f64).max(0.0) as u16;
                    (h.count, h.empty, left) = (h.count - n, h.empty - n, left - n);
                }
                _ => continue,
            }
            done += 1;
        }
        homes.retain(|h| h.count > 0);
    }
    if done == 0 { Err(Refused::NotHeld) } else { Ok(GroundDone::Done) }
}

/// Houses of one kind, year and owner stand in one row of the list.
fn put_houses(rows: &mut Vec<Houses>, houses: Houses) {
    match rows.iter_mut().find(|h| h.row() == houses.row()) {
        Some(h) => {
            let [old, new] = [[h.count - h.empty.min(h.count), h.empty], [houses.count - houses.empty.min(houses.count), houses.empty]];
            for i in 0..2 { h.worn[i] = between((h.worn[i], old[i]), (houses.worn[i], new[i])); }
            h.count += houses.count;
            h.empty += houses.empty;
            h.own = (h.own + houses.own).min(h.count - h.empty.min(h.count));
        }
        None => rows.push(houses),
    }
}

/// How far gone the houses of two rows are together.
fn between(a: (u16, u32), b: (u16, u32)) -> u16 {
    let n = a.1 as u64 + b.1 as u64;
    if n == 0 { return a.0; }
    ((a.0 as u64 * a.1 as u64 + b.0 as u64 * b.1 as u64 + n / 2) / n) as u16
}

/// So many of a row stand empty from today. Whoever moves out leaves a house like the others that
/// are lived in, and whoever moves in takes one of the better of those that stand empty.
fn set_empty(h: &mut Houses, empty: u32) {
    let (had, now) = (h.empty.min(h.count), empty.min(h.count));
    if now > had {
        h.worn[1] = between((h.worn[1], had), (h.worn[0], now - had));
    } else if now < had {
        // They are spread evenly about the middle one. Without the best of them the middle is as
        // much worse as what was taken is better.
        let stay = now as f64 / had as f64;
        let taken = (h.worn[1] as f64 - Houses::UNLIKE * stay).max(0.0);
        let rest = (h.worn[1] as f64 - taken * (1.0 - stay)) / stay.max(1e-9);
        h.worn[0] = between((h.worn[0], h.count - had), (taken as u16, had - now));
        if now > 0 { h.worn[1] = rest.min(MOST_WORN as f64) as u16; }
    }
    h.empty = now;
}

/// By then the best of them has fallen as well.
const MOST_WORN: i32 = 1000 + Houses::UNLIKE as i32;

fn wear(land: &mut Land, street: StreetId, of: Row, by: [i32; 2]) -> Answer {
    let s = standing(land, street)?;
    let mut any = false;
    for h in s.houses.iter_mut().filter(|h| h.row() == of) {
        for i in 0..2 { h.worn[i] = (h.worn[i] as i32 + by[i]).clamp(0, MOST_WORN) as u16; }
        any = true;
    }
    if any { Ok(GroundDone::Done) } else { Err(Refused::NotHeld) }
}

fn fall(land: &mut Land, street: StreetId, of: Row, count: u32, day: Day) -> Answer {
    let s = standing(land, street)?;
    let mut left = count;
    let mut fallen: Vec<Fallen> = Vec::new();
    for h in s.houses.iter_mut().filter(|h| h.row() == of) {
        let n = left.min(h.empty).min(h.count);
        if n == 0 { continue; }
        fallen.push(Fallen { build: h.build, material: h.material, built: h.built, storeys: h.storeys, count: n, fell: day });
        // The worst have gone, so those that are left are less far gone in the middle.
        h.worn[1] = (h.worn[1] as f64 - Houses::UNLIKE * n as f64 / h.empty as f64).max(0.0) as u16;
        h.count -= n;
        h.empty -= n;
        left -= n;
    }
    if left == count && count > 0 { return Err(Refused::NotHeld); }
    s.houses.retain(|h| h.count > 0);
    s.built_m = (s.built_m - (count - left) as f32 * s.plan.front_m()).max(0.0);
    s.fallen.retain(|f| day.years_since(f.fell) < WALLS_STAND.value);
    s.fallen.extend(fallen);
    Ok(GroundDone::Houses(count - left))
}

fn house(land: &mut Land, street: StreetId, houses: Houses) -> Answer {
    let s = standing(land, street)?;
    if houses.count == 0 { return Ok(GroundDone::Done); }
    let owner = houses.owner;
    put_houses(&mut s.houses, Houses { empty: houses.empty.min(houses.count), ..houses });
    // The stones of the old walls are in the new ones.
    let mut over = houses.count;
    for f in &mut s.fallen {
        let n = over.min(f.count);
        f.count -= n;
        over -= n;
    }
    s.fallen.retain(|f| f.count > 0);
    // May come to more than the front there is. Then some stand in courts behind, and
    // whoever lays out streets can see that this one is full.
    s.built_m += houses.count as f32 * s.plan.front_m();
    land.near.put_houses(owner, street);
    Ok(GroundDone::Done)
}

/// The street and its houses, and the yards that open on to it and were the old town's.
fn street_to(land: &mut Land, street: StreetId, town: TownId) -> Answer {
    let s = standing(land, street)?;
    let from = std::mem::replace(&mut s.town, town);
    let line = s.line.clone();
    for id in land.near.sites.meeting(&line.bounds().grown(STREET_DEEP_M.value)) {
        let site = &mut land.sites[id];
        let along = site.gone.is_none() && site.town == Some(from) && shapes::off_line_m(&line, site.gate) <= STREET_DEEP_M.value;
        if along { site.town = Some(town); }
    }
    Ok(GroundDone::Done)
}

fn unhouse(land: &mut Land, street: StreetId, of: Row, count: u32) -> Answer {
    let s = standing(land, street)?;
    let h = s.houses.iter_mut().find(|h| h.row() == of).ok_or(Refused::NotHeld)?;
    let n = count.min(h.count);
    h.count -= n;
    // The empty ones come down first.
    h.empty = h.empty.saturating_sub(n).min(h.count);
    h.own = h.own.min(h.count - h.empty);
    s.houses.retain(|h| h.count > 0);
    s.built_m = (s.built_m - n as f32 * s.plan.front_m()).max(0.0);
    Ok(GroundDone::Done)
}

/// Some of a row pass to somebody else, with their share of those that stand empty. The
/// houses stay where they are, so the front that is built on stays as it was.
fn hand_houses(land: &mut Land, street: StreetId, of: Row, count: u32, to: Party) -> Answer {
    let s = standing(land, street)?;
    let h = s.houses.iter_mut().find(|h| h.row() == of).ok_or(Refused::NotHeld)?;
    let n = count.min(h.count);
    if n == 0 { return Ok(GroundDone::Houses(0)); }
    // Those in which he lives himself go last. Of the others, as large a part of the empty ones, to the nearest
    // house: neither side is left with more of them than it has houses.
    let others = h.for_others();
    let own = n.saturating_sub(others);
    let empty = if others > 0 { ((h.empty as u64 * (n - own) as u64 + others as u64 / 2) / others as u64) as u32 } else { 0 };
    let handed = Houses { count: n, empty, own: if matches!(to, Party::Group(_)) { own } else { 0 }, owner: to, ..*h };
    (h.count, h.empty, h.own) = (h.count - n, h.empty - empty, h.own - own);
    s.houses.retain(|h| h.count > 0);
    put_houses(&mut s.houses, handed);
    land.near.put_houses(to, street);
    Ok(GroundDone::Houses(n))
}

/// Houses in which their owner lives become those of somebody who goes on living there.
fn homes_pass(land: &mut Land, street: StreetId, of: Row, count: u32, to: Party) -> Answer {
    let s = standing(land, street)?;
    let h = s.houses.iter_mut().find(|h| h.row() == of).ok_or(Refused::NotHeld)?;
    let n = count.min(h.own);
    if n == 0 { return Err(Refused::NotHeld); }
    let goes = Houses { count: n, empty: 0, own: n, owner: to, ..*h };
    (h.count, h.own) = (h.count - n, h.own - n);
    s.houses.retain(|h| h.count > 0);
    put_houses(&mut s.houses, goes);
    land.near.put_houses(to, street);
    Ok(GroundDone::Houses(n))
}

fn empty_houses(land: &mut Land, street: StreetId, of: Row, empty: u32) -> Answer {
    let s = standing(land, street)?;
    let h = s.houses.iter_mut().find(|h| h.row() == of).ok_or(Refused::NotHeld)?;
    set_empty(h, empty);
    h.own = h.own.min(h.count - h.empty);
    Ok(GroundDone::Done)
}

// ---------------------------------------------------------------- water

fn flood(land: &mut Land, dam: SiteId, edge: &Ring, level_m: f32, day: Day) -> Answer {
    let edge = shapes::tidy(edge).ok_or(Refused::OutsideRegion)?;
    let (holder, key) = there(land, dam).map(|s| (s.holder, s.key))?;
    if !level_m.is_finite() || ask::tract_at(land, shapes::inner_spot(&edge)).is_none() { return Err(Refused::OutsideRegion); }
    // Works and railways have to be bought out and taken up first.
    if let Some(id) = ask::stands_on(land, &edge, None, |id| id == dam) { return Err(Refused::Stands(id)); }
    for t in ask::tracts_in(land, &edge) {
        let tract = &land.tracts[t];
        let common = shapes::common_m2(&edge, &tract.edge).round() as i64;
        let (open, wet) = tract.held.iter().fold((0, 0), |(open, wet), h| match h.what {
            Use::Site | Use::Way => (open, wet),
            Use::Water => (open, wet + h.m2),
            _ => (open + h.m2, wet),
        });
        // The stream that filled the valley was water before.
        let river = if common * 2 > tract.area_m2 { wet } else { 0 };
        let n = make_room(&mut land.tracts[t], (common - river).clamp(0, open), holder);
        give(land, t, Use::Water, holder, n, day);
        // Nobody lives on a farm that has no field above the water.
        if land.tracts[t].farmed_m2() == 0 { land.tracts[t].homes.clear(); }
    }
    // Nobody lives in a street under water.
    for id in ask::streets_in(land, &edge.bounds(), day) {
        let s = &mut land.streets[id];
        if shapes::line_inside_m(&s.line, &edge) * 2.0 > s.line.length_m() {
            s.gone = Some(day);
            s.houses.clear();
            s.fallen.clear();
            s.built_m = 0.0;
        }
    }
    let id = land.lakes.next_id();
    Arc::make_mut(&mut land.near.ponds).put(&edge.bounds(), id);
    land.lakes.add(Pond { key: key.and(key_of("lake").0), edge, level_m, salt: false, dam: Some(dam), since: day });
    Ok(GroundDone::Lake(id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use planet::Bed;

    /// Two landlords built the same kind of house in one street in one year. When the second pulls his down for something better, those of the first stand, and so does
    /// the one in which the first lives himself.
    #[test]
    fn whoever_pulls_down_his_houses_leaves_those_of_his_neighbour() {
        let (first, second) = (Party::Group(GroupId(0)), Party::Group(GroupId(1)));
        let of = |owner, count, own| Houses { build: BuildId(0), material: None, built: 1750, storeys: 1, count, empty: 2, own, owner, worn: [0; 2] };
        let mut land = Land::default();
        let street = land.streets.add(Street {
            key: Key::default(), town: TownId(0), line: Line::default(), plan: StreetPlan::Row, half_m: 5.0, deep_m: 20.0, laid: Day(0), gone: None, front_m: 200.0, built_m: 100.0,
            houses: vec![of(first, 5, 1), of(second, 6, 0)], fallen: Vec::new(),
        });
        let row = of(second, 6, 0).row();
        assert!(act(&mut land, GroundAct::Unhouse { street, row, count: 4 }, Day(1)).is_ok());
        assert_eq!(land.streets[street].houses, [of(first, 5, 1), Houses { count: 2, empty: 0, ..of(second, 6, 0) }]);
        assert!(act(&mut land, GroundAct::Unhouse { street, row, count: 9 }, Day(2)).is_ok());
        assert_eq!(land.streets[street].houses, [of(first, 5, 1)]);
        assert!(act(&mut land, GroundAct::Unhouse { street, row, count: 1 }, Day(3)).is_err());
    }

    /// Ten hectares that were planted thirty years ago and ten of today are fifteen years old on the mean. A field keeps its first day.
    #[test]
    fn what_is_planted_today_is_no_older_for_the_wood_beside_it() {
        let (me, years) = (Party::Group(GroupId(0)), |n: i32| Day(n * calendar::DAYS_IN_YEAR));
        let mut tract: Tract = Tract {
            key: Key(0), edge: Ring(Vec::new()), area_m2: 0, middle: Spot::default(), beside: Vec::new(), rock: RockId(0), soil: 0.5, slope: 0.0, height_m: 0.0, wet: 0.0, warmth_c: [10.0; 12], rain_mm: [50.0; 12],
            river: None, by_sea: false, old_land: 0, held: Vec::new(), homes: Vec::new(), from: None, since: Day(0), into: Vec::new(),
        };
        tract.held = vec![Holding { what: Use::Plough, m2: 100_000, holder: me, since: years(0) }, Holding { what: Use::Planted, m2: 100_000, holder: me, since: years(0) }];
        tract.held.sort_by_key(|h| (h.what, h.holder));
        let mut land = Land::default();
        let id = land.tracts.add(tract);
        for what in [Use::Plough, Use::Planted] { give(&mut land, id, what, me, 100_000, years(30)); }
        let since = |what: Use| land.tracts[id].held.iter().find(|h| h.what == what).map(|h| h.since);
        assert_eq!((since(Use::Plough), since(Use::Planted)), (Some(years(0)), Some(years(15))));
        // And it is no younger for somebody else who holds it now.
        let you = Party::Group(GroupId(1));
        for what in [Use::Plough, Use::Planted] { turn(&mut land, id, (what, me), (what, you), 200_000, years(40)).unwrap(); }
        let since = |what: Use| land.tracts[id].held.iter().find(|h| (h.what, h.holder) == (what, you)).map(|h| h.since);
        assert_eq!((since(Use::Plough), since(Use::Planted)), (Some(years(0)), Some(years(15))));
    }

    /// A landlord has houses of one kind and year in one street, low ones and high ones. Whoever buys a high one gets that one.
    #[test]
    fn whoever_buys_a_house_gets_the_one_he_paid_for() {
        let (landlord, buyer) = (Party::Group(GroupId(0)), Party::Group(GroupId(1)));
        let of = |owner, storeys, count| Houses { build: BuildId(0), material: None, built: 1750, storeys, count, empty: 0, own: 0, owner, worn: [0; 2] };
        let mut land = Land::default();
        let street = land.streets.add(Street {
            key: Key::default(), town: TownId(0), line: Line::default(), plan: StreetPlan::Row, half_m: 5.0, deep_m: 20.0, laid: Day(0), gone: None, front_m: 200.0, built_m: 100.0,
            houses: vec![of(landlord, 2, 5), of(landlord, 4, 3)], fallen: Vec::new(),
        });
        assert!(act(&mut land, GroundAct::HandHouses { street, row: of(landlord, 4, 3).row(), count: 1, to: buyer }, Day(1)).is_ok());
        assert_eq!(land.streets[street].houses, [of(landlord, 2, 5), of(landlord, 4, 2), of(buyer, 4, 1)]);
        assert!(act(&mut land, GroundAct::LivesIn { street, row: of(buyer, 4, 1).row(), own: 1 }, Day(1)).is_ok());
    }

    /// Two shores with a narrow sea between them. A quay on one of them does not make the sea a land over which one walks to the other.
    #[test]
    fn a_quay_joins_no_two_shores() {
        let mut land = Land::default();
        let tract = |n: u32, what: Use, beside: &[u32]| {
            let edge = Ring::rectangle(Spot::from_m(4000.0 * n as f64, 0.0), 4000.0, 4000.0, 0.0);
            let beside = beside.iter().map(|b| crate::Beside { tract: TractId(*b), border_m: 4000.0, over: None }).collect();
            let held = vec![Holding { what, m2: 16_000_000, holder: Party::Nobody, since: Day(0) }];
            Tract {
                key: Key(n as u64), edge, area_m2: 16_000_000, middle: Spot::default(), beside, rock: RockId(0), soil: 0.0, slope: 0.0, height_m: 0.0, wet: 0.0, warmth_c: [0.0; 12], rain_mm: [0.0; 12],
                river: None, by_sea: true, old_land: 0, held, homes: Vec::new(), from: None, since: Day(0), into: Vec::new(),
            }
        };
        for (n, what, beside) in [(0, Use::Wild, &[1][..]), (1, Use::Water, &[0, 2]), (2, Use::Wild, &[1])] { land.tracts.add(tract(n, what, beside)); }
        let apart = vec![Some(TractId(0)), None, Some(TractId(2))];
        assert_eq!(land.lands(), apart);
        let n = make_room(&mut land.tracts[TractId(1)], 20_000, Party::Nobody);
        give(&mut land, TractId(1), Use::Site, Party::State, n, Day(1));
        assert_eq!(land.tracts[TractId(1)].m2_of(Use::Site), 20_000);
        assert_eq!(land.lands(), apart);
    }

    /// Of a bed that reaches over the border the part outside was not dug by anybody.
    #[test]
    fn a_bed_across_the_border_is_untouched() {
        let edge = Ring::rectangle(Spot::from_m(0.0, 0.0), 4000.0, 4000.0, 0.0);
        let bed = Bed { key: Key(1), ore: OreId(0), origin: facts::Origin::LeftByPeople, age: 0, middle: Default::default(), edge: Vec::new(), top_m: 0.0, dips_m_km: 100.0, dips_to: 0.0, thick_m: 2.0, grade: [0.9; 3], tonnes: [0.0, 1.0e6, 0.0], shows: true };
        let mut land = Land::default();
        let id = land.beds.add(Lode::lying(bed, edge, 0.4, &land.region, 6371.0, |_| 250.0));
        assert_eq!((land.beds[id].level_m, land.beds[id].dug_to_m(1500.0)), (250.0, 0.0));
        let half = Amount::from_f64(0.2e6);
        assert!(land.act(GroundAct::Dig { bed: id, tonnes: [Amount::NONE, half, Amount::NONE] }, Day(1)).is_ok());
        let l = &land.beds[id];
        assert!((l.dug_to_m(1500.0) - l.span_m(1500.0) / 2.0).abs() < 1e-6);
    }
}
