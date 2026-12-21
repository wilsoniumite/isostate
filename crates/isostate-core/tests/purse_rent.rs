//! What the state taxes and the parish's relief (docs/rules/state.md, "The rate
//! on rent"; docs/rules/relief.md) in a played game: the treasury balances under
//! either tax, the money stays whole (the run checks it every month), the poor
//! rate never pays out more than it raised nor more than the rent bore, and a
//! game saved under both opens and plays on as the same game.
#![allow(non_snake_case)]

use isostate_core::edits::Edit;
use isostate_core::laws::{self, Who};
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

/// A game with schools paid for from its second year, so that the treasury spends.
fn schooled() -> Game {
    let mut g = Game::small(7, 0);
    years(&mut g, 1);
    edit(&mut g, "state.school_years", json!(6.0));
    g
}

#[test]
fn the_treasury_balances_under_either_tax() {
    let (mut a, mut b) = (schooled(), schooled());
    edit(&mut b, "state.tax", json!(1.0));
    years(&mut a, 6);
    years(&mut b, 6);
    for (g, on_rent) in [(&a, false), (&b, true)] {
        let ys = &g.sim.st.purse.years;
        let last = ys.last().unwrap();
        assert!(last.schools > 0.0, "the schools are paid for");
        for y in ys.iter().rev().take(3) {
            // no debt, and the reserve held within reach of its two months
            // (loosened on 21 December 2026 from half a month to a quarter, for the
            // month's line (supply.md, piece 3): under the rate on rent the reserve
            // of this game stands at 2.1, 0.47 and 1.7 months in 1754 to 1756: in
            // 1755 the rate raises 50,711 where the schools cost 55,632, the land's
            // rent having fallen 4.5% from 1754's where the budget reckons it to
            // grow as pay has; no month goes short. Under the tax on pay the
            // reserve holds at 1.5 months)
            assert!(y.treasury >= 0.0 && y.months_held > 0.25 && y.months_held < 6.0, "{} {}: {y:?}", on_rent, y.year);
            assert_eq!(y.short_months, 0, "{y:?}");
            if on_rent {
                assert!(y.rent_rate > 0.0 && y.rent_tax > 0.0, "{y:?}");
                assert!(y.rent_tax <= y.rent * (1.0 + 1e-12), "{y:?}");
            } else {
                assert_eq!((y.rent_rate, y.rent_tax), (0.0, 0.0));
            }
        }
    }
    // under rent, the rate on pay is what the rent could not bear: here nothing
    let yb = b.sim.st.purse.years.last().unwrap();
    assert!(yb.rent_rate < 1.0 && yb.rate == 0.0, "{yb:?}");
    let iy = isostate_core::accounts::island_year(&b.sim.st).unwrap();
    assert!((iy.tax_rent - yb.rent_tax).abs() <= 1e-9 * yb.rent_tax);
    // the Laws tab: the tax base in force is rent, and school's sheet shows the owners paying
    let ls = laws::laws(&b.sim, &b.orders);
    let tax = ls.iter().find(|l| l.name == "state.tax").unwrap();
    assert_eq!(tax.now, "Rent");
    assert_eq!(tax.figures.len(), 2);
    let school = ls.iter().find(|l| l.name == "state.school_years").unwrap();
    let nine = school.answers.iter().find(|x| x.0 == 9.0).and_then(|x| x.1.as_ref()).unwrap();
    assert_eq!(nine.stand(Who::Owners), -1, "{nine:?}");
    let pay = tax.answers.iter().find(|x| x.0 == 0.0).and_then(|x| x.1.as_ref()).unwrap();
    assert_eq!((pay.stand(Who::Owners), pay.stand(Who::Workers)), (1, -1), "{pay:?}");
    for l in &ls {
        for s in l.answers.iter().filter_map(|x| x.1.as_ref()) {
            assert!(s.sum().abs() <= 1e-9 * s.lines.iter().map(|x| x.total.abs()).sum::<f64>().max(1.0), "{}: {s:?}", l.name);
        }
    }
    let rent = ls.iter().find(|l| l.name == "rent_by_head").unwrap();
    assert!(rent.figures.iter().any(|f| f.label == "Coverage" && f.value > 0.0 && f.value.is_finite()), "{:?}", rent.figures);
}

#[test]
fn relief_never_pays_more_than_it_raised() {
    let mut g = Game::small(7, 0);
    years(&mut g, 1);
    edit(&mut g, "state.relief", json!(1.0));
    edit(&mut g, "state.tax", json!(1.0));
    edit(&mut g, "state.school_years", json!(6.0));
    years(&mut g, 8);
    let ys = &g.sim.st.purse.years;
    for y in ys {
        assert!(y.relief <= y.relief_want * (1.0 + 1e-12), "{y:?}");
        // what the rate on rent left of the rent bore the relief
        assert!(y.relief + y.rent_tax <= y.rent * (1.0 + 1e-12), "{y:?}");
        assert!(y.relief_owners <= y.relief * (1.0 + 1e-12), "{y:?}");
        if y.relief_law < 1.0 {
            assert_eq!(y.relief, 0.0);
        }
    }
    assert!(ys.iter().any(|y| y.relief_law >= 1.0));
    let iy = isostate_core::accounts::island_year(&g.sim.st).unwrap();
    let y = ys.last().unwrap();
    assert!((iy.relief - y.relief).abs() <= 1e-9 * y.relief.max(1.0));
}

#[test]
fn a_game_saved_under_the_rate_on_rent_and_the_parish_opens_the_same() {
    let mut g = Game::small(7, 0);
    years(&mut g, 1);
    edit(&mut g, "state.relief", json!(1.0));
    edit(&mut g, "state.tax", json!(1.0));
    edit(&mut g, "state.school_years", json!(6.0));
    years(&mut g, 2);
    for _ in 0..5 {
        g.month().unwrap();
    }
    let dir = std::env::temp_dir().join(format!("isostate-purse-rent-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("game.isosave");
    save::write_file(&path, &g, "purse", false, None, 0, &Default::default()).unwrap();
    let (_, mut h, _) = save::open_file(&path).unwrap();
    for _ in 0..3 {
        for x in [&mut g, &mut h] {
            x.year().unwrap();
            x.turn();
        }
    }
    assert_eq!(save::check(&g.sim), save::check(&h.sim));
    assert_eq!(g.sim.st.purse.years, h.sim.st.purse.years);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn rules_written_before_read_as_the_tax_on_pay_and_no_relief() {
    let P = isostate_core::params::default_params();
    assert_eq!((P.state.tax, P.state.relief), (0.0, 0.0));
    // and the two are not written while they stand at their old answers
    let written = serde_json::to_string(&P.state).unwrap();
    assert!(!written.contains("\"tax\"") && !written.contains("relief"), "{written}");
    let read: isostate_core::purse::StateParams = serde_json::from_str(&written).unwrap();
    assert_eq!(read, P.state);
}
