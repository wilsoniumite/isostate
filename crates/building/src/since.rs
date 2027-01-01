//! The ways that a country of a later year has laid since the calendar began.
//!
//! The dirt roads and lanes of the old country lie there first ([`crate::old`]). Then the years are gone
//! through ten at a time. In each step every two neighbouring towns are asked what a promoter asks
//! (`promote`): what goes between them, what it pays now, what it would pay on stone, on water or on
//! rails, and whether that is worth the bill. Whatever is, and was known by then, and was somebody's
//! business by the law of that year, is laid at once, by the same hands that lay what a player draws,
//! and the one that brings most for its cost comes first. The next step finds it there. So a canal of
//! 1790 lies where the railway of 1840 took its loads, and no railway lies where a canal does as well.
//!
//! What went there in those years is guessed from the plan of the first day: as much less as there
//! were fewer people, and somewhat less again, since each of them bought less from elsewhere. What it
//! goes with is what each town had heard of by then: the world leaves only that on the board, so that the
//! canal of 1790 is weighed against carts and not against lorries. Prices are those of the first day, for
//! nobody wrote down older ones.

use crate::company::{self, Company, Leg, Standing};
use crate::project::{Also, Over, Reckons, Today, tag};
use crate::promote::{Payer, leg_of_old};
use crate::traffic::{Traffic, Went};
use crate::{Building, SELF, begin, given, links, roads, stretch};
use base::*;
use board::{Look, Plan, ProjectWhat, Tray};
use books::{BookAct, Why};
use facts::Medium;
use judging::Answered;
use market::Habit;
use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet};
use ways::WayAct;

/// Years between two looks.
const STEP: i32 = 10;
/// So many rounds of asking and answering a way may take until it lies there.
const PATIENT: usize = 14;
/// Lines that are drawn up in one round.
const DRAWN: usize = 16;
/// So often in ten years the owner of a line on which nobody goes asks less, half each time.
const ASKED: u8 = 4;
/// What a line has to be worth by the pencil, beside its cost, before it is drawn up. A promoter who walks
/// one a year can look at less likely ones; here every pair of towns is asked in every ten years.
const BY_THE_PENCIL: f64 = 0.5;

/// What is known of the years before, and how far they have been gone through.
pub struct Since {
    /// By idea: the year in which it was had here.
    ideas: Table<IdeaId, Option<i32>>,
    /// By year from the first of the calendar: how many times as much went between the towns as on the
    /// first day.
    scale: Vec<f64>,
    /// By year likewise: whose business roads were.
    roads: Vec<u8>,
    /// Tonnes and pounds a year of each good between two towns on the first day.
    went: Vec<Went>,
    /// Neighbours: no third town lies nearer to both.
    near: Vec<(TownId, TownId)>,
    pub year: i32,
    until: i32,
    waited: usize,
    /// What was drawn up and found not to be worth it, and what it had been hoped to bring by the pencil.
    /// It is drawn again when that has become a good deal more.
    tried: BTreeMap<(TownId, TownId, WayKindId), Answered>,
    /// The year in which its council last thought of a quay.
    quays: BTreeMap<TownId, i32>,
    /// Only the watersides are looked at: the country of the first year of the calendar has its roads, and nobody has laid a line in it.
    only_quays: bool,
    /// The year in which the owners of the lines last thought about what they ask, and how often in it.
    asked: (i32, u8),
    /// The year in which no line between two towns pays any more.
    settled: i32,
    /// Stretches of road that were made better, by their first link and the kind they became.
    bettered: BTreeSet<(LinkId, WayKindId)>,
    /// Stretches that no better road would pay for, by their first link, and the year in which that was seen.
    good_enough: BTreeMap<LinkId, i32>,
    /// By the first piece of a line: in how many looks one after another it did not take in what its repair
    /// cost.
    lean: BTreeMap<LinkId, u8>,
    /// The year in which that was last looked at.
    judged: i32,
    done: bool,
}

