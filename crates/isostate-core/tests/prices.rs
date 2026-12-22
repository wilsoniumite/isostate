//! `prices`: merchants who mark prices with their stock and stop buying into a
//! glut (docs/rules/prices.md): that it does what it says.
#![allow(non_snake_case)]

use isostate_core::econ::{money_total, step_month};
use isostate_core::prices::{self, PriceParams};
use isostate_core::sim::{self, RunResult, Sim};
use isostate_core::{Params, test_content, test_params};

fn params(seed: u64, end_year: i64, prices: PriceParams) -> Params {
    let mut P = test_params();
    P.seed = seed;
    P.end_year = Some(end_year);
    P.prices = prices;
    P
}

fn run(P: &Params) -> RunResult {
    // run_with checks every month that money only changed by what was issued
    sim::run_with(P, test_content(), false, true).expect("money conserved")
}

fn run_to(P: &Params, year: i64) -> Sim {
    let mut s = sim::start(P, test_content());
    while s.year <= year {
        sim::run_year(&mut s).expect("money conserved");
    }
    s
}

#[test]
fn twenty_years_conserve_money() {
    let P = params(5, 1770, PriceParams::game());
    run(&P);
}

#[test]
fn a_price_stands_off_its_anchor_with_the_stock() {
    let P = params(3, 1752, PriceParams::game());
    let s = run_to(&P, 1751);
    let C = &s.content;
    let (t, g) = (0, C.gi("iron"));
    let (lo, hi) = (P.price_floor * C.base_price[g], P.price_ceiling * C.base_price[g]);
    let mark = |P: &Params, gap: f64, imbalance: f64| -> (f64, f64) {
        let mut st = s.st.clone();
        st.price_anchor[(t, g)] = 6.0;
        st.price[(t, g)] = 6.0;
        prices::mark(&mut st, P, t, g, gap, imbalance, lo, hi, isostate_core::tree::decay(C)[g]);
        (st.price_anchor[(t, g)], st.price[(t, g)])
    };
    // the anchor moves as the port's price does
    let port_step = |gap: f64, imb: f64| 6.0 * (P.price_speed * gap + P.price_flow * imb).clamp(-0.12, 0.12).exp();
    for (gap, imb) in [(0.4, 0.2), (-0.7, -1.0), (1.0, 1.0), (0.0, 0.0)] {
        let (a, _) = mark(&P, gap, imb);
        assert_eq!(a.to_bits(), port_step(gap, imb).to_bits());
    }
    // thin shelves: the price goes above the anchor; full ones: below; at the target stock: on it
    let (a, p) = mark(&P, 0.2, 0.0);
    assert!((p / a - (0.5f64 * 0.2).exp()).abs() < 1e-12);
    let (a, p) = mark(&P, -0.2, 0.0);
    assert!((p / a - (-0.5f64 * 0.2).exp()).abs() < 1e-12);
    let (a, p) = mark(&P, 0.0, 0.0);
    assert!((p / a - 1.0).abs() < 1e-12);
    // never more than 12 per cent in a month
    let (_, p) = mark(&P, 1.0, 1.0);
    assert!((p / 6.0 - 0.12f64.exp()).abs() < 1e-12);
    // with no markup the price is the anchor, which is the port's rule
    let mut flat = P.clone();
    flat.prices.markup = 0.0;
    let (a, p) = mark(&flat, 0.4, 0.2);
    assert!((p - a).abs() < 1e-12 && a.to_bits() == port_step(0.4, 0.2).to_bits());
}

/// A good that spoils (services, half a month) is priced at its anchor
/// whatever the shelves hold, while a good that keeps (iron) is marked.
#[test]
fn a_good_that_spoils_carries_no_markup() {
    let P = params(3, 1752, PriceParams::game());
    let s = run_to(&P, 1751);
    let C = &s.content;
    // each good's loss a month, as its card in the content says
    let decay = isostate_core::tree::decay(C);
    let t = 0;
    let mark = |P: &Params, g: usize, gap: f64| -> (f64, f64) {
        let mut st = s.st.clone();
        st.price_anchor[(t, g)] = 6.0;
        st.price[(t, g)] = 6.0;
        let (lo, hi) = (P.price_floor * C.base_price[g], P.price_ceiling * C.base_price[g]);
        prices::mark(&mut st, P, t, g, gap, 0.0, lo, hi, decay[g]);
        (st.price_anchor[(t, g)], st.price[(t, g)])
    };
    // which goods spoil, under the game's content: services among them, iron not
    let spoil: Vec<&str> = (0..C.G).filter(|&g| decay[g] > prices::SPOILS).map(|g| C.good_name[g].as_str()).collect();
    assert!(spoil.contains(&"services") && !spoil.contains(&"iron"), "{spoil:?}");
    let (services, iron) = (C.gi("services"), C.gi("iron"));
    // (gaps small enough that the month's step of at most 12 per cent does not bind)
    for gap in [0.2, -0.2] {
        let (a, p) = mark(&P, services, gap);
        assert_eq!(p.to_bits(), a.to_bits(), "services at gap {gap}: priced at the anchor");
        let (a, p) = mark(&P, iron, gap);
        assert!((p / a - (0.5 * gap).exp()).abs() < 1e-12, "iron at gap {gap}: marked as before");
    }
}

