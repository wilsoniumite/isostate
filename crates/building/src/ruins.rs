//! What was given up half built. The walls stand, and whoever wants the same thing in the
//! same town takes them on for less than new ones cost. Otherwise frost and rain take them
//! in a generation.
//!
//! A hall or a well is for the place that asked for it: walls for one in another village are of no use to those who pay.
//!
//! Houses are taken on with their street. Whoever means to build such houses in that street or in one
//! next to it goes to where the walls stand, and builds as many as he meant to: the rest of the row waits
//! for the next.
//!
//! Of works it is only what one that stands had begun on a second plot. One that never opened is folded up on the day on which its builders
//! give up, and gives its yard back with the walls in it (`works`, `fold`): they are stones in the grass from then on.

use crate::bill::Stage;
use crate::project::{Project, tag};
use crate::{Building, begin, given, prices};
use base::*;
use board::{Call, Look, Night, Plan, ProjectWhat, Tray, WorksState};
use books::{BookAct, Why};
use land::{Down, GroundAct, HeapPlace, Use};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Ruin {
    pub project: ProjectId,
    pub site: Option<SiteId>,
    pub what: ProjectWhat,
    pub town: TownId,
    pub holder: Party,
    pub stages: Vec<Stage>,
    pub spent: f64,
    pub size: f64,
    pub since: Day,
    /// Tonnes that had been built into it. All of that lies there, until somebody goes on or takes it away.
    pub laid_t: f64,
}

impl Ruin {
    /// Has the yard in which it stands been given back since? Then its walls are stones in the grass.
    fn yard_is_gone(&self, look: &Look) -> bool { self.site.is_some_and(|s| look.land.sites.get(s).is_none_or(|s| s.gone.is_some())) }

    /// The part of it that nobody has carried off yet, by the heap in which its stones lie.
    fn there(&self, heap: Option<&land::Heap>, facts: &facts::Catalogue) -> f64 {
        let Some(h) = heap else { return 1.0 };
        if self.laid_t <= 0.0 { return 1.0; }
        (h.tonnes(&|g| facts.goods[g].weight_t) / self.laid_t).clamp(0.0, 1.0)
    }
}

impl Building {
    /// A half-built thing of the kind that a plan asks for, in its town, and what is not for a works in the same village.
    pub(crate) fn ruin_for(&self, look: &Look, plan: &Plan) -> Option<usize> {
        if let ProjectWhat::Homes { build, street: Some(street), storeys, count, .. } = &plan.what { return self.row_for(look, plan.town, *build, *storeys, *count, *street); }
        let meant = plan.plot.as_ref().map(|p| p.gate).or_else(|| look.board.towns.get(plan.town).map(|t| t.middle))?;
        let stands = |r: &Ruin| r.site.and_then(|s| look.land.sites.get(s)).map(|s| s.gate);
        self.ruins.iter().position(|r| {
            r.town == plan.town
                && !r.yard_is_gone(look)
                && match (&r.what, &plan.what) {
                    (ProjectWhat::Plant { build: a, lode: l, .. }, ProjectWhat::Plant { build: b, lode: m, onto: None, .. }) => r.site.is_some() && a == b && l == m,
                    (ProjectWhat::Public { build: a, .. }, ProjectWhat::Public { build: b, .. }) => a == b && stands(r).is_some_and(|at| place_of(look, at) == place_of(look, meant)),
                    _ => false,
                }
        })
    }

    /// The nearest row of such houses that somebody left half built, no further from the street that was
    /// meant than one would look over to: rooms there are worth about the same. It has to be as many houses as he means to build: for more of them there are no plots
    /// beside the walls.
    fn row_for(&self, look: &Look, town: TownId, build: BuildId, storeys: u8, wants: u32, street: StreetId) -> Option<usize> {
        let middle = |s: StreetId| look.land.streets.get(s).filter(|s| s.gone.is_none()).and_then(|s| s.line.at(s.line.length_m() / 2.0)).map(|m| m.0);
        // A village that sells elsewhere now has taken its lanes along, with the walls in them.
        let lies_in = |s: StreetId| look.land.streets.get(s).map(|s| s.town);
        let meant = middle(street)?;
        let rows = self.ruins.iter().enumerate().filter_map(|(n, r)| match r.what {
            ProjectWhat::Homes { build: b, street: Some(s), storeys: h, count, .. } if lies_in(s) == Some(town) && b == build && h == storeys && count >= wants => Some((middle(s)?.far(meant), n)),
            _ => None,
        });
        rows.filter(|x| x.0 <= NEXT_STREET_M).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map(|x| x.1)
    }

