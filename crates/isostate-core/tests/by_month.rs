//! Each works reviewed in its own month (`firms.by_month`, src/by_month.rs):
//! off under the game's rules. These are guards on the land as it comes: they
//! read no count from one island's history, only what the rule promises of
//! every works (its month, the months of books its review reads, about a
//! twelfth of the works reviewed in each month).
#![allow(non_snake_case)]

use isostate_core::firms::FirmsParams;
use isostate_core::sim;
use isostate_core::*;

#[test]
fn the_switch_is_off_under_the_game_and_unwritten_when_off() {
    assert_eq!(default_params().firms, FirmsParams::default());
    assert!(!FirmsParams::default().by_month);
    assert!(serde_json::to_value(default_params()).unwrap().get("firms").is_none());
    let mut on = default_params();
    on.firms.by_month = true;
    assert!(serde_json::to_value(on).unwrap().get("firms").is_some());
    // off, the run keeps nothing of it
    let mut P = save::params(Rules::Game, 3, 0);
    P.end_year = Some(1750);
    let mut s = sim::start(&P, Rules::Game.content());
    sim::run_year(&mut s).expect("money is conserved every month");
    assert!(s.st.bm.f_month.is_empty() && s.st.bm.f_held.is_empty() && s.st.bm.price_ring.is_empty());
}

/// Island 3 under the game's rules with six families and the switch on, played
/// month by month to 1752. Every works is reviewed in its own month and in no
/// other: in 1750 the works of 1750 on the months they held since the warm-up
/// (their month and one), and from 1751 every works on exactly twelve. About a
/// twelfth of the works standing are due in each month.
#[test]
fn each_works_is_reviewed_in_its_month_on_its_own_twelve_months() {
    let mut P = save::params(Rules::Game, 3, 6);
    P.end_year = Some(1752);
    P.firms.by_month = true;
    let mut s = sim::start(&P, Rules::Game.content());
    let y0 = s.year;
    // the works of 1750 take their place in the table modulo 12
    for f in 0..s.st.F_count {
        assert_eq!(s.st.bm.f_month[f] as usize, f % 12, "works {f}");
    }
    let mut shares = Vec::new();
    while s.year <= s.end_year {
        for month in 0..12 {
            let st = &s.st;
            let n0 = st.F_count;
            let alive: Vec<usize> = (0..n0).filter(|&f| st.f_alive[f]).collect();
            let due: Vec<usize> = alive.iter().copied().filter(|&f| st.bm.f_month[f] as usize == month).collect();
            for &f in &due {
                // the months it will hold at its review, this month's being added first
                let held = st.bm.f_held[f] as usize + 1;
                let want = if s.year == y0 && st.f_born[f] < y0 { month + 1 } else { 12 };
                assert_eq!(held, want, "works {f} (month {}, born {}) in {}-{month}", st.bm.f_month[f], st.f_born[f], s.year);
            }
            if s.year > y0 && month < 11 {
                shares.push(due.len() as f64 / alive.len().max(1) as f64);
            }
            sim::run_month(&mut s, month).expect("money is conserved every month");
            let st = &s.st;
            for &f in &alive {
                if !st.f_alive[f] {
                    continue; // closed at its review (or by its town's turn)
                }
                if due.contains(&f) {
                    assert_eq!((st.bm.f_held[f], st.f_profit_acc[f]), (0, 0.0), "works {f} was due in {}-{month} and holds its books", s.year);
                } else {
                    assert!(st.bm.f_held[f] > 0, "works {f} was not due in {}-{month} and was reviewed", s.year);
                }
            }
            // a works opened in the month's review (a sister) takes the month
            for f in n0..st.F_count {
                assert_eq!(st.bm.f_month[f] as usize, month, "works {f} opened in {}-{month}", s.year);
            }
        }
        let n0 = s.st.F_count;
        sim::end_year(&mut s);
        // works founded at the year's end take December, the month whose books were closed last
        for f in n0..s.st.F_count {
            assert_eq!(s.st.bm.f_month[f], 11, "works {f} founded at the turn of {}", s.year - 1);
        }
    }
    // about a twelfth due in each month from January to November (December
    // has the works founded at the year's turn besides)
    let mean = shares.iter().sum::<f64>() / shares.len() as f64;
    assert!(shares.iter().all(|&x| x > 1.0 / 24.0 && x < 1.0 / 6.0), "{shares:?}");
    assert!((mean - 1.0 / 12.0).abs() < 0.02, "mean share due {mean}");
}

/// In December the ring of prices and wages holds the year's twelve months in
/// order, so the mean a review reads is the year's mean to the last digit.
#[test]
fn in_december_the_ring_is_the_years_mean() {
    let mut P = save::params(Rules::Game, 5, 0);
    P.end_year = Some(1751);
    P.firms.by_month = true;
    let mut s = sim::start(&P, Rules::Game.content());
    for month in 0..12 {
        sim::run_month(&mut s, month).expect("money is conserved every month");
    }
    let (p, w) = by_month::ring_means(&s.st);
    let mut pa = s.st.price_acc.clone();
    pa.data.iter_mut().for_each(|v| *v /= 12.0);
    let wa: Vec<f64> = s.st.wage_acc.iter().map(|v| v / 12.0).collect();
    assert!(p.data == pa.data, "the ring's prices are not the year's");
    assert!(w == wa, "the ring's wages are not the year's");
}

/// Island 3 under the game's rules with six families and the switch on, played
/// month by month to 1753. A town's entrants come in its own month and in no
/// other, none at the year's end (where only the families found works), and
/// the room's store never holds more than one year's room.
#[test]
fn entry_comes_town_by_town_in_its_month_and_the_room_is_a_store() {
    let mut P = save::params(Rules::Game, 3, 6);
    P.end_year = Some(1753);
    P.firms.by_month = true;
    let mut s = sim::start(&P, Rules::Game.content());
    assert!(s.st.bm.room.rows > 0, "the room is kept as a store");
    let mut entrants = 0;
    while s.year <= s.end_year {
        for month in 0..12 {
            let n0 = s.st.F_count;
            sim::run_month(&mut s, month).expect("money is conserved every month");
            let st = &s.st;
            for f in n0..st.F_count {
                if st.f_reason[f].kind == "new" {
                    entrants += 1;
                    let i = st.f_town[f];
                    assert_eq!(by_month::town_month(i) as usize, month, "works {f} entered town {i} in {}-{month}", s.year);
                }
            }
            for i in 0..st.bm.room.rows {
                for m in 0..st.bm.room.cols {
                    let year = works::year_budget(st, &s.content, &s.params, i, m);
                    assert!(st.bm.room[(i, m)] <= year * (1.0 + 1e-12), "town {i} trade {m} holds more than a year's room in {}-{month}", s.year);
                }
            }
        }
        let n0 = s.st.F_count;
        sim::end_year(&mut s);
        for f in n0..s.st.F_count {
            assert_eq!(s.st.f_reason[f].kind, "family", "works {f} founded at the turn of {}", s.year - 1);
        }
    }
    assert!(entrants > 0, "no works entered in four years");
}
