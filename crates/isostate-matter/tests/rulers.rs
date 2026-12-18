//! History's rulers (data/rulers.toml, src/rulers.rs; docs/designs/matter-rulers.md at v0.6.0): the table parses,
//! every point has a source with its address and the date it was read (or its line is marked unchecked
//! or estimated), only read lines are set beside matter, every conversion names a line of working time
//! that exists, keys and source ids are each used once, and the measures the rulers read equal the
//! history example's on one decade. That last is set aside since 15 December 2026 (`#[ignore]`, with its reason;
//! the crate's README, "Matter's own dynamics"): it solves a decade of matter's own history run, which is no longer
//! read against history. The table's own checks stay on: it is data with sources.

#[path = "../examples/history.rs"]
#[allow(dead_code)]
mod history_example;

use std::collections::BTreeSet;

use isostate_matter::history::{self, Opts};
use isostate_matter::rulers::{self, Table};
use isostate_matter::worlds;

#[test]
fn the_table_parses_and_every_point_has_its_source() {
    let t = rulers::table();
    assert!(!t.ruler.is_empty() && !t.source.is_empty());
    // the same text parses on its own (no state hidden in the reader)
    let again = Table::parse(include_str!("../data/rulers.toml")).unwrap();
    assert_eq!(again.ruler.len(), t.ruler.len());
    for s in &t.source {
        assert!(s.url.starts_with("https://"), "{}: url {}", s.id, s.url);
        let d: Vec<&str> = s.read.split('-').collect();
        assert!(d.len() == 3 && d[0].len() == 4 && d.iter().all(|x| x.chars().all(|c| c.is_ascii_digit())), "{}: read {}", s.id, s.read);
        assert!(!s.author.is_empty() && !s.title.is_empty(), "{}", s.id);
    }
    for r in &t.ruler {
        match r.status.as_str() {
            "read" | "estimated" => assert!(!r.point.is_empty(), "{} is {} with no points", r.key, r.status),
            "unchecked" => assert!(r.point.is_empty(), "{} is unchecked but has points", r.key),
            s => panic!("{}: status {s}", r.key),
        }
        if r.status != "read" {
            assert!(r.why.contains("because") || r.why.starts_with("unchecked"), "{}: say why ({})", r.key, r.why);
        }
        for p in &r.point {
            for id in std::iter::once(&p.source).chain(p.also.iter()) {
                let s = t.source(id).unwrap_or_else(|| panic!("{} {}: no source {id}", r.key, p.year));
                assert!(!s.url.is_empty() && !s.read.is_empty());
            }
            assert!(!p.at.is_empty(), "{} {}: say where in the source", r.key, p.year);
            assert!(p.value.is_finite(), "{} {}", r.key, p.year);
        }
        assert!(r.factor.is_finite() && r.factor > 0.0, "{}", r.key);
        if r.factor != 1.0 {
            assert!(r.factor_note.contains("by definition"), "{}: a factor says it is by definition", r.key);
        }
    }
}

#[test]
fn only_read_lines_are_set_beside_matter() {
    let all = rulers::table();
    let read = history::rulers();
    assert!(!read.is_empty());
    assert!(read.iter().all(|r| r.status == "read"));
    assert_eq!(read.len(), all.ruler.iter().filter(|r| r.status == "read").count());
    // every read line with a measure names one matter has
    let m = rulers::Measures::default();
    for r in read.iter().filter(|r| !r.measure.is_empty()) {
        assert!(rulers::MEASURES.contains(&r.measure.as_str()) && m.get(&r.measure).is_some(), "{}: no measure {}", r.key, r.measure);
        assert!(!r.region.is_empty() && !r.definition.is_empty(), "{}", r.key);
    }
    // the lines of working time name no measure; every line of coal, metals, ships and energy names one
    for r in &all.ruler {
        if r.kind == "working time" {
            assert!(r.measure.is_empty(), "{}: working time is set beside nothing", r.key);
        }
        if ["coal", "metals", "ships", "energy", "energy mix"].contains(&r.kind.as_str()) {
            assert!(!r.measure.is_empty(), "{}: name matter's measure", r.key);
        }
    }
}

#[test]
fn every_conversion_names_a_working_day_that_exists() {
    let t = rulers::table();
    let mut used = 0;
    for r in &t.ruler {
        if r.working_day.is_empty() {
            continue;
        }
        used += 1;
        let w = t.ruler(&r.working_day).unwrap_or_else(|| panic!("{}: no line {}", r.key, r.working_day));
        assert_eq!(w.kind, "working time", "{}: {} is not a line of working time", r.key, w.key);
        assert_eq!(w.status, "read", "{}: {} is not read", r.key, w.key);
        for (y, v) in r.points() {
            assert!(v.is_finite() && v > 0.0, "{} {y}: {v}", r.key);
        }
    }
    assert!(used > 0);
    // Britain's working month: Voth's year in England to 1830, the United Kingdom's from 1870
    let m1760 = rulers::working_month_britain(1760);
    assert!((m1760 - 2576.0 / 12.0).abs() < 1e-9, "{m1760}");
    let m1900 = rulers::working_month_britain(1900);
    assert!((m1900 - 2656.0 / 12.0).abs() < 1e-9, "{m1900}");
    assert!(rulers::working_month_britain(1850).is_finite());
}

#[test]
fn the_bridges_coal_has_history_at_both_dates() {
    // the bridge's goods (examples/core_bridge.rs) less services, which has no counterpart
    let goods = ["grain", "wool", "timber", "stone", "clay", "iron_ore", "coal", "charcoal", "iron", "steel", "tools", "cloth", "bricks", "machinery", "rails"];
    for r in &rulers::table().ruler {
        assert!(r.bridge_good.is_empty() || goods.contains(&r.bridge_good.as_str()), "{}: no bridge good {}", r.key, r.bridge_good);
    }
    for y in [1750, 1900] {
        let (h, key, _) = rulers::bridge_hours("coal", y).unwrap_or_else(|| panic!("no coal near {y}"));
        assert!(h.is_finite() && h > 0.0, "{key} {y}: {h}");
    }
    assert!(rulers::bridge_hours("grain", 1750).is_none());
}

#[test]
fn keys_and_source_ids_are_each_used_once() {
    let t = rulers::table();
    let mut keys = BTreeSet::new();
    for r in &t.ruler {
        assert!(keys.insert(r.key.clone()), "key {} twice", r.key);
    }
    let mut ids = BTreeSet::new();
    for s in &t.source {
        assert!(ids.insert(s.id.clone()), "source {} twice", s.id);
    }
}

#[test]
#[ignore = "matter's own history run is no longer read against history since 15 December 2026: the game engine computes with matter's compiled content; see docs/designs/matter-route.md at v0.6.0"]
fn the_measures_equal_the_history_examples_on_one_decade() {
    let e = worlds::setup(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None);
    let v = history::solve_year(&e.m, &e.top, 1750, &Opts::default());
    let solves = vec![v];
    history_example::rulers_agree(&e, &solves).unwrap();
    // coal's two hours a tonne: the row's own at most the chain's
    let me = rulers::measures(&e, &solves[0]);
    assert!(me.coal_hours_row.is_finite() && me.coal_hours_chain.is_finite(), "{me:?}");
    assert!(me.coal_hours_row <= me.coal_hours_chain * (1.0 + 1e-9), "{} > {}", me.coal_hours_row, me.coal_hours_chain);
}
