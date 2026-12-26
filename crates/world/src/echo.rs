//! Who buys from whom: how much of a thing goes to people who use it, and how much from one merchant to another. For `iso-run echo` and a smoke test;
//! nothing in the game reads it.

use base::*;
use market::{Ask, Bid, Trade};
use std::collections::BTreeMap;
use std::sync::Mutex;

/// Of one good in one town: measures and pounds, by who bought ([`crate::unmet::KINDS`]: carters count among the halls, since they use what they
/// buy), and of what merchants bought to sell again, what they had from other merchants; and what farmers bought to sow it, which stands by itself: they
/// give for it what they hope that the corn of next year will bring.
#[derive(Clone, Copy, Debug, Default)]
pub struct Bought { pub by: [[f64; 2]; 6], pub passed: [f64; 2], pub sown: [f64; 2] }

impl Bought {
    pub fn add(&mut self, o: &Bought) {
        for (a, b) in self.by.iter_mut().zip(o.by) { *a = [a[0] + b[0], a[1] + b[1]]; }
        self.passed = [self.passed[0] + o.passed[0], self.passed[1] + o.passed[1]];
        self.sown = [self.sown[0] + o.sown[0], self.sown[1] + o.sown[1]];
    }
    /// What went to those who use it.
    pub fn to_use(&self) -> [f64; 2] { (0..6).filter(|n| *n != DEALERS).fold([0.0; 2], |s, n| [s[0] + self.by[n][0], s[1] + self.by[n][1]]) }
}
pub const DEALERS: usize = 4;

static EARS: Mutex<Option<BTreeMap<(GoodId, TownId), Bought>>> = Mutex::new(None);

pub fn listen() { *EARS.lock().unwrap() = Some(BTreeMap::new()); }

/// All that was heard since this was last asked.
pub fn sums() -> BTreeMap<(GoodId, TownId), Bought> { EARS.lock().unwrap().as_mut().map(std::mem::take).unwrap_or_default() }

pub(crate) fn note(town: TownId, good: GoodId, asks: &[Ask], bids: &[Bid], trades: &[Trade]) {
    let mut ears = EARS.lock().unwrap();
    let Some(ears) = ears.as_mut() else { return };
    if trades.is_empty() { return; }
    let b = ears.entry((good, town)).or_default();
    for t in trades {
        let (much, pounds) = (t.amount.to_f64(), t.price.of(t.amount).to_f64());
        let bid = &bids[t.bid];
        if !bid.is_to_use() && !bid.is_to_sell() { b.sown = [b.sown[0] + much, b.sown[1] + pounds]; continue; }
        let kind = match crate::unmet::kind(bid.who) { DEALERS if !bid.is_to_sell() => 5, k => k };
        b.by[kind] = [b.by[kind][0] + much, b.by[kind][1] + pounds];
        if bid.is_to_sell() && matches!(asks[t.ask].who, Party::Merchant(_)) { b.passed = [b.passed[0] + much, b.passed[1] + pounds]; }
    }
}
