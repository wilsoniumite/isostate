//! What the builders have in their hands: spades, trowels, saws.
//!
//! How much of it they use up follows from their hours (`facts::Catalogue::kit_worn`), so it stands on no bill of a wall and on none of a mending. A yard
//! buys it for the weeks that come, and it is used up beside what is laid, by itself. Where there is none they borrow and make do, and are a
//! little slower for it (`cost::MAKES_DO`); no work ever waits for it, and no digger stands still because nobody has a spade.

use crate::buying::{Need, Soon};
use crate::project::tag;
use base::*;
use board::{Look, Tray};
use books::{BookAct, Why};

/// What a yard needs of it for so many hours within two weeks, four, eight and sixteen.
pub fn needs(look: &Look, hours: [&[(TradeId, f64)]; 4]) -> Option<Need> {
    let soon: Soon = hours.map(|h| look.facts.kit_worn(h).map_or(0.0, |k| k.1));
    look.facts.find.kit.filter(|_| soon[3] > 0.0).map(|good| Need { good, soon, whole: soon[3], weeks_each: 0.0, holds_up: false })
}

/// One line more on a list of what a yard needs, or as much more on the line that is there.
pub fn beside(all: &mut Vec<Need>, one: Need) {
    match all.iter_mut().find(|n| n.good == one.good) {
        Some(n) => { n.soon.iter_mut().zip(one.soon).for_each(|(a, b)| *a += b); n.whole += one.whole; }
        None => all.push(one),
    }
}

/// So many hours of hands get so much less done where there is too little of it in the yard for them.
pub fn makes_do(look: &Look, yard: StoreId, hours: &mut [(TradeId, f64)]) {
    let Some((kit, wants)) = look.facts.kit_worn(hours) else { return };
    let lacks = (1.0 - look.books.has(yard, kit).to_f64() / wants).max(0.0);
    if lacks <= 0.0 { return; }
    let does = 1.0 - lacks * (1.0 - look.given(&cost::MAKES_DO));
    hours.iter_mut().for_each(|h| h.1 *= does);
}

/// These hours were worked, and there is so much less of it in the yard.
pub fn use_up(look: &Look, tray: &mut Tray, who: Party, yard: StoreId, hours: &[(TradeId, f64)]) {
    let Some((kit, worn)) = look.facts.kit_worn(hours) else { return };
    let worn = Amount::from_f64(worn).min(look.books.has(yard, kit));
    if worn.is_some() { tray.book(who, tag::OTHER, BookAct::Run { store: yard, takes: vec![(kit, worn)], gives: Vec::new(), why: Why::UsedUp, rest: books::Rest::Usual }); }
}