#[test]
fn a_new_town_takes_its_mother_towns_anchors() {
    let P = params(3, 1752, PriceParams::game());
    let s = run_to(&P, 1750);
    let (C, mut st) = (s.content.clone(), s.st);
    let n = (0..st.T_max).find(|&t| !st.town_active[t]).expect("room for a town");
    let G = st.price.cols;
    assert!((0..G).any(|g| st.price_anchor[(n, g)] != st.price_anchor[(0, g)]), "the empty slot already matches");
    assert!((0..G).any(|g| st.pexp[(n, g)] != st.pexp[(0, g)]), "the empty slot already expects her prices");
    // a site on her doorstep: her anchors, and exactly what her people expect
    let home = st.town_node[0];
    assert_eq!(st.dcatch[home], 0.0);
    prices::found_town(&mut st, &C, &P, n, 0, home);
    assert!((0..G).all(|g| st.price_anchor[(n, g)] == st.price_anchor[(0, g)]));
    assert!((0..G).all(|g| st.pexp[(n, g)] == st.pexp[(0, g)]));
    // a site at the far edge of her country: what a load from there fetched,
    // her expected price less the carriage, and never under the floor
    let site = (0..st.N).filter(|&c| st.catch[c] == 0 && st.dcatch[c].is_finite()).max_by(|&a, &b| st.dcatch[a].total_cmp(&st.dcatch[b])).unwrap();
    assert!(st.dcatch[site] > 2.0, "her country is too small to tell");
    prices::found_town(&mut st, &C, &P, n, 0, site);
    assert!((0..G).all(|g| st.price_anchor[(n, g)] == st.price_anchor[(0, g)]));
    for g in 0..G {
        let net = st.pexp[(0, g)] - isostate_core::carriage::freight_at(&st, &P, 0) * C.weight[g] * st.dcatch[site];
        assert_eq!(st.pexp[(n, g)], net.max(isostate_core::longrun::floor(&st, &P, &C, g)), "{}", C.good_name[g]);
        assert!(st.pexp[(n, g)] > 0.0);
    }
    let coal = C.gi("coal");
    assert!(st.pexp[(n, coal)] < st.pexp[(0, coal)], "coal is heavy: it fetched less out there");
}

/// Towns and goods where some works is making the good.
fn made_somewhere(s: &Sim) -> Vec<(usize, usize)> {
    let (st, C) = (&s.st, &s.content);
    let mut v: Vec<(usize, usize)> = (0..st.F_count).filter(|&f| st.f_alive[f] && st.f_K[f] > 0.0).map(|f| (st.f_town[f], st.output(C, f))).collect();
    v.sort();
    v.dedup();
    v
}

