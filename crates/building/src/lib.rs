//! Everything that is being built, and the upkeep of what stands (design page 8).
//!
//! Knows: each project: what it still needs, who pays, who is at work on it, when it will
//! be done; companies that promote canals, railways, roads and power.
//! Does not know: why a works is wanted, or what a house will be let for.
//! Decides: what to buy and whom to hire for each project this week; which way between
//! which towns is worth a company's money.
//! Offers: nothing. Wants: goods, hands, ground, venture loans.
//! Writes: `projects`.
//!
//! # Where to look
//!
//! | File | Holds |
//! |---|---|
//! | `project` | one project and its days, from the first coin to the last nail |
//! | `begin` | a plan becomes a project: place, outline, bill |
//! | `bill`, `buying`, `ground` | what it takes and when; going to market; having the ground |
//! | `in_hand` | spades and trowels: what the hands of a yard use up, and buying new ones |
//! | `unforeseen` | what nobody knew when it was drawn up, and what people say of such bills |
//! | `review`, `ending`, `ruins`, `account` | read again each year; handed over; given up; remembered |
//! | `promote`, `traffic`, `company` | which line is worth it, to whom, and who puts coin in |
//! | `links`, `parish`, `menders` | better roads, tolls and closing; lanes and quays; upkeep |
//! | `joins`, `old` | tying a gate to the nearest road; the roads of the first day |
//! | `stretch` | a road from town to town, though gates have cut it into many links |
//! | `water` | dams and lakes |
//! | `trams` | rails in the streets, and who rides |
//! | `walls` | what floods have cost, and the banks put up against them |
//! | `nets` | gas, current, telephone lines, water and drains, street by street |
//!
//! # Its parties
//!
//! Projects, companies and the menders' yards of the towns are all [`Party::Project`],
//! numbered in one row, because each has a purse and a yard. Number 0 is this part itself:
//! what it asks of the ground and the ways for nobody in particular goes under it.
//!
//! # What others can count on
//!
//! * A plan heard on one day is on the board that night, waiting, so that nobody founds the
//!   same thing next to it.
//! * When `Call::Built` is heard, the site has the new holder, the way is open, and what
//!   was left of coin, goods and debts has passed to whoever it was built for. Houses are
//!   the one thing that is entered by whoever hears it: `towns` puts them in their street.
//! * The menders come to whoever owns a hall, a station, a quay, a dam, a pipe or a way.
//!   They come to a landlord's houses when `towns` calls them, and he pays for what was done. Their yard belongs to masters of the trade. Works mend their
//!   plants themselves, and councils the roads that belong to nobody.
//! * `Call::GivenUp` comes after the coin that was left has gone back.
//! * A company asks for its first coin with `Call::Stake` and takes it from nobody. It pays
//!   its owners on their shares.
//! * Every way that was made and not worn is a site, `SiteUse::Way`, in its owner's name.
//! * What the player has closed is not laid again by anybody here.
//! * What would pay for a whole town and its council has no coin for stands on `Board::town_works`, and is begun on
//!   `Call::GoAhead`, with what the council has laid by.

mod account;
mod begin;
mod bill;
mod buying;
mod buses;
mod cards;
mod company;
mod ending;
mod engines;
mod given;
mod ground;
mod hand;
mod hearing;
mod in_hand;
mod joins;
mod links;
mod menders;
mod names;
mod nets;
mod old;
mod parish;
mod posting;
mod prices;
mod project;
mod promote;
mod review;
mod roads;
mod ruins;
mod since;
mod stages;
mod stretch;
#[cfg(test)]
mod tests;
mod traffic;
mod unforeseen;
mod usual;
mod trams;
mod walls;
mod water;
mod wells;

pub use company::Standing;
pub use given::GIVENS;
pub use hand::{Layer, Sketch, sketch};
pub use names::{of_places, of_ways};
pub use old::{OldWays, Tie, Worn};
pub use roads::among_houses;
pub use parish::{NoQuay, QuayThought};
pub use project::BillParts;
pub use promote::{EndOfIt, Thought, by_the_gate};
pub use since::Since;
pub use traffic::{Traffic, Went};
pub use trams::{NoTram, TramSum, TramThought};
pub use usual::usual;

