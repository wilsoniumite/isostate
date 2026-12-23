//! Pipes and wires in the streets of a town (design page 8: "Pipes and wires reach only as far as
//! they have been laid, street by street from the works outward, and a house pays to be joined to
//! them").
//!
//! **Whose they are.** Whoever sells what comes through them lays them: the gasworks its mains, the
//! power station its wires, the exchange its lines; where the current comes from another town, the
//! company whose line brings it here. Water and drains are the council's, who says how much of them
//! it can feed (`state`), and this file finds the streets.
//!
//! **Where they go.** A net begins at the gate of its works and grows from street to street, first
//! where most homes stand along a metre of it. A street is taken when the homes in it that would be
//! joined pay for the metres to it and along it, the waiting and the mending counted. So the
//! close rows in the middle have gas first, the villas at the edge get it when more of their kind have
//! come to want it, and a village two kilometres out may never see it.
//!
//! **What a home pays.** So much a year for being joined, beside what it uses. It is what the pipe
//! in the first streets and the way there from the works cost in a year, with a fair gain on it,
//! shared among those who were expected to be joined there; and it follows the price of pipes and hands. The first gas companies had their gain bounded by
//! law in much this way. Nobody is made to join: `people` decide home by home, and how many have
//! done so decides how far it pays to go on.
//!
//! **It stays in the ground.** When the works has closed, or a street has emptied, the pipe is there
//! still. Whoever brings gas to the town again takes over what lies there. Only when nobody has mended
//! it for a generation is it lost.

use crate::menders::Minded;
use crate::project::Project;
use crate::{Building, bill, given, prices};
use base::*;
use board::{Happening, Look, NetLine, Plan, ProjectWhat, Thing, Tray, What, WorksState};
use facts::{Catalogue, Medium, Travels};
use land::{Houses, SiteUse};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Net {
    pub town: TownId,
    pub build: BuildId,
    pub owner: Party,
    pub since: Day,
    pub metres: f64,
    /// In the order of their ids.
    pub streets: Vec<StreetId>,
    pub reach: [f32; 2],
    pub homes: f32,
    pub charge: f32,
    /// Metres of it for each home that is joined, as they were reckoned when the first streets were
    /// taken: the measure of what a home pays. Nought where nobody pays by the home.
    pub a_home_m: f32,
}

impl Net {
    pub fn line(&self) -> NetLine {
        NetLine {
            town: self.town,
            build: self.build,
            owner: self.owner,
            since: self.since,
            metres: self.metres as f32,
            streets: self.streets.clone(),
            reach: self.reach,
            homes: self.homes,
            charge: self.charge,
        }
    }
}

/// One street with the homes along it.
struct Front<'a> { id: StreetId, line: &'a Line, metres: f64, homes: f64, lane: bool }

/// Streets that are taken together, with the metres to them and along them.
#[derive(Clone, Debug, Default)]
struct Wave { streets: Vec<StreetId>, metres: f64, homes: f64 }

/// What a metre costs its owner in a year, and what a home before whose door it lies brings.
#[derive(Clone, Copy)]
struct Worth { metre: f64, home: f64 }

/// Everything that comes by a street net, by what it is led through.
fn led(all: &Catalogue) -> BTreeMap<BuildId, Vec<GoodId>> {
    let mut out: BTreeMap<BuildId, Vec<GoodId>> = BTreeMap::new();
    for (id, g) in all.goods.iter() { if let Some(b) = g.laid_as { out.entry(b).or_default().push(id); } }
    out
}

fn rooms_of(all: &Catalogue, h: &Houses) -> f64 {
    all.builds.get(h.build).map_or(0.0, |b| {
        let usual = (b.storeys[0].max(1) + b.storeys[1].max(b.storeys[0]).max(1)) as f64 / 2.0;
        b.rooms * h.storeys.max(1) as f64 / usual * h.count as f64
    })
}

/// The streets of a town and of its villages. Its homes are shared out among them by their rooms.
fn fronts<'a>(look: &Look<'a>, town: TownId) -> Vec<Front<'a>> {
    let mut rooms = 0.0;
    let mut out: Vec<Front> = Vec::new();
    for (id, s) in look.land.streets.iter() {
        if s.town != town || s.gone.is_some() || s.houses.is_empty() { continue; }
        let here: f64 = s.houses.iter().map(|h| rooms_of(look.facts, h)).sum();
        rooms += here;
        out.push(Front { id, line: &s.line, metres: s.line.length_m(), homes: here, lane: look.board.lane_of.get(id).copied().flatten().is_some() });
    }
    let grown: f64 = look.board.groups.iter().filter(|(_, g)| g.town == town && g.gone.is_none()).map(|(_, g)| (g.women + g.men) as f64).sum();
    let each = grown / look.given(&given::GROWN_A_HOME).max(1.0) / rooms.max(1.0);
    out.iter_mut().for_each(|f| f.homes *= each);
    out
}

