//! Goods made together (docs/rules/joint.md): `joint.enabled`, born off.
//!
//! - On with the game's content the run is the game's to the byte, on both
//!   starts: no card makes two goods, so the rule finds nothing to act on.
//! - On with the sheep's content of `tests/outputs.rs` (the game's with
//!   `mutton` and `slag` added, the pasture's `outputs = { wool = 1.0,
//!   mutton = 0.5 }` and the coke furnace's `outputs = { iron = 1.0, slag =
//!   0.3 }`, test values chosen for the arithmetic): the game is made, both
//!   co-products are made and booked, the books balance, slag that nothing
//!   buys falls below a twentieth of its base, the coke furnace is not put on
//!   short time by its slag and its use reads slag only as far as it is taken,
//!   and the price step reads what was offered.
//! - A pit with two outputs is refused under the switch, by name.
//! - Off, a content with two outputs is refused as before (`tests/outputs.rs`).
//!
//! Played on the tests' frozen island (`params::test_island`) under the game's
//! rules as they stand on 15 December 2026, with the joint rule set by name
//! and six families; the cases lean on the merchants' prices and their brake
//! (`prices`, on in the game) and the books (`accounts`), which are set by
//! name too.
#![allow(non_snake_case)]

use isostate_core::cli::{events_json, series_csv};
use isostate_core::content::{self, Content, DEFAULT_CONTENT_TOML, default_content_of};
use isostate_core::*;

/// The game's content as text with the test goods and the two cards' lists
/// (as `tests/outputs.rs` writes it), and, where `pit` is set, the coal pit
/// giving slag too.
fn sheep_text(pit: bool) -> String {
    let goods = "\n  { name = \"mutton\", label = \"Mutton\", weight = 1.0, price = 2.0, color = \"#777777\", decay = 0.002, stock0 = 0.0 },\
                 \n  { name = \"slag\", label = \"Slag\", weight = 1.0, price = 0.5, color = \"#777777\", decay = 0.002, stock0 = 0.0 },";
    let text = DEFAULT_CONTENT_TOML.replace("\r\n", "\n");
    let start = text.find("goods = [").expect("a list of goods");
    let close = start + text[start..].find("\n]").expect("the list's end");
    let text = format!("{}{}{}", &text[..close], goods, &text[close..]);
    let pasture = text.find("name = \"pasture\"").expect("the pasture's card");
    let wool = pasture + text[pasture..].find("good = \"wool\"\n").expect("its good");
    let text = format!("{}good = \"wool\"\noutputs = {{ wool = 1.0, mutton = 0.5 }}\n{}", &text[..wool], &text[wool + "good = \"wool\"\n".len()..]);
    let furnace = text.find("name = \"coke_furnace\"").expect("the coke furnace's card");
    let iron = furnace + text[furnace..].find("output = \"iron\"\n").expect("its output");
    let text = format!("{}output = \"iron\"\noutputs = {{ iron = 1.0, slag = 0.3 }}\n{}", &text[..iron], &text[iron + "output = \"iron\"\n".len()..]);
    if !pit {
        return text;
    }
    let mine = text.find("name = \"coalmine\"").expect("the coal pit's card");
    let coal = mine + text[mine..].find("good = \"coal\"\n").expect("its good");
    format!("{}good = \"coal\"\noutputs = {{ coal = 1.0, slag = 0.1 }}\n{}", &text[..coal], &text[coal + "good = \"coal\"\n".len()..])
}

/// The sheep's content at the game's stage of the tree.
fn sheep(pit: bool) -> Content {
    let text = sheep_text(pit);
    tree::lay(&default_content_of(&text).unwrap(), &text, tree::GAME_STAGE).unwrap()
}

/// The frozen island under the game's rules with six families, to `end`, the
/// rule on or off, the merchants' prices and the books set as the game has them.
fn params(on: bool, end: i64, landfall: bool) -> Params {
    let mut P = params::test_island();
    P.seed = 7;
    P.n_families = 6;
    P.end_year = Some(end);
    P.prices = prices::PriceParams::game();
    P.accounts = accounts::AccountsParams::game();
    if landfall {
        landfall::set_start(&mut P, "landfall").unwrap();
    }
    P.joint.enabled = on;
    P
}

