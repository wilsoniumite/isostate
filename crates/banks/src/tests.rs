//! What becomes of a house's ledger and lists. No country and no reasons: only the books, and a few houses.

use crate::Banks;
use crate::memory::{Bank, Called, Note, Waiting, Winding};
use base::*;
use board::{Board, Call, Done, GroupLine, LivesOn, Look, Part, ProjectLine, ProjectState, ProjectWhat, Received, Tray};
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
        banks.kept(&small.look(30), &Done { kept: vec![Kept { deal: id, into: to_purse, due: Coin(10), paid: Coin(paid) }], ..Done::default() });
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

/// A house that shut its doors four years ago and owes nobody anything any more, with a hundred pounds lent on a field that is paid for on its days, and one owner.
fn all_paid() -> (Small, Banks, [PurseId; 3]) {
    let mut small = Small::default();
    let [borrower, owner, bank, other] = [Party::Group(GroupId(0)), Party::Group(GroupId(1)), Party::Bank(BankId(0)), Party::Bank(BankId(1))];
    let [from_purse, theirs, purse, till] = [borrower, owner, bank, other].map(|p| small.books.open_purse(p, TownId(0)));
    for (purse, pounds) in [(purse, 5), (till, 1000)] { small.books.act(BookAct::Coin { purse, coin: Coin(pounds * ONE) }, Day(0)); }
    let promise = |from: Party, from_purse: PurseId, to: Party, to_purse: PurseId, terms: Terms| Deal { key: Key(7), from, from_purse, to, to_purse, terms, since: Day(1400), until: Some(Day(3000)), every: 30, behind: Coin::NONE, missed: 0, ended: None };
    let lent = Terms::Loan { kind: facts::LoanKind::Safe, lent: Coin(100 * ONE), owed: Coin(100 * ONE), rate: Price(0), days: 1600, against: Pledge::Ground(TractId(0)) };
    let BookDone::Agreed(loan) = small.books.act(BookAct::Agree(promise(borrower, from_purse, bank, purse, lent)), Day(1400)) else { panic!("the books refuse a loan") };
    small.books.act(BookAct::Agree(promise(bank, purse, owner, theirs, Terms::Owned { of: bank, parts: 10 })), Day(1400));
    let mut banks = houses(&[0, 1]);
    let b = &mut banks.banks[BankId(0)];
    (b.door, b.purse, b.failed) = (board::Door::Shut, Some(purse), Some(Day(0)));
    b.winding = Some(Winding { since: Day(0), claims: Coin(400 * ONE), ..Winding::default() });
    b.loans.insert(loan, Note { key: Key(7), ..Note::default() });
    b.count(&small.look(1460), BankId(0));
    (small, banks, [purse, theirs, till])
}

/// Coin that goes out of one purse into another by these errands.
fn goes(tray: &Tray, from: PurseId, to: PurseId) -> Coin {
    tray.book.iter().map(|(_, _, act)| match act { BookAct::Pay { from: a, to: b, most, .. } if (*a, *b) == (from, to) => *most, _ => Coin::NONE }).sum()
}

#[test]
fn what_is_left_when_all_are_paid_belongs_to_the_owners() {
    // Another bank takes the borrower over and pays for him, and that is the owner's with what lay in the till.
    let (small, mut banks, [purse, theirs, till]) = all_paid();
    let mut tray = Tray::new();
    let b = &mut banks.banks[BankId(0)];
    b.wind_up(&small.look(1460), BankId(0), Some((BankId(1), till)), &mut tray);
    let price = goes(&tray, till, purse);
    assert!(price.is_some() && b.gone.is_some());
    assert_eq!(goes(&tray, purse, theirs), price + Coin(5 * ONE));
    // Where there is none the borrower pays on, and what he brings is the owner's month by month.
    let (small, mut banks, [purse, theirs, _]) = all_paid();
    let mut tray = Tray::new();
    let b = &mut banks.banks[BankId(0)];
    b.wind_up(&small.look(1460), BankId(0), None, &mut tray);
    assert!(b.gone.is_none() && !tray.book.iter().any(|(_, _, act)| matches!(act, BookAct::WriteOff { .. })));
    assert_eq!(goes(&tray, purse, theirs), Coin(5 * ONE));
}

