//! Mills that share a river (design page 6: water turns wheels; page 14: "Falling water: Mills").
//!
//! A stretch of river falls so far and carries so much, and that is all the power there is in
//! it, however many stand beside it. A mill leads some hundreds of metres of it to its wheels,
//! so a long stretch has several places for one. Whoever came first has his water first, as
//! the law on millstreams mostly had it; the next has what is left, and buys oats for the rest.
//! What farmers lead on to their fields above is gone for all mills below.
//!
//! The small mills of a town stand in its villages, each at a place of its own: all together
//! they have the streams of the whole country, and not only the one that runs past the town.
//!
//! It is shared out afresh every morning and posted (`board::MillLine`), so that whoever looks
//! for a place for a mill sees what is taken.

use crate::Works;
use crate::given::*;
use crate::memory::*;
use base::*;
use board::{Look, MillLine, Power};
use land::Reach;
use std::collections::{BTreeMap, BTreeSet};

/// For less than this, two thirds of a horse, nobody builds a wheel.
const LEAST_KW: f64 = 0.5;

/// Cubic metres a second for the wheels in a dry month, when the ditches have had theirs.
/// Mills stood still in the driest months; they were built for the fourth driest.
fn flow(look: &Look, id: ReachId, r: &Reach) -> f64 {
    let mut flow = r.flow;
    flow.sort_by(f32::total_cmp);
    (flow[3] as f64 - look.board.ditches.get(id.index()).copied().unwrap_or(0.0) as f64).max(0.0)
}

/// Kilowatts that a wheel makes of so much water falling so far.
fn turned(look: &Look, m3_s: f64, fall_m: f64) -> f64 { 9.81 * look.facts.gravity * m3_s * fall_m * look.given(&WHEEL) }

/// The power in a whole stretch, and how much of it one mill can lead to its wheels.
fn in_a_stretch(look: &Look, id: ReachId) -> Option<(f64, f64)> {
    let r = look.land.reaches.get(id)?;
    let all = turned(look, flow(look, id, r), r.fall_m.max(0.0) as f64);
    Some((all, all * (look.given(&LEAT) / r.line.length_m().max(1.0)).min(1.0)))
}

/// Kilowatts that one more works beside a stretch could lead to its wheels in the dry months,
/// with those that are there already.
pub fn one_more(look: &Look, reach: ReachId) -> f64 {
    let Some((all, one)) = in_a_stretch(look, reach) else { return 0.0 };
    let taken = look.board.mills.get(reach).map_or(0.0, |m| m.taken_kw as f64);
    Some(one.min(all - taken)).filter(|kw| *kw > LEAST_KW).unwrap_or(0.0)
}

/// Is this a wall across a valley, with turbines in it?
pub fn is_dam(look: &Look, recipe: RecipeId, build: BuildId) -> bool {
    cost::is_dam(look.facts, recipe, build)
}

/// The best valley for one within reach of a spot, if a megawatt hour leaves so much, and nobody
/// would build more than so many kilowatts.
pub fn valley(look: &Look, town: TownId, at: Spot, a_mwh: f64, most_kw: f64) -> Option<cost::DamSite> {
    if a_mwh <= 0.0 { return None; }
    let a_kw = a_mwh * rate::YEAR * 24.0 / 1000.0 * look.given(&USE);
    cost::best_dam(look, town, at, look.given(&VALLEY_WITHIN), None, cost::DamFor::Power { a_kw, most_kw, plant: station(look, town)? }, Party::Nobody)
}

/// What a power station of falling water costs in a town, by its size. None where nobody could build one.
fn station(look: &Look, town: TownId) -> Option<cost::Plant> {
    let (build, r) = look.facts.recipes.iter().find_map(|(id, r)| Some((r.plant.filter(|b| is_dam(look, id, *b))?, r)))?;
    let bill = |size: f64| cost::build(look, town, build, size).map(|b| b.coin);
    Some(cost::Plant::of(r.runs_a_year * r.makes[0].1 * 1000.0 / (rate::YEAR * 24.0), bill(1.0)?, bill(0.1)?))
}

