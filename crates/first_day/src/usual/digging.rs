//! Where a thing is dug: every place at which its ore lies within reach of the old country, the way that wins it there for least, and from which of them
//! each town has it.

use super::loads::tonne_km;
use super::{OldYear, Plan};
use base::*;
use board::{Look, Opening, Takes};
use cost::WAITING;
use facts::load::suits;
use works::HORIZON;
use works::plan::{Outcrop, WINDS, Workings, after_years, gone_over, ideas_of, known, ore_near, plant_of, tonnes};

/// Somewhere a good is dug, and how.
pub(super) struct Pit {
    pub(super) at: Outcrop,
    pub(super) recipe: RecipeId,
    pub(super) build: BuildId,
    pub(super) takes: Vec<(GoodId, f64)>,
    pub(super) hours: Vec<(TradeId, f64)>,
    /// Pounds for a measure at the pit, and measures a year that the ore near it could give for as
    /// long as anybody reckons ahead.
    pub(super) each: f64,
    pub(super) could: f64,
}

/// Every outcrop of a good in the old country with the way that wins it for least.
pub(super) fn pits_of(look: &Look, good: GoodId, shows: &[Outcrop], old: &Workings, dug_at: &std::collections::BTreeMap<(BedId, Spot), f64>) -> Vec<Pit> {
    let facts = look.facts;
    let tonne = tonnes(look, good);
    let one = |s: &Outcrop| {
        let town = TownId::new(s.town);
        let ore = look.land.beds[s.bed].bed.ore;
        let lode = dug_at.get(&(s.bed, s.at)).and_then(|t| after_years(look, old, s.bed, s.at, *t)).unwrap_or(s.lode);
        let s = &Outcrop { lode, ..*s };
        let ways = facts.find.made_by[good].iter().filter(|r| facts.recipes[**r].digs == Some(ore) && suits(&facts.recipes[**r], s.lode.depth_m as f64, s.lode.grade as f64));
        let mut ways: Vec<(f64, RecipeId, BuildId, cost::RunCost)> = ways
            .filter_map(|r| {
                let recipe = &facts.recipes[*r];
                if !known(look, town, &recipe.knows) { return None; }
                // Nor from deeper than the ropes of the year reach.
                let build = plant_of(look, *r).filter(|b| known(look, town, &facts.builds[*b].knows) && s.lode.depth_m as f64 <= cost::winds_to(look, town, *b))?;
                let size = 1.0f64.clamp(facts.builds[build].sizes[0], facts.builds[build].sizes[1].max(facts.builds[build].sizes[0]));
                let ask = cost::RunAsk { recipe: *r, town, runs_a_year: 0.0, size, skill: None, but: &[], patience: look.given(&WAITING), river_kw: 0.0, ground: None, only_run: false, has: &[], lacks: &[] };
                let run = cost::run(look, &ask)?;
                run.each.is_finite().then_some((run.each, *r, build, run))
            })
            .collect();
        ways.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        // Every pit is dug in one way, the old or the new.
        let ideas = |w: &(f64, RecipeId, BuildId, cost::RunCost)| ideas_of(look, w.1, Some(w.2));
        let plain = ways.iter().find(|w| ideas(w).is_empty()).map(|w| w.0);
        let luck = look.chance.who(look.land.beds[s.bed].bed.key).why("the old way or the new on the first day").unit();
        let (each, recipe, build, run) = ways.into_iter().find(|w| luck < gone_over(look, town, &ideas(w), plain, w.0) || ideas(w).is_empty())?;
        let could = ore_near(look, &s.lode) / look.given(&HORIZON) / tonne;
        Some(Pit { at: *s, recipe, build, takes: run.takes, hours: run.hands, each, could })
    };
    shows.iter().filter(|s| facts.ores[look.land.beds[s.bed].bed.ore].good == good).filter_map(one).collect()
}

/// The beds that some pits draw on, and measures a year that each could give for as long as anybody reckons ahead: the spots of one bed draw on the same ore.
pub(super) fn beds_of(look: &Look, pits: &[Pit], tonne: f64) -> Vec<(BedId, f64)> {
    let mut beds: Vec<(BedId, f64)> = Vec::new();
    for p in pits {
        if beds.iter().all(|b| b.0 != p.at.bed) { beds.push((p.at.bed, look.land.beds[p.at.bed].bed.tonnes.iter().sum::<f64>() / look.given(&HORIZON) / tonne)); }
    }
    beds
}

impl OldYear {
    /// Which ores lie anywhere in the old country where somebody can get at them.
    pub fn ores(&self, look: &Look) -> Vec<bool> {
        let mut out = vec![false; look.facts.ores.len()];
        for s in &self.shows { out[look.land.beds[s.bed].bed.ore.index()] = true; }
        out
    }

    /// What a measure of everything that is dug costs in each town: at the pit from which it comes
    /// there for least, and the cart. So a town far from the coal burns wood, and nobody begins with
    /// a price for it that holds at the pit's mouth only.
    pub fn dug_for(&self, look: &Look, opening: &Opening, carts: &Takes) -> Vec<Vec<(GoodId, f64)>> {
        let facts = look.facts;
        let cart: f64 = carts.goods.iter().map(|(g, n)| n * cost::to_have(look, TownId(0), *g).unwrap_or(0.0)).sum::<f64>() + carts.hours.iter().map(|(k, h)| h * cost::wage(look, TownId(0), *k)).sum::<f64>();
        let pits: Vec<(GoodId, f64, Vec<(Spot, f64)>)> = facts
            .goods
            .ids()
            .map(|g| (g, facts.goods[g].weight_t, pits_of(look, g, &self.shows, &self.old, &self.dug_at).into_iter().map(|p| (p.at.at, p.each)).collect::<Vec<_>>()))
            .filter(|p| !p.2.is_empty())
            .collect();
        let one = |t: &board::FirstTown| pits.iter().map(|(g, weighs, list)| (*g, list.iter().map(|(at, each)| each + at.far(t.at) / 1000.0 * look.given(&WINDS) * weighs * cart).fold(f64::INFINITY, f64::min))).collect();
        opening.towns.iter().map(one).collect()
    }
}

impl Plan<'_> {
    /// From which pits each town has what it lacks: those from which it comes for least, dug and
    /// carted. No pit gives more a year than it could for as long as anybody reckons ahead.
    pub(super) fn dig(&self, good: GoodId, lacks: &[f64], digs: &mut [f64]) {
        let pits = &self.pits[good.index()];
        let tonne = tonnes(self.look, good);
        let cart = tonne_km(self.look, self.asks) * self.look.given(&WINDS) * tonne / 1000.0;
        let mut left: Vec<f64> = pits.iter().map(|p| p.could).collect();
        let mut beds = beds_of(self.look, pits, tonne);
        // By what is made elsewhere for the same want, a dear pit is not dug at all.
        for (t, lack) in lacks.iter().enumerate().filter(|l| *l.1 > 0.0) {
            let comes = |k: usize| pits[k].each + pits[k].at.at.far(self.at[t]) * cart;
            let mut order: Vec<usize> = (0..pits.len()).collect();
            order.sort_by(|a, b| comes(*a).total_cmp(&comes(*b)).then(a.cmp(b)));
            let mut open = *lack;
            for k in order {
                if open <= 0.0 { break; }
                let Some(bed) = beds.iter_mut().find(|b| b.0 == pits[k].at.bed) else { continue };
                let takes = open.min(left[k]).min(bed.1);
                digs[k] += takes;
                left[k] -= takes;
                bed.1 -= takes;
                open -= takes;
            }
        }
    }
}