#[test]
fn a_house_that_was_closed_by_hand_does_not_open_again() {
    // One that has failed means to open again, but not if its town ends after that.
    for (fails, closed) in [(true, false), (false, true), (true, true)] {
        let mut small = Small::default();
        let [bank, saver] = [Party::Bank(BankId(0)), Party::Group(GroupId(0))];
        let [purse, theirs] = [bank, saver].map(|p| small.books.open_purse(p, TownId(0)));
        small.books.act(BookAct::Coin { purse, coin: Coin(500 * ONE) }, Day(0));
        small.books.act(BookAct::Coin { purse: theirs, coin: Coin(100 * ONE) }, Day(0));
        let saves = Deal { key: Key(7), from: bank, from_purse: purse, to: saver, to_purse: theirs, terms: Terms::Savings { owed: Coin(100 * ONE) }, since: Day(0), until: None, every: 30, behind: Coin::NONE, missed: 0, ended: None };
        small.books.act(BookAct::Agree(saves), Day(0));
        let mut banks = houses(&[0]);
        (banks.banks[BankId(0)].door, banks.banks[BankId(0)].purse) = (board::Door::Open, Some(purse));
        banks.banks[BankId(0)].count(&small.look(10), BankId(0));
        let mut tray = Tray::new();
        if fails { banks.banks[BankId(0)].shuts(&small.look(10), BankId(0), true, Said::new("banks.shut.no_coin"), &mut tray); }
        if closed { assert!(banks.merge(&small.look(10), BankId(0), None, &mut tray)); }
        // And only of one that has failed the paper says so.
        assert_eq!(tray.tells[0].said.word.0, if fails { "banks.shut" } else { "banks.closed" });
        for (_, _, act) in std::mem::take(&mut tray.book) { small.books.act(act, Day(10)); }
        let b = &mut banks.banks[BankId(0)];
        b.count(&small.look(40), BankId(0));
        b.wind_up(&small.look(40), BankId(0), None, &mut tray);
        assert_eq!(b.door, if closed { board::Door::Shut } else { board::Door::Open });
        // And nobody waits two years for what lies there.
        assert_eq!(tray.book.iter().any(|(_, _, act)| matches!(act, BookAct::PayOut { .. })), closed);
    }
}

#[test]
fn owners_of_the_farms_answer_for_what_the_land_did_not_cover() {
    let mut small = with_farmland();
    let [farms, owner, bank] = [Party::Farms(TownId(0)), Party::Group(GroupId(0)), Party::Bank(BankId(0))];
    let [from_purse, to_purse, _] = [farms, owner, bank].map(|p| small.books.open_purse(p, TownId(0)));
    let share = Deal { key: Key(7), from: farms, from_purse, to: owner, to_purse, terms: Terms::Owned { of: farms, parts: 10 }, since: Day(0), until: None, every: 30, behind: Coin::NONE, missed: 0, ended: None };
    small.books.act(BookAct::Agree(share), Day(0));
    let mut banks = houses(&[0]);
    let told = Call::NotPaid { who: farms, to: bank, lost: Coin(30 * ONE), lent: Some(facts::LoanKind::Safe) };
    banks.hear(&small.look(2), &Done { calls: vec![told], ..Done::default() }, &mut Tray::new());
    let called = &banks.banks[BankId(0)].called;
    assert_eq!((called.len(), called[0].left, called[0].lenders.as_slice()), (1, Coin(30 * ONE), &[(bank, 1.0)][..]));
}

