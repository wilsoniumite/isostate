//! What the builders have in their hands: spades, trowels, saws.
//!
//! How much of it they use up follows from their hours (`facts::Catalogue::kit_worn`), so it stands on no bill of a wall and on none of a mending. A yard
//! buys it for the weeks that come, and it is used up beside what is laid, by itself. Where there is none they go on with what they have brought, and after
//! half a year of that they are a little slower (`cost::MAKES_DO`); no work ever waits for it, and no digger stands still because nobody has a spade.

use crate::buying::{Need, Soon};
use crate::project::tag;
use base::*;
use board::{Look, Tray};
use books::{BookAct, Why};
use serde::{Deserialize, Serialize};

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

/// What the hands of a yard have worn out and nobody has made good yet, in tonnes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InHand { owed: f64 }

impl InHand {
    /// So many hours of hands get a little less done when what is in them was put off for longer than the old holds (*What only wears*, treaty 158). Whoever is taken on
    /// brings his own along: a site without a spade for sale is no slower in its first months, and mostly done before they are through.
    pub fn makes_do(&self, look: &Look, hours: &mut [(TradeId, f64)]) {
        let Some((kit, a_week)) = look.facts.kit_worn(hours) else { return };
        if self.owed <= a_week * look.given(&cost::PUT_OFF) { return; }
        let does = cost::blunt(look, kit);
        hours.iter_mut().for_each(|h| h.1 *= does);
    }

    /// These hours were worked. What there is of new tools goes for the old ones.
    pub fn use_up(&mut self, look: &Look, tray: &mut Tray, who: Party, yard: StoreId, hours: &[(TradeId, f64)]) {
        let Some((kit, worn)) = look.facts.kit_worn(hours) else { return };
        let all = worn + self.owed;
        let now = Amount::from_f64(all).min(look.books.has(yard, kit));
        self.owed = (all - now.to_f64()).max(0.0);
        if now.is_some() { tray.book(who, tag::OTHER, BookAct::Run { store: yard, takes: vec![(kit, now)], gives: Vec::new(), why: Why::UsedUp, rest: books::Rest::Usual }); }
    }
}
