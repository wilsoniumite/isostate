//! What is new and what is gone, what the state and the councils have built, and what one
//! history has that the other has not.

use crate::colour::{self, charcoal, saffron, solid, tint};
use crate::ground::by_tract;
use crate::lay::{self, LARGEST_DISC, LARGEST_SQUARE, Laid, across, side_ink, thinned, top_of};
use crate::numbers::{Numbers, on};
use crate::places::town_at;
use crate::{Asked, Chosen, View, key};
use base::*;
use board::Thing;
use land::{SiteUse, Use};
use record::{At, MeasureId, Over, Record, Scale, Sight, WHOLE};
use scene::{Colour, Disc, FlowLine, Layer};
use std::collections::BTreeMap;

// ---------------------------------------------------------------- the other history

/// The numbers of a view less those of the other history on the same day, by ratio where
/// the measure goes by ratio. None without another history.
pub(crate) fn less_the_other(asked: &Asked, view: &View, mine: &Numbers) -> Option<Numbers> {
    let (sight, record) = asked.other?;
    let chosen = Chosen { against: false, ..asked.chosen.clone() };
    let there = Asked { chosen: &chosen, sight, record, other: None, day: asked.day, metres_a_point: asked.metres_a_point };
    let theirs = on(&there, view, asked.day)?;
    let by_ratio = mine.scale == Scale::Ratio;
    let less = |a: f32, b: f32| if by_ratio { if b > 0.0 { a / b - 1.0 } else { f32::NAN } } else { a - b };
    let at: Vec<(At, f32)> = if mine.over == Over::Tracts {
        let other = by_tract(&there, &theirs);
        let twins = twins(asked.sight, sight);
        by_tract(asked, mine)
            .iter()
            .enumerate()
            .filter(|(_, v)| v.is_finite())
            .filter_map(|(i, v)| twins[i].as_ref().and_then(|t| mean_of(sight, &other, t)).map(|o| (At::Tract(TractId::new(i)), less(*v, o))))
            .collect()
    } else {
        // Ids are given in the order things happen, so after the histories part a number
        // names another town in each. Keys do not.
        let names: BTreeMap<Key, TownId> = sight.board.towns.iter().map(|(t, l)| (l.key, t)).collect();
        let twin = |t: TownId| asked.sight.board.towns.get(t).and_then(|l| names.get(&l.key)).copied();
        let same = |at: At| {
            Some(match at {
                At::Town(t) => At::Town(twin(t)?),
                At::TownWare(t, w) => At::TownWare(twin(t)?, w),
                At::TownIdea(t, i) => At::TownIdea(twin(t)?, i),
                At::Living(t, k) => At::Living(twin(t)?, k),
                At::Region | At::Ware(_) | At::Idea(_) => at,
                At::Link(l) => At::Link(link_twin(asked.sight, sight, l)?),
                _ => return None,
            })
        };
        mine.at.iter().filter_map(|(at, v)| Some((*at, less(*v, theirs.get(same(*at)?)?)))).collect()
    };
    let at: Vec<(At, f32)> = at.into_iter().filter(|a| a.1.is_finite()).collect();
    Some(Numbers { over: mine.over, unit: if by_ratio { Unit::Share } else { mine.unit }, scale: Scale::Sides, at })
}

/// A link with the same key, looked for where it stands: at the same number, or not at all.
/// Most ways are older than the day the histories parted.
fn link_twin(here: &Sight, there: &Sight, l: LinkId) -> Option<LinkId> {
    let key = here.ways.links.get(l)?.key;
    there.ways.links.get(l).filter(|o| o.key == key).map(|_| l)
}

