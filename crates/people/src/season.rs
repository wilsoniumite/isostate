//! Work away from home for some weeks.
//!
//! In one country the corn stands ripe and nobody is there to cut it, and three days' walk away
//! smiths and weavers sit idle. So in every century men took their scythes and went, or their spades,
//! to where somebody was building, and came home with their wages before the winter. Whoever has
//! stood idle for some weeks looks once a week at the towns he can walk to. If one of them lacks
//! hands of his kind, and pays clearly more than his hours bring at home, he stands in its market
//! on the day on which hands are hired there.
//!
//! They stay people of their own town: they eat from its purse, and their wages are carried home every
//! week, coin and corn. A job there ends as jobs for a season do. So this fills a gap of some weeks. A
//! gap that lasts draws people for good ([`crate::moving`]).

use crate::TAG_WORK;
use crate::given::*;
use crate::group::Group;
use crate::town::{Ctx, Town};
use crate::working;
use base::*;
use board::{LivesOn, Tray};
use books::{BookAct, Why};
use market::Ask;
use serde::{Deserialize, Serialize};

/// Where some of a group mean to go for work this week.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Away {
    pub town: TownId,
    pub trade: TradeId,
    /// Hours a day that they have to hire out, and pounds for one of them for which they would go.
    pub hours: f32,
    pub least: f32,
}

/// Hours a day that people of a group are at work in other towns, in its own trade and in others.
pub(crate) fn at_work_away(ctx: &Ctx, g: &Group) -> [f64; 2] {
    let mut sums = [0.0; 2];
    for j in g.holds.jobs.iter().filter(|j| ctx.look.books.get_deal(j.deal).and_then(|d| ctx.look.books.get_purse(d.to_purse)).is_some_and(|p| p.home != g.kind.town)) { sums[(Some(j.trade) != g.kind.trade) as usize] += j.hours as f64; }
    sums
}

/// Once a week: whether to go anywhere, and what those who are away send home.
pub(crate) fn week(ctx: &Ctx, town: &Town, g: &mut Group, tray: &mut Tray) {
    sends_home(ctx, g, tray);
    g.habits.away = looks_out(ctx, town, g);
    // They need a purse there before anybody can pay them, and it can be used from tomorrow.
    if let Some(a) = g.habits.away
        && ctx.look.books.purse_at(g.party(), a.town).is_none()
    {
        tray.book(g.party(), TAG_WORK, BookAct::Open { owner: g.party(), town: a.town });
    }
}

/// Coin is sent home with every rent and wage that lies in a purse elsewhere
/// ([`crate::purse::promises`]). Corn that was a wage is carried.
fn sends_home(ctx: &Ctx, g: &Group, tray: &mut Tray) {
    let Some(home) = g.store else { return };
    for store in ctx.look.books.stores_of(g.party()) {
        if store == home { continue; }
        for &(good, most) in &ctx.look.books.store(store).goods {
            if most.is_some() { tray.book(g.party(), TAG_WORK, BookAct::Move { from: store, to: home, good, most, why: Why::Wages }); }
        }
    }
}

fn looks_out(ctx: &Ctx, town: &Town, g: &Group) -> Option<Away> {
    if matches!(g.kind.lives, LivesOn::Study | LivesOn::Savings | LivesOn::Property | LivesOn::Business) || g.purse.is_none() { return None; }
    // Not for a slack week, and only those who can walk.
    if g.habits.idle_weeks < ctx.given(&IDLE_BEFORE_AWAY) as f32 { return None; }
    let able = (g.sums.able.own + g.sums.able.other) as f64;
    // Some of the men go, and the rest stay with the house and the children.
    let most = (able * ctx.given(&GOES_AWAY) - at_work_away(ctx, g).iter().sum::<f64>()).min(g.idle());
    if most < town.times.day_hours { return None; }
    let gives_up = ctx.given(&WORTH_OF_HOME);
    let free = g.free();
    let mut best: Option<(Away, f64)> = None;
    for (t, hours) in [(g.kind.trade, free[0]), (g.habits.other, free[1] - g.free_hers())] {
        let Some(t) = t.filter(|_| hours as f64 >= town.times.day_hours) else { continue };
        // What an hour of theirs brings at home, on the field or at the bench, or in rest.
        let here = f64::max(working::rest(town.times.rest, g), g.sums.own.hour as f64);
        for h in &town.heard {
            let (id, Some(walks), Some(f)) = (h.town, h.walks.map(f64::from), ctx.heard(town.id, g.kind.lives, h.town)) else { continue };
            let (short, pays) = (f.short.get(t.index()).copied().unwrap_or(0.0), f.hour.get(t.index()).copied().unwrap_or(0.0));
            if !f.alive || short < town.times.day_hours || walks > ctx.given(&WALKS_TO_WORK) { continue; }
            let gain = pays * (1.0 - gives_up) - here;
            if gain <= 0.0 { continue; }
            let worth = gain * short.min(most) / (walks + ctx.given(&HEARD_HOURS));
            if best.is_none_or(|b| worth > b.1) {
                best = Some((Away { town: id, trade: t, hours: most.min(hours as f64) as f32, least: (here / (1.0 - gives_up)).max(pays * (1.0 - ctx.given(&GIVES_WAY))) as f32 }, worth));
            }
        }
    }
    best.map(|b| b.0)
}

/// On the day on which hands are hired where they have gone, they stand there.
pub(crate) fn offer(ctx: &Ctx, groups: &[Group], tray: &mut Tray) {
    for g in groups {
        let Some(a) = g.habits.away else { continue };
        let ware = ctx.kit.trade(a.trade).ware;
        if a.town.index() >= ctx.look.board.towns.len() || !ctx.look.meets(a.town, ware) { continue; }
        let Some(purse) = ctx.look.books.purse_at(g.party(), a.town) else { continue };
        // Some of them may have found work at home since they made up their minds.
        let (amount, least) = (Amount::from_f64((a.hours as f64).min(g.idle())), Price::from_f64(a.least as f64));
        if amount.is_some() && least.0 > 0 { tray.ask(a.town, ware, Ask { who: g.party(), purse, store: None, amount, least, each: None, what: None }); }
    }
}