#[test]
fn what_owners_pay_comes_off_the_loans_on_which_it_was_lost() {
    let small = with_farmland();
    let look = small.look(40);
    let mut banks = houses(&[0]);
    let b = &mut banks.banks[BankId(0)];
    b.door = board::Door::Open;
    b.lived.risks(look.givens, look.day, judging::On::Safe, 0.0, 60.0);
    b.loses_on(facts::LoanKind::Safe, 20.0);
    b.loses_on(facts::LoanKind::Venture, 30.0);
    let mut pays = |pounds: i64| {
        let called = Received { to: Party::Bank(BankId(0)), purse: PurseId(0), from: Party::Group(GroupId(0)), why: Why::Called, coin: Coin(pounds * ONE) };
        banks.paid_in(&look, &Done { received: vec![called], ..Done::default() });
        banks.banks[BankId(0)].lost
    };
    assert_eq!(pays(50), [-30.0, 30.0]);
    assert_eq!(pays(40), [-60.0, 20.0]);
}

/// A hall for two hundred pounds that is being built in the second town, or is finished, for somebody.
fn hall(small: &mut Small, for_whom: Party, state: ProjectState) -> ProjectId {
    let what = ProjectWhat::Public { build: BuildId(0), size: 1.0 };
    small.board.projects.add(ProjectLine { key: Key(9), for_whom, town: TownId(1), what, site: None, since: Day(0), risen: Some(Day(0)), ready: Day(70), share_done: 0.0, bill: Coin(200 * ONE), spent: Coin::NONE, a_year: ByYear::NONE, hands: 0.0, state })
}

/// A loan of ten pounds to somebody, with nothing to pay back yet.
fn lent(small: &mut Small, [from, to]: [Party; 2], [from_purse, to_purse]: [PurseId; 2], against: Pledge) -> DealId {
    let terms = Terms::Loan { kind: facts::LoanKind::Safe, lent: Coin(10 * ONE), owed: Coin(10 * ONE), rate: Price(0), days: 3650, against };
    let deal = Deal { key: Key(7), from, from_purse, to, to_purse, terms, since: Day(0), until: None, every: 30, behind: Coin::NONE, missed: 0, ended: None };
    let BookDone::Agreed(id) = small.books.act(BookAct::Agree(deal), Day(0)) else { panic!("the books refuse a loan") };
    id
}

#[test]
fn a_plan_in_another_town_is_paid_what_it_was_promised() {
    let mut small = Small::default();
    let p = hall(&mut small, Party::Firm(FirmId(0)), ProjectState::Rising);
    let (bank, site) = (Party::Bank(BankId(0)), Party::Project(p));
    let [till, with_him, builders] = [(bank, 0), (bank, 1), (site, 1)].map(|(who, town)| small.books.open_purse(who, TownId(town)));
    for (purse, pounds) in [(till, 500), (with_him, 20)] { small.books.act(BookAct::Coin { purse, coin: Coin(pounds * ONE) }, Day(0)); }
    let id = lent(&mut small, [site, bank], [builders, with_him], Pledge::Project(p));
    let mut banks = houses(&[0]);
    let b = &mut banks.banks[BankId(0)];
    (b.door, b.purse) = (board::Door::Open, Some(till));
    b.loans.insert(id, Note { key: Key(7), read: true, project: Some(p), most: Coin(300 * ONE), ..Note::default() });
    let mut tray = Tray::new();
    b.keep_promises(&small.look(10), BankId(0), &Waiting::default(), &mut tray);
    for (_, _, act) in tray.book { small.books.act(act, Day(10)); }
    assert_eq!([builders, with_him, till].map(|p| small.books.coin(p)), [Coin(200 * ONE), Coin::NONE, Coin(320 * ONE)]);
}

#[test]
fn a_road_for_the_state_is_promised_its_bill_and_not_all_taxes() {
    let mut small = Small::default();
    let p = hall(&mut small, Party::State, ProjectState::Rising);
    let bill = small.board.projects[p].bill;
    let (bank, site) = (Party::Bank(BankId(0)), Party::Project(p));
    let [till, builders] = [bank, site].map(|who| small.books.open_purse(who, TownId(0)));
    // It asked twice for the coin of a quarter, and nothing of that is spent yet.
    let mut banks = houses(&[0]);
    let b = &mut banks.banks[BankId(0)];
    for _ in 0..2 {
        let id = lent(&mut small, [site, bank], [builders, till], Pledge::Taxes);
        b.loans.insert(id, Note { key: Key(7), read: true, project: Some(p), most: Coin(1_000_000 * ONE), ..Note::default() });
    }
    assert_eq!(b.promises(&small.look(10)), bill);
    small.books.act(BookAct::Coin { purse: builders, coin: Coin(20 * ONE) }, Day(0));
    assert_eq!(b.promises(&small.look(10)), bill - Coin(20 * ONE));
    small.board.projects[p].state = ProjectState::Finished;
    assert_eq!(b.promises(&small.look(10)), Coin::NONE);
}

