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
use crate::traffic::{self, Case, Goes, Loads, Takings};
use crate::water::{self, Feeds};
use crate::{Building, begin, given, links, prices, roads, stretch};
use base::*;
use board::{Gains, Look, Plan, ProjectWhat, WorkSort};
use facts::{Medium, Travels, WayKind};
use judging::Answered;
use land::SiteUse;
use serde::{Deserialize, Serialize};
use rayon::prelude::*;
use ways::{LineAsk, LinePlan, Rate};

/// What came of looking for a line.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Looked {
    /// By the pencil: what it was hoped to bring in all the years one reckons with, beside what it
    /// was thought to cost.
    pub asked: Answered,
    /// What came of it.
    pub end: EndOfIt,
    /// How steep the ground lies between its ends ([`steepness`]), and what a metre came to beside its bare surface, in cubic metres of earth
    /// that could have been moved for it; nought where no line was found.
    pub steep: u8,
    pub cubes: f32,
    /// Metres of that line, and which part of what it would cost its upkeep takes in a year.
    pub long_m: f32,
    pub keeps: f32,
}

impl Looked {
    /// What the same line would come to today, without what stands at its ends.
    fn costs(&self, seen: &cost::Prices, kind: WayKindId) -> Option<f64> {
        (self.cubes > 0.0 && self.long_m > 0.0).then(|| self.long_m as f64 * (ways::LinePrices::metre(seen, kind) + self.cubes as f64 * ways::LinePrices::fill(seen)))
    }
    /// For how many years nobody goes out again. Next year a yard may be for sale, or timber to be had.
    fn holds_for(&self, look: &Look) -> f64 { if matches!(self.end, EndOfIt::NoStop | EndOfIt::NotToBeHad) { 1.0 } else { look.given(&given::LOOKS_AGAIN) } }
}

/// What promoters go by with the pencil for all that a line takes beside its bare surface: earth, bridges, locks and ground. It is what the last ones came
/// to that were walked over ground as steep as this, told in cubic metres of earth moved for each metre of line. So a shovel that digs cheaper, or a town where
/// rails or stone are dear, change the one part of the bill and not the other.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Beside {
    pub cubes: f32,
    /// The day on which the last of them was walked. What was learnt so long ago that nobody talks of it any more is no better than what everybody supposes.
    pub day: Day,
}

impl Beside {
    fn now(&self, look: &Look, supposed: f64) -> f64 {
        let left = maths::pow(0.5, look.day.years_since(self.day).max(0.0) / look.given(&given::TALKED_OF).max(0.1));
        supposed + (self.cubes as f64 - supposed) * left
    }

    /// Another line was walked: a part of the way from what was known to what is new.
    fn learn(&mut self, look: &Look, looked: &Looked, supposed: f64) {
        let known = self.now(look, supposed);
        *self = Beside { cubes: (known + (looked.cubes as f64 - known) * look.given(&given::LEARNS_BY)) as f32, day: look.day };
    }
}

/// How steep the ground lies between two places, as anybody knows who has gone from the one to the other: metres up and down for each metre of the way, in
/// four sorts. A canal takes its locks by them, a railway its cuttings.
fn steepness(look: &Look, a: Spot, b: Spot) -> u8 {
    const LOOKS_M: f64 = 500.0;
    const SORTS: [f64; 3] = [0.015, 0.04, 0.08];
    let far = a.far(b);
    let n = (far / LOOKS_M).ceil().max(1.0) as usize;
    let highs = (0..=n).map(|i| look.land.height(a.toward(b, i as f64 / n as f64)) as f64);
    let (mut last, mut all) = (None, 0.0);
    for h in highs { if let Some(l) = last.replace(h) { all += f64::abs(h - l); } }
    SORTS.iter().take_while(|s| all / far.max(1.0) >= **s).count() as u8
}

/// What everybody supposes before a line of a kind has been walked here. A road is made where
/// carts have gone before: they found the easy slopes, and its bed lies there. Whatever needs a
/// line of its own has to cut and fill for it. In cubic metres of earth for each metre of line.
fn supposed(look: &Look, seen: &cost::Prices, kind: WayKindId) -> f64 {
    let lies = look.facts.way_kinds.get(kind).is_some_and(|k| !roads::is_own_line(k));
    if lies { return 0.0; }
    let cubes = (look.given(&given::EARTH_TOO) - 1.0) * ways::LinePrices::metre(seen, kind) / ways::LinePrices::fill(seen).max(1e-9);
    if cubes.is_finite() { cubes } else { 0.0 }
}

/// Two ends of a line, sorted, and its kind. A pit is known by its works, beyond all towns.
pub type Looking = (u64, u64, WayKindId);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Payer { Company, State }

impl Payer {
    /// What a line is laid for, in words: tolls, or on a public road, where nobody asks for one, what everybody saves.
    pub fn hopes(self, to_works: bool) -> &'static str {
        match (self, to_works) {
            (Payer::Company, false) => "building.line.between",
            (Payer::Company, true) => "building.line.to_works",
            (Payer::State, false) => "building.line.between.saves",
            (Payer::State, true) => "building.line.to_works.saves",
        }
    }
}

pub struct Found {
    pub looked: Vec<(Looking, Looked)>,
    pub venture: Option<(Venture, Payer)>,
}

/// What came of thinking about one line, for whoever asks why there is none: the sum as it was
/// done, and what spoke against it.
#[derive(Clone, Debug)]
pub struct Thought {
    pub kind: WayKindId,
    pub towns: [TownId; 2],
    /// The pit or works at its far end, if it is no town.
    pub works: Option<WorksId>,
    pub km: f64,
    /// Tonnes and travellers a year now, and what each of them pays now and would pay there
    /// before any toll.
    pub loads: [f64; 2],
    pub now: [f64; 2],
    pub new: [f64; 2],
    /// Pounds a year it was hoped to bring whoever pays for it, what it would cost, and what
    /// they could pay at most.
    pub brings: f64,
    pub cost: f64,
    pub bears: f64,
    pub end: EndOfIt,
    /// The day it was walked, if that was in some earlier year and nobody has walked it since
    /// because it has not become much better.
    pub walked: Option<Day>,
    /// How the sum was done, as far as it was done with the pencil.
    pub sum: PencilSum,
}

/// The parts of a sum with the pencil.
#[derive(Clone, Debug, Default)]
pub struct PencilSum {
    /// Pounds a year: what comes in at the best toll, what everybody would save if nobody asked for one, and what is left to
    /// those along it beside the toll.
    pub tolls: f64,
    pub saves: f64,
    pub beside: f64,
    /// Pounds that a tonne and a traveller pay as toll for the whole way, and tonnes and travellers that go at that.
    pub toll: [f64; 2],
    pub go: [f64; 2],
    /// Pounds for a metre of its bare surface, how many times that a metre comes to, and pounds for what stands at its ends.
    pub metre: f64,
    pub over: f64,
    pub ends: f64,
    /// Pounds for an hour of common work there, to tell all of it in hours.
    pub hour: f64,
    /// What goes there and would go there, good by good, the most first.
    pub goods: Vec<traffic::WouldGo>,
}

/// How far somebody got with the thought of a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum EndOfIt {
    /// Nobody here knows how to lay one, or nothing would move on it.
    NotKnown,
    /// The law makes it nobody's business.
    NobodysBusiness,
    /// Such a way leads there already.
    ThereAlready,
    /// Somebody is at it.
    UnderWay,
    /// By the pencil it does not bring nearly what it costs.
    BringsTooLittle,
    /// Something better was walked first.
    OthersFirst,
    /// Nobody has the coin.
    NoPurse,
    /// There is no room for a station or a basin at one of its ends.
    NoStop,
    /// Somebody went to look, and the cheapest line is dearer than it could be worth or than
    /// anybody could pay.
    TooDear,
    /// There is none at any price that comes near that.
    NoLine,
    /// Without a lake above its highest lock a canal would lie dry in summer, and there is no
    /// valley for one.
    NoWater,
    /// Something it needs is not to be had, or somebody will not sell the ground.
    NotToBeHad,
    /// The player has closed such a way there.
    Closed,
    /// It was drawn up and does not bring what it costs.
    NotWorthIt,
    /// It would pay as it was drawn up. But the last ones came to so much more than their bills that
    /// nobody believes this one.
    NotBelieved,
    /// Somebody begins it.
    Begun,
}

#[derive(Clone, Copy)]
struct End { town: TownId, works: Option<WorksId>, spot: Spot }

impl End {
    fn of(look: &Look, town: TownId) -> Option<End> { look.board.towns.get(town).filter(|t| t.gone.is_none()).map(|t| End { town, works: None, spot: t.middle }) }
    fn number(self) -> u64 { self.works.map_or(self.town.0 as u64, |w| (1 << 32) + w.0 as u64) }
}

