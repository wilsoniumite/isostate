//! Which way between which towns is worth somebody's money.
//!
//! Once a year, on a day of its own, each town has somebody who sits down with last year's
//! loads and prices. They look at every town within reach and every large pit or works
//! near by, first with a pencil: what goes there, what it pays now, what it would pay on
//! rails or water, and what a kilometre has cost elsewhere. Only the best one or two are
//! walked with a level and a chain ([`ways::Ways::find_line`]), because that costs a
//! summer. What was found is remembered, so nobody walks the same line again until much
//! more goes that way.
//!
//! Before anybody walks they look into the purses: what could people along the line, or the
//! county, put in? A line dearer than that is not walked, and whoever walks is told how much
//! it may cost and turns back when it comes to more.

use crate::company::{self, Company, Leg, Standing, Venture};
use crate::names::Named;
use crate::project::{Also, Reckons};
use crate::traffic::{self, Case, Takings, Waiting};
use crate::water::{self, Feeds};
use crate::{Building, begin, given, prices, roads};
use base::*;
use board::{Look, Plan, ProjectWhat};
use facts::{Medium, Travels, WayKind};
use land::SiteUse;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ways::{LineAsk, Rate};

/// What came of looking for a line.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Looked {
    pub day: Day,
    /// Pounds a year it was hoped to take in.
    pub hoped: f32,
    /// What a metre came to beside its bare surface; nought where no line was found.
    pub over: f32,
    /// What moving a cubic metre of earth cost then, beside a metre of the bare surface.
    pub earth: f32,
}

/// What promoters go by with the pencil: how many times its bare surface a line of a kind
/// has come to, and how dear earth was at that time. When a shovel makes digging cheaper the
/// part of it that is earth is reckoned down at once, and not only when somebody has walked
/// another line.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Beside {
    pub over: f32,
    pub earth: f32,
    /// False while it is only what everybody supposes.
    pub walked: bool,
}

impl Beside {
    fn now(&self, earth: f64) -> f64 {
        let dearer = earth / self.earth.max(1e-9) as f64;
        let dearer = if self.earth > 0.0 && dearer.is_finite() { dearer } else { 1.0 };
        1.0 + (self.over as f64 - 1.0).max(0.0) * dearer
    }

    /// Learns from another line that was walked.
    pub fn learn(&mut self, looked: &Looked) {
        if self.walked {
            // What was known, at the earth of today, and a part of the way to what is new.
            let known = self.now(looked.earth as f64) as f32;
            self.over = known + (looked.over - known) * 0.3;
        } else {
            self.over = looked.over;
        }
        self.earth = looked.earth;
        self.walked = true;
    }
}

/// What a cubic metre of earthwork costs beside a metre of a kind's bare surface.
fn earth_beside(seen: &cost::Prices, kind: WayKindId) -> f64 {
    let share = ways::LinePrices::fill(seen) / ways::LinePrices::metre(seen, kind).max(1e-9);
    if share.is_finite() { share } else { 0.0 }
}

/// Two ends of a line, sorted, and its kind. A pit is known by its works, beyond all towns.
pub type Looking = (u64, u64, WayKindId);

pub enum Payer { Company, State }

pub struct Found {
    pub looked: Vec<(Looking, Looked)>,
    /// Kinds that nobody has reckoned with here before, and how dear earth is beside them.
    pub first: Vec<(WayKindId, Beside)>,
    pub venture: Option<(Venture, Payer, f64)>,
}

#[derive(Clone, Copy)]
struct End { town: TownId, works: Option<WorksId>, spot: Spot }

impl End {
    fn of(look: &Look, town: TownId) -> Option<End> { look.board.towns.get(town).filter(|t| t.gone.is_none()).map(|t| End { town, works: None, spot: t.middle }) }
    fn number(self) -> u64 { self.works.map_or(self.town.0 as u64, |w| (1 << 32) + w.0 as u64) }
}

struct Idea<'a> { to: End, kind: WayKindId, of: &'a WayKind, rate: Rate, case: Case, waits: Waiting, km: f64, cost: f64, score: f64 }

/// How many ideas are reckoned closely, and how many lines are walked in one summer.
const CLOSELY: usize = 6;
const WALKED: usize = 2;