#[test]
fn a_plan_in_another_town_waits_for_those_at_the_counter() {
    // Savers ask for forty pounds. The till has a hundred of silver and may write a thousand in notes; or it has ten, and somebody with fifty is out.
    for (silver, out, notes, [builds, left_with_him, left]) in [(100, 0, 1000, [60, 0, 40]), (10, 50, 0, [20, 30, 10])] {
        let mut small = Small::default();
        let p = hall(&mut small, Party::Firm(FirmId(0)), ProjectState::Rising);
        let (bank, site) = (Party::Bank(BankId(0)), Party::Project(p));
        let [till, with_him, builders] = [(bank, 0), (bank, 1), (site, 1)].map(|(who, town)| small.books.open_purse(who, TownId(town)));
        for (purse, pounds) in [(till, silver), (with_him, out)] { small.books.act(BookAct::Coin { purse, coin: Coin(pounds * ONE) }, Day(0)); }
        small.books.act(BookAct::Paper { bank: BankId(0), till, most: Coin(notes * ONE), passes: vec![TownId(0)] }, Day(0));
        let id = lent(&mut small, [site, bank], [builders, with_him], Pledge::Project(p));
        let mut banks = houses(&[0]);
        let b = &mut banks.banks[BankId(0)];
        (b.door, b.purse, b.counted.claims) = (board::Door::Open, Some(till), Coin(40 * ONE));
        b.loans.insert(id, Note { key: Key(7), read: true, project: Some(p), most: Coin(300 * ONE), ..Note::default() });
        let mut tray = Tray::new();
        b.keep_promises(&small.look(10), BankId(0), &Waiting::default(), &mut tray);
        for (_, _, act) in tray.book { small.books.act(act, Day(10)); }
        assert_eq!([builders, with_him, till].map(|p| small.books.coin(p)), [builds, left_with_him, left].map(|n| Coin(n * ONE)));
    }
}

#[test]
fn silver_for_a_plan_in_another_town_is_fetched_although_notes_could_be_written() {
    let mut small = Small::default();
    let p = hall(&mut small, Party::Firm(FirmId(0)), ProjectState::Rising);
    let (bank, other, site) = (Party::Bank(BankId(0)), Party::Bank(BankId(1)), Party::Project(p));
    let [till, with_him, builders, theirs] = [(bank, 0), (bank, 1), (site, 1), (other, 2)].map(|(who, town)| small.books.open_purse(who, TownId(town)));
    for (purse, pounds) in [(till, 550), (with_him, 20)] { small.books.act(BookAct::Coin { purse, coin: Coin(pounds * ONE) }, Day(0)); }
    small.books.act(BookAct::Paper { bank: BankId(0), till, most: Coin(1000 * ONE), passes: vec![TownId(0)] }, Day(0));
    let keeps = Deal { key: Key(8), from: other, from_purse: theirs, to: bank, to_purse: till, terms: Terms::Savings { owed: Coin(500 * ONE) }, since: Day(0), until: None, every: 30, behind: Coin::NONE, missed: 0, ended: None };
    small.books.act(BookAct::Agree(keeps), Day(0));
    let id = lent(&mut small, [site, bank], [builders, with_him], Pledge::Project(p));
    let mut banks = houses(&[0, 2]);
    let b = &mut banks.banks[BankId(0)];
    (b.door, b.purse) = (board::Door::Open, Some(till));
    b.loans.insert(id, Note { key: Key(7), read: true, project: Some(p), most: Coin(300 * ONE), ..Note::default() });
    for (day, builds) in [(10, 70), (17, 200)] {
        let mut tray = Tray::new();
        let goes = b.keep_promises(&small.look(day), BankId(0), &Waiting::default(), &mut tray);
        b.call_home(&small.look(day), BankId(0), &goes, &mut tray);
        for (_, _, act) in tray.book { small.books.act(act, Day(day)); }
        assert_eq!(small.books.coin(builders), Coin(builds * ONE));
    }
}

