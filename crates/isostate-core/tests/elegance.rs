//! The gauge of elegance (`isostate-core elegance`, src/elegance.rs) on a small
//! source kept for it (tests/data/gauge), whose every line says what the gauge
//! should make of it; and on the core's own source, where every switch and
//! number it finds must be a setting the sweep's `--set` takes.

use std::path::PathBuf;

use isostate_core::elegance::{self, Gauge, Kind, Tree};

fn fixture() -> Tree {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/gauge");
    Tree::from_dir(&root, "src", "data").expect("the fixture")
}

fn kind_of<'a>(g: &'a Gauge, key: &str) -> (&'a str, usize, &'a str) {
    let i = g.items.iter().find(|i| i.key == key).unwrap_or_else(|| panic!("no item {key}"));
    (i.kind.as_str(), i.count, i.note.as_str())
}

#[test]
fn the_fixture_is_counted_as_its_lines_say() {
    let g = elegance::count(&fixture());
    assert_eq!((g.switches(), g.settings(), g.constants(), g.total()), (1, 9, 10, 20), "{}", elegance::items_text(&g, "the fixture"));
    // the settings, walked from Params into the canals' struct
    assert_eq!(kind_of(&g, "canals.enabled").0, "switch");
    assert_eq!(kind_of(&g, "canals.cost").1, 1);
    assert_eq!(kind_of(&g, "bands").1, 3);
    assert_eq!(kind_of(&g, "decay").1, 1);
    assert_eq!(kind_of(&g, "regime").0, "choice");
    assert_eq!(kind_of(&g, "name").2, "words");
    assert!(kind_of(&g, "canals.cache").2.contains("skip"));
    // the constants counted, as many as their values hold
    for (key, n) in [("canals::BRANCH_GAP", 1), ("canals::SHARES", 3), ("canals::PENSION", 2), ("canals::TABLE", 2), ("canals::RATIO", 1), ("canals::RUNS", 1)] {
        assert_eq!(kind_of(&g, key), ("constant", n, if n > 1 { kind_of(&g, key).2 } else { "" }), "{key}");
    }
    // and those left out, each by its rule
    for (key, why) in [
        ("canals::COST", "the default of a setting"),
        ("params::BONUS", "the default of a setting"),
        ("canals::LANE", "a code"),
        ("canals::GROUPS", "a code, a size"),
        ("canals::NOT", "a sentinel"),
        ("canals::TWICE", "computed from BRANCH_GAP"),
        ("canals::EPS", "a tolerance"),
        ("canals::CELL_M", "a unit"),
        ("canals::MASK", "a pattern of bits"),
        ("canals::NAMES", "not a number"),
        ("canals::TEXT", "not a number"),
        ("canals::MARKS", "a reading's"),
        ("tool::JOBS", "a tool's"),
    ] {
        let (kind, count, note) = kind_of(&g, key);
        assert!(kind == "left" && count == 0 && note.contains(why), "{key}: {kind} {count} {note}");
    }
    // nothing from comments, strings or tests
    for key in ["FAKE", "COMMENTED", "BLOCK", "STILL", "HIDDEN"] {
        assert!(!g.items.iter().any(|i| i.key.ends_with(&format!("::{key}"))), "{key} was read");
    }
    // the doc comment goes with its item
    assert_eq!(g.items.iter().find(|i| i.key == "canals::BRANCH_GAP").unwrap().doc, "How far apart branches are, in cells.");
    // measured, not counted: 0.37 in `step` (1.0 is too plain to count, the
    // reading's 0.25 and the tool's 0.75 are not the rules'); the content's
    // three values, not its comment's numbers nor the words' file
    assert_eq!((g.inline, g.data), (1, 3));
}

#[test]
fn the_same_source_gives_the_same_count_twice() {
    let a = elegance::items_text(&elegance::count(&fixture()), "x");
    let b = elegance::items_text(&elegance::count(&fixture()), "x");
    assert_eq!(a, b);
}

