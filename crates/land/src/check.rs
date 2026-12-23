//! Does everything still add up? Asked at the end of a month. Says what is wrong and
//! where, in plain words, for whoever mends the program. Nothing here is mended.

use crate::act::use_of;
use crate::{Land, SiteUse, Terrain, Use, ask, shapes};
use base::*;
use rayon::prelude::*;

/// No more than so many faults of one kind are told. After that they say nothing new.
const TOLD: usize = 20;

pub(crate) fn check(land: &Land) -> Vec<String> {
    let mut out = Vec::new();
    let mut tell = |mut faults: Vec<String>| {
        let more = faults.len().saturating_sub(TOLD);
        faults.truncate(TOLD);
        out.append(&mut faults);
        if more > 0 { out.push(format!("land: and {more} more of the same kind")); }
    };
    let ids: Vec<TractId> = land.tracts.ids().collect();

    tell(ids.par_iter().flat_map_iter(|id| tract(land, *id)).collect());
    tell(ids.par_iter().filter(|id| land.tracts[**id].into.is_empty()).flat_map_iter(|id| neighbours(land, *id)).collect());

    // What stands takes ground from the tracts below it, and no two take the same.
    let mut on: Vec<(TractId, Use, Party, i64)> = Vec::new();
    for (_, s) in land.sites.iter().filter(|(_, s)| s.gone.is_none()) {
        on.extend(s.on.iter().map(|(t, m2)| (*t, use_of(s.what), s.holder, *m2)));
    }
    on.sort_unstable();
    let mut faults = Vec::new();
    let mut i = 0;
    while i < on.len() {
        let (t, what, holder, _) = on[i];
        let same = on[i..].iter().take_while(|o| (o.0, o.1, o.2) == (t, what, holder)).count();
        let staked: i64 = on[i..i + same].iter().map(|o| o.3).sum();
        i += same;
        let Some(tract) = land.tracts.get(t) else {
            faults.push(format!("land: a site stands on tract {}, which there is not", t.0));
            continue;
        };
        if !tract.into.is_empty() { for (id, s) in land.sites.iter().filter(|(_, s)| s.gone.is_none() && s.on.iter().any(|o| o.0 == t)) { eprintln!("SPLIT FAULT tract {} since {:?} into {:?} bounds {:?} site {} {:?} holder {:?} since {:?} tract {:?} on {:?} bounds {:?} meets {}", t.0, tract.since, tract.into.iter().map(|c| land.tracts[*c].since).collect::<Vec<_>>(), tract.edge.bounds(), id.0, s.what, s.holder, s.since, s.tract, s.on, s.edge.bounds(), land.near.sites.meeting(&tract.edge.bounds()).contains(&id)); }
            faults.push(format!("land: a site is still counted on tract {}, which was split", t.0)); }
        let held: i64 = tract.held.iter().filter(|h| h.what == what && h.holder == holder).map(|h| h.m2).sum();
        // Ways may also be held by the measure, without an outline.
        if held < staked || (what == Use::Site && held != staked) {
            faults.push(format!("land: {holder:?} has outlines of {staked} m2 on tract {} and holds {held} m2 of it as {what:?}", t.0));
        }
    }
    tell(faults);

    let sites: Vec<SiteId> = land.sites.iter().filter(|(_, s)| s.gone.is_none()).map(|(id, _)| id).collect();
    tell(sites.par_iter().flat_map_iter(|id| {
        let s = &land.sites[*id];
        let mut faults = Vec::new();
        let whole = shapes::whole_m2(&s.edge);
        let counted: i64 = s.on.iter().map(|o| o.1).sum();
        let way = matches!(s.what, SiteUse::Way(_));
        if !way && (whole - counted).abs() * 50 > whole + 200 {
            faults.push(format!("land: site {} is {whole} m2 large and counted as {counted}", id.0));
        }
        for o in land.near.sites.meeting(&s.edge.bounds()) {
            if o <= *id { continue; }
            let other = &land.sites[o];
            let other_way = matches!(other.what, SiteUse::Way(_));
            if other.gone.is_some() || (way && other_way) { continue; }
            let common = shapes::common_m2(&s.edge, &other.edge);
            // What `act` lets pass, and a little more for the sum itself.
            let passes = if way {
                ask::may_share_m2(&s.edge, other.gate)
            } else if other_way {
                ask::may_share_m2(&other.edge, s.gate)
            } else {
                0.5
            };
            if common > passes + 0.5 { faults.push(format!("land: sites {} and {} both stand on {common:.1} m2", id.0, o.0)); }
        }
        faults
    }).collect());

    tell(land.beds.iter().filter(|(_, l)| l.left.iter().any(|t| t.0 < 0)).map(|(id, _)| format!("land: less than nothing is left in bed {}", id.0)).collect());
    tell(land.streets.iter().flat_map(|(_, s)| s.houses.iter()).filter(|h| h.empty > h.count).map(|h| format!("land: {} of {} houses stand empty", h.empty, h.count)).collect());
    out
}

fn tract(land: &Land, id: TractId) -> Vec<String> {
    let t = &land.tracts[id];
    let mut faults = Vec::new();
    let held: i64 = t.held.iter().map(|h| h.m2).sum();
    if held != t.area_m2 { faults.push(format!("land: the shares of tract {} come to {held} m2 of {}", id.0, t.area_m2)); }
    if t.held.iter().any(|h| h.m2 <= 0) { faults.push(format!("land: somebody holds nothing or less of tract {}", id.0)); }
    let twice = t.edge.twice_area();
    // A child's square metres are what its brother left of whole ones, so each splitting
    // may put a metre between the count and the outline.
    let splits = std::iter::successors(t.from, |p| land.tracts[*p].from).count() as i64;
    if (shapes::whole_m2(&t.edge) - t.area_m2).abs() > 1 + splits || twice <= 0 {
        faults.push(format!("land: the outline of tract {} does not hold its {} m2", id.0, t.area_m2));
    }
    if !t.into.is_empty() {
        let children: i128 = t.into.iter().map(|c| land.tracts[*c].edge.twice_area()).sum();
        let m2: i64 = t.into.iter().map(|c| land.tracts[*c].area_m2).sum();
        if children != twice || m2 != t.area_m2 { faults.push(format!("land: the children of tract {} do not fill it", id.0)); }
        if t.into.iter().any(|c| land.tracts[*c].from != Some(id)) { faults.push(format!("land: a child of tract {} does not know it", id.0)); }
    }
    faults
}

fn neighbours(land: &Land, id: TractId) -> Vec<String> {
    let mut faults = Vec::new();
    for b in &land.tracts[id].beside {
        if b.tract == Terrain::NOWHERE || land.tracts.get(b.tract).is_none() {
            faults.push(format!("land: tract {} lies beside one there is not", id.0));
            continue;
        }
        let other = &land.tracts[b.tract];
        if !other.into.is_empty() { faults.push(format!("land: tract {} was not told that {} was split", id.0, b.tract.0)); }
        match other.beside.iter().find(|x| x.tract == id) {
            None => faults.push(format!("land: tract {} lies beside {} but not the other way about", id.0, b.tract.0)),
            Some(x) if x.over != b.over => faults.push(format!("land: tracts {} and {} disagree about the river between them", id.0, b.tract.0)),
            Some(_) => {}
        }
    }
    faults
}
