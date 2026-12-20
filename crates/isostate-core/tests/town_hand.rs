//! The hand on a town's making (docs/designs/sandbox.md at v0.6.0, "Built: the hand on
//! a town's making"; edits.rs, TOWN-FLOW-HAND): a method turned off in a town
//! founds no works there until it is turned on again; a kind closed and
//! forbidden waits for the year's turn and leaves no works of it standing; the
//! panel's offers are the tray's own edits, judged by the same function; a
//! session with the panel's edits saved and loaded, and a run with no window
//! given the same edits as a dated list, come back the same to the last digit;
//! and asking the making changes nothing.
//!
//! Every case is played on island 7 under the game's rules
//! (`Game::new`), and compares a game with a copy of itself. They lean on the
//! works rule, which sizes a works by hand and says whether a square has
//! room, and on the books (`accounts.enabled`), which the making is drawn
//! from; `at` asserts that the books are open.
#![allow(non_snake_case)]

use isostate_core::econ;
use isostate_core::edits::{self, Edit};
use isostate_core::inspect::{self, Thing};
use isostate_core::making::Making;
use isostate_core::save::{Done, Game, Order};

fn by_hand(edit: Edit) -> Order {
    Order::ByHand { edit }
}

/// Island 7 played `years` years from its start, at the turn.
fn at(years: usize) -> Game {
    let mut g = Game::small(7, 1_000);
    for _ in 0..years {
        g.year().unwrap();
        g.turn();
    }
    assert!(g.sim.params.accounts.enabled, "played with the books open");
    g
}

fn biggest(g: &Game) -> usize {
    let st = &g.sim.st;
    (0..st.T_max).filter(|&t| st.town_active[t]).max_by(|&a, &b| st.pop[a].total_cmp(&st.pop[b])).unwrap()
}

fn making(g: &Game, t: usize) -> Making {
    inspect::tell(&g.sim, Thing::Making(t)).unwrap().making.unwrap()
}

fn drift(g: &Game) -> f64 {
    let st = &g.sim.st;
    let now = econ::money_total(st);
    (now - (st.money_start + st.issued + st.by_hand.money)).abs() / now.max(1.0)
}

/// Works founded in town t of method m from `year` on.
fn founded(g: &Game, t: usize, m: usize, year: i64) -> usize {
    let st = &g.sim.st;
    (0..st.F_count).filter(|&f| st.f_town[f] == t && st.method(f) == m && st.f_born[f] >= year).count()
}