    /// The street in which the walls stand that a plan for houses takes on, if it does.
    pub(crate) fn its_street(&self, plan: &mut Plan, ruin: Option<usize>) {
        if let (Some(ProjectWhat::Homes { street: there, plan: laid, .. }), ProjectWhat::Homes { street, plan: as_laid, .. }) = (ruin.map(|n| &self.ruins[n].what), &mut plan.what) { (*street, *as_laid) = (*there, *laid); }
    }

    /// A new project goes on where another stopped. What stands of it is worth less with
    /// every year, and its holder is paid a part of that.
    pub(crate) fn take_on(&mut self, look: &Look, p: &mut Project, at: usize, tray: &mut Tray) {
        let mut ruin = self.ruins.remove(at);
        let heap = look.land.heaps.rows().iter().find(|h| h.place == HeapPlace::Ruin(ruin.project));
        let stands = (1.0 - look.day.years_since(ruin.since) / look.given(&given::RUIN_YEARS)).max(0.0) * ruin.there(heap, look.facts);
        let mut takes = 1.0;
        let Some((_, size)) = begin::main_part(look, &p.plan.what) else { return };
        // Of a row of houses those that he does not want stand there for somebody else.
        if let (ProjectWhat::Homes { count: had, .. }, ProjectWhat::Homes { count: wants, .. }) = (&ruin.what, &p.plan.what) && had > wants {
            let left = (had - wants) as f64 / *had as f64;
            let mut rest = ruin.clone();
            if let ProjectWhat::Homes { count, .. } = &mut rest.what { *count -= wants; }
            (rest.size, rest.spent, rest.laid_t) = (ruin.size * left, ruin.spent * left, ruin.laid_t * left);
            (ruin.size, ruin.spent) = (ruin.size - rest.size, ruin.spent - rest.spent);
            takes = 1.0 - left;
            self.ruins.push(rest);
        }
        tray.ground(p.party(), tag::OTHER, GroundAct::TakeUp { place: HeapPlace::Ruin(ruin.project), share: takes as f32 });
        // Walls for a hall half as large are walls for half of this one.
        let fits = (ruin.size / size.max(1e-9)).min(1.0);
        for new in p.stages.change() {
            if let Some(old) = ruin.stages.iter().find(|s| s.name == new.name) { new.done = (old.done * stands * fits).min(1.0); }
        }
        if let (Some(site), Some(first)) = (ruin.site, p.stakes.first_mut()) {
            // Its own outline and gate, where they stand.
            if let Some(s) = look.land.sites.get(site) {
                first.edge = s.edge.clone();
                first.gate = s.gate;
                first.level_m = s.level_m;
            }
            first.site = Some(site);
            first.stood = true;
            tray.ground(p.party(), tag::OTHER, GroundAct::Hand { site, to: p.party() });
        }
        if ruin.site.is_some() { p.ground.works.clear(); }
        p.ground.pays = 0.0;
        if ruin.holder != p.plan.for_whom && ruin.holder != Party::Nobody {
            if let Some(to) = prices::purse_of(look.books, ruin.holder, p.town) {
                let most = Coin::from_f64(ruin.spent * stands * look.given(&given::RUIN_PRICE));
                tray.book(p.party(), tag::OTHER, BookAct::Pay { from: p.plan.purse, to, most, why: Why::Bought(look.facts.ware(facts::Ware::Ground(if ruin.site.is_some() { facts::GroundKind::Works } else { facts::GroundKind::Town }))) });
                p.spent += most;
            }
        }
        p.plan.why = p.plan.why.clone().with(Arg::Project(ruin.project));
    }