#[test]
fn an_attorney_takes_nothing_for_what_goes_back() {
    let mut small = Small::default();
    let [council, lender, attorney] = [Party::Council(TownId(0)), Party::Group(GroupId(0)), Party::Bank(BankId(0))];
    let [town, theirs, office] = [council, lender, attorney].map(|p| small.books.open_purse(p, TownId(0)));
    // A council that takes no taxes has none to pledge.
    let id = lent(&mut small, [council, lender], [town, theirs], Pledge::Taxes);
    let mut banks = houses(&[0]);
    let b = &mut banks.banks[BankId(0)];
    b.purse = Some(office);
    let mut tray = Tray::new();
    b.minds(&small.look(0), BankId(0), id, &mut tray);
    assert!(tray.book.iter().any(|(_, _, act)| matches!(act, BookAct::End { deal } if *deal == id)));
    assert_eq!(goes(&tray, town, office), Coin::NONE);
}

#[test]
fn taxes_are_promised_once() {
    let mut small = Small::default();
    let council = Party::Council(TownId(1));
    let [done, rises] = [ProjectState::Finished, ProjectState::Rising].map(|state| hall(&mut small, council, state));
    let (bank, site) = (Party::Bank(BankId(0)), Party::Project(rises));
    let [till, town, builders] = [bank, council, site].map(|who| small.books.open_purse(who, TownId(1)));
    let id = lent(&mut small, [council, bank], [town, till], Pledge::Taxes);
    let mut banks = houses(&[1]);
    let b = &mut banks.banks[BankId(0)];
    (b.door, b.purse) = (board::Door::Open, Some(till));
    // What it was lent for is a road, and that is finished.
    b.loans.insert(id, Note { key: Key(7), read: true, project: Some(done), becomes: Some(Pledge::Link(LinkId(0))), over: true, ..Note::default() });
    let mut tray = Tray::new();
    b.keep_promises(&small.look(10), BankId(0), &Waiting::default(), &mut tray);
    for (_, _, act) in tray.book { small.books.act(act, Day(10)); }
    assert!(small.books.deal(id).until.is_some() && b.loans[&id].project.is_none());
    // Whoever comes for the next one is told of it, and the town itself of what the next one owes, whoever lent that.
    assert_eq!(crate::papers::on_taxes(&small.look(11), site, None), Coin(10 * ONE));
    lent(&mut small, [site, Party::Group(GroupId(0))], [builders, town], Pledge::Taxes);
    assert_eq!(crate::papers::on_taxes(&small.look(11), council, None), Coin(10 * ONE));
}

#[test]
fn of_two_halls_that_borrow_on_one_day_the_first_keeps_what_it_has() {
    let mut small = with_farmland();
    let council = Party::Council(TownId(0));
    let sites = [0, 1].map(|_| Party::Project(hall(&mut small, council, ProjectState::Rising)));
    let bank = Party::Bank(BankId(0));
    let [till, first, second] = [bank, sites[0], sites[1]].map(|who| small.books.open_purse(who, TownId(0)));
    // Its taxes bear fifteen pounds, and each has been lent ten this morning.
    let years = small.look(0).given(&crate::given::TAX_YEARS);
    small.board.councils.add(board::CouncilLine { brings: ByYear::of(Coin::from_f64(15.0 / years)), ..Default::default() });
    let loans = [(sites[0], first), (sites[1], second)].map(|(site, purse)| lent(&mut small, [site, bank], [purse, till], Pledge::Taxes));
    let mut banks = houses(&[0]);
    let b = &mut banks.banks[BankId(0)];
    b.purse = Some(till);
    let back = loans.map(|id| {
        b.loans.insert(id, Note { key: Key(7), ..Note::default() });
        b.read_papers(&small.look(0), BankId(0), id, &mut Tray::new()).to_f64().round()
    });
    assert_eq!(back, [0.0, 5.0]);
}

