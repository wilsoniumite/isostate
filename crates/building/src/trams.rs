//! Trams along the streets of a town (design page 14: "Trams and trains draw it out along their
//! lines").
//!
//! Once a year a town whose people have far to walk looks along its streets from the middle outward:
//! where would rails save most? The council lays them, because the streets are its own, borrows on
//! its rates, and has the fares for it. A line goes to the outermost street that brings it more
//! than it costs, and follows the streets there.
//!
//! **What it changes.** `towns` asks how fast one gets on in each direction from the middle, so
//! ground along the line is nearer than it was, rooms are built further out, and people live a tram
//! ride from their work. `trade` runs the cars (`Board::trams`): the town's carriers hire the crews,
//! buy the current and wear out the cars.
//!
//! **Who rides.** Those who live within a few minutes of the line and too far out to walk. They pay
//! the carriers what a kilometre in the car costs, and the council half of what the ride still saves
//! them in time. Where a bus on a good road saves them as much, no
//! rails are laid any more, and those that lie there are taken up when what they bring no longer
//! keeps them.

use crate::project::tag;
use crate::{Building, SELF, begin, given, links, prices, roads};
use base::*;
use board::{Look, Plan, ProjectWhat, Tray};
use books::{BookAct, Why};
use facts::{Medium, WayKind};
use serde::{Deserialize, Serialize};
use ways::{LineAsk, WayAct};

/// A line that runs.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tram {
    pub town: TownId,
    pub links: Vec<LinkId>,
    pub since: Day,
    /// Journeys a day, one way, and kilometres of all of them together.
    pub riders: f32,
    pub km: f32,
    /// Years in which it has not kept itself.
    pub lean: u8,
}

/// A line as it was drawn up: whoever lays it puts his purse to the plan.
pub(crate) struct TramPlan { pub plan: Plan, pub toll: [Price; 2], pub cost: f64, pub sum: TramSum }

/// Journeys a day, kilometres of rails, pounds a year that the fares leave, and pounds for all of it.
#[derive(Clone, Copy, Debug, Default)]
pub struct TramSum { pub a_day: f64, pub km: f64, pub takes: f64, pub cost: f64 }

/// What came of thinking about rails in the streets of a town, and what its council could pay for them.
#[derive(Clone, Copy, Debug)]
pub struct TramThought { pub town: TownId, pub bears: f64, pub sum: TramSum, pub end: NoTram }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoTram {
    NotKnown,
    /// Everybody lives within a walk of the market, or of the rails that lie there.
    Short,
    UnderWay,
    /// A bus on the road is as quick.
    NotFaster,
    NotWorthIt,
    NotToBeHad,
    NoPurse,
    /// Nothing speaks against it: the council comes to it on its day of the year.
    Wanted,
}

/// Rails that lie in a street, with people in the cars.
pub fn is_tram(kind: &WayKind) -> bool { kind.medium == Medium::Rail && !roads::holds_ground(kind) && kind.carriers.iter().any(|c| c.seats > 0.0) }

/// Homes, how far they are from the middle, and where: one for each street of the town itself.
pub(crate) struct Lives { pub at: Spot, pub homes: f64 }

/// Journeys a day that go by a line, and the kilometres of them.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Rides { pub a_day: f64, pub km: f64 }

pub(crate) fn lives(look: &Look, town: TownId) -> Vec<Lives> {
    crate::nets::own_streets(look, town).into_iter().map(|(at, homes)| Lives { at, homes }).collect()
}

/// The share of all journeys to the middle from so far out that are ridden, where a seat goes past.
/// Nobody waits for a tram to go round the corner, and hardly anybody walks an hour.
pub(crate) fn would_ride(look: &Look, km: f64) -> f64 { maths::ease(look.given(&given::TRAM_FROM_KM), look.given(&given::TRAM_ALL_KM), km) * look.given(&given::TRAM_MOST) }

/// Who would ride: of those near the line, the more the further out they live.
fn rides(look: &Look, lives: &[Lives], line: &Line, long_m: f64, from_first: bool, heads: f64) -> Rides {
    let (walks_to, a_day) = (look.given(&given::TRAM_NEAR_M), 2.0 * look.given(&given::TOWN_TRIPS) / rate::YEAR);
    let mut out = Rides::default();
    for l in lives {
        let Some((_, along, _)) = line.nearest_within(l.at, walks_to) else { continue };
        let km = (if from_first { along } else { long_m - along }) / 1000.0;
        let n = l.homes * heads * a_day * would_ride(look, km);
        out.a_day += n;
        out.km += n * km;
    }
    out
}