#[test]
fn two_counts_are_set_side_by_side_item_by_item() {
    let base = elegance::count(&fixture());
    let mut tree = fixture();
    for (path, text) in tree.files.iter_mut() {
        if path.ends_with("canals.rs") {
            *text = text
                .replace("pub const BRANCH_GAP: f64 = 3.0;", "pub const BRANCH_GAP: f64 = 4.0;")
                .replace("pub const PENSION: (f64, f64) = (70.0, 0.2);", "")
                .replace("pub cost: f64,", "pub cost: f64,\n    pub dug: bool,");
        }
    }
    let now = elegance::count(&tree);
    assert_eq!(now.total() as i64 - base.total() as i64, -1);
    let d = elegance::diff(&base, &now);
    let keys: Vec<(&str, i64)> = d.iter().map(|c| (c.key.as_str(), c.delta())).collect();
    assert_eq!(keys, vec![("canals.dug", 1), ("canals::BRANCH_GAP", 0), ("canals::PENSION", -2)]);
    assert_eq!(d[1].after.as_ref().unwrap().kind, Kind::Constant);
    let section = elegance::section(&now, "after", Some((&base, "before")), "isostate-core elegance");
    assert!(section.contains("| the difference | +1 | 0 | -2 | **-1** |"), "{section}");
    assert!(section.contains("`canals::BRANCH_GAP` 3.0 to 4.0"), "{section}");
}