#[test]
fn a_bill_that_goes_back_costs_the_bank_nothing() {
    for passed_on in [true, false] {
        let mut small = Small::default();
        let [debtor, seller, bank] = [Party::Works(WorksId(0)), Party::Merchant(MerchantId(0)), Party::Bank(BankId(0))];
        let [from_purse, _, to_purse] = [debtor, seller, bank].map(|p| small.books.open_purse(p, TownId(0)));
        let terms = Terms::Trust { owed: Coin(10 * ONE), good: GoodId(0), backs: if passed_on { vec![seller] } else { Vec::new() } };
        let bill = Deal { key: Key(7), from: debtor, from_purse, to: bank, to_purse, terms, since: Day(0), until: Some(Day(30)), every: 30, behind: Coin::NONE, missed: 0, ended: None };
        let BookDone::Agreed(id) = small.books.act(BookAct::Agree(bill), Day(0)) else { panic!("the books refuse a bill") };
        let mut banks = houses(&[0]);
        let b = &mut banks.banks[BankId(0)];
        b.loans.insert(id, Note { key: Key(7), ..Note::default() });
        // Nobody pays it on its day, and a month later the merchant who passed it on owes it.
        small.books.fall_due(Day(30));
        b.look_through(&small.look(35), BankId(0), &mut Tray::new());
        assert_eq!(b.lost[0], if passed_on { 0.0 } else { 10.0 });
        small.books.fall_due(Day(60));
        assert_eq!(small.books.deal(id).to, if passed_on { seller } else { bank });
    }
}

#[test]
fn a_loss_is_measured_by_what_was_there_before_it() {
    let small = Small::default();
    let look = small.look(40);
    let mut banks = houses(&[0]);
    let b = &mut banks.banks[BankId(0)];
    // Of ten thousand it has three left, and counts only those as put in when it looks for partners.
    (b.door, b.counted.till, b.put_in) = (board::Door::Open, Coin(3000 * ONE), Coin(3000 * ONE));
    b.lived.risks(look.givens, look.day, judging::On::Safe, 0.0, 6000.0);
    b.loses_on(facts::LoanKind::Venture, 1000.0);
    assert_eq!(b.had(look.givens, look.day), 10_000.0);
    // When its doors are shut and nothing is left, what it had is as much as is still told of it, and no dead house is heard for ever.
    (b.door, b.counted.till, b.put_in) = (board::Door::Shut, Coin::NONE, Coin::NONE);
    assert_eq!(b.had(look.givens, look.day), 6000.0);
    assert!(b.had(look.givens, Day(40 + 100 * 365)) < 1.0);
}

#[test]
fn partners_of_a_bank_that_never_opened_have_their_coin_back_when_its_town_ends() {
    let mut small = with_farmland();
    let [house, next, partner] = [Party::Bank(BankId(0)), Party::Bank(BankId(1)), Party::Group(GroupId(0))];
    let [purse, till, theirs] = [house, next, partner].map(|p| small.books.open_purse(p, TownId(0)));
    small.books.act(BookAct::Coin { purse, coin: Coin(103 * ONE) }, Day(0));
    let share = Deal { key: Key(7), from: house, from_purse: purse, to: partner, to_purse: theirs, terms: Terms::Owned { of: house, parts: 10 }, since: Day(0), until: None, every: 30, behind: Coin::NONE, missed: 0, ended: None };
    small.books.act(BookAct::Agree(share), Day(0));
    let mut banks = houses(&[0, 1]);
    banks.banks[BankId(1)].purse = Some(till);
    let b = &mut banks.banks[BankId(0)];
    (b.purse, b.asks_until, b.wants, b.put_in) = (Some(purse), Some(Day(60)), Coin(500 * ONE), Coin(100 * ONE));
    let mut tray = Tray::new();
    banks.hear(&small.look(20), &Done { calls: vec![Call::TownGone { town: TownId(0), into: Some(TownId(1)) }], ..Done::default() }, &mut tray);
    for (_, _, act) in tray.book { small.books.act(act, Day(21)); }
    // Three pounds of it were his own.
    assert_eq!([purse, theirs, till].map(|p| small.books.coin(p)), [Coin::NONE, Coin(100 * ONE), Coin(3 * ONE)]);
}

