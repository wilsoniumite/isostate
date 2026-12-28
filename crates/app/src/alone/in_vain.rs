//! Who goes home from a stall without what he came for, though he had the coin for what it costs to make: for
//! `iso-run wanted` and `iso-run stuck`.
//!
//! The board adds up every week all that was asked for in vain. Whoever wants a cart asks for the same cart again next
//! week, and whoever lays in thread for half a year asks for half a year of it every Tuesday. So beside what
//! was told stands what was told for the first time: what somebody asks for beyond what he asked for in vain at the last market.

use base::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};
use world::{Stall, World};

/// Kinds of people who ask, in the order of [`KINDS`].
pub(crate) fn kind(who: Party) -> usize {
    match who {
        Party::Group(_) => 0,
        Party::Farms(_) => 1,
        Party::Works(_) | Party::Firm(_) => 2,
        Party::Project(_) => 3,
        Party::Merchant(_) => 4,
        _ => 5,
    }
}
pub(crate) const KINDS: [&str; 6] = ["homes", "farms", "works", "sites", "dealers", "halls"];

/// Of one good in one town, by somebody who asked: so much was had, and so much was asked for in vain by people with the coin who would
/// have given what it costs to make; what of that they had not asked for at the last market; and all that was asked for in vain at any price.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Unmet { pub had: Amount, pub vain: Amount, pub new: Amount, pub any: Amount }

pub(crate) type Sums = BTreeMap<(Party, TownId, GoodId), Unmet>;

/// What is heard of it at every stall of a world.
#[derive(Clone, Default)]
pub(crate) struct InVain(Arc<Mutex<Ears>>);

#[derive(Default)]
struct Ears { sums: Sums, last: BTreeMap<(Party, TownId, GoodId), (Day, Amount)> }

impl InVain {
    pub fn listen(world: &mut World) -> InVain {
        let me = InVain::default();
        let ears = me.0.clone();
        world.at_stalls(Arc::new(move |s| ears.lock().unwrap_or_else(PoisonError::into_inner).note(s)));
        me
    }
    /// All that was heard since this was last asked.
    pub fn sums(&self) -> Sums { std::mem::take(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner).sums) }
}

impl Ears {
    fn note(&mut self, &Stall { day, town, good, costs, bids, trades, .. }: &Stall) {
        let mut got = vec![(Amount::NONE, Coin::NONE); bids.len()];
        for t in trades { got[t.bid].0 += t.amount; if !t.later { got[t.bid].1 += t.price.of(t.amount); } }
        let mut now: BTreeMap<Party, Unmet> = BTreeMap::new();
        for (bid, (had, paid)) in bids.iter().zip(got) {
            let left = (bid.spend - paid).at_least_none();
            let above = |least: Price| -> Amount { bid.steps.iter().filter(|s| s.0 >= least && s.1.is_some()).map(|s| s.1).sum::<Amount>() };
            let vain = costs.filter(|c| c.0 > 0).map_or(Amount::NONE, |c| (above(c) - had).at_least_none().min(c.buys(left)));
            let least = bid.steps.iter().filter(|s| s.1.is_some() && s.0.0 > 0).map(|s| s.0).min().unwrap_or(Price(1));
            let any = (above(Price(1)) - had).at_least_none().min(least.buys(left));
            let sum = now.entry(bid.who).or_default();
            (sum.had, sum.vain, sum.any) = (sum.had + had, sum.vain + vain, sum.any + any);
        }
        for (who, mut one) in now {
            let before = self.last.get(&(who, town, good)).filter(|l| day - l.0 <= 28).map_or(Amount::NONE, |l| l.1);
            one.new = (one.vain - (before - one.had).at_least_none()).at_least_none();
            self.last.insert((who, town, good), (day, one.vain));
            let sum = self.sums.entry((who, town, good)).or_default();
            (sum.had, sum.vain, sum.new, sum.any) = (sum.had + one.had, sum.vain + one.vain, sum.new + one.new, sum.any + one.any);
        }
    }
}
