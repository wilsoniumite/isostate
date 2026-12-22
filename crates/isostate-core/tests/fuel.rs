//! A works must leave a fuel it cannot buy out of the mix it burns.

use isostate_core::ledger::{Buyer, Trade};
use isostate_core::*;

#[test]
#[ignore = "plays through the first electric drives on a colony"]
fn running_a_motor_cannot_burn_negative_fuel() {
    // When the drive is short the hands can still do some of its work.
    // Compare the books with the year's heat by fuel independently of
    // whether the works can also produce that fuel itself.
    let mut p = test_params();
    p.seed = 33;
    p.end_year = Some(1940);
    p.accounts.enabled = true;
    landfall::landfall(&mut p);
    let mut s = sim::start(&p, test_content());
    let field = accounts::GOODS_FIELDS.iter().position(|&x| x == "works_fuel").unwrap();
    let mut short = false;
    while s.year <= s.end_year {
        let mut heat = vec![0.0; s.content.fuel_goods.len()];
        for month in 0..12 {
            sim::run_month(&mut s, month).unwrap();
            for (sum, used) in heat.iter_mut().zip(&s.st.month_stats.heat_use) {
                *sum += used;
            }
            short |= s.st.tasks.f_run_fill.iter().any(|&v| v < 1.0);
        }
        let (goods, _) = s.st.acct.year_so_far();
        for (i, &g) in s.content.fuel_goods.iter().enumerate() {
            let mut bought = 0.0;
            for t in 0..s.st.T_max {
                let x = goods[(t * s.content.G + g) * accounts::KG + field];
                assert!(x >= 0.0, "{} town {t} burned {x} of {}", s.year, s.content.good_name[g]);
                bought += x;
            }
            let actual = bought * s.content.heat[g];
            assert!((actual - heat[i]).abs() < 1e-8 * heat[i].max(1.0),
                "{} {} gives {actual} against {}", s.year, s.content.good_name[g], heat[i]);
        }
        sim::end_year(&mut s);
    }
    assert!(short, "the machines never ran short by 1940");
}

#[test]
fn a_short_fuel_stays_within_the_works_allocation() {
    // Two copies of the same town, the same desired production and the same
    // day at market. With coal gone, only the other fuels can give heat.
    let p = test_params();
    let mut sim = sim::start(&p, test_content());
    let c = &sim.content;
    let coal = c.good_name.iter().position(|g| g == "coal").unwrap();
    for t in 0..sim.st.T_max {
        sim.st.inv[(t, coal)] = 0.0;
        // A mixed fire regardless of this particular island's opening prices.
        for &g in &c.fuel_goods {
            sim.st.price[(t, g)] = c.heat[g];
        }
    }
    let after = econ::month_ledger(&mut sim.st, c, &p);
    let line = (Buyer::Works, Trade::Day);
    let b = after.line(line).unwrap();
    for row in 0..b.town.len() {
        let t = b.town[row];
        for &g in &c.fuel_goods {
            let got = b.got[(row, g)];
            let allocated = b.ask[(row, g)] * after.fill[(t, g)];
            assert!(got <= allocated * (1.0 + 1e-10) + 1e-12, "{row}, {g}: {got} against {allocated}");
        }
    }
    for t in 0..sim.st.T_max {
        assert!(after.sold[(t, coal)] <= 1e-10);
    }
}

#[test]
fn a_burner_counts_a_fuel_by_what_its_town_got() {
    // (docs/rules/prices.md, "A burner burns what is to be had", 21 December 2026.) Two
    // fuels of the same heat, the first at half the second's price.
    let (price, heat) = ([1.0, 2.0], [1.0, 1.0]);
    let mut by_price = [0.0; 2];
    let unit = econ::heat_mix(&price, &heat, 0.2, &mut by_price);
    assert!(by_price[0] > 0.9, "by price alone the cheap fuel takes the mix: {by_price:?}");
    // all of both was to be had: the mix and the price of heat are the prices' own
    let mut share = [0.0; 2];
    let u = econ::heat_mix_had(&price, &heat, 0.2, &[1.0, 1.0], &mut share);
    assert!((u - unit).abs() < 1e-12 && (share[0] - by_price[0]).abs() < 1e-12 && (share[1] - by_price[1]).abs() < 1e-12);
    // none of the cheap one came: the burner fires on the other, at the other's price
    let u = econ::heat_mix_had(&price, &heat, 0.2, &[0.0, 1.0], &mut share);
    assert_eq!((share, u), ([0.0, 1.0], 2.0));
    // a thousandth of it came: a small part of the heat is still asked of it, and no more
    econ::heat_mix_had(&price, &heat, 0.2, &[0.001, 1.0], &mut share);
    assert!(share[0] > 0.0 && share[0] < 0.2 && (share[0] + share[1] - 1.0).abs() < 1e-12, "{share:?}");
    // nothing was to be had of either: the prices alone say, and the asking goes on
    let u = econ::heat_mix_had(&price, &heat, 0.2, &[0.0, 0.0], &mut share);
    assert_eq!((share, u), (by_price, unit));
    // a fuel with no price takes none, whatever was had of it
    let u = econ::heat_mix_had(&[f64::INFINITY, 2.0], &heat, 0.2, &[1.0, 0.5], &mut share);
    assert_eq!((share, u), ([0.0, 1.0], 2.0));
}