#[test]
fn whoever_is_called_on_for_two_debts_spares_his_coin_once() {
    let mut small = Small::default();
    let [owner, lender] = [Party::Firm(FirmId(0)), Party::Merchant(MerchantId(0))];
    let [purse, _] = [owner, lender].map(|p| small.books.open_purse(p, TownId(0)));
    small.books.act(BookAct::Coin { purse, coin: Coin(50 * ONE) }, Day(0));
    let mut banks = houses(&[0]);
    let b = &mut banks.banks[BankId(0)];
    for _ in 0..2 { b.called.push(Called { since: Day(0), left: Coin(40 * ONE), owners: vec![(owner, 10, None)], lenders: vec![(lender, 1.0)] }); }
    b.call_in(&small.look(40), BankId(0), &mut Tray::new());
    // The first is paid, and what he could not pay of the second is still asked of him.
    assert_eq!(b.called.iter().map(|c| c.left).collect::<Vec<_>>(), vec![Coin(30 * ONE)]);
}

#[test]
fn owners_of_the_farms_are_not_asked_for_what_the_land_is_taken_for() {
    let (land, barn) = (Pledge::Ground(TractId(0)), Pledge::Goods(StoreId(0)));
    // By whom it was lent and on what: whether owners are called on today, and whether the lender is told today what he has lost.
    for (of_bank, against, called, told) in [(true, land, false, false), (false, land, false, false), (true, barn, true, false), (false, barn, false, true)] {
        let mut small = Small::default();
        let [farms, owner, bank] = [Party::Farms(TownId(0)), Party::Group(GroupId(0)), Party::Bank(BankId(0))];
        let lender = if of_bank { bank } else { Party::Group(GroupId(1)) };
        let [from_purse, theirs, purse, to_purse] = [farms, owner, bank, lender].map(|p| small.books.open_purse(p, TownId(0)));
        let promise = |to: Party, to_purse: PurseId, terms: Terms| Deal { key: Key(7), from: farms, from_purse, to, to_purse, terms, since: Day(0), until: Some(Day(365)), every: 30, behind: Coin::NONE, missed: 0, ended: None };
        small.books.act(BookAct::Agree(promise(owner, theirs, Terms::Owned { of: farms, parts: 10 })), Day(0));
        let lent = Terms::Loan { kind: facts::LoanKind::Safe, lent: Coin(100 * ONE), owed: Coin(100 * ONE), rate: Price(0), days: 365, against };
        let BookDone::Agreed(id) = small.books.act(BookAct::Agree(promise(lender, to_purse, lent)), Day(0)) else { panic!("the books refuse a loan") };
        // They have nothing when the first part of it falls due.
        small.books.fall_due(Day(30));
        let mut banks = houses(&[0]);
        let b = &mut banks.banks[BankId(0)];
        (b.door, b.purse) = (board::Door::Open, Some(purse));
        b.loans.insert(id, Note { key: Key(7), minded: !of_bank, ..Note::default() });
        let mut tray = Tray::new();
        b.look_into(&small.look(31), BankId(0), &[], &mut tray);
        let taken: Coin = tray.calls.iter().map(|c| if let Call::GroundTaken { by, coin, .. } = c { assert_eq!(*by, lender); *coin } else { Coin::NONE }).sum();
        assert_eq!(taken, if against == land { Coin(100 * ONE) } else { Coin::NONE });
        assert_eq!(b.called.iter().map(|c| c.left).sum::<Coin>(), if called { Coin(100 * ONE) } else { Coin::NONE });
        assert_eq!(tray.calls.iter().any(|c| matches!(c, Call::NotPaid { .. })), told);
    }
}
