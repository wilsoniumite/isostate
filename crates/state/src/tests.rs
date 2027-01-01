//! What a hall does with its wishes and with its coin. No country: only a hall, a few pages of the board and the books.

use crate::build::{Sum, hears, saving, think};
use crate::chores::Reach;
use crate::council::Council;
use crate::hall::{Hall, Place, Raises, Wish, Wished};
use crate::laws::InForce;
use crate::sums::{self, Kind};
use crate::{State, services, treasury};
use base::*;
use board::{Board, Call, Done, Look, TownWork, TownWorkWhat, Tray};
use books::{BookAct, Books, Deal, Pledge, Terms, Why};

#[derive(Default)]
struct Small { facts: facts::Catalogue, givens: Givens, board: Board, books: Books, land: land::Land, ways: ways::Ways }

impl Small {
    fn look(&self) -> Look<'_> { Look { day: Day(0), facts: &self.facts, givens: &self.givens, board: &self.board, books: &self.books, land: &self.land, ways: &self.ways, chance: Chance::new(1) } }
}

const TOWN: TownId = TownId(0);

/// A hall that wishes for a house of 42 pounds, has laid by for it, and would give four pounds a year for having it.
fn wishes(paid: f64) -> (Hall, Sum) {
    let what = Wished::House { service: 0, build: BuildId(0), size: 1.0 };
    let hall = Hall { wish: Some(Wish { what, cost: 42.0, paid, since: Day(0) }), laid_by: 12.6, ..Hall::new(Party::Council(TOWN), Key(1), TOWN) };
    (hall, Sum { what, worth: 4.0, cost: 42.0, keeps: 1.0 })
}

#[test]
fn a_wish_that_costs_a_thousand_times_as_much_is_gone_the_same_day() {
    let (small, mut tray) = (Small::default(), Tray::new());
    let look = small.look();
    let (mut hall, sum) = wishes(0.0);
    let laid_by_in_a_year = saving(&hall, &look);
    assert!(laid_by_in_a_year > 0.0);
    assert!(!hears(&mut hall, &look, &mut tray, Some(sum), 42_000.0, 12.6));
    assert!(hall.wish.is_none());
    // The rate is what is laid by for it and what the chest has too little: both are less.
    assert_eq!((saving(&hall, &look), hall.laid_by), (0.0, 0.0));
    assert_eq!(tray.tells.len(), 1);
}

#[test]
fn a_wish_that_is_a_little_dearer_is_saved_for_with_the_true_sum() {
    let (small, mut tray) = (Small::default(), Tray::new());
    let (mut hall, sum) = wishes(0.0);
    assert!(!hears(&mut hall, &small.look(), &mut tray, Some(sum), 45.0, 12.6));
    assert_eq!((hall.wish.as_ref().map(|w| w.cost), hall.laid_by), (Some(45.0), 12.6));
    let (_, sum) = wishes(0.0);
    assert!(hears(&mut hall, &small.look(), &mut tray, Some(sum), 45.0, 14.0));
}

#[test]
fn what_the_law_orders_stays_ordered() {
    let (small, mut tray) = (Small::default(), Tray::new());
    let (mut hall, sum) = wishes(1.0);
    assert!(!hears(&mut hall, &small.look(), &mut tray, Some(sum), 42_000.0, 12.6));
    assert_eq!(hall.wish.map(|w| w.cost), Some(42_000.0));
}

#[test]
fn a_quay_that_has_become_dear_is_dropped_when_the_hall_thinks_again() {
    let mut small = Small::default();
    let quay = |cost: f64| TownWork { town: TOWN, what: TownWorkWhat::Quay, cost: Coin::from_f64(cost), gains: ByYear::of(Coin::from_f64(100.0)), since: Day(0) };
    let mut hall = Hall::new(Party::Council(TOWN), Key(1), TOWN);
    for (cost, wished) in [(500.0, true), (800.0, true), (500_000.0, false), (500.0, true)] {
        small.board.town_works = vec![quay(cost)];
        think(&mut hall, &small.look(), &InForce::default(), &Reach::default());
        assert_eq!(hall.wish.as_ref().map(|w| w.cost), wished.then_some(cost), "at {cost} pounds");
        if wished { hall.laid_by = 100.0; } else { assert_eq!(hall.laid_by, 0.0); }
    }
}

/// A chest from which a hall lays out a hundred pounds a year, and what it has to raise.
fn raises(look: &Look, hall: &Hall, lies: f64) -> Raises { Raises::new(look, hall, 100.0, 100.0, lies) }