use account::Account;
use base::keep::Unreadable;
use base::*;
use bill::Stage;
use board::{Call, Card, Done, EditWhat, Look, Opening, Part, Plan, ProjectWhat, Thing, Tray};
use company::{Company, Stop};
use joins::Join;
use links::Tolling;
use menders::{Menders, Minded};
use nets::Net;
use project::{Nap, Over, Project, tag};
use promote::{Beside, Looked, Looking, Payer};
use rayon::prelude::*;
use ruins::Ruin;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ways::WayAct;

/// This part itself, among the parties.
pub(crate) const SELF: Party = Party::Project(ProjectId(0));

/// All that this part remembers. Its insides are its own.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Building {
    /// The next number for a project, a company or a menders' yard.
    next: u32,
    /// Planned and rising, in the order of their numbers. Each in a box of its own, or whenever one
    /// is over all that come after it would have to be moved, a thousand bytes and more of each.
    live: Vec<Box<Project>>,
    /// Their numbers, side by side: whoever looks for one would otherwise have to open fifteen boxes.
    /// Made again each morning if a game was read back.
    #[serde(skip)]
    ids: Vec<ProjectId>,
    /// And which of them have nothing to do until some day comes, or some coin ([`project::Nap`]). Whoever changes a plan from outside
    /// wakes it: [`Building::project_mut`] and [`Building::wake`].
    #[serde(skip)]
    naps: Vec<Nap>,
    companies: Vec<Company>,
    menders: Vec<Menders>,
    /// What is over, for cards and for whoever keeps it up.
    past: BTreeMap<ProjectId, Account>,
    /// How many works of an unsure sort each has finished ([`Building::finished_by`]).
    #[serde(skip)]
    finished: std::sync::OnceLock<BTreeMap<(Party, board::WorkSort), u32>>,
    ruins: Vec<Ruin>,
    /// Companies and menders' yards that have ended, and when: as long as anything of them stands in the books.
    ended: Vec<(ProjectId, Day)>,

    stops: Vec<Stop>,
    nets: Vec<Net>,
    trams: Vec<trams::Tram>,
    /// The roads of each town on which buses run, one by one.
    buses: Vec<trams::Tram>,
    /// Lakes that keep water for the fields below.
    dams: Vec<water::FieldDam>,
    /// And those that keep it for the water works of a town, with the cubic metres in them.
    town_lakes: Vec<(SiteId, TownId, f32)>,
    /// Banks along rivers, those that are being raised, and what places remember of floods.
    walls: Vec<walls::Wall>,
    walling: Vec<(ProjectId, walls::Wall)>,
    rivers: BTreeMap<walls::Place, walls::Remembered>,
    /// Villages with a well; and whether this is a country that has been lived in for centuries.
    wells: wells::Wells,
    old_country: bool,
    joins: Vec<Join>,
    joined: u32,
    /// The bridges in the towns of an old country, until its ways are laid.
    old_bridges: Vec<Line>,
    /// Villages that have their lane, or were found to need none: those of lower numbers.
    lanes_to: u32,

    traffic: Traffic,
    looked: BTreeMap<Looking, Looked>,
    /// What a metre of each kind has come to beside its bare surface, in lines looked for, by how steep the ground was.
    over: BTreeMap<(WayKindId, u8), Beside>,
    /// What towns would have built and have no coin for: the council saves for the best of all it wishes for (`state`).
    town_works: Vec<board::TownWork>,
    tolling: BTreeMap<LinkId, Tolling>,
    costs_a_year: BTreeMap<LinkId, f32>,
    /// Years without repair.
    behind: BTreeMap<Minded, f32>,
    /// What one of a thing wears in a year in a town, with or without whoever minds it, for a
    /// public body or for anybody else, and when that was reckoned.
    wears: BTreeMap<(TownId, BuildId, bool, bool), (Day, Stage)>,

    /// Which project built what stands there, and what stands beside the main thing.
    of_link: BTreeMap<LinkId, ProjectId>,
    of_site: BTreeMap<SiteId, ProjectId>,
    also_built: BTreeMap<SiteId, (BuildId, f64)>,
    link_towns: BTreeMap<LinkId, [TownId; 2]>,
    leg_towns: BTreeMap<ProjectId, [TownId; 2]>,
    /// Ways, and towns whose quay, the player has closed.
    shut: Vec<LinkId>,
    shut_quays: Vec<TownId>,

    /// What people tell of the lines, mines and large works of the last years.
    memory: BTreeMap<board::WorkSort, unforeseen::Memory>,

    /// Whose line on the board has to be written again tonight.
    fresh: Vec<ProjectId>,
}

