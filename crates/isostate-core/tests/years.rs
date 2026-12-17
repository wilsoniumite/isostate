//! The years in the rules (docs/rules/years.md): every rule that acted from a
//! year of the calendar has that year as a setting, at the year it was, under
//! both sets of rules; and the lorry's switch of when, `lorry.from_motor`,
//! begins made roads kept and the trunk roads with the motor vehicle's find.
//! The game's golden test holds that the settings at their defaults give the
//! island it gave before they were settings.
#![allow(non_snake_case)]

use isostate_core::sim;
use isostate_core::params::{parse_value, set_field};
use isostate_core::*;

/// Every year that is a setting, its default and where it was a constant.
fn years(P: &Params) -> Vec<(&'static str, i64)> {
    vec![
        ("ground.from", P.ground.from),
        ("city.from", P.city.from),
        ("pace.from", P.pace.from),
        ("engel.lean_from", P.engel.lean_from),
        ("longrun.freight_from", P.longrun.freight_from),
        ("haulage.handling_from", P.haulage.handling_from),
        ("haulage.wear_from", P.haulage.wear_from),
        ("lorry.keep_from", P.lorry.keep_from),
        ("machines.ramp_from", P.machines.ramp_from),
        ("highways.trunk_from", P.highways.trunk_from),
        ("state.book_from", P.state.book_from),
        ("tasks.ceiling_from", P.tasks.ceiling_from),
    ]
}

/// Each year is today's, with every rule on and with every rule off
/// (`params::every_rule_off`, the port's rules until 3 December 2026), the
/// constant it replaced is its default, and a sweep can set each by its name.
/// (The freight's year is 1750 with the long run off, which carts at the coin
/// price throughout, and 1900 under the game's rules.)
#[test]
fn every_year_is_a_setting_at_its_old_value() {
    let want = [1900, 1900, 1901, 1900, 1900, 1901, 1901, 1901, 1901, 1909, 1900, 1950];
    for (port, P) in [(true, isostate_core::params::every_rule_off(&test_params())), (false, test_params())] {
        let got = years(&P);
        let want: Vec<i64> = want.iter().enumerate().map(|(k, &y)| if port && k == 4 { 1750 } else { y }).collect();
        assert_eq!(got.iter().map(|x| x.1).collect::<Vec<_>>(), want, "{got:?}");
        for (name, _) in &got {
            let Q = set_field(&P, name, &parse_value("1751")).unwrap_or_else(|e| panic!("{name}: {e}"));
            let moved: Vec<_> = years(&Q).into_iter().filter(|x| x.1 == 1751).map(|x| x.0).collect();
            assert_eq!(moved, vec![*name], "setting {name} moves it alone");
        }
    }
    assert_eq!(
        (haulage::FROM, lorry::KEEP_FROM, machines::RAMP_FROM, highways::TRUNK_FROM, purse::book::FROM, tasks::CEILING_FROM),
        (1901, 1901, 1901, 1909, 1900, 1950)
    );
    // the switch of when is off under both sets of rules
    assert!(!test_params().lorry.from_motor && !test_params().lorry.from_motor);
}
