//! Servants who live in with those who keep them (design page 9).
//!
//! Whoever lives from rents or from a business of his own has servants: they cook, wash, carry water
//! and see to the fires, and what they do is one thing with what somebody could be sent for by the
//! hour. They are hired like anybody, on the day on which their trade is hired, and stay as long. How
//! many a household keeps follows from its house, which has work for so many, and from its purse, of
//! which so large a part goes there. They sleep under its roof, so they look for no room of their own
//! ([`crate::purse::heads`]), and their keep is paid with their wage.

use crate::TAG_WORK;
use crate::given::*;
use crate::group::Group;
use crate::town::{Ctx, Town};
use base::*;
use board::{LivesOn, Look, Tray};
use books::{BookAct, Terms};
use market::Bid;

/// Hours a working day of servants that a house keeps whose household has so many pounds a year and so many
/// rooms.
pub(crate) fn kept(look: &Look, town: TownId, trade: TradeId, lives: LivesOn, pounds: f64, rooms: f64) -> f64 {
    if !matches!(lives, LivesOn::Property | LivesOn::Business) { return 0.0; }
    let day = cost::day_hours(look, town);
    let house = rooms / look.given(&ROOMS_A_SERVANT) * day;
    let purse = pounds * look.given(&SERVANTS_COST) / (cost::wage(look, town, trade) * cost::WORK_DAYS).max(1e-9);
    let hours = house.min(purse);
    if hours < look.given(&TAKES_ON) * day { 0.0 } else { hours }
}

/// Pounds a year that those in its service are paid, a scholar among them ([`crate::patrons`]).
pub(crate) fn cost(g: &Group) -> f64 { g.holds.servants.iter().map(|s| (s.hours * s.wage) as f64).sum::<f64>() * cost::WORK_DAYS }

/// How many a whole group would keep, in hours a working day.
fn wants(ctx: &Ctx, town: &Town, g: &Group) -> f64 {
    let (Some(trade), homes) = (ctx.kit.serves, g.hearths().max(1e-6)) else { return 0.0 };
    kept(&ctx.look, town.id, trade, g.kind.lives, g.net() / homes, g.sums.rooms as f64 / homes) * homes
}

/// Reads in the books who is in its service. Once a week, with its other promises; and what they did
/// in that week is had like service bought by the hour.
pub(crate) fn week(ctx: &Ctx, g: &mut Group) {
    let hours: f64 = g.holds.servants.iter().filter(|s| Some(s.trade) == ctx.kit.serves).map(|s| s.hours as f64).sum::<f64>() * books::WORKING_DAYS as f64;
    if hours <= 0.0 { return; }
    if let Some(h) = ctx.kit.service { crate::enjoy(ctx.kit, g, h as usize, hours * ctx.kit.service_an_hour, 1.0); }
}

/// On the day servants are hired: whoever has too few takes some on, and whoever can no longer keep
/// them lets the last go.
pub(crate) fn hire(ctx: &Ctx, town: &Town, groups: &mut [Group], tray: &mut Tray) {
    let Some(trade) = ctx.kit.serves else { return };
    let ware = ctx.kit.trade(trade).ware;
    if !town.shelf.meets_today(ctx, ware) { return; }
    for g in groups.iter_mut().filter(|g| matches!(g.kind.lives, LivesOn::Property | LivesOn::Business) || !g.holds.servants.is_empty()) {
        let Some(purse) = g.purse else { continue };
        let (want, have) = (wants(ctx, town, g), g.holds.servants.iter().filter(|s| s.trade == trade).map(|s| s.hours as f64).sum::<f64>());
        if want > have * 1.05 + 1.0 {
            // An hour is worth to them what the part of their income that goes there comes to, over the hours for which the house has work.
            let most = g.net() * ctx.given(&SERVANTS_COST) / (want * cost::WORK_DAYS).max(1e-9);
            let (most, usual) = cost::hiring::names(&ctx.look, town.id, &cost::hiring::Lacks { trade, hours: want - have, worth: most }, cost::hiring::Names::List);
            // Not more than can be paid for some months out of what lies in the purse.
            let spend = Coin::from_f64((g.sums.last_coin.to_f64() / 90.0).min(g.net() / cost::WORK_DAYS * ctx.given(&SERVANTS_COST)));
            let days = ctx.luck(g.key, "how long a servant stays").between(0.7, 1.3) * calendar::DAYS_IN_YEAR as f64;
            tray.bid(town.id, ware, Bid { who: g.party(), purse, store: None, steps: market::steps(Price::from_f64(usual), Amount::from_f64(want - have), 1.0).map(|(price, much)| (price.min(Price::from_f64(most)), much)), spend, days: days as i32, pledge: None });
        } else if have > want * 1.2 + 1.0 {
            let mut over = have - want;
            while over > 0.0 && let Some(n) = g.holds.servants.iter().rposition(|s| s.trade == trade) {
                let s = g.holds.servants.remove(n);
                over -= s.hours as f64;
                tray.book(g.party(), TAG_WORK, BookAct::End { deal: s.deal });
            }
        }
    }
}

/// On the evening on which an old country is laid out: as many as the plan gives it.
pub(crate) fn as_ever(ctx: &Ctx, town: TownId, g: &Group, hours: f64, tray: &mut Tray) {
    let (Some(trade), Some(purse), hours) = (ctx.kit.serves, g.purse, Amount::from_f64(hours)) else { return };
    if !hours.is_some() { return; }
    let none = (Price::default(), Amount::NONE);
    let steps = [(Price::from_f64(cost::wage(&ctx.look, town, trade)), hours), none, none, none];
    tray.bid(town, ctx.kit.trade(trade).ware, Bid { who: g.party(), purse, store: None, steps, spend: ctx.look.books.coin(purse), days: calendar::DAYS_IN_YEAR, pledge: None });
}

/// The part of those who work for hire in this group who sleep in the house of whom they serve.
pub(crate) fn live_in(ctx: &Ctx, g: &Group) -> f64 {
    sleeps_there(ctx.look.books, ctx.kit.serves, g)
}

/// The same by the books alone, which know of it before anybody has heard.
pub(crate) fn sleeps_there(books: &books::Books, trade: Option<TradeId>, g: &Group) -> f64 {
    if g.kind.trade.is_none() || g.kind.trade != trade { return 0.0; }
    let hours: f64 = books.is_owed(g.party()).into_iter().map(|d| books.deal(d)).filter(|d| d.ended.is_none() && matches!(d.from, Party::Group(_))).map(|d| if let Terms::Job { hours_a_day, .. } = d.terms { hours_a_day.to_f64() } else { 0.0 }).sum();
    (hours / (g.sums.able.own as f64).max(1e-6)).min(1.0)
}