/// How a company for ways stands ([`Building::how_companies_stand`]).
#[derive(Clone, Debug)]
pub struct CompanyTold {
    pub kind: WayKindId,
    pub towns: Option<[TownId; 2]>,
    pub since: Day,
    /// The work under way.
    pub project: Option<ProjectId>,
    pub standing: Standing,
    /// Pounds asked for, at the least before anything begins, and that have come.
    pub list: Option<(f64, f64, f64)>,
    /// Pounds a year that it should bring after its upkeep, and that those along it gain beside; and what both are worth to its owners today.
    pub brings: [f64; 3],
    pub bill: f64,
    pub spent: f64,
    pub done: f64,
    pub in_hand: f64,
    pub phase: String,
    pub why: Option<Said>,
    pub links: usize,
}

impl Building {
    /// As it stands when the old country is laid out. Purses, stores and sites are asked
    /// for on the tray like everything else.
    pub fn open(look: &Look, opening: &Opening, tray: &mut Tray) -> Self {
        // Nothing is rising on the first day. The roads between the old towns are laid this evening, as
        // soon as the towns stand on the board and have their nodes.
        let mut me = Building { next: 1, old_bridges: opening.towns.iter().flat_map(|t| t.bridges.iter().cloned()).collect(), old_country: opening.beginning.start != board::Start::NewLand, ..Building::default() };
        // But something is mended every day in a country that has stood for centuries.
        if !opening.year.is_empty() && opening.beginning.start != board::Start::NewLand { for t in 0..opening.towns.len() { me.menders_of(look, TownId::new(t), tray); } }
        me
    }

    /// The menders' yards: their purse, what it would take to work off all that they have been paid for, and what they are paid in a year.
    pub fn yards_wait(&self, look: &Look) -> Vec<(TownId, Option<PurseId>, f64, f64, Option<GoodId>)> {
        self.menders.iter().map(|m| {
            let has = |g: GoodId| m.yard.map_or(0.0, |y| look.books.has(y, g).to_f64());
            let each = |g: &(GoodId, f64)| prices::good(look, m.town, g.0).unwrap_or(0.0) * (g.1 - has(g.0)).max(0.0);
            let goods = m.orders.goods_left();
            (m.town, m.purse, goods.iter().map(each).sum::<f64>(), m.a_year, goods.iter().max_by(|a, b| each(a).total_cmp(&each(b))).map(|g| g.0))
        }).collect()
    }
    /// Of all that was wanted of the menders of a town in a year: what was done of it, and what was left undone for want of goods, of hands, and of coin in the owner's purse. The four are one.
    pub fn yards_done(&self) -> Vec<(TownId, [f64; 4])> {
        self.menders.iter().map(|m| { let [all, goods, hours, coin] = m.closed.map(|x| x / m.closed[0].max(1e-9)); (m.town, [if all > 0.0 { 1.0 - goods - hours - coin } else { 0.0 }, goods, hours, coin]) }).collect()
    }
    /// What each site waits for: the good that holds it up, the pounds that it has still to lay out, whether it stands still, and whether
    /// its purse could pay for the next two weeks. For `iso-run stuck`.
    pub fn waiting(&self, look: &Look) -> Vec<(ProjectId, TownId, Option<GoodId>, f64, bool, bool)> {
        self.live.iter().filter(|p| matches!(p.phase, project::Phase::Rising | project::Phase::Stopped)).map(|p| {
            let coin = p.purse.map_or(0.0, |x| look.books.can_pay(x).to_f64());
            (p.id, p.town, p.short_of(look), (p.bill - p.spent.to_f64()).max(0.0), matches!(p.phase, project::Phase::Stopped), coin >= p.takes(look, 2.0))
        }).collect()
    }
    /// Every line that somebody in a town would think of today, with the sum they would do and
    /// what would speak against it. Changes nothing: for whoever asks why there is no railway.
    pub fn thoughts(&self, look: &Look, town: TownId) -> Vec<Thought> {
        let mut told = Vec::new();
        self.promote(look, town, Some(&mut told));
        told
    }

