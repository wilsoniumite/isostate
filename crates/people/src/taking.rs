//! Homes and what is new to them (design page 13; `comparison/reading/ideas.md`).
//!
//! It was half a lifetime from the first refrigerator to the one in the last kitchen, though a clerk
//! could have had one after ten years. So homes that would like to have a thing that has only just
//! been thought of do not all buy it within two years, as they would a chair. They come round to it as
//! they see it at their neighbours', slowly at first and then faster, by the rule that works and
//! farms go by (`cost::takes_to_it`). What it costs them and what it gives stands where it always
//! stood, in [`crate::shelf`].
//!
//! Hands at home are counted too. A family at the wheel could not keep a mule busy for an hour a
//! day. They are most of those who do not use it, and the page of an idea should say so.

use crate::group::Group;
use crate::kit::Kit;
use crate::town::{Ctx, Town};
use base::*;
use board::{UseLine, Users, WhyNot};
use facts::Catalogue;

/// What a thing for the home is there by: the oldest idea without which nobody could make it. None
/// for what has been made for ever.
pub(crate) fn new_by(all: &Catalogue, good: GoodId) -> Option<IdeaId> {
    let ways = all.find.made_by.get(good)?.iter().map(|r| &all.recipes[*r]).filter(|r| r.main() == good && !r.forbidden);
    let mut first: Option<IdeaId> = None;
    for r in ways {
        let ideas: Vec<IdeaId> = r.knows.iter().chain(r.plant.iter().flat_map(|b| &all.builds[*b].knows)).copied().collect();
        let newest = cost::newest(all, &ideas)?;
        if first.is_none_or(|f| (all.ideas[newest].year, newest) < (all.ideas[f].year, f)) { first = Some(newest); }
    }
    first
}

/// Of the homes that would like to have a thing and do not, the share that comes round to it in
/// so many years. None for what is not new, and for what hangs on a wire or a pipe: that comes as
/// the wire comes (`JOINS_YEARS`), and whoever laid it reckoned with that (TREATIES.md, 63).
pub(crate) fn comes_round(ctx: &Ctx, town: TownId, h: usize, years: f64) -> Option<f64> {
    let board = ctx.look.board;
    let k = &ctx.kit.goods[h];
    let idea = k.new.filter(|_| k.gates.is_empty() && k.uses.is_empty() && town.index() < board.known.rows())?;
    let pace = cost::usual_pace(&ctx.look, Some(town), &ctx.look.facts.ideas[idea].branch);
    Some(cost::takes_to_it(ctx.look.givens, pace, board.known[(town, idea)].seen as f64, years))
}

/// Who has what is new, for the board: homes by what stands in them, and hands at home by what they
/// make.
pub(crate) fn lines(ctx: &Ctx, town: &Town, groups: &[Group]) -> Vec<UseLine> {
    let (facts, board, kit): (&Catalogue, _, &Kit) = (ctx.look.facts, ctx.look.board, ctx.kit);
    if town.id.index() >= board.known.rows() { return Vec::new(); }
    let mut out: Vec<UseLine> = Vec::new();
    let mut enter = |idea: IdeaId, many: f64, share: f64, why: WhyNot| {
        if many <= 0.0 { return; }
        let n = out.iter().position(|l| l.idea == idea).unwrap_or_else(|| {
            out.push(UseLine::new(idea, Users::Homes));
            out.len() - 1
        });
        // A house counts as one of the hands that work elsewhere: whoever keeps it.
        out[n].enter(0, many, many, share, why);
    };
    for (h, k) in kit.goods.iter().enumerate().filter(|(_, k)| k.lasts > 0.0) {
        let Some(idea) = k.new.filter(|i| board.knows(town.id, *i)) else { continue };
        let steps = town.shelf.steps(ctx, town.id, h);
        let on_sale = town.shelf.offers[h].sure > 0.0;
        for g in groups {
            let homes = g.hearths();
            let has = g.store.map_or(0.0, |s| ctx.look.books.has(s, k.good).to_f64()).min(homes);
            // How many would have one at what it costs now.
            let would = match (&steps, town.shelf.main(kit, h)) {
                (Some(s), Some(main)) if s.serves => town.shelf.a_year(kit, g, main, &s.at[2], g.open_for(&k.gates), g.sums.wants[main.0].ln_dear()).0.min(homes),
                _ => 0.0,
            }
            .max(has);
            // While nobody sells it nobody can say what they would do.
            if !on_sale && has <= 0.0 { continue; }
            enter(idea, would, has / would.max(1e-9), WhyNot::NotThought);
            enter(idea, homes - would, 0.0, if on_sale { WhyNot::TooDear } else { WhyNot::Waits });
        }
    }
    // Whom a cure has reached goes by the good it comes in.
    for (n, h) in kit.heals.iter().enumerate() {
        let name = &facts.goods[kit.goods[*h as usize].good].name;
        let why = if town.shelf.offers[*h as usize].sure > 0.0 { WhyNot::TooDear } else { WhyNot::Waits };
        let comes_in_it = |i: &facts::Idea| i.effects.iter().any(|e| e.of.as_ref() == Some(name) && cost::comes_in_a_good(facts, i, e));
        for (idea, _) in facts.ideas.iter().filter(|(id, i)| board.knows(town.id, *id) && comes_in_it(i)) {
            for g in groups { enter(idea, g.hearths(), crate::cures::reach(ctx, g, n), why); }
        }
    }
    // Couples who plan their family, of all couples ([`crate::couples`]).
    for idea in kit.plans.iter().filter(|i| board.knows(town.id, **i)) {
        for g in groups { enter(*idea, g.wed() as f64, g.means.plans as f64, WhyNot::NotThought); }
    }
    // Whoever makes at home what a works makes by something new.
    for (bench, step) in groups.iter().flat_map(|g| &g.sums.benches).filter_map(|b| Some((b, b.steps.first()?))) {
        let hands = bench.hours / (books::WORKING_DAYS as f64 * cost::day_hours(&ctx.look, town.id));
        let own = &facts.recipes[step.recipe];
        let mut ideas: Vec<IdeaId> = Vec::new();
        let ways = || facts.find.made_by[own.main()].iter().map(|r| &facts.recipes[*r]).filter(|r| r.main() == own.main() && r.digs == own.digs && !r.forbidden);
        let of = |r: &facts::Recipe| -> Vec<IdeaId> { r.knows.iter().chain(r.plant.iter().flat_map(|b| &facts.builds[*b].knows)).copied().collect() };
        for r in ways() {
            let of = of(r);
            if of.iter().all(|i| board.knows(town.id, *i)) { ideas.extend(of); }
        }
        ideas.sort_unstable();
        ideas.dedup();
        // Whoever makes seed drills has not taken to sowing with one: where a thing cannot be made
        // without an idea its makers say nothing about who goes by it.
        ideas.retain(|i| ways().any(|r| !of(r).contains(i)));
        for i in ideas { enter(i, hands, if own.knows.contains(&i) { 1.0 } else { 0.0 }, WhyNot::TooDear); }
    }
    out
}
