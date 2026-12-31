//! Dams and the lakes behind them: for the locks of a canal, for the water of a town, for fields
//! below. Where one could stand and how much it holds is worked out by `cost::best_dam`.

use crate::names::Named;
use crate::project::Also;
use crate::{begin, given, ground};
use base::*;
use board::Look;
use facts::BuildKind;
use cost::{DamFor, lake};
use land::{GroundWork, Plot, SiteUse};
use ways::LinePlan;

/// How much of a build a dam with a lake is: it is counted by what it holds. A power dam is a works
/// (`cost::dam_kw`), and its lake stands behind that.
pub fn dam_size(look: &Look, build: BuildId, reach: ReachId, along_m: f64, high_m: f64) -> Option<f64> {
    if look.facts.builds.get(build)?.kind != BuildKind::Public { return None; }
    let size = lake(look.land, reach, Some(along_m), high_m)?.m3 / 1_000_000.0;
    (size > 0.0).then_some(size)
}

/// Cubic metres a second that a lake adds at the top of a canal while the streams are low.
pub fn gives_m3_s(look: &Look, size: f64) -> f32 { (size * 1_000_000.0 / (look.given(&given::DRY_DAYS).max(1.0) * 86_400.0)) as f32 }

pub enum Feeds { NotNeeded, Lake(Box<Also>), Dry }

/// A canal that climbs over a hill loses two lockfuls to the valleys with every boat, and
/// in the dry months no stream up there makes it good. So it needs a lake above its top.
pub fn feeder(look: &Look, town: TownId, plan: &LinePlan, tonnes_a_day: f64) -> Feeds {
    // What the streams up there let pass by themselves. Without locks none is needed.
    let short = match look.ways.water_for(plan) {
        Some(passes) if passes < tonnes_a_day => tonnes_a_day - passes,
        _ => return Feeds::NotNeeded,
    };
    let top = plan.level_m.iter().copied().fold(f32::MIN, f32::max);
    let Some(build) = Named::of(look.facts).reservoir else { return Feeds::Dry };
    let Some(size) = look.facts.builds.get(build).map(|b| b.sizes) else { return Feeds::Dry };
    let boat = look.facts.way_kinds[plan.kind].carriers.iter().map(|c| c.carries_t).fold(1.0, f64::max);
    let needs = 2.0 * look.given(&given::LOCKFUL_M3) * (short / boat).max(1.0) * look.given(&given::DRY_DAYS);
    let summit = plan.level_m.iter().position(|l| *l == top).and_then(|i| plan.line.0.get(i)).copied().unwrap_or_default();

    // The nearest streams that run higher than the summit.
    let mut near: Vec<(f64, ReachId, f64)> = Vec::new();
    for (id, r) in look.land.reaches.iter() {
        let Some((spot, along, far)) = r.line.nearest(summit) else { continue };
        if far < 12_000.0 && look.land.height(spot) > top { near.push((far, id, along)); }
    }
    near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    for (_, reach, along) in near.into_iter().take(6) {
        for high in [4.0, 6.0, 9.0, 13.0, 18.0, 25.0] {
            let Some(l) = lake(look.land, reach, Some(along), high) else { break };
            if l.m3 < needs { continue; }
            let work = look.land.ground_work(&l.dam, 0.0, look.facts);
            // Its earth is in the bill of the dam; here who stands there, and what this valley takes beyond it.
            let work = GroundWork { clears: work.clears, level_m: work.level_m, ..l.beyond_the_bill(look, l.m3 / 1.0e6) };
            if ground::price(look, town, &[work.clone(), begin::drowned(look, &l.edge)], Party::Nobody, true).is_none() { break; }
            let Some(tract) = look.land.tract_at(l.gate) else { break };
            let plot = Plot { edge: l.dam, gate: l.gate, tract, work, to_boats_m: None, to_river_m: Some(0.0) };
            let also = Also { build, size: (l.m3 / 1_000_000.0).max(size[0]), plot, what: SiteUse::Reservoir, end: None, town, lake: Some((l.edge, l.level_m)), main_m: 0.0 };
            return Feeds::Lake(Box::new(also));
        }
    }
    Feeds::Dry
}

/// A town that drinks more than its river has in the dry months wants a lake in the hills. None
/// where the river will do, or no valley.
pub fn for_a_town(look: &Look, plan: &board::Plan) -> Option<Also> {
    let board::ProjectWhat::Public { build, size } = &plan.what else { return None };
    let new = cost::lifts_m3_s(look, *build, *size as f64);
    if new <= 0.0 { return None; }
    // With what the works of the town lift already.
    let b = &look.facts.builds[*build];
    let there: f64 = look.land.sites.iter().filter(|(_, s)| s.gone.is_none() && s.town == Some(plan.town) && s.what == SiteUse::Public(*build)).map(|(_, s)| s.edge.area_m2() / (b.floor_m2 + b.yard_m2).max(1.0)).sum();
    let needs = new + cost::lifts_m3_s(look, *build, there);
    let has = cost::town_drinks(look, plan.town).counts_on();
    if has >= needs { return None; }
    let here = look.board.towns.get(plan.town)?;
    let reservoir = Named::of(look.facts).reservoir?;
    let sizes = look.facts.builds.get(reservoir)?.sizes;
    let m3 = (needs - has) * look.given(&given::DRY_DAYS) * 86_400.0;
    let d = cost::best_dam(look, plan.town, here.middle, look.given(&given::LAKE_WITHIN_M), None, DamFor::Water { m3 }, plan.for_whom)?;
    let mut also = as_beside(look, reservoir, sizes[0], plan.town, d);
    // And the pipe from the lake to the works, or to the town where the works has no place yet.
    let to = plan.plot.as_ref().map_or(here.middle, |p| p.gate);
    also.main_m = also.plot.gate.far(to) * look.given(&given::WINDS);
    Some(also)
}