    /// What somebody would find who walked a line between two towns today ([`promote::walk_out`]).
    pub fn walks_out(&self, look: &Look, kind: WayKindId, towns: [TownId; 2]) -> Option<(f64, f64, f64, f64, EndOfIt)> { promote::walk_out(self, look, kind, towns) }
    /// In a trial: what goes between the towns has gone there for a year ([`Traffic::take_as_known`]).
    pub fn take_loads_as_known(&mut self) { self.traffic.take_as_known(); }
    /// Every line that somebody ever went out to look for, by its kind: the last day on which one between these two ends was walked, and what came of it.
    pub fn walked(&self) -> impl Iterator<Item = (WayKindId, Day, EndOfIt)> + '_ { self.looked.iter().map(|(k, l)| (k.2, l.asked.day, l.end)) }
    /// Every company that ever set out to lay a way: of which kind, since when, whether it has folded, how many ways are its own, and the day on which it last asked for anything.
    pub fn ventures(&self) -> impl Iterator<Item = (WayKindId, Day, bool, usize, Day)> + '_ { self.companies.iter().map(|c| (c.kind, c.since, c.standing == company::Standing::Folded, c.links.len(), c.asked)) }

    /// How each company for ways stands: what it lays, between which towns, since when; what it asks for on its list, what has to come before it begins and what has come;
    /// and the work under way: its bill, what has been spent on it, how much of it is done and what it waits for. For whoever asks what became of a line.
    pub fn how_companies_stand(&self, look: &Look) -> Vec<CompanyTold> {
        let of = |c: &Company| {
            let p = c.under_way.and_then(|p| self.project(p));
            let towns = p.and_then(|p| self.leg_towns.get(&p.id)).copied().or(c.next.as_ref().map(|l| l.towns)).or_else(|| c.links.first().and_then(|l| self.link_towns.get(l)).copied());
            CompanyTold {
                kind: c.kind,
                towns,
                since: c.since,
                project: c.under_way,
                standing: c.standing,
                list: c.raising.as_ref().map(|r| (r.wants, r.least, r.came.iter().map(|x| x.1.to_f64()).sum())),
                brings: p.map_or([0.0; 3], |p| [p.plan.a_year.to_f64().0, p.beside, p.worth_to_owners()]),
                bill: p.map_or(c.next.as_ref().map_or(0.0, |l| l.cost), |p| p.bill),
                spent: p.map_or(0.0, |p| p.spent.to_f64()),
                done: p.map_or(0.0, |p| p.share_done()),
                in_hand: p.and_then(|p| p.purse).or(c.purse).map_or(0.0, |x| look.books.can_pay(x).to_f64()),
                phase: p.map_or(String::new(), |p| format!("{:?}", p.phase)),
                why: p.and_then(|p| p.why.clone()),
                links: c.links.len(),
            }
        };
        self.companies.iter().map(of).collect()
    }

    /// What a project waits for, if it does: for whoever looks where a country's coin lies.
    pub fn why_waits(&self, id: ProjectId) -> Option<&Said> { self.live.iter().find(|p| p.id == id)?.why.as_ref() }
    /// What is still to be paid for a project, part by part, the coin it has, and what it takes to begin.
    pub fn bill_of(&self, look: &Look, id: ProjectId) -> Option<(BillParts, f64, f64)> {
        let p = self.project(id)?;
        Some((p.bill_in_parts(look), p.purse.map_or(0.0, |x| look.books.can_pay(x).to_f64()), p.to_begin(look)))
    }
    /// What was built on a site, and how much of it.
    pub fn built_there(&self, look: &Look, site: SiteId) -> Option<(BuildId, f64)> {
        self.also_built.get(&site).copied().or_else(|| begin::main_part(look, &self.past.get(self.of_site.get(&site)?)?.what))
    }
    /// What somebody makes of the waterside of a town ([`QuayThought`]).
    pub fn quay_thought(&self, look: &Look, town: TownId) -> QuayThought { self.thinks_of_a_quay(look, town) }
    /// What somebody makes of rails in the streets of a town.
    pub fn tram_thought(&self, look: &Look, town: TownId) -> TramThought { self.thinks_of_a_tram(look, town) }
    /// Why a way was laid, as whoever laid it said.
    pub fn why_laid(&self, link: LinkId) -> Option<&Said> { self.of_link.get(&link).and_then(|p| self.past.get(p)).map(|a| &a.why) }