struct Idea<'a> {
    to: End,
    kind: WayKindId,
    of: &'a WayKind,
    rate: Rate,
    case: Case,
    loads: Loads,
    km: f64,
    cost: f64,
    score: f64,
    /// Its place among the thoughts that are told.
    thought: usize,
}

/// Weeks before the work itself: lists of owners lie open, lenders are asked, ground is staked.
pub(crate) const FIRST_WEEKS: f64 = 26.0;

/// So many places for stations are tried in vain before a line is given up, both ends together.
const STOPS_TRIED: usize = 8;

/// So many times what may be spent somebody looks before they say that there is no line at all.
const LOOKS_PAST: f64 = 4.0;

/// How many ideas are reckoned closely, and how many lines are walked in one summer.
const CLOSELY: usize = 6;
const WALKED: usize = 2;

impl Building {
    /// One town's yearly look round. Changes nothing, so towns can look at the same time.
    /// `told` hears of every line that was thought of, if anybody listens.
    pub(crate) fn promote(&self, look: &Look, town: TownId, mut told: Option<&mut Vec<Thought>>) -> Found {
        let mut found = Found { looked: Vec::new(), venture: None };
        let Some(here) = End::of(look, town) else { return found };
        let kinds: Vec<(WayKindId, &WayKind, Rate)> = roads::known_kinds(look, town)
            .into_iter()
            .filter(|(_, k)| !k.worn && self.payer(look, town, k).is_some())
            .filter_map(|(id, k)| Some((id, k, roads::rate(look, town, id)?)))
            .collect();
        if let Some(told) = &mut told {
            for (id, k) in look.facts.way_kinds.iter().filter(|(_, k)| !k.worn && !k.metre.is_empty()) {
                if kinds.iter().any(|x| x.0 == id) { continue; }
                let end = if self.payer(look, town, k).is_none() { EndOfIt::NobodysBusiness } else { EndOfIt::NotKnown };
                told.push(Thought { kind: id, towns: [town, town], works: None, km: 0.0, loads: [0.0; 2], now: [0.0; 2], new: [0.0; 2], brings: 0.0, cost: 0.0, bears: 0.0, end, walked: None, sum: PencilSum::default() });
            }
        }
        if kinds.is_empty() { return found; }
        let seen = cost::Prices::new(*look, town);
        let reach = look.given(&given::LOOKS_KM) * 1000.0;
        let years = maths::annuity(look.given(&cost::WAITING), look.given(&given::RECKONS));
        let mut ideas: Vec<Idea> = Vec::new();
        // `hops` are the towns on the way and what goes from each to the next and no further. A line of a
        // hundred kilometres lives by journeys of twenty, and whoever looks only at its two ends does not
        // find it.
        let mut pencil = |to: End, case: Case, on: &[End], hops: &[(f64, Case)]| {
            for (id, k, rate) in &kinds {
                let by_line = matches!(k.medium, Medium::Pipe | Medium::Wire);
                let km = here.spot.far(to.spot) / 1000.0 * look.given(&given::WINDS);
                // Nobody flies to a pit.
                if km < 0.5 || to.works.is_some() && (by_line || k.medium == Medium::Air) { continue; }
                let mut thought = Thought { kind: *id, towns: [town, to.town], works: to.works, km, loads: [case.tonnes, case.people], now: case.now, new: [0.0; 2], brings: 0.0, cost: 0.0, bears: 0.0, end: EndOfIt::ThereAlready, walked: None, sum: PencilSum::default() };
                let there = self.is_served(look, *id, here, to);
                if there || self.is_planned(look, k.medium, here, to) {
                    if !there { thought.end = EndOfIt::UnderWay; }
                    if let Some(told) = &mut told { told.push(thought); }
                    continue;
                }
                let (case, loads) = if to.works.is_some() { (case, Loads::only(look, &case)) } else { self.loads(look, k.medium, town, to.town, case) };
                let carts = [Some(1.0), to.works.is_none().then_some(1.0)];
                let new = traffic::with_ends(look, town, rate, k.medium, km, km * 2.0, case.hour, carts);
                let mut t = traffic::takings(look, &case, new, km, &loads);
                if !by_line && k.medium != Medium::Air {
                    for (km, hop) in hops {
                        let new = traffic::with_ends(look, town, rate, k.medium, *km, km * 2.0, hop.hour, [Some(1.0); 2]);
                        t.add(&traffic::takings(look, hop, new, *km, &Loads::only(look, hop)));
                    }
                }
                let new = new.pays;
                // What it leaves to those who live along it stands beside the tolls, for they put in coin for
                // it. A road that takes in little may be worth a good deal to them.
                let brings = if matches!(self.payer(look, town, k), Some(Payer::State)) {
                    t.saves
                } else if by_line || to.works.is_some() {
                    t.tolls
                } else {
                    let left = |i: usize| (case.now[i] - new[i] - t.toll[i] * km).max(0.0);
                    t.tolls + company::beside(look, &Some(Gains { towns: [town, to.town], tonne: left(0), person: left(1), was: case.now[0] }))
                };
                let bare = ways::LinePrices::metre(&seen, *id);
                // Whoever has a line of this very course in his desk goes by that.
                let known = self.looked.get(&looking(here, to, *id)).filter(|l| look.day.years_since(l.asked.day) < look.given(&given::LOOKS_AGAIN)).and_then(|l| l.costs(&seen, *id));
                let metres = known.unwrap_or_else(|| km * 1000.0 * (bare + self.beside_it(look, &seen, *id, here.spot, to.spot) * ways::LinePrices::fill(&seen)));
                let metre = metres / (km * 1000.0);
                // Trains and boats stop in the towns on the way, and nobody lands there.
                let on = if k.medium == Medium::Air { &[][..] } else { on };
                let ends = self.rough_ends(look, town, k, &t, &[&[here, to], on].concat());
                let cost = metres + ends;
                let score = if cost > 0.0 { brings * years / cost } else { 0.0 };
                (thought.now, thought.new, thought.brings, thought.cost, thought.end) = (case.now, new, brings, cost, EndOfIt::BringsTooLittle);
                thought.loads = [t.tonnes.max(case.tonnes), t.people.max(case.people)];
                let place = told.as_ref().map_or(0, |t| t.len());
                if let Some(told) = &mut told {
                    let goods = loads.told([new[0] + t.toll[0] * km, new[0]]);
                    thought.sum = PencilSum { tolls: t.tolls, saves: t.saves, beside: brings - t.tolls, toll: t.toll.map(|x| x * km), go: [t.tonnes, t.people], metre: bare, over: metre / bare.max(1e-9), ends, hour: prices::common(look, town).map_or(0.0, |c| c.1), goods };
                    told.push(thought);
                }
                ideas.push(Idea { to, kind: *id, of: k, rate: *rate, case, loads, km, cost, score, thought: place });
            }
        };

        let mut near: Vec<(f64, TownId)> = look.board.towns_alive().filter(|(t, _)| *t != town).map(|(t, l)| (l.middle.far(here.spot), t)).filter(|n| n.0 < reach).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        for (_, other) in &near {
            let (Some(to), Some(case)) = (End::of(look, *other), traffic::case(look, &self.traffic, town, *other)) else { continue };
            let on = via(look, here, to, &near);
            let hops = self.hops(look, here, to, &on, &case);
            pencil(to, case, &on, &hops);
        }
        for (to, case) in self.pits(look, here) { pencil(to, case, &[], &[]); }

        // Whoever listens hears how far each of them got, and what it was held against last.
        let mut end = |i: &Idea, how: EndOfIt, sums: Option<[f64; 3]>, walked: Option<Day>| if let Some(t) = told.as_mut().and_then(|t| t.get_mut(i.thought)) {
            (t.end, t.walked) = (how, walked);
            if let Some([brings, cost, bears]) = sums { (t.brings, t.cost, t.bears) = (brings, cost, bears); }
        };
        let pencil_off = look.given(&given::PENCIL).max(0.01);
        ideas.retain(|i| {
            if i.score <= pencil_off { return false; }
            let known = self.was_looked_at(look, town, here, i, years);
            end(i, known.map_or(EndOfIt::OthersFirst, |l| l.end), None, known.map(|l| l.asked.day));
            known.is_none()
        });
        ideas.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.to.number().cmp(&b.to.number())).then(a.kind.cmp(&b.kind)));
        ideas.truncate(CLOSELY);
        if ideas.is_empty() { return found; }
        let mut walked = 0;
        for idea in &ideas {
            if walked == WALKED { break; }
            let Some(payer) = self.payer(look, town, idea.of) else { continue };
            // A long line goes by the towns on its way, and is laid one piece after another. Nobody lands at
            // each of them.
            let mut stops = if idea.to.works.is_some() || idea.of.medium == Medium::Air { Vec::new() } else { via(look, here, idea.to, &near) };
            stops.insert(0, here);
            stops.push(idea.to);
            // Nobody lays a piece of it beside somebody who is at the same piece.
            if stops.len() > 2 && stops.windows(2).any(|p| self.is_planned(look, idea.of.medium, p[0], p[1])) {
                end(idea, EndOfIt::UnderWay, None, None);
                continue;
            }
            // The purse first: one piece at a time has to be paid for, and not all at once.
            let earns = self.hope(look, town, idea.score * idea.cost / years, rate::WEEKS_IN_YEAR).earns_on(idea.cost);
            let bears = self.bears(look, town, idea.of.medium, &payer, earns, &stops.iter().map(|s| s.town).collect::<Vec<_>>());
            if bears < idea.cost * pencil_off / (stops.len() - 1) as f64 {
                end(idea, EndOfIt::NoPurse, Some([idea.score * idea.cost / years, idea.cost, bears]), None);
                continue;
            }
            walked += 1;
            // What goes the whole way comes on top of what goes from stop to stop.
            let through = if stops.len() == 2 {
                Takings::default()
            } else {
                let new = traffic::with_ends(look, town, &idea.rate, idea.of.medium, idea.km, idea.km * 2.0, idea.case.hour, [Some(1.0); 2]);
                traffic::takings(look, &idea.case, new, idea.km, &idea.loads)
            };
            let mut legs: Vec<Leg> = Vec::new();
            let mut stuck: Option<EndOfIt> = None;
            let mut learnt: Vec<(f64, f64)> = Vec::new();
            let walk = |pair: &[End], learnt: &mut Vec<(f64, f64)>, rough: bool| -> Result<Leg, EndOfIt> {
                // Each has the list of prices in his own pocket.
                let seen = cost::Prices::new(*look, town);
                let own = if stops.len() == 2 { Some(idea.case) } else { traffic::case(look, &self.traffic, pair[0].town, pair[1].town).map(|c| c.less(&idea.case)) };
                let loads = if stops.len() == 2 { None } else { own.map(|c| Loads::between(look, &self.traffic, pair[0].town, pair[1].town, idea.of.medium, &c)) };
                own.ok_or(EndOfIt::NoLine).and_then(|own| self.leg(look, town, idea.kind, [pair[0], pair[1]], &own, loads.as_ref().unwrap_or(&idea.loads), &through, &payer, &seen, bears, learnt, rough))
            };
            // One man walks each stretch, all on the same day.
            let walks: Vec<_> = stops.par_windows(2).with_max_len(1).map(|pair| { let mut learnt = Vec::new(); (walk(pair, &mut learnt, true), learnt) }).collect();
            for (leg, by_him) in walks {
                match leg {
                    Ok(leg) => legs.push(leg),
                    // Of a stretch for which he has a line, its own price counts, and not that of a dearer course which he looked at as well.
                    Err(why) => {
                        learnt.extend(by_him);
                        stuck = stuck.or(Some(why));
                    }
                }
            }
            let key: Looking = looking(here, idea.to, idea.kind);
            let metre = ways::LinePrices::metre(&seen, idea.kind).max(1e-9);
            let (cost, metres) = legs.iter().fold((0.0, 0.0), |(c, m), l| (c + l.cost, m + l.line.length_m));
            // What stands at its ends is no part of what a metre comes to: with the pencil that is reckoned by itself.
            let built_in = |l: &Leg| if matches!(payer, Payer::Company) { company::builds_in(look, l.towns) } else { town };
            let at_ends: f64 = legs.iter().map(|l| begin::at_its_ends(look, built_in(l), l.also.iter().filter(|a| a.end.is_some()))).sum();
            let (all, long) = learnt.iter().fold((cost - at_ends, metres), |(c, m), l| (c + l.0, m + l.1));
            let cubes = if long > 0.0 { ((all / long - metre) / ways::LinePrices::fill(&seen).max(1e-9)).max(0.0) } else { 0.0 };
            let keeps = legs.iter().map(|l| l.upkeep).sum::<f64>() / cost.max(1.0);
            found.looked.push((key, Looked { asked: Answered { day: look.day, hoped: idea.score as f32 }, end: stuck.unwrap_or(EndOfIt::NotWorthIt), steep: steepness(look, here.spot, idea.to.spot), cubes: cubes as f32, long_m: long as f32, keeps: keeps as f32 }));
            if let Some(why) = stuck {
                end(idea, why, Some([idea.score * idea.cost / years, idea.cost, bears]), None);
                continue;
            }
            // Where one piece ends and the next begins there is one station, and both have it on their bill.
            let cost = cost - legs.iter().skip(1).map(|l| begin::at_its_ends(look, built_in(l), l.also.iter().filter(|a| a.end == Some(0)))).sum::<f64>();

            // The pieces follow one another, but the first earns while the next is built.
            let weeks = legs.iter().map(|l| l.weeks).fold(0.0, f64::max);
            let whole_way = if matches!(payer, Payer::State) { through.saves } else { through.tolls };
            let a_year: f64 = legs.iter().map(|l| l.a_year).sum::<f64>() + whole_way;
            // Whoever lives along it gains beside that, and puts in coin for it. But the line has to keep
            // itself: nobody sends the menders for his neighbour's sake.
            let beside: f64 = legs.iter().map(|l| company::beside(look, &l.gains)).sum();
            end(idea, EndOfIt::NotWorthIt, Some([a_year, cost, bears]), None);
            if a_year < 0.0 { continue; }
            let worth = self.hope(look, town, a_year + beside, weeks).worth();
            if worth < cost { continue; }
            // Who puts coin in has heard what the last ones came to.
            let came_to = look.board.came_to(WorkSort::Way(idea.kind));
            if worth < cost * came_to {
                end(idea, EndOfIt::NotBelieved, Some([a_year, cost * came_to, bears]), None);
                continue;
            }
            // The piece that carries most for its cost comes first, if it is at one end: the
            // others have to be able to follow on from it.
            let last = legs.len() - 1;
            let gain = |l: &Leg| l.a_year / l.cost.max(1.0);
            if last > 0 && gain(&legs[last]) > gain(&legs[0]) { legs.reverse(); }
            // So far he has only looked it over. Now he goes along it with a chain, and what that says counts.
            let at = legs.remove(0).towns;
            let Some(mut first) = stops.windows(2).find(|p| [p[0].town, p[1].town] == at).and_then(|p| walk(p, &mut Vec::new(), false).ok()) else { continue };
            // It is hoped to carry its part of what goes the whole way, and is judged by that
            // from here on.
            first.a_year += whole_way * first.line.length_m / metres.max(1.0);
            first.reckons.beside = company::beside(look, &first.gains);
            if matches!(payer, Payer::Company) && self.hope(look, town, first.a_year + first.reckons.beside, first.weeks).worth() < first.cost { continue; }
            let why = Said::new(payer.hopes(idea.to.works.is_some()))
                .with(Arg::WayKind(idea.kind))
                .with(Arg::Town(town))
                .with(idea.to.works.map_or(Arg::Town(idea.to.town), Arg::Works))
                .with(Arg::Number(idea.case.tonnes, Unit::Tonnes))
                .with(Arg::Coin(Coin::from_f64(a_year)));
            let later = legs.iter().map(|l| l.towns).collect();
            end(idea, EndOfIt::Begun, None, None);
            found.venture = Some((Venture { home: town, medium: idea.of.medium, leg: first, later, why, by: None }, payer));
            break;
        }
        found
    }

    /// What a metre of a line comes to beside its bare surface, by the pencil, in cubic metres of earth.
    fn beside_it(&self, look: &Look, seen: &cost::Prices, kind: WayKindId, a: Spot, b: Spot) -> f64 {
        let supposed = supposed(look, seen, kind);
        self.over.get(&(kind, steepness(look, a, b))).map_or(supposed, |o| o.now(look, supposed))
    }

    /// Somebody has come home from walking a line.
    pub(crate) fn learn_from(&mut self, look: &Look, home: TownId, kind: WayKindId, looked: &Looked) {
        if looked.cubes <= 0.0 { return; }
        let supposed = supposed(look, &cost::Prices::new(*look, home), kind);
        self.over.entry((kind, looked.steep)).or_insert(Beside { cubes: looked.cubes, day: look.day }).learn(look, looked, supposed);
    }

    /// Who would lay a kind of way, as the law stands: a company for its tolls, or the
    /// county for the time everybody saves.
    pub(crate) fn payer(&self, look: &Look, town: TownId, kind: &WayKind) -> Option<Payer> {
        match kind.medium {
            Medium::Road => match roads::law(look, town) { 1 => Some(Payer::Company), 2 => Some(Payer::State), _ => None },
            Medium::Air => Some(Payer::State),
            Medium::Rail | Medium::Canal | Medium::Pipe | Medium::Wire => Some(Payer::Company),
            Medium::River | Medium::Sea => None,
        }
    }

    /// What founders in a town make of a year's income. They differ from one to the next
    /// and from year to year, and the hopeful ones begin.
    pub(crate) fn hope(&self, look: &Look, town: TownId, a_year: f64, weeks: f64) -> cost::Hope {
        let key = look.board.towns.get(town).map_or(key_of("nowhere"), |t| t.key);
        let luck = look.luck(key, "what founders think");
        let own = luck.around(look.given(&cost::WAITING), look.given(&given::PATIENCE_SPREAD));
        let asks: Vec<f64> = look.board.banks.iter().filter(|(_, b)| b.town == town && b.gone.is_none() && !b.stopped && b.door != board::Door::Shut).map(|(_, b)| b.asks[1] as f64).filter(|a| *a > 0.0).collect();
        let lent = if asks.is_empty() { own } else { asks.iter().sum::<f64>() / asks.len() as f64 - cost::dearer(look) };
        let part = look.given(&given::OWNERS_PUT);
        cost::Hope {
            a_year: ByYear::of(a_year),
            grows: luck.nth(1).between(0.0, look.given(&given::HOPEFUL)),
            years: look.given(&given::RECKONS),
            wait: weeks / rate::WEEKS_IN_YEAR,
            scrap: 0.0,
            // Where a lender asks more for a pound than its owner, nobody borrows it: then they put up all of
            // it themselves, if they have it (`Building::undertake`).
            patience: part * own + (1.0 - part) * lent.min(own),
        }
    }

    /// The dearest piece of line that whoever would lay it could pay for: what lies in their
    /// purses, and what a lender puts to it. `earns` is what a pound in it should bring in a year.
    fn bears(&self, look: &Look, town: TownId, medium: Medium, payer: &Payer, earns: f64, stops: &[TownId]) -> f64 {
        match payer {
            Payer::State => {
                let coin = prices::purse_of(look.books, Party::State, town).map_or(0.0, |p| prices::may_spend(look, Party::State, p).to_f64());
                coin * look.given(&given::COUNTY_ROAD) / look.given(&given::COUNTY_LEAST).max(0.01)
            }
            Payer::Company => {
                // A company that runs there already has coin of its own.
                let theirs = |c: &&Company| c.medium == medium && stops.contains(&c.town) && c.standing == Standing::Running;
                let own = self.companies.iter().filter(theirs).filter_map(|c| c.purse).map(|p| look.books.can_pay(p).to_f64()).fold(0.0, f64::max);
                // One piece at a time is built, in the larger of its two towns, and lent on there.
                let lent = stops.windows(2).map(|p| cost::lent_to_one(look, company::builds_in(look, [p[0], p[1]]))).fold(f64::INFINITY, f64::min);
                let earns = company::stake_earns(look, town, earns, look.given(&given::OWNERS_PUT));
                let shares = company::saved_in(&company::savings(look, earns, look.given(&given::LINE_TAKES)), &company::whoever_hears(look, stops));
                company::bears_with(look, shares + own, if lent.is_finite() { lent } else { cost::lent_to_one(look, town) })
            }
        }
    }

    /// Kilometres of the way that loads take now between two ends, and how many of them are as
    /// good already as a way of some kind would be. None where they go over open ground.
    fn as_good(&self, look: &Look, kind: WayKindId, a: End, b: End) -> Option<(f64, f64)> { self.as_good_or(look, kind, a, b, |_| false) }
    /// The same with those links that will do for another reason.
    fn as_good_or(&self, look: &Look, kind: WayKindId, a: End, b: End, will_do: impl Fn(LinkId) -> bool) -> Option<(f64, f64)> {
        let new = look.facts.way_kinds.get(kind)?;
        // Beside a common road a motorway is another thing. Of the others, what this one would
        // better is not as good, and the rest is.
        let good = |id: WayKindId| look.facts.way_kinds.get(id).is_some_and(|k| k.medium == new.medium && !k.worn && (id == kind || k.medium != Medium::Road || !roads::is_own_line(new) && !new.betters.contains(&id)));
        let sum = |r: &ways::Route| (r.km as f64, r.links.iter().filter_map(|(l, _)| Some((*l, look.ways.links.get(*l)?))).filter(|(id, l)| good(l.kind) || will_do(*id)).map(|(_, l)| l.length_m / 1000.0).sum::<f64>());
        if b.works.is_some() { return look.ways.route(look.land, b.spot, a.spot, &look.board.rates, Travels::Loose, look.facts).map(|r| sum(&r)); }
        look.board.routes.get(a.town).and_then(|r| r.loads.get(b.town)).and_then(Option::as_ref).map(sum)
    }

    /// Is as good a way there already, for most of its length?
    fn is_served(&self, look: &Look, kind: WayKindId, a: End, b: End) -> bool {
        let medium = look.facts.way_kinds.get(kind).map(|k| k.medium);
        // A station stands there for whoever comes. At the gate of a works there is only the end of a line, for as long as one lies there.
        let lies = |s: &company::Stop| look.ways.links_in(&geo::Bounds::of(&[s.spot]).grown(links::AT_THE_GATE_M), look.day).into_iter().map(|l| &look.ways.links[l]).any(|l| {
            look.facts.way_kinds.get(l.kind).is_some_and(|k| k.medium == s.medium) && l.ends.iter().any(|n| look.ways.nodes[*n].at.far(s.spot) < links::AT_THE_GATE_M)
        });
        if b.works.is_some() && medium != Some(Medium::Road) { return self.stops.iter().any(|s| Some(s.medium) == medium && s.spot.far(b.spot) < 800.0 && (!s.at_works || lies(s))); }
        // No cart goes through a pipe or along a wire or flies, so the ways that loads take say nothing of them.
        if matches!(medium, Some(Medium::Pipe | Medium::Wire | Medium::Air)) {
            let stands = |l: &LinkId| look.ways.links.get(*l).filter(|l| l.closed.is_none()).and_then(|l| look.facts.way_kinds.get(l.kind)).is_some_and(|k| Some(k.medium) == medium);
            return self.link_towns.iter().any(|(l, t)| t.contains(&a.town) && t.contains(&b.town) && stands(l));
        }
        // Where somebody takes a toll on a lesser one it is for him to better it, and nobody lays his own over that.
        self.as_good_or(look, kind, a, b, |id| links::is_its_owners_to_better(look, id, kind)).is_some_and(|(km, good)| good > km * 0.6)
    }

    /// Is somebody at it already, or about to be?
    fn is_planned(&self, look: &Look, medium: Medium, a: End, b: End) -> bool {
        let both = |t: &[TownId; 2]| b.works.is_none() && t.contains(&a.town) && t.contains(&b.town);
        let near = |spot: &Spot| b.works.is_some() && spot.far(b.spot) < 800.0;
        self.companies
            .iter()
            .filter(|c| c.medium == medium)
            .any(|c| c.later.iter().any(both) || c.next.as_ref().is_some_and(|l| both(&l.towns) || l.ends.iter().any(near)) || c.under_way.and_then(|p| self.leg_towns.get(&p)).is_some_and(both))
            || self.live.iter().any(|p| matches!(&p.plan.what, ProjectWhat::Way { ends, .. } if ends.iter().any(near)))
            // What the county lays is nobody's company.
            || self.live.iter().any(|p| self.leg_towns.get(&p.id).is_some_and(both) && matches!(&p.plan.what, ProjectWhat::Way { line, .. } if !line.in_place && look.facts.way_kinds.get(line.kind).is_some_and(|k| k.medium == medium)))
    }

    /// Was it walked in the last years, and is there nothing new to be said of it? Somebody goes out again where much more goes there by the pencil than was hoped then, or
    /// where a line was found whose price this year's founder would give: they differ, and the last one may have been hard to please.
    fn was_looked_at(&self, look: &Look, town: TownId, here: End, idea: &Idea, years: f64) -> Option<Looked> {
        let l = self.looked.get(&looking(here, idea.to, idea.kind)).filter(|l| l.asked.holds(look.day, idea.score, l.holds_for(look), look.given(&given::MORE_GOES)))?;
        let pays = l.cubes > 0.0 && matches!(l.end, EndOfIt::NotWorthIt | EndOfIt::NotBelieved | EndOfIt::TooDear) && {
            let a_year = idea.score * idea.cost / years - l.keeps as f64 * idea.cost;
            self.hope(look, town, a_year, rate::WEEKS_IN_YEAR * look.given(&given::LINE_TAKES)).worth() >= idea.cost * look.board.came_to(WorkSort::Way(idea.kind))
        };
        (!pays).then_some(*l)
    }

    /// The two pits or works of a town, away from its middle, that send and take most.
    fn pits(&self, look: &Look, here: End) -> Vec<(End, Case)> {
        let mut all: Vec<(f64, f64, End)> = Vec::new();
        for (id, w) in look.board.works.iter() {
            if w.town != here.town { continue; }
            let Some(site) = w.site.and_then(|s| look.land.sites.get(s)) else { continue };
            if site.gate.far(here.spot) < 1500.0 { continue; }
            let Some([tonnes, coin]) = by_the_gate(look, w) else { continue };
            all.push((tonnes, coin, End { town: here.town, works: Some(id), spot: site.gate }));
        }
        all.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.2.number().cmp(&b.2.number())));
        all.truncate(2);
        all.into_iter()
            .filter_map(|(tonnes, coin, end)| {
                let route = look.ways.route(look.land, end.spot, here.spot, &look.board.rates, Travels::Loose, look.facts)?;
                Some((end, Case { tonnes, people: 0.0, worth_t: coin / tonnes, now: [route.tonne, 0.0], hours: 0.0, hour: 0.0 }))
            })
            .collect()
    }

    /// The towns that a line to another would come by, and what goes from each to the next and no
    /// further, over how many kilometres. None where nobody lives on the way.
    fn hops(&self, look: &Look, here: End, to: End, on: &[End], whole: &Case) -> Vec<(f64, Case)> {
        if on.is_empty() { return Vec::new(); }
        let stops: Vec<End> = std::iter::once(here).chain(on.iter().copied()).chain([to]).collect();
        let winds = look.given(&given::WINDS);
        stops
            .windows(2)
            .filter_map(|p| Some((p[0].spot.far(p[1].spot) / 1000.0 * winds, traffic::case(look, &self.traffic, p[0].town, p[1].town)?.less(whole))))
            .filter(|(_, c)| c.tonnes > 0.0 || c.people > 0.0)
            .collect()
    }

    /// Stations or basins wherever it stops, by the pencil. None where there is one already, nor at the gate of a works ([`Building::stop`]).
    fn rough_ends(&self, look: &Look, town: TownId, kind: &WayKind, t: &Takings, stops: &[End]) -> f64 {
        let new = stops.iter().filter(|e| e.works.is_none() && self.stops_in(e.town, kind.medium).next().is_none()).count() as f64;
        ends_of(look, kind, t.tonnes, t.people)
            .into_iter()
            .filter_map(|(b, size, _)| cost::build(look, town, b, size))
            .map(|b| b.coin * new)
            .sum()
    }

    /// The stations or basins of a town, at which any line of that sort may stop.
    pub(crate) fn stops_in(&self, town: TownId, medium: Medium) -> impl Iterator<Item = &company::Stop> { self.stops.iter().filter(move |s| s.town == town && s.medium == medium && !s.at_works) }

    /// One piece of a line, walked and drawn up: its stops, its course, its bill, its toll.
    /// `bears` is the most that whoever pays could pay for it.
    #[allow(clippy::too_many_arguments)]
    fn leg(&self, look: &Look, town: TownId, kind: WayKindId, ends: [End; 2], case: &Case, loads: &Loads, through: &Takings, payer: &Payer, seen: &cost::Prices, bears: f64, learnt: &mut Vec<(f64, f64)>, rough: bool) -> Result<Leg, EndOfIt> {
        let k = look.facts.way_kinds.get(kind).ok_or(EndOfIt::NotKnown)?;
        let rate = roads::rate(look, town, kind).ok_or(EndOfIt::NotKnown)?;
        let years = maths::annuity(look.given(&cost::WAITING), look.given(&given::RECKONS));
        let km = ends[0].spot.far(ends[1].spot) / 1000.0 * look.given(&given::WINDS);
        // Where it runs into the yard of a works nothing is carted at that end.
        let carts = [0, 1].map(|i: usize| ends[i].works.is_none().then_some(1.0));
        let guess = traffic::takings(look, case, traffic::with_ends(look, town, &rate, k.medium, km, km * 2.0, case.hour, carts), km, loads);
        let (tonnes, people) = (guess.tonnes.max(case.tonnes) + through.tonnes, guess.people.max(case.people) + through.people);
        // No more than it could be worth, as far as a pencil can say, and no more than there is.
        // What it saves everybody along it stands for what they would add to the tolls.
        let brings = guess.saves + through.saves;
        let brings = if matches!(payer, Payer::State) { brings } else { (guess.tolls + through.tolls).max(brings) };
        // How long it takes nobody knows before it is drawn up. A year is little enough.
        let hope = self.hope(look, town, brings, rate::WEEKS_IN_YEAR);
        let most = (hope.worth() / look.given(&given::PENCIL).max(0.01)).min(bears);
        if most <= 0.0 { return Err(EndOfIt::BringsTooLittle); }

        let hour = case.hour;
        let uses = [(tonnes * rate.tonne_km + people * rate.person(hour)) * years, tonnes * rate.tonne_m_up * years];
        // A station can be put where no rails get to, among houses that are not for sale. Whoever finds
        // that out looks for another place, further out, and does not give up the line.
        let mut shuns: Vec<Spot> = Vec::new();
        let (spots, also, found) = loop {
            let mut also: Vec<Also> = Vec::new();
            let mut spots = [ends[0].spot, ends[1].spot];
            for (i, end) in ends.iter().enumerate() {
                let toward = ends[1 - i].spot;
                let (spot, own) = self.stop(look, k, *end, toward, tonnes, people, years, i as u8, &shuns).ok_or(EndOfIt::NoStop)?;
                spots[i] = spot;
                also.extend(own);
            }
            let ask = LineAsk {
                rough,
                shuns: Vec::new(),
                kind,
                from: spots[0],
                via: Vec::new(),
                to: spots[1],
                use_km: uses[0],
                use_m_up: uses[1],
                // A line of rails that leads on is gone along like a road: whoever wants to reach a third
                // place leaves it where the two part.
                reuse: matches!(k.medium, Medium::Road | Medium::Rail),
                most,
                known: roads::known_builds(look, town),
            };
            let found = look.ways.find_line(look.land, look.facts, &ask, seen).ok_or_else(|| {
                // Whoever comes home without a line at least knows what one would come to here, and the
                // next with a pencil goes by that. (Of the lines of old nobody goes by it.)
                // And whoever goes with the chain has learnt it on his first walk: he would only go round every garden for two seconds of the clock, for a line that nobody means to lay.
                // Where another place for its station might help he has to know whether there is none at all.
                if bears.is_infinite() || !rough && also.iter().all(|a| a.end.is_none()) { return EndOfIt::TooDear; }
                let far = LineAsk { most: most * LOOKS_PAST, ..ask.clone() };
                match look.ways.find_line(look.land, look.facts, &far, seen) {
                    Some(line) => {
                        learnt.push((line.guess, line.length_m));
                        EndOfIt::TooDear
                    }
                    None => EndOfIt::NoLine,
                }
            });
            let own: Vec<Spot> = also.iter().filter_map(|a| a.end).map(|e| spots[e as usize]).collect();
            if !matches!(found, Err(EndOfIt::NoLine)) || own.is_empty() || shuns.len() >= STOPS_TRIED { break (spots, also, found); }
            shuns.extend(own);
        };
        // By what it brings and takes, drawn up as it would be laid.
        let draw_up = |line: LinePlan, new: Goes, also: Vec<Also>, loads: &Loads| -> Result<Leg, EndOfIt> {
            if self.is_shut(look, &line) { return Err(EndOfIt::Closed); }
            let mut t = traffic::takings(look, case, new, line.length_m / 1000.0, loads);
            // A public road has no gate.
            if matches!(payer, Payer::State) {
                t.toll = [0.0; 2];
                t.tolls = t.saves;
            }
            let plan = Plan {
                for_whom: Party::Nobody,
                purse: PurseId(0),
                town: if matches!(payer, Payer::Company) { company::builds_in(look, [ends[0].town, ends[1].town]) } else { town },
                what: ProjectWhat::Way { line: Box::new(line), lanes: 1, ends: spots },
                plot: None,
                cost: Coin::NONE,
                a_year: ByYear::NONE,
                own: Coin::NONE,
                why: Said::new("building.line.between"),
            };
            let begin::Whole { coin: cost, upkeep, weeks, first } = begin::whole(look, &plan, &also).ok_or(EndOfIt::NotToBeHad)?;
            let ProjectWhat::Way { line, .. } = plan.what else { return Err(EndOfIt::NoLine) };
            // What is left to whoever sends something by it, beside the toll. Only where it leads from
            // market to market: at the gate of a works all of it is the works' own.
            let left = |i: usize| (case.now[i] - new.pays[i] - t.toll[i] * line.length_m / 1000.0).max(0.0);
            let by_cart = !matches!(k.medium, Medium::Pipe | Medium::Wire | Medium::Air);
            let gains = (matches!(payer, Payer::Company) && by_cart && ends.iter().all(|e| e.works.is_none()))
                .then(|| Gains { towns: [ends[0].town, ends[1].town], tonne: left(0), person: left(1), was: case.now[0] });
            Ok(Leg {
                towns: [ends[0].town, ends[1].town],
                ends: spots,
                line: *line,
                lanes: 1,
                also,
                cost,
                first,
                upkeep,
                weeks: weeks + FIRST_WEEKS,
                a_year: t.tolls - upkeep,
                toll: t.toll.map(Price::from_f64),
                instead_of: None,
                reckons: Reckons { grows: hope.grows, patience: hope.patience, beside: 0.0, uses },
                gains,
            })
        };
        let is_road = k.medium == Medium::Road;
        // A road is bettered where it lies before a new one is cut (design page 8).
        let as_it_lies = if is_road && !roads::is_own_line(k) { self.where_it_lies(look, town, kind, &rate, ends[0], ends[1], case) } else { None };
        let as_it_lies = as_it_lies.and_then(|(line, new)| draw_up(line, new, also.clone(), loads).ok());
        let afresh = found.and_then(|line| {
            // On the bed of somebody's lesser line only he can lay it, and it has to bring him more than that one does.
            if !matches!((payer, &links::whose_bed(look, &line)[..]), (_, []) | (Payer::Company, [Party::Project(_)])) { return Err(EndOfIt::NotToBeHad); }
            let leaves = links::leaves_now(look, town, &line, [case.tonnes + through.tonnes, case.people + through.people]);
            let mut also = also;
            // Without a lake above its top a canal takes as many boats as the streams there will lock through, and no more. That may be few, and enough.
            let mut dry: Option<Loads> = None;
            if k.medium == Medium::Canal {
                match water::feeder(look, town, &line, tonnes / rate::YEAR) {
                    Feeds::NotNeeded => {}
                    Feeds::Lake(dam) => also.push(*dam),
                    Feeds::Dry => dry = Some(loads.no_more_than(look.ways.water_for(&line).unwrap_or(0.0) * rate::YEAR)),
                }
            }
            // A road is laid only where there is none as good. The rest of the journey goes over
            // what is there, and pays no toll here.
            // Over the rails of others he goes as well, and pays what they ask.
            let rest = if is_road { (self.as_good(look, kind, ends[0], ends[1]).map_or(0.0, |g| g.1), [0.0; 2]) } else { rest_of_the_way(look, k, &line, spots) };
            let mut new = as_laid(look, town, k, &rate, &line, spots, ends, hour, rest);
            // A new road goes in between the houses at both of its ends, like the one that is there.
            if is_road && !roads::is_fenced(k) {
                let among_km = roads::houses_along(look, &line.line, line.length_m).iter().map(|p| (p[1] - p[0]) as f64).sum::<f64>() / 1000.0;
                let held = rate.among(hour);
                for i in 0..2 { new.pays[i] += held[i] * among_km; }
                new.hours += rate.hours_among * among_km;
            }
            let mut leg = draw_up(line, new, also, dry.as_ref().unwrap_or(loads))?;
            leg.a_year -= leaves;
            if dry.is_some() && self.hope(look, town, leg.a_year + company::beside(look, &leg.gains), leg.weeks).worth() < leg.cost { return Err(EndOfIt::NoWater); }
            Ok(leg)
        });
        let leaves = |l: &Leg| self.hope(look, town, l.a_year, l.weeks).worth() - l.cost;
        match (as_it_lies, afresh) {
            (Some(a), Ok(b)) => Ok(if leaves(&b) > leaves(&a) { b } else { a }),
            (Some(a), Err(_)) => Ok(a),
            (None, b) => b,
        }
    }

    /// A made road over the old one, link by link as it lies, and what a load and a traveller
    /// would pay then for the whole journey. None where most of the journey goes by another way,
    /// or up slopes that no such road climbs.
    #[allow(clippy::too_many_arguments)]
    fn where_it_lies(&self, look: &Look, town: TownId, kind: WayKindId, rate: &Rate, a: End, b: End, case: &Case) -> Option<(LinePlan, Goes)> {
        let k = look.facts.way_kinds.get(kind)?;
        let (route, parts) = self.route_of(look, a, b)?;
        let chain = stretch::of_route(look, &route, kind)?;
        if stretch::steepest(look, &chain) > k.steepest * 1.5 { return None; }
        let line = stretch::in_place(look, &chain, kind)?;
        let whole: f64 = route.iter().filter_map(|(l, _)| look.ways.links.get(*l)).map(|l| l.length_m).sum();
        if line.length_m < whole * 0.4 { return None; }
        // What the rest of the journey costs, and what the stretch on the new road. From a gate one comes on to a road somewhere in its middle, and only the part that one goes along gets
        // cheaper: with the whole of it taken off, a pit was to send its stone for nothing, and the county laid a road for it that was to save more than any coin there is.
        let (mut rest, mut over) = (case.now, [0.0; 2]);
        let (mut rest_h, mut over_h) = (case.hours, 0.0);
        for (id, _) in &chain {
            let l = &look.ways.links[*id];
            let part = route.iter().position(|r| r.0 == *id).map_or(1.0, |n| parts[n]);
            let (km, climb, among_km) = (l.length_m / 1000.0 * part, (l.climb_m[0] + l.climb_m[1]) as f64 / 2.0 * part, l.among_km() * part);
            let was = roads::rate(look, town, l.kind)?;
            let old = roads::over(&was, km, climb, case.hour);
            let then = roads::over(rate, km, climb, case.hour);
            let slow = ways::Ways::slowed(look.ways.full_as(*id, kind, l.lanes, rate.carrier));
            // Between houses he goes no faster on the new one, and that is in what the journey costs now.
            let (held, was_held) = (rate.among(case.hour), was.among(case.hour));
            rest_h -= was.hours_km * km * l.felt as f64 + was.hours_among * among_km;
            over_h += rate.hours_km * km * slow + rate.hours_among * among_km;
            for i in 0..2 {
                if !old[i].is_finite() || !then[i].is_finite() { continue; }
                rest[i] -= old[i] * l.felt as f64 + was_held[i] * among_km;
                over[i] += then[i] * slow + held[i] * among_km;
            }
        }
        Some((line, Goes { pays: [0, 1].map(|i: usize| rest[i].max(0.0) + over[i]), hours: rest_h.max(0.0) + over_h }))
    }

    /// The links that loads take now between two ends, and which part of each. None where they go over open ground.
    fn route_of(&self, look: &Look, a: End, b: End) -> Option<(Vec<(LinkId, bool)>, Vec<f64>)> {
        if b.works.is_some() { return look.ways.trip(look.land, b.spot, a.spot, &look.board.rates, Travels::Loose, look.facts).map(|t| (t.route.links, t.parts)); }
        look.board.routes.get(a.town).and_then(|r| r.loads.get(b.town)).and_then(Option::as_ref).map(|r| (r.links.clone(), vec![1.0; r.links.len()]))
    }

    /// The same for a line that somebody else draws to a town.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn stop_in(&self, look: &Look, kind: &WayKind, town: TownId, toward: Spot, tonnes: f64, people: f64, years: f64, which: u8) -> Option<(Spot, Vec<Also>)> {
        self.stop(look, kind, End::of(look, town)?, toward, tonnes, people, years, which, &[])
    }

    /// Where a line stops at one of its ends: at a stop that is there already, at the gate
    /// of a works, or at a new station on the ground where buying out who stands there and
    /// carting to the middle of the town cost least together. That is why the first
    /// railway stops at the edge of an old town, and why a very busy one buys a street.
    #[allow(clippy::too_many_arguments)]
    fn stop(&self, look: &Look, kind: &WayKind, end: End, toward: Spot, tonnes: f64, people: f64, years: f64, which: u8, shuns: &[Spot]) -> Option<(Spot, Vec<Also>)> {
        if end.works.is_some() { return Some((end.spot, Vec::new())); }
        // A road behind a fence comes to the edge of a town and not to its market place.
        if matches!(kind.medium, Medium::Pipe | Medium::Wire) || roads::is_fenced(kind) { return Some((beside_town(look, end, toward), Vec::new())); }
        if let Some(s) = self.stops_in(end.town, kind.medium).min_by(|a, b| a.spot.far(toward).total_cmp(&b.spot.far(toward)).then(a.spot.cmp(&b.spot))) {
            return Some((s.spot, Vec::new()));
        }
        let cart = roads::cart_kind(look).and_then(|k| roads::rate(look, end.town, k)).unwrap_or_default();
        let hour = roads::travellers_hour(look, end.town);
        let far_costs = (cart.tonne_km * tonnes + cart.person(hour) * people) * years / 1000.0;
        // An airfield is as large as a town, and wants ground as flat as a table: one looks for it for miles
        // round. What the way there costs everybody is in the sum.
        const AIRFIELD_M: f64 = 15_000.0;
        let within = begin::radius_m(look, end.town) + if kind.medium == Medium::Air { AIRFIELD_M } else { 1200.0 };
        let key = look.board.towns.get(end.town)?.key;
        let mut out: Vec<Also> = Vec::new();
        let mut near = end.spot;
        for (n, (build, size, what)) in ends_of(look, kind, tonnes, people).into_iter().enumerate() {
            let b = look.facts.builds.get(build)?;
            let plots = |again: i64| begin::plots(look, end.town, b, size, near, if n == 0 { within } else { begin::BESIDE_M }, false, None, Party::Nobody, look.luck(key, "where to stop").nth(n as i64 + 100 * again));
            // What stands beside it stays beside it, wherever that is.
            let elsewhere = |p: &land::Plot| n > 0 || !shuns.iter().any(|s| s.far(p.gate) < begin::SHUNS_M);
            // Nobody drives over a runway.
            let in_one_piece = |p: &land::Plot| kind.medium != Medium::Air || !is_crossed(look, &p.edge);
            // A handful of plots is offered at a time. A mile of ground without a lane is not among each, nor is a level field by a town in the hills; and
            // whoever means to lay thirty miles of line walks round the town for more than a day.
            const LOOKS_AGAIN: i64 = 8;
            let plot = (0..LOOKS_AGAIN).find_map(|again| {
                plots(again)
                    .into_iter()
                    // The goods yard beside the station and not on it: once both were planned on one spot, and a line whose own station stood in its way was given up.
                    .filter(|(_, p)| elsewhere(p) && in_one_piece(p) && !out.iter().any(|a| a.plot.edge.overlaps(&p.edge)))
                    .map(|(coin, p)| (coin + p.gate.far(end.spot) * far_costs, p))
                    .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.gate.cmp(&b.1.gate)))
                    .map(|p| p.1)
            });
            let Some(plot) = plot else {
                // Room for the platforms and none for the goods yard: then without it.
                if n == 0 { return None } else { continue }
            };
            if n == 0 { near = plot.gate; }
            out.push(Also { build, size, plot, what, end: Some(which), town: end.town, lake: None, main_m: 0.0 });
        }
        Some((near, out))
    }
}

