//! On trust: how a family stands with those who sell to it, for the stuff on its bench and for the bread on its table (design page 11).
//!
//! * **The bench.** The weaver has his yarn from a spinner or a merchant and pays when the cloth is sold. So a bench that has run out of coin does
//!   not have to stand idle beside a full shelf at the tanner's.
//! * **The slate.** When the purse is empty before pay day the baker chalks up what a family that he knows takes home, and so
//!   does whoever sells firewood and shoes. Only for what nobody can do without: nobody has a clock on the slate. Whoever lives by wages pays within the month, and
//!   whoever lives from the land when the corn is in. They are good for part of what they earn by then.
//!
//! What anybody lets them have is asked of `cost::buyer`, one rule for families and for trades; here stands what can be seen of a family. If it cannot
//! pay, nobody lets it have more before it has, and what it had is lost to the shop when the attorney has looked into its cupboards.
//! Families let nobody have goods on trust: what they sell has to buy bread this week.

use crate::given::*;
use crate::group::Group;
use crate::town::Ctx;
use base::*;
use board::{LivesOn, TrustLine, Tray};

/// Once a week, when a family looks into the books.
pub(crate) fn week(ctx: &Ctx, g: &mut Group, tray: &mut Tray) {
    let (Some(purse), Some(store)) = (g.purse, g.store) else { return };
    let look = &ctx.look;
    let (stuff, stock) = crate::making::in_trade(ctx, g, store);
    let slate = pays_in(ctx, g);
    // What comes in until then, and the part of it that shops count on.
    let earns = g.net() * slate as f64 / rate::YEAR * ctx.given(&ON_THE_SLATE);
    let since = if g.holds.trust.since != Day::default() { g.holds.trust.since } else { g.days.since };
    let (line, [owes, _, _, comes]) = cost::stand(look, g.party(), cost::InHand {
        key: g.key,
        since,
        town: g.kind.town,
        coin: look.books.can_pay(purse).to_f64(),
        stock,
        plant: earns,
        a_month: ByMonth::of(stuff) + ByYear::of(g.net()).a_month() * ctx.given(&ON_THE_SLATE),
        keeps: 0.0,
        patience: look.given(&cost::WAITING),
        slate,
    });
    g.holds.trust = TrustLine { lets: Coin::NONE, ..line };
    // What the finished things bring belongs to whoever sold the stuff, from the first day and not only when he comes for it. Whoever
    // took it for his own would have eaten it by then.
    g.holds.bound = (owes - comes).max(0.0) as f32;
    g.holds.turns = crate::making::turns_over(ctx, g, store) as f32;
    for act in cost::pays_late(look, g.party(), look.books.can_pay(purse).to_f64() / 2.0) { tray.book(g.party(), 0, act); }
}

/// In an old country everybody has known everybody since they were grown.
pub(crate) fn since_grown(ctx: &Ctx, g: &Group) -> Day { ctx.look.day - ((g.mean_age(ctx.now) - 18.0).max(0.0) * rate::YEAR) as i32 - 1 }

/// Days until a family has coin again: a month, for whoever is paid by the week and has rent to find; and for whoever lives from the
/// land until most of the corn is threshed. In the weeks before the harvest that is soon, and in October it is a long time.
fn pays_in(ctx: &Ctx, g: &Group) -> i32 {
    const MONTH: i32 = 30;
    if g.kind.lives != LivesOn::Land || g.kind.trade.is_some() { return MONTH; }
    let look = &ctx.look;
    // The month in which most kinds of corn are reaped.
    let mut reaped = [0u8; 12];
    for crop in look.facts.crops.rows().iter().filter(|c| c.waits_years <= 0.0) { reaped[crop.reaped.0 as usize % 12] += 1; }
    let most = (0..12).max_by_key(|m| (reaped[*m], std::cmp::Reverse(*m))).unwrap_or(8);
    let month = (most + if look.land.region.middle.lat < 0.0 { 6 } else { 0 }) % 12;
    // Six weeks after its first day.
    let months = (month + 12 - look.day.date().month.0 as usize) % 12;
    let days = (months as f64 - look.day.through_month()) * rate::MONTH + 45.0;
    (if days < MONTH as f64 { days + rate::YEAR } else { days }) as i32
}

/// What stuff its benches have bought in a usual month, on the evening on which a country is laid out: for whoever writes down whom it owes.
pub(crate) fn trades(ctx: &Ctx, g: &Group, tray: &mut Tray) {
    let (Some(purse), Some(store)) = (g.purse, g.store) else { return };
    let none = (Price::default(), Amount::NONE);
    for (good, a_month) in g.sums.benches.iter().flat_map(|b| b.uses_a_month()) {
        let ware = ctx.look.facts.ware(facts::Ware::Good(good));
        let Some(price) = ctx.look.board.wares[(g.kind.town, ware)].price else { continue };
        let amount = Amount::from_f64(a_month);
        if amount.is_some() { tray.bid(g.kind.town, ware, market::Bid { who: g.party(), purse, store: Some(store), steps: [(price, amount), none, none, none], spend: price.of(amount), days: market::TRUST_FIRST, pledge: None }); }
    }
}
