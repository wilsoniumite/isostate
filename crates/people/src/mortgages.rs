//! A family that is short borrows on its field (design page 11).
//!
//! What it cannot do without it has first at the shop, on the slate until the harvest (`trust`). A baker lets that run for some
//! months and for a neighbour's worth of bread. Beyond that a family that has ground of its own has something that a lender
//! takes: it asks for what it will want until its corn is in, and pays when it has sold some. That is how most
//! smallholders came through a bad spring, and how a second bad year made labourers of them. It is paid in one sum when some of the corn is sold
//! (`world`, market_day.rs). Whoever cannot is given time, and if that goes by as well whoever lent has as much of the
//! field as the debt comes to (`banks`, fail.rs, `Call::GroundTaken`), and they work it on as his tenants (`fields`).
//!
//! Whoever still has something in his purse does not go to a lender, and nobody has two such loans at once. Whoever has a house of his
//! own in a street borrows on that ([`crate::roofs::borrow_on_them`]).

use crate::given::*;
use crate::group::{Group, WAGES};
use crate::town::{Ctx, Town};
use base::*;
use board::{LivesOn, Tray};
use books::{Pledge, Terms};
use facts::{LoanKind, Ware};
use market::Bid;

/// On the day on which loans meet in a town.
pub(crate) fn on_a_field(ctx: &Ctx, town: &Town, groups: &[Group], tray: &mut Tray) {
    let ware = ctx.look.facts.ware(Ware::Loan(LoanKind::Safe));
    if !ctx.look.meets(town.id, ware) || town.shelf.bare <= 0.0 { return; }
    // Any piece of the country names the town in whose book the field stands. What is his the lender reads for himself.
    let Some(tract) = ctx.look.board.towns.get(town.id).and_then(|l| ctx.look.land.tract_at(l.middle)) else { return };
    for g in groups.iter().filter(|g| g.kind.lives != LivesOn::Study) {
        let (Some(purse), Some(h)) = (g.purse, ctx.look.board.holds(g.id)) else { continue };
        if h.owned <= 0.0 || g.roofs.street[1] >= 1.0 { continue; }
        // Until there is new corn, or for half a year where nobody can say when that is.
        let left = if h.reaps == u16::MAX { 0.5 } else { (h.reaps as i32 - ctx.day.of_year() as i32).rem_euclid(calendar::DAYS_IN_YEAR) as f64 / calendar::DAYS_IN_YEAR as f64 };
        let needs = town.shelf.bare * crate::purse::mouths(g) * left;
        // What lies in the loft and in the purse, and the wages of those of them who go out to work. What the field brings comes
        // when it is reaped.
        let has = needs * (g.own.food as f64).min(1.0) + g.last_coin.to_f64().max(0.0) + (g.income[WAGES].max(0.0) as f64 * left);
        let lacks = needs - has;
        // As long as there is something in the purse nobody goes to a lender.
        let thin = g.hungry_months > 0.0 || g.poor || g.last_coin.to_f64() < town.shelf.bare * crate::purse::mouths(g) * ctx.given(&PURSE_YEARS);
        if !thin || lacks < ctx.given(&cost::LEAST_LOAN) { continue; }
        let owes = ctx.look.books.owes(g.party()).into_iter().any(|d| matches!(ctx.look.books.deal(d).terms, Terms::Loan { .. }));
        if owes { continue; }
        // The hungry do not haggle, and what they cannot have at a neighbour's price they take at another's.
        let step = |times: f64, share: f64| (Price::from_f64(g.temper.patience().max(0.01) * times), Amount::from_f64(lacks * share));
        tray.bid(town.id, ware, Bid {
            who: g.party(),
            purse,
            store: None,
            steps: [step(2.0, 0.5), step(1.5, 0.3), step(1.0, 0.2), (Price::default(), Amount::NONE)],
            spend: Coin::from_f64(lacks),
            // Until some weeks after the corn is in, when it is threshed and sold.
            days: ((left * calendar::DAYS_IN_YEAR as f64) as i32 + ctx.given(&THRESHES_DAYS) as i32).max(90),
            pledge: Some(Pledge::Ground(tract)),
        });
    }
}