/// Does a way on the ground run through a yard, and not only along its edge?
pub fn is_crossed(look: &Look, yard: &Ring) -> bool {
    const EACH_M: f64 = 25.0;
    const INSIDE_M: f64 = 100.0;
    let round = yard.bounds();
    look.ways.links_in(&round, look.day).into_iter().any(|id| {
        let l = &look.ways.links[id];
        if !look.facts.way_kinds.get(l.kind).is_some_and(|k| matches!(k.medium, Medium::Road | Medium::Rail | Medium::Canal | Medium::River)) { return false; }
        let inside: usize = l.line.0.windows(2).map(|w| { let n = (w[0].far(w[1]) / EACH_M).ceil().max(1.0); (0..n as usize).map(|i| w[0].toward(w[1], i as f64 / n)).filter(|s| round.holds(*s) && yard.holds(*s)).count() }).sum();
        inside as f64 * EACH_M > INSIDE_M
    })
}

/// Tonnes that go in and out at the gate of a works in a year, and pounds that what it makes is worth. None
/// where nothing does.
pub fn by_the_gate(look: &Look, w: &board::WorksLine) -> Option<[f64; 2]> {
    if !matches!(w.state, board::WorksState::Running | board::WorksState::Slack) { return None; }
    let (mut tonnes, mut coin) = (0.0, 0.0);
    for o in &w.makes {
        let r = &look.facts.recipes[o.recipe];
        let one: f64 = r.makes.iter().chain(&r.takes).map(|(g, n)| look.facts.goods[*g].weight_t * n).sum();
        // The board counts what comes out of it, and one run may make a thousand of that or a thousandth.
        tonnes += (one / r.makes[0].1.max(1e-9) * o.a_month.to_f64()).a_year().0;
        // By what it goes for these weeks, and not by the last market alone: stone of which none was sold that week is worth as much as the week before.
        coin += prices::good(look, w.town, r.main()).unwrap_or(0.0) * o.a_month.to_f64().a_year().0;
    }
    (tonnes > 0.0).then_some([tonnes, coin])
}

