//! What a town can drink: what the river beside it lets it take, and what its lakes in the hills have kept.
//!
//! The council that plans a water works reckons with the driest month of a usual year, and with a lake where
//! that is too little. The works that stands lives by the river as it is today: when that is low there is
//! less to lift, and what the lake lets down makes up for it, as long as it lasts.

use crate::dams::{DamFor, DamSite, best_dam};
use crate::given::*;
use base::*;
use board::Look;

/// Cubic metres a second.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drinks {
    /// That may be taken from the river without the mills and the fish below going short: in the driest
    /// month of a usual year, and today.
    pub least: f64,
    pub today: f64,
    /// That the town's lakes let down for as long as the streams are low.
    pub lakes: f64,
    /// That comes out of the ground under it, in every month.
    pub wells: f64,
}

impl Drinks {
    /// In the driest month, and today.
    pub fn counts_on(&self) -> f64 { self.least + self.lakes + self.wells }
    pub fn has(&self) -> f64 { self.today + self.lakes + self.wells }
}

/// The best river within reach of a town, less what ditches take out of it, and the town's own lakes.
pub fn town_drinks(look: &Look, town: TownId) -> Drinks {
    let Some(here) = look.board.towns.get(town) else { return Drinks::default() };
    let (within, takes) = (look.given(&WATER_NEAR_M), look.given(&WATER_TAKES));
    let mut out = Drinks { wells: look.given(&WELLS_M3_S), ..Drinks::default() };
    for (id, r) in look.land.reaches.iter() {
        if r.salt || r.tidal || r.line.nearest_within(here.middle, within).is_none() { continue; }
        let ditches = look.board.ditches.get(id.index()).copied().unwrap_or(0.0);
        let low = r.flow.iter().copied().fold(f32::INFINITY, f32::min);
        let now = look.board.carries.get(id.index()).copied().unwrap_or(low);
        out.least = out.least.max((low - ditches).max(0.0) as f64 * takes);
        out.today = out.today.max((now - ditches).max(0.0) as f64 * takes);
    }
    let dry = look.given(&DRY_DAYS).max(1.0) * 86_400.0;
    out.lakes = look.board.town_lakes.iter().filter(|l| l.0 == town).map(|l| l.1 as f64).sum::<f64>() / dry;
    out
}

/// What a hall that lifts water needs in a second when all its pumps go: by the recipe that takes the most.
/// Nought for a hall that lifts none.
pub fn lifts_m3_s(look: &Look, build: BuildId, size: f64) -> f64 {
    let a_year = look.facts.recipes.iter().filter(|(_, r)| r.plant == Some(build)).map(|(_, r)| r.water_m3 * r.runs_a_year).fold(0.0, f64::max);
    a_year * size / (calendar::DAYS_IN_YEAR as f64 * 86_400.0)
}

/// A lake that would make up for what a town's river lacks, and the pipe from there.
#[derive(Clone, Debug)]
pub struct TownLake {
    pub build: BuildId,
    pub site: DamSite,
    pub main_m: f64,
    /// Pounds for all of it, with the valley and whoever lives there, and pounds to keep it up.
    pub coin: f64,
    pub upkeep: ByYear<f64>,
}

/// The best valley for so many cubic metres a second more in the dry months. None where there is none.
pub fn town_lake(look: &Look, town: TownId, who: Party, lacks_m3_s: f64) -> Option<TownLake> {
    let here = look.board.towns.get(town)?.middle;
    let build = look.facts.build("reservoir_dam")?;
    if !look.facts.builds[build].knows.iter().all(|i| look.board.knows(town, *i)) { return None; }
    let m3 = lacks_m3_s * look.given(&DRY_DAYS) * 86_400.0;
    let site = best_dam(look, town, here, look.given(&LAKE_WITHIN_M), None, DamFor::Water { m3 }, who)?;
    let main_m = site.lake.gate.far(here) * look.given(&WINDS);
    let waits = crate::patience_of(look, who);
    let size = site.lake.m3 / 1.0e6;
    let dam = crate::build_by(look, town, build, size.max(look.facts.builds[build].sizes[0]), waits)?;
    let pipe = crate::build_by(look, town, look.facts.build("water_main_metre")?, main_m, waits)?;
    let earth = crate::ground(look, town, &site.lake.beyond_the_bill(look, size)).coin;
    Some(TownLake { build, coin: dam.coin + pipe.coin + earth + site.drowned, upkeep: dam.upkeep + pipe.upkeep, site, main_m })
}
