//! A scholar in a rich house (design page 13).
//!
//! A landlord of 1770 kept a chaplain who collected plants, a physician who made gases in the stable, or
//! a tutor who corresponded with an academy; a manufacturer of 1900 gave a laboratory. It earned him nothing
//! but good company and a name. So nobody weighs it against what it brings: it is a part of what a
//! purse gives beyond its needs, and what counts is whether that part keeps one. Of a hundred families
//! that are alike on the mean a few can and most cannot, so there are such people long before the usual
//! rich man could pay one, and more of them as fortunes grow.
//!
//! Whoever is kept so has studied, and has been hired like anybody, on the day on which his trade is hired
//! and for a year. He is one of those who study (`knowing::seen`).

use crate::TAG_WORK;
use crate::given::*;
use crate::group::Group;
use crate::town::{Ctx, Town};
use base::*;
use board::{LivesOn, Tray};
use books::BookAct;
use market::Bid;

/// What a rich house here would look for: of the trades for which one studies, the cheapest of those
/// that somebody offers; and where none is to be had, the cheapest that anybody here has work for.
pub(crate) fn scholar(ctx: &Ctx, town: &Town) -> Option<TradeId> {
    let board = ctx.look.board;
    let studied = || ctx.kit.learned.iter().map(|(t, _)| *t);
    let pay = |t: &TradeId| town.trades[t.index()].hour;
    let cheapest = |list: Vec<TradeId>| list.into_iter().filter(|t| pay(t) > 0.0).min_by(|a, b| pay(a).total_cmp(&pay(b)).then(a.cmp(b)));
    let here = |t: &TradeId| board.wares[(town.id, ctx.kit.trade(*t).ware)].offered.is_some() || town.trades[t.index()].hands > 0.0;
    let row = town.id.index() < board.known.rows();
    let work = |t: &TradeId| ctx.kit.learned.iter().find(|l| l.0 == *t).is_some_and(|l| l.1.iter().any(|r| row && ctx.look.facts.recipes[*r].knows.iter().all(|i| board.knows(town.id, *i))));
    cheapest(studied().filter(here).collect()).or_else(|| cheapest(studied().filter(work).collect()))
}

/// Hours a working day of a scholar that a whole group would pay for.
fn wants(ctx: &Ctx, town: &Town, g: &Group, trade: TradeId) -> f64 {
    if !matches!(g.kind.lives, LivesOn::Property | LivesOn::Business) { return 0.0; }
    // It is the house that keeps one, as it keeps servants.
    let homes = g.hearths().max(1e-6);
    let day = town.times.day_hours;
    let one = town.trades[trade.index()].hour * day * cost::WORK_DAYS;
    // How far the part of a usual purse goes towards keeping one. Families of one group differ: where the mean
    // could just pay, half of them can.
    let x = g.net() / homes * ctx.given(&PATRONS_GIVE) / one.max(1e-9);
    let hours = homes * day * (x * x / (1.0 + x * x));
    if hours < ctx.given(&TAKES_ON) * day { 0.0 } else { hours }
}

/// On the day on which such people are hired.
pub(crate) fn hire(ctx: &Ctx, town: &Town, groups: &mut [Group], tray: &mut Tray) {
    let Some(trade) = town.scholar else { return };
    let ware = ctx.kit.trade(trade).ware;
    if !town.shelf.meets_today(ctx, ware) { return; }
    for g in groups.iter_mut() {
        let Some(purse) = g.purse else { continue };
        let kept = |g: &Group| g.holds.servants.iter().filter(|s| Some(s.trade) != ctx.kit.serves).map(|s| s.hours as f64).sum::<f64>();
        let (want, have) = (wants(ctx, town, g, trade), kept(g));
        if want > have * 1.05 + 1.0 {
            let most = g.net() * ctx.given(&PATRONS_GIVE) / (want * cost::WORK_DAYS).max(1e-9);
            let (most, usual) = cost::hiring::names(&ctx.look, town.id, &cost::hiring::Lacks { trade, hours: want - have, worth: most }, cost::hiring::Names::List);
            let spend = Coin::from_f64((g.sums.last_coin.to_f64() / 90.0).min(g.net() / cost::WORK_DAYS * ctx.given(&PATRONS_GIVE)));
            let days = ctx.luck(g.key, "how long a scholar stays").between(0.7, 1.3) * calendar::DAYS_IN_YEAR as f64;
            tray.bid(town.id, ware, Bid { who: g.party(), purse, store: None, steps: market::steps(Price::from_f64(usual), Amount::from_f64(want - have), 1.0).map(|(price, much)| (price.min(Price::from_f64(most)), much)), spend, days: days as i32, pledge: None });
        } else if have > want * 1.2 + 1.0
            && let Some(n) = g.holds.servants.iter().rposition(|s| Some(s.trade) != ctx.kit.serves)
        {
            let s = g.holds.servants.remove(n);
            tray.book(g.party(), TAG_WORK, BookAct::End { deal: s.deal });
        }
    }
}