/// Where a line begins or ends on another that leads on to the place that was meant: the kilometres over
/// that one, and what its owner asks for them of a tonne and of a traveller.
pub fn rest_of_the_way(look: &Look, kind: &WayKind, line: &LinePlan, spots: [Spot; 2]) -> (f64, [f64; 2]) {
    let (Some(first), Some(last)) = (line.line.0.first(), line.line.0.last()) else { return (0.0, [0.0; 2]) };
    rest_from([*first, *last], look, kind, spots)
}

pub fn rest_from(line_ends: [Spot; 2], look: &Look, kind: &WayKind, spots: [Spot; 2]) -> (f64, [f64; 2]) {
    // Which end is meant for which place.
    let straight = line_ends[0].far(spots[0]) + line_ends[1].far(spots[1]) <= line_ends[0].far(spots[1]) + line_ends[1].far(spots[0]);
    let pairs = if straight { [(line_ends[0], spots[0]), (line_ends[1], spots[1])] } else { [(line_ends[0], spots[1]), (line_ends[1], spots[0])] };
    let (mut km, mut tolls) = (0.0, [0.0; 2]);
    for (at, to) in pairs {
        let far = at.far(to) / 1000.0 * look.given(&given::WINDS);
        if far < 0.1 { continue; }
        km += far;
        let around = geo::Bounds::of(&[at]).grown(30.0);
        let on = look.ways.links_in(&around, look.day).into_iter().map(|l| &look.ways.links[l]).find(|l| look.facts.way_kinds.get(l.kind).is_some_and(|k| k.medium == kind.medium) && l.line.nearest(at).is_some_and(|n| n.2 < 25.0));
        if let Some(l) = on { for i in 0..2 { tolls[i] += l.toll[i].to_f64() * far; } }
    }
    (km, tolls)
}

