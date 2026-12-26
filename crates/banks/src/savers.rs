//! Who brings coin to a bank, beside families, who think of it at home (`people/purse.rs`). Shops, works, firms, merchants, farms, building sites, menders,
//! companies, councils and the state do it by the same rule (`cost::saving`): what has lain in a purse for some months and never went out
//! nobody there had a use for, and it goes to the bank of the town, if they trust it. It comes back by itself on the day on which they need it.
//!
//! So no kind of purse has to be thought of by whoever builds a new one, and none can hold coin for long that somebody else could use, where there is a bank. What the bank does with
//! it is its own matter (`lend`): it lends to whoever can pay it back, and to nobody so that coin goes round.
//!
//! They fear for it as much as people of their town do, whose coin it is in the end.

use crate::given;
use base::*;
use board::{Look, Tray};
use books::Terms;
use cost::saving::{self, Saver};

/// Each purse is looked at once a week, on a weekday of its own.
const WEEK: i32 = 7;

pub(crate) fn come(look: &Look, tray: &mut Tray) {
    let mut at: Vec<Option<((BankId, PurseId), f64, f64)>> = vec![None; look.board.towns.len()];
    let mut any = false;
    for (_, b) in look.board.banks.iter().filter(|(_, b)| b.serves()) {
        let Some(place) = at.get_mut(b.town.index()).filter(|a| a.is_none()) else { continue };
        let Some(bank) = saving::bank_of(look, b.town) else { continue };
        *place = Some((bank, crate::till::savers_fear(look, b.town), saving::least(look, b.town)));
        any = true;
    }
    if !any { return; }
    let (hour, days, idle) = (saving::errand_boy(look), look.given(&cost::given::RECKONS_DAYS), look.given(&given::LAY_IDLE).max(0.0) as usize);
    for (id, purse) in look.books.purses() {
        if purse.closed || (id.0 as i32 + look.day.0).rem_euclid(WEEK) != 0 { continue; }
        // A family goes by itself, one bank to another in its own way, and what the player has from nothing is the player's.
        if matches!(purse.owner, Party::Nobody | Party::Group(_) | Party::Bank(_) | Party::Hand) { continue; }
        let Some(Some((bank, fears, least))) = at.get(purse.home.index()).copied() else { continue };
        let saver = Saver { who: purse.owner, key: key_of("purse").and(id.0 as u64), town: purse.home, purse: id, fears, hour, days };
        let mut has = Coin::NONE;
        for deal in look.books.is_owed(purse.owner) {
            let d = look.books.deal(deal);
            let (Terms::Savings { owed }, Party::Bank(there)) = (&d.terms, d.from) else { continue };
            if d.to_purse != id || !owed.is_some() || look.books.is_shut(there) { continue; }
            has += *owed;
            for act in saver.fetches(look, there, deal, *owed) { tray.book(d.from, 0, act); }
        }
        let over = look.books.lay_still(id, idle);
        if let Some(act) = saver.brings(look, bank, over, has, least) { tray.book(Party::Bank(bank.0), 0, act); }
    }
}
