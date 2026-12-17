//! A good added after today's moves nothing until it is made, bought or held
//! (docs/rules/goods.md).
//!
//! Until 26 November 2026 a good that nothing made and nobody wanted moved a run
//! from its first years: the families' typical good was the median over every
//! good, and every sum over the goods was taken in numpy's pairwise order, which
//! rounds the same terms in other groups when the goods pass a multiple of eight.
//! Since 3 December 2026 every sum over the goods is taken one term at a time
//! (`util::sum_in_order`), which a term of nothing never moves. The tests that
//! played whole islands twice through the sweep, with and without eight test
//! goods, went with the sweep on 17 December 2026; what is left holds the
//! sums, where a good stands, and when shopping waits.
//!
//! `probe` (ignored, run by name) is the tool the leaks were found with: two
//! islands stepped together, the state compared bit for bit each month, which
//! says the month and the field that parts first.

#![allow(non_snake_case)]


use isostate_core::content::{Begins, Content, content_from_str, default_content_of, DEFAULT_CONTENT_TOML};
use isostate_core::sim::{self, Sim};
use isostate_core::util::{pairwise_sum_by, sum_in_order};
use isostate_core::{default_content, default_params, tree};

/// A good's `begins` that lists it from the first month: an idea known at the
/// start, the smithy. Until 10 December 2026 the tests wrote `begins = 1750`,
/// a year; a good no longer begins on a year, and this is the same to the bit
/// (`Content::good_begun` says yes in every month for both).
const FROM_START: &str = "\"smithy\"";

/// The test goods, in the form of a line of `goods`; `begins` is said by the caller.
fn good_lines(n: usize, begins: &str) -> String {
    let mut s = String::new();
    for k in 0..n {
        let kind = match k {
            0 => "decay = 0.002, stock0 = 0.0, opens_dear = true, ",
            1 => "stock0 = 0.0, traded = false, stock_months = 0.0, ",
            _ => "decay = 0.002, stock0 = 0.0, ",
        };
        s.push_str(&format!(
            "\n  {{ name = \"test_good{k}\", label = \"Test good {k}\", weight = 1.0, price = {}, color = \"#777777\", {kind}begins = {begins} }},",
            2.0 + k as f64
        ));
    }
    s
}

/// `text` with `lines` put at the end of its list of goods.
fn with_goods(text: &str, lines: &str) -> String {
    let start = text.find("goods = [").expect("a list of goods");
    let close = start + text[start..].find("\n]").expect("the list's end");
    format!("{}{}{}", &text[..close], lines, &text[close..])
}

/// A method that makes test good 0, found from 1950 on a little iron.
const TEST_METHOD: &str = "
[[method]]
name = \"test_works\"
label = \"Test works\"
output = \"test_good0\"
inputs = { iron = 0.5 }
heat = 0.1
labor = 0.1
capital = { tools = 1.0, bricks = 2.0 }
K0 = 100.0
known = false
A0 = 1.0
Q0 = 1000000.0
b = 0.2
discover = { iron = 1000.0 }
found_after = 1950
group = \"engineering\"
headline = \"Test works at {town}\"
story = \"{who} opens a test works at {town}.\"
";

/// The game's content with the test goods (and the test method) laid with the tree.
fn game_with(lines: &str, method: bool) -> Content {
    let mut over = with_goods(DEFAULT_CONTENT_TOML, lines);
    if method {
        over.push_str(TEST_METHOD);
    }
    game_of(&over)
}

/// The game's content from a whole text in the form of `data/content.toml`: its
/// stage 0 as `default_content` makes it, and its tree laid over it.
fn game_of(text: &str) -> Content {
    let base = default_content_of(text).expect("the scratch content is valid");
    // Lay the scratch world's own goods, with the same discoveries and
    // machine improvements that the game uses when the run begins.
    let p = default_params();
    tree::lay_all(&base, text, p.tree.stage, (p.people.enabled, p.tree.causes, p.tasks.rungs), &[], None)
        .expect("the scratch content's tree is valid")
}

// ---------------------------------------------------------------- one good, wherever it stands

