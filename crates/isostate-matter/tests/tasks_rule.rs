//! The game's tasks rule as matter copies it (src/tasks_rule.rs): the copy's arithmetic against the
//! core's own (the hoist's sizing in the game's file, the closed form of the schedule, the share that
//! inverts the worth), the copied numbers against the game's file, the parts and the machines on a
//! small case worked by hand, and the loader's refusals.
//!
//! The game's file, data/tasks.toml at the root, is read here at test time only, from the crate's
//! folder; the crate itself reads only its own copy.

use std::collections::BTreeMap;

use isostate_matter::tasks_rule::{self, hands_left, hold, qeff, quality, share, share_at, unit_cost, units, worth, Rule, CLASSES, K};

fn game_file() -> toml::Table {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data").join("tasks.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    toml::from_str(&text).expect("the game's data/tasks.toml")
}

fn game_uses(f: &toml::Table) -> Vec<toml::Table> {
    f["use"].as_array().expect("[[use]]").iter().map(|u| u.as_table().unwrap().clone()).collect()
}

fn num(v: &toml::Value) -> f64 {
    v.as_float().or_else(|| v.as_integer().map(|i| i as f64)).unwrap_or_else(|| panic!("{v:?} is not a number"))
}

/// A table of goods (plant or run) valued at `prices`.
fn value(t: &toml::Value, prices: &BTreeMap<&str, f64>) -> f64 {
    t.as_table().unwrap().iter().map(|(g, v)| num(v) * prices[g.as_str()]).sum()
}

fn close(x: f64, y: f64, tol: f64, what: &str) {
    assert!((x - y).abs() <= tol, "{what}: {x} against {y} (to {tol:e})");
}

/// The hoist's sizing in its comment (data/tasks.toml, the hoist's entry): at island 7's prices and
/// wage of 1900 (wage 8.18 a month, machinery 4.40, coal 0.494), at the core's hurdle of 0.12, a unit
/// costs 1.04 of a month's wage and takes 0.20 of hauling. The comment's prices give 1.0429, which it
/// rounds to 1.04; this tests the arithmetic, 1.043. Quality, dial and scale at one, since the sizing
/// came before the refit to 1.14. At r = 0.06 the same arithmetic gives 0.241 of hauling: arithmetic,
/// not history.
#[test]
fn the_hoist_is_sized_as_its_comment_says() {
    let f = game_file();
    let hoist = game_uses(&f).into_iter().find(|u| u["name"].as_str() == Some("hoist")).expect("the hoist");
    let prices: BTreeMap<&str, f64> = [("machinery", 4.40), ("coal", 0.494)].into_iter().collect();
    let w = 8.18;
    let (plant, run) = (value(&hoist["plant"], &prices), value(&hoist["run"], &prices));
    let (minders, life) = (num(&hoist["minders"]), num(&hoist["life"]));
    let rule = tasks_rule::rule();
    let u = rule.find("hoist").unwrap();
    let q = qeff(quality(rule.uses[u].pace.unwrap(), rule.uses[u].cap.unwrap(), 0.0), 1.0, 1.0);
    assert_eq!(q, 1.0);
    let c = unit_cost(0.12, life, plant, run, minders, w, q);
    close(c / w, 1.043, 1e-3, "the hoist's unit over the wage at 0.12");
    close(share(&rule, u, w, c), 0.200, 1e-3, "the hoist's share of hauling at 0.12");
    // the comment's own form: ln(0.96 / 0.3) / ln(100 / 0.3)
    close(share(&rule, u, w, c), (w / c / 0.3).ln() / (100.0f64 / 0.3).ln(), 1e-12, "the share against the comment's form");
    let c6 = unit_cost(0.06, life, plant, run, minders, w, q);
    close(share(&rule, u, w, c6), 0.241, 1e-3, "the hoist's share of hauling at 0.06");
    // the comment's split of the cost: six tenths return and wear, a tenth minders, the rest coal
    close((0.12 + 1.0 / life) / 12.0 * plant / c, 0.6, 0.02, "return and wear's part");
    close(minders * w / c, 0.1, 0.01, "the minders' part");
}

