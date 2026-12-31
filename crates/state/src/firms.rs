//! Firms with no rival, where the law has the state buy them (design page 12).
//!
//! Whoever sells nearly all there is of something can ask as much as the next best thing
//! costs. The law can leave that alone, have the price set (`works` keeps to it), or have the
//! state buy the firm.
//!
//! The owners get stock for it, as in Britain in 1947: the treasury promises them as much as
//! the firm was worth, with interest, out of taxes. So no coin has to be there on the day, and
//! nobody loses or gains by the sale itself. From then on what the firm hands out comes to
//! the chest, and what it does not earn is missing there. It is run as before.
//!
//! Each firm is looked at once a year on a day of its own, so a new law buys them one by one.
//! A treasury that cannot pay all it has promised buys none, and none whose stock would cost it more in a year than
//! its taxes still could bring. And the law is about those on whom a country depends: a firm of a few hands that alone makes
//! fiddles, or fishing nets, is left to its owner ([`LEAST_HANDS`]).

use crate::{State, build, given::*, laws::InForce, slips::NO_ANSWER, sums::{self, QUARTER}};
use base::*;
use board::{FirmLine, Happening, Look, Thing, Tray, What, WorksState};
use books::{BookAct, Deal, Pledge, Terms};
use facts::{LoanKind, Travels, Ware};

pub(crate) fn today(s: &State, look: &Look, tray: &mut Tray, force: &InForce) {
    if force.rival != 2 || !s.stands || s.able < 1.0 { return; }
    let (Some(chest), Some(seat)) = (s.hall.purse, s.hall.town) else { return };
    // Pounds a year that its taxes could bring beside all that it has promised already.
    let laid = sums::laid(&s.sums, force, &s.wide).map(|l| l.comes(s.hall.comes_in()));
    let mut free = sums::most(look, &laid) - crate::treasury::needs(s, look, force);
    for (id, f) in look.board.firms.iter() {
        if f.gone.is_some() || !look.turn(f.key, calendar::DAYS_IN_YEAR, "whether it has a rival") { continue; }
        let hands: f64 = f.works.iter().filter_map(|w| look.board.works.get(*w)).map(|w| w.hands as f64).sum();
        if hands < look.given(&LEAST_HANDS) || !alone(look, f) { continue; }
        let worth = (f.worth - f.owes).at_least_none().to_f64();
        if build::by_the_year(look, worth) > free { continue; }
        free -= build::by_the_year(look, worth);
        buy(look, tray, chest, seat, id, f);
    }
}

/// Does it make most of something, of all that anybody makes within reach of the same
/// buyers? What goes by pipe or wire, or is used where it is made, has its town for a market.
/// Everything else can be fetched from a rival somewhere in the region.
pub(crate) fn alone(look: &Look, f: &FirmLine) -> bool {
    let at_work = |w: &&WorksId| look.board.works.get(**w).is_some_and(|w| w.site.is_some() && matches!(w.state, WorksState::Running | WorksState::Slack));
    let mut ours: Vec<(GoodId, Option<TownId>, ByMonth<f64>)> = Vec::new();
    for w in f.works.iter().filter(at_work).map(|w| &look.board.works[*w]) {
        for m in w.makes.iter().filter(|m| m.a_month.is_some()) {
            let Some((good, _)) = look.facts.recipes.get(m.recipe).and_then(|r| r.makes.first()).copied() else { continue };
            let here = matches!(look.facts.goods[good].travels, Travels::Pipe | Travels::Wire | Travels::Never).then_some(w.town);
            match ours.iter_mut().find(|o| (o.0, o.1) == (good, here)) {
                Some(o) => o.2 += m.a_month.to_f64(),
                None => ours.push((good, here, m.a_month.to_f64())),
            }
        }
    }
    ours.into_iter().any(|(good, here, much)| {
        let made = |t: TownId| crate::ware(look, t, look.facts.find.good_ware[good]).map_or(ByMonth::NONE, |w| w.made.to_f64());
        let all = match here {
            Some(town) => made(town),
            None => look.board.towns_alive().map(|(t, _)| made(t)).sum(),
        };
        much > look.given(&ALONE) * all.max(much)
    })
}

/// Stock for the shares of everybody who owns a part of it.
fn buy(look: &Look, tray: &mut Tray, chest: PurseId, seat: TownId, id: FirmId, f: &FirmLine) {
    let firm = Party::Firm(id);
    let owners = look.books.owners(firm);
    let whole: u32 = owners.iter().map(|o| o.3).sum();
    let parts: u32 = owners.iter().filter(|o| o.1 != Party::State).map(|o| o.3).sum();
    let Some(till) = look.books.purses_of(firm).first().copied().filter(|_| parts > 0) else { return };
    // What is left of it when its debts are paid. Those it keeps.
    let worth = (f.worth - f.owes).at_least_none().to_f64();
    let safe = crate::ware(look, seat, look.facts.ware(Ware::Loan(LoanKind::Safe))).and_then(|w| w.price.or(w.slow));
    let rate = safe.unwrap_or(Price::from_f64(look.given(&cost::PUBLIC_WAITS)));
    let rate = cost::interest_most(look).map_or(rate, |most| rate.min(Price::from_f64(most)));
    let days = (look.given(&PAYS_BACK) * calendar::DAYS_IN_YEAR as f64) as i32;
    let key = f.key.and(look.day.0 as i64 as u64);
    let paper = |n: u64, [from, to]: [(Party, PurseId); 2], terms: Terms, until: Option<Day>| Deal {
        key: key.and(n),
        from: from.0,
        from_purse: from.1,
        to: to.0,
        to_purse: to.1,
        terms,
        since: look.day,
        until,
        every: QUARTER,
        behind: Coin::NONE,
        missed: 0,
        ended: None,
    };
    let mut paid = Coin::NONE;
    for (n, (share, who, into, part)) in owners.into_iter().filter(|o| o.1 != Party::State).enumerate() {
        let stock = Coin::from_f64(worth * part as f64 / whole as f64);
        if stock.is_some() {
            let terms = Terms::Loan { kind: LoanKind::Safe, lent: stock, owed: stock, rate, days, against: Pledge::Taxes };
            let promise = paper(n as u64 + 1, [(Party::State, chest), (who, into)], terms, Some(look.day + days));
            tray.book(Party::State, NO_ANSWER, BookAct::Agree(promise));
        }
        tray.book(Party::State, NO_ANSWER, BookAct::End { deal: share });
        paid += stock;
    }
    let shares = paper(0, [(firm, till), (Party::State, chest)], Terms::Owned { of: firm, parts }, None);
    tray.book(Party::State, NO_ANSWER, BookAct::Agree(shares));
    tray.tell(Happening {
        day: look.day,
        what: What::WorksSold,
        of: vec![Thing::Firm(id), Thing::Town(f.home)],
        at: look.board.towns.get(f.home).map(|t| t.middle),
        said: Said::new("state.buys").with(Arg::Firm(id)).with(Arg::Coin(paid)),
        because: Some(Said::new("state.because.no_rival")),
        weight: 2.0,
    });
}
