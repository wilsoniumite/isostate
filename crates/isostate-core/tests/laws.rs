//! The laws (docs/rules/laws.md) in a played game: the rent dividend's ends
//! are the two old answers to the bit, a part between keeps the money whole,
//! the owners' row for all the rent by head is the year's rent in the books,
//! and the year and the who of a law follow the edits and the book.
#![allow(non_snake_case)]

use isostate_core::edits::Edit;
use isostate_core::laws::{self, By, Who};
use isostate_core::save::{self, Game, Order};
use serde_json::json;

fn edit(g: &mut Game, name: &str, value: serde_json::Value) {
    g.give(Order::ByHand { edit: Edit::Rule { name: name.into(), value } }).unwrap_or_else(|e| panic!("{name}: {e}"));
}

fn years(g: &mut Game, n: usize) {
    for _ in 0..n {
        g.year().unwrap();
        g.turn();
    }
}

#[test]
fn all_the_rent_by_head_is_the_commons_to_the_bit() {
    let (mut a, mut b) = (Game::small(7, 0), Game::small(7, 0));
    years(&mut a, 2);
    years(&mut b, 2);
    edit(&mut a, "rent_regime", json!("commons"));
    edit(&mut b, "rent_by_head", json!(1.0));
    assert_eq!(b.sim.params.rent_regime, isostate_core::RentRegime::Commons);
    years(&mut a, 3);
    years(&mut b, 3);
    assert_eq!(save::check(&a.sim), save::check(&b.sim));
    // and back to none is the landlords
    edit(&mut b, "rent_by_head", json!(0.0));
    assert_eq!(b.sim.params.rent_regime, isostate_core::RentRegime::Landlords);
}

#[test]
fn a_part_of_the_rent_by_head_keeps_the_money_whole_and_the_books_say_where_it_went() {
    let mut g = Game::small(7, 0);
    years(&mut g, 2);
    edit(&mut g, "rent_by_head", json!(0.5));
    // (the run checks every month that money changed only by what was issued)
    years(&mut g, 3);
    let iy = isostate_core::accounts::island_year(&g.sim.st).unwrap();
    let rent = iy.rent_farm + iy.rent_pits + iy.rent_sites + iy.rent_town;
    assert!(rent > 0.0);
    // half of the rent reached the fund, and the fund paid out nine tenths a month of what it held
    assert!(iy.to_fund > 0.3 * rent && iy.to_fund < 0.7 * rent, "fund {} rent {rent}", iy.to_fund);

    // the Laws tab's sheets: the rent dividend in force at a half, since the year it was set, by an edit
    let ls = laws::laws(&g.sim, &g.orders);
    let rent_law = ls.iter().find(|l| l.name == "rent_by_head").unwrap();
    assert_eq!(rent_law.value, 0.5);
    assert_eq!(rent_law.since, g.orders[0].year + 1);
    assert_eq!(rent_law.by, By::Edit);
    let all = rent_law.answers.iter().find(|a| a.0 == 1.0).and_then(|a| a.1.as_ref()).unwrap();
    assert!((all.net(Who::Owners) + 0.5 * rent).abs() < 1e-9 * rent, "{} {rent}", all.net(Who::Owners));
    let none = rent_law.answers.iter().find(|a| a.0 == 0.0).and_then(|a| a.1.as_ref()).unwrap();
    assert_eq!((none.stand(Who::Owners), none.stand(Who::Workers)), (1, -1));
    for l in &ls {
        for s in l.answers.iter().filter_map(|a| a.1.as_ref()) {
            assert!(s.sum().abs() <= 1e-9 * s.lines.iter().map(|x| x.total.abs()).sum::<f64>().max(1.0), "{}: {s:?}", l.name);
        }
        // the answer in force has no sheet
        assert!(l.answers.iter().all(|a| a.0 != l.value || a.1.is_none()), "{}", l.name);
    }
}

#[test]
fn the_owners_row_for_all_the_rent_by_head_is_the_years_rent() {
    let mut g = Game::small(7, 0);
    years(&mut g, 3);
    let iy = isostate_core::accounts::island_year(&g.sim.st).unwrap();
    let ls = laws::laws(&g.sim, &g.orders);
    let rent_law = ls.iter().find(|l| l.name == "rent_by_head").unwrap();
    assert_eq!((rent_law.now.as_str(), rent_law.by.clone(), rent_law.since), ("None", By::Start, g.sim.content.start_year));
    let all = rent_law.answers.iter().find(|a| a.0 == 1.0).and_then(|a| a.1.as_ref()).unwrap();
    assert_eq!(all.year, iy.year);
    // under the landlords the rent is what the landlords had of the land
    let rent = iy.rent_farm + iy.rent_pits + iy.rent_sites + iy.rent_town;
    assert_eq!(all.net(Who::Owners), -rent);
    assert_eq!(all.net(Who::Workers), rent);
    // a longer school than the book's none: the workers pay the rate on pay, and give up children's wages
    let school = ls.iter().find(|l| l.name == "state.school_years").unwrap();
    let nine = school.answers.iter().find(|a| a.0 == 9.0).and_then(|a| a.1.as_ref()).unwrap();
    let rate: f64 = nine.lines.iter().filter(|l| l.who == Who::Workers && l.what == "Rate on pay").map(|l| l.total).sum();
    assert!(rate < 0.0 && nine.given_up > 0.0, "{nine:?}");
    assert_eq!(nine.net(Who::Owners), 0.0);
}

#[test]
fn a_state_law_set_by_an_edit_takes_force_the_january_after() {
    let mut g = Game::small(7, 0);
    years(&mut g, 2);
    edit(&mut g, "state.school_years", json!(6.0));
    let given = g.orders[0].year + 1;
    // in the year it is given it is to come, and the book's none holds
    let ls = laws::laws(&g.sim, &g.orders);
    let school = ls.iter().find(|l| l.name == "state.school_years").unwrap();
    assert_eq!((school.now.as_str(), school.by.clone(), school.pending.clone()), ("None", By::Start, Some(("6 years".to_string(), given + 1))));
    years(&mut g, 2);
    let ls = laws::laws(&g.sim, &g.orders);
    let school = ls.iter().find(|l| l.name == "state.school_years").unwrap();
    assert_eq!((school.now.as_str(), school.since, school.by.clone(), school.pending.clone()), ("6 years", given + 1, By::Edit, None));
}