impl Since {
    pub fn new(ideas: Table<IdeaId, Option<i32>>, scale: Vec<f64>, roads: Vec<u8>, went: Vec<Went>, until: i32) -> Since {
        Since { ideas, scale, roads, went, near: Vec::new(), year: (calendar::FIRST_YEAR + STEP).min(until), until, waited: 0, tried: BTreeMap::new(), quays: BTreeMap::new(), only_quays: false, asked: (0, 0), settled: i32::MIN, bettered: BTreeSet::new(), good_enough: BTreeMap::new(), lean: BTreeMap::new(), judged: 0, done: false }
    }
    /// Only the quays and docks that old harbours have by then.
    pub fn quays_alone(self) -> Since { Since { only_quays: true, ..self } }
    /// How many times as much went between the towns in the year that is looked at as on the first day.
    pub fn scale(&self) -> f64 { self.of_year(&self.scale).unwrap_or(1.0) }
    fn of_year<T: Copy>(&self, list: &[T]) -> Option<T> { list.get((self.year - calendar::FIRST_YEAR).max(0) as usize).or(list.last()).copied() }
    /// Goes on to the next step. False when there is none.
    fn next(&mut self) -> bool {
        self.waited = 0;
        if self.year >= self.until { return false; }
        self.year = (self.year + STEP).min(self.until);
        true
    }
}

impl Building {
    /// Is somebody at it, so that nobody thinks of another line yet?
    pub fn is_laying(&self) -> bool { self.is_at_it() }

    /// Is a line of old being laid? What others have begun on this evening waits for tomorrow like in any
    /// year.
    fn is_at_it(&self) -> bool { self.live.iter().any(|p| self.leg_towns.contains_key(&p.id)) }

    /// One round of it, on the evening on which the country is laid out. The world carries out what is
    /// asked for and calls again, for as long as this says that there is more to come. While nobody is at
    /// it ([`Self::is_laying`]) the board has to say how one goes on what lies there in the year that is
    /// looked at, and what is known in it.
    pub fn lay_since(&mut self, look: &Look, since: &mut Since, tray: &mut Tray) -> bool {
        // The roads and lanes of old lie there already. From them go tracks to gates and banks.
        self.go_on_joining(look, tray);
        if since.near.is_empty() {
            since.near = neighbours(look);
            if since.near.is_empty() { since.done = true; }
            return !since.done;
        }
        // Whoever is at it goes on: ground, station, rails. No day passes meanwhile, so each is told that time
        // has: a line that finds the ground taken looks for another place on the day after.
        if self.is_at_it() {
            let today = Today::of(look);
            self.naps.clear();
            for p in self.live.iter_mut().filter(|p| self.leg_towns.contains_key(&p.id)) {
                p.time_goes_by(look.day);
                p.act(look, &today, tray);
            }
            since.waited += 1;
            // Whatever does not come to an end gives back its ground, and never was.
            if since.waited > PATIENT { self.naps.clear(); for p in self.live.iter_mut().filter(|p| self.leg_towns.contains_key(&p.id)) { p.over = Some(Over::GivenUp(Said::new("building.why.no_ground"))); } }
            self.close_ended(look, tray);
            return true;
        }
        if since.done { return !self.joins.is_empty() && since.waited < PATIENT && { since.waited += 1; true }; }
        since.waited = 0;
        let scale = since.scale() as f32;
        self.traffic = Traffic::supposed(since.went.iter().map(|w| Went { tonnes: w.tonnes * scale, coin: w.coin * scale, ..*w }).collect());
        if since.only_quays {
            if !self.quays_of_old(look, since, tray) { since.done = true; }
            return true;
        }
        // Ten years on carting may cost half as much, and whoever has a line asks what people would pay now.
        // The carriers look again before anybody thinks of a new one.
        if since.asked.0 != since.year { since.asked = (since.year, 0); }
        if since.asked.1 < ASKED {
            since.asked.1 += 1;
            let _step = watch!("ways laid since/lines thought of/what is asked for the old ones");
            if self.ask_anew_of_old(look, tray) { return true; }
            since.asked.1 = ASKED;
        }
        let legs = if since.settled == since.year {
            Vec::new()
        } else {
            let _step = watch!("ways laid since/lines thought of/between towns");
            self.worth_laying(look, since)
        };
        if legs.is_empty() { since.settled = since.year; }
        for (payer, leg) in &legs {
            let owner = match payer {
                Payer::State => Party::State,
                Payer::Company => { let medium = look.facts.way_kinds.get(leg.line.kind).map_or(Medium::Road, |k| k.medium); self.company_of_old(look, leg.towns[0], medium, leg, tray) }
            };
            let why = Said::new(payer.hopes(false)).with(Arg::WayKind(leg.line.kind)).with(Arg::Town(leg.towns[0])).with(Arg::Town(leg.towns[1])).with(Arg::Number(0.0, Unit::Tonnes)).with(Arg::Coin(Coin::from_f64(leg.a_year)));
            self.lay_at_once(look, owner, leg.clone(), why, tray);
        }
        if !legs.is_empty() { return true; }
        let better = {
            let _step = watch!("ways laid since/lines thought of/worse roads between better ones");
            self.stretches_worth_bettering(look, since)
        };
        if better.is_empty() {
            if since.judged != since.year {
                since.judged = since.year;
                if self.give_up_of_old(look, since, tray) { return true; }
            }
            // And where they lead to the water, and boats come, the council thinks of its waterside.
            let _step = watch!("ways laid since/lines thought of/quays");
            if self.quays_of_old(look, since, tray) { return true; }
            if !since.next() { since.done = true; }
            return true;
        }
        for (owner, leg, why) in better { self.lay_at_once(look, owner, leg, why, tray); }
        true
    }

