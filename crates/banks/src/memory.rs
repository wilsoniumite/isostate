//! What each bank remembers: what it counted last, what it noted about every loan, and what
//! it has learnt about its savers and its borrowers.
//!
//! A bank goes by its own last count, a few days old at most, as a banker goes by the
//! ledger. The coin itself is in the books.
//!
//! The books say what somebody owes, and the bank notes beside it how much of that it still
//! counts on (`Note::counts`). The rest it has lost already, though the borrower owes it as before.

use base::*;
use books::Pledge;
use facts::LoanKind;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Safe loans first, ventures second, wherever two numbers stand together.
pub(crate) fn at(kind: LoanKind) -> usize {
    match kind {
        LoanKind::Safe => 0,
        LoanKind::Venture => 1,
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Bank {
    pub key: Key,
    pub town: TownId,
    pub since: Day,
    pub gone: Option<Day>,
    /// The bank that took over what it held and owed.
    pub into: Option<BankId>,
    pub purse: Option<PurseId>,
    /// Coin that its owners have put in, and coin that is still to come into its purse when
    /// the old country is laid out.
    pub put_in: Coin,
    pub to_come: Coin,
    /// What it means to own before it stops asking people for more, and the day until which it
    /// has asked them.
    pub wants: Coin,
    pub asks_until: Option<Day>,
    /// What its owners ask for a year in which their own coin is at risk.
    pub patience: f64,
    pub counted: Counted,
    /// Hours of ledgers bought in a week, gliding, and since the last market day; and pounds paid
    /// for them since savers were last paid.
    pub bought: f64,
    pub today: f64,
    pub work: f64,
    pub loans: BTreeMap<DealId, Note>,
    /// Banks of younger towns that it put coin into. It has shares in them for it.
    pub stakes: Vec<(BankId, Coin)>,

    /// How much of the savings comes or goes in a week, squared, gliding.
    pub unrest: f64,
    /// What it expects to lose in a year, as a share of what is lent, by kind.
    pub loses: [f64; 2],
    /// Pounds lost since the month was last closed, by kind, and at other banks. What comes back of
    /// a debt that was given up for lost is taken off, so it can be below nothing. And pounds
    /// lost in the last thirty days, gliding.
    pub lost: [f64; 2],
    pub lost_there: f64,
    pub lost_month: f64,

    /// Interest earned since savers were last paid, and that day.
    pub earned: f64,
    pub paid_on: Day,
    /// What it pays its savers, as a rate, gliding.
    pub pays: f64,
    /// What a pound of its owners has brought them in a year, losses taken off, gliding. Below
    /// nothing after a bad year. Whoever thinks of putting coin into a bank looks at it.
    pub owners_got: f64,
    /// What it asks for the next pound of each kind.
    pub asks: [f64; 2],
    /// What idle coin would earn at the best other bank it knows, all costs taken off.
    pub elsewhere: f64,
    /// The best plan without a lender, and its yearly return.
    pub refused: Option<(Party, f32)>,
    /// Since when savers have been asking in vain.
    pub short_since: Option<Day>,
    pub failed: Option<Day>,
}

impl Bank {
    pub fn new(key: Key, town: TownId, since: Day, patience: f64, unrest: f64, loses: [f64; 2]) -> Bank {
        Bank {
            key,
            town,
            since,
            gone: None,
            into: None,
            purse: None,
            put_in: Coin::NONE,
            to_come: Coin::NONE,
            wants: Coin::NONE,
            asks_until: None,
            patience,
            counted: Counted { day: since, ..Counted::default() },
            loans: BTreeMap::new(),
            stakes: Vec::new(),
            unrest: unrest * unrest,
            loses,
            lost: [0.0; 2],
            lost_there: 0.0,
            lost_month: 0.0,
            bought: 0.0,
            today: 0.0,
            work: 0.0,
            earned: 0.0,
            paid_on: since,
            pays: 0.0,
            // Until it has a year to show, what whoever runs it hopes for.
            owners_got: patience,
            asks: [0.0; 2],
            elsewhere: 0.0,
            refused: None,
            short_since: None,
            failed: None,
        }
    }

    /// So many pounds of loans of a kind are lost, or below nothing: have come back.
    pub fn loses_on(&mut self, kind: LoanKind, coin: f64) {
        self.lost[at(kind)] += coin;
        self.lost_month = (self.lost_month + coin).max(0.0);
    }
}

/// One count of the till and the ledgers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Counted {
    pub day: Day,
    pub till: Coin,
    /// Owed by borrowers, by kind, how much of that the bank no longer counts on, and how many
    /// loans that is.
    pub lent: [Coin; 2],
    pub doubt: [Coin; 2],
    pub loans: [u32; 2],
    /// Owed by other banks, with what it put into young ones.
    pub to_banks: Coin,
    /// Owed to savers, and what they have asked for and not got.
    pub savers: Coin,
    pub claims: Coin,
    /// How many people's savings that is.
    pub heads: f64,
    /// What plants that are rising will need of it in the next months.
    pub soon: Coin,
    /// Clerks' hours a working day, and their pay in a year.
    pub hired: Amount,
    pub wages: f64,
}

impl Counted {
    pub fn all_lent(&self) -> Coin { self.lent[0] + self.lent[1] }
    pub fn all_doubt(&self) -> Coin { self.doubt[0] + self.doubt[1] }
    /// Of what is owed by borrowers of a kind, what the bank counts on.
    pub fn good(&self, kind: LoanKind) -> Coin { self.lent[at(kind)] - self.doubt[at(kind)] }
    /// What would be left for its owners if everybody paid as much as the bank counts on, and
    /// everybody were paid. It can be below nothing, and then the bank has failed.
    pub fn own(&self) -> Coin { self.till + self.all_lent() - self.all_doubt() + self.to_banks - self.savers }
    /// Coin that is nobody's yet: savers who ask come first, then plants already rising.
    pub fn free(&self) -> Coin { (self.till - self.claims - self.soon).at_least_none() }
}

/// What a bank wrote down about one loan.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Note {
    /// Tells this loan from another that later gets its number.
    pub key: Key,
    /// The papers have been read, and what the pledge does not bear was sent back.
    pub read: bool,
    /// What was paid for the thing, where the bank knows.
    pub paid: Option<f64>,
    /// What the usual room of the town brought in a year when the plan of a row of houses was read.
    pub rent: Option<f64>,
    /// The yearly rate that was agreed. While a debt that rises with a building stands higher
    /// than the building will ever be worth no interest is counted, and later it is again.
    pub agreed: Price,
    /// The borrower has missed a payment and was given time, and has not paid once in full since.
    /// In the books such a debt has nothing behind, because it was agreed anew.
    pub waits: bool,
    /// How much of the debt the bank still counts on, by its last look through the ledger. None:
    /// all of it.
    pub counts: Option<Coin>,
    /// Lent on something that is still rising.
    pub project: Option<ProjectId>,
    /// The most that is lent on this thing in all, by every loan on it. Until a plant
    /// stands, that is what the bank has promised.
    pub most: Coin,
    /// What the loan is against once the thing stands, and the ground of a plant that no
    /// works has claimed yet.
    pub becomes: Option<Pledge>,
    pub site: Option<SiteId>,
    /// The bank has had the building stopped.
    pub halted: bool,
    /// The building was over at the last count. By the next one the bank has heard what
    /// stands there now.
    pub over: bool,
    pub looked: Day,
}

impl Note {
    /// Of so much that is owed on it, what the bank counts on.
    pub fn good(&self, owed: Coin) -> Coin { self.counts.map_or(owed, |c| c.min(owed)) }
}

/// Plans on the board that have not begun. Projects are never taken off the board, so
/// nobody goes through all of them to find the few that wait.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Waiting {
    pub list: Vec<ProjectId>,
    /// How many projects there were when the board was last looked at.
    pub seen: u32,
}