    pub(crate) fn new_id(&mut self) -> ProjectId {
        self.next = self.next.max(1) + 1;
        ProjectId(self.next - 1)
    }

    /// Where a project lies among the living.
    fn place_of(&self, id: ProjectId) -> Option<usize> {
        if self.ids.len() == self.live.len() { self.ids.binary_search(&id).ok() } else { self.live.binary_search_by_key(&id, |p| p.id).ok() }
    }
    pub(crate) fn project(&self, id: ProjectId) -> Option<&Project> { self.place_of(id).map(|i| &*self.live[i]) }
    pub(crate) fn project_mut(&mut self, id: ProjectId) -> Option<&mut Project> { self.place_of(id).map(|i| self.wake(i)) }
    /// The plan at this place of the row, for whoever changes something of it: it has to look again tomorrow whether there is anything to do.
    pub(crate) fn wake(&mut self, at: usize) -> &mut Project {
        if let Some(nap) = self.naps.get_mut(at) { *nap = Nap::default(); }
        &mut self.live[at]
    }
    /// The numbers go up, so a new one stands behind all others.
    pub(crate) fn add_project(&mut self, p: Project) {
        if self.ids.len() == self.live.len() { self.ids.push(p.id); }
        if self.naps.len() == self.live.len() { self.naps.push(Nap::default()); }
        self.live.push(Box::new(p));
    }

    /// Towns whose day it is look for lines, all at the same time, and what they found is
    /// taken on one after another. Not before somebody has seen a year of loads go.
    fn look_for_lines(&mut self, look: &Look, tray: &mut Tray) {
        if !self.traffic.is_known() { return; }
        let today: Vec<TownId> = look.board.towns_alive().filter(|(_, t)| look.turn(t.key, 365, "a line worth laying")).map(|t| t.0).collect();
        let me = &*self;
        let found: Vec<promote::Found> = today.par_iter().map(|t| me.promote(look, *t, None)).collect();
        for (town, f) in today.iter().zip(found) {
            for (key, looked) in f.looked {
                self.learn_from(look, *town, key.2, &looked);
                self.looked.insert(key, looked);
            }
            let Some((venture, payer)) = f.venture else { continue };
            self.take_up(look, venture, payer, tray);
        }
    }

    /// A company or the county begins with a line that looks worth its cost. False when they have
    /// not the coin for it, or are not likely to find it.
    pub(crate) fn take_up(&mut self, look: &Look, venture: company::Venture, payer: Payer, tray: &mut Tray) -> bool {
        match payer {
            Payer::Company => self.undertake(look, venture, tray),
            Payer::State => {
                let Some(purse) = prices::purse_of(look.books, Party::State, venture.home) else { return false };
                // The county puts some of its coin into one great road, and borrows the rest
                // on its taxes. Of a long one it lays and pays for one piece at a time.
                let leg = venture.leg;
                let own = Coin::from_f64(leg.cost).min(prices::may_spend(look, Party::State, purse).share(look.given(&given::COUNTY_ROAD)));
                if own.to_f64() < leg.cost * look.given(&given::COUNTY_LEAST) { return false; }
                let what = ProjectWhat::Way { line: Box::new(leg.line), lanes: leg.lanes, ends: leg.ends };
                let plan = Plan { for_whom: Party::State, purse, town: venture.home, what, plot: None, cost: Coin::from_f64(leg.cost), a_year: ByYear::of(leg.a_year).kept(), own, why: venture.why };
                let Some(id) = self.begin(look, plan, begin::Extra { also: leg.also, toll: leg.toll, instead_of: leg.instead_of, reckons: Some(leg.reckons) }, tray) else { return false };
                self.leg_towns.insert(id, leg.towns);
                true
            }
        }
    }

