//! What each bank remembers: what it counted last, what it noted about every loan, and what
//! it has learnt about its savers and its borrowers.
//!
//! A bank goes by its own last count, a few days old at most, as a banker goes by the
//! ledger. The coin itself is in the books.
//!
//! The books say what somebody owes, and the bank notes beside it how much of that it still
//! counts on (`Note::counts`). The rest it has lost already, though the borrower owes it as before.

use base::*;
use board::{Door, Look};
use cost::roll::Roll;
use books::Pledge;
use facts::{LoanKind, Ware};
use judging::{Lived, On};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Safe loans first, ventures second, wherever two numbers stand together.
pub(crate) fn at(kind: LoanKind) -> usize {
    match kind {
        LoanKind::Safe => 0,
        LoanKind::Venture => 1,
    }
}

/// The same two, as anybody remembers them.
pub(crate) fn on(kind: LoanKind) -> On { if kind == LoanKind::Safe { On::Safe } else { On::Venture } }

/// Of a pound lent for a year, what other bankers say is lost.
pub(crate) fn told(look: &Look, kind: LoanKind) -> f64 { look.given(if kind == LoanKind::Safe { &cost::LOSES_SAFE } else { &cost::LOSES_VENTURE }) }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Bank {
    pub key: Key,
    pub town: TownId,
    pub since: Day,
    pub gone: Option<Day>,
    /// An attorney still, a bank, or a bank that has shut its doors for good.
    pub door: Door,
    pub winding: Option<Winding>,
    /// The bank that took over what it held and owed.
    pub into: Option<BankId>,
    pub purse: Option<PurseId>,
    /// What lies at houses that have shut their doors: how much that is by its count, and how much of it it still counts on.
    pub shut_in: Vec<ShutIn>,
    /// And what lay with houses that were open at its last count. When one of them shuts, that was its own coin.
    pub lies_open: Vec<(DealId, Key)>,
    /// Coin that its owners have put in, and coin that is still to come into its purse when
    /// the old country is laid out.
    pub put_in: Coin,
    /// What a law that lets lenders ask owners for as much again as they put in still lets anybody ask of them. It
    /// grows with what they put in of their own will, and is used up by what they pay when they are called on.
    pub good_for: Coin,
    /// Coin that partners who were called on are bringing. It is no new money put in of their own will.
    pub called_for: Coin,
    pub to_come: Coin,
    /// What it means to own before it stops asking people for more, and the day until which it
    /// has asked them.
    pub wants: Coin,
    pub asks_until: Option<Day>,
    /// What its owners ask for a year in which their own coin is at risk.
    pub patience: f64,
    pub counted: Counted,
    /// Its clerks, as they stood in the books at the last count.
    pub clerks: Roll,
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
    /// What it has lent and lost so far, by which it reckons that.
    pub lived: Lived,
    /// Pounds lost since the month was last closed, by kind, and at other banks. What comes back of
    /// a debt that was given up for lost is taken off, so it can be below nothing. And pounds
    /// lost in the last month, gliding.
    pub lost: [f64; 2],
    pub lost_there: f64,
    pub lost_month: f64,

    /// Of a pound that lies with a bank for a year, what those of its town reckon to lose who have coin. They want that much more for it.
    pub savers_fear: f64,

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
    /// How much it lends on a thing beside the usual, where at the most that it can ask, by law or by good sense, the
    /// usual would not pay for the risk. The less it lends on it the less it can lose, and so a loan at the lawful rate may pay it after all.
    pub lends: [f64; 2],
    /// The smallest loan of each kind that it writes, in pounds.
    pub least: [f64; 2],
    /// Profits of its owners that are still to be paid out. They come before new loans.
    pub owners_wait: Coin,
    /// What had been brought back of its notes for coin at the last count (`books::Paper::cashed`).
    pub cashed: Coin,
    pub refused_notes: Coin,
    /// Whoever owned something that failed and is still called on for what it could not pay.
    pub called: Vec<Called>,
    /// What idle coin would earn at the best other bank it knows, all costs taken off.
    pub elsewhere: f64,
    /// The best plan without a lender, and its yearly return.
    pub refused: Option<(Party, f32)>,
    /// Since when savers have been asking in vain.
    pub short_since: Option<Day>,
    /// The day on which it failed, as long as it may open again. None of a house that was closed by somebody's hand or with its town, also after it had failed.
    pub failed: Option<Day>,
}

