//! How the benches stand tonight, as plain figures out of the memory of those who sit there, for whoever asks from outside. Why
//! hands sit idle and who could take up what is made out from them by `iso-run unmade` (`app/alone/benches.rs`).

use crate::People;
use crate::given::*;
use crate::making::{WEEKS_WANTED, evenings, first_lot, hours_of, served, spare_hours};
use crate::shelf::costs_here;
use crate::town::Ctx;
use crate::working::rest;
use base::*;
use board::Look;

/// One bench of a group, in hours a week.
#[derive(Clone, Copy, Debug)]
pub struct AtBench {
    pub town: TownId,
    pub group: GroupId,
    pub makes: GoodId,
    /// The way it goes about it.
    pub recipe: RecipeId,
    /// Hours that are meant for it, those worked of late, and those that would be with all stuff there and nobody tired.
    pub meant: f64,
    pub worked: f64,
    pub would: f64,
    /// The part of the hours that is worth an evening.
    pub evenings: f64,
    /// What stuff it waits for, which part of its work waits for it, pounds that a first week of that takes, if it is to be had at any price, and
    /// pounds that they would lay out for it.
    pub lacks: Option<GoodId>,
    pub held_up: f64,
    pub stuff: Option<f64>,
    pub spends: f64,
    /// Does anybody let them have things on trust?
    pub trusted: bool,
    /// Pounds that an hour of it leaves at today's prices, and those that it has brought in a week of late.
    pub pays: f64,
    pub brings: f64,
}

/// Hours a week that a group has for benches, pounds that one of rest is worth to it, and those that all its benches have brought in a week of late, also the ones
/// that it has given up and at which it only sells what is left.
#[derive(Clone, Copy, Debug)]
pub struct Spare { pub town: TownId, pub group: GroupId, pub hours: f64, pub rest: f64, pub brings: f64 }

/// Work that hands could take up in a town, in hours a week of practised ones: asked for, offered, and asked for in vain; pounds for one of
/// them; and how many of its own each group with hours to spare would need for one of those, if it could do it at all.
#[derive(Clone, Debug)]
pub struct ForHands { pub town: TownId, pub recipe: RecipeId, pub trade: Option<TradeId>, pub an_hour: f64, pub wanted: f64, pub offered: f64, pub in_vain: f64, pub slow: Vec<(GroupId, f64)> }

impl People {
    /// Every bench, and the hours that each group has for them.
    pub fn benches(&self, look: &Look) -> (Vec<AtBench>, Vec<Spare>) {
        let (mut all, mut spare) = (Vec::new(), Vec::new());
        self.seen_by(look, |ctx, town| for g in &town.groups {
            spare.push(Spare { town: town.id, group: g.id, hours: spare_hours(g), rest: rest(town.times.rest, g), brings: g.sums.benches.iter().map(|b| b.brings()).sum() });
            let free = (g.purse.map_or(0.0, |p| ctx.look.books.can_pay(p).to_f64()) - g.holds.bound as f64).max(0.0);
            let spends = free.min(g.holds.turns as f64) + (free - free.min(g.holds.turns as f64)) * 0.5;
            for b in &g.sums.benches {
                let Some(first) = b.steps.first() else { continue };
                let (main, a_run) = first.gives[0];
                let pays = b.pays(ctx, town);
                let evenings = evenings(ctx, town, g, pays);
                let lot = b.meant * evenings * first_lot(ctx, town, main);
                let (pace, stock) = b.outs.iter().find(|o| o.good == main).map_or((0.0, 0.0), |o| (o.pace, o.stock.to_f64()));
                let would = if served(ctx, main) { (pace * 1.25 / a_run * b.run_hours).max(lot) } else { ((pace * (WEEKS_WANTED + 1.0)).max(lot / b.run_hours * a_run) - stock).max(0.0) / a_run * b.run_hours };
                let a_lot = |good: GoodId| b.seats * ctx.given(&FIRST_LOT) / b.run_hours.max(1e-9) * b.needs.iter().find(|n| n.0 == good).map_or(0.0, |n| n.1);
                all.push(AtBench {
                    town: town.id, group: g.id, makes: main, recipe: first.recipe, meant: b.meant, worked: b.hours, would, evenings,
                    lacks: b.lacks, held_up: b.held_up as f64, stuff: b.lacks.and_then(|l| Some(a_lot(l) * costs_here(ctx, town.id, l)?)), spends,
                    trusted: g.holds.trust.a_month.is_some() && g.holds.trust.slate > 0, pays, brings: b.brings(),
                });
            }
        });
        (all, spare)
    }
    pub fn for_hands(&self, look: &Look) -> Vec<ForHands> {
        let mut all = Vec::new();
        self.seen_by(look, |ctx, town| for c in &town.crafts {
            let whole = look.facts.recipes[c.recipe].hours.iter().map(|h| h.hours).sum::<f64>();
            let slow = town.groups.iter().filter(|g| g.idle() > 0.0).filter_map(|g| Some((g.id, hours_of(ctx, g, c.recipe)? / whole))).collect();
            all.push(ForHands { town: town.id, recipe: c.recipe, trade: c.trade, an_hour: c.an_hour, wanted: c.wanted, offered: c.offered, in_vain: c.in_vain, slow });
        });
        all
    }
    fn seen_by(&self, look: &Look, mut of: impl FnMut(&Ctx, &crate::town::Town)) {
        let (kit, ages) = (crate::kit::Kit::new(look.facts, look.givens), crate::town::Ages::new(look.givens));
        let ctx = Ctx::new(*look, &kit, &self.faces, &self.free.found, &ages);
        self.towns.iter().filter(|t| !t.gone).for_each(|t| of(&ctx, t));
    }
}
