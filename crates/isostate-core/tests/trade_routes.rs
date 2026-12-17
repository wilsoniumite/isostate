//! Merchants who keep their routes (docs/rules/trade.md). Under
//! `trade.routes` what a route between two towns sent last month is kept and
//! grown while the gap between their prices more than pays the carriage, so a
//! lasting flow no longer needs a lasting gap. The switch is off under the
//! game's rules; with it off tests/golden_game.rs holds that nothing moved.
//! These tests hold that it is off and unwritten, how a route moves, and a gap
//! closing on two towns: played under the game's rules on the settled island
//! of area 7 with six families, with `trade.routes` set by name in each case
//! and every other rule the game's.
#![allow(non_snake_case)]

use isostate_core::*;

#[test]
fn off_by_default_and_not_written_while_off() {
    assert!(!default_params().trade.routes && !default_params().trade.local_first);
    let j = serde_json::to_string(&default_params()).unwrap();
    assert!(!j.contains("\"trade\""), "the parameters name the rule while it is off");
    let mut P = default_params();
    P.trade.routes = true;
    let j = serde_json::to_string(&P).unwrap();
    assert!(j.contains("\"routes\":true"));
    assert!(!j.contains("local_first"));
    let back: Params = serde_json::from_str(&j).unwrap();
    assert!(back.trade.routes);
}

#[test]
fn local_first_is_independent_of_routes_and_repeatable() {
    let off = params::test_island();
    let set = |p, value| params::set_field::<Params>(p, "trade.local_first", &serde_json::json!(value)).unwrap();
    let on = set(&off, true);
    assert!(on.trade.local_first && !on.trade.routes);
    assert!(rulebook::rulebook(&off).iter().any(|e| e.name == "trade.local_first" && e.value.as_bool() == Some(false)));
    let again = set(&on, false);
    assert_eq!(serde_json::to_string(&again).unwrap(), serde_json::to_string(&off).unwrap());

    // Two months from one state. Both arms are subject to the game's
    // monthly check that every payment reached another purse.
    let mut start = sim::start(&off, default_content());
    // A town loses its crop while its merchants still quote the low
    // price and send the little they have to well stocked neighbours.
    let g = start.content.good_name.iter().position(|v| v == "grain").unwrap();
    let st = &mut start.st;
    let t = st.ex_town[st.ex_sector.iter().position(|&s| start.content.sector_good[s] == g).unwrap()];
    for (i, &v) in st.ex_town.iter().enumerate() {
        if v == t && start.content.sector_good[st.ex_sector[i]] == g {
            st.ex_field[i] *= 0.1;
        }
    }
    for j in 0..st.T_max {
        st.inv[(j, g)] *= 10.0;
    }
    st.inv[(t, g)] = 0.0;
    st.price[(t, g)] *= 0.1;
    let play = |p: &Params| {
        let mut s = start.clone();
        s.params = p.clone();
        assert!(s.check_money);
        for month in 0..2 {
            sim::run_month(&mut s, month).unwrap();
        }
        assert!(s.st.trade_routes.is_empty());
        (s.st.inv, s.st.trade_F, s.st.merch_cash)
    };
    let traded = play(&on);
    assert_eq!(traded, play(&on));
    let stayed = play(&off);
    assert_eq!(stayed, play(&again));
    assert_ne!(traded.1, stayed.1);
}

#[test]
fn a_route_grows_while_the_gap_pays_and_shrinks_when_it_does_not() {
    let P = default_params();
    // off: nothing, and nothing kept
    assert_eq!(trade::route(&mut [], &P, 2, 1, 0, 1, 0, 0.2), 0.0);
    let mut r = vec![0.0; 4];
    let a = trade::route(&mut r, &P, 2, 1, 0, 1, 0, 0.1);
    assert!((a - 0.1 * P.trade_k).abs() < 1e-12);
    let b = trade::route(&mut r, &P, 2, 1, 0, 1, 0, 0.1);
    assert!((b - 0.2 * P.trade_k).abs() < 1e-12, "the route remembers and grows");
    // never past the cap on the stock
    for _ in 0..100 {
        trade::route(&mut r, &P, 2, 1, 0, 1, 0, 0.5);
    }
    assert_eq!(r[1], P.trade_cap);
    // a gap that does not pay the carriage takes it down, to nothing at least
    for _ in 0..100 {
        trade::route(&mut r, &P, 2, 1, 0, 1, 0, -0.05);
    }
    assert_eq!(r[1], 0.0);
    // the other routes untouched
    assert_eq!((r[0], r[2], r[3]), (0.0, 0.0, 0.0));
}