/// The game's content with one test good that nothing makes and nothing needs,
/// written at `place` in the file's list of goods:
///
/// - `end`: of stage 6, after care, the last good of all;
/// - `middle`: of stage 1, before beer, so that every good of the tree after it
///   moves up one place;
/// - `start`: of stage 0, before steel, among the sixteen goods of the start.
///
/// `begins` is the good's `begins` as written ([`FROM_START`], or `"test_works_zero"`
/// for the idea of its method), or `none` for no `begins` at all, a good of
/// the start. With `method`, a method that could make it is written too, of
/// stage 1 and before the masons, the first new method of the tree, so that it
/// stands in the middle of the methods; it may be found only from 2200, so it
/// never runs.
fn one_good(place: &str, begins: &str, method: bool) -> Content {
    let text = DEFAULT_CONTENT_TOML;
    let (stage, before) = match place {
        "end" => (6, None),
        "middle" => (1, Some("  { name = \"beer\",")),
        "start" => (0, Some("  { name = \"steel\",")),
        _ => panic!("place: end, middle or start, not {place:?}"),
    };
    let begins = if begins == "none" { String::new() } else { format!("begins = {begins}, ") };
    let line = format!(
        "  {{ name = \"test_good_zero\", label = \"Test good\", weight = 1.0, price = 5.0, color = \"#777777\", decay = 0.002, stock0 = 0.0, {begins}stage = {stage} }},"
    );
    let mut text = match before {
        None => with_goods(text, &format!("\n{line}")),
        Some(b) => {
            assert!(text.contains(b), "the content has {b:?}");
            text.replacen(b, &format!("{line}\n{b}"), 1)
        }
    };
    if method {
        let at = text.find("name = \"masons\"").expect("the masons' method");
        let at = text[..at].rfind("[[method]]").expect("the masons' [[method]]");
        let m = TEST_METHOD
            .replace("name = \"test_works\"", "name = \"test_works_zero\"")
            .replace("output = \"test_good0\"", "output = \"test_good_zero\"")
            .replace("found_after = 1950", "found_after = 2200\nstage = 1");
        text.insert_str(at, &format!("{}\n\n", m.trim()));
    }
    let c = game_of(&text);
    let base = game_with("", false);
    assert_eq!(c.G, base.G + 1);
    assert_eq!(c.M, base.M + method as usize);
    let g = c.gi("test_good_zero");
    let expect = match place {
        "end" => base.G,
        "middle" => base.gi("beer"),
        _ => base.gi("steel"),
    };
    assert_eq!(g, expect, "the test good stands where it was written");
    if method {
        assert_eq!(c.method_name[base.method_name.iter().position(|n| n == "masons").unwrap()], "test_works_zero");
    }
    c
}

// ---------------------------------------------------------------- the content and the sums

#[test]
fn shopping_cannot_wait_for_the_only_way_to_meet_a_need() {
    let extra = "shop_when_known = true, begins = \"bessemer\", ";
    let s = DEFAULT_CONTENT_TOML.replacen("{ name = \"grain\",", &format!("{{ {extra}name = \"grain\","), 1);
    let error = content_from_str(&s).unwrap_err();
    assert!(error.contains("shop_when_known") && error.contains("food"), "{error}");
    let missing = s.replace("begins = \"bessemer\", ", "");
    assert!(content_from_str(&missing).unwrap_err().contains("needs begins"));
    let start = content_from_str(&s.replace("begins = \"bessemer\"", "begins = \"smithy\"")).unwrap();
    assert_eq!(start.household_props(&[])[(start.gi("grain"), 0)], 1.0);
}

#[test]
fn a_good_that_begins_stands_where_the_file_puts_it() {
    // written before the last of the first sixteen goods, it stays there
    let text = DEFAULT_CONTENT_TOML.replacen(
        "  { name = \"services\",",
        "  { name = \"late\", label = \"Late\", weight = 1.0, price = 1.0, color = \"#000000\", begins = \"bessemer\" },\n  { name = \"services\",",
        1,
    );
    let c = content_from_str(&text).unwrap();
    let plain = content_from_str(DEFAULT_CONTENT_TOML).unwrap();
    let at = plain.gi("services");
    assert_eq!(c.G, plain.G + 1);
    assert_eq!((c.good_name[at].as_str(), c.good_name[at + 1].as_str()), ("late", "services"));
    let bessemer = c.tech_name.iter().position(|n| n == "bessemer").unwrap();
    assert_eq!(c.good_begins[at], Begins::Idea(bessemer));
    assert!(plain.good_begins.iter().all(|&b| b == Begins::Start));
    // begun from the year its idea is found
    let mut found = vec![-1; c.NT];
    assert!(!c.good_begun(at, 1950, &found));
    found[bessemer] = 1856;
    assert!(!c.good_begun(at, 1855, &found) && c.good_begun(at, 1856, &found));
    // a good began on a year too until 10 December 2026; the form is refused now
    assert!(content_from_str(&text.replace("begins = \"bessemer\"", "begins = 1950")).is_err());
    // and in the game's content care (docs/rules/care.md) is the one good that begins later
    let game = game_with("", false);
    let later: Vec<&str> = (0..game.G).filter(|&g| game.good_begins[g] != Begins::Start).map(|g| game.good_name[g].as_str()).collect();
    assert_eq!(later, ["care"]);
}