    /// Leaves what was built where it stands and tells whoever wanted it.
    pub(crate) fn leave_standing(&mut self, look: &Look, p: &mut Project, why: Said, tray: &mut Tray) {
        // Ground that nobody has been paid for goes back to those who had it.
        if !p.ground.is_had { p.give_back(look, tray); }
        // Where hardly a stone was laid, the ground is ground again.
        let stands = p.has_walls();
        // A step of a works that was sooner ready than the plant for which the ground was staked stands there already, or is still being built there, and the yard is the works' whatever becomes of the rest.
        let another = self.live.iter().any(|q| q.id != p.id && q.over.is_none() && q.plan.for_whom == p.plan.for_whom && matches!(q.plan.what, ProjectWhat::Plant { onto: Some(_), .. }));
        let its_yard = |site: SiteId| matches!(p.plan.for_whom, Party::Works(w) if look.board.works.get(w).is_some_and(|l| l.site == Some(site) && match l.state { WorksState::Gone => false, WorksState::Rising => another, _ => true }));
        for s in &p.stakes {
            let Some(site) = s.site else { continue };
            if s.grows.is_some() { continue; }
            let act = if stands && !s.for_now || its_yard(site) {
                GroundAct::Hand { site, to: p.plan.for_whom }
            } else {
                GroundAct::Leave { site, to: (Use::Idle, p.plan.for_whom) }
            };
            tray.ground(p.party(), tag::OTHER, act);
        }
        // Matter stays: whatever had gone into it lies there, and belongs to whoever it was built for.
        let used: Vec<Down> = p.used.iter().filter(|u| u.1 > 0.0).map(|(good, n)| Down { good: *good, measures: *n, sound: 1.0 }).collect();
        let laid_t = used.iter().map(|d| look.facts.goods[d.good].weight_t * d.measures).sum::<f64>();
        if !used.is_empty() {
            let along = if let ProjectWhat::Homes { street: Some(s), .. } = p.plan.what { look.land.streets.get(s).and_then(|s| s.line.at(s.line.length_m() / 2.0)).map(|m| m.0) } else { None };
            let at = p.site().and_then(|s| look.land.sites.get(s)).map(|s| s.gate).or(along).or_else(|| look.board.towns.get(p.town).map(|t| t.middle)).unwrap_or_default();
            tray.ground(p.party(), tag::OTHER, GroundAct::Pile { place: HeapPlace::Ruin(p.id), at, town: Some(p.town), owner: p.plan.for_whom, goods: used });
        }
        // Houses have no outline of their own: they stand along their street. And what was to be put up in the yard of a works that stands
        // is nobody's to take on: that yard is the works', and once it was handed to the next founder of such a works with everybody in it.
        let row = matches!(p.plan.what, ProjectWhat::Homes { street: Some(_), .. });
        let site = p.stakes.iter().filter(|s| !s.for_now && s.grows.is_none()).find_map(|s| s.site).filter(|s| !its_yard(*s));
        if stands && (row || site.is_some()) {
            self.ruins.push(Ruin {
                project: p.id,
                site,
                what: p.plan.what.clone(),
                // What is given up because its town is no more stands on the land of the next one.
                town: look.town_now(p.town).unwrap_or(p.town),
                holder: p.plan.for_whom,
                stages: p.stages.to_vec(),
                spent: p.spent.to_f64(),
                size: begin::main_part(look, &p.plan.what).map_or(1.0, |m| m.1),
                since: look.day,
                laid_t,
            });
        }
        tray.book(p.party(), tag::OTHER, BookAct::PassOn { from: p.party(), to: p.plan.for_whom, home: p.town });
        tray.call(Call::GivenUp { project: p.id, for_whom: p.plan.for_whom, what: p.plan.what.clone(), town: p.town, why });
    }

    /// Rows of houses that wait for somebody to finish them.
    pub(crate) fn half_built(&self, night: &Night) -> Vec<board::HalfLine> {
        let (day, givens) = (night.day, night.givens);
        // Every plan that was ever given up has left a heap, and none of them goes. So the heaps are gone through once for all rows.
        let mut heaps: Vec<(ProjectId, &land::Heap)> = night.land.heaps.rows().iter().filter_map(|h| if let HeapPlace::Ruin(p) = h.place { Some((p, h)) } else { None }).collect();
        heaps.sort_unstable_by_key(|h| h.0);
        let heap_of = |r: &Ruin| heaps.binary_search_by_key(&r.project, |h| h.0).ok().map(|n| heaps[n].1);
        let mut all: Vec<board::HalfLine> = self
            .ruins
            .iter()
            .filter_map(|r| {
                let ProjectWhat::Homes { build, street: Some(street), count, storeys, .. } = r.what else { return None };
                let stands = (1.0 - day.years_since(r.since) / givens.get(&given::RUIN_YEARS)).max(0.0) * r.there(heap_of(r), night.facts);
                let weeks: f64 = r.stages.iter().map(|s| s.weeks).sum();
                let done = r.stages.iter().map(|s| s.weeks * s.done.clamp(0.0, 1.0)).sum::<f64>() / weeks.max(1e-9) * stands;
                (count > 0 && done > 0.0).then(|| board::HalfLine { project: r.project, street, build, storeys, count, done: done as f32, price: (r.spent * stands * givens.get(&given::RUIN_PRICE) / count as f64) as f32 })
            })
            .collect();
        all.sort_by(|a, b| a.street.cmp(&b.street).then(b.done.total_cmp(&a.done)));
        all
    }