#[test]
fn what_lies_there_beyond_a_year_goes_back_and_no_more_than_that() {
    let small = Small::default();
    let look = small.look();
    let mut hall = Hall::new(Party::Council(TOWN), Key(1), TOWN);
    // A year and the months in hand are its own.
    let least = raises(&look, &hall, 0.0).all();
    let mut lies = least;
    hall.gives_back(&look, &raises(&look, &hall, lies), 0.0, 1.0);
    assert_eq!(hall.back, 0.0);
    // Its woods bring as much as it lays out, month by month, so nothing of the hoard is needed but the months in hand.
    hall.took.add(Why::Rent, 100.0);
    lies += 1000.0;
    let mut given = 0.0;
    for _ in 0..120 {
        hall.gives_back(&look, &raises(&look, &hall, lies), 0.0, 0.5);
        // Three groups of its people come by in the month.
        let month: f64 = [20.0, 30.0, 50.0].iter().map(|heads| hall.hands_back(*heads, 100.0)).sum();
        lies -= month;
        given += month;
    }
    assert!((lies - (least - 100.0)).abs() < 1.0, "{lies} pounds are left of {}", least + 1000.0);
    assert!(given <= 1100.0 + 1e-6);
    // What a town waits for stays there.
    hall.back = 0.0;
    hall.gives_back(&look, &raises(&look, &hall, least + 400.0), 600.0, 1.0);
    assert_eq!(hall.back, 0.0);
}

#[test]
fn whoever_owes_pays_that_back_before_he_gives_anything() {
    let mut small = Small::default();
    let [me, lender] = [Party::Council(TOWN), Party::State];
    let [from_purse, to_purse] = [me, lender].map(|p| small.books.open_purse(p, TOWN));
    let terms = Terms::Loan { kind: facts::LoanKind::Safe, lent: Coin(300 * ONE), owed: Coin(300 * ONE), rate: Price(0), days: 3650, against: Pledge::Taxes };
    let deal = Deal { key: Key(7), from: me, from_purse, to: lender, to_purse, terms, since: Day(0), until: Some(Day(3650)), every: 30, behind: Coin::NONE, missed: 0, ended: None };
    small.books.act(BookAct::Agree(deal), Day(0));
    let look = small.look();
    let mut hall = Hall::new(me, Key(1), TOWN);
    let over = 200.0;
    let raises = raises(&look, &hall, raises(&look, &hall, 0.0).all() + over);
    hall.gives_back(&look, &raises, 0.0, 1.0);
    assert_eq!(hall.back, 0.0);
    let mut tray = Tray::new();
    hall.pays_back(&look, &mut tray, -raises.all());
    assert!(matches!(tray.book[..], [(who, _, BookAct::Settle { coin, .. })] if who == me && (coin.to_f64() - over).abs() < 1e-3), "{:?}", tray.book);
}

#[test]
fn what_a_town_pays_on_its_loan_is_part_interest() {
    let mut small = Small::default();
    let [town, me] = [Party::Council(TOWN), Party::State];
    let [from_purse, to_purse] = [town, me].map(|p| small.books.open_purse(p, TOWN));
    let terms = Terms::Loan { kind: facts::LoanKind::Safe, lent: Coin(400 * ONE), owed: Coin(400 * ONE), rate: Price::from_f64(0.05), days: 3650, against: Pledge::Taxes };
    small.books.act(BookAct::Agree(Deal { key: Key(7), from: town, from_purse, to: me, to_purse, terms, since: Day(0), until: Some(Day(3650)), every: 30, behind: Coin::NONE, missed: 0, ended: None }), Day(0));
    let mut hall = Hall::new(me, Key(1), TOWN);
    // All of it comes under one name.
    hall.took.add(Why::Repaid, 50.0);
    assert!((hall.brings_itself(&small.books) - 20.0).abs() < 1e-6);
}

/// A government that needs a thousand pounds a year, and what it takes at its level of today under other numbers of the law.
fn governs() -> State {
    let mut s = State { stands: true, level: 0.25, ..State::default() };
    s.hall = Hall { need: 1000.0, ..Hall::new(Party::State, Key(1), TOWN) };
    s.sums.kinds[0] = Kind { heads: 1000.0, taxed_wages: 10_000.0, bought: 15_000.0, ..Kind::default() };
    s
}