/// The middle of each street of the town itself, and the homes along it.
pub fn own_streets(look: &Look, town: TownId) -> Vec<(Spot, f64)> {
    fronts(look, town).into_iter().filter(|f| !f.lane).filter_map(|f| Some((f.line.at(f.metres / 2.0)?.0, f.homes))).collect()
}

/// Metres from one street to another: nought where they meet or cross.
fn apart(a: &Line, b: &Line) -> f64 {
    /// Half of a wide street: beyond it lies something that is not the crossing.
    const MEETS_M: f64 = 12.0;
    let (here, there) = (a.bounds(), b.bounds());
    if !here.grown(FAR_M).meets(&there) { return here.lo.toward(here.hi, 0.5).far(there.lo.toward(there.hi, 0.5)); }
    if a.0.windows(2).any(|p| b.0.windows(2).any(|q| base::geo::cross(p[0], p[1], q[0], q[1]))) { return 0.0; }
    let from = |a: &Line, b: &Line| a.0.iter().filter_map(|s| b.nearest(*s)).map(|n| n.2).fold(f64::INFINITY, f64::min);
    let far = from(a, b).min(from(b, a));
    if far < MEETS_M { 0.0 } else { far }
}

/// Two streets further from one another than this are not measured to the metre: it is a trunk through
/// the fields in any case.
const FAR_M: f64 = 400.0;

/// The next streets for a net that lies in some already, or begins at a spot. None where no
/// street pays for its own.
fn next(fronts: &[Front], lies: &[StreetId], from: Spot, most_m: f64, worth: Worth) -> Option<Wave> {
    let mut taken: Vec<bool> = fronts.iter().map(|f| lies.binary_search(&f.id).is_ok()).collect();
    let there: Vec<&Line> = fronts.iter().zip(&taken).filter(|(_, t)| **t).map(|(f, _)| f.line).collect();
    let begins = there.is_empty();
    let mut gap: Vec<f64> = fronts
        .iter()
        .zip(&taken)
        .map(|(f, t)| if *t { 0.0 } else if begins { f.line.nearest(from).map_or(f64::INFINITY, |n| n.2) } else { there.iter().map(|l| apart(f.line, l)).fold(f64::INFINITY, f64::min) })
        .collect();
    let mut wave = Wave::default();
    loop {
        // The way from the works to the first street is borne by all that follow, so it is looked
        // at when the whole wave is known.
        let first = begins && wave.streets.is_empty();
        let dense = |i: usize| fronts[i].homes / (fronts[i].metres + gap[i]).max(1.0);
        let best = (0..fronts.len())
            .filter(|i| {
                let m = fronts[*i].metres + gap[*i];
                !taken[*i] && fronts[*i].homes > 0.0 && wave.metres + m <= most_m && (first || fronts[*i].homes * worth.home > m * worth.metre)
            })
            .max_by(|a, b| dense(*a).total_cmp(&dense(*b)).then(b.cmp(a)));
        let Some(i) = best else { break };
        taken[i] = true;
        wave.streets.push(fronts[i].id);
        wave.metres += fronts[i].metres + gap[i];
        wave.homes += fronts[i].homes;
        for (k, g) in gap.iter_mut().enumerate() { if !taken[k] { *g = g.min(apart(fronts[k].line, fronts[i].line)); } }
    }
    if std::env::var("NETS").is_ok() {
        let mut by: Vec<(f64, f64, f64, bool)> = fronts.iter().zip(&gap).map(|(f, g)| (f.homes, f.metres, *g, f.lane)).collect();
        by.sort_by(|a, b| (b.0 / b.1).total_cmp(&(a.0 / a.1)));
        eprintln!("NETS wave {} streets {:.0} m {:.0} homes; most {most_m:.0}, a home {:.4}, a metre {:.4}; {by:.0?}", wave.streets.len(), wave.metres, wave.homes, worth.home, worth.metre, by = &by[..by.len().min(14)]);
    }
    let bears = wave.homes * worth.home > wave.metres * worth.metre;
    (bears && !wave.streets.is_empty()).then(|| { wave.streets.sort_unstable(); wave })
}