/// For every tract the piece of the other history that covers the same ground: the finest
/// both have in common (see `land::split`). The first day's tracts have the same numbers in
/// all histories of a region; a later one is found by its key among the children there.
fn twins(here: &Sight, there: &Sight) -> Vec<Option<TractId>> {
    let mut out: Vec<Option<TractId>> = Vec::with_capacity(here.land.tracts.len());
    for (id, t) in here.land.tracts.iter() {
        let twin = match t.from {
            None => there.land.tracts.get(id).filter(|o| o.key == t.key).map(|_| id),
            // A child stands behind its parent in the table, so its parent's twin is known.
            Some(parent) => out.get(parent.index()).copied().flatten().map(|p| {
                there.land.tracts[p].into.iter().copied().find(|c| there.land.tracts[*c].key == t.key).unwrap_or(p)
            }),
        };
        out.push(twin);
    }
    out
}

/// The figure of a piece in the other history: its own, or the mean of what it was cut into.
fn mean_of(there: &Sight, values: &[f32], piece: &TractId) -> Option<f32> {
    let tract = there.land.tracts.get(*piece)?;
    if tract.into.is_empty() { return values.get(piece.index()).copied().filter(|v| v.is_finite()); }
    let (mut sum, mut m2) = (0.0f64, 0.0f64);
    for c in &tract.into {
        if let Some(v) = mean_of(there, values, c) {
            let a = there.land.tracts[*c].area_m2 as f64;
            sum += v as f64 * a;
            m2 += a;
        }
    }
    (m2 > 0.0).then(|| (sum / m2) as f32)
}

/// One history less the other: with a good chosen its price, else the people of each town,
/// and towns that stand in one of the two alone.
pub(crate) fn other_history(asked: &Asked) -> Laid {
    let nothing = || {
        let mut laid = Laid::nothing(asked);
        laid.key.empty_because = Some(Said::new("view.empty.no_other"));
        laid
    };
    let Some((there, remembers)) = asked.other else { return nothing() };
    if asked.good().is_some() {
        let Some(view) = crate::find("price") else { return nothing() };
        let chosen = Chosen { view, against: true, ..asked.chosen.clone() };
        let mut laid = lay::one(&asked.with(&chosen, asked.day));
        laid.key.view = asked.chosen.view;
        return laid;
    }
    let (mine, theirs) = (people_then(asked.sight, asked.record, asked.day), people_then(there, remembers, asked.day));
    let mut rows: Vec<(Option<TownId>, Spot, f32, bool)> = mine.iter().map(|(k, (t, at, n))| (Some(*t), *at, n - theirs.get(k).map_or(0.0, |o| o.2), !theirs.contains_key(k))).collect();
    rows.extend(theirs.iter().filter(|(k, _)| !mine.contains_key(*k)).map(|(_, (_, at, n))| (None, *at, -n, true)));
    rows.retain(|r| r.2 != 0.0);
    if rows.is_empty() { return Laid::nothing(asked); }
    let top = top_of(rows.iter().map(|r| r.2.abs()), 3);
    let discs = rows
        .iter()
        .map(|(t, at, n, alone)| Disc { at: *at, across: across(n.abs(), top, LARGEST_DISC).max(2.0), square: false, ring: *alone, colour: side_ink(*n, 0.85), of: t.map(Thing::Town) })
        .collect();
    let mut laid = Laid::new(asked, vec![Layer::Discs { discs }]);
    laid.key.unit = Unit::Count;
    laid.key.middle = Some((0.0, Said::new("view.middle.alike")));
    laid.key.discs = key::three_sizes(top).map(|v| (across(v, top, LARGEST_DISC), v)).to_vec();
    laid.key.kinds = vec![(Said::new("view.kind.more_here"), side_ink(1.0, 1.0)), (Said::new("view.kind.more_there"), side_ink(-1.0, 1.0))];
    if rows.iter().any(|r| r.3) { laid.key.kinds.push((Said::new("view.kind.in_one_alone"), charcoal(0.6))); }
    rows.sort_by(|a, b| b.2.total_cmp(&a.2));
    let towns: Vec<(TownId, f32)> = rows.iter().filter_map(|r| r.0.map(|t| (t, r.2))).collect();
    let most = towns.iter().take(3).filter(|t| t.1 > 0.0).chain(towns.iter().rev().take(3).filter(|t| t.1 < 0.0));
    laid.key.movers = most.map(|(t, n)| (Thing::Town(*t), *n)).collect();
    laid.towns = towns;
    laid
}

