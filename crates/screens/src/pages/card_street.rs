//! The card of a street: its houses and whose they are, what a room there costs beside others in the
//! town, who rents them, and which works stand along it.
//!
//! Nobody in the region writes down who lives behind which door: families rent at the market of their
//! town. But rooms near the market place save hours of walking and so cost more, and they go to those
//! who have more to spend. So the streets of a town are gone through from the dearest rooms to the
//! cheapest, and its people from the richest to the poorest, and each street has those whose turn comes
//! there. The sums are those of the town's groups, and the card says how they were shared out.

use super::Ctx;
use super::cards::{head, thing_link};
use crate::inks;
use crate::naming::{LIVINGS, lives_on, party, thing_of_party};
use crate::parts::*;
use base::*;
use board::{Thing, WorksState};
use facts::{RoomKind, Ware};
use land::{Houses, Street};
use std::sync::Arc;
use ui::{El, TextLook};

use crate::act::Act;

/// A street with its rooms, and who has them.
pub(crate) struct Lets {
    street: StreetId,
    /// Pounds a month for a room there.
    rent: f64,
    rooms: f64,
    empty: f64,
    /// The groups that have rooms there, the richest first, and how many.
    who: Vec<(GroupId, f64)>,
}

/// The year in which a street came to be. In an old country the streets were entered on the evening
/// before the first day, and their houses say how old they are.
pub(crate) fn since(s: &Street) -> i32 { s.houses.iter().map(|h| h.built).chain(s.fallen.iter().map(|f| f.built)).chain([s.laid.year()]).min().unwrap_or(s.laid.year()) }

/// Rooms in one house of a row, by its storeys beside the usual.
fn rooms_in(c: &Ctx, h: &Houses) -> f64 {
    let Some(b) = c.facts().builds.get(h.build) else { return 0.0 };
    b.rooms * f64::from(h.storeys.max(1)) / ((f64::from(b.storeys[0].max(1)) + f64::from(b.storeys[1].max(1))) / 2.0)
}

/// All streets of a town, or all lanes of its villages, each with its share of the people.
fn shared_out(c: &Ctx, town: TownId, lanes: bool) -> Vec<Lets> {
    let (b, land) = (c.board(), &c.sight.land);
    let Some(t) = b.towns.get(town) else { return Vec::new() };
    let is_lane = |s: StreetId| b.lane_of.get(s).copied().flatten().is_some();
    let home = c.facts().ware(Ware::Room(RoomKind::Home));
    let usual = if town.index() < b.wares.rows() { b.price(town, home).map_or(0.0, |p| p.to_f64()) } else { 0.0 };
    // Ground is dearest in the middle and falls to the edge, and a room pays for the ground it stands on.
    let edge_m = maths::sqrt(t.built_m2.max(1) as f64 / maths::PI) * 1.3;
    let ground = |at: Spot| maths::lerp(t.ground[0].to_f64(), t.ground[1].to_f64(), (t.middle.far(at) / edge_m).min(1.0));
    let mut all: Vec<Lets> = Vec::new();
    for (id, s) in land.streets.iter().filter(|(id, s)| s.town == town && s.gone.is_none() && is_lane(*id) == lanes) {
        let (mut rooms, mut empty, mut plots) = (0.0, 0.0, 0.0);
        for h in s.houses.iter().filter(|h| h.count > 0) {
            let each = rooms_in(c, h);
            rooms += each * f64::from(h.count);
            empty += each * f64::from(h.empty.min(h.count));
            if let Some(b) = c.facts().builds.get(h.build) { plots += (b.floor_m2 + b.yard_m2) * f64::from(h.count); }
        }
        if rooms <= 0.0 { continue; }
        let at = s.line.at(s.line.length_m() / 2.0).map_or(t.middle, |m| m.0);
        // For now what the ground under one room comes to in a month.
        all.push(Lets { street: id, rent: ground(at) * plots / rooms / 12.0, rooms, empty, who: Vec::new() });
    }
    // The market has one price for a room. It is what they cost in the mean.
    let lived: f64 = all.iter().map(|l| l.rooms).sum::<f64>().max(1e-9);
    let mean = all.iter().map(|l| l.rent * l.rooms).sum::<f64>() / lived;
    for l in &mut all { l.rent = (usual + l.rent - mean).max(usual * 0.1); }
    all.sort_by(|a, b| b.rent.total_cmp(&a.rent).then(a.street.cmp(&b.street)));

    // Those who have most a head go first. Of each way of living so many rent in the villages.
    let mut groups: Vec<(f32, GroupId, f64)> = b
        .groups
        .iter()
        .filter(|(_, g)| g.town == town && g.gone.is_none() && g.rooms > 0.0)
        .map(|(id, g)| {
            let out = f64::from(t.out[g.lives_on as usize]);
            (g.income.iter().sum::<f32>(), id, f64::from(g.rooms) * if lanes { out } else { 1.0 - out })
        })
        .filter(|g| g.2 > 0.01)
        .collect();
    groups.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let (have, wanted): (f64, f64) = (all.iter().map(|l| l.rooms - l.empty).sum(), groups.iter().map(|g| g.2).sum());
    let times = if wanted > 0.0 { have / wanted } else { 0.0 };
    let mut next = groups.into_iter().map(|g| (g.1, g.2 * times)).peekable();
    for l in &mut all {
        let mut free = l.rooms - l.empty;
        while free > 0.01 && let Some(g) = next.peek_mut() {
            let takes = g.1.min(free);
            l.who.push((g.0, takes));
            (free, g.1) = (free - takes, g.1 - takes);
            if g.1 <= 0.01 { next.next(); }
        }
    }
    all
}