/// Homes along the streets where most stand to a metre, and those metres with the way there from
/// the works: half of the homes of the town itself.
fn close_half(fronts: &[Front], from: Spot) -> (f64, f64) {
    let mut by: Vec<&Front> = fronts.iter().filter(|f| !f.lane && f.metres > 0.0).collect();
    by.sort_by(|a, b| (b.homes / b.metres).total_cmp(&(a.homes / a.metres)).then(a.id.cmp(&b.id)));
    let half = by.iter().map(|f| f.homes).sum::<f64>() / 2.0;
    let (mut homes, mut metres, mut way) = (0.0, 0.0, f64::INFINITY);
    for f in by {
        if homes >= half { break; }
        homes += f.homes;
        metres += f.metres;
        way = way.min(f.line.nearest(from).map_or(f64::INFINITY, |n| n.2));
    }
    (homes, metres + if way.is_finite() { way } else { 0.0 })
}

impl Building {
    /// Once a month each town is looked at: what lies in its streets, and where it would pay to go on.
    pub(crate) fn grow_nets(&mut self, look: &Look, tray: &mut Tray) {
        let by = led(look.facts);
        let today: Vec<TownId> = look.board.towns_alive().filter(|(_, t)| look.turn(t.key, 30, "what lies in the streets")).map(|t| t.0).collect();
        for town in today {
            // Most towns of 1750 have never heard of any of it, and have nothing in the ground.
            let known: Vec<(&BuildId, &Vec<GoodId>)> = by.iter().filter(|(b, _)| prices::knows(look, town, &look.facts.builds[**b].knows)).collect();
            if known.is_empty() && !self.nets.iter().any(|n| n.town == town) { continue; }
            let fronts = fronts(look, town);
            self.reckon_nets(look, town, &fronts);
            for (build, goods) in known { self.go_on_laying(look, tray, town, *build, goods, &fronts); }
        }
    }

    /// Where it lies now, and how many homes that is.
    fn reckon_nets(&mut self, look: &Look, town: TownId, fronts: &[Front]) {
        let all = [false, true].map(|lane| fronts.iter().filter(|f| f.lane == lane).map(|f| f.homes).sum::<f64>());
        for n in self.nets.iter_mut().filter(|n| n.town == town) {
            n.streets.retain(|s| look.land.streets.get(*s).is_some_and(|s| s.gone.is_none()));
            let mut homes = [0.0f64; 2];
            for f in fronts.iter().filter(|f| n.streets.binary_search(&f.id).is_ok()) { homes[f.lane as usize] += f.homes; }
            n.reach = [0, 1].map(|i| if all[i] > 0.0 { (homes[i] / all[i]).min(1.0) as f32 } else { 0.0 });
            n.homes = (homes[0] + homes[1]) as f32;
            if n.a_home_m > 0.0 && let Some(metre) = metre_a_year(look, town, n.build, n.owner) { n.charge = (metre.asks * n.a_home_m as f64) as f32; }
        }
    }

    /// Whoever sells one of these goods in a town, and where it comes from: the largest works that
    /// makes it, one that is rising as well, or else the line that brings it from another town.
    fn source(&self, look: &Look, town: TownId, goods: &[GoodId]) -> Option<(Party, Spot)> {
        let middle = look.board.towns.get(town)?.middle;
        let makes = |w: &board::WorksLine| w.makes.iter().filter_map(|m| look.facts.recipes.get(m.recipe)).any(|r| r.makes.iter().any(|(g, _)| goods.contains(g)));
        let own = look
            .board
            .works
            .iter()
            .filter(|(_, w)| w.town == town && matches!(w.state, WorksState::Rising | WorksState::Running | WorksState::Slack) && w.site.is_some() && makes(w))
            .max_by(|a, b| a.1.size.total_cmp(&b.1.size).then(b.0.cmp(&a.0)))
            // The coin of a works lies with its firm, and so does what it owns outside its walls.
            .and_then(|(_, w)| Some((Party::Firm(w.firm), look.land.sites.get(w.site?)?.gate)));
        if own.is_some() { return own; }
        let by_line = |m: Medium| goods.iter().any(|g| matches!((look.facts.goods[*g].travels, m), (Travels::Pipe, Medium::Pipe) | (Travels::Wire, Medium::Wire)));
        let node = look.ways.nodes.get(look.board.towns.get(town)?.node)?;
        // It ends in the town, or at a spot of its own within it.
        let around = base::geo::Bounds::of(&[middle]).grown(crate::begin::radius_m(look, town) + 1500.0);
        look.ways
            .links_in(&around, look.day)
            .into_iter()
            .map(|l| &look.ways.links[l])
            .filter(|l| look.facts.way_kinds.get(l.kind).is_some_and(|k| by_line(k.medium)) && l.owner != Party::Nobody)
            .flat_map(|l| l.ends.iter().filter_map(|e| look.ways.nodes.get(*e)).map(|n| (l.owner, n.at)).collect::<Vec<_>>())
            .filter(|(_, at)| around.holds(*at))
            .min_by(|a, b| a.1.far(node.at).total_cmp(&b.1.far(node.at)).then(a.0.cmp(&b.0)))
    }

