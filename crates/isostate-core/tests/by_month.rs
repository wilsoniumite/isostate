//! Each works reviewed in its own month (`firms.by_month`, src/by_month.rs,
//! docs/rules/works.md, "Each works in its own month"): off under the game's
//! rules. These are guards on the land as it comes: they read no count from
//! one island's history, only what the rule promises of every works (its
//! month, the months of books and prices its review reads, about a twelfth of
//! the works reviewed in each month, none at the year's end), on both starts.
//! That off is the game to the bit is held by the game's golden test
//! (tests/golden_game.rs), on both starts' files.
#![allow(non_snake_case)]

use isostate_core::firms::FirmsParams;
use isostate_core::mat::Mat;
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
    assert!(s.st.bm.room.rows == 0, "off, the room is the year's tally");
    // off, every works standing was reviewed at the year's end (its books set
    // back to nothing), or founded there with none
    let st = &s.st;
    assert!((0..st.F_count).filter(|&f| st.f_alive[f]).all(|f| st.f_profit_acc[f] == 0.0), "a works kept its books over the year's end");
    assert_eq!(pace::first_year(&P), P.pace.from, "off, pace acts from its year");
}

/// One island under the game's rules with six families and the switch on, on
/// `start`, played month by month to 1752. Every works is reviewed in its own
/// month and in no other: in 1750 the works of 1750 on the months they held
/// since the warm-up (their month and one), and from 1751 every works on
/// exactly twelve, its books set back to nothing at its review and touched by
/// no other month's and not at the year's end. Gives the share of the works
/// standing that are due in each month from January to November of 1751 and
/// 1752 (December has the works founded at the year's turn besides).
fn reviewed_in_their_months(seed: u64, start: &str) -> Vec<f64> {
    let mut P = save::params(Rules::Game, seed, 6);
    landfall::set_start(&mut P, start).unwrap();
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
        // no works is reviewed at the year's end: each one standing keeps the
        // months and the books it held after December
        let n0 = s.st.F_count;
        let before: Vec<(u8, f64)> = (0..n0).map(|f| (s.st.bm.f_held[f], s.st.f_profit_acc[f])).collect();
        sim::end_year(&mut s);
        for f in 0..n0 {
            if s.st.f_alive[f] {
                assert_eq!((s.st.bm.f_held[f], s.st.f_profit_acc[f]), before[f], "works {f} was reviewed at the turn of {}", s.year - 1);
            }
        }
        // works founded at the year's end take December, the month whose books were closed last
        for f in n0..s.st.F_count {
            assert_eq!(s.st.bm.f_month[f], 11, "works {f} founded at the turn of {}", s.year - 1);
        }
    }
    shares
}

/// The settled island (island 3): about a twelfth of the works standing are
/// due in each month, and never fewer than half that or more than twice.
#[test]
fn each_works_is_reviewed_in_its_month_on_its_own_twelve_months() {
    let shares = reviewed_in_their_months(3, "settled");
    let mean = shares.iter().sum::<f64>() / shares.len() as f64;
    assert!(shares.iter().all(|&x| x > 1.0 / 24.0 && x < 1.0 / 6.0), "{shares:?}");
    assert!((mean - 1.0 / 12.0).abs() < 0.02, "mean share due {mean}");
}

/// Landfall (island 3, one town at a harbour): the same promises with a few
/// works, and about a twelfth of them due in each month on the mean.
#[test]
fn at_landfall_too_each_works_is_reviewed_in_its_month() {
    let shares = reviewed_in_their_months(3, "landfall");
    let mean = shares.iter().sum::<f64>() / shares.len() as f64;
    assert!((mean - 1.0 / 12.0).abs() < 0.03, "mean share due {mean}: {shares:?}");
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

/// Island 5 under the game's rules with six families and the switch on, played
/// month by month to 1752. After every month's close, the prices and wages a
/// review reads (the ring's mean) are each town's last twelve months, the
/// month just played among them, added January first, to the last digit; in
/// 1750, the months not yet played are the warm-up's last year. Towns founded
/// at a year's end are left out: their ring is their first year, by design.
#[test]
fn a_review_reads_the_last_twelve_months_prices_and_wages() {
    let mut P = save::params(Rules::Game, 5, 6);
    P.end_year = Some(1752);
    P.firms.by_month = true;
    let mut s = sim::start(&P, Rules::Game.content());
    let towns: Vec<usize> = (0..s.st.T_max).filter(|&i| s.st.town_active[i]).collect();
    let G = s.st.price.cols;
    // the twelve slots as the test keeps them: the warm-up's year until a month is played
    let mut slots: Vec<(Mat, Vec<f64>)> = vec![(s.st.pbar.clone(), s.st.wbar.clone()); 12];
    let mut checked = 0;
    while s.year <= s.end_year {
        for month in 0..12 {
            sim::run_month(&mut s, month).expect("money is conserved every month");
            slots[month] = (s.st.price.clone(), s.st.wage.clone());
            let (p, w) = by_month::ring_means(&s.st);
            for &i in &towns {
                let mut wi = 0.0;
                for (_, sw) in &slots {
                    wi += sw[i];
                }
                assert!(w[i] == wi / 12.0, "town {i}'s wage read in {}-{month}: {} against {}", s.year, w[i], wi / 12.0);
                for g in 0..G {
                    let mut pg = 0.0;
                    for (sp, _) in &slots {
                        pg += sp[(i, g)];
                    }
                    assert!(p[(i, g)] == pg / 12.0, "town {i}'s price of good {g} read in {}-{month}", s.year);
                }
            }
            checked += 1;
        }
        sim::end_year(&mut s);
    }
    assert_eq!(checked, 36);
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
