//! What is dug so that ground bears more (design page 4, "Water put to work"): ditches and pipes that
//! carry the wet off, ditches that bring water to dry fields, banks with something that lifts the water
//! over them where the land lies lower than the river, and steps on a hillside.
//!
//! **Water has to run somewhere.** Wet ground that lies above its river is drained by a spade. A fen, a
//! metre or less over the water beside it, is not: a ditch there only fills. It wants a bank, and a
//! windmill, or pumps with a machine to turn them ([`Place::low`]). A mill turns for nothing. What pumps
//! lift is work like any other on the land, done by whatever the farms of the town lift water with, down
//! to a scoop, so its coal or its current is bought and paid for.
//!
//! **A river ends where its valley does.** Fields beside it take their water over the bank. To those that
//! lie further off somebody has to lead it, in a ditch along the slope that never climbs: the longer the
//! ditch, the more ground it has to serve. Where one has been dug it is not far any more for the next
//! farmer, so the green strip widens from farm to farm (page 4: "Ditches widen the green strip as far as
//! the water reaches").
//!
//! **An old country has long been dug.** What pays a farmer today paid his grandfather. So a country that
//! has been ploughed for a thousand years opens with the ditches, the banks and the terraces that were
//! worth their hours to somebody ([`of_old`]), and with so much less water in its rivers. That is found from
//! the ground and from hours alone, before there is a price, so that the plan of the first day and the
//! first day itself speak of the same ditches.

use crate::Fields;
use crate::tools::WATERING;
use crate::given::*;
use crate::lay::{Ids, Lay, Place};
use crate::plot::*;
use crate::soil::{self, SoilRules};
use base::*;
use board::Look;
use std::collections::{BTreeMap, VecDeque};

/// Which share of [`Farm::works`] a build is for.
pub const DRY: usize = 0;
pub const WET: usize = 1;
pub const STEPS: usize = 2;

/// Ways of doing each that would do on this ground, whether anybody here has heard of them or not.
pub fn ways(lay: &Lay, p: &Place) -> Vec<(usize, BuildId)> {
    let ids = &lay.ids;
    let mut out = Vec::new();
    if p.wet > WET_FROM {
        let dries = if p.low { [ids.mill, ids.pumps] } else { [ids.drains, ids.open_ditch] };
        // Without a word for an open ditch the one that brings water carries it away as well.
        let dries = if dries == [None; 2] && !p.low { [ids.ditch, None] } else { dries };
        out.extend(dries.into_iter().flatten().map(|b| (DRY, b)));
    }
    out.extend(ids.ditch.map(|b| (WET, b)));
    if p.slope > STEEP_ENOUGH { out.extend(ids.terrace.map(|b| (STEPS, b))); }
    out
}
/// Ground as wet as this is too wet for corn, and a hillside as steep as this is worth a step.
const WET_FROM: f32 = 0.45;
const STEEP_ENOUGH: f32 = 0.12;

/// Does the ground lie so low beside its river, its lake or the sea that no ditch empties into it? By the bank as it was before anybody levelled a yard on it: this is reckoned again whenever a
/// game is taken up, and a fen must not turn into another kind of fen by that.
pub fn lies_low(look: &Look, t: &land::Tract) -> bool {
    if t.wet < 0.6 { return false; }
    let river = t.river.and_then(|r| look.land.reaches.get(r)).and_then(|r| r.line.nearest(t.middle).map(|n| look.land.terrain.height_at(cost::bank_of(r, n.0, t.middle)).unwrap_or(0.0)));
    let water = river.map_or(0.0, |r| r - look.given(&BANK_OVER_M));
    let over = t.height_m as f64 - if t.by_sea { water.max(0.0) } else { water };
    (river.is_some() || t.by_sea || t.height_m < 2.0) && over < look.given(&FALLS_AWAY_M)
}