    /// Stretches of a road that carry so much that a better one where they lie would pay: from the end of a motorway into the town, or past the works before it. A turnpike is its
    /// owner's to better in these years as in any other, by what he can ask more for it ([`Building::best_better`]), for nobody else may.
    fn stretches_worth_bettering(&self, look: &Look, since: &mut Since) -> Vec<(Party, Leg, Said)> {
        /// So many tonnes a day, ten travellers for one, and so many stretches at once.
        const BUSY: f64 = 20.0;
        const AT_ONCE: usize = 24;
        let county = since.of_year(&since.roads) == Some(2);
        let mut seen: BTreeSet<LinkId> = BTreeSet::new();
        let mut busy: Vec<(TownId, stretch::Chain, LinkId)> = Vec::new();
        for (id, l) in look.ways.links.iter() {
            let is_somebodys = links::is_private(l.owner) || matches!(l.owner, Party::Nobody | Party::Council(_) | Party::State);
            let is_road = look.facts.way_kinds.get(l.kind).is_some_and(|k| k.medium == Medium::Road && !roads::is_fenced(k));
            if l.closed.is_some() || !is_somebodys || !is_road || seen.contains(&id) || l.a_day()[0] + l.a_day()[1] * 0.1 < BUSY { continue; }
            let chain = stretch::along(look, id);
            seen.extend(chain.iter().map(|c| c.0));
            if since.good_enough.get(&chain[0].0) == Some(&since.year) { continue; }
            let Some(town) = l.line.at(l.length_m / 2.0).and_then(|m| links::town_near(look, m.0)) else { continue };
            busy.push((town, chain, id));
        }
        let better: Vec<Option<links::Better>> = busy.par_iter().map(|(town, chain, id)| self.best_better(look, *town, chain, &look.ways.links[*id])).collect();
        let mut found: Vec<(f64, TownId, links::Better, stretch::Chain)> = Vec::new();
        for ((town, chain, id), b) in busy.into_iter().zip(better) {
            let first = chain[0].0;
            // Another lane is for whoever stands in the jam, and not for a guess.
            match b.filter(|b| b.to != look.ways.links[id].kind && !since.bettered.contains(&(first, b.to))) {
                Some(b) => found.push((b.net / b.cost.max(1e-9), town, b, chain)),
                None => { since.good_enough.insert(first, since.year); }
            }
        }
        found.sort_by(|x, y| y.0.total_cmp(&x.0).then(x.3[0].0.cmp(&y.3[0].0)));
        found.truncate(AT_ONCE);
        // The others are asked again in the next round.
        since.bettered.extend(found.iter().map(|(.., b, chain)| (chain[0].0, b.to)));
        found
            .into_iter()
            .filter_map(|(_, town, b, chain)| {
                let line = stretch::in_place(look, &chain, b.to)?;
                let ends = [*line.line.0.first()?, *line.line.0.last()?];
                let why = Said::new("building.line.better").with(Arg::WayKind(b.to)).with(Arg::Coin(Coin::from_f64(b.saves)));
                let (first, was) = (chain[0].0, look.ways.links[chain[0].0].owner);
                let leg = Leg { towns: self.link_towns.get(&first).copied().unwrap_or([town, town]), ends, line, lanes: b.lanes, also: Vec::new(), cost: b.cost, first: b.cost, engines: Vec::new(), upkeep: 0.0, weeks: 0.0, a_year: b.gains, toll: b.toll, instead_of: None, reckons: Reckons { grows: 0.0, patience: look.given(&cost::WAITING), beside: 0.0, uses: [0.0; 2] }, gains: None };
                Some((if links::is_private(was) { was } else if county { Party::State } else { Party::Council(town) }, leg, why))
            })
            .collect()
    }