/// What it is to go by a line that has been drawn, before any toll of its own: over it, over so many kilometres of others with what they ask (`rest`), and at both
/// ends by cart from where it stops.
#[allow(clippy::too_many_arguments)]
fn as_laid(look: &Look, town: TownId, k: &WayKind, rate: &Rate, line: &LinePlan, spots: [Spot; 2], ends: [End; 2], hour: f64, (rest_km, tolls): (f64, [f64; 2])) -> Goes {
    let climb = (line.climb_m[0] + line.climb_m[1]) as f64 / 2.0;
    let last = [0, 1].map(|i: usize| ends[i].works.is_none().then(|| spots[i].far(ends[i].spot) / 1000.0));
    let mut new = traffic::with_ends(look, town, rate, k.medium, line.length_m / 1000.0 + rest_km, climb, hour, last);
    for i in 0..2 { new.pays[i] += tolls[i]; }
    new
}

/// What a canal or a railway that is being laid between two towns would take in by the loads of today, in pounds a year, beyond what it leaves its owner now where it takes the bed of a lesser one of his; what it leaves to those along it; and
/// its toll. None for any other way, where only a part of the line is being laid, and where nobody can say. Nor for what is bettered where it lies: that was begun for what it brings on top
/// of what its owner has there already, and the loads between two towns do not tell the one from the other.
pub fn brings_now(me: &Building, look: &Look, p: &crate::project::Project) -> Option<(f64, Gains, [Price; 2])> {
    let ProjectWhat::Way { line, ends: spots, .. } = &p.plan.what else { return None };
    let towns = *me.leg_towns.get(&p.id)?;
    let k = look.facts.way_kinds.get(line.kind).filter(|k| matches!(k.medium, Medium::Rail | Medium::Canal))?;
    if towns[0] == towns[1] || line.in_place { return None; }
    let ends = [End::of(look, towns[0])?, End::of(look, towns[1])?];
    let rate = roads::rate(look, p.town, line.kind)?;
    let (case, loads) = me.loads(look, k.medium, towns[0], towns[1], traffic::case(look, &me.traffic, towns[0], towns[1])?);
    let new = as_laid(look, p.town, k, &rate, line, *spots, ends, case.hour, rest_of_the_way(look, k, line, *spots));
    let km = line.length_m / 1000.0;
    let water = if p.also.iter().any(|a| a.lake.is_some()) { None } else { look.ways.water_for(line) };
    let t = traffic::takings(look, &case, new, km, &loads.no_more_than(water.map_or(f64::INFINITY, |t| t * rate::YEAR)));
    let left = |i: usize| (case.now[i] - new.pays[i] - t.toll[i] * km).max(0.0);
    let had = links::leaves_now(look, p.town, line, [case.tonnes, case.people]);
    Some((t.tolls - had, Gains { towns, tonne: left(0), person: left(1), was: case.now[0] }, t.toll.map(Price::from_f64)))
}