/// Cubic metres a second that can still be led off a river for fields: what it has in its driest months,
/// less what others take out of it, here and all the way down, for whoever has a ditch or a mill below was
/// there first. A mill gives its water back, and needs it all the same.
pub fn spare(f: &Fields, look: &Look, river: ReachId) -> f64 {
    let (mut at, mut least, mut steps) = (Some(river), f64::INFINITY, 0);
    while let Some((id, reach)) = at.and_then(|r| Some((r, look.land.reaches.get(r)?))) {
        if reach.salt || steps > look.land.reaches.len() { break; }
        let low = reach.flow.iter().copied().fold(f32::INFINITY, f32::min) as f64;
        let mean = reach.flow.iter().sum::<f32>() as f64 / 12.0;
        let mills = look.board.mills.get(id).filter(|m| m.kw > 0.0).map_or(0.0, |m| (m.taken_kw / m.kw) as f64);
        let drawn = f.drawn.get(id.index()).copied().unwrap_or(0.0) as f64;
        // A lake above gives what the river itself has not got; no mill counts on that.
        let kept = f.lay.kept_m3_s.get(id.index()).copied().unwrap_or(0.0) as f64;
        least = least.min((low * 0.5 + mean * 0.1) * (1.0 - mills).max(0.0) + kept - drawn);
        at = reach.down;
        steps += 1;
    }
    if least.is_finite() { least.max(0.0) } else { 0.0 }
}

/// Takes water out of a river for ditches, or gives it back: from there down to the sea there is less.
pub fn draw(drawn: &mut Vec<f32>, look: &Look, river: Option<ReachId>, m3_s: f32) {
    drawn.resize(look.land.reaches.len(), 0.0);
    let mut at = river;
    let mut steps = 0;
    while let Some((id, reach)) = at.and_then(|r| Some((r, look.land.reaches.get(r)?))) {
        drawn[id.index()] = (drawn[id.index()] + m3_s).max(0.0);
        at = reach.down;
        steps += 1;
        if steps > look.land.reaches.len() { break; }
    }
}

/// The river from which a tract has its water: the one beside it, unless that is salt, or the one from which
/// somebody has led it there.
pub fn river_of(f: &Fields, look: &Look, i: usize) -> Option<ReachId> {
    let fresh = |r: &ReachId| look.land.reaches.get(*r).is_some_and(|r| !r.salt);
    f.lay.place.get(i)?.river.filter(fresh).or_else(|| f.led.get(&(i as u32)).copied())
}

/// Water for the fields of a tract: the river it comes from, and metres of main ditch that somebody still
/// has to dig. Nought beside the river, and where water has been led already.
pub fn source(f: &Fields, look: &Look, i: usize) -> Option<(ReachId, f64)> {
    if let Some(r) = river_of(f, look, i) { return Some((r, 0.0)); }
    // Upward from the field, over ground from which water would run down to it, the nearest first.
    let most = look.given(&LEADS_KM) * 1000.0;
    let tracts = &look.land.tracts;
    let mut been: BTreeMap<usize, f64> = BTreeMap::from([(i, 0.0)]);
    let mut next: VecDeque<usize> = VecDeque::from([i]);
    let mut best: Option<(ReachId, f64)> = None;
    while let Some(k) = next.pop_front() {
        let so_far = been[&k];
        if best.is_some_and(|b| b.1 <= so_far) { continue; }
        let here = &tracts[TractId(k as u32)];
        for b in &here.beside {
            let n = b.tract.index();
            let Some(there) = tracts.get(b.tract).filter(|_| n < f.lay.place.len() && !f.lay.place[n].water && !f.farms[n].gone) else { continue };
            let far = so_far + here.middle.far(there.middle) * look.given(&LEADS_ROUND);
            if there.height_m < here.height_m - 0.5 || far > most || been.get(&n).is_some_and(|x| *x <= far) { continue; }
            been.insert(n, far);
            match river_of(f, look, n) {
                Some(r) => if best.is_none_or(|b| far < b.1) { best = Some((r, far)); },
                None => next.push_back(n),
            }
        }
    }
    best
}

/// Hands' hours in a year to keep a hectare that has been dug as it is: ditches fill, somebody lives in a mill
/// and turns it to the wind, and what pumps lift comes back. The last is done by whatever lifts water here.
#[derive(Clone, Copy, Debug)]
pub struct Keeps { scours: f32, minds: f32, lifts: f32 }

impl Keeps {
    pub fn of(givens: &Givens) -> Keeps { Keeps { scours: givens.get(&SCOURS_HOURS) as f32, minds: givens.get(&MILL_MINDS_HOURS) as f32, lifts: givens.get(&LIFTS_HOURS) as f32 } }

