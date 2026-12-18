//! The plant bills (docs/designs/matter-plant-bills.md): every bill's kind exists and its refinement finds
//! rows; every good a bill names is found in the menu built at the last step (machinery by matter-machines'
//! kinds); every life, least size and capacity is above nought and every building hour nought or more; every
//! line carries a source or "estimated, because". Played on Earth's menu, the generic endowment, every era
//! switch off (the bills are read by nothing until `p.era.plant` is on).

use std::collections::BTreeSet;

use isostate_matter::plant_bills::{self, MACHINERY};
use isostate_matter::principles::Settings;
use isostate_matter::{kinds, worlds};

fn earth() -> worlds::Setup {
    worlds::setup_with(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None, &Settings::default())
}

#[test]
fn every_bill_s_kind_exists_and_its_refinement_finds_rows() {
    let e = earth();
    let f = plant_bills::file();
    let mut keys = BTreeSet::new();
    for b in &f.bill {
        assert!(keys.insert(b.key.clone()), "bill {} twice", b.key);
        assert!(kinds::by_name(&b.kind).is_some(), "bill {}: no kind {}", b.key, b.kind);
        assert!(b.key == b.kind || b.key.starts_with(&format!("{}:", b.kind)), "bill {}: its key is not its kind or <kind>:<refinement>", b.key);
    }
    // each bill fits some row: its kind, template, class, name and depth are there in the menu. A bill of the same
    // refinement as another is some row's bill where it is the one a works can be built with then, or the cheaper
    // (`plant_bills::bill_at`): the timber stamps before concrete, beside the Homestake stamp
    let mut found = BTreeSet::new();
    for r in 0..e.m.rows.len() {
        for b in plant_bills::candidates(&e.m, &e.d, &e.pr, r) {
            found.insert(b.key.clone());
        }
    }
    for b in &f.bill {
        assert!(found.contains(&b.key), "bill {} fits no row", b.key);
    }
    // a row's bill is of the row's own kind
    for r in 0..e.m.rows.len() {
        if let Some(b) = plant_bills::bill_for(&e.m, &e.d, &e.pr, r) {
            let k = kinds::kind_of(&e.m, &e.d, &e.pr, r).expect("a row with a bill has a kind");
            assert_eq!(plant_bills::data_of(&b.key).unwrap().kind, kinds::all()[k].name, "row {}", e.m.rows[r].name);
        }
    }
}

#[test]
fn every_good_a_bill_names_is_in_the_menu() {
    let e = earth();
    let f = plant_bills::file();
    let lines = f.bill.iter().flat_map(|b| b.line.iter()).chain(f.part.iter().flat_map(|p| p.line.iter()));
    for l in lines {
        if let Some(kind) = l.good.strip_prefix("prod:machinery:") {
            // matter-machines' kinds, read from its branch while it was not on this branch's main: the batch
            // runs this test again after merging main, when the menu has them
            assert!(MACHINERY.contains(&kind), "no machinery kind {kind}");
        }
        let got = plant_bills::good_of(&e.m, &e.pr, &l.good);
        assert!(got.is_some(), "no good {}", l.good);
        let (g, stand_in) = got.unwrap();
        if !stand_in {
            assert!(!e.m.goods[g].is_energy() && !e.m.goods[g].is_free(), "{} is not a good to build with", l.good);
        }
    }
    for b in plant_bills::bills() {
        for (k, _) in &b.goods {
            assert!(plant_bills::good_of(&e.m, &e.pr, k).is_some(), "bill {}: no good {k}", b.key);
        }
    }
}

#[test]
fn every_number_is_above_nought_and_every_line_has_a_source_or_a_reason() {
    let f = plant_bills::file();
    let bad = plant_bills::unsourced(f);
    assert!(bad.is_empty(), "lines with neither source nor reason:\n{}", bad.join("\n"));
    for b in &f.bill {
        for (name, x) in [("capacity", &b.capacity), ("life", &b.life), ("least", &b.least)] {
            if let Some(x) = x {
                assert!(x.value > 0.0 && x.value.is_finite(), "{} {name} {}", b.key, x.value);
            } else {
                assert!(b.from.is_some(), "{}: no {name} and copies no bill", b.key);
            }
        }
        assert!(b.scale.map(|s| s > 0.0 && s.is_finite()).unwrap_or(true), "{}: a scale of nought", b.key);
        assert!(b.scale.is_none() || b.from.is_some(), "{}: a scale with nothing copied", b.key);
        for l in &b.line {
            assert!(l.amount > 0.0 && l.amount.is_finite(), "{} {}", b.key, l.good);
            assert!(l.life.map(|x| x > 0.0).unwrap_or(true), "{} {}: a life of nought", b.key, l.good);
        }
        for h in &b.hours {
            assert!(h.hours >= 0.0 && h.hours.is_finite(), "{} hours", b.key);
        }
    }
    let bs = plant_bills::bills();
    assert_eq!(bs.len(), f.bill.len(), "a bill could not be worked out (a copy or a part that is not there)");
    for b in &bs {
        assert!(b.life_years > 0.0 && b.least > 0.0, "{}", b.key);
        assert!(b.build_hours >= 0.0 && b.build_hours.is_finite(), "{}", b.key);
        assert!(!b.goods.is_empty(), "{}: no goods", b.key);
        assert!(b.goods.iter().all(|(_, q)| *q > 0.0 && q.is_finite()), "{}", b.key);
        // a copied bill is estimated unless it only adds a part to a sourced bill
        let d = plant_bills::data_of(&b.key).unwrap();
        if d.from.is_some() && d.with.is_empty() {
            assert!(b.estimated, "{} copies another bill and is not marked estimated", b.key);
        }
    }
}

#[test]
fn a_bill_divides_by_its_capacity_and_renews_its_short_lived_parts() {
    // test values, not the game's: a works of 1,000 kg a year standing 20 years, of 500 kg of brick and of a
    // part of 100 kg of lead that lasts 5 years, built in 40 hours
    let text = r#"
        [[source]]
        id = "t"
        cite = "a test"
        address = "none"
        read = "2026-12-11"
        [[bill]]
        key = "lime and cement"
        kind = "lime and cement"
        capacity = { value = 1000.0, src = "t", page = "1" }
        life = { value = 20.0, src = "t", page = "1" }
        least = { value = 10.0, src = "t", page = "1" }
        [[bill.line]]
        good = "mat:brick"
        amount = 500.0
        src = "t"
        page = "1"
        [[bill.line]]
        good = "mat:lead"
        amount = 100.0
        life = 5.0
        est = "estimated, because a test"
        [[bill.hours]]
        hours = 40.0
        src = "t"
        page = "1"
    "#;
    let f = plant_bills::parse(text);
    assert!(plant_bills::unsourced(&f).is_empty());
    let b = plant_bills::compute(&f, "lime and cement").unwrap();
    let get = |k: &str| b.goods.iter().find(|g| g.0 == k).map(|g| g.1).unwrap();
    assert!((get("mat:brick") - 0.5).abs() < 1e-12);
    assert!((get("mat:lead") - 0.4).abs() < 1e-12, "the lead is provided four times over the works' life");
    assert!((b.build_hours - 0.04).abs() < 1e-12);
    assert_eq!(b.life_years, 20.0);
    assert!(!b.estimated, "the largest line is sourced");
}