/// One piece of a line that a company has planned, by the traffic there is now, if it costs
/// no more than so much. None when it does not pay.
pub fn leg_between(me: &Building, look: &Look, home: TownId, kind: WayKindId, towns: [TownId; 2], bears: f64) -> Option<Leg> {
    let ends = [End::of(look, towns[0])?, End::of(look, towns[1])?];
    let k = look.facts.way_kinds.get(kind)?;
    let case = traffic::case(look, &me.traffic, towns[0], towns[1])?;
    let (case, loads) = me.loads(look, k.medium, towns[0], towns[1], case);
    let seen = cost::Prices::new(*look, home);
    let leg = me.leg(look, home, kind, ends, &case, &loads, &Takings::default(), &Payer::Company, &seen, bears, &mut Vec::new(), false).ok()?;
    let mut leg = leg;
    leg.reckons.beside = company::beside(look, &leg.gains);
    (leg.a_year >= 0.0 && me.hope(look, home, leg.a_year + leg.reckons.beside, leg.weeks).worth() >= leg.cost).then_some(leg)
}

/// What somebody would come home with who went out today to walk a line between two towns, whatever it cost and whoever had walked it before: metres of line,
/// metres up and down, pounds for all of it and in a year after its upkeep, and what speaks against it. For whoever asks why nobody lays one.
pub fn walk_out(me: &Building, look: &Look, kind: WayKindId, towns: [TownId; 2]) -> Option<(f64, f64, f64, f64, EndOfIt)> {
    let ends = [End::of(look, towns[0])?, End::of(look, towns[1])?];
    let k = look.facts.way_kinds.get(kind)?;
    let case = traffic::case(look, &me.traffic, towns[0], towns[1])?;
    let (case, loads) = me.loads(look, k.medium, towns[0], towns[1], case);
    let seen = cost::Prices::new(*look, towns[0]);
    let payer = me.payer(look, towns[0], k)?;
    let mut learnt = Vec::new();
    Some(match me.leg(look, towns[0], kind, ends, &case, &loads, &Takings::default(), &payer, &seen, 1.0e12, &mut learnt, false) {
        Ok(leg) => {
            let worth = me.hope(look, towns[0], leg.a_year + company::beside(look, &leg.gains), leg.weeks).worth();
            (leg.line.length_m, (leg.line.climb_m[0] + leg.line.climb_m[1]) as f64, leg.cost, leg.a_year, if worth < leg.cost { EndOfIt::NotWorthIt } else { EndOfIt::Begun })
        }
        Err(why) => { let (cost, long) = learnt.first().copied().unwrap_or_default(); (long, 0.0, cost, 0.0, why) }
    })
}