    /// What a hectare that is dug as this wants every year: hours to scour its ditches, of the miller, and of
    /// lifting. Pipes under the ground and steps on a hillside want nobody.
    pub fn a_hectare(&self, ids: &Ids, build: BuildId) -> [f64; 3] {
        let is = |b: Option<BuildId>| b == Some(build);
        if is(ids.drains) || is(ids.terrace) || is(ids.main_ditch) { return [0.0; 3]; }
        [self.scours, if is(ids.mill) { self.minds } else { 0.0 }, if is(ids.pumps) { self.lifts } else { 0.0 }].map(f64::from)
    }

    /// Hours with a spade and at the sails, and hours of lifting. Where the ground lies `low` a mill turns for
    /// what is drained and not pumped.
    pub fn hours(&self, farm: &Farm, low: bool) -> [f32; 2] {
        let ditched = farm.watered + (farm.drained - farm.piped).max(0.0);
        let milled = if low { (farm.drained - farm.pumped).max(0.0) } else { 0.0 };
        [ditched * self.scours + milled * self.minds, farm.pumped * self.lifts]
    }
}

// ---------------------------------------------------------------- the old country

/// Lays the ditches, the banks and the terraces of an old country on the tracts that belong to its towns,
/// each hectare of a tract that is ever ploughed alike: how much of it is ploughed is found afterwards
/// ([`as_ploughed`]). Whoever gains most by water has been the first to lead it.
pub fn of_old(f: &mut Fields, look: &Look, tracts: &[usize]) {
    let rules = SoilRules::of(look.givens);
    let hours = |b: BuildId| {
        let b = &look.facts.builds[b];
        let work: f64 = b.hours.iter().map(|h| h.hours).sum::<f64>() + b.parts.iter().filter_map(|p| p.ways.first()).flat_map(|w| &w.hours).map(|h| h.hours).sum::<f64>();
        // Clay, stone and wood for it were got close by.
        work * (1.0 + look.given(&GOT_BESIDE))
    };
    let known = |b: BuildId| crate::prices::knows(look, TownId(0), &look.facts.builds[b].knows);
    let years = maths::annuity(look.given(&OLD_PATIENCE), 40.0);
    // What a hectare wants each year from then on. Water is lifted by the best that anybody knows of.
    let ids = f.lay.ids;
    let lifts = f.lay.tools_for[WATERING].iter().map(|k| &f.lay.helpers[*k as usize]).filter(|h| crate::prices::knows(look, TownId(0), &look.facts.helpers[h.helper].knows)).map(|h| h.does as f64).fold(1.0, f64::max);
    let keeps = Keeps::of(look.givens);
    let a_year = |b: BuildId| { let [scours, minds, lifted] = keeps.a_hectare(&ids, b); scours + minds + lifted / lifts };
    let mut watered: Vec<(f64, usize, f64)> = Vec::new();
    for &i in tracts {
        let (p, area) = (f.lay.place[i], f.farms[i].area_ha);
        // What it bears with what has been dug so far.
        let mut so_far = bears(f, look, &rules, i, [0.0; 3]);
        let mut has = [0.0f64; 3];
        let mut dry_by = None;
        for work in [DRY, STEPS] {
            // Of several ways to the same end the one that costs least in the long run.
            let costs = |b: BuildId| hours(b) + a_year(b) * years;
            let least = ways(&f.lay, &p).into_iter().filter(|(n, b)| *n == work && known(*b)).filter(|(_, b)| { let most = look.facts.builds[*b].steepest; work == STEPS || most <= 0.0 || p.slope as f64 <= most }).map(|(_, b)| (costs(b), b)).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let Some((costs, build)) = least else { continue };
            let mut with = has;
            with[work] = 1.0;
            let then = bears(f, look, &rules, i, with);
            if (then - so_far) * years > costs { (has, so_far) = (with, then); if work == DRY { dry_by = Some(build); } }
        }
        (f.farms[i].drained, f.farms[i].stepped) = (has[DRY] as f32 * area, has[STEPS] as f32 * area);
        f.farms[i].piped = if dry_by.is_some() && dry_by == ids.drains { f.farms[i].drained } else { 0.0 };
        f.farms[i].pumped = if dry_by.is_some() && dry_by == ids.pumps { f.farms[i].drained } else { 0.0 };
        let mut with = has;
        with[WET] = 1.0;
        let gains = bears(f, look, &rules, i, with) - so_far;
        if let Some(ditch) = f.lay.ids.ditch.filter(|b| known(*b) && p.slope as f64 <= look.facts.builds[*b].steepest) {
            let costs = hours(ditch) + a_year(ditch) * years;
            if gains * years > costs { watered.push((gains * years - costs, i, area as f64 * PLOUGH_MOST.value)); }
        }
    }
    watered.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let litres = look.given(&WATER_L_S_HA) / 1000.0;
    // Those beside the rivers first, and then the others from ditch to ditch as far as it pays.
    let main = f.lay.ids.main_ditch.filter(|b| known(*b)).map(hours);
    for far in [false, true] {
        for (over, i, may) in &watered {
            if f.farms[*i].watered > 0.0 { continue; }
            let Some((river, metres)) = source(f, look, *i).filter(|s| far || s.1 <= 0.0) else { continue };
            let ha = may.min(spare(f, look, river) / litres);
            if ha < 2.0 || metres > 0.0 && main.is_none_or(|hours| hours * metres > over * ha) { continue; }
            f.farms[*i].watered = ha as f32;
            f.led.insert(*i as u32, river);
            let mut drawn = std::mem::take(&mut f.drawn);
            draw(&mut drawn, look, Some(river), (ha * litres) as f32);
            f.drawn = drawn;
        }
    }
}

