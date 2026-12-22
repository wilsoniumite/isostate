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
//!   and the price step reads what was offered (read on the woodland's timber
//!   beside a test good, bark: what the land grows is the line's to price).
//! - A pit with two outputs is refused under the switch, by name.
//! - Off, a content with two outputs is refused as before (`tests/outputs.rs`).
//!
//! Played on the tests' land (`params::test_land`) under the game's
//! rules as they stand on 15 December 2026, with the joint rule set by name
//! ; the cases lean on the merchants' prices and their brake
//! (`prices`, on in the game) and the books (`accounts`), which are set by
//! name too.
#![allow(non_snake_case)]

use isostate_core::cli::{events_json, series_csv};
use isostate_core::content::{Content, DEFAULT_CONTENT_TOML, default_content_of};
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

/// The sheep's content with the woodland giving bark beside its timber (a test
/// good and test values, chosen for the arithmetic): a good made together that
/// the merchants still price. What the land grows, the pasture's wool and its
/// mutton with it, is priced by the month's line since 21 December 2026
/// (`line::land_goods`, docs/rules/prices.md); what is felled, dug or caught
/// keeps the merchants' rule.
fn bark() -> Content {
    let text = sheep_text(false);
    let good = "\n  { name = \"bark\", label = \"Bark\", weight = 1.0, price = 0.5, color = \"#777777\", decay = 0.002, stock0 = 0.0 },";
    let start = text.find("goods = [").expect("a list of goods");
    let close = start + text[start..].find("\n]").expect("the list's end");
    let text = format!("{}{}{}", &text[..close], good, &text[close..]);
    let wood = text.find("name = \"forestry\"").expect("the woodland's card");
    let timber = wood + text[wood..].find("good = \"timber\"\n").expect("its good");
    let text = format!("{}good = \"timber\"\noutputs = {{ timber = 1.0, bark = 0.5 }}\n{}", &text[..timber], &text[timber + "good = \"timber\"\n".len()..]);
    tree::lay(&default_content_of(&text).unwrap(), &text, tree::GAME_STAGE).unwrap()
}

/// The tests' land under the game's rules, to `end`, the
/// rule on or off, the merchants' prices and the books set as the game has them.
fn params(on: bool, end: i64, landfall: bool) -> Params {
    let mut P = params::test_land();
    P.seed = 7;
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
            let hs: Vec<_> = [true, false].map(|on| s.spawn(move || sim::run_with(&params(on, 1751, landfall), test_content(), false, true).expect("money is conserved"))).into_iter().collect();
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

/// Played month by month with the switch on: the island of `content` to `end`.
fn sheep_run(content: Content, end: i64) -> (sim::RunResult, Fall) {
    let P = params(true, end, false);
    let mut s = sim::try_start(&P, content).expect("the game is made under the switch");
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

/// The price step reads what was offered: for timber, made together (the
/// woodland's named good beside its bark) and partly refused, the month's
/// imbalance sets what its buyers asked against all that was made, kept and
/// thrown, plus what came in; the stock takes only what was kept. (Read on
/// iron, the coke furnace's named output beside its slag, until 21 December
/// 2026, when a made good's price became the month's line; then for a few
/// hours on wool, the pasture's beside its mutton, until what the land grows
/// went onto the line too the same day, docs/rules/prices.md. This step is
/// now for what is felled, dug or caught alone.)
#[test]
fn the_flow_term_reads_what_was_offered() {
    let (r, _) = sheep_run(bark(), 1760);
    let (C, P) = (&r.content, &r.params);
    let made = isostate_core::line::made_goods(C);
    assert!(made[C.gi("wool")] && made[C.gi("mutton")], "what the pasture grows is the line's to price");
    let wood = C.gi("timber");
    assert!(!made[wood], "timber is felled: the line does not price it");
    let t = (0..r.state.T_max).filter(|&t| r.state.town_active[t]).max_by(|&a, &b| r.state.outflow[(a, wood)].total_cmp(&r.state.outflow[(b, wood)])).expect("a town");
    let mut st = r.state.clone();
    // six months of sales on the shelves, of which the brake takes half (all up to four,
    // none from eight)
    assert!(st.outflow[(t, wood)] > 0.0, "timber sells in town {t}");
    st.inv[(t, wood)] = 6.0 * st.outflow[(t, wood)];
    let anchor0 = st.price_anchor[(t, wood)];
    let (thrown0, offered0) = (st.joint.thrown[(t, wood)], st.joint.offered[(t, wood)]);
    let (books0, _) = st.acct.year_so_far();
    let k = (t * C.G + wood) * accounts::KG;
    let recv = accounts::GOODS_FIELDS.iter().position(|f| *f == "received").unwrap();
    let (made0, recv0) = (books0[k], books0[k + recv]);
    let ledger = econ::month_ledger(&mut st, C, P);
    let (books, _) = st.acct.year_so_far();
    let (kept, came) = (books[k] - made0, books[k + recv] - recv0);
    let thrown = st.joint.thrown[(t, wood)] - thrown0;
    assert!(thrown > 0.0 && kept > 0.0, "partly refused: kept {kept}, thrown {thrown}");
    assert!((st.joint.offered[(t, wood)] - offered0 - kept - thrown).abs() < 1e-9 * (kept + thrown));
    // the anchor's step, as `prices::mark` takes it, on the gap and the imbalance
    let r_ = ledger.asked[(t, wood)];
    let gap = tree::price_gap(C, P, wood, st.inv[(t, wood)], st.outflow[(t, wood)], r_, kept);
    let step = |arriving: f64| {
        let imbalance = if r_ + arriving > 1e-9 { (r_ - arriving) / (r_ + arriving).max(1e-9) } else { 0.0 };
        // (and a shortage only in the share the brake takes, `prices::read_imbalance`)
        let imbalance = prices::read_imbalance(&P.prices, imbalance, st.inv[(t, wood)], st.outflow[(t, wood)]);
        anchor0 * (P.price_speed * gap + P.price_flow * imbalance).clamp(-prices::MAX_STEP, prices::MAX_STEP).exp()
    };
    let (offered, today) = (step(kept + thrown + came), step(kept + came));
    let got = st.price_anchor[(t, wood)];
    assert!((got - offered).abs() <= 1e-12 * offered, "the anchor went to {got}, where the offered reading gives {offered} (and today's {today})");
    assert!((got - today).abs() > 1e-6 * today, "the test tells the readings apart: {got} against {today}");
}