    /// What the owners of the lines that lie there ask from now on. True when any of them asks another toll.
    fn ask_anew_of_old(&self, look: &Look, tray: &mut Tray) -> bool {
        let mut any = false;
        for (id, l) in look.ways.links.iter().filter(|(_, l)| l.closed.is_none() && matches!(l.owner, Party::Project(_))) {
            let Some(town) = l.line.at(l.length_m / 2.0).and_then(|m| links::town_near(look, m.0)) else { continue };
            let toll = links::best_toll(self.asks_anew(look, town, id, l), l);
            if toll != l.toll {
                tray.way(SELF, tag::OTHER, WayAct::Toll { link: id, toll });
                any = true;
            }
        }
        any
    }

    /// A line that has not taken in what its repair cost at two looks one after another, ten years apart, was
    /// given up long before the first day, and one walks along its bed. True when there was any.
    fn give_up_of_old(&mut self, look: &Look, since: &mut Since, tray: &mut Tray) -> bool {
        let mut any = false;
        const LOOKS: u8 = 2;
        let year = Day::of(since.year - STEP, Month(0), 1);
        // What goes by pipe is told by nobody in these years.
        let medium = |l: &ways::Link| look.facts.way_kinds.get(l.kind).map(|k| k.medium);
        let owned: Vec<LinkId> = look.ways.links.iter().filter(|(_, l)| l.closed.is_none() && l.opened < year && matches!(l.owner, Party::Project(_)) && matches!(medium(l), Some(Medium::Road | Medium::Rail | Medium::Canal))).map(|l| l.0).collect();
        let county = since.of_year(&since.roads) == Some(2);
        for id in owned {
            let line = links::line_of(look, id);
            if line.iter().min() != Some(&id) { continue; }
            let brings: f64 = line.iter().map(|l| links::income(look, *l)).sum();
            let costs: f64 = line.iter().filter_map(|l| self.costs_of_link(look, *l)).sum();
            let lean = since.lean.entry(id).or_default();
            *lean = if brings < costs { lean.saturating_add(1) } else { 0 };
            if *lean < LOOKS { continue; }
            since.lean.remove(&id);
            any = true;
            // A road goes back to those who live along it, without its gates.
            if medium(&look.ways.links[id]) == Some(Medium::Road) {
                let Some(town) = look.ways.links[id].line.0.first().and_then(|s| links::town_near(look, *s)) else { continue };
                let to = if county { Party::State } else { Party::Council(town) };
                for x in line {
                    self.forget_link(x);
                    links::hand_link(look, tray, SELF, x, to);
                    tray.way(SELF, tag::OTHER, WayAct::Toll { link: x, toll: [Price(0); 2] });
                }
                continue;
            }
            self.close_line(look, tray, &line, Said::new("building.closed.no_traffic").with(Arg::Coin(Coin::from_f64(brings))).with(Arg::Coin(Coin::from_f64(costs))), true);
        }
        any
    }

    /// The quays, docks and ports that would have paid by the year that is looked at, by the same sum by which a council of any other
    /// year goes ([`Building::quay_for`]). Each town thinks of one in ten years. True when any is laid.
    fn quays_of_old(&mut self, look: &Look, since: &mut Since, tray: &mut Tray) -> bool {
        let year = since.year;
        let towns: Vec<TownId> = look.board.towns_alive().map(|t| t.0).filter(|t| since.quays.get(t) != Some(&year)).collect();
        for t in &towns { since.quays.insert(*t, year); }
        let drawn: Vec<(TownId, crate::parish::Quay)> = towns.par_iter().with_max_len(1).filter_map(|t| Some((*t, self.quay_for(look, *t).ok()?))).collect();
        let any = !drawn.is_empty();
        for (town, q) in drawn {
            let id = self.new_id();
            let key = begin::key_of_plan(look, &q.plan).and(id.0 as u64);
            let mut p = begin::of_old(look, id, key, Plan { for_whom: Party::Council(town), ..q.plan }, begin::Extra { also: q.also, ..begin::Extra::default() });
            p.go_to_the_ground(look, tray);
            self.add_project(p);
            self.leg_towns.insert(id, [town, town]);
        }
        any
    }

