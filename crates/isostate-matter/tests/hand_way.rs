//! The hand's way (src/hand_way.rs, docs/designs/supply.md piece 2): which of matter's rows a person can work with hand
//! tools and a hearth, and `data/matter/by_hand.toml`, which the export writes from them.

use isostate_matter::compile::Matter;
use isostate_matter::export;

fn rule() -> isostate_matter::hand_way::Rule {
    let root = export::root();
    let text = std::fs::read_to_string(root.join("crates/isostate-matter/data/choices.toml")).unwrap();
    export::read_choices(&text).unwrap().hand
}

/// The rows one would name as a household's are marked, and a works' are not: spinning and weaving by hand, the
/// smith's implement, the bloomery and a person's work are hand's ways; the mule, the power loom, a water wheel, a
/// horse, the blast furnace and anything with current are not.
#[test]
fn the_mark_parts_the_hearth_from_the_works() {
    let mx = Matter::new();
    let marks = isostate_matter::hand_way::marks(&mx.hm, &rule()).unwrap();
    let marked = |name: &str| {
        let r = mx.row(name).unwrap_or_else(|| panic!("no row {name:?}"));
        marks[r]
    };
    for yes in ["wool spun and woven by hand", "cotton spun and woven by hand", "wrought iron implement", "wrought iron by bloomery", "a man's work",
        "burn wood to lump charcoal"] {
        assert!(marked(yes), "{yes} should be a hand's way");
    }
    for no in ["wool spun and woven by mule and hand loom", "cotton spun and woven by mule and power loom", "a water wheel", "a horse's work", "a windmill",
        "blast furnace 9 m, charcoal, cold blast", "steel, 0.45% carbon implement by power hammer"] {
        assert!(!marked(no), "{no} should not be a hand's way");
    }
    // nothing that takes or gives current, and nothing hotter than a hearth
    let r = rule();
    for (i, row) in mx.hm.rows.iter().enumerate().filter(|(i, _)| marks[*i]) {
        assert!(row.req.t_c <= r.hearth_c && row.req.engine == 0.0, "{} is marked", row.name);
        assert!(!row.ins.iter().chain(&row.outs).any(|&(g, _)| matches!(mx.hm.goods[g].kind, isostate_matter::menu::Kind::Electricity)), "{} ({i}) is marked", row.name);
    }
}

/// What the export writes: every entry has hours and no plant but its tools, the goods a household of 1750 made
/// by hand have one in 1750, and a good no hand can make has none.
#[test]
fn by_hand_writes_the_hand_ways() {
    let root = export::root();
    let e = export::export(&root).unwrap();
    let text = &e.files.iter().find(|(n, _)| n == "by_hand.toml").expect("the export writes by_hand.toml").1;
    let v: toml::Value = toml::from_str(text).expect("by_hand.toml is toml");
    let ways = v.get("hand").and_then(|h| h.as_array()).expect("[[hand]]");
    let of = |good: &str| ways.iter().find(|w| w.get("good").and_then(|g| g.as_str()) == Some(good));
    for good in ["bar_iron", "cloth", "pottery", "bricks", "charcoal", "lumber", "clothing"] {
        let w = of(good).unwrap_or_else(|| panic!("{good} has no hand's way"));
        assert_eq!(w.get("year").and_then(|y| y.as_integer()), Some(1750), "{good}");
    }
    for good in ["electricity", "iron", "radio_set"] {
        assert!(of(good).is_none(), "{good} has a hand's way");
    }
    for w in ways {
        let keys: Vec<&str> = w.as_table().unwrap().keys().map(|k| k.as_str()).collect();
        for k in &keys {
            assert!(["good", "year", "hours", "labor", "inputs", "heat", "tools", "ground", "whole", "cheapest"].contains(k), "{k} in {w:?}");
        }
        let hours = w.get("hours").and_then(|h| h.as_float().or(h.as_integer().map(|i| i as f64))).unwrap();
        assert!(hours > 0.0 && hours.is_finite(), "{w:?}");
    }
}