#[test]
fn on_with_the_games_content_the_run_is_the_games_to_the_byte() {
    for landfall in [false, true] {
        let runs: Vec<sim::RunResult> = std::thread::scope(|s| {
            let hs: Vec<_> = [true, false].map(|on| s.spawn(move || sim::run_with(&params(on, 1751, landfall), default_content(), false, true).expect("money is conserved"))).into_iter().collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let (on, off) = (&runs[0], &runs[1]);
        let start = if landfall { "landfall" } else { "settled" };
        assert!(on.state.joint.together.is_empty() && on.state.joint.years.is_empty(), "{start}: the game's content has nothing made together");
        assert!(series_csv(on) == series_csv(off), "{start}: the months moved with the switch");
        assert!(events_json(on) == events_json(off), "{start}: the news moved with the switch");
        let pack = |r: &sim::RunResult| record::pack(&r.state, &r.content, &r.params, &r.events, &r.rec, "game", false);
        // the record carries the parameters, which say the switch: set it aside there
        let mut was = on.params.clone();
        was.joint.enabled = false;
        assert!(record::pack(&on.state, &on.content, &was, &on.events, &on.rec, "game", false) == pack(off), "{start}: the record moved with the switch");
        for (a, b) in [(&on.state.price, &off.state.price), (&on.state.price_anchor, &off.state.price_anchor), (&on.state.inv, &off.state.inv), (&on.state.pexp, &off.state.pexp)] {
            assert!(a.data.iter().zip(&b.data).all(|(x, y)| x.to_bits() == y.to_bits()), "{start}: a price or a stock moved with the switch");
        }
        assert!(on.state.wage.iter().zip(&off.state.wage).all(|(x, y)| x.to_bits() == y.to_bits()));
    }
}

#[test]
fn a_pit_with_two_outputs_is_refused_under_the_switch_by_name() {
    let e = sim::try_start(&params(true, 1751, false), sheep(true)).err().expect("a pit with two outputs is refused");
    for word in ["coalmine", "coal", "slag", "prospecting"] {
        assert!(e.contains(word), "{word:?} is not in {e:?}");
    }
    // and off, the sheep alone are refused as before, for the market they wait for
    let e = sim::try_start(&params(false, 1751, false), sheep(false)).err().expect("off, two outputs are refused");
    assert!(e.contains("interface 2"), "{e}");
}

/// The town and month (counted from 1750's January) of the first make of `g`
/// in each town, and the first month after it at which its price stood under
/// a twentieth of its base.
struct Fall {
    first: Vec<Option<usize>>,
    under: Vec<Option<usize>>,
}

/// Played month by month with the switch on: the sheep's island to `end`.
fn sheep_run(end: i64) -> (sim::RunResult, Fall) {
    let P = params(true, end, false);
    let mut s = sim::try_start(&P, sheep(false)).expect("the game is made under the switch");
    let slag = s.content.gi("slag");
    let T = s.st.T_max;
    let base = s.content.base_price[slag];
    let mut fall = Fall { first: vec![None; T], under: vec![None; T] };
    let mut k = 0;
    while s.year <= end {
        for month in 0..12 {
            let offered: Vec<f64> = (0..T).map(|t| s.st.joint.offered[(t, slag)]).collect();
            sim::run_month(&mut s, month).expect("money is conserved");
            for t in 0..T {
                if fall.first[t].is_none() && s.st.joint.offered[(t, slag)] > offered[t] {
                    fall.first[t] = Some(k);
                }
                if fall.first[t].is_some() && fall.under[t].is_none() && s.st.price[(t, slag)] < 0.05 * base {
                    fall.under[t] = Some(k);
                }
            }
            k += 1;
        }
        sim::end_year(&mut s);
    }
    (sim::finish(s), fall)
}

/// Slag, which nothing buys, falls below a twentieth of its base inside 48
/// months of its first make in a town. The number was stated before the test
/// first ran, from this reckoning: at `prices::MAX_STEP`, 0.12 a month in logs,
/// no price falls to a twentieth (ln 20 = 3.0) in under 25 months. With
/// nothing asked of slag the month's imbalance is -1, so its anchor falls by
/// `price_flow` 0.08 a month, and with the shelves long the stock's gap is
/// between -0.4 (a town shipping the most `trade_cap` lets it, 0.3 of its
/// stock a month) and -1 (one shipping nothing), which is another 0.012 to
/// 0.03 at `price_speed`: 0.09 to 0.11 a month, or 27 to 33 months to a
/// twentieth, the price running a little ahead of its anchor by the markup.
/// 48 leaves room for the first months, in which the stock and the sales
/// that set the gap are still filling. It is well under the probe's 192 to
/// 227 months to a thousandth (docs/designs/matter-probe.md), and a slower
/// fall would be a finding to report, not a number to widen.
const SLAG_MONTHS: usize = 48;

#[test]
fn the_sheep_are_made_booked_and_balanced_and_slag_falls() {
    let (r, fall) = sheep_run(1850);
    let (st, C) = (&r.state, &r.content);
    let (mutton, slag, wool, iron) = (C.gi("mutton"), C.gi("slag"), C.gi("wool"), C.gi("iron"));
    let j = &st.joint;
    // the goods made together: what the two cards make, and nothing else
    for g in 0..C.G {
        assert_eq!(j.together[g], [mutton, slag, wool, iron].contains(&g), "{}", C.good_name[g]);
    }
    // both co-products are made, and the books count what the merchants kept
    let offered = |g: usize| j.years.iter().map(|y| (0..st.T_max).map(|t| y.offered[(t, g)]).sum::<f64>()).sum::<f64>();
    assert!(offered(mutton) > 0.0 && offered(slag) > 0.0, "mutton {} and slag {} offered", offered(mutton), offered(slag));
    // (the books' years are kept in single precision, `[year][town][good][field]`)
    let h = &st.acct.hist;
    let (T, G, KG) = (st.T_max, C.G, accounts::KG);
    assert_eq!(h.n, j.years.len(), "the books and the rule keep the same years");
    let made: f64 = (0..h.n).map(|k| (0..T).map(|t| h.goods[((k * T + t) * G + mutton) * KG] as f64).sum::<f64>()).sum();
    let thrown = |g: usize| j.years.iter().map(|y| (0..st.T_max).map(|t| y.thrown[(t, g)]).sum::<f64>()).sum::<f64>();
    assert!(made > 0.0, "the books count no mutton made");
    assert!((made + thrown(mutton) - offered(mutton)).abs() <= 1e-4 * offered(mutton), "mutton: made {made} and thrown {} against offered {}", thrown(mutton), offered(mutton));
    // the books balance, every year, as tests/accounts.rs holds the game's
    for y in &st.acct.years {
        assert!(y.balance_goods < 1e-9 && y.balance_income < 1e-9 && y.balance_spending < 1e-9, "{}: {} {} {}", y.year, y.balance_goods, y.balance_income, y.balance_spending);
    }
    // slag falls below a twentieth of its base inside SLAG_MONTHS of its first make in
    // each town that has made it that long
    let k_end = 12 * (1850 - 1750 + 1);
    let mut read = 0;
    for t in 0..st.T_max {
        let Some(first) = fall.first[t] else { continue };
        if first + SLAG_MONTHS > k_end {
            continue;
        }
        read += 1;
        let months = fall.under[t].map(|u| u - first);
        assert!(months.is_some_and(|m| m <= SLAG_MONTHS), "town {t}: slag first made in month {first}, under a twentieth of its base {months:?} months later");
    }
    assert!(read > 0, "no town made slag for {SLAG_MONTHS} months by 1850");
    eprintln!("slag: first made {:?}, under a twentieth {:?}", fall.first, fall.under);
}

/// The coke furnace's month with slag refused: the use of each coke furnace in
/// a town is the same to the bit whatever slag's price there, since a refused
/// co-product is worth nothing to the run; and it is not nought, since slag's
/// glut puts nobody on short time. With slag taken, its price is read.
#[test]
fn the_coke_furnace_reads_slag_only_as_far_as_it_is_taken() {
    let (r, _) = sheep_run(1830);
    let (C, P) = (&r.content, &r.params);
    let (slag, furnace) = (C.gi("slag"), C.method_name.iter().position(|n| n == "coke_furnace").unwrap());
    let works: Vec<usize> = (0..r.state.F_count).filter(|&f| r.state.f_alive[f] && r.state.f_method[f] == furnace && r.state.f_K[f] > 1e-9).collect();
    assert!(!works.is_empty(), "no coke furnace by 1830");
    let t = r.state.f_town[works[0]];
    let here: Vec<usize> = works.iter().copied().filter(|&f| r.state.f_town[f] == t).collect();
    // one month from the state with slag's stock as given and its price as given or a thousand times it
    let month = |long: bool, dear: f64| {
        let mut st = r.state.clone();
        if long {
            // a stock nobody buys from: the worst glut, so the merchants take none
            st.outflow[(t, slag)] = 0.0;
            st.inv[(t, slag)] = st.inv[(t, slag)].max(1e3);
        } else {
            st.inv[(t, slag)] = 0.0;
        }
        st.price[(t, slag)] *= dear;
        econ::step_month(&mut st, C, P);
        here.iter().map(|&f| (st.f_u[f], r.state.f_u[f])).collect::<Vec<(f64, f64)>>()
    };
    let (cheap, dear) = (month(true, 1.0), month(true, 1000.0));
    for (k, (&(a, was), &(b, _))) in cheap.iter().zip(&dear).enumerate() {
        assert_eq!(a.to_bits(), b.to_bits(), "works {}: slag refused, its price moved the use", here[k]);
        // f_u is 0.9 of last month's and 0.1 of this month's use times the fill
        assert!(a - 0.9 * was > 1e-6, "works {}: put on short time by its slag ({a} after {was})", here[k]);
    }
    let (cheap, dear) = (month(false, 1.0), month(false, 1000.0));
    assert!(cheap.iter().zip(&dear).all(|(a, b)| b.0 > a.0), "slag taken, its price is read: {cheap:?} {dear:?}");
}

/// The price step reads what was offered: for iron, made together (the coke
/// furnace's named output beside its slag) and partly refused, the month's
/// imbalance sets what its buyers asked against all that was made, kept and
/// thrown, plus what came in; the stock takes only what was kept. (Iron, not
/// slag: nobody asks for slag, so its imbalance is -1 on either reading.)
#[test]
fn the_flow_term_reads_what_was_offered() {
    let (r, _) = sheep_run(1830);
    let (C, P) = (&r.content, &r.params);
    let iron = C.gi("iron");
    let furnace = C.method_name.iter().position(|n| n == "coke_furnace").unwrap();
    let t = (0..r.state.F_count).find(|&f| r.state.f_alive[f] && r.state.f_method[f] == furnace && r.state.f_K[f] > 1e-9).map(|f| r.state.f_town[f]).expect("a coke furnace by 1830");
    let mut st = r.state.clone();
    // six months of sales on the shelves, of which the brake takes half (all up to four,
    // none from eight)
    assert!(st.outflow[(t, iron)] > 0.0, "iron sells in town {t}");
    st.inv[(t, iron)] = 6.0 * st.outflow[(t, iron)];
    let anchor0 = st.price_anchor[(t, iron)];
    let (thrown0, offered0) = (st.joint.thrown[(t, iron)], st.joint.offered[(t, iron)]);
    let (books0, _) = st.acct.year_so_far();
    let k = (t * C.G + iron) * accounts::KG;
    let recv = accounts::GOODS_FIELDS.iter().position(|f| *f == "received").unwrap();
    let (made0, recv0) = (books0[k], books0[k + recv]);
    let ledger = econ::month_ledger(&mut st, C, P);
    let (books, _) = st.acct.year_so_far();
    let (kept, came) = (books[k] - made0, books[k + recv] - recv0);
    let thrown = st.joint.thrown[(t, iron)] - thrown0;
    assert!(thrown > 0.0 && kept > 0.0, "partly refused: kept {kept}, thrown {thrown}");
    assert!((st.joint.offered[(t, iron)] - offered0 - kept - thrown).abs() < 1e-9 * (kept + thrown));
    // the anchor's step, as `prices::mark` takes it, on the gap and the imbalance
    let r_ = ledger.asked[(t, iron)];
    let gap = tree::price_gap(C, P, iron, st.inv[(t, iron)], st.outflow[(t, iron)], r_, kept);
    let step = |arriving: f64| {
        let imbalance = if r_ + arriving > 1e-9 { (r_ - arriving) / (r_ + arriving).max(1e-9) } else { 0.0 };
        anchor0 * (P.price_speed * gap + P.price_flow * imbalance).clamp(-prices::MAX_STEP, prices::MAX_STEP).exp()
    };
    let (offered, today) = (step(kept + thrown + came), step(kept + came));
    let got = st.price_anchor[(t, iron)];
    assert!((got - offered).abs() <= 1e-12 * offered, "the anchor went to {got}, where the offered reading gives {offered} (and today's {today})");
    assert!((got - today).abs() > 1e-6 * today, "the test tells the readings apart: {got} against {today}");
}

/// The trial world (`data/worlds/joint/`): both goods, both lists of outputs,
/// both rows of the needs and coke's heat are in the content laid, and not
/// only read; and without the rule a game is not made from it, in its words.
#[test]
fn the_trial_world_lays_what_it_says() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../");
    let text = std::fs::read_to_string(format!("{root}data/worlds/joint/params.toml")).unwrap();
    let mut P = params::test_island().with_toml_overrides(&text).unwrap();
    assert!(P.joint.enabled && P.tree.world == "data/worlds/joint/tree.toml");
    P.tree.world = format!("{root}{}", P.tree.world);
    let C = tree::content(&P, default_content()).expect("the trial's content is laid under the switch");
    let (coke, mutton, gas, wool, coal) = (C.gi("coke"), C.gi("mutton"), C.gi("gas"), C.gi("wool"), C.gi("coal"));
    let pasture = C.sector_name.iter().position(|n| n == "pasture").unwrap();
    let gasworks = C.method_name.iter().position(|n| n == "gasworks").unwrap();
    assert_eq!(C.sector_outputs[pasture], vec![(wool, 1.0), (mutton, 3.01)]);
    assert_eq!(C.method_outputs[gasworks], vec![(gas, 1.0), (coke, 0.852)]);
    assert_eq!(C.m_in[(gasworks, coal)], 1.2);
    assert_eq!((C.base_price[coke], C.weight[coke], C.unit_t[coke]), (0.84, 1.6, Some(0.029)));
    assert_eq!((C.base_price[mutton], C.weight[mutton], C.unit_t[mutton]), (0.82, 1.0, Some(0.0181)));
    assert_eq!(C.good_begins[coke], content::Begins::Idea(gasworks), "coke begins with the gasworks");
    let need = |n: &str| C.service_name.iter().position(|s| s == n).unwrap();
    assert_eq!(C.props[(mutton, need("food"))], 0.817);
    assert_eq!(C.props[(coke, need("warmth"))], 2.23);
    assert_eq!(C.heat[coke], 2.23);
    assert!(C.fuel_goods.contains(&coke), "coke is burnt in the works");
    // the game is made from it under the switch, and refused without it
    sim::try_start(&P, default_content()).expect("the trial's game is made");
    P.joint.enabled = false;
    let e = sim::try_start(&P, default_content()).err().expect("off, the trial is refused");
    assert!(e.contains("pasture") && e.contains("mutton") && e.contains("interface 2"), "{e}");
}