/// The people of every town on a day, by what the town is known by in all histories. The
/// board tells of its own day alone; for an earlier one the record is asked.
fn people_then(sight: &Sight, record: &Record, day: Day) -> BTreeMap<Key, (TownId, Spot, f32)> {
    let row = |t: TownId, people: f32| sight.board.towns.get(t).map(|l| (l.key, (t, l.middle, people)));
    if sight.day - day <= 31 { return sight.board.towns_alive().filter_map(|(t, l)| row(t, l.people as f32)).collect(); }
    let then = MeasureId::of("people").map(|id| record.everywhere(id, At::Region, day)).unwrap_or_default();
    then.into_iter().filter_map(|(at, people)| if let At::Town(t) = at { row(t, people) } else { None }).collect()
}

// ---------------------------------------------------------------- new and gone

/// How many years back one looks where the player has not picked a day.
const YEARS_BACK: i32 = 10;

/// What was built between two days, in saffron, and what was given up, in charcoal: works
/// and mines as squares, ways as lines, and the ground itself.
pub(crate) fn new_and_gone(asked: &Asked) -> Laid {
    let sight = asked.sight;
    let since = asked.chosen.changed_since(asked.day).unwrap_or(asked.day - YEARS_BACK * calendar::DAYS_IN_YEAR);
    // Whatever a game begins with has the day before its first: nobody knows how old it is, and it is not new.
    let since = asked.record.first().map_or(since, |f| since.max(f));
    let within = |d: Day| d > since && d <= asked.day;
    let fresh = |begun: Day, gone: Option<Day>| within(begun) && gone.is_none_or(|g| g > asked.day);
    let left = |begun: Day, gone: Option<Day>| begun <= since && gone.is_some_and(within);

    // Ground: a tract counts as new when what is farmed in it now was not then, and as given
    // up when what lies idle in it was let go within the time. Who holds a field may have
    // changed any day, so the record is asked what the ground was used for.
    let was = {
        let then = asked.with(asked.chosen, since);
        crate::ground::tracts_then(&then, "land_use")
    };
    let used = |u: Use| !matches!(u, Use::Wild | Use::Idle | Use::Water);
    let mut by_tract: Vec<Colour> = vec![colour::BARE; sight.land.tracts.len()];
    let (mut new_km2, mut gone_km2) = (0.0f64, 0.0f64);
    for (id, t) in sight.land.in_use().filter(|(_, t)| !t.is_water()) {
        let now: i64 = t.held.iter().filter(|h| used(h.what)).map(|h| h.m2).sum();
        let idle: i64 = t.held.iter().filter(|h| h.what == Use::Idle && within(h.since)).map(|h| h.m2).sum();
        let then = was.get(id.index()).copied().filter(|v| !v.is_nan()).and_then(record::use_of);
        if now * 2 > t.area_m2 && then.is_some_and(|u| !used(u)) {
            by_tract[id.index()] = saffron(0.62);
            new_km2 += now as f64 / 1e6;
        } else if idle * 4 > t.area_m2 {
            by_tract[id.index()] = charcoal(0.45);
            gone_km2 += idle as f64 / 1e6;
        }
    }

    let step = asked.metres_a_point;
    let mut lines = Vec::new();
    let (mut new_km, mut gone_km) = (0.0f64, 0.0f64);
    for (id, l) in sight.ways.links.iter().filter(|(id, _)| !sight.ways.is_natural(*id)) {
        let bettered = l.was.iter().any(|w| within(w.0));
        let (ink, wide) = if fresh(l.opened, l.closed) {
            new_km += l.length_m / 1000.0;
            (saffron(0.95), 2.8)
        } else if left(l.opened, l.closed) && l.became.is_none() {
            gone_km += l.length_m / 1000.0;
            (charcoal(0.8), 1.8)
        } else if bettered && l.closed.is_none() {
            (saffron(0.7), 1.6)
        } else {
            continue;
        };
        lines.push(FlowLine { line: thinned(&l.line.0, step), wide: [wide; 2], colour: ink, moving: false, arc: false, of: Some(Thing::Link(id)) });
    }

    let mut discs = Vec::new();
    let (mut built, mut closed) = (0, 0);
    for (_, w) in sight.board.works.iter() {
        let Some(site) = w.site.and_then(|s| sight.land.sites.get(s).map(|site| (s, site))) else { continue };
        let ink = if fresh(site.1.since, site.1.gone) {
            built += 1;
            saffron(1.0)
        } else if left(site.1.since, site.1.gone) {
            closed += 1;
            charcoal(0.95)
        } else {
            continue;
        };
        discs.push(Disc { at: site.1.edge.middle(), across: 6.0, square: true, ring: false, colour: ink, of: Some(Thing::Site(site.0)) });
    }
    for (t, l) in sight.board.towns.iter() {
        let ink = if fresh(l.founded, l.gone) { saffron(1.0) } else if left(l.founded, l.gone) { charcoal(1.0) } else { continue };
        discs.push(Disc { at: l.middle, across: 20.0, square: false, ring: true, colour: ink, of: Some(Thing::Town(t)) });
    }

    if lines.is_empty() && discs.is_empty() && new_km2 + gone_km2 == 0.0 { return Laid::nothing(asked); }
    let ground = Layer::Ground { by_tract, soft_m: crate::ground::SOFT_TRACTS_M };
    let mut laid = Laid::new(asked, vec![ground, Layer::Flows { lines }, Layer::Discs { discs }]);
    laid.key.since = Some(since);
    let number = |v: f64, unit: Unit| Arg::Number(v, unit);
    let told = |word: &'static str, v: f64, unit: Unit, ink: Colour| (v > 0.0).then(|| (Said::new(word).with(number(v, unit)), solid(ink, 1.0)));
    laid.key.kinds = [
        told("view.kind.works_new", built as f64, Unit::Count, saffron(1.0)),
        told("view.kind.ways_new", new_km, Unit::Kilometres, saffron(1.0)),
        told("view.kind.land_new", new_km2, Unit::SquareKm, saffron(1.0)),
        told("view.kind.works_gone", closed as f64, Unit::Count, charcoal(1.0)),
        told("view.kind.ways_gone", gone_km, Unit::Kilometres, charcoal(1.0)),
        told("view.kind.land_gone", gone_km2, Unit::SquareKm, charcoal(1.0)),
    ]
    .into_iter()
    .flatten()
    .collect();
    laid
}