    /// Would more of the town pay for it? One stretch of streets at a time.
    fn go_on_laying(&mut self, look: &Look, tray: &mut Tray, town: TownId, build: BuildId, goods: &[GoodId], fronts: &[Front]) {
        let dbg = std::env::var("NETS").is_ok();
        let Some((seller, gate)) = self.source(look, town, goods) else { return };
        if dbg { eprintln!("NETS {} source {seller:?}", look.facts.builds[build].name); }
        let rising = |p: &Project| p.town == town && matches!(p.plan.what, ProjectWhat::Net { build: b, .. } if b == build);
        if self.live.iter().any(rising) { return; }
        let there = self.nets.iter().position(|n| n.town == town && n.build == build);
        // Whoever sells here now takes what an owner who is no more has left in the ground.
        if let Some(n) = there.map(|i| &mut self.nets[i]) && n.owner != seller && !still_sells(look, n.owner, town) { n.owner = seller; }
        let owner = there.map_or(seller, |i| self.nets[i].owner);
        let Some(purse) = prices::purse_of(look.books, owner, town) else { return };
        // A works that cannot fill the pipes it has lays no more of them.
        let ware = |g: &GoodId| prices::line(look, town, look.facts.find.good_ware[*g]);
        let (sold, short) = goods.iter().filter_map(ware).fold((0.0, 0.0), |s, w| (s.0 + w.sold.to_f64(), s.1 + w.short.to_f64()));
        if sold > 0.0 && short > sold * look.given(&given::NET_SHORT) { return; }
        let Some(metre) = metre_a_year(look, town, build, owner) else { return };
        // How many of those before whose door it lies have it led in: as many as did so far, once
        // there has been time to see it.
        let joined = look.board.living.get(town).map_or(0.0, |l| l.joined.iter().filter(|j| goods.contains(&j.0)).map(|j| j.1 as f64).fold(0.0, f64::max));
        let guess = look.given(&given::NET_JOIN);
        let everybody = fronts.iter().map(|f| f.homes).sum::<f64>().max(1.0);
        let joins = there
            .map(|i| &self.nets[i])
            .filter(|n| look.day.years_since(n.since) > look.given(&given::NET_SEEN) && n.homes > 0.0)
            .map_or(guess, |n| (joined * everybody / n.homes as f64).min(1.0));
        let (homes, metres) = close_half(fronts, gate);
        if dbg { eprintln!("NETS coin {:.2} costs {:.3} asks {:.3} homes {homes:.0} metres {metres:.0} purse {} fronts {}", metre.coin, metre.costs, metre.asks, look.books.coin(purse).to_f64(), fronts.len()); }
        if homes <= 0.0 { return; }
        let charge = there.map(|i| self.nets[i].charge as f64).filter(|c| *c > 0.0).unwrap_or(metre.asks * metres / (homes * guess));
        let worth = Worth { metre: metre.costs, home: joins * charge };
        // As far as the owner's purse and a lender go.
        let own = look.books.coin(purse).to_f64() * look.given(&given::NET_PUTS);
        let most_m = own / look.given(&given::NET_LEAST).max(0.05) / metre.coin.max(1e-9);
        let lies: &[StreetId] = there.map_or(&[], |i| &self.nets[i].streets);
        let Some(wave) = next(fronts, lies, gate, most_m, worth) else { return };
        let cost = metre.coin * wave.metres;
        let brings = (wave.homes * worth.home - metre.keeps * wave.metres).max(0.0);
        let why = Said::new("building.net.pays").with(Arg::Build(build)).with(Arg::Number(wave.homes, Unit::Count)).with(Arg::Coin(Coin::from_f64(brings)));
        let plan = Plan {
            for_whom: owner,
            purse,
            town,
            what: ProjectWhat::Net { build, km: (wave.metres / 1000.0) as f32, streets: wave.streets },
            plot: None,
            cost: Coin::from_f64(cost),
            a_year: Coin::from_f64(brings),
            own: Coin::from_f64(own.min(cost)),
            why,
        };
        self.begin(look, plan, crate::begin::Extra::default(), tray);
    }

