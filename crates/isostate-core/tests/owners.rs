//! Who is paid for what they put up into a works
//! (docs/rules/owners.md).
//!
//! The island runs here are played under the game's rules with the switches
//! they lean on set by name: `accounts.enabled` (the books
//! the dividends are set against) and six families (whose works are not held
//! by shares). What they check holds on any island's history (shares that sum
//! to one, money that adds up, one run against another), so no later rule can
//! break them by changing island 7's.
#![allow(non_snake_case)]

use isostate_core::owners;
use isostate_core::*;

fn params(seed: u64, end: i64) -> Params {
    let mut P = test_params();
    P.seed = seed;
    P.n_families = 6;
    P.end_year = Some(end);
    P.accounts.enabled = true;
    P
}

/// Island 7 to 1850: at every year's end each works no family holds has
/// shares between nothing and one that sum to one, and the year's dividends
/// the rule paid are the books' own.
#[test]
fn island_7_to_1850_holds_its_works_by_shares_that_add_up() {
    let P = params(7, 1850);
    let mut s = sim::start(&P, test_content());
    let mut held = 0;
    while s.year <= s.end_year {
        let year = s.year;
        sim::run_year(&mut s).expect("money is conserved every month");
        let st = &s.st;
        for f in 0..st.F_count {
            if !st.f_alive[f] || st.f_owner[f] >= 0 {
                continue;
            }
            match st.owners.stake.get(f).filter(|v| v.iter().any(|&x| x != 0.0)) {
                Some(v) => {
                    let sum: f64 = v.iter().sum();
                    assert!((sum - 1.0).abs() < 1e-9, "{year}: works {f}'s shares {v:?} sum to {sum}");
                    assert!(v.iter().all(|&x| (-1e-12..=1.0 + 1e-12).contains(&x)), "{year}: works {f}'s shares {v:?}");
                    // the savers' fund and the public hold nothing in this step
                    assert!(v[owners::SAVERS] == 0.0 && v[owners::PUBLIC] == 0.0);
                    held += 1;
                }
                // a works whose shares were never read has nothing built yet
                None => assert!(st.f_K[f] <= 1e-9, "{year}: works {f} stands with no shares"),
            }
        }
        // the year's dividends: to landlords and households, what the works paid less the families' part
        let o = st.owners.years.last().expect("a year of the rule");
        let y = st.acct.years.last().expect("a year of the books");
        assert_eq!((o.year, y.year), (year, year));
        let near = |a: f64, b: f64| (a - b).abs() <= 1e-9 * b.abs().max(1.0);
        assert!(near(o.div[1], y.div_landlords) && near(o.div[2], y.div_households), "{year}: {:?} against the books' {} and {}", o.div, y.div_landlords, y.div_households);
        assert!(near(o.div[0], y.div_families), "{year}: families {} against the books' {}", o.div[0], y.div_families);
        assert!(o.div.iter().all(|&d| d >= 0.0) && o.lords_income >= o.div[1]);
        assert!(st.owners.worst < 1e-9);
    }
    assert!(held > 0);
    // landlords hold a part of the works, and are paid a part of their dividends
    let o = s.st.owners.years.last().unwrap();
    assert!(o.book[1] > 0.0 && o.div[1] > 0.0, "{o:?}");
}