#[test]
fn a_method_turned_off_founds_no_works_in_its_town_until_it_is_turned_on() {
    let base = at(40);
    // the town and method the island founds most of over the next eight years, untouched
    // (its biggest town until 19 December 2026: since a plan reads the price's path, a
    // town whose prices stand near what things cost there grows its works and founds
    // none, as the biggest did here from 1790 to 1797)
    let mut plain = base.clone();
    for _ in 0..8 {
        plain.year().unwrap();
        plain.turn();
    }
    let C = &base.sim.content;
    // (of the methods the town knows already: one learnt later is refused by hand for
    // that before it is refused for being turned off. With the earners of 18 December
    // 2026 the method founded most, coke blast furnaces, was learnt there after 1790.)
    let known = |t: usize, m: usize| base.sim.st.know[(t, m)] > 0.02;
    let towns: Vec<usize> = (0..base.sim.st.T_max).filter(|&t| base.sim.st.town_active[t]).collect();
    let (t, m) = towns
        .iter()
        .flat_map(|&t| (0..C.M).filter(move |&m| known(t, m)).map(move |m| (t, m)))
        .max_by_key(|&(t, m)| (founded(&plain, t, m, 1790), std::cmp::Reverse(t), std::cmp::Reverse(m)))
        .unwrap();
    let untouched = founded(&plain, t, m, 1790);
    eprintln!("{} untouched, 1790-1797: {untouched} new works of {}", base.sim.st.town_name[t], C.method_label[m]);
    assert!(untouched > 0, "a town founds works of some method in eight years");

    let mut g = base.clone();
    let method = C.method_name[m].clone();
    assert_eq!(g.give(by_hand(Edit::Forbid { town: t, method: method.clone() })).unwrap(), Done::Done);
    let ev = g.sim.events.last().unwrap();
    eprintln!("{}\n  {}", ev.title, ev.text);
    assert_eq!((ev.kind.as_str(), ev.town), ("hand", Some(t)));
    assert!(ev.title.starts_with("By hand: ") && ev.title.contains("turned off in"), "{}", ev.title);
    assert!(edits::forbidden(&g.sim.st, t, m));
    // a second time is refused in its own words, and so is a works of it by hand on any square of the town
    let again = g.give(by_hand(Edit::Forbid { town: t, method: method.clone() })).unwrap_err();
    assert!(again.contains("turned off in") && again.contains("already"), "{again}");
    let st = &g.sim.st;
    let square = st.town_cells[t].iter().copied().find(|&c| edits::works_offered(&g.sim, c).is_ok()).expect("a square a works may stand on");
    let why = g.clone().give(by_hand(Edit::BuildWorks { method: method.clone(), cell: square })).unwrap_err();
    eprintln!("refused: {why}");
    assert!(why.contains("may not be built in") && why.contains("turned off there by hand"), "{why}");
    // and the panel's menu says so
    let mk = making(&g, t);
    let kind = mk.hand_of(C.method_out[m]).expect("the kind is on the chart");
    assert!(kind.methods.iter().any(|x| x.method == m && x.forbidden));
    assert!(kind.by_hand.iter().any(|l| l.contains("turned off in")), "{:?}", kind.by_hand);

    let mut on = g.clone();
    for _ in 0..8 {
        g.year().unwrap();
        g.turn();
    }
    let after = founded(&g, t, m, 1790);
    eprintln!("turned off at the turn of 1790: {after} new works of it to 1797");
    assert_eq!(after, 0, "no works of a method turned off is founded in its town");
    assert!(drift(&g) < 1e-6);

    // turned on again, it is as the island judges it; a second time is refused
    let why = on.clone().give(by_hand(Edit::Allow { town: t, method: "no_such_method".into() })).unwrap_err();
    assert!(why.contains("no method called"), "{why}");
    assert_eq!(on.give(by_hand(Edit::Allow { town: t, method: method.clone() })).unwrap(), Done::Done);
    assert!(on.sim.events.last().unwrap().title.contains("turned on again in"));
    assert!(on.sim.st.by_hand.forbidden.is_empty());
    let why = on.give(by_hand(Edit::Allow { town: t, method })).unwrap_err();
    assert!(why.contains("is not turned off in"), "{why}");
}

#[test]
fn a_kind_closed_and_forbidden_waits_for_the_turn_and_leaves_none_standing() {
    let mut g = at(40);
    let t = biggest(&g);
    let C = g.sim.content.clone();
    // the kind of the town with most works standing
    let mk = making(&g, t);
    let kind = mk.hand.iter().max_by_key(|k| (k.standing.len(), std::cmp::Reverse(k.good))).unwrap().clone();
    let g_ = kind.good;
    let n = kind.standing.len();
    eprintln!("{}: {} works making {} in January 1790", g.sim.st.town_name[t], n, C.good_label[g_]);
    assert!(n >= 2);
    for _ in 0..3 {
        g.month().unwrap();
    }
    let edit = Edit::CloseKind { town: t, good: kind.good_name.clone() };
    assert_eq!(g.give(by_hand(edit.clone())).unwrap(), Done::Waits, "given in April it waits for the turn");
    assert_eq!(g.waiting.len(), 1);
    assert!(edits::kind_works(&g.sim.st, &C, t, g_).len() >= n - 1, "nothing closes before the turn");
    g.year().unwrap();
    let out = g.turn();
    eprintln!("{out:?}");
    let ev = g.sim.events.iter().rev().find(|e| e.kind == "hand").unwrap();
    eprintln!("{}\n  {}", ev.title, ev.text);
    assert!(ev.title.starts_with("By hand: the works making") && ev.title.contains("no more may be built there"), "{}", ev.title);
    assert!(edits::kind_works(&g.sim.st, &C, t, g_).is_empty(), "none stands after the turn");
    assert!((0..C.M).filter(|&m| C.method_out[m] == g_).all(|m| edits::forbidden(&g.sim.st, t, m)));
    for _ in 0..4 {
        g.year().unwrap();
        g.turn();
    }
    assert!(edits::kind_works(&g.sim.st, &C, t, g_).is_empty(), "and none is founded in four years");
    assert!(drift(&g) < 1e-6);
    // a second time there is nothing to do, and an unknown good is refused
    let why = g.clone().give(by_hand(edit)).unwrap_err();
    assert!(why.contains("every way of making it is turned off there already"), "{why}");
    let why = g.give(by_hand(Edit::CloseKind { town: t, good: "moonshine".into() })).unwrap_err();
    assert!(why.contains("no good called"), "{why}");
}

#[allow(unused_imports)]
use isostate_core::{test_content, test_params};