    /// Streets for so many metres that somebody wants laid and has not said where: from the works
    /// that feeds them outward, the closest rows first.
    pub(crate) fn find_streets(&self, look: &Look, mut plan: Plan) -> Plan {
        let ProjectWhat::Net { build, km, streets } = &mut plan.what else { return plan };
        if !streets.is_empty() { return plan; }
        let fronts = fronts(look, plan.town);
        let mut lies: Vec<StreetId> = self.nets.iter().filter(|n| n.town == plan.town && n.build == *build).flat_map(|n| n.streets.iter().copied()).collect();
        lies.extend(self.live.iter().filter(|p| p.town == plan.town).filter_map(|p| if let ProjectWhat::Net { build: b, streets, .. } = &p.plan.what { (b == build).then_some(streets) } else { None }).flatten());
        lies.sort_unstable();
        lies.dedup();
        let Some(here) = look.board.towns.get(plan.town) else { return plan };
        // From whatever of the council's stands nearest that has pumps: its water works and its
        // tanks are the only halls with a crew of fitters, and either will do to begin at.
        let from = look
            .land
            .sites
            .iter()
            .filter(|(_, s)| s.gone.is_none() && s.holder == plan.for_whom && matches!(s.what, SiteUse::Public(b) if feeds(look.facts, b, *build)))
            .map(|(_, s)| s.gate)
            .min_by(|a, b| a.far(here.middle).total_cmp(&b.far(here.middle)).then(a.cmp(b)))
            .unwrap_or(here.middle);
        // Everybody pays for it by the rates, so any street is worth it that somebody lives in.
        // The lanes of the villages are no part of what the council plans for.
        let own: Vec<Front> = fronts.into_iter().filter(|f| !f.lane).collect();
        let longest = own.iter().map(|f| f.metres).fold(0.0, f64::max);
        let most = (*km as f64 * 1000.0).max(longest) + from.far(here.middle);
        if let Some(wave) = next(&own, &lies, from, most, Worth { metre: 0.0, home: 1.0 }) {
            (*km, *streets) = ((wave.metres / 1000.0) as f32, wave.streets);
        }
        plan
    }

    /// It lies now in these streets.
    pub(crate) fn laid(&mut self, look: &Look, p: &Project, tray: &mut Tray) {
        let ProjectWhat::Net { build, km, streets } = &p.plan.what else { return };
        let metres = *km as f64 * 1000.0;
        let fronts = fronts(look, p.town);
        let there = self.nets.iter().position(|n| n.town == p.town && n.build == *build);
        let first = there.is_none();
        let i = there.unwrap_or_else(|| {
            let homes: f64 = fronts.iter().filter(|f| streets.contains(&f.id)).map(|f| f.homes).sum();
            // Of a council nobody asks anything by the home.
            let pays = !matches!(p.plan.for_whom, Party::Council(_) | Party::State | Party::Hand | Party::Nobody);
            let a_home_m = if pays { (metres / (homes * look.given(&given::NET_JOIN)).max(1.0)) as f32 } else { 0.0 };
            self.nets.push(Net { town: p.town, build: *build, owner: p.plan.for_whom, since: look.day, metres: 0.0, streets: Vec::new(), reach: [0.0; 2], homes: 0.0, charge: 0.0, a_home_m });
            self.nets.len() - 1
        });
        let n = &mut self.nets[i];
        n.metres += metres;
        n.streets.extend(streets);
        n.streets.sort_unstable();
        n.streets.dedup();
        self.reckon_nets(look, p.town, &fronts);
        // The first of its kind in a town is talked of; what follows is a trench like others.
        let said = if first { "building.told.net_first" } else { "building.told.net_more" };
        let n = &self.nets[i];
        tray.tell(Happening {
            day: look.day,
            what: What::PublicOpened,
            of: vec![Thing::Project(p.id), Thing::Town(p.town)],
            at: streets.first().and_then(|s| look.land.streets.get(*s)).and_then(|s| s.line.at(s.line.length_m() / 2.0)).map(|a| a.0),
            said: Said::new(said).with(Arg::Build(*build)).with(Arg::Town(p.town)).with(Arg::Number(n.streets.len() as f64, Unit::Count)).with(Arg::Number(n.homes as f64, Unit::Count)),
            because: Some(p.plan.why.clone()),
            weight: if first { 1.0 } else { 0.1 },
        });
    }

