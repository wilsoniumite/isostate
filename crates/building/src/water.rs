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

/// How much of a build a dam is: a lake is counted by what it holds, a power dam by its
/// river and its fall.
pub fn dam_size(look: &Look, build: BuildId, reach: ReachId, along_m: f64, high_m: f64) -> Option<f64> {
    let b = look.facts.builds.get(build)?;
    let size = if b.kind == BuildKind::Public {
        lake(look.land, reach, Some(along_m), high_m)?.m3 / 1_000_000.0
    } else {
        // Size 1 is ten megawatts. A cubic metre a second falling a metre gives 9.8 kW, and
        // turbines keep some nine tenths of it; gravity is the planet's own.
        let r = look.land.reaches.get(reach)?;
        let flow = r.flow.iter().map(|f| *f as f64).sum::<f64>() / 12.0;
        flow * high_m * 9.81 * look.facts.gravity.max(0.01) * 0.9 / 10_000.0
    };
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
            // Its earth is in the bill of the dam; here only who stands there.
            let work = GroundWork { clears: work.clears, level_m: work.level_m, ..GroundWork::default() };
            if ground::price(look, town, &[work.clone(), begin::drowned(look, &l.edge)], Party::Nobody).is_none() { break; }
            let Some(tract) = look.land.tract_at(l.gate) else { break };
            let plot = Plot { edge: l.dam, gate: l.gate, tract, work, to_boats_m: None, to_river_m: Some(0.0) };
            let also = Also { build, size: (l.m3 / 1_000_000.0).max(size[0]), plot, what: SiteUse::Reservoir, end: None, town, lake: Some((l.edge, l.level_m)) };
            return Feeds::Lake(Box::new(also));
        }
    }
    Feeds::Dry
}

/// What a hall that lifts water needs in a second when all its pumps go: by the recipe that
/// takes the most.
fn drinks_m3_s(look: &Look, build: BuildId, size: f64) -> f64 {
    let a_year = look.facts.recipes.iter().filter(|(_, r)| r.plant == Some(build)).map(|(_, r)| r.water_m3 * r.runs_a_year).fold(0.0, f64::max);
    a_year * size / (calendar::DAYS_IN_YEAR as f64 * 86_400.0)
}

/// A town that drinks more than its river has in the dry months wants a lake in the hills. None
/// where the river will do, or no valley.
pub fn for_a_town(look: &Look, plan: &board::Plan) -> Option<Also> {
    let board::ProjectWhat::Public { build, size } = &plan.what else { return None };
    let needs = drinks_m3_s(look, *build, *size as f64);
    if needs <= 0.0 { return None; }
    let here = look.board.towns.get(plan.town)?;
    let within = look.given(&given::WATER_NEAR_M);
    // Of the driest month, what may be taken without the mills and the fish below going short.
    let has = look
        .land
        .reaches
        .iter()
        .filter(|(_, r)| !r.salt && !r.tidal && r.line.nearest_within(here.middle, within).is_some())
        .map(|(id, r)| (r.flow.iter().copied().fold(f32::INFINITY, f32::min) - look.board.ditches.get(id.index()).copied().unwrap_or(0.0)).max(0.0) as f64)
        .fold(0.0, f64::max)
        * look.given(&given::WATER_TAKES);
    if has >= needs { return None; }
    let reservoir = Named::of(look.facts).reservoir?;
    let sizes = look.facts.builds.get(reservoir)?.sizes;
    let m3 = (needs - has) * look.given(&given::DRY_DAYS) * 86_400.0;
    let d = cost::best_dam(look, plan.town, here.middle, look.given(&given::LAKE_WITHIN_M), None, DamFor::Water { m3 }, plan.for_whom)?;
    Some(as_beside(look, reservoir, sizes[0], plan.town, d))
}

fn as_beside(look: &Look, build: BuildId, least: f64, town: TownId, d: cost::DamSite) -> Also {
    let work = GroundWork { clears: look.land.clears(&d.lake.dam), level_m: d.lake.level_m, ..GroundWork::default() };
    let tract = look.land.tract_at(d.lake.gate).unwrap_or(TractId(0));
    let plot = Plot { edge: d.lake.dam, gate: d.lake.gate, tract, work, to_boats_m: None, to_river_m: Some(0.0) };
    Also { build, size: (d.lake.m3 / 1_000_000.0).max(least), plot, what: SiteUse::Reservoir, end: None, town, lake: Some((d.lake.edge, d.lake.level_m)) }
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
        let Some(b) = look.facts.builds.get(build) else { return };
        for t in &look.board.thirst {
            let Some(r) = look.land.reaches.get(t.reach) else { continue };
            if !look.turn(r.key, 365, "water for the fields") || self.dams.iter().any(|d| d.reach == t.reach && !d.stands && d.site.is_none()) { continue; }
            let Some(middle) = r.line.at(r.line.length_m() / 2.0).map(|m| m.0) else { continue };
            let Some(town) = crate::links::town_near(look, middle) else { continue };
            let who = Party::Farms(town);
            let Some(purse) = crate::prices::purse_of(look.books, who, town) else { continue };
            // A second of water over the season in which the ditches run.
            let m3 = t.m3_s as f64 * look.given(&given::DRY_DAYS) * 86_400.0;
            let Some(d) = cost::best_dam(look, town, middle, look.given(&given::LAKE_WITHIN_M), Some(t.reach), DamFor::Water { m3 }, who) else { continue };
            let size = (d.lake.m3 / 1_000_000.0).max(b.sizes[0]);
            let patience = cost::patience_of(look, who);
            let Some(bill) = cost::build_by(look, town, build, size, patience) else { continue };
            let years = maths::annuity(patience, look.given(&given::RECKONS));
            let a_year = t.a_year as f64 - bill.upkeep;
            let costs = bill.coin + d.drowned;
            if a_year * years < costs { continue; }
            let own = look.books.coin(purse).to_f64() * look.given(&given::WALL_PUTS);
            if own < costs * look.given(&given::WALL_LEAST) { continue; }
            let plan = board::Plan {
                for_whom: who,
                purse,
                town,
                what: board::ProjectWhat::Dam { build, reach: d.reach, along_m: d.along_m as f32, high_m: d.high_m as f32 },
                plot: None,
                cost: Coin::from_f64(costs),
                a_year: Coin::from_f64(a_year),
                own: Coin::from_f64(own.min(costs)),
                why: Said::new("building.dam.fields").with(Arg::Number(t.ha as f64, Unit::Hectares)).with(Arg::Coin(Coin::from_f64(t.a_year as f64))),
            };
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