// ---------------------------------------------------------------- who pays, who gets

/// What a town gets back from the state and the councils less what it pays, for each head.
///
/// The books know what each kind of living pays in taxes and gets in relief and pensions,
/// over the whole region. So a town is told by who lives there: all landlords are taken to
/// pay alike, and all pensioners to get alike.
pub(crate) fn tax(asked: &Asked, day: Day) -> Numbers {
    let told = |key: &str, of: At| MeasureId::of(key).map(|id| asked.record.everywhere(id, of, day)).unwrap_or_default();
    let by_kind = |key: &str| {
        let mut out = [0.0f32; board::LIVINGS.len()];
        for (at, v) in told(key, At::Region) { if let At::Living(_, k) = at { if let Some(o) = out.get_mut(k as usize) { *o = v; } } }
        out
    };
    let (pays, gets, heads) = (by_kind("living_pays"), by_kind("living_gets"), by_kind("living_people"));
    let mut sums: BTreeMap<TownId, (f32, f32)> = BTreeMap::new();
    for k in 0..heads.len() {
        if heads[k] <= 0.0 { continue; }
        let each = (gets[k] - pays[k]) / heads[k];
        for (at, n) in told("living_people", At::Living(WHOLE, k as u8)) {
            if let At::Living(t, _) = at {
                let s = sums.entry(t).or_default();
                s.0 += each * n;
                s.1 += n;
            }
        }
    }
    let nothing = pays.iter().chain(&gets).all(|v| *v == 0.0);
    let at = if nothing { Vec::new() } else { sums.into_iter().filter(|(t, s)| *t != WHOLE && s.1 > 0.0).map(|(t, s)| (At::Town(t), s.0 / s.1)).collect() };
    Numbers { over: Over::Towns, unit: Unit::PoundsAYear, scale: Scale::Sides, at }
}