    /// The lines that would pay in the year that is looked at, the best first, and no two at one town.
    fn worth_laying(&self, look: &Look, since: &mut Since) -> Vec<(Payer, Leg)> {
        let roads = since.of_year(&since.roads).unwrap_or(0);
        let kinds: Vec<WayKindId> = look
            .facts
            .way_kinds
            .iter()
            .filter(|(_, k)| !k.worn && !k.metre.is_empty() || k.medium == Medium::Air)
            .map(|k| k.0)
            .collect();
        let payer = |kind: WayKindId| match look.facts.way_kinds[kind].medium {
            Medium::Road => match roads { 1 => Some(Payer::Company), 2 => Some(Payer::State), _ => None },
            Medium::Rail | Medium::Canal | Medium::Pipe | Medium::Wire => Some(Payer::Company),
            // The county that lays the great roads lays the airfields.
            Medium::Air => (roads == 2).then_some(Payer::State),
            Medium::River | Medium::Sea => None,
        };
        let is_air = |k: WayKindId| look.facts.way_kinds[k].medium == Medium::Air;
        // Nobody flies to the next town, and whoever flies does not ask what lies between.
        let far_apart: Vec<(TownId, TownId)> = if kinds.iter().any(|k| is_air(*k)) { apart(look) } else { Vec::new() };
        let ideas: Vec<(TownId, TownId, WayKindId, Payer)> = since
            .near
            .iter()
            .flat_map(|(a, b)| kinds.iter().filter(|k| !is_air(**k)).map(move |k| (*a, *b, *k)))
            .chain(far_apart.iter().flat_map(|(a, b)| kinds.iter().filter(|k| is_air(**k)).map(move |k| (*a, *b, *k))))
            .filter_map(|(a, b, k)| Some((a, b, k, payer(k)?)))
            .filter(|(a, b, k, _)| roads::known_kinds(look, *a).iter().any(|x| x.0 == *k) && !self.has_one(look, *k, *a, *b))
            .collect();
        // First with a pencil, and the best of those are drawn up.
        let mut scored: Vec<(f64, usize)> = ideas.par_iter().enumerate().map(|(n, (a, b, k, payer))| (self.pencilled(look, *k, [*a, *b], payer), n)).collect();
        let least = look.given(&given::PENCIL).max(BY_THE_PENCIL);
        let key = |n: usize| (ideas[n].0, ideas[n].1, ideas[n].2);
        scored.retain(|(score, n)| *score > least && !since.tried.get(&key(*n)).is_some_and(|t| t.holds(look.day, *score, f64::INFINITY, look.given(&given::MORE_GOES))));
        scored.sort_by(|x, y| y.0.total_cmp(&x.0).then(x.1.cmp(&y.1)));
        scored.truncate(DRAWN);
        let drawn: Vec<(usize, Option<(f64, Leg)>)> = scored.par_iter().with_max_len(1).map(|(_, n)| { let (a, b, k, payer) = &ideas[*n]; (*n, leg_of_old(self, look, *k, [*a, *b], payer)) }).collect();
        let mut out: Vec<(f64, Payer, Leg)> = Vec::new();
        for ((n, leg), (score, _)) in drawn.into_iter().zip(&scored) {
            match leg {
                Some((gain, leg)) => out.push((gain, ideas[n].3, leg)),
                None => { since.tried.insert(key(n), Answered { day: look.day, hoped: *score as f32 }); }
            }
        }
        out.sort_by(|x, y| y.0.total_cmp(&x.0));
        // Two that begin in one town would each look for a place for the same station.
        let mut busy: Vec<TownId> = Vec::new();
        let mut lays = Vec::new();
        for (_, payer, leg) in out {
            if leg.towns.iter().any(|t| busy.contains(t)) { continue; }
            busy.extend(leg.towns);
            // Whether it comes to lie there or not, nobody lays the same twice.
            since.tried.insert((leg.towns[0], leg.towns[1], leg.line.kind), Answered { day: look.day, hoped: f32::INFINITY });
            lays.push((payer, leg));
        }
        lays
    }