    /// The menders dig up and make good a year's worth. What nobody has mended for a generation
    /// is no pipe any more.
    pub(crate) fn mind_nets(&mut self, look: &Look, tray: &mut Tray) {
        for i in prices::visited(look, "a look at the pipes", self.nets.len()) {
            let (town, build, owner, metres) = { let n = &self.nets[i]; (n.town, n.build, n.owner, n.metres) };
            if !prices::stands(look, town) || metres <= 0.0 { continue; }
            let Some(one) = self.wear_of_one(look, town, build, true, owner) else { continue };
            let what = Minded::Net(i as u32);
            let years = { let b = self.behind.entry(what).or_insert(0.0); *b += 1.0; *b };
            let at = self.menders_of(look, town, tray);
            self.menders[at].offer(look, tray, owner, what, &one, metres * years as f64, years, 0.0);
            if years as f64 <= look.given(&given::FALLS_AFTER) { continue; }
            self.behind.remove(&what);
            let n = &mut self.nets[i];
            (n.metres, n.homes, n.reach) = (0.0, 0.0, [0.0; 2]);
            n.streets.clear();
            tray.tell(Happening {
                day: look.day,
                what: What::ProjectStopped,
                of: vec![Thing::Town(town)],
                at: look.board.towns.get(town).map(|t| t.middle),
                said: Said::new("building.told.net_lost").with(Arg::Build(build)).with(Arg::Town(town)),
                because: Some(Said::new("building.fell.nobody_mended")),
                weight: 0.5,
            });
        }
    }
}

/// Is whoever a net belongs to still in business there?
fn still_sells(look: &Look, who: Party, town: TownId) -> bool {
    let at_work = |w: &WorksId| look.board.works.get(*w).is_some_and(|w| w.town == town && !matches!(w.state, WorksState::Cold | WorksState::Derelict | WorksState::Gone));
    match who {
        Party::Firm(f) => look.board.firms.get(f).is_some_and(|f| f.gone.is_none() && f.works.iter().any(at_work)),
        Party::Nobody => false,
        _ => true,
    }
}

/// Is what goes through these pipes made or taken in by a hall of this kind?
fn feeds(all: &Catalogue, hall: BuildId, pipe: BuildId) -> bool {
    // A main brings what the works lifts, and a sewer takes it away again. Which of the two goes
    // with which hall is written in `state`; the pipe that a works for water uses up says as much.
    let wears = |r: &facts::Recipe| r.plant == Some(hall) && r.takes.iter().chain(&r.wears).any(|(g, _)| all.builds[pipe].parts.iter().flat_map(|p| &p.ways).flat_map(|w| &w.goods).any(|(b, _)| b == g));
    all.recipes.iter().any(|(_, r)| wears(r))
}

/// The share of its price that somebody wants for waiting, as long as a pipe lasts.
fn by_waiting(look: &Look, build: BuildId, owner: Party) -> f64 {
    let years = look.given(&given::RECKONS);
    let lasts = bill::life(look, build, &[], years).unwrap_or(years);
    1.0 / maths::annuity(cost::patience_of(look, owner), lasts).max(1e-6)
}

/// A metre of a net in pounds: to lay it, to keep it for a year, what it costs its owner in a year
/// with his waiting, and what he asks for it.
struct Metre { coin: f64, keeps: f64, costs: f64, asks: f64 }

fn metre_a_year(look: &Look, town: TownId, build: BuildId, owner: Party) -> Option<Metre> {
    // A gang digs a hundred metres and not one.
    const STRETCH_M: f64 = 100.0;
    let bill = cost::build_by(look, town, build, STRETCH_M, cost::patience_of(look, owner))?;
    let (coin, keeps) = (bill.coin / STRETCH_M, bill.upkeep / STRETCH_M);
    let waits = by_waiting(look, build, owner);
    (coin > 0.0).then(|| Metre { coin, keeps, costs: coin * waits + keeps, asks: (coin * waits + keeps) * (1.0 + look.given(&given::NET_GAINS)) })
}