/// A valley for a power dam as a founder in a town would find it: what it gives, and what all of it costs with the land it drowns.
#[derive(Clone, Copy, Debug)]
pub struct Valley { pub at: Spot, pub kw: f64, pub high_m: f64, pub m3: f64, pub drowned: f64, pub beyond: f64, pub cost: f64, pub each: f64 }

/// Falling water in the plan of a later first day: the dam that a town would have built by then, and what a megawatt hour of it costs with the
/// land that it drowned.
#[derive(Clone, Debug)]
pub struct Fall { pub reach: ReachId, pub along_m: f64, pub high_m: f64, pub gate: Spot, pub size: f64, pub each: f64, pub run: cost::RunCost }

/// The best valley for a town by the sum of any founder ([`valley`]), where whatever else makes current asks so much for a megawatt hour. None where
/// no valley near gives it for less. The place decides: the same turbines that are the cheapest of all behind a good wall come to eight times as
/// much on a stream in the plain, so a price for falling water without a valley says nothing.
pub fn fall_for(look: &Look, town: TownId, recipe: RecipeId, build: BuildId, others: f64) -> Option<Fall> {
    let at = look.board.towns.get(town)?.middle;
    let (r, b) = (&look.facts.recipes[recipe], &look.facts.builds[build]);
    let patience = look.given(&cost::WAITING);
    let run_at = |size: f64, only_run: bool| crate::sums::run_of(look, town, recipe, size, r.runs_a_year * size * look.given(&USE), None, None, patience, f64::INFINITY, only_run);
    let d = valley(look, town, at, others - run_at(1.0, true)?.each, f64::INFINITY)?;
    let kw_of_one = r.runs_a_year * r.makes[0].1 * 1000.0 / (rate::YEAR * 24.0);
    // Less than the smallest plant could turn with is a mill and no power station.
    let size = (d.kw / kw_of_one).min(b.sizes[1]);
    if size < b.sizes[0] { return None; }
    let beyond = cost::ground(look, town, &d.lake.beyond_the_bill(look, size)).coin;
    let run = run_at(size, false)?;
    let each = run.each + (d.drowned + beyond) * patience / (r.runs_a_year * size * look.given(&USE) * r.makes[0].1).max(1e-9);
    (each < others).then_some(Fall { reach: d.reach, along_m: d.along_m, high_m: d.high_m, gate: d.lake.gate, size, each, run })
}

/// The best valleys for a town, if a megawatt hour fetched what it does today, and three times that.
pub fn valleys(look: &Look, town: TownId) -> Vec<Valley> {
    let mut out: Vec<Valley> = Vec::new();
    let Some(at) = look.board.towns.get(town).map(|t| t.middle) else { return out };
    for (recipe, r) in look.facts.recipes.iter() {
        let Some(build) = r.plant.filter(|b| is_dam(look, recipe, *b)) else { continue };
        let ware = &look.board.wares[(town, look.facts.ware(facts::Ware::Good(r.main())))];
        let fetches = ware.price.or(ware.slow).map_or(0.0, Price::to_f64);
        for times in [1.0, 3.0] {
            let Some(d) = valley(look, town, at, fetches * times, f64::INFINITY) else { continue };
            if out.iter().any(|v| v.at == d.lake.gate && v.high_m == d.high_m) { continue; }
            let kw_of_one = r.runs_a_year * r.makes[0].1 * 1000.0 / (rate::YEAR * 24.0);
            let size = (d.kw / kw_of_one).clamp(look.facts.builds[build].sizes[0], look.facts.builds[build].sizes[1]);
            let beyond = cost::ground(look, town, &d.lake.beyond_the_bill(look, size)).coin;
            let Some(bill) = cost::build(look, town, build, size) else { continue };
            let runs = r.runs_a_year * size * look.given(&USE);
            let patience = look.given(&cost::WAITING);
            let run = crate::sums::run_of(look, town, recipe, size, runs, None, None, patience, f64::INFINITY, false).map_or(f64::NAN, |x| x.each);
            out.push(Valley { at: d.lake.gate, kw: d.kw, high_m: d.high_m, m3: d.lake.m3, drowned: d.drowned, beyond, cost: bill.coin + d.drowned + beyond, each: run + (d.drowned + beyond) * patience / (runs * r.makes[0].1).max(1e-9) });
        }
    }
    out
}

