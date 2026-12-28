//! What a family puts by before it spoils: plums on straw in the sun, cider in the cask, syrup out of beets, strips of meat in the
//! chimney (design pages 5 and 9).
//!
//! A field gives all at once and a goat is not eaten in a day. What lies there beyond what the table takes before it goes bad is sold,
//! if anybody buys it, and what nobody buys rotted in the larder. Now whoever sits idle of an evening asks himself what it would be
//! worth dried, pressed or salted, less the salt, the fire and the hours, and does it where that is more than what will be left of it
//! by the day on which he would come to eat it.
//!
//! No rule names a fruit. It is whatever comes off the land and is bad before the next harvest, if it can be made up at home into food that
//! keeps, by the recipes that anybody may work at ([`ways`]). Milk is churned before it comes into the house (`fields::dairy`), and whoever makes such things to
//! sell them has a bench for it ([`crate::making`]).

use crate::given::*;
use crate::group::Group;
use crate::shelf::{costs_here, price_of};
use crate::town::{Ctx, Town};
use crate::working::rest;
use base::*;
use board::Tray;
use books::{BookAct, Why};

/// The recipes by which something that comes off the land and is bad within the year becomes food that keeps, and what each is made of. Only food: with
/// all that lasts longer when it is worked up whole towns would burn their firewood to charcoal of an evening.
pub(crate) fn ways(all: &facts::Catalogue, givens: &Givens, crafts: &[RecipeId], grown: &[bool]) -> Vec<(RecipeId, GoodId)> {
    crafts.iter().filter_map(|id| {
        let r = &all.recipes[*id];
        let weight = |t: &(GoodId, f64)| all.goods[t.0].weight_t * t.1;
        let main = r.takes.iter().max_by(|a, b| weight(a).total_cmp(&weight(b)).then(b.0.cmp(&a.0)))?.0;
        let (from, to) = (&all.goods[main], &all.goods[r.makes.first()?.0]);
        let bad = maths::exp(-from.spoils_a_day * calendar::DAYS_IN_YEAR as f64) < 0.5;
        let eaten = to.serves.iter().any(|s| Some(s.0) == all.want("food") && s.1 > 0.0);
        (grown[main.index()] && from.travels != facts::Travels::OnFoot && bad && eaten && from.spoils_a_day > to.spoils_a_day * givens.get(&KEEPS_LONGER)).then_some((*id, main))
    }).collect()
}

