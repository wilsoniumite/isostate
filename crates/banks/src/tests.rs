//! What becomes of a house's ledger and lists. No country and no reasons: only the books, and a few houses.

use crate::Banks;
use crate::memory::{Bank, Called, Note};
use base::*;
use board::{Board, Done, GroupLine, LivesOn, Look, Received, Tray};
use books::{BookAct, BookDone, Books, Deal, Kept, Pledge, Terms, Why};
use facts::Catalogue;
use land::Land;
use ways::Ways;

#[derive(Default)]
struct Small { facts: Catalogue, givens: Givens, board: Board, books: Books, land: Land, ways: Ways }

impl Small {
    fn look(&self, day: i32) -> Look<'_> { Look { day: Day(day), facts: &self.facts, givens: &self.givens, board: &self.board, books: &self.books, land: &self.land, ways: &self.ways, chance: Chance::new(1) } }
}

/// What is paid for farmland is a reason of its own when coin comes in.
fn with_farmland() -> Small {
    let mut small = Small::default();
    small.facts.wares.add(facts::Ware::Ground(facts::GroundKind::Farm));
    small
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
    let small = with_farmland();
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
fn whoever_pays_a_neighbour_in_full_has_shown_that_he_can() {
    let mut small = Small::default();
    let [who, lender] = [0, 1].map(|n| Party::Group(GroupId(n)));
    let [from_purse, to_purse] = [who, lender].map(|p| small.books.open_purse(p, TownId(0)));
    let terms = Terms::Loan { kind: facts::LoanKind::Safe, lent: Coin(ONE), owed: Coin(ONE), rate: Price(0), days: 365, against: Pledge::Taxes };
    let deal = Deal { key: Key(7), from: who, from_purse, to: lender, to_purse, terms, since: Day(0), until: Some(Day(365)), every: 30, behind: Coin::NONE, missed: 0, ended: None };
    let BookDone::Agreed(id) = small.books.act(BookAct::Agree(deal), Day(0)) else { panic!("the books refuse a loan") };
    let mut banks = houses(&[0, 1]);
    banks.banks[BankId(1)].loans.insert(id, Note { key: Key(7), minded: true, waits: true, ..Note::default() });
    let mut pays = |paid: i64| {
        banks.kept(&small.look(30), &Done { kept: vec![Kept { deal: id, due: Coin(10), paid: Coin(paid) }], ..Done::default() });
        banks.banks[BankId(1)].loans[&id].waits
    };
    assert!(pays(9), "a part of it shows nothing");
    assert!(!pays(10));
}

#[test]
fn whoever_took_a_family_in_answers_for_what_it_owned() {
    let mut small = Small::default();
    let line = |heir: Option<GroupId>| GroupLine { key: Key::default(), town: TownId(0), lives_on: LivesOn::Business, trade: None, born: 0, gone: heir.map(|_| Day(1)), heir, temper: Default::default(), inside: 0.0, now: Life::default() };
    for heir in [Some(GroupId(1)), None, None] { small.board.groups.add(line(heir)); }
    let [first, second, lender] = [0, 1, 2].map(|n| Party::Group(GroupId(n)));
    // The first has moved in with the second, and has no purse any more.
    let [purse, _] = [second, lender].map(|p| small.books.open_purse(p, TownId(0)));
    small.books.act(BookAct::Coin { purse, coin: Coin(1000 * ONE) }, Day(0));
    let mut banks = houses(&[0]);
    let b = &mut banks.banks[BankId(0)];
    b.called.push(Called { since: Day(0), left: Coin(90 * ONE), owners: vec![(first, 600, Some(Coin(20 * ONE))), (second, 400, Some(Coin(30 * ONE)))], lenders: vec![(lender, 1.0)] });
    let mut tray = Tray::new();
    b.call_in(&small.look(40), BankId(0), &mut tray);
    let asked: Vec<Coin> = tray.book.iter().map(|(_, _, act)| if let BookAct::Pay { from, most, .. } = act { assert_eq!(*from, purse); *most } else { panic!("{act:?}") }).collect();
    assert_eq!(asked, vec![Coin(50 * ONE)]);
    assert_eq!(b.called[0].left, Coin(40 * ONE));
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
        b.refused = Some((Party::Farms(TownId(0)), 0.1));
        b.called.push(Called { since: Day(0), left: Coin(ONE), owners: Vec::new(), lenders: Vec::new() });
        goes_over(&mut banks, 0, into);
        banks.hand_over(&small.look(3), BankId(0));
        let has = |n: u32| (banks.banks[BankId(n)].loans.keys().map(|d| d.0).collect::<Vec<_>>(), banks.banks[BankId(n)].called.len());
        assert_eq!(has(1), (vec![5], 1));
        assert!(banks.banks[BankId(0)].refused.is_none());
        // Its own loans go with its books, and to nobody where these did.
        assert_eq!(has(2), (if into.is_some() { vec![6] } else { Vec::new() }, 0));
    }
}