    /// Puts a line there with everything that belongs to it, and enters it for whoever laid it.
    fn lay_at_once(&mut self, look: &Look, owner: Party, mut leg: Leg, why: Said, tray: &mut Tray) {
        let home = leg.towns[0];
        begin::choose_bridges(look, home, &mut leg.line);
        let what = ProjectWhat::Way { line: Box::new(leg.line), lanes: leg.lanes, ends: leg.ends };
        let plan = Plan { for_whom: owner, purse: PurseId(0), town: home, what, plot: None, cost: Coin::NONE, a_year: ByYear::of(leg.a_year).kept(), own: Coin::NONE, why };
        let id = self.new_id();
        let key = begin::key_of_plan(look, &plan).and(id.0 as u64);
        let also: Vec<Also> = leg.also;
        let mut p = begin::of_old(look, id, key, plan, begin::Extra { also, toll: leg.toll, instead_of: leg.instead_of, reckons: Some(leg.reckons) });
        p.go_to_the_ground(look, tray);
        self.add_project(p);
        self.leg_towns.insert(id, leg.towns);
        if let Some(c) = self.companies.iter_mut().find(|c| c.party() == owner) { (c.under_way, c.laid_out) = (Some(id), c.laid_out + leg.cost); }
    }

    /// The company that would have laid it: the one on whose lesser line it lies, one that has a line of the kind at one of its ends, or a new
    /// one. Its purse is opened tonight, and those who live from property own it ([`Self::settle_since`]).
    fn company_of_old(&mut self, look: &Look, home: TownId, medium: Medium, leg: &Leg, tray: &mut Tray) -> Party {
        let near = |c: &Company| c.medium == medium && (leg.towns.contains(&c.town) || c.links.iter().filter_map(|l| self.link_towns.get(l)).any(|t| t.iter().any(|t| leg.towns.contains(t))));
        if let Some(who) = links::whose_bed(look, &leg.line).first() { return *who; }
        if let Some(c) = self.companies.iter().find(|c| near(c)) { return c.party(); }
        let mut key = look.board.towns.get(home).map_or(key_of("company"), |t| t.key).and(key_of("company of old").0);
        while self.companies.iter().any(|c| c.key == key) { key = key.and(1); }
        let id = self.new_id();
        tray.book(Party::Project(id), tag::OPEN, BookAct::Open { owner: Party::Project(id), town: home });
        self.companies.push(Company {
            id,
            key,
            town: home,
            medium,
            kind: leg.line.kind,
            since: look.day,
            purse: None,
            asked: look.day,
            habit: Habit::draw(look.givens, look.chance.who(key).why("how a promoter reckons"), look.given(&cost::WAITING), look.given(&given::PATIENCE_SPREAD)),
            standing: Standing::Running,
            raising: None,
            next: None,
            next_why: Said::new("building.line.between").with(Arg::WayKind(leg.line.kind)).with(Arg::Town(leg.towns[0])).with(Arg::Town(leg.towns[1])).with(Arg::Number(0.0, Unit::Tonnes)).with(Arg::Coin(Coin::from_f64(leg.a_year))),
            later: Vec::new(),
            under_way: None,
            links: Vec::new(),
            engines: Vec::new(),
            gains: None,
            laid_out: 0.0,
            why: Said::new("building.line.between").with(Arg::WayKind(leg.line.kind)).with(Arg::Town(leg.towns[0])).with(Arg::Town(leg.towns[1])).with(Arg::Number(0.0, Unit::Tonnes)).with(Arg::Coin(Coin::from_f64(leg.a_year))),
            first: ProjectWhat::Way { line: Box::new(leg.line.clone()), lanes: leg.lanes, ends: leg.ends },
        });
        Party::Project(id)
    }