/// Once a week, with the hours that nobody has a use for.
pub(crate) fn week(ctx: &Ctx, town: &Town, g: &Group, tray: &mut Tray) {
    let Some(store) = g.store else { return };
    let mut hours = g.idle() * books::WORKING_DAYS as f64;
    if hours <= 1.0 { return; }
    let (all, books) = (ctx.look.facts, ctx.look.books);
    let hour = rest(town.times.rest, g).max(0.0);
    let filling = ctx.kit.food.map_or(0.0, |f| town.shelf.aisles[f].least);
    // Pounds that a measure is worth in the house: what it is sold for, or what else would have to be bought to fill them as well.
    let worth = |good: GoodId| {
        let fills = all.goods[good].serves.iter().find(|s| Some(s.0.index()) == ctx.kit.food).map_or(0.0, |s| s.1 * filling);
        price_of(ctx, town.id, good).unwrap_or(0.0).max(fills)
    };
    // Salt and wood that have gone into something else this week.
    let mut gone: Vec<(GoodId, f64)> = Vec::new();
    for (n, &(_, main)) in ctx.kit.puts_by.iter().enumerate() {
        // Each thing once a week, first in the way that leaves most, and then in the others: nobody drinks as much cider as he has plums.
        if ctx.kit.puts_by[..n].iter().any(|w| w.1 == main) { continue; }
        let has = books.has(store, main).to_f64();
        let mut spare = has - g.benched(main, has);
        if spare <= 1e-6 { continue; }
        let mut ways: Vec<Way> = ctx.kit.puts_by.iter().filter(|w| w.1 == main).filter_map(|w| {
            let r = &all.recipes[w.0];
            let (takes, left) = takes(ctx, books, store, w.0);
            let run = crate::making::hours_of(ctx, g, w.0).filter(|h| *h > 0.0)?;
            let per = r.takes.iter().find(|t| t.0 == main).map(|t| t.1).filter(|x| *x > 0.0)?;
            let stuff: f64 = takes.iter().filter(|t| t.0 != main).map(|(good, much)| much * costs_here(ctx, town.id, *good).unwrap_or(0.0)).sum();
            let kept = left * r.makes.iter().map(|(good, much)| much * worth(*good)).sum::<f64>() - stuff - run * hour;
            (kept > 0.0).then_some(Way { id: w.0, takes, left, run, per, kept })
        }).collect();
        ways.sort_by(|a, b| (b.kept / b.per).total_cmp(&(a.kept / a.per)).then(a.id.cmp(&b.id)));
        for way in ways {
            let makes = &all.recipes[way.id].makes;
            // As long as fresh is worth more than kept it lies there, and what the table takes until then is not touched.
            let (fresh, spoils) = (way.per * worth(main), all.goods[main].spoils_a_day.max(1e-6));
            let days = (maths::ln((fresh / way.kept).max(1.0)) / spoils).max(1.0);
            let eats = all.goods[main].serves.iter().find(|s| Some(s.0.index()) == ctx.kit.food).and_then(|s| Some(g.sums.wants[ctx.kit.food?].plan as f64 / 365.0 * ctx.given(&OF_ONE_THING) / s.1)).unwrap_or(0.0);
            // Nor does anybody dry more than the house will use in a year.
            let room = ctx.kit.place(makes[0].0).and_then(|h| town.shelf.main(ctx.kit, h).map(|(w, gives)| {
                let like = if Some(w) == ctx.kit.food { ctx.given(&OF_ONE_THING) } else { 1.0 };
                g.sums.wants[w].plan as f64 * like / gives.max(1e-12) - books.has(store, makes[0].0).to_f64()
            })).unwrap_or(0.0);
            let runs = ((spare - eats * days) / way.per).min(hours / way.run).min(lies(books, store, &way.takes, &gone)).min(room / makes[0].1);
            if runs <= 1e-9 { continue; }
            (hours, spare) = (hours - runs * way.run, spare - runs * way.per);
            gone.extend(way.takes.iter().map(|(good, much)| (*good, much * runs)));
            let times = |list: &[(GoodId, f64)], runs: f64| list.iter().map(|&(g, n)| (g, Amount::from_f64(n * runs))).filter(|x| x.1.is_some()).collect::<Vec<_>>();
            let (uses, gives) = (times(&way.takes, runs), times(makes, runs * way.left));
            if uses.is_empty() || gives.is_empty() { continue; }
            tray.book(g.party(), 0, BookAct::Run { store, takes: uses, gives, why: Why::Made, rest: books::Rest::Usual });
        }
    }
}

/// One way of putting something by: what a run takes and how much of what it makes does not go bad after all, hours and measures of the thing itself for a run,
/// and pounds that one leaves.
struct Way { id: RecipeId, takes: Vec<(GoodId, f64)>, left: f64, run: f64, per: f64, kept: f64 }

/// What a run takes, with the wood for the fire that lies in the house, and without the pinch of salt that does not; and what is left then of what it makes.
fn takes(ctx: &Ctx, books: &books::Books, store: StoreId, id: RecipeId) -> (Vec<(GoodId, f64)>, f64) {
    let r = &ctx.look.facts.recipes[id];
    let weight = |t: &(GoodId, f64)| ctx.look.facts.goods[t.0].weight_t * t.1;
    let whole: f64 = r.takes.iter().map(weight).sum();
    let mut takes: Vec<(GoodId, f64)> = r.takes.iter().copied().filter(|t| books.has(store, t.0).is_some() || weight(t) >= ctx.given(&A_PINCH) * whole).collect();
    let left = if takes.len() < r.takes.len() { ctx.given(&UNSALTED) } else { 1.0 };
    if r.heat_mj > 0.0 {
        let burns = |f: &GoodId| ctx.look.facts.goods[*f].burns.as_ref().map(|b| (*f, r.heat_mj / b.mj.max(1e-9)));
        let there = |f: &(GoodId, f64)| books.has(store, f.0).to_f64() / f.1;
        if let Some(f) = r.fuels.iter().filter_map(burns).max_by(|a, b| there(a).total_cmp(&there(b)).then(b.0.cmp(&a.0))) {
            match takes.iter_mut().find(|t| t.0 == f.0) { Some(t) => t.1 += f.1, None => takes.push(f) }
        }
    }
    takes.sort_by_key(|t| t.0);
    (takes, left)
}

/// Runs for which everything is in the house, when so much of it has gone into something else already.
fn lies(books: &books::Books, store: StoreId, takes: &[(GoodId, f64)], gone: &[(GoodId, f64)]) -> f64 {
    let has = |good: GoodId| books.has(store, good).to_f64() * 0.98 - gone.iter().filter(|x| x.0 == good).map(|x| x.1).sum::<f64>();
    takes.iter().filter(|t| t.1 > 0.0).map(|(good, much)| has(*good).max(0.0) / much).fold(f64::INFINITY, f64::min)
}