    /// Whatever ended today leaves the row of the living.
    fn close_ended(&mut self, look: &Look, tray: &mut Tray) {
        let mut i = 0;
        while i < self.live.len() {
            // Whoever sleeps is not over, and need not be looked at.
            if self.naps.get(i).is_some_and(|n| n.sleeps()) || self.live[i].over.is_none() {
                i += 1;
                continue;
            }
            if self.ids.len() == self.live.len() { self.ids.remove(i); }
            if self.naps.len() == self.live.len() { self.naps.remove(i); }
            let p = self.live.remove(i);
            match p.over.clone() {
                Some(Over::Built) => self.finished(look, *p, tray),
                Some(Over::GivenUp(why)) => self.gave_up(look, *p, why, tray),
                None => {}
            }
        }
    }
}

impl Part for Building {
    fn name(&self) -> &'static str { "building" }
    fn givens(&self) -> &'static [&'static Given] { GIVENS }

    fn engage(&mut self, look: &Look, opening: &Opening, tray: &mut Tray) {
        for m in &mut self.menders { if let Some(year) = opening.year.get(m.town.index()) { m.as_ever(look, &year.mended, tray); } }
    }

    fn act(&mut self, look: &Look, tray: &mut Tray) {
        self.fresh.clear();
        if self.ids.len() != self.live.len() { self.ids = self.live.iter().map(|p| p.id).collect(); }
        if self.naps.len() != self.live.len() { self.naps = vec![Nap::default(); self.live.len()]; }
        for (p, _) in self.live.iter_mut().zip(&self.naps).filter(|(_, nap)| !nap.sleeps()) { p.fresh = false; }
        self.ended.retain(|(id, _)| !look.books.purses_of(Party::Project(*id)).is_empty());
        if look.day.of_week() == 2 { self.follow_owners(look, tray); }
        let lanes = self.village_lanes(look);
        if look.turn(key_of("building"), 30, "what goes between the towns") { self.traffic.a_month_on(look); }
        // Each project looks only at the board and at itself.
        let today = project::Today::of(look);
        let (live, naps) = (&mut self.live, &mut self.naps);
        let (lanes, trays) = rayon::join(
            || {
                let _step = watch!("act/building/lanes to the villages");
                old::find_lanes(look, &lanes)
            },
            || {
                live.par_chunks_mut(32)
                    .zip(naps.par_chunks_mut(32))
                    .map(|(some, naps)| {
                        let _step = watch!("act/building/every plan by itself");
                        let mut t = Tray::new();
                        for (p, nap) in some.iter_mut().zip(naps) {
                            if nap.goes_on(look, &today) { continue; }
                            p.act(look, &today, &mut t);
                            *nap = p.nap(look);
                        }
                        t
                    })
                    .collect::<Vec<Tray>>()
            },
        );
        for act in lanes { tray.way(SELF, tag::OTHER, act); }
        // Rain and wheels, once a week for all ways together.
        if look.day.of_week() == 3 { tray.way(SELF, tag::OTHER, WayAct::Weather { days: 7 }); }
        trays.into_iter().for_each(|t| tray.join(t));
        base::timed!("act/building/ended", self.close_ended(look, tray));

        let yards: Vec<Tray> = self.menders.par_iter_mut().map(|m| { let mut t = Tray::new(); m.act(look, &mut t); t }).collect();
        yards.into_iter().for_each(|t| tray.join(t));

        base::timed!("act/building/companies", self.run_companies(look, tray));
        self.mind_engines(look, tray);
        base::timed!("act/building/links minded", self.mind_links(look, tray));
        base::timed!("act/building/sites minded", self.mind_sites(look, tray));
        base::timed!("act/building/nets minded", self.mind_nets(look, tray));
        self.run_trams(look, tray);
        self.run_buses(look, tray);
        {
            let _step = watch!("act/building/water for the fields");
            self.dams_for_fields(look, tray);
        }
        {
            let _step = watch!("act/building/floods and walls");
            self.see_floods(look, tray);
            self.mind_rivers(look, tray);
            self.mind_wells(look, tray);
        }
        // When all orders of the day are in: a new one takes the place of an older one for the same thing, and what the menders did today on
        // that one would be told to nobody.
        let mended: Vec<(Tray, Vec<(Minded, f32)>)> = self.menders.par_iter_mut().map(|m| { let mut t = Tray::new(); let done = m.work(look, &mut t); (t, done) }).collect();
        for (t, done) in mended {
            tray.join(t);
            self.mended(done);
        }
        {
            let _step = watch!("act/building/what lies in the streets");
            self.grow_nets(look, tray);
        }
        base::timed!("act/building/ruins", self.clear_ruins(look, tray));
        {
            let _step = watch!("act/building/tracks to new gates");
            self.go_on_joining(look, tray);
        }

        base::timed!("act/building/lines worth laying", self.look_for_lines(look, tray));
        let _step = watch!("act/building/parishes look round");
        let today: Vec<TownId> = look.board.towns_alive().filter(|(_, t)| look.turn(t.key, 365, "the parish looks round")).map(|t| t.0).collect();
        for town in today { self.parish_round(look, tray, town); }
    }

    fn hear(&mut self, look: &Look, done: &Done, tray: &mut Tray) {
        self.hear_menders(look, done, tray);
        for call in &done.calls { self.hear_call(look, call, tray); }
        self.hear_answers(look, done, tray);
        // After them all: what went into a roof today is entered before its landlord orders the next year's mending.
        self.mend_houses(look, tray, &done.calls);
        self.hear_stakes(look, done, tray);
        self.hear_markets(look, done);
    }



    fn edit(&mut self, look: &Look, edit: &EditWhat, tray: &mut Tray) -> bool { self.by_hand(look, edit, tray) }

    fn card(&self, look: &Look, thing: Thing) -> Option<Card> { self.card_of(look, thing) }

    fn check(&self, look: &Look) -> Vec<String> { self.faults(look) }

    fn names(&self, each: &mut dyn FnMut(&base::leaves::Place, Name)) { base::leaves::names(self, each) }
    fn remembers(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("past", "what was built, for whom and why"),
            ("ended", "companies and yards of menders that have ended, as long as their books are open"),
            ("live.plan.why", "why it was begun"),
            ("companies.first", "what a company was founded for"),
            ("of_link", "which project laid a way: the way into the chronicle"),
            ("of_site", "which project built what stands there: the same"),
            ("leg_towns", "which towns a project joined"),
            ("link_towns", "which towns a way was laid to join"),
            ("dams.project", "which project built a dam"),
            ("live.instead_of", "the crossing whose place it takes, which may have been given up before it"),
            ("live.plan.what.Net.streets", "the streets as they were walked: nothing is laid in one that has grown over"),
            ("shut", "a way that the player has taken up is not laid again"),
            ("traffic.went", "what went between two towns in the last year, and less of it each month"),
            ("ruins.what", "what was to stand there, as it was planned"),
            ("companies.why", "why it was founded"),
            ("companies.next_why", "why it lays the next piece"),
            ("ruins.project", "what was built there"),
            ("wells.have", "a well stays when its village goes"),
            ("wells.sunk", "which work was the well of a village: by that one sees whether it is still there"),
            ("live.ground.before", "who had the ground before the stakes: whose it is now is asked when it is given back"),
            ("live.ground.works.clears", "what the surveyor found: who has it now is asked when it is paid for"),
            ("live.plan.plot", "the plot as it was walked over"),
            ("live.also.plot", "the same"),
            ("live.plan.what.Way.line.work", "the line as it was walked over"),
            ("live.stakes.what", "under which way a stretch is staked: it is entered as the new one's when that opens"),
            ("nets.owner", "the mains of a firm or a company that is no more lie in the ground until whoever sells there next takes them, or they rot"),
            ("live.plan.what.Farmhouse.tract", "the land itself puts the house on the piece that has most of the fields"),
        ]
    }
    fn keep(&self) -> Vec<u8> { base::keep::to_bytes(self) }
    fn fetch(&mut self, bytes: &[u8]) -> Result<(), Unreadable> { *self = base::keep::from_bytes(bytes)?; Ok(()) }
}

/// Tells whoever wanted it that it is there.
pub(crate) fn built_call(p: &Project) -> Call {
    Call::Built { project: p.id, for_whom: p.plan.for_whom, what: p.plan.what.clone(), town: p.town, site: p.site(), link: p.link, cost: p.spent }
}
