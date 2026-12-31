//! What becomes of a house's ledger and lists. No country and no reasons: only the books, and a few houses.

use crate::Banks;
use crate::memory::{Bank, Called, Note};
use base::*;
use board::{Board, Done, Look, Received};
use books::{Books, Why};
use facts::Catalogue;
use land::Land;
use ways::Ways;

#[derive(Default)]
struct Small { facts: Catalogue, givens: Givens, board: Board, books: Books, land: Land, ways: Ways }

impl Small {
    fn look(&self, day: i32) -> Look<'_> { Look { day: Day(day), facts: &self.facts, givens: &self.givens, board: &self.board, books: &self.books, land: &self.land, ways: &self.ways, chance: Chance::new(1) } }
}

/// So many houses, each an attorney's in a town of its own.
fn houses(towns: &[u32]) -> Banks {
    let mut banks = Banks::default();
    for (n, town) in towns.iter().enumerate() { banks.banks.add(Bank::new(Key(n as u64), TownId(*town), Day(0), 0.05, 0.1, [0.01; 2])); }
    banks
}

fn goes_over(banks: &mut Banks, from: u32, into: Option<u32>) {
    let b = &mut banks.banks[BankId(from)];
    (b.gone, b.into) = (Some(Day(1)), into.map(BankId));
}

#[test]
fn the_till_of_a_house_that_went_over_is_not_earned() {
    let mut small = Small::default();
    small.facts.wares.add(facts::Ware::Ground(facts::GroundKind::Farm));
    let mut banks = houses(&[0, 1, 2]);
    goes_over(&mut banks, 0, Some(1));
    goes_over(&mut banks, 1, Some(2));
    let to = |from: u32, why: Why| Received { to: Party::Bank(BankId(2)), purse: PurseId(0), from: Party::Bank(BankId(from)), why, coin: Coin(100 * ONE) };
    banks.paid_in(&small.look(2), &Done { received: vec![to(0, Why::WoundUp), to(1, Why::WoundUp)], ..Done::default() });
    assert_eq!(banks.banks[BankId(2)].earned, 0.0);
    banks.paid_in(&small.look(2), &Done { received: vec![to(0, Why::Interest)], ..Done::default() });
    assert_eq!(banks.banks[BankId(2)].earned, 100.0);
}

#[test]
fn what_a_house_minded_for_others_goes_to_the_next_of_its_town() {
    let small = Small::default();
    for into in [None, Some(2)] {
        // The second sits in the town of the first.
        let mut banks = houses(&[0, 0, 1]);
        let b = &mut banks.banks[BankId(0)];
        b.loans.insert(DealId(5), Note { minded: true, ..Note::default() });
        b.loans.insert(DealId(6), Note::default());
        b.called.push(Called { since: Day(0), left: Coin(ONE), owners: Vec::new(), lenders: Vec::new() });
        goes_over(&mut banks, 0, into);
        banks.hand_over(&small.look(3), BankId(0));
        let has = |n: u32| (banks.banks[BankId(n)].loans.keys().map(|d| d.0).collect::<Vec<_>>(), banks.banks[BankId(n)].called.len());
        assert_eq!(has(1), (vec![5], 1));
        // Its own loans go with its books, and to nobody where these did.
        assert_eq!(has(2), (if into.is_some() { vec![6] } else { Vec::new() }, 0));
    }
}
