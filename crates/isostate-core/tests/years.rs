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
    for (port, P) in [(true, isostate_core::params::every_rule_off(&default_params())), (false, default_params())] {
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
    assert!(!default_params().lorry.from_motor && !default_params().lorry.from_motor);
}

/// Begun with the motor vehicle (`lorry.from_motor`): before the island finds
/// it, the switch reads nothing, so the island is the island on which made
/// roads are never kept and no trunk road is ever begun (`lorry.keep_from`
/// and `highways.trunk_from` set past the run), every month to the bit; at
/// the find both begin. Island 5 (7 until 14 December 2026: on the planets
/// with the lowland, islands 1, 2 and 7 do not find the motor vehicle by
/// 1970 under these rules, 3 and 4 find it in 1945 and 5 in 1934), settled, under the game's rules with six
/// families, played until a year after the find, read from the run itself
/// (1908 on 3 December 2026; in the 1940s since the people are kept by age on
/// the 1740s' bare living, 4 December 2026, whose first century grows slower). Against `main` itself the months before the
/// find cannot all agree: `main` keeps made roads from 1901, and the motor
/// vehicle is not found before 1905 (docs/rules/years.md, "Begun with the
/// motor vehicle"). Played under every rule `default_params` has on; its case
/// needs `lorry.keep`, `highways.trunk`, `tasks.lorry` (the idea is sought
/// only with the lorry) and `state.enabled` (the treasury pays for the
/// trunk roads), all set by name.
#[test]
fn the_motor_switch_reads_nothing_before_the_find() {
    let play = |motor: bool| {
        let mut P = save::params(Rules::Game, 5, 6);
        P.end_year = Some(1970);
        (P.lorry.keep, P.highways.trunk, P.tasks.lorry, P.state.enabled) = (true, true, true, true);
        if motor {
            P.lorry.from_motor = true;
        } else {
            (P.lorry.keep_from, P.highways.trunk_from) = (3000, 3000);
        }
        let mut s = sim::start(&P, Rules::Game.content());
        let mut found = None;
        let mut keeping = Vec::new();
        while s.year <= 1970 && found.is_none_or(|y| s.year <= y + 1) {
            let year = s.year;
            sim::run_year(&mut s).expect("money is conserved every month");
            keeping.push((year, lorry::keeping(&s.st, &s.content, &s.params, year)));
            if found.is_none() && lorry::motor_found(&s.st, &s.content, year) {
                found = Some(year);
            }
        }
        (s, found, keeping)
    };
    let ((on, found, keeping), (off, found_off, _)) = std::thread::scope(|sc| {
        let a = sc.spawn(|| play(true));
        let b = sc.spawn(|| play(false));
        (a.join().unwrap(), b.join().unwrap())
    });
    let found = found.expect("the motor vehicle is found on island 5 by 1970");
    assert_eq!(Some(found), found_off, "the find is the same island's");
    // made roads are kept from the find, and not before it
    assert!(keeping.iter().all(|&(y, k)| k == (y >= found)), "{keeping:?}");
    // every month to the end of the year of the find is the same, to the bit; the
    // books' and the gauges' figures of a year, which every month of it holds and
    // which are taken at its end, after the find, to the year before it
    let months = ((found - on.content.start_year + 1) * 12) as usize;
    for (k, (a, b)) in on.st.series.data.iter().zip(&off.st.series.data).enumerate() {
        let name = &on.st.series.names[k];
        let months = if name.starts_with("acct_") || name.starts_with("gauge_") || name.starts_with("ages_") { months - 12 } else { months };
        let (a, b) = (&a[..months.min(a.len())], &b[..months.min(b.len())]);
        assert!(a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits()), "series {} differs before the find of {found}", on.st.series.names[k]);
    }
}
