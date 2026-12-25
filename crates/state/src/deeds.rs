//! The register of a town: whoever buys farmland, or the house he lives in, has it written in his name, and whoever knows the
//! law writes it.
//!
//! The buyer pays a part of the price for it to the council that keeps the register, on the day of the sale, and the
//! council has the hours of notaries for it, week by week, from whoever keeps chambers in the town (`law_accounts`). That
//! coin is not the council's own: no constable is hired with it. So chambers live by sales of land and houses as well as by the
//! papers of firms, and a town without a council, or without anybody who has studied the law, has no register.

use crate::{State, given::*, slips::NO_ANSWER};
use base::*;
use board::{Call, Done, Look, Tray};
use books::{BookAct, Why};
use market::Bid;

/// What notaries sell. Design page 7 names it.
pub(crate) const LAW: &str = "law_accounts";

fn ware(look: &Look) -> Option<WareId> { look.facts.good(LAW).map(|g| look.facts.find.good_ware[g]) }

/// What was sold today is entered, and paid for by whoever bought it.
pub(crate) fn hear(s: &mut State, look: &Look, done: &Done, tray: &mut Tray) {
    let Some(ware) = ware(look) else { return };
    for call in &done.calls {
        // Who has bought, the purse he pays from, where the register lies, and the price.
        let (to, from, town, price) = match call {
            Call::GroundSold { to, to_purse, town, coin, .. } => (*to, *to_purse, *town, *coin),
            Call::HouseBought { by, street, row, count } => {
                let Some(town) = look.land.streets.get(*street).map(|s| s.town) else { continue };
                let line = look.board.houses_for_sale.get(town).and_then(|l| l.iter().find(|h| h.street == *street && h.row == *row));
                let (Some(line), Some(purse)) = (line, look.books.purse_at(Party::Group(*by), town)) else { continue };
                (Party::Group(*by), purse, town, Coin::from_f64(line.price as f64 * *count as f64))
            }
            _ => continue,
        };
        let Some(chest) = s.councils.get(town).filter(|c| c.stands).and_then(|c| c.hall.purse) else { continue };
        let fee = price.share(look.given(&DEED_COSTS));
        if fee.is_some() { tray.book(to, NO_ANSWER, BookAct::Pay { from, to: chest, most: fee, why: Why::Bought(ware) }); }
    }
    // What has come in for it lies there until a notary has it.
    for r in done.received.iter().filter(|r| r.why == Why::Bought(ware) && matches!(r.from, Party::Group(_) | Party::Firm(_) | Party::Farms(_))) {
        if let Party::Council(t) = r.to && let Some(c) = s.councils.get_mut(t) { c.hall.held += r.coin.to_f64(); }
    }
}

/// On the day on which chambers are open the council has the deeds written.
pub(crate) fn week(hall: &crate::hall::Hall, look: &Look, tray: &mut Tray) {
    let (Some(town), Some(purse), Some(store), Some(ware)) = (hall.town, hall.purse, hall.store, ware(look)) else { return };
    if hall.held < 0.01 || !look.meets(town, ware) { return; }
    let hour = crate::ware(look, town, ware).and_then(|w| w.price.or(w.slow)).map_or_else(|| look.facts.trade("manager").map_or(0.0, |m| cost::wage(look, town, m)), Price::to_f64);
    if hour <= 0.0 { return; }
    // Within a month or so, and dearer rather than never.
    let spend = Coin::from_f64((hall.held / 4.0).max(hall.held.min(hour)));
    tray.bid(town, ware, Bid { who: hall.who, purse, store: Some(store), steps: market::steps(Price::from_f64(hour), Amount::from_f64(spend.to_f64() / hour), 1.0), spend, days: 0, pledge: None });
}