impl Building {
    pub(crate) fn run_trams(&mut self, look: &Look, tray: &mut Tray) {
        let kinds: Vec<(WayKindId, &WayKind)> = look.facts.way_kinds.iter().filter(|(_, k)| is_tram(k)).collect();
        if kinds.is_empty() { return; }
        let today: Vec<TownId> = look.board.towns_alive().filter(|(_, t)| t.is_town() && look.turn(t.key, 365, "would a tram pay")).map(|t| t.0).collect();
        for town in today {
            let mut lays = false;
            for (id, kind) in &kinds { if prices::knows(look, town, &kind.knows) && self.lay_a_tram(look, tray, town, *id) { lays = true; break; } }
            let sum = kinds.iter().filter(|(_, k)| !lays && prices::knows(look, town, &k.knows)).find_map(|(id, _)| self.tram_for(look, town, *id).ok()).map(|t| (t.cost, t.plan.a_year));
            self.would_have(look, town, board::TownWorkWhat::Tram, sum);
        }
        self.trams.retain(|t| t.links.iter().any(|l| look.ways.links.get(*l).is_some_and(|l| l.closed.is_none())));
        for i in 0..self.trams.len() {
            let Some(key) = look.board.towns.get(self.trams[i].town).map(|t| t.key.and(i as u64)) else { continue };
            if self.trams[i].riders <= 0.0 || look.turn(key, 30, "who rides on the tram") { self.count_riders(look, i); }
            if look.day.of_week() as usize == i % 7 { self.fares(look, tray, &self.trams[i]); }
            if look.turn(key, 365, "does the tram keep itself") { self.judge_tram(look, tray, i); }
        }
    }

    /// Pounds that a rider saves on each kilometre by rail beside the best that he has now: his
    /// feet, or a bus on a road that goes the same way. And what the ride itself costs whoever
    /// runs the cars.
    fn saves_km(&self, look: &Look, town: TownId, kind: WayKindId, line: &Line) -> Option<f64> {
        let hour = roads::travellers_hour(look, town);
        let rail = roads::rate(look, town, kind).filter(|r| r.hours_km > 0.0)?;
        let by_rail = rail.person(hour);
        // His feet, or whatever people there have to go by.
        let mut now = cost::about_km(look, town, prices::common(look, town).map_or(0.0, |c| c.1));
        for id in look.ways.links_in(&line.bounds().grown(200.0), look.day) {
            let l = &look.ways.links[id];
            if look.facts.way_kinds.get(l.kind).is_none_or(|k| k.medium != Medium::Road) { continue; }
            let Some(r) = look.board.rates.by_kind.get(l.kind).filter(|r| r.hours_km > 0.0 && r.person_km < 1.0e5) else { continue };
            now = now.min(r.person(hour));
        }
        Some(now - by_rail).filter(|s| *s > 0.0)
    }

    /// The council lays the line that pays, if it can.
    fn lay_a_tram(&mut self, look: &Look, tray: &mut Tray, town: TownId, kind: WayKindId) -> bool {
        let Ok(t) = self.tram_for(look, town, kind) else { return false };
        let Some((who @ Party::Council(_), purse)) = links::parish(look, town) else { return false };
        let own = Coin::from_f64(t.cost).min(look.books.can_pay(purse).share(look.given(&given::QUAY_PUTS)));
        if own.to_f64() < t.cost * look.given(&given::QUAY_LEAST) { return false; }
        let plan = Plan { for_whom: who, purse, own, ..t.plan };
        self.begin(look, plan, begin::Extra { toll: t.toll, ..begin::Extra::default() }, tray).is_some()
    }