impl Building {
    /// One town's yearly look round. Changes nothing, so towns can look at the same time.
    pub(crate) fn promote(&self, look: &Look, town: TownId) -> Found {
        let mut found = Found { looked: Vec::new(), first: Vec::new(), venture: None };
        let Some(here) = End::of(look, town) else { return found };
        let kinds: Vec<(WayKindId, &WayKind, Rate)> = roads::known_kinds(look, town)
            .into_iter()
            .filter(|(_, k)| roads::is_own_line(k) && !k.worn && self.payer(look, town, k).is_some())
            .filter_map(|(id, k)| Some((id, k, roads::rate(look, town, id)?)))
            .collect();
        if kinds.is_empty() { return found; }
        let seen = cost::Prices::new(*look, town);
        let reach = look.given(&given::LOOKS_KM) * 1000.0;
        let years = maths::annuity(look.given(&cost::WAITING), look.given(&given::RECKONS));
        for (id, _, _) in &kinds {
            let earth = earth_beside(&seen, *id) as f32;
            if !self.over.contains_key(id) && earth > 0.0 { found.first.push((*id, Beside { over: look.given(&given::EARTH_TOO) as f32, earth, walked: false })); }
        }

        let mut ideas: Vec<Idea> = Vec::new();
        let mut pencil = |to: End, case: Case, waits_for: bool| {
            for (id, k, rate) in &kinds {
                if self.is_served(look, k.medium, here, to) || self.is_planned(k.medium, here, to) { continue; }
                let km = here.spot.far(to.spot) / 1000.0 * look.given(&given::WINDS);
                if km < 0.5 { continue; }
                let by_line = matches!(k.medium, Medium::Pipe | Medium::Wire);
                if by_line && to.works.is_some() { continue; }
                let (case, waits) = if by_line {
                    Waiting::for_line(look, &self.traffic, town, to.town, k.medium, &case)
                } else if waits_for {
                    (case, Waiting::between(look, town, to.town, k.medium, case.now[0]))
                } else {
                    (case, Waiting::nothing(case.now[0]))
                };
                let new = traffic::with_ends(look, town, rate, k.medium, km, km * 2.0, case.hour, 1.0);
                let t = traffic::takings(look, &case, new, km, &|c| waits.at(c));
                let brings = if matches!(self.payer(look, town, k), Some(Payer::State)) { t.saves } else { t.tolls };
                let over = self.over.get(id).map_or(look.given(&given::EARTH_TOO), |o| o.now(earth_beside(&seen, *id)));
                let metres = km * 1000.0 * ways::LinePrices::metre(&seen, *id) * over;
                let cost = metres + self.rough_ends(look, town, k, &t);
                let score = if cost > 0.0 { brings * years / cost } else { 0.0 };
                ideas.push(Idea { to, kind: *id, of: k, rate: *rate, case, waits, km, cost, score });
            }
        };

        let mut near: Vec<(f64, TownId)> = look.board.towns_alive().filter(|(t, _)| *t != town).map(|(t, l)| (l.middle.far(here.spot), t)).filter(|n| n.0 < reach).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        for (i, (_, other)) in near.iter().enumerate() {
            let (Some(to), Some(case)) = (End::of(look, *other), traffic::case(look, &self.traffic, town, *other)) else { continue };
            // Price gaps are looked up for the neighbours; further off one goes by the loads.
            pencil(to, case, i < 8);
        }
        for (to, case) in self.pits(look, here) { pencil(to, case, false); }

        let pencil_off = look.given(&given::PENCIL).max(0.01);
        ideas.retain(|i| i.score > pencil_off && !self.was_looked_at(look, here, i));
        ideas.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.to.number().cmp(&b.to.number())).then(a.kind.cmp(&b.kind)));
        ideas.truncate(CLOSELY);
        if ideas.is_empty() { return found; }
        let savings = company::savings(look);
        let mut walked = 0;
        for idea in &ideas {
            if walked == WALKED { break; }
            let Some(payer) = self.payer(look, town, idea.of) else { continue };
            // A long line goes by the towns on its way, and is laid one piece after another.
            let mut stops = if idea.to.works.is_some() { Vec::new() } else { via(look, here, idea.to, &near) };
            stops.insert(0, here);
            stops.push(idea.to);
            // The purse first: one piece at a time has to be paid for, and not all at once.
            let bears = self.bears(look, town, idea.of.medium, &payer, &savings, &stops.iter().map(|s| s.town).collect::<Vec<_>>());
            if bears < idea.cost * pencil_off / (stops.len() - 1) as f64 { continue; }
            walked += 1;
            // What goes the whole way comes on top of what goes from stop to stop.
            let through = if stops.len() == 2 {
                Takings::default()
            } else {
                let new = traffic::with_ends(look, town, &idea.rate, idea.of.medium, idea.km, idea.km * 2.0, idea.case.hour, 1.0);
                traffic::takings(look, &idea.case, new, idea.km, &|c| idea.waits.at(c))
            };
            let mut legs: Vec<Option<Leg>> = Vec::new();
            for pair in stops.windows(2) {
                let own = if stops.len() == 2 { Some(idea.case) } else { traffic::case(look, &self.traffic, pair[0].town, pair[1].town) };
                let waits = if stops.len() == 2 { None } else { own.map(|c| Waiting::between(look, pair[0].town, pair[1].town, idea.of.medium, c.now[0])) };
                let leg = own.and_then(|own| self.leg(look, town, idea.kind, [pair[0], pair[1]], &own, waits.as_ref().unwrap_or(&idea.waits), &through, &payer, &seen, bears));
                legs.push(leg);
            }
            let key: Looking = looking(here, idea.to, idea.kind);
            let metre = ways::LinePrices::metre(&seen, idea.kind).max(1e-9);
            let (cost, metres) = legs.iter().flatten().fold((0.0, 0.0), |(c, m), l| (c + l.cost, m + l.line.length_m));
            let over = if metres > 0.0 { cost / metres / metre } else { 0.0 };
            found.looked.push((key, Looked { day: look.day, hoped: idea_hopes(idea) as f32, over: over as f32, earth: earth_beside(&seen, idea.kind) as f32 }));
            if legs.iter().any(Option::is_none) { continue; }
            let mut legs: Vec<Leg> = legs.into_iter().flatten().collect();

            let weeks = metres / 1000.0 * 2.0 + 30.0;
            let whole_way = if matches!(payer, Payer::State) { through.saves } else { through.tolls };
            let a_year: f64 = legs.iter().map(|l| l.a_year).sum::<f64>() + whole_way;
            if self.hope(look, town, a_year, weeks).worth() < cost { continue; }
            // The piece that carries most for its cost comes first, if it is at one end: the
            // others have to be able to follow on from it.
            let last = legs.len() - 1;
            let gain = |l: &Leg| l.a_year / l.cost.max(1.0);
            if last > 0 && gain(&legs[last]) > gain(&legs[0]) { legs.reverse(); }
            let mut first = legs.remove(0);
            // It is hoped to carry its part of what goes the whole way, and is judged by that
            // from here on.
            first.a_year += whole_way * first.line.length_m / metres.max(1.0);
            if matches!(payer, Payer::Company) && self.hope(look, town, first.a_year, weeks).worth() < first.cost { continue; }
            let why = Said::new(if idea.to.works.is_some() { "building.line.to_works" } else { "building.line.between" })
                .with(Arg::WayKind(idea.kind))
                .with(Arg::Town(town))
                .with(idea.to.works.map_or(Arg::Town(idea.to.town), Arg::Works))
                .with(Arg::Number(idea.case.tonnes, Unit::Tonnes))
                .with(Arg::Coin(Coin::from_f64(a_year)));
            let later = legs.iter().map(|l| l.towns).collect();
            found.venture = Some((Venture { home: town, medium: idea.of.medium, leg: first, later, why, by: None }, payer, cost));
            break;
        }
        found
    }

    /// Who would lay a kind of way, as the law stands: a company for its tolls, or the
    /// county for the time everybody saves.
    fn payer(&self, look: &Look, town: TownId, kind: &WayKind) -> Option<Payer> {
        match kind.medium {
            Medium::Road => match roads::law(look, town) { 1 => Some(Payer::Company), 2 => Some(Payer::State), _ => None },
            Medium::Air => Some(Payer::State),
            Medium::Rail | Medium::Canal | Medium::Pipe | Medium::Wire => Some(Payer::Company),
            Medium::River | Medium::Sea => None,
        }
    }

    /// What founders in a town make of a year's income. They differ from one to the next
    /// and from year to year, and the hopeful ones begin.
    fn hope(&self, look: &Look, town: TownId, a_year: f64, weeks: f64) -> cost::Hope {
        let key = look.board.towns.get(town).map_or(key_of("nowhere"), |t| t.key);
        let luck = look.luck(key, "what founders think");
        let own = luck.around(look.given(&cost::WAITING), look.given(&given::PATIENCE_SPREAD));
        let asks: Vec<f64> = look.board.banks.iter().filter(|(_, b)| b.town == town && b.gone.is_none() && !b.stopped && b.door != board::Door::Shut).map(|(_, b)| b.asks[1] as f64).filter(|a| *a > 0.0).collect();
        let lent = if asks.is_empty() { own } else { asks.iter().sum::<f64>() / asks.len() as f64 };
        let part = look.given(&given::OWNERS_PUT);
        cost::Hope {
            a_year,
            grows: luck.nth(1).between(0.0, look.given(&given::HOPEFUL)),
            years: look.given(&given::RECKONS),
            wait: weeks / 52.0,
            scrap: 0.0,
            patience: part * own + (1.0 - part) * lent,
        }
    }

    /// The dearest piece of line that whoever would lay it could pay for: what lies in their
    /// purses, and what a lender puts to it.
    fn bears(&self, look: &Look, town: TownId, medium: Medium, payer: &Payer, savings: &BTreeMap<TownId, f64>, stops: &[TownId]) -> f64 {
        match payer {
            Payer::State => {
                let coin = prices::purse_of(look.books, Party::State, town).map_or(0.0, |p| look.books.coin(p).to_f64());
                coin * look.given(&given::COUNTY_ROAD) / look.given(&given::COUNTY_LEAST).max(0.01)
            }
            Payer::Company => {
                // A company that runs there already has coin of its own.
                let theirs = |c: &&Company| c.medium == medium && stops.contains(&c.town) && c.standing == Standing::Running;
                let own = self.companies.iter().filter(theirs).filter_map(|c| c.purse).map(|p| look.books.coin(p).to_f64()).fold(0.0, f64::max);
                (company::saved_in(savings, stops) + own) / company::least_ever(look).max(0.01)
            }
        }
    }

    /// Does the present way go by the same medium already, for most of its length?
    fn is_served(&self, look: &Look, medium: Medium, a: End, b: End) -> bool {
        if b.works.is_some() {
            return self.stops.iter().any(|s| s.medium == medium && s.spot.far(b.spot) < 800.0);
        }
        let Some(route) = look.board.routes.get(a.town).and_then(|r| r.loads.get(b.town)).and_then(Option::as_ref) else { return false };
        let same: f64 = route
            .links
            .iter()
            .filter_map(|(l, _)| look.ways.links.get(*l))
            .filter(|l| look.facts.way_kinds.get(l.kind).is_some_and(|k| k.medium == medium && roads::is_own_line(k) && !k.worn))
            .map(|l| l.length_m / 1000.0)
            .sum();
        same > route.km as f64 * 0.6
    }

    /// Is somebody at it already, or about to be?
    fn is_planned(&self, medium: Medium, a: End, b: End) -> bool {
        let both = |t: &[TownId; 2]| b.works.is_none() && t.contains(&a.town) && t.contains(&b.town);
        let near = |spot: &Spot| b.works.is_some() && spot.far(b.spot) < 800.0;
        self.companies
            .iter()
            .filter(|c| c.medium == medium)
            .any(|c| c.later.iter().any(both) || c.next.as_ref().is_some_and(|l| both(&l.towns) || l.ends.iter().any(near)) || c.under_way.and_then(|p| self.leg_towns.get(&p)).is_some_and(both))
            || self.live.iter().any(|p| matches!(&p.plan.what, ProjectWhat::Way { ends, .. } if ends.iter().any(near)))
    }

    fn was_looked_at(&self, look: &Look, here: End, idea: &Idea) -> bool {
        self.looked.get(&looking(here, idea.to, idea.kind)).is_some_and(|l| {
            look.day.years_since(l.day) < look.given(&given::LOOKS_AGAIN) && idea_hopes(idea) < l.hoped as f64 * look.given(&given::MORE_GOES)
        })
    }

    /// The two pits or works of a town, away from its middle, that send and take most.
    fn pits(&self, look: &Look, here: End) -> Vec<(End, Case)> {
        let mut all: Vec<(f64, f64, End)> = Vec::new();
        for (id, w) in look.board.works.iter() {
            if w.town != here.town || !matches!(w.state, board::WorksState::Running | board::WorksState::Slack) { continue; }
            let Some(site) = w.site.and_then(|s| look.land.sites.get(s)) else { continue };
            if site.gate.far(here.spot) < 1500.0 { continue; }
            let (mut tonnes, mut coin) = (0.0, 0.0);
            for o in &w.makes {
                let r = &look.facts.recipes[o.recipe];
                let one: f64 = r.makes.iter().chain(&r.takes).map(|(g, n)| look.facts.goods[*g].weight_t * n).sum();
                let main = r.main();
                tonnes += one * o.a_month as f64 * 12.0;
                coin += prices::line(look, here.town, look.facts.ware(facts::Ware::Good(main))).and_then(|l| l.price).map_or(0.0, |p| p.to_f64()) * o.a_month as f64 * 12.0;
            }
            if tonnes > 0.0 { all.push((tonnes, coin, End { town: here.town, works: Some(id), spot: site.gate })); }
        }
        all.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.2.number().cmp(&b.2.number())));
        all.truncate(2);
        all.into_iter()
            .filter_map(|(tonnes, coin, end)| {
                let route = look.ways.route(look.land, end.spot, here.spot, &look.board.rates, Travels::Loose, look.facts)?;
                Some((end, Case { tonnes, people: 0.0, worth_t: coin / tonnes, now: [route.tonne, 0.0], hour: 0.0 }))
            })
            .collect()
    }

    /// Stations or basins at both ends, by the pencil.
    fn rough_ends(&self, look: &Look, town: TownId, kind: &WayKind, t: &Takings) -> f64 {
        ends_of(look, kind, t.tonnes, t.people)
            .into_iter()
            .filter_map(|(b, size, _)| cost::build(look, town, b, size))
            .map(|b| b.coin * 2.0)
            .sum()
    }

    /// One piece of a line, walked and drawn up: its stops, its course, its bill, its toll.
    /// `bears` is the most that whoever pays could pay for it.
    #[allow(clippy::too_many_arguments)]
    fn leg(&self, look: &Look, town: TownId, kind: WayKindId, ends: [End; 2], case: &Case, waits: &Waiting, through: &Takings, payer: &Payer, seen: &cost::Prices, bears: f64) -> Option<Leg> {
        let k = look.facts.way_kinds.get(kind)?;
        let rate = roads::rate(look, town, kind)?;
        let years = maths::annuity(look.given(&cost::WAITING), look.given(&given::RECKONS));
        let km = ends[0].spot.far(ends[1].spot) / 1000.0 * look.given(&given::WINDS);
        let guess = traffic::takings(look, case, traffic::with_ends(look, town, &rate, k.medium, km, km * 2.0, case.hour, 1.0), km, &|c| waits.at(c));
        let (tonnes, people) = (guess.tonnes.max(case.tonnes) + through.tonnes, guess.people.max(case.people) + through.people);
        // No more than it could be worth, as far as a pencil can say, and no more than there is.
        let brings = if matches!(payer, Payer::State) { guess.saves + through.saves } else { guess.tolls + through.tolls };
        let hope = self.hope(look, town, brings, km * 2.0 + 30.0);
        let most = (hope.worth() / look.given(&given::PENCIL).max(0.01)).min(bears);
        if most <= 0.0 { return None; }

        let mut also: Vec<Also> = Vec::new();
        let mut spots = [ends[0].spot, ends[1].spot];
        for (i, end) in ends.iter().enumerate() {
            let toward = ends[1 - i].spot;
            let (spot, own) = self.stop(look, k, *end, toward, tonnes, people, years, i as u8)?;
            spots[i] = spot;
            also.extend(own);
        }
        let hour = case.hour;
        let ask = LineAsk {
            kind,
            from: spots[0],
            to: spots[1],
            use_km: (tonnes * rate.tonne_km + people * (rate.person_km + rate.hours_km * hour)) * years,
            use_m_up: tonnes * rate.tonne_m_up * years,
            reuse: k.medium == Medium::Road,
            most,
            known: roads::known_builds(look, town),
        };
        let line = look.ways.find_line(look.land, look.facts, &ask, seen)?;
        if self.is_shut(look, &line) { return None; }
        if k.medium == Medium::Canal {
            match water::feeder(look, town, &line, tonnes / 365.0) {
                Feeds::NotNeeded => {}
                Feeds::Lake(dam) => also.push(*dam),
                // Without water at the top it would lie dry from June to September.
                Feeds::Dry => return None,
            }
        }

        let real_km = line.length_m / 1000.0;
        let climb = (line.climb_m[0] + line.climb_m[1]) as f64 / 2.0;
        let last = spots.iter().zip(&ends).map(|(s, e)| s.far(e.spot) / 1000.0).sum::<f64>() / 2.0;
        let mut t = traffic::takings(look, case, traffic::with_ends(look, town, &rate, k.medium, real_km, climb, hour, last), real_km, &|c| waits.at(c));
        // A public road has no gate.
        if matches!(payer, Payer::State) {
            t.toll = [0.0; 2];
            t.tolls = t.saves;
        }
        let plan = Plan {
            for_whom: Party::Nobody,
            purse: PurseId(0),
            town,
            what: ProjectWhat::Way { line: Box::new(line), lanes: 1, ends: spots },
            plot: None,
            cost: Coin::NONE,
            a_year: Coin::NONE,
            own: Coin::NONE,
            why: Said::new("building.line.between"),
        };
        let (cost, upkeep, _) = begin::whole_cost(look, &plan, &also)?;
        let ProjectWhat::Way { line, .. } = plan.what else { return None };
        Some(Leg {
            towns: [ends[0].town, ends[1].town],
            ends: spots,
            line: *line,
            lanes: 1,
            also,
            cost,
            a_year: t.tolls - upkeep,
            toll: t.toll.map(Price::from_f64),
            instead_of: None,
            reckons: Reckons { grows: hope.grows, patience: hope.patience },
        })
    }

    /// Where a line stops at one of its ends: at a stop that is there already, at the gate
    /// of a works, or at a new station on the ground where buying out who stands there and
    /// carting to the middle of the town cost least together. That is why the first
    /// railway stops at the edge of an old town, and why a very busy one buys a street.
    #[allow(clippy::too_many_arguments)]
    fn stop(&self, look: &Look, kind: &WayKind, end: End, toward: Spot, tonnes: f64, people: f64, years: f64, which: u8) -> Option<(Spot, Vec<Also>)> {
        if end.works.is_some() { return Some((end.spot, Vec::new())); }
        if let Some(s) = self.stops.iter().filter(|s| s.town == end.town && s.medium == kind.medium && !s.at_works).min_by(|a, b| a.spot.far(toward).total_cmp(&b.spot.far(toward)).then(a.spot.cmp(&b.spot))) {
            return Some((s.spot, Vec::new()));
        }
        let cart = roads::cart_kind(look).and_then(|k| roads::rate(look, end.town, k)).unwrap_or_default();
        let hour = roads::travellers_hour(look, end.town);
        let far_costs = (cart.tonne_km * tonnes + (cart.person_km + cart.hours_km * hour) * people) * years / 1000.0;
        let within = begin::radius_m(look, end.town) + 1200.0;
        let key = look.board.towns.get(end.town)?.key;
        let mut out: Vec<Also> = Vec::new();
        let mut near = end.spot;
        for (n, (build, size, what)) in ends_of(look, kind, tonnes, people).into_iter().enumerate() {
            let b = look.facts.builds.get(build)?;
            let found = begin::plots(look, end.town, b, size, near, if n == 0 { within } else { begin::BESIDE_M }, false, None, Party::Nobody, look.luck(key, "where to stop").nth(n as i64));
            let plot = found
                .into_iter()
                .map(|(coin, p)| (coin + p.gate.far(end.spot) * far_costs, p))
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.gate.cmp(&b.1.gate)))
                .map(|p| p.1);
            let Some(plot) = plot else {
                // Room for the platforms and none for the goods yard: then without it.
                if n == 0 { return None } else { continue }
            };
            if n == 0 { near = plot.gate; }
            out.push(Also { build, size, plot, what, end: Some(which), town: end.town, lake: None });
        }
        Some((near, out))
    }
}