/// Each pair of towns and good the trade carries on, with the prices more than
/// 1.1 times the carriage apart while the cheaper town has stock: the gap
/// over the carriage, (cheaper, dearer, good).
fn apart(st: &State, C: &Content, P: &Params) -> Vec<(f64, usize, usize, usize)> {
    let A: Vec<usize> = (0..st.T_max).filter(|&t| st.town_active[t]).collect();
    let mut v = Vec::new();
    for g in tree::traded_goods(C) {
        for &i in &A {
            if !(st.inv[(i, g)] > 0.0) {
                continue;
            }
            for &j in &A {
                if i == j || !st.town_cost[(i, j)].is_finite() {
                    continue;
                }
                let tau = carriage::freight_at(st, P, i) * C.weight[g] * st.town_cost[(i, j)] + P.handling * st.price[(i, g)];
                let d = st.price[(j, g)] - st.price[(i, g)];
                if d > 1.1 * tau {
                    v.push((d / tau, i, j, g));
                }
            }
        }
    }
    v
}

/// Area 7's island in 1760, stepped two years from the same state with the
/// routes off and on. The two towns and the good whose prices stood furthest
/// apart over the carriage where the gap was under half the dearer price (so
/// not the clamp's), and the cheaper town had stock: with the routes on the
/// gap over the last six months is a small part of what it is off, and the
/// island's pairs apart are fewer. (Cloth from Granbourne to Glenwick when
/// written: 18.3 times the carriage at the start; over the last six months 16.0
/// off and 4.3 on, the month's prices swinging around it; 254 pairs apart off
/// and 182 on.)
#[test]
fn a_gap_held_open_by_the_brake_closes_on_two_towns() {
    let mut P = default_params();
    P.seed = 7;
    P.n_families = 6;
    P.end_year = Some(1759);
    P.trade.routes = false;
    let r = sim::run_with(&P, default_content(), false, true).expect("the run finishes");
    let (st0, C) = (r.state, r.content);
    let before = apart(&st0, &C, &P);
    let &(r0, i, j, g) = before
        .iter()
        .filter(|&&(_, i, j, g)| st0.price[(j, g)] - st0.price[(i, g)] < 0.5 * st0.price[(j, g)])
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .expect("prices apart");
    let ratio = |st: &State| {
        let tau = carriage::freight_at(st, &P, i) * C.weight[g] * st.town_cost[(i, j)] + P.handling * st.price[(i, g)];
        (st.price[(j, g)] - st.price[(i, g)]) / tau
    };
    let mut Pon = P.clone();
    Pon.trade.routes = true;
    let (mut off, mut on) = (st0.clone(), st0.clone());
    let mut said = Vec::new();
    let (mut last_off, mut last_on) = (0.0, 0.0);
    for month in 0..24 {
        econ::step_month(&mut off, &C, &P);
        econ::step_month(&mut on, &C, &Pon);
        if month >= 18 {
            last_off += ratio(&off) / 6.0;
            last_on += ratio(&on) / 6.0;
        }
        said.push(format!("month {month}: off {:.3} on {:.3}", ratio(&off), ratio(&on)));
    }
    let said = format!("{} to {}, {}: {r0:.3} at the start\n{}", st0.town_name[i], st0.town_name[j], C.good_name[g], said.join("\n"));
    eprintln!("{said}\nthe last six months: off {last_off:.3}, on {last_on:.3}");
    assert!(last_off > 1.1 * 3.0, "off, the gap closed by itself ({last_off:.3}): no case\n{said}");
    assert!(last_on < 0.4 * last_off, "on, the gap over the last six months is {last_on:.3} times the carriage, against {last_off:.3} off\n{said}");
    let (n_off, n_on) = (apart(&off, &C, &P).len(), apart(&on, &C, &P).len());
    eprintln!("pairs apart: {} at the start, {n_off} off, {n_on} on", before.len());
    assert!((n_on as f64) < 0.8 * n_off as f64, "on, nearly as many pairs apart as off ({n_on} against {n_off})");
}
