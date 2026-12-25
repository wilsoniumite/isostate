//! Who goes home from a stall without what he came for, though he had the coin for what it costs to make: for
//! `iso-run wanted`. Nothing in the game reads it.
//!
//! The board adds up every week all that was asked for in vain. Whoever wants a cart asks for the same cart again next
//! week, and whoever lays in thread for half a year asks for half a year of it every Tuesday. So beside what
//! was told stands what was told for the first time: what somebody asks for beyond what he asked for in vain at the last market.

use base::*;
use market::{Bid, Trade};
use std::collections::BTreeMap;
use std::sync::Mutex;

/// Kinds of people who ask, in the order of [`KINDS`].
pub fn kind(who: Party) -> usize {
    match who {
        Party::Group(_) => 0,
        Party::Farms(_) => 1,
        Party::Works(_) | Party::Firm(_) => 2,
        Party::Project(_) => 3,
        Party::Merchant(_) => 4,
        _ => 5,
    }
}
pub const KINDS: [&str; 6] = ["homes", "farms", "works", "sites", "dealers", "halls"];

/// Of one good in one town, by somebody who asked: so much was had, and so much was asked for in vain by people with the coin who would
/// have given what it costs to make; what of that they had not asked for at the last market; and all that was asked for in vain at any price.
#[derive(Clone, Copy, Debug, Default)]
pub struct Unmet { pub had: Amount, pub vain: Amount, pub new: Amount, pub any: Amount }

#[derive(Default)]
struct Ears { sums: BTreeMap<(Party, TownId, WareId), Unmet>, last: BTreeMap<(Party, TownId, WareId), (Day, Amount)> }

static EARS: Mutex<Option<Ears>> = Mutex::new(None);

pub fn listen() { *EARS.lock().unwrap() = Some(Ears::default()); }

/// All that was heard since this was last asked.
pub fn sums() -> BTreeMap<(Party, TownId, WareId), Unmet> { EARS.lock().unwrap().as_mut().map(|e| std::mem::take(&mut e.sums)).unwrap_or_default() }

/// One market in one good that costs so much to make.
pub(crate) fn note(town: TownId, ware: WareId, day: Day, cost: Option<Price>, bids: &[Bid], trades: &[Trade]) {
    let mut ears = EARS.lock().unwrap();
    let Some(ears) = ears.as_mut() else { return };
    let mut got = vec![(Amount::NONE, Coin::NONE); bids.len()];
    for t in trades { got[t.bid].0 += t.amount; if !t.later { got[t.bid].1 += t.price.of(t.amount); } }
    let mut now: BTreeMap<Party, Unmet> = BTreeMap::new();
    for (bid, (had, paid)) in bids.iter().zip(got) {
        let left = (bid.spend - paid).at_least_none();
        let above = |least: Price| -> Amount { bid.steps.iter().filter(|s| s.0 >= least && s.1.is_some()).map(|s| s.1).sum::<Amount>() };
        let vain = cost.filter(|c| c.0 > 0).map_or(Amount::NONE, |c| (above(c) - had).at_least_none().min(c.buys(left)));
        let least = bid.steps.iter().filter(|s| s.1.is_some() && s.0.0 > 0).map(|s| s.0).min().unwrap_or(Price(1));
        let any = (above(Price(1)) - had).at_least_none().min(least.buys(left));
        let sum = now.entry(bid.who).or_default();
        (sum.had, sum.vain, sum.any) = (sum.had + had, sum.vain + vain, sum.any + any);
    }
    for (who, mut one) in now {
        let before = ears.last.get(&(who, town, ware)).filter(|l| day - l.0 <= 28).map_or(Amount::NONE, |l| l.1);
        one.new = (one.vain - (before - one.had).at_least_none()).at_least_none();
        ears.last.insert((who, town, ware), (day, one.vain));
        let sum = ears.sums.entry((who, town, ware)).or_default();
        (sum.had, sum.vain, sum.new, sum.any) = (sum.had + one.had, sum.vain + one.vain, sum.new + one.new, sum.any + one.any);
    }
}