/// One piece of a line that a company has planned, by the traffic there is now, if it costs
/// no more than so much. None when it does not pay.
pub fn leg_between(me: &Building, look: &Look, home: TownId, kind: WayKindId, towns: [TownId; 2], bears: f64) -> Option<Leg> {
    let ends = [End::of(look, towns[0])?, End::of(look, towns[1])?];
    let k = look.facts.way_kinds.get(kind)?;
    let case = traffic::case(look, &me.traffic, towns[0], towns[1])?;
    let waits = Waiting::between(look, towns[0], towns[1], k.medium, case.now[0]);
    let seen = cost::Prices::new(*look, home);
    let leg = me.leg(look, home, kind, ends, &case, &waits, &Takings::default(), &Payer::Company, &seen, bears)?;
    (me.hope(look, home, leg.a_year, leg.line.length_m / 500.0 + 30.0).worth() >= leg.cost).then_some(leg)
}

/// What a line of a kind ends in, and how large it has to be for so much a year.
fn ends_of(look: &Look, kind: &WayKind, tonnes: f64, people: f64) -> Vec<(BuildId, f64, SiteUse)> {
    let named = Named::of(look.facts);
    let mut out = Vec::new();
    let mut add = |build: Option<BuildId>, size: f64, what: SiteUse| {
        let Some(id) = build else { return };
        let Some(b) = look.facts.builds.get(id) else { return };
        // Nobody builds less than the least one, or more than the largest at once.
        out.push((id, base::limit::hold("building: a stop at once", size, b.sizes[0], b.sizes[1].max(b.sizes[0])), what));
    };
    match kind.medium {
        // A tram stops in the street.
        Medium::Rail if !roads::holds_ground(kind) => {}
        Medium::Rail => {
            if people > 0.0 || tonnes <= 0.0 { add(named.station, people / 365.0 / look.given(&given::STATION_DAY), SiteUse::Station); }
            if tonnes > 0.0 { add(named.goods_yard, tonnes / 365.0 / look.given(&given::GOODS_DAY), SiteUse::Station); }
        }
        Medium::Canal => add(named.quay, tonnes / look.given(&given::QUAY_T), SiteUse::Harbour),
        Medium::Air => add(named.airfield, people / 1_000_000.0, SiteUse::Station),
        Medium::Road | Medium::River | Medium::Sea | Medium::Pipe | Medium::Wire => {}
    }
    out
}