impl Bank {
    pub fn new(key: Key, town: TownId, since: Day, patience: f64, unrest: f64, loses: [f64; 2]) -> Bank {
        Bank {
            key,
            town,
            since,
            gone: None,
            door: Door::Notary,
            winding: None,
            into: None,
            purse: None,
            put_in: Coin::NONE,
            good_for: Coin::NONE,
            called_for: Coin::NONE,
            to_come: Coin::NONE,
            wants: Coin::NONE,
            asks_until: None,
            patience,
            counted: Counted { day: since, ..Counted::default() },
            clerks: Roll::default(),
            loans: BTreeMap::new(),
            stakes: Vec::new(),
            shut_in: Vec::new(),
            lies_open: Vec::new(),
            unrest: unrest * unrest,
            loses,
            lost: [0.0; 2],
            lost_there: 0.0,
            lost_month: 0.0,
            savers_fear: 0.0,
            bought: 0.0,
            today: 0.0,
            work: 0.0,
            earned: 0.0,
            paid_on: since,
            pays: 0.0,
            // Until it has a year to show, what whoever runs it hopes for.
            owners_got: patience,
            asks: [0.0; 2],
            lends: [1.0; 2],
            least: [0.0; 2],
            lived: Lived::default(),
            owners_wait: Coin::NONE,
            cashed: Coin::NONE,
            refused_notes: Coin::NONE,
            called: Vec::new(),
            elsewhere: 0.0,
            refused: None,
            short_since: None,
            failed: None,
        }
    }

    /// All it owned before it lost any of it, as far as it remembers that, and no less than its partners have in it. By this a loss is measured, by the
    /// bank and by whoever hears of it: beside what it has left it would count twice.
    pub fn had(&self, givens: &Givens, day: Day) -> f64 {
        // What it has lost since it last closed a month. With its doors shut it closes none, and nobody is told what it loses then.
        let new = if self.door == Door::Open { self.lost.iter().sum::<f64>() + self.lost_there } else { 0.0 };
        (self.counted.own().at_least_none().to_f64() + self.lived.lost_in_all(givens, day) + new).max(self.put_in.to_f64())
    }

    /// So many pounds of loans of a kind are lost, or below nothing: have come back.
    pub fn loses_on(&mut self, kind: LoanKind, coin: f64) {
        self.lost[at(kind)] += coin;
        self.lost_month = (self.lost_month + coin).max(0.0);
    }

    /// Owners of something that failed have paid so much of what it owed. Nobody says on what kind of loan: it is taken off where more was lost,
    /// and what is beyond that off the other.
    pub fn regains(&mut self, look: &Look, coin: f64) {
        let lost = Ware::LOANS.map(|kind| (self.lived.lost(look.givens, look.day, on(kind)) + self.lost[at(kind)]).max(0.0));
        let [more, less] = if lost[1] > lost[0] { [LoanKind::Venture, LoanKind::Safe] } else { [LoanKind::Safe, LoanKind::Venture] };
        let first = coin.min(lost[at(more)]);
        self.loses_on(more, -first);
        self.loses_on(less, first - coin);
    }
}

/// A debt that a firm could not pay, and whoever owned it has to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Called {
    pub since: Day,
    pub left: Coin,
    /// Who owned it, in how many parts, and how much each may still be asked for: all of it, or by
    /// some laws no more than they once put in.
    pub owners: Vec<(Party, u32, Option<Coin>)>,
    /// Who is paid, and what part of it each has. It goes on for years, so it is not written down in which purse.
    pub lenders: Vec<(Party, f64)>,
}

/// Somebody lost so much by somebody else, who had goods of him on trust and failed.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Hurt { pub who: Party, pub by: Party, pub coin: Coin, pub day: Day }

/// Coin of a bank that lies at another one behind doors that are shut.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct ShutIn { pub deal: DealId, pub key: Key, pub owed: Coin, pub good: Coin }

/// How far the winding up of a bank has come.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Winding {
    pub since: Day,
    /// What it owed on that day to savers, other banks and whoever had its notes; and what of that has been
    /// paid since.
    pub claims: Coin,
    pub paid: Coin,
    /// What its owners have been called on for so far, and have paid.
    pub called: Coin,
}

/// One count of the till and the ledgers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Counted {
    pub day: Day,
    /// Coin and the notes of other banks; and its own notes in other people's purses, which it owes.
    pub till: Coin,
    pub notes: Coin,
    /// Owed by borrowers, by kind, how much of that the bank no longer counts on, and how many
    /// loans that is.
    pub lent: [Coin; 2],
    pub doubt: [Coin; 2],
    pub loans: [u32; 2],
    /// Owed by other banks, with what it put into young ones.
    pub to_banks: Coin,
    /// The part of that which somebody of its own has with him in another town. It is a day's ride or more from the counter.
    pub away: Coin,
    /// And the part that lies behind doors that are shut, as far as it counts on it: it can give that to nobody.
    pub shut_in: Coin,
    /// Owed to savers, and what they have asked for and not got.
    pub savers: Coin,
    pub claims: Coin,
    /// How many people's savings that is.
    pub heads: f64,
    /// What plants that are rising will need of it in the next months.
    pub soon: Coin,
    /// What the clerks are paid in a year.
    pub wages: f64,
    /// Interest in a year on all that it still counts on in full.
    pub brings: f64,
}