    /// When all lies there: what is led through the streets lies in them, and every company belongs to
    /// those who live from what they own in the towns along its lines, to each by what is in his purse.
    pub fn settle_since(&mut self, look: &Look, since: &Since, towns: &[board::FirstTown], tray: &mut Tray) {
        self.nets_of_old(look, towns, &|ideas| ideas.iter().filter_map(|i| since.ideas.get(*i).copied().flatten()).max().unwrap_or(calendar::FIRST_YEAR));
        // The engines came with the rails, and have been in the company's shed since.
        for c in &mut self.companies {
            let Some(yard) = look.books.store_at(c.party(), c.town) else { continue };
            let mut engines: Vec<(GoodId, f64)> = Vec::new();
            for l in c.links.iter().filter(|l| self.link_towns.get(l).is_some_and(|t| t[0] != t[1])).filter_map(|l| look.ways.links.get(*l)) {
                // Where nothing goes by the plan one stands there all the same.
                let loads = [l.tonnes, l.people].map(|n| ((n[0] + n[1]) as f64 * rate::YEAR).max(1.0));
                for (g, n) in crate::engines::for_loads(look, c.town, l.kind, l.length_m / 1000.0, loads) { crate::bill::put(&mut engines, g, n); }
            }
            if engines.is_empty() { continue; }
            let engines = crate::engines::whole(engines);
            let gives = engines.iter().map(|(g, n)| (*g, Amount::from_f64(*n))).collect();
            tray.book(c.party(), tag::OTHER, BookAct::Run { store: yard, takes: Vec::new(), gives, why: Why::ByHand, rest: books::Rest::Usual });
            c.engines = engines.into_iter().map(|e| (e.0, 0.0)).collect();
        }
        for c in &self.companies {
            let Some(purse) = c.purse else { continue };
            if !look.books.owners(c.party()).is_empty() { continue; }
            let mut towns: Vec<TownId> = c.links.iter().filter_map(|l| self.link_towns.get(l)).flatten().copied().chain([c.town]).collect();
            towns.sort_unstable();
            towns.dedup();
            company::shares_of_old(look, c, purse, &towns, tray);
        }
    }

    fn has_one(&self, look: &Look, kind: WayKindId, a: TownId, b: TownId) -> bool { self.serves(look, kind, a, b) || self.lies_between(look, kind, a, b) }

    /// Does a line that was laid for these two lie there, of a kind as good?
    pub(crate) fn lies_between(&self, look: &Look, kind: WayKindId, a: TownId, b: TownId) -> bool {
        let new = &look.facts.way_kinds[kind];
        self.link_towns.iter().any(|(l, t)| t.contains(&a) && t.contains(&b) && look.ways.links.get(*l).filter(|l| l.closed.is_none()).and_then(|l| Some((l.kind, look.facts.way_kinds.get(l.kind)?))).is_some_and(|(id, k)| k.medium == new.medium && (id == kind || !new.betters.contains(&id) && k.medium != Medium::Road)))
    }
}

/// Towns so far from one another that one might fly, as far as promoters look.
fn apart(look: &Look) -> Vec<(TownId, TownId)> {
    const FLIES_M: f64 = 80_000.0;
    let towns: Vec<(TownId, Spot)> = look.board.towns_alive().map(|(id, t)| (id, t.middle)).collect();
    let mut out = Vec::new();
    for (i, a) in towns.iter().enumerate() { out.extend(towns[i + 1..].iter().filter(|b| (FLIES_M..look.given(&given::LOOKS_KM) * 1000.0).contains(&a.1.far(b.1))).map(|b| (a.0, b.0))); }
    out
}

/// Two towns between which no third lies nearer to both.
fn neighbours(look: &Look) -> Vec<(TownId, TownId)> {
    let towns: Vec<(TownId, Spot)> = look.board.towns_alive().map(|(id, t)| (id, t.middle)).collect();
    let mut out = Vec::new();
    for i in 0..towns.len() {
        for j in i + 1..towns.len() {
            let far = towns[i].1.far(towns[j].1);
            if far > look.given(&given::LOOKS_KM) * 1000.0 { continue; }
            if !towns.iter().enumerate().any(|(k, t)| k != i && k != j && t.1.far(towns[i].1) < far && t.1.far(towns[j].1) < far) { out.push((towns[i].0, towns[j].0)); }
        }
    }
    out
}