#[test]
fn a_good_that_begins_with_an_idea_begins_when_it_is_found() {
    let c = game_with(&good_lines(1, "\"test_works\""), true);
    let g = c.gi("test_good0");
    let t = c.tech_name.iter().position(|n| n == "test_works").unwrap();
    let mut found = vec![-1i64; c.NT];
    assert!(!c.good_begun(g, 2000, &found));
    found[t] = 1953;
    assert!(!c.good_begun(g, 1952, &found) && c.good_begun(g, 1953, &found));
    // an idea the content does not have is refused
    let over = with_goods(DEFAULT_CONTENT_TOML, &good_lines(1, "\"no_such_idea\""));
    let e = tree::lay(&default_content(), &over, default_params().tree.stage).unwrap_err();
    assert!(e.contains("no_such_idea"), "{e}");
}

#[test]
fn a_term_of_nothing_moves_no_sum_wherever_it_stands() {
    // 29 terms, as the game's goods were: three rows of eight and five more
    let v: Vec<f64> = (0..29).map(|k| (k + 1) as f64 / 7.0).collect();
    // three terms of nothing make 32: four rows, and numpy's order rounds otherwise (the
    // reason the sums are taken one term at a time since 3 December 2026)
    let mut w = v.clone();
    w.extend([0.0; 3]);
    assert_ne!(pairwise_sum_by(32, |k| w[k]).to_bits(), pairwise_sum_by(29, |k| v[k]).to_bits(), "the case this guards: if it no longer parts, choose terms that do");
    // one term at a time, nothing moves it: at the end, or anywhere among the others
    let old = sum_in_order(29, |k| v[k]);
    assert_eq!(sum_in_order(32, |k| w[k]).to_bits(), old.to_bits());
    let mut x = v.clone();
    for at in [0, 7, 16, 29] {
        x.insert(at, 0.0);
    }
    assert_eq!(sum_in_order(x.len(), |k| x[k]).to_bits(), old.to_bits());
}

// ---------------------------------------------------------------- the probe

fn env(name: &str, d: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| d.to_string())
}

struct Diff(Vec<String>);

impl Diff {
    fn vec(&mut self, name: &str, a: &[f64], b: &[f64]) {
        if a.len() != b.len() {
            self.0.push(format!("{name}: length {} against {}", a.len(), b.len()));
        } else if let Some(i) = (0..a.len()).find(|&i| a[i].to_bits() != b[i].to_bits()) {
            self.0.push(format!("{name}[{i}]: {:e} against {:e}", a[i], b[i]));
        }
    }
    /// (rows, goods) tables, the goods of `ca` found by name in `cb`
    fn by_goods<T: std::ops::Index<(usize, usize), Output = f64>>(&mut self, name: &str, rows: (usize, usize), a: &T, b: &T, ca: &Content, cb: &Content) {
        if rows.0 != rows.1 {
            self.0.push(format!("{name}: {} rows against {}", rows.0, rows.1));
            return;
        }
        for r in 0..rows.0 {
            for g in 0..ca.G {
                let h = cb.gi(&ca.good_name[g]);
                if a[(r, g)].to_bits() != b[(r, h)].to_bits() {
                    self.0.push(format!("{name}[{r}, {}]: {:e} against {:e}", ca.good_name[g], a[(r, g)], b[(r, h)]));
                    return;
                }
            }
        }
    }
}