/// The valley near a spot that gives most power, whatever that would cost anybody.
pub fn valley_by_hand(look: &Look, town: TownId, at: Spot) -> Option<cost::DamSite> {
    const DEAR: f64 = 1.0e6;
    cost::best_dam(look, town, at, look.given(&PLOT_WITHIN) * 2.0, None, cost::DamFor::Power { a_kw: DEAR, most_kw: f64::INFINITY, plant: cost::Plant::default() }, Party::Nobody)
}

/// The river behind a works that is a dam, and what falls there: its lake evens out the year.
fn behind(look: &Look, w: &Workplace) -> Option<(ReachId, f64)> {
    let site = w.site?;
    let lake = look.land.lakes.iter().find(|(_, l)| l.dam == Some(site)).map(|l| l.1)?;
    let (reach, high) = cost::fall_behind(look.land, &look.land.sites.get(site)?.edge, &lake.edge, lake.level_m)?;
    // A valley filled to the brim is a third as deep on the whole as at its wall.
    Some((reach, cost::dam_kw(look, look.land.reaches.get(reach)?, high, lake.edge.area_m2() * high / 3.0)))
}

/// The nearest river, and what one more works beside it could have of it.
pub fn river(look: &Look, at: Spot, within_m: f64) -> Option<(ReachId, f32)> {
    let (reach, far) = look.land.river_from(at)?;
    if far > within_m { return None; }
    Some((reach, one_more(look, reach) as f32)).filter(|r| r.1 > 0.0)
}

/// The stretches of river on which one more works would have at least so much.
pub fn rivers_with(look: &Look, kw: f32) -> Vec<ReachId> {
    let has = |r: &ReachId| one_more(look, *r) as f32;
    look.land.reaches.ids().filter(|r| has(r) > 0.0 && has(r) >= kw).collect()
}

/// What so many small mills would have if they were put on the streams of these tracts today: the
/// best stretch, and the kilowatts of all of them. From tomorrow on they have what
/// [`Works::share_rivers`] gives them.
pub fn streams(look: &Look, tracts: impl Iterator<Item = TractId>, many: u32) -> Option<(ReachId, f32)> {
    let mut reaches: Vec<ReachId> = tracts.filter_map(|t| look.land.tracts.get(t)?.river).collect();
    reaches.sort_unstable();
    reaches.dedup();
    let mut free: Vec<(f64, ReachId)> = reaches.into_iter().map(|r| (one_more(look, r), r)).filter(|r| r.0 > 0.0).collect();
    free.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let best = free.first()?.1;
    Some((best, free.iter().take(many.max(1) as usize).map(|r| r.0).sum::<f64>() as f32))
}

/// The same for a town that stands on the board.
pub fn streams_of(look: &Look, town: TownId, many: u32) -> Option<(ReachId, f32)> {
    streams(look, look.board.tracts_in(town).map(|t| t.0), many)
}

/// Kilowatts that its plants would turn with if they had them, at full work.
fn wants(w: &Workplace, look: &Look) -> f64 {
    let hours = cost::year_hours(look, w.town).0;
    w.lines
        .iter()
        .filter(|l| l.is_lit())
        .map(|l| {
            let r = &look.facts.recipes[l.recipe];
            let runs = r.runs_a_year * l.size;
            if is_dam(look, l.recipe, l.build) {
                // A dam runs day and night.
                runs * r.makes[0].1 * 1000.0 / (rate::YEAR * 24.0)
            } else if matches!(l.sum.power, Power::Water) || l.sum.gross <= 0.0 {
                runs * r.power_kwh / hours
            } else {
                0.0
            }
        })
        .sum()
}

/// A stretch while it is being shared out: all its power, what one mill can lead off, and what
/// nobody has taken yet.
#[derive(Clone, Copy)]
struct Stretch { all: f64, one: f64, left: f64 }