/// The same between two towns for whoever would have laid it, whatever he could pay, and how many times
/// its cost it is hoped to be worth. None where it is not worth it.
pub fn leg_of_old(me: &Building, look: &Look, kind: WayKindId, towns: [TownId; 2], payer: &Payer) -> Option<(f64, Leg)> {
    let ends = [End::of(look, towns[0])?, End::of(look, towns[1])?];
    let (case, loads) = me.case_of_old(look, kind, towns)?;
    let seen = cost::Prices::new(*look, towns[0]).unasked();
    let leg = me.leg(look, towns[0], kind, ends, &case, &loads, &Takings::default(), payer, &seen, f64::INFINITY, &mut Vec::new(), false).ok()?;
    let worth = me.hope(look, towns[0], leg.a_year, leg.weeks).worth() / leg.cost.max(1e-9);
    (worth >= 1.0).then_some((worth, leg))
}

impl Building {
    /// What goes between two towns and what would, for whoever thinks of a way of some medium between them.
    pub(crate) fn loads(&self, look: &Look, medium: Medium, a: TownId, b: TownId, case: Case) -> (Case, Loads) {
        match medium {
            Medium::Pipe | Medium::Wire => Loads::for_line(look, &self.traffic, a, b, medium, &case),
            Medium::Air => { let case = traffic::case_by_air(look, &self.traffic, a, b, case); (case, Loads::only(look, &case)) }
            _ => (case, Loads::between(look, &self.traffic, a, b, medium, &case)),
        }
    }