/// For two knots, `units` is `lo * ((hi/lo)^b - (hi/lo)^a) / ln(hi/lo)`, on every open class, to 1e-9
/// of the larger of one and the value.
#[test]
fn units_has_its_closed_form_on_every_class() {
    let rule = tasks_rule::rule();
    let pairs = [(0.0, 1.0), (0.0, 0.2), (0.13, 0.77), (0.5, 0.5001), (0.9, 1.0), (0.25, 0.25), (0.7, 0.3)];
    let mut n = 0;
    for k in 0..K {
        if rule.closed[k] {
            assert!(rule.spread[k].is_empty(), "{} is closed and has knots", CLASSES[k]);
            continue;
        }
        let kn = &rule.spread[k];
        assert_eq!(kn.len(), 2, "{} has two knots in the game", CLASSES[k]);
        let (lo, hi) = (kn[0].1, kn[1].1);
        for &(a, b) in &pairs {
            let want = if b <= a { 0.0 } else { lo * ((hi / lo).powf(b) - (hi / lo).powf(a)) / (hi / lo).ln() };
            close(units(kn, a, b), want, 1e-9 * want.abs().max(1.0), &format!("units of {} from {a} to {b}", CLASSES[k]));
            n += 1;
        }
    }
    assert_eq!(n, 4 * pairs.len(), "four open classes");
}

/// `share_at` is 0 at or below the first knot's worth, 1 above the last, and `z` at `worth(z)`
/// between, on every class of the game.
#[test]
fn share_at_inverts_worth_on_every_class() {
    let rule = tasks_rule::rule();
    for k in (0..K).filter(|&k| !rule.closed[k]) {
        let kn = &rule.spread[k];
        let (lo, hi) = (kn[0].1, kn[kn.len() - 1].1);
        assert_eq!(share_at(kn, lo), 0.0);
        assert_eq!(share_at(kn, lo * 0.5), 0.0);
        assert_eq!(share_at(kn, 0.0), 0.0);
        assert_eq!(share_at(kn, f64::NAN), 0.0);
        assert_eq!(share_at(kn, hi * 1.0001), 1.0);
        assert_eq!(share_at(kn, f64::INFINITY), 1.0);
        close(worth(kn, 0.0), lo, 1e-12, "worth at 0");
        close(worth(kn, 1.0), hi, 1e-9 * hi, "worth at 1");
        for i in 1..20 {
            let z = i as f64 / 20.0;
            close(share_at(kn, worth(kn, z)), z, 1e-9, &format!("share_at(worth({z})) of {}", CLASSES[k]));
        }
    }
}

/// A schedule of three knots, made up for the test (test values, not the game's), with a flat piece
/// after it: `units` adds across a split, within a segment and across a knot, and is the closed form
/// of each segment summed; `share_at` inverts `worth` on each segment.
#[test]
fn a_bent_schedule_adds_and_inverts() {
    let text = r#"
        [tasks]
        classes = ["haul", "tend", "clerk", "judge", "presence"]
        closed = ["presence"]
        [tasks.spread]
        haul = [[0.0, 0.5], [0.4, 2.0], [1.0, 50.0]]
        tend = [[0.0, 1.0], [0.3, 1.0], [1.0, 10.0]]
        clerk = [[0.0, 1.0], [1.0, 3000.0]]
        judge = [[0.0, 10.0], [1.0, 30000.0]]
    "#;
    let rule = tasks_rule::parse(text).unwrap();
    let kn = &rule.spread[tasks_rule::HAUL];
    for &(a, m, b) in &[(0.0, 0.2, 0.4), (0.1, 0.4, 0.9), (0.0, 0.7, 1.0), (0.45, 0.5, 0.95), (0.05, 0.39, 0.41)] {
        close(units(kn, a, m) + units(kn, m, b), units(kn, a, b), 1e-12 * units(kn, a, b).max(1.0), &format!("units from {a} to {b} split at {m}"));
    }
    let seg = |lo: f64, hi: f64, d: f64, a: f64, b: f64| lo * d * ((hi / lo).powf(b / d) - (hi / lo).powf(a / d)) / (hi / lo).ln();
    let whole = seg(0.5, 2.0, 0.4, 0.0, 0.4) + seg(2.0, 50.0, 0.6, 0.0, 0.6);
    close(units(kn, 0.0, 1.0), whole, 1e-12 * whole, "units over the whole bent schedule");
    for i in 1..40 {
        let z = i as f64 / 40.0;
        close(share_at(kn, worth(kn, z)), z, 1e-9, &format!("share_at(worth({z})) on the bent schedule"));
    }
    close(worth(kn, 0.4), 2.0, 1e-12, "worth at the middle knot");
    // a flat piece: a hand is worth one unit from task 0 to 0.3, so the units are its width, and a
    // ratio of one is not above the first knot's worth, so no machine holds any of it
    let flat = &rule.spread[tasks_rule::TEND];
    close(units(flat, 0.1, 0.25), 0.15, 1e-12, "units on a flat piece");
    assert_eq!(share_at(flat, 1.0), 0.0);
    close(share_at(flat, worth(flat, 0.65)), 0.65, 1e-9, "share_at past the flat piece");
}

