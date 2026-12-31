//! Whoever has more coin than he needs for some weeks takes it to a bank. One rule for everybody: families, whose list of wants says what they need
//! (`people/purse.rs`), and shops, works, farms, merchants, companies, sites, councils and the state, of whom the purse itself says it: what
//! has not gone out for some months they have had no use for (`banks/savers.rs`).
//!
//! He takes it there if there is a bank in his town and he trusts it: what he fears to lose there until he looks again, beyond what it pays, has to be worth less to him than
//! the errand. What lies there is within reach on any day, and whatever asks his purse to pay draws on it by itself (`books`). Where there is no bank it lies in a drawer.

use crate::given::{FIRST_WAGE, LEAST_LOAN, QUEUES, SAVES_LEAST, TO_THE_BANK};
use base::*;
use board::Look;
use books::{BookAct, Deal, Terms};

/// Somebody who has coin, and what he thinks of banks.
#[derive(Clone, Copy, Debug)]
pub struct Saver {
    pub who: Party,
    pub key: Key,
    pub town: TownId,
    pub purse: PurseId,
    /// Of a pound that lies at a bank for a year, what he reckons to lose.
    pub fears: f64,
    /// Pounds that an hour is worth to him, and days until he looks at his purse again.
    pub hour: f64,
    pub days: f64,
}

/// The bank of a town that takes savings, and the till into which they go.
pub fn bank_of(look: &Look, town: TownId) -> Option<(BankId, PurseId)> {
    let (id, _) = look.board.banks.iter().find(|(_, b)| b.town == town && b.serves())?;
    look.books.purses_of(Party::Bank(id)).into_iter().find(|p| look.books.purse(*p).home == town).map(|p| (id, p))
}

/// Pounds that a bank here opens a book for.
pub fn least(look: &Look, town: TownId) -> f64 { of_today(look, look.board.effects.to(Some(town), "save.least", None).unwrap_or(look.given(&SAVES_LEAST))) }

/// So many pounds of 1750 in the money of today: as many hours of common work are paid with them. Whoever says of a loan, a share or a savings book that less than some pounds
/// is not worth the trouble thinks of the trouble, and that is hours. In a new land with little coin an hour came down to a five hundredth of what it was in 1750 by 1840. Nobody there had five
/// pounds, which were the pay of 200 years by then, so nobody could put anything into a firm, lend or borrow.
pub fn of_today(look: &Look, pounds: f64) -> f64 { pounds * errand_boy(look) / look.given(&FIRST_WAGE).max(1e-12) }

/// Pounds for less than which nobody writes a deed.
pub fn least_deed(look: &Look) -> f64 { of_today(look, look.given(&LEAST_LOAN)) }

/// What an hour is worth to whoever is no family: that of a common hand whom he sends.
pub fn errand_boy(look: &Look) -> f64 { crate::page::of(look).common(look) }

impl Saver {
    /// Is so much coin better off with this bank than in the drawer, where it brings nothing? So nobody walks to the bank for a word from two towns off who has ten
    /// pounds there, and whoever has some years' income there does.
    pub fn trusts(&self, look: &Look, bank: BankId, coin: Coin) -> bool {
        let pays = look.board.banks.get(bank).map_or(0.0, |b| b.pays as f64);
        (self.fears - pays) * coin.to_f64() * self.days / rate::YEAR <= look.given(&TO_THE_BANK) * self.hour
    }

    /// Takes so much there that he has over, if he trusts it. `has` is what he has at the bank already, `least` for how much one opens a book.
    pub fn brings(&self, look: &Look, (bank, till): (BankId, PurseId), over: Coin, has: Coin, least: f64) -> Option<BookAct> {
        if !over.is_some() || !has.is_some() && over.to_f64() < least || crate::fear_for(look, bank) > 0.0 || !self.trusts(look, bank, has + over) { return None; }
        // A promise with something owed in it is opened by paying that in, and joined to the book that he already has there.
        Some(BookAct::Agree(Deal {
            key: self.key.and(look.day.0 as i64 as u64),
            from: Party::Bank(bank),
            from_purse: till,
            to: self.who,
            to_purse: self.purse,
            terms: Terms::Savings { owed: over },
            since: look.day,
            until: None,
            every: 30,
            behind: Coin::NONE,
            missed: 0,
            ended: None,
        }))
    }

    /// Whoever hears that the bank has lost much comes for what he has there, and stands in line with the others. If the till is empty he comes again. And of those who
    /// have heard of so many that lost theirs with a bank that this one does not pay them for the fear as many come in a week as came in a run: few at a time.
    pub fn fetches(&self, look: &Look, bank: BankId, deal: DealId, owed: Coin) -> Vec<BookAct> {
        let all = look.luck(self.key, "is it safe at the bank").happens(crate::fear_for(look, bank));
        let much = if all { owed } else if self.trusts(look, bank, owed) { return Vec::new() } else { owed.share(look.given(&QUEUES)).max(owed.min(Coin::from_f64(1.0))) };
        if !much.is_some() { return Vec::new(); }
        // And no paper of that house, but coin.
        vec![BookAct::Settle { deal, coin: -much }, BookAct::Cash { purse: self.purse, of: Some(bank), most: much }]
    }
}