/// A hundred pounds are owed, and he counts on sixty of them.
fn marked_down() -> (Note, Coin) {
    let mut note = Note::default();
    let lost = note.counts_on(Coin(100 * ONE), Coin(60 * ONE));
    (note, lost)
}

#[test]
fn what_is_paid_beyond_what_was_counted_on_is_lost_no_longer() {
    let pounds = |n: i64| Coin(n * ONE);
    // Paid fifty, and he takes the rest to be good: the forty are back. Or he thinks of the rest as he did: ten of it will come.
    for (good, back) in [(50, 40), (10, 0), (0, -10)] {
        let (mut note, lost) = marked_down();
        assert_eq!(lost, pounds(40));
        assert_eq!(note.good(pounds(50)), pounds(10));
        assert_eq!(note.counts_on(pounds(50), pounds(good)), pounds(-back));
    }
    // Paid eighty: twenty more than he had hoped for, whatever becomes of the rest. The next look does not count them again.
    let (mut note, _) = marked_down();
    assert_eq!(note.counts_on(pounds(20), Coin::NONE), pounds(-20));
    assert_eq!(note.counts_on(pounds(20), Coin::NONE), Coin::NONE);
    // What is let go is no payment.
    let (mut note, _) = marked_down();
    assert_eq!(note.lets_go(pounds(100), pounds(70)), Coin::NONE);
    assert_eq!((note.good(pounds(70)), note.comes_back(pounds(70))), (pounds(60), Coin::NONE));
    assert_eq!(note.lets_go(pounds(70), pounds(50)), pounds(10));
}

#[test]
fn a_debt_that_was_marked_down_and_is_paid_comes_off_what_was_lost() {
    let mut small = Small::default();
    let [who, bank] = [Party::Group(GroupId(0)), Party::Bank(BankId(0))];
    let [from_purse, to_purse] = [who, bank].map(|p| small.books.open_purse(p, TownId(0)));
    small.books.act(BookAct::Coin { purse: from_purse, coin: Coin(100 * ONE) }, Day(0));
    let terms = Terms::Loan { kind: facts::LoanKind::Safe, lent: Coin(100 * ONE), owed: Coin(100 * ONE), rate: Price(0), days: 365, against: Pledge::Taxes };
    let deal = Deal { key: Key(7), from: who, from_purse, to: bank, to_purse, terms, since: Day(0), until: Some(Day(365)), every: 30, behind: Coin::NONE, missed: 0, ended: None };
    let BookDone::Agreed(id) = small.books.act(BookAct::Agree(deal), Day(0)) else { panic!("the books refuse a loan") };
    let mut banks = houses(&[0]);
    let b = &mut banks.banks[BankId(0)];
    b.purse = Some(to_purse);
    let mut note = Note { key: Key(7), ..Note::default() };
    b.loses_on(facts::LoanKind::Safe, note.counts_on(Coin(100 * ONE), Coin(60 * ONE)).to_f64());
    b.loans.insert(id, note);
    assert_eq!(b.lost[0], 40.0);
    // All of it is paid, and the loan has ended before he looks through the ledger again.
    small.books.act(BookAct::Settle { deal: id, coin: Coin(100 * ONE) }, Day(3));
    assert!(small.books.deal(id).ended.is_some());
    b.count(&small.look(4), BankId(0));
    assert_eq!(b.lost[0], 0.0);
    assert!(b.loans.is_empty());
}

#[test]
fn coin_that_partners_bring_is_not_asked_for_twice() {
    let small = with_farmland();
    let mut banks = houses(&[0]);
    let b = &mut banks.banks[BankId(0)];
    (b.door, b.wants, b.put_in, b.asks_until) = (board::Door::Open, Coin(1000 * ONE), Coin(50 * ONE), Some(Day(60)));
    (b.counted.day, b.counted.till) = (Day(30), Coin(50 * ONE));
    let brings = Received { to: Party::Bank(BankId(0)), purse: PurseId(0), from: Party::Group(GroupId(0)), why: Why::Founded, coin: Coin(950 * ONE) };
    banks.paid_in(&small.look(32), &Done { received: vec![brings], ..Done::default() });
    banks.find_founders(&small.look(33), &mut Tray::new());
    let b = &banks.banks[BankId(0)];
    assert_eq!((b.put_in, b.asks_until), (Coin(1000 * ONE), None));
}