/// The table of years abroad, the crate's data/abroad_history.toml (the game's until 17 December 2026), read at test time (never with
/// `include_str!`: an exception to matter's rule of reading only its own copy, made by the pit-machines
/// piece, so that each rung's year is history's as the game writes it).
fn game_years() -> toml::Table {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data").join("abroad_history.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let t: toml::Table = toml::from_str(&text).expect("its data/abroad_history.toml (the game's until 17 December 2026)");
    t["idea"].as_table().expect("[idea]").clone()
}

/// Every number of the crate's copy is the game's: the classes, the closed class, the knots, and each
/// use's name, class, from, reach, pace and cap (or neither, where the game gives neither), and its ladder
/// (each rung's idea and ceiling, and the idea's year in the game's table of years abroad), the uses in the
/// same order and none in one file only.
#[test]
fn the_copy_holds() {
    let f = game_file();
    let years = game_years();
    let copy: toml::Table = toml::from_str(include_str!("../data/task_rule.toml")).unwrap();
    let (gt, ct) = (f["tasks"].as_table().unwrap(), copy["tasks"].as_table().unwrap());
    assert_eq!(gt["classes"], ct["classes"], "the classes");
    assert_eq!(gt["closed"], ct["closed"], "the closed classes");
    let (gs, cs) = (gt["spread"].as_table().unwrap(), ct["spread"].as_table().unwrap());
    assert_eq!(gs.keys().collect::<Vec<_>>(), cs.keys().collect::<Vec<_>>(), "the classes with knots");
    for (k, v) in gs {
        let knots = |v: &toml::Value| -> Vec<(f64, f64)> { v.as_array().unwrap().iter().map(|p| (num(&p[0]), num(&p[1]))).collect() };
        assert_eq!(knots(v), knots(&cs[k]), "the knots of {k}");
    }
    // the machines that tend are matter's own: the game dropped them
    let own = |u: &toml::Table| isostate_matter::labour::game_use(u["name"].as_str().unwrap()).is_some_and(|c| c.switch == Some("tending"));
    let (gu, all) = (game_uses(&f), game_uses(&copy));
    let cu: Vec<toml::Table> = all.iter().filter(|u| !own(u)).cloned().collect();
    let names = |us: &[toml::Table]| -> Vec<String> { us.iter().map(|u| u["name"].as_str().unwrap().to_string()).collect() };
    assert_eq!(names(&gu), names(&cu), "the uses, in order");
    for (g, c) in gu.iter().zip(&cu) {
        let name = g["name"].as_str().unwrap();
        assert_eq!(g["class"], c["class"], "{name}'s class");
        for key in ["from", "reach"] {
            assert_eq!(num(&g[key]), num(&c[key]), "{name}'s {key}");
        }
        for key in ["pace", "cap"] {
            assert_eq!(g.get(key).map(num), c.get(key).map(num), "{name}'s {key}");
        }
        let rungs = |t: &toml::Table| -> Vec<toml::Table> { t.get("rungs").and_then(|r| r.as_array()).map(|a| a.iter().map(|x| x.as_table().unwrap().clone()).collect()).unwrap_or_default() };
        let (gr, cr) = (rungs(g), rungs(c));
        assert_eq!(gr.len(), cr.len(), "{name}'s rungs");
        assert!(!cr.is_empty(), "{name} has no ladder");
        for (a, b) in gr.iter().zip(&cr) {
            let idea = a["idea"].as_str().unwrap();
            assert_eq!(Some(idea), b["idea"].as_str(), "{name}'s rung");
            assert_eq!(num(&a["ceiling"]), num(&b["ceiling"]), "{name}'s rung {idea}");
            let year = years.get(idea).unwrap_or_else(|| panic!("{idea} has no year in the game's table"));
            assert_eq!(num(year), num(&b["year"]), "{name}'s rung {idea}: its year");
        }
        let mut keys: Vec<&str> = c.keys().map(|s| s.as_str()).collect();
        keys.sort_unstable();
        let want: &[&str] = if g.contains_key("pace") { &["cap", "class", "from", "name", "pace", "reach", "rungs"] } else { &["class", "from", "name", "reach", "rungs"] };
        assert_eq!(keys, want, "{name} carries only the rule's numbers");
    }
    // and the copy reads as the rule
    let rule = tasks_rule::rule();
    assert_eq!(rule.uses.len(), all.len());
    assert!(rule.closed[tasks_rule::PRESENCE] && rule.spread[tasks_rule::PRESENCE].is_empty());
}

