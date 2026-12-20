//! Supply watches (docs/designs/supply.md, piece 1): every town's ways of
//! getting each good, cheapest first, and the plans read at the price they
//! leave. It watches: a run with it listening is the same run, to the byte, as
//! one without it.
#![allow(non_snake_case)]

use isostate_core::supply::{self, Origin, Way};
use isostate_core::*;

const END: i64 = 1756;

/// Play to `END`, the watch listening to every year or not.
fn play(watch: bool) -> (sim::Sim, supply::Watch, usize) {
    let mut P = test_params();
    P.end_year = Some(END);
    P.accounts.enabled = true;
    P.reckoning.enabled = true;
    plans::listen(watch);
    let mut s = sim::start(&P, tree::test_content());
    let mut w = supply::Watch::default();
    let mut notes = 0;
    while s.year <= END {
        sim::run_year(&mut s).expect("money is conserved every month");
        if watch {
            let n = plans::take();
            notes += n.len();
            w.year(&s.st, &s.content, &s.params, s.year - 1, &n);
        }
    }
    plans::listen(false);
    (s, w, notes)
}

/// The run's bytes, but for the time its measures took on this machine.
fn bytes(s: &sim::Sim) -> Vec<u8> {
    let mut s = s.clone();
    s.st.acct.seconds = 0.0;
    for x in &mut s.st.wc.searched {
        x.secs = 0.0;
    }
    state_file::bytes_of(&s)
}

#[test]
fn a_run_with_the_watch_is_the_same_run() {
    let (off, _, _) = play(false);
    let (on, w, notes) = play(true);
    assert!(bytes(&off) == bytes(&on), "the watch moved the run");
    let y = w.last.as_ref().expect("the watch read the last year");
    assert_eq!(y.year, END);
    let G = on.content.G;
    // it saw ways: works, the land, and goods brought
    let (mut works, mut land, mut brought, mut priced) = (0, 0, 0, 0);
    for t in (0..on.st.T_max).filter(|&t| on.st.town_active[t]) {
        for g in 0..G {
            let l = y.at(t, g);
            for w in &l.ways {
                assert!(w.cost.is_finite() && w.cap >= 0.0, "{w:?}");
                match w.from {
                    Origin::Works(_) => works += 1,
                    Origin::Sector(_) => land += 1,
                    Origin::Town(_) => brought += 1,
                    Origin::Plan => panic!("no plan stands on the year's line"),
                }
            }
            // cheapest first, and the line's price is the cost of one of its ways
            assert!(l.ways.windows(2).all(|p| p[0].cost <= p[1].cost));
            let p = y.line[t * G + g];
            if p.is_finite() {
                priced += 1;
                assert!(l.ways.iter().any(|w| w.cost == p));
            }
        }
    }
    assert!(works > 0 && land > 0 && brought > 0 && priced > 0, "works {works}, land {land}, brought {brought}, priced {priced}");
    assert!(notes > 0, "plans were written down");
    let text = w.lines(&on.st, &on.content);
    assert!(text.contains("supply 1756") && text.contains("against the reckoned"), "{text}");
}

#[test]
fn the_price_is_the_cost_of_the_last_way_needed() {
    let way = |cost: f64, cap: f64| Way { from: Origin::Plan, cost, cap, made: 0.0, joint: false };
    let ways = [way(1.0, 10.0), way(2.0, 5.0), way(4.0, 5.0)];
    assert_eq!(supply::price_at(&ways, 0.0), Some(1.0), "nothing asked: the first unit's cost");
    assert_eq!(supply::price_at(&ways, 10.0), Some(1.0));
    assert_eq!(supply::price_at(&ways, 12.0), Some(2.0));
    assert_eq!(supply::price_at(&ways, 20.0), Some(4.0));
    assert_eq!(supply::price_at(&ways, 21.0), None, "more is bought than every way gives: no way left");
    assert_eq!(supply::price_at(&[], 1.0), None);
}

/// Where buyers ask less as the price rises, the line clears at the cost of the
/// last way needed, or where they want just what the cheaper ways give.
#[test]
fn a_line_clears_where_what_is_asked_meets_what_the_ways_give() {
    let way = |cost: f64, cap: f64| Way { from: Origin::Plan, cost, cap, made: 0.0, joint: false };
    let asked = |p: f64| (20.0 - p).max(0.0);
    let near = |a: f64, b: f64| (a - b).abs() < 0.01;
    // the second way is needed: its cost
    let (p, q) = supply::clear(&[way(1.0, 5.0), way(10.0, 100.0)], &asked, true, 12.0).unwrap();
    assert!(near(p, 10.0) && near(q, 10.0), "{p} {q}");
    // buyers will not pay what the second costs: they take the first's five at 15
    let (p, q) = supply::clear(&[way(1.0, 5.0), way(18.0, 100.0)], &asked, true, 12.0).unwrap();
    assert!(near(p, 15.0) && near(q, 5.0), "{p} {q}");
    // past the last way, the same
    let (p, _) = supply::clear(&[way(1.0, 5.0)], &asked, true, 12.0).unwrap();
    assert!(near(p, 15.0), "{p}");
    // asked whatever the price: the last way needed, or none
    let fixed = |_: f64| 12.0;
    assert_eq!(supply::clear(&[way(1.0, 5.0), way(4.0, 10.0)], &fixed, false, 2.0), Some((4.0, 12.0)));
    assert_eq!(supply::clear(&[way(1.0, 5.0)], &fixed, false, 2.0), None);
}