fn idea_hopes(i: &Idea) -> f64 { i.case.tonnes * i.case.now[0] + i.case.people * i.case.now[1] + i.waits.at(i.case.now[0] * 0.5) }

fn looking(a: End, b: End, kind: WayKindId) -> Looking {
    let (x, y) = (a.number(), b.number());
    (x.min(y), x.max(y), kind)
}

/// Towns that lie on the way from one to another, in order: a line between two large towns
/// is for the small ones between them too, and opens as far as the first.
fn via(look: &Look, a: End, b: End, near: &[(f64, TownId)]) -> Vec<End> {
    let whole = a.spot.far(b.spot);
    if whole < 25_000.0 { return Vec::new(); }
    let mut on: Vec<(f64, u32, End)> = near
        .iter()
        .filter_map(|(from_a, t)| {
            let line = look.board.towns.get(*t)?;
            let to_b = line.middle.far(b.spot);
            (*t != b.town && *from_a > 8000.0 && to_b > 8000.0 && from_a + to_b < whole * 1.08).then_some((*from_a, line.people, End { town: *t, works: None, spot: line.middle }))
        })
        .collect();
    // The largest first; the others only if they are not on top of one that is chosen.
    on.sort_by(|x, y| y.1.cmp(&x.1).then(x.2.town.cmp(&y.2.town)));
    let mut chosen: Vec<(f64, u32, End)> = Vec::new();
    for o in on {
        if chosen.iter().all(|c| (c.0 - o.0).abs() > 12_000.0) { chosen.push(o); }
    }
    chosen.sort_by(|x, y| x.0.total_cmp(&y.0));
    chosen.into_iter().map(|c| c.2).collect()
}