fn compare(a: &Sim, b: &Sim) -> Vec<String> {
    let (s, t, ca, cb) = (&a.st, &b.st, &a.content, &b.content);
    let mut d = Diff(Vec::new());
    for (name, x, y) in [
        ("pop", &s.pop, &t.pop),
        ("wage", &s.wage, &t.wage),
        ("hh_cash", &s.hh_cash, &t.hh_cash),
        ("lord_cash", &s.lord_cash, &t.lord_cash),
        ("merch_cash", &s.merch_cash, &t.merch_cash),
        ("hh_income", &s.hh_income, &t.hh_income),
        ("f_K", &s.f_K, &t.f_K),
        ("f_order_K", &s.f_order_K, &t.f_order_K),
        ("f_cash", &s.f_cash, &t.f_cash),
        ("f_u", &s.f_u, &t.f_u),
        ("f_prod", &s.f_prod, &t.f_prod),
        ("wbar", &s.wbar, &t.wbar),
        ("cell_rent", &s.cell_rent, &t.cell_rent),
        ("ex_labor", &s.ex_labor, &t.ex_labor),
        ("cover", &s.cover, &t.cover),
        ("traffic", &s.traffic, &t.traffic),
    ] {
        d.vec(name, x, y);
    }
    d.vec("money", &[s.issued, s.fund_cash, s.money_now], &[t.issued, t.fund_cash, t.money_now]);
    d.vec("lam", &s.lam.data, &t.lam.data);
    d.vec("dist", &s.dist.data, &t.dist.data);
    for (name, x, y) in [("price", &s.price, &t.price), ("inv", &s.inv, &t.inv), ("fill", &s.fill, &t.fill), ("pbar", &s.pbar, &t.pbar)] {
        if x.cols != ca.G || y.cols != cb.G {
            d.vec(name, &x.data, &y.data);
        } else {
            d.by_goods(name, (x.rows, y.rows), x, y, ca, cb);
        }
    }
    d.by_goods("f_order", (s.f_order.rows(), t.f_order.rows()), &s.f_order, &t.f_order, ca, cb);
    let cash = |st: &isostate_core::state::State| st.families.iter().map(|f| f.cash).collect::<Vec<f64>>();
    d.vec("family_cash", &cash(s), &cash(t));
    d.0
}

/// PROBE_SEED (2), PROBE_GOODS (8), PROBE_BEGINS
/// ("smithy"; "none" for goods with no `begins`, which shows the leaks of old),
/// PROBE_END (1800), PROBE_PLACE and PROBE_METHOD (one good where
/// [`one_good`] writes it):
///
/// ```text
/// PROBE_GOODS=3 PROBE_BEGINS=none cargo test --profile work -p isostate-core --test all new_good::probe -- --ignored --nocapture
/// ```
#[test]
#[ignore]
fn probe() {
    let seed: u64 = env("PROBE_SEED", "2").parse().unwrap();
    let n: usize = env("PROBE_GOODS", "8").parse().unwrap();
    let end: i64 = env("PROBE_END", "1800").parse().unwrap();
    let begins = env("PROBE_BEGINS", FROM_START);
    let mut lines = good_lines(n, FROM_START);
    if begins == "none" {
        lines = lines.replace(&format!(", begins = {FROM_START}"), "");
    } else {
        lines = lines.replace(&format!("begins = {FROM_START}"), &format!("begins = {begins}"));
    }
    // PROBE_PLACE (end, middle or start) plays one good where `one_good` writes it, with
    // PROBE_METHOD=1 its method too, in place of the eight at the end
    let cb = match std::env::var("PROBE_PLACE") {
        Ok(place) => one_good(&place, &begins, env("PROBE_METHOD", "0") == "1"),
        Err(_) => game_with(&lines, begins.contains("test_works")),
    };
    let (mut P, ca) = (default_params(), game_with("", false));
    P.seed = seed;
    P.n_families = 6;
    P.end_year = Some(end);
    eprintln!("goods {} against {}, methods {} against {}", ca.G, cb.G, ca.M, cb.M);
    let mut a = sim::start(&P, ca);
    let mut b = sim::start(&P, cb);
    let first = compare(&a, &b);
    assert!(first.is_empty(), "parted before 1750: {first:#?}");
    while a.year <= end {
        for month in 0..12 {
            sim::run_month(&mut a, month).unwrap();
            sim::run_month(&mut b, month).unwrap();
            let d = compare(&a, &b);
            assert!(d.is_empty(), "parted in {}-{:02}: {d:#?}", a.year, month + 1);
        }
        sim::end_year(&mut a);
        sim::end_year(&mut b);
        let d = compare(&a, &b);
        assert!(d.is_empty(), "parted at the end of {}: {d:#?}", a.year - 1);
    }
    eprintln!("equal to the end of {end}");
}