// ---------------------------------------------------------------- public buildings

/// What councils and the state have built, by kind. What went up in the last thirty years
/// stands out; what is older is paler.
pub(crate) fn public(asked: &Asked) -> Laid {
    let sight = asked.sight;
    let rows: Vec<(BuildId, SiteId, i32)> = sight
        .board
        .councils
        .iter()
        .flat_map(|(_, c)| c.public.iter().map(|(b, s, year)| (*b, *s, *year as i32)))
        .filter(|r| r.2 <= asked.day.year())
        .collect();
    if rows.is_empty() { return Laid::nothing(asked); }
    // The five commonest have a tint of their own, by their number so that it stays.
    let mut many: BTreeMap<BuildId, usize> = BTreeMap::new();
    for r in &rows { *many.entry(r.0).or_default() += 1; }
    let mut order: Vec<(BuildId, usize)> = many.into_iter().collect();
    order.sort_by_key(|(b, n)| (std::cmp::Reverse(*n), *b));
    order.truncate(5);
    order.sort_by_key(|o| o.0);
    let place = |b: BuildId| order.iter().position(|o| o.0 == b).unwrap_or(5);
    let year = asked.day.year();
    let discs = rows
        .iter()
        .filter_map(|(b, s, built)| {
            let site = sight.land.sites.get(*s).filter(|s| s.gone.is_none_or(|g| g > asked.day))?;
            let young = 1.0 - ((year - built) as f32 / 30.0).clamp(0.0, 1.0) * 0.55;
            Some(Disc { at: site.edge.middle(), across: LARGEST_SQUARE * 0.36, square: true, ring: false, colour: tint(place(*b), young), of: Some(Thing::Site(*s)) })
        })
        .collect();
    let mut laid = Laid::new(asked, vec![Layer::Discs { discs }]);
    laid.key.unit = Unit::Count;
    laid.key.kinds = order.iter().enumerate().map(|(i, o)| (Said::new("view.kind.build").with(Arg::Build(o.0)), tint(i, 1.0))).collect();
    if rows.iter().any(|r| place(r.0) == 5) { laid.key.kinds.push((Said::new("view.kind.other_public"), tint(5, 1.0))); }
    let mut towns: BTreeMap<TownId, f32> = BTreeMap::new();
    for (t, c) in sight.board.councils.iter().filter(|(_, c)| !c.public.is_empty()) { towns.insert(t, c.public.len() as f32); }
    laid.towns = towns.into_iter().collect();
    laid
}

pub(crate) fn says_public(asked: &Asked, at: Spot) -> Option<Said> {
    let near = 9.0 * asked.metres_a_point;
    let sight = asked.sight;
    let mut there = sight.land.sites_in(&base::geo::Bounds::of(&[at]).grown(near), asked.day).into_iter().filter_map(|s| match sight.land.sites[s].what {
        SiteUse::Public(build) => Some((build, sight.land.sites[s].since)),
        _ => None,
    });
    if let Some((build, since)) = there.next() {
        // What the game began with is older than anybody can say.
        let begun = asked.record.first().map(|f| f.year()).filter(|y| since.year() < *y);
        let word = if begun.is_some() { "view.says.public_before" } else { "view.says.public" };
        return Some(Said::new(word).with(Arg::Build(build)).with(Arg::Year(begun.unwrap_or(since.year()))));
    }
    let town = town_at(asked, at)?;
    let n = sight.board.councils.get(town)?.public.len();
    Some(Said::new("view.says.public_town").with(Arg::Town(town)).with(Arg::Number(n as f64, Unit::Count)))
}