/// Towns with a long stock of a made good need less of its works this month,
/// and they hire less. (Read through the merchants' brake on a works until 20
/// December 2026; since then through the month's line, whose need is what is
/// asked less what the shelf keeps, docs/designs/supply.md, piece 3. The brake
/// off left the works' month as it was; the line has no brake, and that half
/// went. Since 21 December 2026 the long stock stands in every town: the line
/// carries a made good between towns, and with the stock in the works' own
/// town alone the other towns' asking kept the same hands at work.)
#[test]
fn merchants_with_long_stocks_take_less_and_the_works_hire_less() {
    let P = params(3, 1760, PriceParams::game());
    let s = run_to(&P, 1755);
    let C = &s.content;
    let iron = C.gi("iron");
    // (the iron town whose furnaces keep most hands, since 21 December 2026: the first iron town
    // by number, Garsea on the old country as full as England, has its iron brought, and its two
    // furnaces stand idle whatever the shelves hold)
    let hands_at = |t: usize| -> f64 { (0..s.st.F_count).filter(|&f| s.st.f_alive[f] && s.st.f_town[f] == t && s.st.output(C, f) == iron).map(|f| s.st.f_labor[f]).sum() };
    let (t, _) = made_somewhere(&s).into_iter().filter(|&(_, g)| g == iron).max_by(|a, b| hands_at(a.0).total_cmp(&hands_at(b.0))).expect("an iron town");
    let iron_works: Vec<usize> = (0..s.st.F_count).filter(|&f| s.st.f_alive[f] && s.st.f_town[f] == t && s.st.output(C, f) == iron).collect();
    let step = |P: &Params, months: f64| -> (f64, f64, f64) {
        let mut st = s.st.clone();
        for tt in 0..st.T_max.min(st.inv.rows) {
            st.inv[(tt, iron)] = months * st.outflow[(tt, iron)];
        }
        let (before, issued) = (money_total(&st), st.issued);
        step_month(&mut st, C, P);
        let drift = money_total(&st) - before - (st.issued - issued);
        assert!(drift.abs() < 1e-6 * before, "money drifted by {drift}");
        (iron_works.iter().map(|&f| st.f_labor[f]).sum(), st.town_prod[(t, iron)] - s.st.town_prod[(t, iron)], st.wage[t])
    };
    // (three months of stock was short of a glut under the brake; the line needs nothing of a
    // works whose town holds more than a month past what is asked, so the short stock is half
    // a month since 20 December 2026)
    let (hands_short, made_short, wage_short) = step(&P, 0.5);
    // (seven and a half months: read again on the tests' land of the ores, goods.md, piece 4, where the
    // town's iron works are held as much by their ore and fuel as by their merchants, and seven months'
    // stock moved their hands by a part in three thousand and their make not at all)
    let (hands_long, made_long, wage_long) = step(&P, 7.5);
    let (hands_glut, made_glut, _) = step(&P, 30.0);
    assert!(hands_short > 0.0 && made_short > 0.0);
    assert!(hands_long < hands_short && made_long < made_short, "seven and a half months of stock should mean short time: hands {hands_long} against {hands_short}, made {made_long} against {made_short}");
    assert!(hands_glut <= hands_long && made_glut <= made_long);
    assert!(wage_long <= wage_short, "works on short time do not bid the wage up");
    // (one month of the worst glut cut the hands by a tenth to a half under the brake; the
    // line needs nothing of a works whose town's shelf holds thirty months, loosened on 20
    // December 2026 to: fewer)
    assert!(hands_glut < hands_short, "{hands_glut} against {hands_short}");
}

#[test]
fn an_order_cap_can_make_a_tiny_newton_step_miss_the_clearing_wage() {
    use isostate_core::econ::{bisect_log_wage, excess_demand_root};
    use isostate_globe::m;

    // Two land sectors with alpha 1/2. The larger one reaches its order
    // at wage one. The slope there looks steep, but only the smaller
    // sector asks for extra hands below that wage.
    let demand = |x: f64| {
        let v = m::powf(m::exp(x), -2.0);
        let hands = 1.0 + 0.15 * (v.min(1.0) + 1e-8 * v - 1.0);
        let slope = if v > 1.0 { -0.3e-8 * v } else { -0.3 * v - 0.3e-8 * v };
        (hands, slope)
    };
    let supply = demand(0.0).0.next_up();
    let too_much = |x| demand(x).0 > supply;
    let (lo, hi) = (m::ln(0.5), m::ln(2.0));
    let root = excess_demand_root(lo, hi, &too_much, |x| {
        let (d, dd) = demand(x);
        (d - supply, dd)
    });
    let plain = bisect_log_wage(lo, hi, &too_much, None);
    assert!(plain < -1e-8);
    assert_eq!(bisect_log_wage(lo, hi, &too_much, root).to_bits(), plain.to_bits());
}

#[test]
fn the_wage_search_checks_predictions_on_both_sides_of_the_root() {
    use isostate_core::econ::bisect_log_wage;
    let demand = |x| x < 0.0;
    let plain = bisect_log_wage(-1.0, 1.0, &demand, None);
    for estimate in [-0.5, 0.5] {
        assert_eq!(bisect_log_wage(-1.0, 1.0, &demand, Some(estimate)).to_bits(), plain.to_bits());
    }
}

