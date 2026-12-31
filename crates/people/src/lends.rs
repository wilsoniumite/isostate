//! Coin lent from one neighbour to another, before there is a bank and beside it.
//!
//! In 1750 a widow with two hundred pounds had them out at interest: on a farm, on a row of cottages, on a
//! turnpike. The attorney of the town had found her the borrower and kept the deed (`banks`). It paid
//! her more than nothing, and she could not have it back tomorrow.
//!
//! So a family that has more than it wants for a winter without work goes to him now and then with a part of what
//! is over. What it asks is made of three things:
//!
//! * what savers ask for coin that they can have back on any day, or what a bank here would pay;
//! * what a year's waiting is worth to these people, for the part of all they have that would be out of
//!   reach. The first ten pounds are easily missed. Whoever has everything out asks as much as somebody who
//!   builds a mill;
//! * what it reckons to lose on such loans in a year: what the attorney says, and beside it what it has lost by
//!   them itself ([`crate::placed`]). Whoever saw a borrower fail asks more for some years, or keeps his coin.
//!
//! Where a bank is open most of it goes there, since that is safer and nearer. Whoever has a good deal more than the
//! bank pays for goes to the attorney all the same.

use crate::given::*;
use crate::group::Group;
use crate::placed::sort_of;
use crate::town::{Ctx, Town};
use base::*;
use board::{LivesOn, Tray};
use facts::{LoanKind, Ware};
use market::Ask;

/// On the days on which loans meet in the town.
pub(crate) fn offer(ctx: &Ctx, town: &Town, groups: &[Group], tray: &mut Tray) {
    let look = &ctx.look;
    for kind in Ware::LOANS {
        let ware = look.facts.ware(Ware::Loan(kind));
        if !look.meets(town.id, ware) { continue; }
        let pays = town.bank.and_then(|b| look.board.banks.get(b.0)).map_or(0.0, |b| b.pays as f64);
        // Students have the bread and the fees of the term in their purse.
        for g in groups.iter().filter(|g| g.kind.lives != LivesOn::Study) {
            let Some(purse) = g.purse else { continue };
            // Nobody goes to the attorney every week, and nobody lends on both sorts of paper on one day.
            let luck = ctx.luck(g.key, "goes to the attorney");
            if !luck.happens(ctx.given(&LENDS_OFTEN) * rate::WEEK_IN_YEARS) || luck.why("on what").happens(0.5) != (kind == LoanKind::Safe) { continue; }
            let coin = look.books.coin(purse).to_f64();
            let spare = coin.min(crate::stakes::to_spare(ctx.look.givens, g).coin);
            let some = Coin::from_f64(spare * crate::stakes::into_one(ctx.look.givens, g));
            if some.to_f64() < cost::of_today(&ctx.look, ctx.given(&cost::LEAST_LOAN)) { continue; }
            // Of all they have, what would be out of reach.
            let has = (g.sums.last_coin + g.holds.lent).to_f64().max(1.0);
            let tied = ((g.holds.lent + some).to_f64() / has).clamp(0.0, 1.0);
            // He means what his coin will buy when it comes back, and the bank pays in coin.
            // What a bank gives counts for him less what he fears to lose there.
            let easy = cost::in_coin(look, ctx.given(&cost::SAVERS_ASK) * g.temper.patience() / ctx.given(&cost::WAITING)).max(pays - g.fears(look.givens, look.day, judging::On::Bank));
            let asks = judging::asks(maths::lerp(easy, cost::in_coin(look, g.temper.patience()).max(easy), tied), g.fears(look.givens, look.day, sort_of(kind)));
            tray.ask(town.id, ware, Ask { who: g.party(), purse, store: None, amount: Amount(some.0), least: Price::from_f64(asks), each: Some([Amount::from_f64(cost::of_today(&ctx.look, ctx.given(&cost::LEAST_LOAN))), Amount(some.0)]), what: None });
        }
    }
}