#[test]
fn the_pages_section_is_put_in_place_and_kept() {
    let s1 = format!("{}\nfirst\n{}\n", elegance::BEGIN, elegance::END);
    let s2 = format!("{}\nsecond\n{}\n", elegance::BEGIN, elegance::END);
    let page = elegance::with_section("# A page\n\nIts text.\n", &s1);
    assert_eq!(page, format!("# A page\n\nIts text.\n\n{s1}"));
    let again = elegance::with_section(&page, &s2);
    assert_eq!(again, format!("# A page\n\nIts text.\n\n{s2}"));
    // ablate writes its page anew and keeps the section
    let dir = std::env::temp_dir().join(format!("gauge-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("core.md");
    std::fs::write(&path, &again).unwrap();
    let kept = elegance::kept(&path, "# The table, written anew\n");
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(kept, format!("# The table, written anew\n\n{s2}"));
}

/// On the core's own source: every switch the gauge finds is a setting the
/// sweep's `--set` takes as true or false, and every plain number in settings
/// takes a number, so the gauge walks the settings as serde reads them.
#[test]
fn the_gauge_walks_the_settings_as_the_sweep_sets_them() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let g = elegance::count(&Tree::from_dir(&root, elegance::SRC, elegance::DATA).expect("the core's source"));
    assert!(g.switches() > 50 && g.settings() > 200 && g.constants() > 100, "{} {} {}", g.switches(), g.settings(), g.constants());
    let base = isostate_core::default_params();
    let doc = serde_json::to_value(&base).unwrap();
    for i in &g.items {
        // its value under the game's rules where params.json writes it, so
        // that no check of a setting's sense refuses it; a plain one where not
        let now = i.key.split('.').try_fold(&doc, |d, k| d.get(k));
        let value = match (i.kind, i.value.as_str(), now) {
            (Kind::Switch | Kind::Setting, _, Some(v)) => v.clone(),
            (Kind::Switch, _, None) => serde_json::json!(true),
            (Kind::Setting, "f64" | "f32", None) => serde_json::json!(0.5),
            (Kind::Setting, v, None) if !v.contains('[') && !v.contains('<') => serde_json::json!(1),
            _ => continue,
        };
        let set = isostate_core::sweep::set_field(&base, &i.key, &value);
        assert!(set.is_ok(), "{} ({}): {:?}", i.key, i.value, set.err());
    }
    assert!(isostate_core::sweep::set_field(&base, "canals.no_such_setting", &serde_json::json!(true)).is_err());
    // and the other way: every true-or-false and every number params.json
    // writes under the game's rules is an item the gauge counts
    let counted = g.counted();
    let mut stack: Vec<(String, &serde_json::Value)> = doc.as_object().unwrap().iter().map(|(k, v)| (k.clone(), v)).collect();
    while let Some((key, v)) = stack.pop() {
        match v {
            serde_json::Value::Object(m) => stack.extend(m.iter().map(|(k, w)| (format!("{key}.{k}"), w))),
            serde_json::Value::Bool(_) => assert_eq!(counted.get(key.as_str()).map(|i| i.kind), Some(Kind::Switch), "{key}"),
            serde_json::Value::Number(_) | serde_json::Value::Array(_) => assert_eq!(counted.get(key.as_str()).map(|i| i.kind), Some(Kind::Setting), "{key}"),
            _ => {}
        }
    }
}

/// The two counters watched beside the gauge (docs/core.md, "Two counters"),
/// on a source written here, whose every line says what they make of it.
#[test]
fn the_two_counters_watch_years_and_goods_by_their_rules() {
    let file = |path: &str, text: &str| (path.to_string(), text.to_string());
    let tree = Tree {
        files: vec![
            file("crates/isostate-core/src/params.rs", "pub struct Params {\n    pub city: CityParams,\n}\n"),
            file(
                "crates/isostate-core/src/city.rs",
                r#"pub struct CityParams {
    pub from: i64, // gated: a setting called from, of a whole number
    pub lean_from: Option<i64>, // gated: an Option of one
    pub ramp_years: i64, // not: its name
    pub share_from: f64, // not: not a whole number
}
pub const TRUNK_FROM: i64 = 1909; // gated: a constant called *_FROM holding a year
pub const KEEP_FROM: i64 = 3; // not: no year
const GROUPS: &[(&str, &[&str])] = &[("warmth", &["timber", "coal"])]; // two goods named
pub fn step(year: i64, x: &str) -> bool {
    let g = "coal"; // a good named
    let farm = matches!(x, "grain" | "farm"); // grain is a good, farm is not
    let late = year >= 1901 && 1850 < year && year >= TRUNK_FROM && KEEP_FROM > 0; // two years compared
    let plain = year == 12 && (year - 1900) as f64 / 70.0 < 1.0; // neither: 12 is no year, 1900 is reckoned from
    let arm = match year { 1900 => 1, _ => 2 }; // not: a pattern
    late || farm || plain || arm > 1 || g.is_empty() || GROUPS.is_empty()
}
pub fn facts(r: &RunResult) -> f64 {
    if r.year >= 1950 { "wool".len() as f64 } else { 0.0 } // a reading's: neither
}
"#,
            ),
            file("crates/isostate-core/src/record.rs", "pub fn f(year: i64) -> bool { \"coal\".is_empty() || year > 1900 } // a reader's: neither\n"),
            file(
                "data/content.toml",
                "goods = [\n  { name = \"grain\", price = 1.0 },\n  {name = \"coal\", price = 0.8 },\n  { name = \"timber\", price = 0.8 },\n  { name = \"wool\", price = 1.5 },\n]\n",
            ),
        ],
    };
    let g = elegance::count(&tree);
    let years: Vec<&str> = g.year_gates.iter().map(|p| p.what.as_str()).collect();
    assert_eq!(years.len(), 5, "{years:?}");
    for want in ["city.from", "city.lean_from", "city::TRUNK_FROM", "city: 1901", "city: 1850"] {
        assert!(years.contains(&want), "{want} in {years:?}");
    }
    assert_eq!(g.goods, ["coal", "grain", "timber", "wool"]);
    let named: Vec<&str> = g.goods_named.iter().map(|p| p.what.as_str()).collect();
    assert_eq!(named.len(), 4, "{named:?}");
    assert_eq!(g.goods_in_code().into_iter().collect::<Vec<_>>(), ["coal", "grain", "timber"]);
    // the items file lists every place watched, and the gauge does not count them
    let text = elegance::items_text(&g, "x");
    assert!(text.contains("5 rules gated on a year, 4 places in the rules' code naming 3 of the content's 4 goods"), "{text}");
    assert_eq!(text.lines().filter(|l| l.starts_with("year\t")).count(), 5);
    assert_eq!(text.lines().filter(|l| l.starts_with("good\t")).count(), 4);
}
