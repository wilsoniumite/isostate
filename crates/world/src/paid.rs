//! Who paid whom, and why: the page of the board from which the flows of coin are drawn.
//!
//! Every coin that moves passes one of three places (promises kept in the morning, acts,
//! trades), and each of them enters it here by the kind of payer, the kind of payee and the
//! reason. What stands for a month is let go by a thirtieth a day, so a payment made every
//! day at the same height stands at thirty of them, and no figure jumps when an old one
//! falls out.

use base::*;
use board::{Board, GroupLine, LivesOn, PaidLine, Who};
use books::Why;
use serde::{Deserialize, Serialize};

/// Days that a figure by the month looks back over.
pub(crate) const MONTH: i64 = 30;

const WHO: [Who; 15] = [
    Who::People(LivesOn::Land),
    Who::People(LivesOn::Shopwork),
    Who::People(LivesOn::Office),
    Who::People(LivesOn::Business),
    Who::People(LivesOn::Property),
    Who::People(LivesOn::Savings),
    Who::Works,
    Who::Merchants,
    Who::Banks,
    Who::Councils,
    Who::State,
    Who::Projects,
    Who::Hand,
    Who::Nobody,
    Who::People(LivesOn::Study),
];
const KINDS: usize = WHO.len();

/// Every reason but the buying of a ware, which has a row for each ware behind these.
const WHY: [Why; 36] = [
    Why::Wages, Why::Rent, Why::Interest, Why::Repaid, Why::Lent, Why::Saved, Why::Drawn, Why::Share, Why::Tax, Why::Relief, Why::Pension,
    Why::PublicPay, Why::Toll, Why::Freight, Why::Compensation, Why::Inherited, Why::Moved, Why::Founded, Why::WoundUp, Why::ByHand, Why::Called, Why::OnTrust, Why::OwnShop,
    Why::Grown, Why::Dug, Why::Made, Why::UsedUp, Why::Eaten, Why::Burnt, Why::Built, Why::Spoiled, Why::Lost, Why::Shipped, Why::Sold,
    Why::Scrapped, Why::Dividend,
];

fn row(why: Why) -> usize {
    match why {
        Why::Bought(ware) => WHY.len() + ware.index(),
        // The list above names all the others.
        other => WHY.iter().position(|w| *w == other).unwrap_or(0),
    }
}

fn place(who: Who) -> usize {
    match who {
        Who::People(LivesOn::Land) => 0,
        Who::People(LivesOn::Shopwork) => 1,
        Who::People(LivesOn::Office) => 2,
        Who::People(LivesOn::Business) => 3,
        Who::People(LivesOn::Property) => 4,
        Who::People(LivesOn::Savings) => 5,
        Who::Works => 6,
        Who::Merchants => 7,
        Who::Banks => 8,
        Who::Councils => 9,
        Who::State => 10,
        Who::Projects => 11,
        Who::Hand => 12,
        Who::Nobody => 13,
        Who::People(LivesOn::Study) => 14,
    }
}

/// What each group lives on, in one short list, because it is asked for with every sale.
#[derive(Clone, Debug, Default)]
pub(crate) struct Crowd(Vec<LivesOn>);

impl Crowd {
    /// Read again every night, once the page of groups is written.
    pub fn read(&mut self, groups: &Table<GroupId, GroupLine>) {
        self.0.clear();
        self.0.extend(groups.rows().iter().map(|g| g.lives_on));
    }

    pub fn who(&self, party: Party) -> Who {
        match party {
            Party::Nobody => Who::Nobody,
            Party::Group(id) => Who::People(self.0.get(id.index()).copied().unwrap_or_default()),
            // The purse of all the farms of a town belongs to those who live on the land.
            Party::Farms(_) => Who::People(LivesOn::Land),
            Party::Works(_) | Party::Firm(_) => Who::Works,
            Party::Merchant(_) => Who::Merchants,
            Party::Bank(_) => Who::Banks,
            Party::Council(_) => Who::Councils,
            Party::State => Who::State,
            Party::Project(_) => Who::Projects,
            Party::Hand => Who::Hand,
        }
    }
}

/// What somebody is known by for good, for asking their luck.
///
/// Numbers are given in the order in which things begin, so one more works founded in one
/// history moves the numbers of all that begin after it there. Their keys stay the same, and
/// two histories part no faster than what parted them.
pub(crate) fn key_of(board: &Board, party: Party) -> Key {
    let known = match party {
        Party::Group(id) => board.groups.get(id).map(|g| g.key),
        Party::Works(id) => board.works.get(id).map(|w| w.key),
        Party::Firm(id) => board.firms.get(id).map(|f| f.key),
        Party::Bank(id) => board.banks.get(id).map(|b| b.key),
        Party::Project(id) => board.projects.get(id).map(|p| p.key),
        // A town's farms and its council go by the town, each under a number of its own.
        Party::Farms(town) => board.towns.get(town).map(|t| t.key.and(1)),
        Party::Council(town) => board.towns.get(town).map(|t| t.key.and(2)),
        Party::Merchant(_) | Party::State | Party::Hand | Party::Nobody => None,
    };
    // Merchants have no page, and whoever began today has no line yet, or an empty one.
    known.filter(|key| *key != Key::default()).unwrap_or_else(|| books::key_of_party(party))
}

/// Coin of the last thirty days, by reason, payer and payee.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Passed { month: Vec<i64> }

impl Passed {
    pub fn new(wares: usize) -> Passed { Passed { month: vec![0; (WHY.len() + wares) * KINDS * KINDS] } }

    pub fn add(&mut self, from: Who, to: Who, why: Why, coin: Coin) {
        let at = (row(why) * KINDS + place(from)) * KINDS + place(to);
        if let Some(sum) = self.month.get_mut(at) {
            *sum += coin.0.max(0);
        }
    }

    /// Every morning. Rounded up, so that what nobody pays any more comes to nothing.
    pub fn fade(&mut self) {
        for sum in &mut self.month {
            if *sum > 0 {
                *sum -= (*sum + MONTH - 1) / MONTH;
            }
        }
    }

    /// The page as it is posted: by reason, then payer, then payee.
    pub fn page(&self, out: &mut Vec<PaidLine>) {
        out.clear();
        for (at, sum) in self.month.iter().enumerate().filter(|(_, sum)| **sum > 0) {
            let (pair, reason) = (at % (KINDS * KINDS), at / (KINDS * KINDS));
            let why = WHY.get(reason).copied().unwrap_or_else(|| Why::Bought(WareId::new(reason - WHY.len())));
            out.push(PaidLine { from: WHO[pair / KINDS], to: WHO[pair % KINDS], why, coin: Coin(*sum) });
        }
    }
}