    /// What somebody makes of rails in the streets of a town, for whoever asks why there are none.
    pub(crate) fn thinks_of_a_tram(&self, look: &Look, town: TownId) -> TramThought {
        let bears = links::parish(look, town).map_or(0.0, |(_, p)| look.books.can_pay(p).share(look.given(&given::QUAY_PUTS)).to_f64() / look.given(&given::QUAY_LEAST).max(0.01));
        let mut out = TramThought { town, bears, sum: TramSum::default(), end: NoTram::NotKnown };
        for (id, kind) in look.facts.way_kinds.iter().filter(|(_, k)| is_tram(k)) {
            if !prices::knows(look, town, &kind.knows) { continue; }
            match self.tram_for(look, town, id) {
                Ok(t) => return TramThought { sum: t.sum, end: if bears < t.cost { NoTram::NoPurse } else { NoTram::Wanted }, ..out },
                Err((end, sum)) => (out.end, out.sum) = (end, sum),
            }
        }
        out
    }

    /// Would rails along the streets pay, and where to first? The line as it would be laid, or what speaks against it with the
    /// sum as far as it was done.
    pub(crate) fn tram_for(&self, look: &Look, town: TownId, kind: WayKindId) -> Result<TramPlan, (NoTram, TramSum)> {
        let mut sum = TramSum::default();
        let Some(here) = look.board.towns.get(town) else { return Err((NoTram::Short, sum)) };
        if self.live.iter().any(|p| p.town == town && matches!(&p.plan.what, ProjectWhat::Way { line, .. } if line.kind == kind)) { return Err((NoTram::UnderWay, sum)); }
        let who = Party::Council(town);
        let mut homes = lives(look, town);
        // Those whom a line serves already are no reason for another.
        for t in self.trams.iter().filter(|t| t.town == town) {
            for l in t.links.iter().filter_map(|l| look.ways.links.get(*l)) { homes.retain(|h| l.line.nearest_within(h.at, look.given(&given::TRAM_NEAR_M)).is_none()); }
        }
        let heads = here.people as f64 / lives(look, town).iter().map(|l| l.homes).sum::<f64>().max(1.0);
        // Eight directions, each as far as one in ten of its homes lies beyond.
        const WAYS: usize = 8;
        let mut best: Option<(f64, Spot)> = None;
        for k in 0..WAYS {
            let toward = |s: Spot| {
                let angle = maths::atan2(s.y as f64 - here.middle.y as f64, s.x as f64 - here.middle.x as f64) + maths::PI;
                ((angle / maths::TAU * WAYS as f64) as usize).min(WAYS - 1) == k
            };
            let mut out: Vec<(f64, &Lives)> = homes.iter().filter(|l| toward(l.at)).map(|l| (l.at.far(here.middle), l)).collect();
            out.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.at.cmp(&b.1.at)));
            let all: f64 = out.iter().map(|o| o.1.homes).sum();
            let mut sum = 0.0;
            let Some((far, end)) = out.iter().find(|o| { sum += o.1.homes; sum >= all * 0.9 }).map(|o| (o.0, o.1.at)) else { continue };
            // A line shorter than this one walks.
            if far < look.given(&given::TRAM_LEAST_M) { continue; }
            let straight = Line(vec![here.middle, end]);
            let r = rides(look, &homes, &straight, far, true, heads);
            let score = r.km / far;
            if best.is_none_or(|b| score > b.0) { best = Some((score, end)); }
        }
        let Some((_, end)) = best else { return Err((NoTram::Short, sum)) };
        let straight = Line(vec![here.middle, end]);
        sum.km = straight.length_m() / 1000.0;
        let Some(saves) = self.saves_km(look, town, kind, &straight) else { return Err((NoTram::NotFaster, sum)) };
        let years = maths::annuity(cost::patience_of(look, who), look.given(&given::RECKONS));
        let first = rides(look, &homes, &straight, straight.length_m(), true, heads);
        let fare = saves * look.given(&given::TRAM_FARE);
        let worth = first.km * fare * rate::YEAR * years;
        let seen = cost::Prices::new(*look, town);
        // With the pencil first.
        sum = TramSum { a_day: first.a_day, takes: first.km * fare * rate::YEAR, cost: straight.length_m() * ways::LinePrices::metre(&seen, kind), ..sum };
        if worth < sum.cost { return Err((NoTram::NotWorthIt, sum)); }
        let ask = LineAsk { rough: false, shuns: Vec::new(), kind, from: here.middle, to: end, via: Vec::new(), use_km: first.a_day * rate::YEAR * saves * years, use_m_up: 0.0, reuse: true, most: worth, known: roads::known_builds(look, town) };
        let Some(line) = look.ways.find_line(look.land, look.facts, &ask, &seen) else { return Err((NoTram::NotWorthIt, sum)) };
        let from_first = line.line.0.first().is_some_and(|s| s.far(here.middle) <= line.line.0.last().map_or(f64::INFINITY, |l| l.far(here.middle)));
        let r = rides(look, &homes, &line.line, line.length_m, from_first, heads);
        let takes = r.km * fare * rate::YEAR;
        let why = Said::new("building.tram.saves").with(Arg::Number(r.a_day, Unit::Count)).with(Arg::Number(line.length_m / 1000.0, Unit::Kilometres)).with(Arg::Coin(Coin::from_f64(takes)));
        let ends = [here.middle, end];
        let mut plan = Plan { for_whom: who, purse: PurseId(0), town, what: ProjectWhat::Way { line: Box::new(line), lanes: 1, ends }, plot: None, cost: Coin::NONE, a_year: ByYear::NONE, own: Coin::NONE, why };
        let Some((cost, upkeep, _)) = begin::whole_cost(look, &plan, &[]) else { return Err((NoTram::NotToBeHad, sum)) };
        sum = TramSum { a_day: r.a_day, takes: takes - upkeep, cost, km: straight.length_m() / 1000.0 };
        if (takes - upkeep) * years < cost { return Err((NoTram::NotWorthIt, sum)); }
        (plan.cost, plan.a_year) = (Coin::from_f64(cost), ByYear::of(takes - upkeep).kept());
        Ok(TramPlan { plan, toll: [Price(0), Price::from_f64(fare)], cost, sum })
    }

    /// Rails lie in the street now: from today cars run on them.
    pub(crate) fn tram_opened(&mut self, look: &Look, town: TownId, links: Vec<LinkId>) {
        self.trams.push(Tram { town, links, since: look.day, riders: 0.0, km: 0.0, lean: 0 });
    }

    fn count_riders(&mut self, look: &Look, i: usize) {
        let t = &self.trams[i];
        let Some(here) = look.board.towns.get(t.town) else { return };
        let homes = lives(look, t.town);
        let heads = here.people as f64 / homes.iter().map(|l| l.homes).sum::<f64>().max(1.0);
        let mut all = Rides::default();
        for l in t.links.iter().filter_map(|l| look.ways.links.get(*l)).filter(|l| l.closed.is_none()) {
            let from_first = l.line.0.first().is_some_and(|s| s.far(here.middle) <= l.line.0.last().map_or(f64::INFINITY, |e| e.far(here.middle)));
            let r = rides(look, &homes, &l.line, l.length_m, from_first, heads);
            all.a_day += r.a_day;
            all.km += r.km;
        }
        let t = &mut self.trams[i];
        (t.riders, t.km) = (all.a_day as f32, all.km as f32);
    }

    /// The rails that lie, each with its part of what is ridden.
    pub(crate) fn tram_lines<'a>(trams: &'a [Tram], ways: &'a ways::Ways) -> impl Iterator<Item = board::TramLine> + 'a {
        trams.iter().flat_map(move |t| {
            let lies = |id: &LinkId| ways.links.get(*id).filter(|l| l.closed.is_none()).map(|l| (*id, l.length_m));
            let long: f64 = t.links.iter().filter_map(lies).map(|l| l.1).sum::<f64>().max(1.0);
            t.links.iter().filter_map(lies).map(move |(link, m)| board::TramLine { town: t.town, link, km: ByDay::of(t.km as f64 * m / long).kept() })
        })
    }

    /// Of all who would ride on lines like this one in its town, the part for whom the carriers have a vehicle in their yard.
    fn has_seats(&self, look: &Look, carriers: PurseId, t: &Tram) -> f64 {
        let Some(yard) = look.books.get_purse(carriers).and_then(|p| look.books.store_at(p.owner, t.town)) else { return 0.0 };
        let kind = |t: &Tram| t.links.iter().find_map(|l| look.ways.links.get(*l)).map(|l| l.kind);
        let Some(k) = kind(t).and_then(|k| look.facts.way_kinds.get(k)) else { return 0.0 };
        // Kilometres a day in the seats that stand there, if they went wherever these do.
        let goes = |v: GoodId, k: &WayKind| k.carriers.iter().any(|c| c.seats > 0.0 && c.vehicle == Some(v));
        let part = |c: &facts::Carrier| {
            let v = c.vehicle.filter(|_| c.seats > 0.0 && prices::knows(look, t.town, &c.knows))?;
            let can = look.books.has(yard, v).to_f64() * c.seats * c.km_an_hour * c.hours_a_day * look.given(&cost::given::UNDER_WAY);
            let all: f64 = self.trams.iter().chain(&self.buses).filter(|o| o.town == t.town && kind(o).and_then(|k| look.facts.way_kinds.get(k)).is_some_and(|k| goes(v, k))).map(|o| o.km as f64).sum();
            Some(can / all.max(1e-9))
        };
        k.carriers.iter().filter_map(part).fold(0.0, f64::max).min(1.0)
    }

    /// A week of rides: they pass over the rails, and everybody who lives in the town pays for them.
    pub(crate) fn fares(&self, look: &Look, tray: &mut Tray, t: &Tram) {
        // Where nobody drives a car nobody rides in one, and where there are cars for a tenth of them a tenth do. While only the carriers were asked for and not their cars, whole towns
        // paid every week for buses that nobody had ever seen.
        let Some(carriers) = look.board.carters.get(t.town).and_then(|c| c.rides) else { return };
        let there = self.has_seats(look, carriers, t);
        if there <= 0.0 { return; }
        let km_a_day = t.km as f64 * there;
        let (mut due, mut for_the_ride) = (0.0, 0.0);
        let long: f64 = t.links.iter().filter_map(|l| look.ways.links.get(*l)).map(|l| l.length_m).sum::<f64>().max(1.0);
        for id in &t.links {
            let Some(l) = look.ways.links.get(*id).filter(|l| l.closed.is_none()) else { continue };
            // As many over the whole length as make up all the kilometres that were ridden.
            let through = km_a_day * 1000.0 / long;
            for forth in [true, false] { tray.way(SELF, tag::OTHER, WayAct::Pass { link: *id, forth, tonnes: 0.0, people: (through * 7.0 / 2.0) as f32, near: true }); }
            let km = km_a_day * l.length_m / long * 7.0;
            due += km * l.toll[1].to_f64();
            for_the_ride += km * roads::rate(look, t.town, l.kind).map_or(0.0, |r| r.person_km);
        }
        // Who has the rails, or the road where one pays at a gate.
        let owner = t.links.iter().filter_map(|l| look.ways.links.get(*l)).map(|l| l.owner).find(|o| *o != Party::Nobody);
        let to = owner.and_then(|o| prices::purse_of(look.books, o, t.town));
        if due + for_the_ride <= 0.0 { return; }
        // Whoever lives out in the villages walks into town and not through it.
        let heads = |g: &board::GroupLine| (g.women + g.men + g.children) as f64 * g.inside as f64;
        let of_town: Vec<(GroupId, f64)> = look.board.groups_in(t.town).map(|(id, g)| (id, heads(g))).collect();
        let all: f64 = of_town.iter().map(|g| g.1).sum::<f64>().max(1.0);
        for (id, n) in of_town {
            let Some(from) = prices::purse_of(look.books, Party::Group(id), t.town) else { continue };
            for (to, pounds, why) in to.map(|to| (to, due, Why::Toll)).into_iter().chain([(carriers, for_the_ride, Why::Toll)]) {
                let most = Coin::from_f64(pounds * n / all);
                if most.is_some() { tray.book(Party::Group(id), tag::OTHER, BookAct::Pay { from, to, most, why }); }
            }
        }
    }

    /// Once a year: do the fares still keep the rails? After some lean years they are taken up.
    fn judge_tram(&mut self, look: &Look, tray: &mut Tray, i: usize) {
        let t = &self.trams[i];
        if look.day.years_since(t.since) < 2.0 { return; }
        let takes: f64 = t.links.iter().map(|l| links::income(look, *l)).sum();
        let costs: f64 = t.links.iter().filter_map(|l| self.costs_a_year.get(l)).map(|c| *c as f64).sum();
        let lean = if takes < costs { t.lean + 1 } else { 0 };
        let links = t.links.clone();
        self.trams[i].lean = lean;
        if (lean as f64) < look.given(&given::LEAN_YEARS) { return; }
        for l in links { self.close_link(look, tray, l, Said::new("building.closed.tram")); }
    }
}
