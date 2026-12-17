//! A works must leave a fuel it cannot buy out of the mix it burns.

use isostate_core::ledger::{Buyer, Trade};
use isostate_core::*;

#[test]
fn new_games_burn_the_fuels_delivered_and_the_sweep_can_compare_both_rules() {
    let enabled = test_params();
    assert!(enabled.fuel.ration);
    let p = enabled.with_toml_overrides("[fuel]\nration = false").unwrap();
    assert!(!p.fuel.ration);
    let json = serde_json::to_value(&p).unwrap();
    assert!(json.get("fuel").is_none());
    assert_eq!(p.with_toml_overrides("[fuel]\nration = true").unwrap(), enabled);
    assert_eq!(Params::from_json_str(&serde_json::to_string(&enabled).unwrap()).unwrap(), enabled);
    assert!(p.with_toml_overrides("[fuel]\nrations = true").is_err());
    // fuel.fallback is gone: an old file that names it reads as if it did not
    assert_eq!(enabled.with_toml_overrides("[fuel]\nfallback = true").unwrap(), enabled);
}

#[test]
#[ignore = "plays through the first electric drives on a colony"]
fn running_a_motor_cannot_burn_negative_fuel() {
    // When the drive is short the hands can still do some of its work.
    // Compare the books with the year's heat by fuel independently of
    // whether the works can also produce that fuel itself.
    let mut p = test_params();
    p.seed = 33;
    p.n_families = 6;
    p.end_year = Some(1940);
    p.accounts.enabled = true;
    p.fuel.ration = true;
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
    let mut p = test_params();
    p.n_families = 6;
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
    let mut old = sim.st.clone();
    p.fuel.ration = false;
    let before = econ::month_ledger(&mut old, c, &p);
    p.fuel.ration = true;
    let after = econ::month_ledger(&mut sim.st, c, &p);
    let line = (Buyer::Works, Trade::Day);
    let (a, b) = (before.line(line).unwrap(), after.line(line).unwrap());
    assert_eq!(a.ask.data, b.ask.data);
    assert_eq!(before.fill.data, after.fill.data);
    let mut shifted = 0.0;
    for row in 0..b.town.len() {
        let t = b.town[row];
        let mut heat_before = 0.0;
        let mut heat_after = 0.0;
        for &g in &c.fuel_goods {
            let got = b.got[(row, g)];
            let allocated = b.ask[(row, g)] * after.fill[(t, g)];
            assert!(got <= allocated * (1.0 + 1e-10) + 1e-12, "{row}, {g}: {got} against {allocated}");
            // Any fuel also used as material is unchanged in the two runs.
            heat_before += a.got[(row, g)] * c.heat[g];
            heat_after += got * c.heat[g];
        }
        assert!((heat_after - heat_before).abs() <= 1e-10 * heat_before.max(1.0));
        shifted += a.got[(row, coal)] - b.got[(row, coal)];
    }
    assert!(shifted > 1e-6, "no works would have burnt coal");
    for t in 0..sim.st.T_max {
        assert!(after.sold[(t, coal)] <= 1e-10);
    }
}