impl Counted {
    pub fn all_lent(&self) -> Coin { self.lent[0] + self.lent[1] }
    pub fn all_doubt(&self) -> Coin { self.doubt[0] + self.doubt[1] }
    /// Of what is owed by borrowers of a kind, what the bank counts on.
    pub fn good(&self, kind: LoanKind) -> Coin { self.lent[at(kind)] - self.doubt[at(kind)] }
    /// What would be left for its owners if everybody paid as much as the bank counts on, and
    /// everybody were paid. It can be below nothing, and then the bank has failed.
    pub fn own(&self) -> Coin { self.till + self.all_lent() - self.all_doubt() + self.to_banks - self.savers - self.notes }
    /// All that anybody can come for tomorrow.
    pub fn on_demand(&self) -> Coin { self.savers + self.notes }
    /// Coin that is nobody's yet: savers who ask come first, then plants already rising.
    pub fn free(&self) -> Coin { (self.till - self.claims - self.soon).at_least_none() }
}

/// What a bank wrote down about one loan, or an attorney about one between two others that he minds.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Note {
    /// It is somebody else's coin, and he only minds the papers.
    pub minded: bool,
    /// What would be lost of the thing by selling it in a hurry, when the papers were read.
    pub haste: f64,
    /// At the last yearly reading the building stood still.
    pub stood: bool,
    /// Tells this loan from another that later gets its number.
    pub key: Key,
    /// The papers have been read, and what the pledge does not bear was sent back.
    pub read: bool,
    /// What was paid for the thing, where the bank knows.
    pub paid: Option<f64>,
    /// How good custom was when the plan was read (`worth::custom`).
    pub custom: Option<ByMonth<f64>>,
    /// The yearly rate that was agreed. While a debt that rises with a building stands higher
    /// than the building will ever be worth no interest is counted, and later it is again.
    pub agreed: Price,
    /// The borrower has missed a payment and was given time, and has not paid once in full since.
    /// In the books such a debt has nothing behind, because it was agreed anew.
    pub waits: bool,
    /// How much of the debt the bank still counts on, by its last look through the ledger. None:
    /// all of it. And what was owed on that day. What has been paid since came first out of what he counted on, and
    /// whatever comes beyond it comes back of what he had lost ([`Note::comes_back`]).
    pub counts: Option<Coin>,
    pub owed: Coin,
    /// Lent on something that is still rising.
    pub project: Option<ProjectId>,
    /// The most that is lent on this thing in all, by every loan on it. What is still to come of it
    /// while it rises says `Bank::promises`.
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
    /// Paid since the last look through the ledger, if so much is owed now.
    fn paid(&self, owed: Coin) -> Coin { (self.owed - owed).at_least_none() }

    /// Of so much that is owed on it, what the bank counts on.
    pub fn good(&self, owed: Coin) -> Coin { self.counts.map_or(owed, |c| (c - self.paid(owed)).at_least_none().min(owed)) }

    /// Of what he had given up for lost, what has been paid since the last look after all.
    pub fn comes_back(&self, owed: Coin) -> Coin { self.counts.map_or(Coin::NONE, |c| (self.paid(owed) - c).at_least_none()) }

    /// Writes down what he counts on of so much that is owed today, and says what he has lost by it since the last time: below nothing if it came back.
    pub fn counts_on(&mut self, owed: Coin, good: Coin) -> Coin {
        let lost = self.good(owed) - good - self.comes_back(owed);
        (self.counts, self.owed) = ((good < owed).then_some(good), owed);
        lost
    }

    /// Of `owed` pounds so many are still owed when the rest is let go, which is no payment: what he has lost by that.
    pub fn lets_go(&mut self, owed: Coin, still: Coin) -> Coin {
        let (good, back) = (self.good(owed), self.comes_back(owed));
        (self.counts, self.owed) = ((good < still).then_some(good), still);
        good - good.min(still) - back
    }
}

/// Plans on the board that have not begun. Projects are never taken off the board, so
/// nobody goes through all of them to find the few that wait.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Waiting {
    pub list: Vec<ProjectId>,
    /// How many projects there were when the board was last looked at.
    pub seen: u32,
}
