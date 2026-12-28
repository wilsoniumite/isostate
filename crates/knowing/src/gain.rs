//! What an idea would bring a town: how many times over it would pay for itself there, by the
//! same sums that everybody buys and builds by, at the prices and wages of the place. Whoever
//! sells it has seen it done where it is done best.
//!
//! Each town and idea has its turn once a year. What nobody anywhere can do yet is asked by nobody.

use crate::{Knowing, given::*, seen::ROUND};
use base::*;
use board::Look;

/// Months in which all ideas are gone over.
const MONTHS: usize = 12;

pub(crate) fn month(k: &mut Knowing, look: &Look, t: TownId) {
    if t.index() >= k.known.rows() || t.index() >= look.board.costs.rows() { return; }
    let month = look.day.0.div_euclid(ROUND).rem_euclid(MONTHS as i32) as usize;
    let mut moved = false;
    for id in look.facts.ideas.ids().filter(|i| (i.index() + t.index()) % MONTHS == month) {
        if k.ideas[id].towns == 0 { continue; }
        let best = (0..k.known.rows()).map(|s| k.skill(TownId::new(s), id)).fold(0.0f32, f32::max) as f64;
        let pays = pays(k, look, t, id, best).map(|p| p as f32);
        let known = &mut k.known[(t, id)];
        moved |= known.pays != pays;
        known.pays = pays;
    }
    if moved { k.fresh[t] = look.day; }
}

/// None where it cannot be said: a cure, something that nobody makes here in any other way, or a
/// thing that rests on another idea which this town has not heard of either.
fn pays(k: &Knowing, look: &Look, t: TownId, id: IdeaId, skill: f64) -> Option<f64> {
    let facts = look.facts;
    let idea = &facts.ideas[id];
    let others = |ideas: &[IdeaId]| ideas.iter().all(|i| *i == id || k.skill(t, *i) > 0.0);

    // Machines that help hands, wherever they work.
    let farmhand = |h: &facts::Helper| !h.does.is_empty();
    let helps = facts.helpers.iter().enumerate().filter(|(_, h)| h.knows.contains(&id) && others(&h.knows)).filter_map(|(n, h)| {
        let a_year = if farmhand(h) { look.given(&FIELD_SEASON) * h.does_hours / h.share.max(1e-6) } else { f64::INFINITY };
        cost::machine_pays(look, t, n, skill, a_year)
    });
    let helps = helps.max_by(f64::total_cmp);

    // Ways of making, by the good on which most would be saved here.
    let of_plants = idea.opens_builds.iter().flat_map(|b| facts.recipes.iter().filter(move |(_, r)| r.plant == Some(*b)).map(|(r, _)| r));
    let mut ways: Vec<RecipeId> = idea.opens_recipes.iter().copied().chain(of_plants).filter(|r| !facts.recipes[*r].makes.is_empty() && !facts.recipes[*r].forbidden).collect();
    ways.sort_unstable();
    ways.dedup();
    let mut nobody_digs = false;
    let mut best: Option<(f64, f64)> = None;
    for r in ways {
        let recipe = &facts.recipes[r];
        let good = recipe.main();
        if recipe.digs.is_some() {
            // Whether it pays depends on how deep the ore lies, and each mine finds that out for
            // itself. A town without any has no use for it.
            let digs = |w: &board::WorksLine| w.town == t && w.lode.is_some() && w.makes.iter().any(|m| facts.recipes[m.recipe].main() == good);
            if look.board.works.rows().iter().any(digs) || look.board.commons.iter().any(|c| c.town == t && look.land.beds.get(c.bed).is_some_and(|b| Some(b.bed.ore) == recipe.digs)) { return None; }
            nobody_digs = true;
            continue;
        }
        let plant = recipe.plant.map_or(&[][..], |b| &facts.builds[b].knows);
        if !others(&recipe.knows) || !others(plant) { continue; }
        let Some(old) = without(look, t, id, good) else { continue };
        let ask = |only_run: bool| cost::RunAsk { recipe: r, town: t, runs_a_year: 0.0, size: 1.0, skill: Some(skill), but: &[], patience: look.given(&cost::WAITING), river_kw: 0.0, ground: None, only_run, has: &[], lacks: &[] };
        let (Some(whole), Some(run)) = (cost::run(look, &ask(false)), cost::run(look, &ask(true))) else { continue };
        let pays = cost::Gain::of(look.givens, old, whole.each, whole.each - run.each, 0.0).pays;
        // Where nobody makes or uses such a thing nobody is there to be told of it.
        let much = k.seen.makes(t, good) / old.max(1e-9);
        if much <= 0.0 { continue; }
        let saved = (old - whole.each) * much;
        if best.is_none_or(|b| saved > b.0) { best = Some((saved, pays)); }
    }
    match (helps, best) {
        (Some(a), Some((_, b))) => Some(a.max(b)),
        (a, b) => a.or(b.map(|b| b.1)).or(nobody_digs.then_some(0.0)),
    }
}

/// What a measure of something costs here by the best way that does without an idea, or what it is
/// sold for if that is less: nobody lays out a furnace to undersell himself.
fn without(look: &Look, t: TownId, id: IdeaId, good: GoodId) -> Option<f64> {
    let facts = look.facts;
    let line = &look.board.costs[(t, good)];
    let has = |r: RecipeId| {
        let r = &facts.recipes[r];
        r.knows.contains(&id) || r.plant.is_some_and(|b| facts.builds[b].knows.contains(&id))
    };
    let sold = look.board.price(t, facts.find.good_ware[good]).map(Price::to_f64).filter(|p| *p > 0.0);
    // Mostly the cheapest way known here does without it, since nobody here knows it.
    let made = match (line.cost, line.recipe) {
        (Some(cost), Some(r)) if !has(r) => Some(cost.to_f64()),
        _ => {
            let known = |ideas: &[IdeaId]| ideas.iter().all(|i| look.board.knows(t, *i));
            let ways = facts.find.made_by[good].iter().filter(|r| {
                let way = &facts.recipes[**r];
                !has(**r) && !way.forbidden && way.main() == good && known(&way.knows) && way.plant.is_none_or(|b| known(&facts.builds[b].knows))
            });
            ways.filter_map(|r| {
                let ask = cost::RunAsk { recipe: *r, town: t, runs_a_year: 0.0, size: 1.0, skill: None, but: &[], patience: look.given(&cost::WAITING), river_kw: 0.0, ground: None, only_run: false, has: &[], lacks: &[] };
                cost::run(look, &ask).map(|c| c.each)
            })
            .min_by(f64::total_cmp)
        }
    };
    match (made, sold) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}