#[test]
fn a_court_that_was_there_before_the_government_becomes_its_own() {
    let small = Small::default();
    let mut s = governs();
    s.hall.purse = Some(PurseId(0));
    let mut c = Council::new(&small.look(), TOWN);
    for (n, key) in ["court", "school"].into_iter().enumerate() {
        let Some(service) = services::Service::find(key) else { continue };
        c.hall.places.push(Place { service: service as u8, build: BuildId(0), site: SiteId(n as u32), size: 1.0, built: 1800, cost: 0.0, upkeep: 0.0, recipe: None, without: Vec::new() });
    }
    s.councils.add(c);
    let mut tray = Tray::new();
    treasury::takes_over(&mut s, &mut tray);
    let sites = |h: &Hall| h.places.iter().map(|p| p.site.0).collect::<Vec<_>>();
    assert_eq!((sites(&s.hall), sites(&s.councils[TOWN].hall), tray.ground.len()), (vec![0], vec![1], 1));
}

#[test]
fn a_law_that_writes_other_numbers_takes_no_more_than_the_day_before() {
    let small = Small::default();
    let look = small.look();
    let takes = |s: &State, force: &InForce| sums::laid(&s.sums, force, &s.wide).iter().map(|l| l.brings(&look, s.level)).sum::<f64>();
    let was = InForce { tax_pay: 0.04, tax_sales: 0.07, ..InForce::default() };
    // "Twice of each is the same as once of each" (facts/laws.toml).
    let (mut s, twice) = (governs(), InForce { tax_pay: 0.08, tax_sales: 0.14, ..was });
    treasury::shared_anew(&mut s, &look, &was, &twice);
    assert!((s.level - 0.125).abs() < 1e-9, "{}", s.level);
    // And whoever takes more of every pay takes less of what is bought.
    let (mut s, other) = (governs(), InForce { tax_pay: 0.15, ..was });
    let before = takes(&s, &was);
    treasury::shared_anew(&mut s, &look, &was, &other);
    assert!((takes(&s, &other) / before - 1.0).abs() < 0.05, "{} pounds after {before}", takes(&s, &other));
    // So it is too while the chest is so full that the taxes are on their way down to nothing: a law does not end them from one day to the next.
    let (mut s, before) = (governs(), takes(&governs(), &was));
    s.at_mint = 5000.0;
    treasury::shared_anew(&mut s, &look, &was, &twice);
    assert!((takes(&s, &twice) / before - 1.0).abs() < 1e-9, "{} pounds after {before}", takes(&s, &twice));
    // But where nothing was taxed there is nothing to go by, and the first tax brings what is needed.
    let (mut s, none) = (governs(), InForce::default());
    treasury::shared_anew(&mut s, &look, &none, &was);
    assert!(takes(&s, &was) >= 1000.0, "{}", takes(&s, &was));
}

#[test]
fn what_lies_in_a_chest_on_the_first_day_is_no_silver() {
    let small = Small::default();
    let mut s = governs();
    let coin = board::Received { to: Party::State, purse: PurseId(0), from: Party::Nobody, why: Why::Founded, coin: Coin(300 * ONE) };
    s.received(&small.look(), &Done { received: vec![coin], ..Done::default() });
    assert_eq!(s.hall.took.sum(), 0.0);
    // But what was at the mint yesterday is.
    s.at_mint = 300.0;
    s.received(&small.look(), &Done { received: vec![coin], ..Done::default() });
    assert_eq!(s.hall.took.sum(), 300.0);
}

#[test]
fn bread_that_a_family_owes_is_no_firms_debt() {
    let small = Small::default();
    let mut passed = crate::passed::Passed::default();
    let call = |who| Call::NotPaid { who, to: Party::Merchant(MerchantId(0)), lost: Coin(5 * ONE), lent: None };
    passed.hear(&small.look(), &Done { calls: vec![call(Party::Group(GroupId(0)))], ..Done::default() });
    assert_eq!(passed.lost.iter().sum::<f64>(), 0.0);
    passed.hear(&small.look(), &Done { calls: vec![call(Party::Firm(FirmId(0)))], ..Done::default() });
    assert_eq!(passed.lost.iter().sum::<f64>(), 5.0);
    // The great farm is held in parts as a firm is.
    passed.hear(&small.look(), &Done { calls: vec![call(Party::Farms(TOWN))], ..Done::default() });
    assert!(passed.lost.iter().sum::<f64>() > 9.9);
}