/// Once the fields of an old country lie where they lie: no more of a tract has been drained or stepped than
/// is tilled.
pub fn as_ploughed(f: &mut Fields, look: &Look, i: usize) {
    let ha = tilled(&f.ground[i]);
    dug_is(f, look, i, |dug| dug.min(ha));
}

/// Streets, a works or a lake have taken so much of the ground of a tract that this part of it is left. What was dug there is gone with it: nobody scours a ditch under a street, and as long as
/// that was asked for a town that grew over its water meadows took their water out of the river for ever.
pub fn built_over(f: &mut Fields, look: &Look, i: usize, left: f32) { dug_is(f, look, i, |dug| dug * left); }

/// So much of each kind of digging on a tract is there from now on. Water that nobody needs stays in the river.
fn dug_is(f: &mut Fields, look: &Look, i: usize, left: impl Fn(f32) -> f32) {
    let farm = &mut f.farms[i];
    for ha in [&mut farm.drained, &mut farm.piped, &mut farm.pumped, &mut farm.stepped] { *ha = left(*ha); }
    let over = farm.watered - left(farm.watered);
    if over > 0.0 {
        farm.watered -= over;
        let river = f.led.get(&(i as u32)).copied().or_else(|| river_of(f, look, i));
        let farm = &f.farms[i];
        if farm.watered <= 0.0 { f.led.remove(&(i as u32)); }
        let mut drawn = std::mem::take(&mut f.drawn);
        draw(&mut drawn, look, river, -(over as f64 * look.given(&WATER_L_S_HA) / 1000.0) as f32);
        f.drawn = drawn;
    }
}

/// What a hectare leaves in a year when its best use is made of it, in hours of common work: the rent of
/// ground, as it comes out before there is a market. What it bears is worth the hours that lie in as much
/// from usual ground, and a thin crop costs nearly as much work as a full one.
fn bears(f: &Fields, look: &Look, rules: &SoilRules, i: usize, works: [f64; 3]) -> f64 {
    let lay = &f.lay;
    // Dug or not, the food in the ground is that of usual fields: what an undrained marsh holds nobody has used.
    let soil = &f.soils[i];
    let corn = lay
        .crops
        .iter()
        .enumerate()
        .filter(|(_, crop)| crop.cover == PLOUGH && crate::prices::knows(look, TownId(0), &look.facts.crops[crop.id].knows))
        .map(|(c, crop)| {
            let tonnes = soil::bears(rules, lay, i, works, soil, c, 1.0).tonnes;
            let more = tonnes / (crop.yields as f64).max(1.0e-6);
            let gross: f64 = crop.leaves(tonnes, 1.0).map(|(k, n)| n * lay.hours_in[k as usize] as f64).sum();
            let work = crop.hours.iter().map(|h| *h as f64).sum::<f64>() - crop.hours[crate::tools::PLOUGHING] as f64 * (1.0 - look.given(&TEAM_LEAVES));
            gross - work * (0.4 + 0.6 * more)
        })
        .fold(0.0, f64::max);
    let grass = look.given(&facts::GROUND_HOURS) * look.given(&GRASS_BESIDE) * (lay.place[i].grass as f64 / look.given(&GRASS_USUAL)).min(1.5);
    corn.max(grass)
}
