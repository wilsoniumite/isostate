//! On trust: how whoever works at a bench of his own stands with those who sell him stuff (design page 11).
//!
//! The weaver has his yarn from a spinner or a merchant and pays when the cloth is sold. So a bench that has run out of coin does
//! not have to stand idle beside a full shelf at the tanner's. What anybody lets him have is asked of `cost::buyer`; here
//! stands only what they can see of him. Families let nobody have goods on trust: what they sell has to buy bread this week.

use crate::group::Group;
use crate::town::Ctx;
use base::*;
use board::{TrustLine, Tray};

/// Once a week, when a family looks into the books.
pub(crate) fn week(ctx: &Ctx, g: &mut Group, tray: &mut Tray) {
    let (Some(b), Some(purse), Some(store)) = (&g.bench, g.purse, g.store) else {
        (g.trust, g.bound) = (TrustLine::default(), 0.0);
        return;
    };
    let look = &ctx.look;
    let (a_month, stock) = b.in_trade(ctx, g.kind.town, store);
    let (line, [owes, _, _, comes]) = cost::stand(look, g.party(), cost::InHand {
        key: g.key,
        // A shop goes from father to son, and is known for as long as the family is.
        town: g.kind.town,
        since: if g.trust.since == Day::default() { b.since.min(look.day) } else { g.trust.since },
        coin: look.books.can_pay(purse).to_f64(),
        stock,
        plant: 0.0,
        a_month,
        keeps: 0.0,
        patience: look.given(&cost::WAITING),
    });
    g.trust = TrustLine { lets: Coin::NONE, ..line };
    // What the finished things bring belongs to whoever sold the stuff, from the first day and not only when he comes for it. Whoever
    // took it for his own would have eaten it by then.
    g.bound = (owes - comes).max(0.0) as f32;
    for act in cost::pays_late(look, g.party(), look.books.can_pay(purse).to_f64() / 2.0) { tray.book(g.party(), 0, act); }
}

/// What stuff a bench has bought in a usual month, on the evening on which a country is laid out: for whoever writes down whom it owes.
pub(crate) fn trades(ctx: &Ctx, g: &Group, tray: &mut Tray) {
    let (Some(b), Some(purse), Some(store)) = (&g.bench, g.purse, g.store) else { return };
    let none = (Price::default(), Amount::NONE);
    for (good, a_month) in b.uses_a_month() {
        let ware = ctx.look.facts.ware(facts::Ware::Good(good));
        let Some(price) = ctx.look.board.wares[(g.kind.town, ware)].price else { continue };
        let amount = Amount::from_f64(a_month);
        if amount.is_some() { tray.bid(g.kind.town, ware, market::Bid { who: g.party(), purse, store: Some(store), steps: [(price, amount), none, none, none], spend: price.of(amount), days: market::TRUST_FIRST, pledge: None }); }
    }
}