    fn case_of_old(&self, look: &Look, kind: WayKindId, towns: [TownId; 2]) -> Option<(Case, Loads)> {
        let medium = look.facts.way_kinds.get(kind)?.medium;
        Some(self.loads(look, medium, towns[0], towns[1], traffic::case(look, &self.traffic, towns[0], towns[1])?))
    }

    /// By the pencil: how many times its cost a line between two towns would bring.
    pub(crate) fn pencilled(&self, look: &Look, kind: WayKindId, towns: [TownId; 2], payer: &Payer) -> f64 {
        let sum = || -> Option<f64> {
            let k = look.facts.way_kinds.get(kind)?;
            let ends = [End::of(look, towns[0])?, End::of(look, towns[1])?];
            let (case, loads) = self.case_of_old(look, kind, towns)?;
            let rate = roads::rate(look, towns[0], kind)?;
            let km = ends[0].spot.far(ends[1].spot) / 1000.0 * look.given(&given::WINDS);
            let new = traffic::with_ends(look, towns[0], &rate, k.medium, km, km * 2.0, case.hour, [Some(1.0); 2]);
            let t = traffic::takings(look, &case, new, km, &loads);
            let brings = if matches!(payer, Payer::State) { t.saves } else { t.tolls };
            let seen = cost::Prices::new(*look, towns[0]).unasked();
            let cost = km * 1000.0 * (ways::LinePrices::metre(&seen, kind) + supposed(look, &seen, kind) * ways::LinePrices::fill(&seen)) + self.rough_ends(look, towns[0], k, &t, &ends);
            Some(brings * maths::annuity(look.given(&cost::WAITING), look.given(&given::RECKONS)) / cost.max(1e-9))
        };
        sum().filter(|s| s.is_finite()).unwrap_or(0.0)
    }

    /// Is as good a way there already, for most of the length that loads go between two towns?
    pub(crate) fn serves(&self, look: &Look, kind: WayKindId, a: TownId, b: TownId) -> bool {
        match (End::of(look, a), End::of(look, b)) { (Some(a), Some(b)) => self.is_served(look, kind, a, b), _ => true }
    }
}

/// Where a pipe or a wire comes to a town: at its edge, on open ground, from where what lies under
/// the streets leads on. No mast stands in the market place.
fn beside_town(look: &Look, end: End, toward: Spot) -> Spot {
    let out = begin::radius_m(look, end.town) + 150.0;
    let straight = maths::atan2(toward.y as f64 - end.spot.y as f64, toward.x as f64 - end.spot.x as f64);
    let is_free = |s: Spot| {
        let here = geo::Bounds::of(&[s]);
        look.land.tract_at(s).is_some_and(|t| look.land.tracts[t].held.iter().any(|h| !matches!(h.what, land::Use::Water | land::Use::Town)))
            && !look.land.sites_in(&here.grown(30.0), look.day).into_iter().any(|id| look.land.sites[id].edge.holds(s))
            && look.land.streets_in(&here.grown(60.0), look.day).is_empty()
    };
    // The nearest side first, then further and further round, and further out.
    let turns = [0.0, 0.4, -0.4, 0.8, -0.8, 1.2, -1.2];
    [1.0, 1.5, 2.2].iter().flat_map(|far| turns.iter().map(move |t| (far, t))).map(|(far, t)| end.spot.step(straight + t, out * far)).find(|s| is_free(*s)).unwrap_or(end.spot)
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
            if people > 0.0 || tonnes <= 0.0 { add(named.station, people / rate::YEAR / look.given(&given::STATION_DAY), SiteUse::Station); }
            if tonnes > 0.0 { add(named.goods_yard, tonnes / rate::YEAR / look.given(&given::GOODS_DAY), SiteUse::Station); }
        }
        Medium::Canal => add(named.wharf.or(named.quay), tonnes / look.given(&given::QUAY_T), SiteUse::Harbour),
        Medium::Air => add(named.airfield, people / 1_000_000.0, SiteUse::Station),
        Medium::Road | Medium::River | Medium::Sea | Medium::Pipe | Medium::Wire => {}
    }
    out
}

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