/// The parts and the machines on a small case made by hand (test values, not the game's): four uses
/// of hauling and one of tending, at a wage of 10, each use's cost set to the wage over the worth at
/// the share it would hold alone. Expected, cheapest first: `a` (reach 0.3) from 0 to 0.3; `b` (from
/// 0.5) from 0.5 to 0.7, hands keeping 0.3 to 0.5; `c` the dearest, holding nothing above 0.7; `e`
/// not priced (its cost no number) and `f` not admitted, so neither is listed. The hands left are the
/// core's formula worked here by hand: sum of sh_k (1 - held_k), plus each use's machines times its
/// minders, the machines from the closed form.
#[test]
fn the_parts_and_the_machines_on_a_case_worked_by_hand() {
    let text = r#"
        [tasks]
        classes = ["haul", "tend", "clerk", "judge", "presence"]
        closed = ["presence"]
        [tasks.spread]
        haul = [[0.0, 1.0], [1.0, 100.0]]
        tend = [[0.0, 1.0], [1.0, 1000.0]]
        clerk = [[0.0, 1.0], [1.0, 3000.0]]
        judge = [[0.0, 10.0], [1.0, 30000.0]]
        [[use]]
        name = "a"
        class = "haul"
        from = 0.0
        reach = 0.3
        pace = 0.0
        cap = 1.0
        [[use]]
        name = "b"
        class = "haul"
        from = 0.5
        reach = 0.8
        pace = 0.0
        cap = 1.0
        [[use]]
        name = "c"
        class = "haul"
        from = 0.0
        reach = 1.0
        pace = 0.0
        cap = 1.0
        [[use]]
        name = "d"
        class = "tend"
        from = 0.0
        reach = 0.3
        pace = 0.0
        cap = 1.0
        [[use]]
        name = "e"
        class = "haul"
        from = 0.0
        reach = 1.0
        pace = 0.0
        cap = 1.0
        [[use]]
        name = "f"
        class = "haul"
        from = 0.0
        reach = 1.0
        pace = 0.0
        cap = 1.0
    "#;
    let rule: Rule = tasks_rule::parse(text).unwrap();
    let w = 10.0;
    // unclamped shares 0.9, 0.7, 0.2 of hauling, 0.2 of tending; e not priced; f the cheapest of all
    let cost = [w / 100f64.powf(0.9), w / 100f64.powf(0.7), w / 100f64.powf(0.2), w / 1000f64.powf(0.2), f64::NAN, w / 100.0];
    let admitted = |u: usize| u != 5;
    let ps = tasks_rule::all_parts(&rule, w, &cost, &admitted);
    let near = |got: &[tasks_rule::Part], want: &[(usize, f64, f64)]| {
        assert_eq!(got.len(), want.len(), "{got:?} against {want:?}");
        for (g, x) in got.iter().zip(want) {
            assert_eq!(g.0, x.0, "{got:?} against {want:?}");
            close(g.1, x.1, 1e-12, "a part's bottom");
            close(g.2, x.2, 1e-12, "a part's top");
        }
    };
    near(&ps[0], &[(0, 0.0, 0.3), (1, 0.5, 0.7), (2, 0.7, 0.7)]);
    near(&ps[1], &[(3, 0.0, 0.2)]);
    assert!(ps[2].is_empty() && ps[3].is_empty() && ps[4].is_empty());
    close(tasks_rule::target(&ps[0]), 0.7, 1e-12, "hauling's target");
    // no wage, no parts
    assert!(tasks_rule::parts(&rule, 0, 0.0, &cost, &admitted).is_empty());

    let sh = [0.4, 0.3, 0.1, 0.1, 0.1];
    let q = [2.0, 1.5, 1.0, 1.25, 1.0, 1.0];
    let minders = [0.1, 0.05, 0.2, 0.02, 0.3, 0.3];
    let h = hold(&rule, &sh, &ps, &q);
    close(h.held[0], 0.5, 1e-12, "hauling held");
    close(h.held[1], 0.2, 1e-12, "tending held");
    assert_eq!(&h.held[2..], &[0.0, 0.0, 0.0]);
    // by hand: lo ((hi/lo)^b - (hi/lo)^a) / ln(hi/lo), times the class's share, over the quality
    let (l100, l1000) = (100f64.ln(), 1000f64.ln());
    let na = 0.4 * (100f64.powf(0.3) - 1.0) / l100 / 2.0;
    let nb = 0.4 * (100f64.powf(0.7) - 100f64.powf(0.5)) / l100 / 1.5;
    let nd = 0.3 * (1000f64.powf(0.2) - 1.0) / l1000 / 1.25;
    for (u, want) in [(0, na), (1, nb), (2, 0.0), (3, nd), (4, 0.0), (5, 0.0)] {
        close(h.machines[u], want, 1e-12, &format!("machines of use {u}"));
    }
    let hands = 0.4 * (1.0 - 0.5) + 0.3 * (1.0 - 0.2) + 0.1 + 0.1 + 0.1 + na * 0.1 + nb * 0.05 + nd * 0.02;
    close(hands_left(&sh, &h, &minders), hands, 1e-12, "the hands left");
    // linear in the shares: a row's hand worker-months by class stand for its shares
    let sh3 = sh.map(|s| 3.0 * s);
    let h3 = hold(&rule, &sh3, &ps, &q);
    close(hands_left(&sh3, &h3, &minders), 3.0 * hands, 1e-12, "the hands left for three worker-months");
    // nothing held: the hands are the row's own
    let none: [Vec<tasks_rule::Part>; K] = Default::default();
    let h0 = hold(&rule, &sh, &none, &q);
    assert!(h0.machines.iter().all(|&n| n == 0.0));
    close(hands_left(&sh, &h0, &minders), 1.0, 1e-12, "the hands with no machine");
    // the core's quality: (1 + pace)^years, capped
    close(quality(0.03, 8.0, 10.0), 1.03f64.powf(10.0), 1e-15, "quality after ten years");
    assert_eq!(quality(0.03, 8.0, 200.0), 8.0);
    close(qeff(2.0, 1.0, 1.14), 2.0 / 1.14, 1e-15, "qeff");
}