impl Works {
    /// Every morning: each mill has what its river has left for it, the oldest first.
    pub(crate) fn share_rivers(&mut self, look: &Look) {
        // A dam asks nobody for water. Where the mills of a stretch had taken all of it, or a wheel would have found none, one had no river from its first day, was passed over every morning, and never turned.
        let dams = |w: &Workplace| w.lines.iter().any(|l| is_dam(look, l.recipe, l.build));
        let mut by: Vec<(Day, WorksId)> = self.works.iter().filter(|(_, w)| !w.is_gone() && (w.river.is_some() || dams(w))).map(|(id, w)| (w.founded, id)).collect();
        by.sort_unstable();
        self.mills.clear();
        let mut found: BTreeMap<ReachId, Stretch> = BTreeMap::new();
        let stretch = |reach: ReachId| in_a_stretch(look, reach).map_or(Stretch { all: 0.0, one: 0.0, left: 0.0 }, |(all, one)| Stretch { all, one, left: all });
        // To find the streams of a whole country takes a while, and they hardly change.
        let small: BTreeSet<TownId> = by.iter().map(|(_, id)| &self.works[*id]).filter(|w| !w.has_ground()).map(|w| w.town).collect();
        if look.day.of_week() == 0 || small.iter().any(|t| !self.streams.contains_key(t)) { self.streams = village_streams(small, look); }
        for (_, id) in by {
            // Nobody leads water past a dam: all that falls there is its own.
            if let Some((reach, kw)) = behind(look, &self.works[id]) { self.works[id].river = Some((reach, kw as f32)); continue; }
            let w = &mut self.works[id];
            let Some((stands_on, _)) = w.river else { continue };
            // Those of the villages go to the best places that are left, one mill to a place.
            let own = [stands_on];
            let (reaches, mut places) = if w.has_ground() {
                (&own[..], 1)
            } else {
                (self.streams.get(&w.town).map_or(&[][..], |v| v), w.lines.iter().filter(|l| l.is_lit()).map(|l| l.count).sum::<u32>().max(1))
            };
            let mut has: Vec<(ReachId, f64)> = Vec::new();
            for reach in reaches {
                if places == 0 { break; }
                let s = found.entry(*reach).or_insert_with(|| stretch(*reach));
                let mut here = 0.0;
                while places > 0 && s.one.min(s.left - here) > LEAST_KW {
                    here += s.one.min(s.left - here);
                    places -= 1;
                }
                if here > 0.0 { has.push((*reach, here)); }
            }
            w.river = Some((has.first().map_or(stands_on, |h| h.0), has.iter().map(|h| h.1).sum::<f64>() as f32));
            let mut turns = wants(w, look);
            for (reach, kw) in has {
                let Some(s) = found.get_mut(&reach) else { continue };
                let takes = turns.min(kw);
                s.left -= takes;
                turns -= takes;
            }
        }
        self.mills.extend(found.into_iter().map(|(reach, s)| (reach, MillLine { kw: s.all as f32, taken_kw: (s.all - s.left) as f32 })));
    }
}

/// The streams that run through the villages of these towns, the best places for a mill first.
fn village_streams(towns: BTreeSet<TownId>, look: &Look) -> BTreeMap<TownId, Vec<ReachId>> {
    let mut out: BTreeMap<TownId, Vec<ReachId>> = towns.into_iter().map(|t| (t, Vec::new())).collect();
    if out.is_empty() { return out; }
    for (id, line) in look.board.tracts.iter() {
        let Some(list) = line.market.and_then(|town| out.get_mut(&town)) else { continue };
        list.extend(look.land.tracts.get(id).and_then(|t| t.river));
    }
    for list in out.values_mut() {
        list.sort_unstable();
        list.dedup();
        let mut all: Vec<(f64, ReachId)> = list.iter().map(|r| (in_a_stretch(look, *r).map_or(0.0, |s| s.1), *r)).filter(|s| s.0 > LEAST_KW).collect();
        all.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        *list = all.into_iter().map(|s| s.1).collect();
    }
    out
}