/// The wage root-finder (`econ::excess_demand_root`) takes Newton steps on excess
/// demand and tells the bisection which way to go at midpoints far from the root.
/// That is only right if excess demand falls as the wage rises. The merchants'
/// take multiplies each works' utilisation by a number fixed before the wage is
/// sought, so it should be; here the shortcut is held to the plain bisection,
/// every midpoint evaluated, month by month, in years when the brake is biting.
#[test]
fn the_wage_shortcut_agrees_with_the_plain_bisection() {
    // a brake that bites often, to give the check something to chew on, and the game's
    // (the harsh one had a floor of a tenth of capacity until the floor became a
    // constant, nothing, in stage 5 of the pass over the rules)
    let harsh = PriceParams { glut_months: 1.0, glut_stop_months: 2.5, ..PriceParams::game() };
    for pp in [harsh, PriceParams::game()] {
        let P = params(11, 1760, pp);
        let mut s = run_to(&P, 1753);
        let C = s.content.clone();
        let (mut biting, mut months) = (0, 0);
        for _ in 0..3 {
            for month in 0..12 {
                // (the works the month's line runs short, where the merchants' brake bit until
                // 20 December 2026)
                let fi: Vec<usize> = (0..s.st.F_count).filter(|&f| s.st.f_alive[f] && s.st.f_K[f] > 1e-9).collect();
                biting += fi.iter().filter(|&&f| isostate_core::line::run_share(&s.st, f) < 1.0).count();
                let mut plain = s.st.clone();
                plain.plain_bisection = true;
                step_month(&mut plain, &C, &P);
                sim::run_month(&mut s, month).expect("money conserved");
                for t in 0..s.st.T_max {
                    assert_eq!(s.st.wage[t].to_bits(), plain.wage[t].to_bits(), "{}-{month}, town {t}: {} against {}", s.year, s.st.wage[t], plain.wage[t]);
                }
                months += 1;
            }
            // the year end, as sim::run_year has it
            let year = s.year;
            let Sim { st, content, params, rngs, events, .. } = &mut s;
            sim::yearly(st, content, params, rngs, year, events, false);
            s.year += 1;
        }
        assert_eq!(months, 36);
        if P.prices.glut_months < 2.0 {
            assert!(biting > 100, "the harsh brake bit only {biting} works-months: the check saw too little");
        }
    }
}

/// The brake on a glut leans on two numbers it does not own: the stock
/// merchants mean to hold (`price_target_months`) and the most a town may ship
/// in a month (`trade_cap`), which sets the least stock a town that only ships
/// holds. A brake that is full on by the larger of the two is refused where the
/// settings are read, in a sentence that names them; one that starts below it
/// and is still easing off there is not, since such brakes measured as well as
/// the game's.
#[test]
fn the_brake_moves_with_the_two_numbers_it_leans_on() {
    let game = isostate_core::test_params();
    // the game's brake is full on well above both
    assert!((prices::brake_floor(&game) - 1.0 / 0.3).abs() < 1e-12, "the floor is 1 / trade_cap at the game's numbers");
    assert!(game.prices.glut_stop_months > prices::brake_floor(&game));
    assert_eq!(game.check(), Ok(()));
    // a cap on shipments of an eighth means a town that only ships holds eight months,
    // where the game's brake is full on: refused
    let err = game.with_json_overrides(r#"{"trade_cap": 0.125}"#).expect_err("a brake full on at 8 months, on a floor of 8");
    assert!(err.contains("prices.glut_stop_months is 8") && err.contains("above 8 months") && err.contains("trade_cap of 0.125 "), "{err}");
    // and so is a stock target where the brake is full on
    let err = game.with_toml_overrides("price_target_months = 8.0\n").expect_err("a brake full on at the target stock");
    assert!(err.contains("prices.glut_stop_months") && err.contains("price_target_months (8)"), "{err}");
    // and the brake the prices page saw choke every works, full on at 0.6 months
    let err = game.with_json_overrides(r#"{"prices": {"glut_months": 0.5, "glut_stop_months": 0.6}}"#).expect_err("a brake full on under the target");
    assert!(err.contains("prices.glut_stop_months is 0.6"), "{err}");
    // brakes that start below the floor and still ease off above it are read: the
    // page's 0.5 to 40, the sensitivity probe's 2 and 3, and the cliff at 4
    for over in [r#"{"prices": {"glut_months": 0.5, "glut_stop_months": 40}}"#, r#"{"prices": {"glut_months": 2}}"#, r#"{"prices": {"glut_months": 3}}"#, r#"{"prices": {"glut_months": 2, "glut_stop_months": 4.5}}"#, r#"{"prices": {"glut_stop_months": 4}}"#] {
        game.with_json_overrides(over).unwrap_or_else(|e| panic!("{over}: {e}"));
    }
    // moved together, it is read
    let moved = game.with_json_overrides(r#"{"trade_cap": 0.125, "prices": {"glut_months": 9, "glut_stop_months": 12}}"#).expect("the brake moved with the cap");
    assert!(moved.prices.glut_stop_months > prices::brake_floor(&moved));
    // with the brake off there is nothing to hold
    game.with_json_overrides(r#"{"trade_cap": 0.125, "prices": {"glut_months": 0}}"#).expect("no brake");
    // a file says which file it was
    let dir = std::env::temp_dir().join(format!("isostate-prices-brake-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("cap.toml");
    std::fs::write(&file, "trade_cap = 0.125\n").unwrap();
    let err = game.load_over(&file).expect_err("the file's cap is under the brake");
    assert!(err.contains("cap.toml") && err.contains("prices.glut_stop_months"), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}