/// The loader refuses what the core's `table_from` refuses of these numbers.
#[test]
fn the_loader_refuses_what_the_core_refuses() {
    let head = |classes: &str, closed: &str, spread: &str| {
        format!("[tasks]\nclasses = {classes}\nclosed = {closed}\n[tasks.spread]\n{spread}\n")
    };
    let five = r#"["haul", "tend", "clerk", "judge", "presence"]"#;
    let good_spread = "haul = [[0.0, 0.3], [1.0, 100.0]]\ntend = [[0.0, 1.0], [1.0, 1000.0]]\nclerk = [[0.0, 1.0], [1.0, 3000.0]]\njudge = [[0.0, 10.0], [1.0, 30000.0]]";
    let one_use = |class: &str, from: f64, reach: f64, cap: f64| format!("[[use]]\nname = \"x\"\nclass = \"{class}\"\nfrom = {from:?}\nreach = {reach:?}\npace = 0.03\ncap = {cap:?}\n");
    let ok = head(five, r#"["presence"]"#, good_spread);
    assert!(tasks_rule::parse(&ok).is_ok());
    assert!(tasks_rule::parse(&(ok.clone() + &one_use("haul", 0.0, 1.0, 1.0))).is_ok());
    let bad = [
        ("classes out of order", head(r#"["tend", "haul", "clerk", "judge", "presence"]"#, r#"["presence"]"#, good_spread)),
        ("four classes", head(r#"["haul", "tend", "clerk", "judge"]"#, "[]", good_spread)),
        ("a closed class with knots", head(five, r#"["presence"]"#, &format!("{good_spread}\npresence = [[0.0, 1.0], [1.0, 2.0]]"))),
        ("a use in a closed class", ok.clone() + &one_use("presence", 0.0, 1.0, 1.0)),
        ("one knot", head(five, r#"["presence"]"#, &good_spread.replace("haul = [[0.0, 0.3], [1.0, 100.0]]", "haul = [[0.0, 0.3]]"))),
        ("the task not rising", head(five, r#"["presence"]"#, &good_spread.replace("haul = [[0.0, 0.3], [1.0, 100.0]]", "haul = [[0.0, 0.3], [0.0, 1.0], [1.0, 100.0]]"))),
        ("the worth falling", head(five, r#"["presence"]"#, &good_spread.replace("haul = [[0.0, 0.3], [1.0, 100.0]]", "haul = [[0.0, 3.0], [1.0, 1.0]]"))),
        ("a worth of nothing", head(five, r#"["presence"]"#, &good_spread.replace("haul = [[0.0, 0.3], [1.0, 100.0]]", "haul = [[0.0, 0.0], [1.0, 100.0]]"))),
        ("not from task 0", head(five, r#"["presence"]"#, &good_spread.replace("haul = [[0.0, 0.3], [1.0, 100.0]]", "haul = [[0.1, 0.3], [1.0, 100.0]]"))),
        ("not to task 1", head(five, r#"["presence"]"#, &good_spread.replace("haul = [[0.0, 0.3], [1.0, 100.0]]", "haul = [[0.0, 0.3], [0.9, 100.0]]"))),
        ("an open class with no knots", head(five, r#"["presence"]"#, &good_spread.replace("haul = [[0.0, 0.3], [1.0, 100.0]]", ""))),
        ("from at reach", ok.clone() + &one_use("haul", 0.5, 0.5, 1.0)),
        ("from below nothing", ok.clone() + &one_use("haul", -0.1, 0.5, 1.0)),
        ("reach above one", ok.clone() + &one_use("haul", 0.0, 1.1, 1.0)),
        ("a cap below one", ok.clone() + &one_use("haul", 0.0, 1.0, 0.9)),
        ("two uses of one name", ok.clone() + &one_use("haul", 0.0, 1.0, 1.0) + &one_use("tend", 0.0, 1.0, 1.0)),
        ("no such class", ok.clone() + &one_use("dig", 0.0, 1.0, 1.0)),
        ("a pace and no cap", ok.clone() + "[[use]]\nname = \"x\"\nclass = \"haul\"\nfrom = 0.0\nreach = 1.0\npace = 0.03\n"),
        ("a ladder that falls", ok.clone() + "[[use]]\nname = \"x\"\nclass = \"haul\"\nfrom = 0.0\nreach = 1.0\nrungs = [{ idea = \"a\", ceiling = 2.0, year = 1900 }, { idea = \"b\", ceiling = 1.5, year = 1950 }]\n"),
    ];
    // a use with neither pace nor cap, and a ladder, is taken
    assert!(tasks_rule::parse(&(ok.clone() + "[[use]]\nname = \"x\"\nclass = \"haul\"\nfrom = 0.0\nreach = 0.5\nrungs = [{ idea = \"a\", ceiling = 1.0, year = 1900 }]\n")).is_ok());
    for (what, text) in &bad {
        assert!(tasks_rule::parse(text).is_err(), "{what} was not refused:\n{text}");
    }
}