fn as_beside(look: &Look, build: BuildId, least: f64, town: TownId, d: cost::DamSite) -> Also {
    let work = GroundWork { clears: look.land.clears(&d.lake.dam), level_m: d.lake.level_m, ..d.lake.beyond_the_bill(look, d.lake.m3 / 1.0e6) };
    let tract = look.land.tract_at(d.lake.gate).unwrap_or(TractId(0));
    let plot = Plot { edge: d.lake.dam, gate: d.lake.gate, tract, work, to_boats_m: None, to_river_m: Some(0.0) };
    Also { build, size: (d.lake.m3 / 1_000_000.0).max(least), plot, what: SiteUse::Reservoir, end: None, town, lake: Some((d.lake.edge, d.lake.level_m)), main_m: 0.0 }
}

/// The lake behind a works that is itself a dam: its outline was drawn across a valley, at the
/// height at which the water is to stand.
pub fn behind_a_works(look: &Look, build: BuildId, plot: &Plot) -> Option<cost::Lake> {
    if look.facts.builds.get(build)?.kind != BuildKind::Water { return None; }
    let (reach, along, high) = cost::dam_at(look.land, &plot.edge, plot.work.level_m)?;
    lake(look.land, reach, Some(along), high)
}

/// A dam that keeps the wet months for the fields below it.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct FieldDam { pub project: ProjectId, pub reach: ReachId, pub m3: f64, pub stands: bool, pub site: Option<SiteId> }

impl crate::Building {
    /// Farmers along a river who would water more land than it has water for in summer
    /// (`Board::thirst`) look for a valley above them.
    pub(crate) fn dams_for_fields(&mut self, look: &Look, tray: &mut board::Tray) {
        // A lake lives as long as its dam.
        for d in &mut self.dams { if let Some(s) = d.site { d.stands &= look.land.sites.get(s).is_some_and(|s| s.gone.is_none()); } }
        let Some(build) = Named::of(look.facts).reservoir else { return };
        for t in &look.board.thirst {
            let Some(r) = look.land.reaches.get(t.reach) else { continue };
            // A dam that is on its way further up will let its water down past here.
            let on_its_way = |d: &FieldDam| !d.stands && d.site.is_none() && cost::runs_past(look.land, d.reach, t.reach);
            if !look.turn(r.key, 365, "water for the fields") || self.dams.iter().any(on_its_way) { continue; }
            let Some(middle) = r.line.at(r.line.length_m() / 2.0).map(|m| m.0) else { continue };
            let Some(town) = crate::links::town_near(look, middle) else { continue };
            let who = Party::Farms(town);
            let Some(purse) = crate::prices::purse_of(look.books, who, town) else { continue };
            // A second of water over the season in which the ditches run.
            let m3 = t.m3_s as f64 * look.given(&given::DRY_DAYS) * 86_400.0;
            let Some(d) = cost::best_dam(look, town, middle, look.given(&given::LAKE_WITHIN_M), Some(t.reach), DamFor::Water { m3 }, who) else { continue };
            let what = board::ProjectWhat::Dam { build, reach: d.reach, along_m: d.along_m as f32, high_m: d.high_m as f32, main_m: 0.0 };
            let why = Said::new("building.dam.fields").with(Arg::Number(t.ha as f64, Unit::Hectares)).with(Arg::Coin(Coin::from_f64(t.a_year.to_f64().0)));
            let mut plan = board::Plan { for_whom: who, purse, town, what, plot: None, cost: Coin::NONE, a_year: ByYear::NONE, own: Coin::NONE, why };
            // By the same bill as the builders will go by.
            let Some((costs, upkeep, _)) = begin::whole_cost(look, &plan, &[]) else { continue };
            let years = maths::annuity(cost::patience_of(look, who), look.given(&given::RECKONS));
            let a_year = t.a_year.to_f64().0 - upkeep;
            if a_year * years < costs { continue; }
            let own = look.books.can_pay(purse).to_f64() * look.given(&given::WALL_PUTS);
            if own < costs * look.given(&given::WALL_LEAST) { continue; }
            (plan.cost, plan.a_year, plan.own) = (Coin::from_f64(costs), ByYear::of(a_year).kept(), Coin::from_f64(own.min(costs)));
            let Some(project) = self.begin(look, plan, begin::Extra::default(), tray) else { continue };
            self.dams.push(FieldDam { project, reach: d.reach, m3: d.lake.m3, stands: false, site: None });
        }
    }

    /// The dam is there, or will not be.
    pub(crate) fn dam_built(&mut self, project: ProjectId, site: Option<SiteId>) {
        let Some(i) = self.dams.iter().position(|d| d.project == project) else { return };
        match site {
            Some(s) => { self.dams[i].stands = true; self.dams[i].site = Some(s); }
            None => { self.dams.remove(i); }
        }
    }
}
