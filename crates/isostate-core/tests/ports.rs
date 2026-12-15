//! Ports as built (docs/rules/ports.md): off, nothing is kept and the cost
//! graph is the game's; on, only the edges between a cell and the water
//! move, each to its berth's charge; a berth is never built or inherited
//! where its saving does not pay; money balances to the penny while the
//! harbour trusts build; and every row of `data/ports.toml` says where it
//! comes from.
//!
//! Played on the tests' frozen island (`params::test_island`), under the game's
//! rules with the ports set by name, and the rules its cases lean on set by
//! name too: the crossings, whose `hurdle` and `rate` the trusts read, as the
//! game has them on 15 December 2026.
#![allow(non_snake_case)]

use isostate_core::ports::{self, LANDING, PortState};
use isostate_core::*;

/// The frozen island to `end`, with the ports on or off and the crossings' hurdle given.
fn params(on: bool, end: i64, hurdle: f64) -> Params {
    let mut P = params::test_island();
    P.seed = 3;
    P.end_year = Some(end);
    P.crossings = crossings::CrossingParams::game();
    P.crossings.hurdle = hurdle;
    P.ports = if on { ports::PortParams::game() } else { ports::PortParams::default() };
    P
}

#[test]
fn off_nothing_is_kept_and_on_only_the_shore_edges_move() {
    assert!(!default_params().ports.enabled, "asleep: off in the game's rules");
    let P = params(false, 1752, 0.05);
    let off = sim::run_with(&P, default_content(), false, true).expect("money is conserved");
    assert!(off.state.ports == PortState::default());
    assert!(!off.events.iter().any(|e| e.kind == "port"));
    assert!(ports::facts(&off).is_empty());
    // the same state's graph made again with the switch on: every edge that does not
    // join a cell to the water is the off graph's to the bit, and every one that does
    // costs its berth's charge
    // (both made again from the year's end, which the year's close has moved on since its graph was made)
    let mut was = off.state.clone();
    land::update_transport(&mut was, &off.content, &P);
    let mut st = off.state.clone();
    let mut on = P.clone();
    on.ports.enabled = true;
    land::update_transport(&mut st, &off.content, &on);
    let (g0, g1) = (&was.graph, &st.graph);
    let w = &st.world;
    let (mut shore, mut moved) = (0, 0);
    for a in 0..st.N {
        for k in 0..8 {
            let e = a * 8 + k;
            let Some(b) = transport::neighbour(w.H, w.W, a, k) else { continue };
            let land = if w.land[a] && !w.land[b] { Some(a) } else if w.land[b] && !w.land[a] { Some(b) } else { None };
            let lf = w.landform.as_ref().unwrap();
            let edge = land.filter(|&l| { let water = if l == a { b } else { a }; !(lf.lake[water] && w.navigable[l]) && !lf.is_wild(l) });
            match edge {
                None => assert_eq!(g0.w[e].to_bits(), g1.w[e].to_bits(), "edge {e} moved"),
                Some(l) if g0.w[e].is_finite() => {
                    shore += 1;
                    moved += (g0.w[e] != g1.w[e]) as usize;
                    let want = ports::charge(st.ports.berth[l], st.hl.year).max(1e-3);
                    assert!((g1.w[e] - want).abs() < 1e-12, "edge {e}: {} against {want}", g1.w[e]);
                }
                _ => {}
            }
        }
    }
    assert!(shore > 0 && moved > 0, "{shore} shore edges, {moved} moved");
}

#[test]
fn a_berth_is_never_built_where_its_saving_does_not_pay() {
    // no saving pays a hurdle this high: nothing is built and nothing is inherited, but
    // what nature made (the mouths of navigable tideways) and nothing more
    let r = sim::run_with(&params(true, 1800, 1e12), default_content(), false, true).expect("money is conserved");
    let ps = &r.state.ports;
    assert!(ps.built.is_empty() && ps.works.is_empty(), "{:?}", ps.built);
    assert!(!r.state.projects.iter().any(|pr| pr.serves == ports::QUAY));
    for c in 0..r.state.N {
        assert!(ps.berth[c] == LANDING || ps.year[c] == ports::INHERITED, "cell {c}");
    }
}

#[test]
fn money_balances_to_the_penny_while_the_trusts_build() {
    // with no hurdle, every berth that saves anything pays: the trusts build what their rate allows
    let r = sim::run_with(&params(true, 1830, 0.0), default_content(), false, true).expect("money is conserved every month");
    let st = &r.state;
    let drift = econ::money_total(st) - (st.money_start + st.issued);
    assert!(drift.abs() <= 1e-9 * econ::money_total(st), "money drifted by {drift:e}");
    let ps = &st.ports;
    let built: Vec<&ports::Built> = ps.built.iter().filter(|b| !b.inherited).collect();
    assert!(!built.is_empty(), "the trusts build");
    for b in &built {
        assert!(b.cost > 0.0, "a berth built cost money");
        assert_eq!(ps.berth[b.cell], b.kind.max(ps.berth[b.cell]));
    }
    // a berth once built stands, and the newest at a cell is the one there
    for c in 0..st.N {
        if let Some(b) = ps.built.iter().rev().find(|b| b.cell == c) {
            assert_eq!(ps.berth[c], b.kind, "cell {c}");
        }
    }
    assert!(st.projects.iter().all(|pr| pr.cash >= 0.0));
    assert!(r.events.iter().any(|e| e.kind == "port" && e.title.contains(" builds a ")));
    // the record's header and the live year carry the berths
    assert_eq!(ports::ports_out(st).len(), (0..st.N).filter(|&c| ps.berth[c] != LANDING).count());
}

#[test]
fn every_row_of_the_berths_table_carries_its_source() {
    let t = ports::table();
    assert_eq!(t.berth.len(), ports::KINDS);
    let marked = |s: &str| s.contains("read") || s.contains("summary") || s.contains("memory");
    for b in &t.berth {
        assert!(!b.source.is_empty(), "{}", b.name);
        assert!(!b.rows.is_empty(), "{}", b.name);
        for r in &b.rows {
            assert!(marked(&r.note), "{} {}: {:?}", b.name, r.year, r.note);
            assert!(r.ship > 0.0 && r.handling > 0.0 && r.time > 0.0, "{} {}", b.name, r.year);
        }
        assert!(b.rows.windows(2).all(|w| w[0].year < w[1].year), "{}", b.name);
    }
    assert!(!t.ships.is_empty() && t.ships.iter().all(|s| marked(&s.note)));
}