    /// Ruins that have fallen down are ground again.
    pub(crate) fn clear_ruins(&mut self, look: &Look, tray: &mut Tray) {
        let lasts = look.given(&given::RUIN_YEARS);
        let gone = |r: &Ruin| matches!(r.what, ProjectWhat::Homes { street: Some(s), .. } if look.land.streets.get(s).is_none_or(|s| s.gone.is_some()));
        self.ruins.retain(|r| {
            if gone(r) || r.yard_is_gone(look) { return false; }
            if look.day.years_since(r.since) < lasts { return true; }
            if let Some(site) = r.site { tray.ground(crate::SELF, tag::OTHER, GroundAct::Leave { site, to: (Use::Idle, look.land.sites.get(site).map_or(r.holder, |s| s.holder)) }); }
            false
        });
    }
}

/// The middle of the town or of the village in which a spot lies, or to which it is nearest.
fn place_of(look: &Look, at: Spot) -> Option<Spot> {
    let all = look.board.towns_alive().map(|t| t.1.middle).chain(look.board.villages_alive().map(|v| v.1.at));
    all.min_by(|a, b| a.far(at).total_cmp(&b.far(at)).then(a.cmp(b)))
}

/// From the middle of one street to that of another which is as good as the same.
const NEXT_STREET_M: f64 = 400.0;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::Small;
    use land::{Plot, Site, SiteUse};

    /// Two villages of one town, and half a hall in the first of them.
    #[test]
    fn a_hall_is_built_in_the_village_that_asked() {
        let (mut small, _) = Small::with_days(1, 3);
        let [here, there] = [Spot::new(0, 0), Spot::new(500_000, 0)];
        for (n, at) in [here, there].into_iter().enumerate() {
            small.board.villages.add(board::VillageLine { key: Key(n as u64), name: String::new(), at, tract: TractId(0), town: Some(TownId(0)), market: None, people: 100, on_farms: 0, roofless: 0, began: Day(0), gone: None, saves: ByYear::NONE, keep: ByYear::NONE });
        }
        let edge = |at: Spot| Ring::rectangle(at, 10.0, 10.0, 0.0);
        let site = small.land.sites.add(Site { key: Key(9), holder: Party::Nobody, what: SiteUse::Public(BuildId(0)), edge: edge(here), gate: here, level_m: 0.0, tract: TractId(0), on: Vec::new(), town: Some(TownId(0)), since: Day(0), gone: None });
        let what = ProjectWhat::Public { build: BuildId(0), size: 1.0 };
        let ruin = Ruin { project: ProjectId(1), site: Some(site), what: what.clone(), town: TownId(0), holder: Party::Nobody, stages: Vec::new(), spent: 1.0, size: 1.0, since: Day(0), laid_t: 0.0 };
        let me = Building { ruins: vec![ruin], ..Building::default() };
        let plan = |at: Spot| Plan { for_whom: Party::Council(TownId(0)), purse: PurseId(0), town: TownId(0), what: what.clone(), plot: Some(Plot { edge: edge(at), gate: at, tract: TractId(0), work: Default::default(), to_boats_m: None, to_river_m: None }), cost: Coin::NONE, a_year: ByYear::NONE, own: Coin::NONE, why: Said::new("building.why.by_hand") };
        let look = small.look(10);
        assert_eq!(me.ruin_for(&look, &plan(Spot::new(20_000, 0))), Some(0));
        assert_eq!(me.ruin_for(&look, &plan(there)), None);
    }
}
