//! Free ground on another land, over the sea.
//!
//! Whoever clears a piece of the waste beyond his village goes there on foot, and by what the way to market
//! costs he knows how much worse it is than a piece next door ([`crate::held::draws`]). Another shore is something else.
//! There one arrives once, with wife and children, and has to have the fare; and from then on it is the landing over there to which
//! one is near or far. As long as the way over the sea counted as a way to market and nobody paid for it, a
//! fourteenth of a full country moved over 142 kilometres of sea in the first year without a penny; and had they been an
//! ocean, nobody would ever have gone, whatever he had in his purse.
//!
//! So a family that means to go weighs the passage as people do who move to another town: spread over the years
//! that they think ahead when they pack, beside what a year of work is worth. Of the homes of a group those go who have the
//! fare, and they pay it. How dear it is follows from how wide the sea is ([`ways::Link::to_go_m`]), what a seaman earns, how fast
//! ships are, and what an hour on board is worth to those who sit there.
//!
//! The islands off a coast are part of it: whoever farms there has a boat of his own.
//!
//! **And the farm that hires clears nothing over there.** Its hands live in the country of its market, and that ends at the shore. As long
//! as it looked at every wild tract from which something would pay for the freight, it broke ground on the other side of any sea,
//! with labourers who were there one morning and had paid nothing: 9,000 people in the first year over a sea of a million kilometres. On new land
//! those begin who sail. When a market has come of them its own farm hires, and clears.

use crate::Fields;
use crate::given::A_HOUSEHOLD;
use crate::town::TAG_PAY;
use base::*;
use board::{Look, Tray};
use books::{BookAct, Why};
use facts::Medium;

/// A land to which the families of a group could sail.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Crossing {
    land: TractId,
    /// Kilometres to where one lands there.
    pub km: f32,
    /// Pounds for each head.
    fare: f64,
    /// Of the homes of the group, the part that has the fare for all its heads.
    pub can: f32,
    /// Of what a year over there bears, the part that is left beside the passage.
    pub leaves: f32,
}

/// Notes which land each tract is part of, when there are other tracts than yesterday.
pub(crate) fn look_up(f: &mut Fields, look: &Look) {
    if f.lay.lands.len() != look.land.tracts.len() { f.lay.lands = look.land.large_lands(); }
}

/// The land of a market. One that stands on an island is of the coast nearest to it.
fn land_of_town(f: &Fields, look: &Look, town: TownId) -> Option<TractId> {
    let at = look.board.towns.get(town)?.middle;
    let here = look.land.tract_at(at).and_then(|t| f.lay.lands.get(t.index()).copied().flatten());
    here.or_else(|| {
        let far = |i: usize| look.land.tracts[TractId(i as u32)].middle.far(at);
        f.lay.lands.iter().enumerate().filter_map(|(i, l)| Some((far(i), (*l)?))).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map(|x| x.1)
    })
}

/// Does a sea lie between a tract and the market whose farm holds it, or would?
pub(crate) fn parted(f: &Fields, look: &Look, tract: usize, town: TownId) -> bool {
    f.lay.lands.get(tract).copied().flatten().is_some_and(|here| land_of_town(f, look, town).is_some_and(|home| home != here))
}

/// Every other land that is reached from a town, for one of its groups. None where the region has only one land, as most have.
pub(crate) fn crossings(f: &mut Fields, look: &Look, by: GroupId, town: TownId) -> Vec<Crossing> {
    look_up(f, look);
    let lands = &f.lay.lands;
    let Some(home) = land_of_town(f, look, town) else { return Vec::new() };
    if lands.iter().flatten().all(|l| *l == home) { return Vec::new(); }
    let mut out: Vec<Crossing> = Vec::new();
    for (i, land) in lands.iter().enumerate() {
        let Some(land) = land.filter(|l| *l != home) else { continue };
        let r = crate::choose::reach(look, TractId(i as u32));
        let from_here = [(r.near, r.km), (r.next, r.next_km)].into_iter().find(|x| x.0.is_some_and(|n| n.0 == town)).map(|x| x.1);
        if from_here.is_none() && f.town_of[i] != town.0 { continue; }
        // Ground that was given to this market and lies nearer to two others says nothing of the way from here: as nought kilometres it made
        // the passage free. As long as no other tract over there does either nobody knows the way.
        let km = from_here.unwrap_or(f32::INFINITY);
        match out.iter_mut().find(|c| c.land == land) {
            Some(c) => c.km = c.km.min(km),
            None => out.push(Crossing { land, km, fare: f64::INFINITY, can: 0.0, leaves: 0.0 }),
        }
    }
    // Where no ship goes nobody sails.
    let by_sea = look.facts.way_kinds.iter().find(|(_, k)| k.medium == Medium::Sea && k.metre.is_empty()).and_then(|(id, _)| look.board.rates.by_kind.get(id)).filter(|r| r.hours_km > 0.0);
    let (Some(rate), Some(g)) = (by_sea, look.board.groups.get(by)) else { return out };
    let heads = (g.women + g.men + g.children).max(1) as f64;
    let each = look.books.purse_at(Party::Group(by), town).map_or(0.0, |p| look.books.can_pay(p).to_f64()) / heads;
    let wage = f.towns.get(town.index()).map(|t| t.wage as f64).filter(|w| *w > 0.0).unwrap_or(look.given(&cost::given::FIRST_WAGE));
    let hour = cost::travel_hour(look, wage);
    let a_year = wage * cost::year_hours(look, town).0;
    for c in out.iter_mut().filter(|c| c.km.is_finite()) {
        c.fare = c.km as f64 * rate.person(hour) + rate.hours_load * hour;
        // Families of one group differ: where the mean could just pay, half of them can.
        let x = each / c.fare.max(1e-9);
        c.can = (x * x / (1.0 + x * x)) as f32;
        let journey = c.fare * look.given(&A_HOUSEHOLD) / maths::annuity(look.given(&cost::WAITING), look.given(&cost::given::PACKS_YEARS));
        c.leaves = (1.0 - journey / a_year.max(1e-9)).max(0.0) as f32;
    }
    out
}

/// The one to a tract, if it lies on another land.
pub(crate) fn to<'a>(f: &Fields, over: &'a [Crossing], tract: usize) -> Option<(usize, &'a Crossing)> {
    if over.is_empty() { return None; }
    let land = f.lay.lands.get(tract).copied().flatten()?;
    over.iter().enumerate().find(|c| c.1.land == land)
}

/// Those sail who give so many hours of a year to the ground over there, with their children, and pay the skipper.
pub(crate) fn sail(look: &Look, c: &Crossing, by: GroupId, town: TownId, hours: f64, tray: &mut Tray) {
    let Some(g) = look.board.groups.get(by) else { return };
    let grown = (g.women + g.men).max(1) as f64;
    let heads = (g.women + g.men + g.children) as f64 * (hours / (grown * cost::year_hours(look, town).0)).min(1.0);
    let (from, to) = (look.books.purse_at(Party::Group(by), town), look.board.carters.get(town).and_then(|c| c.rides));
    // Where nobody carries for others they go in a boat of their own.
    let (Some(from), Some(to)) = (from, to) else { return };
    let most = Coin::from_f64(heads * c.fare);
    // A fare, like that of a tram. What families pay as freight is for the round through the villages, and the carriers took twenty people for hundreds of tonnes of it.
    if most.is_some() { tray.book(Party::Group(by), TAG_PAY, BookAct::Pay { from, to, most, why: Why::Toll }); }
}