fn of_street(c: &Ctx, id: StreetId, s: &Street) -> Arc<Vec<Lets>> {
    let lanes = c.board().lane_of.get(id).copied().flatten().is_some();
    c.run.worked.lets.get(c.number, u64::from(s.town.0) * 2 + u64::from(lanes), || shared_out(c, s.town, lanes))
}

pub(crate) fn card(c: &Ctx, id: StreetId, out: &mut Vec<El<Act>>) {
    let Some(s) = c.sight.land.streets.get(id) else { return };
    let b = c.board();
    out.push(head(c, Thing::Street(id), vec![thing_link(c, Thing::Town(s.town))]));
    let all = of_street(c, id, s);
    let mine = all.iter().find(|l| l.street == id);
    if let Some(l) = mine {
        let mean = all.iter().map(|x| x.rent * x.rooms).sum::<f64>() / all.iter().map(|x| x.rooms).sum::<f64>().max(1e-9);
        out.push(pair(term(c.w("street.rooms"), TextLook::Body, tip("street.rooms").part("street.empty", l.empty.round(), Unit::Count)), El::Text { text: c.num(l.rooms.round(), Unit::Count), look: TextLook::Number }));
        let place = all.iter().position(|x| x.street == id).unwrap_or(0) + 1;
        out.push(pair(
            term(c.w("street.rent"), TextLook::Body, tip("street.rent").part("street.rent.mean", mean, Unit::Pounds)),
            row(8.0, vec![El::Text { text: c.num(l.rent, Unit::Pounds), look: TextLook::Number }, faint(c.say(&Said::new("street.rank").with(Arg::Number(place as f64, Unit::Count)).with(Arg::Number(all.len() as f64, Unit::Count))))]),
        ));
        // Who rents there, and whether they are the rich or the poor of the town.
        let people = |g: GroupId, rooms: f64| b.groups.get(g).map_or(0.0, |x| f64::from(x.women + x.men + x.children) * rooms / f64::from(x.rooms).max(1e-6));
        let income = |list: &mut dyn Iterator<Item = (GroupId, f64)>| {
            let (sum, heads) = list.fold((0.0, 0.0), |a, (g, rooms)| { let n = people(g, rooms); (a.0 + n * b.groups.get(g).map_or(0.0, |x| f64::from(x.income.iter().sum::<f32>())), a.1 + n) });
            if heads > 0.0 { sum / heads } else { 0.0 }
        };
        let (here, town) = (income(&mut l.who.iter().copied()), income(&mut all.iter().flat_map(|x| x.who.iter().copied())));
        let heads: f64 = l.who.iter().map(|w| people(w.0, w.1)).sum();
        out.push(term(c.w("street.who"), TextLook::Heading, tip("street.who")));
        out.push(pair(term(c.w("term.people"), TextLook::Body, tip("street.who")), El::Text { text: c.num(heads.round(), Unit::Count), look: TextLook::Number }));
        out.push(pair(term(c.w("street.income"), TextLook::Body, tip("street.income").part("street.income.town", town, Unit::PoundsAYear)), row(8.0, vec![El::Text { text: c.num(here, Unit::PoundsAYear), look: TextLook::Number }, super::timeline::change(c, Some(here), Some(town))])));
        let mut lives = [0.0f64; LIVINGS.len()];
        for (g, rooms) in &l.who { if let Some(x) = b.groups.get(*g) { lives[x.lives_on as usize] += people(*g, *rooms); } }
        out.push(bar(LIVINGS.iter().enumerate().map(|(i, l)| (lives[i], inks::part(i), Some(tip(lives_on(*l)).number(lives[i].round(), Unit::Count)))).collect(), 9.0));
        let mut who = l.who.clone();
        who.sort_by(|a, b| people(b.0, b.1).total_cmp(&people(a.0, a.1)));
        out.extend(who.iter().take(6).map(|(g, rooms)| pair(thing_link(c, Thing::Group(*g)), small(c.num(people(*g, *rooms).round(), Unit::Count)))));
        if who.len() > 6 { out.push(faint(c.say(&Said::new("and_more").with(Arg::Number((who.len() - 6) as f64, Unit::Count))))); }
    }

    // What one sees standing there: each row of houses with its year and its height, and whose it is.
    out.push(term(c.w("street.standing"), TextLook::Heading, tip("street.standing")));
    let mut houses: Vec<&Houses> = s.houses.iter().filter(|h| h.count > 0).collect();
    houses.sort_by_key(|h| (h.build, h.storeys, h.built));
    // Those of one kind and height together, from the oldest to the newest.
    let mut rows: Vec<&[&Houses]> = houses.chunk_by(|a, b| a.build == b.build && a.storeys == b.storeys).collect();
    let many = |row: &[&Houses]| row.iter().map(|h| h.count).sum::<u32>();
    rows.sort_by_key(|r| std::cmp::Reverse(many(r)));
    out.extend(rows.iter().take(8).map(|r| {
        let (first, last) = (r[0], r[r.len() - 1]);
        let build = &c.facts().builds[first.build];
        let empty: u32 = r.iter().map(|h| h.empty).sum();
        let mut about = tip(format!("build.{}", build.name)).part("street.storeys", f64::from(first.storeys), Unit::Count).part("street.empty", f64::from(empty), Unit::Count);
        // Every one of them with its year, for whoever wants to know.
        if r.len() <= 12 && r.len() > 1 { for h in *r { about = about.part(Word::from(h.built.to_string()), f64::from(h.count), Unit::Count); } }
        let number = Arg::Number(f64::from(many(r)), Unit::Count);
        let said = if first.built == last.built { Said::new("street.houses").with(number).with(Arg::Year(first.built)) } else { Said::new("street.houses.of_years").with(number).with(Arg::Year(first.built)).with(Arg::Year(last.built)) };
        pair(term(c.arg(Arg::Build(first.build)), TextLook::Body, about), small(c.say(&said)))
    }));
    let mut owners: Vec<(Party, f64)> = Vec::new();
    for h in &houses {
        let n = rooms_in(c, h) * f64::from(h.count);
        match owners.iter_mut().find(|o| o.0 == h.owner) { Some(o) => o.1 += n, None => owners.push((h.owner, n)) }
    }
    owners.sort_by(|a, b| b.1.total_cmp(&a.1));
    if !owners.is_empty() {
        let whole: f64 = owners.iter().map(|o| o.1).sum::<f64>().max(1e-9);
        out.push(term(c.w("street.owners"), TextLook::Heading, tip("street.owners")));
        out.extend(owners.iter().take(5).map(|(o, n)| pair(thing_of_party(*o).map_or_else(|| small(c.say(&party(*o))), |t| thing_link(c, t)), small(c.num(n / whole, Unit::Share)))));
    }

    // The works whose gate opens on it.
    const BESIDE_M: f64 = 60.0;
    let along: Vec<(WorksId, f32)> = b
        .works
        .iter()
        .filter(|(_, w)| w.town == s.town && !matches!(w.state, WorksState::Gone | WorksState::Rising))
        .filter(|(_, w)| w.site.and_then(|x| c.sight.land.sites.get(x)).is_some_and(|x| s.line.nearest(x.gate).is_some_and(|n| n.2 <= BESIDE_M)))
        .map(|(id, w)| (id, w.hands))
        .collect();
    if !along.is_empty() {
        out.push(term(c.w("street.works"), TextLook::Heading, tip("street.works")));
        out.extend(along.iter().take(6).map(|(w, hands)| pair(thing_link(c, Thing::Works(*w)), small(c.say(&Said::new("street.hands").with(Arg::Number(f64::from(*hands).round(), Unit::Count)))))));
    }
}
