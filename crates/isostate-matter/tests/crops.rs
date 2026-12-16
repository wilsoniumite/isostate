//! Wheat in Matter and the two operations carried across for the mixed staple.

use isostate_matter::compile::{self, Matter};
use isostate_matter::crops::{self, Method, Names, staple};
use isostate_matter::{Row, draught, history};
use std::sync::OnceLock;

const CONTENT: &str = include_str!("../../../data/content.toml");

fn matter() -> &'static Matter {
    static M: OnceLock<Matter> = OnceLock::new();
    M.get_or_init(Matter::new)
}

fn names() -> Names {
    toml::from_str(crops::NAMES).unwrap()
}

fn rows() -> Vec<Method> {
    let mx = matter();
    names().wheat(mx.m(), &mx.e.top).unwrap()
}

fn close(got: f64, expected: f64) {
    assert!((got - expected).abs() < 1e-10, "{got} instead of {expected}");
}

#[test]
fn the_invention_the_field_operation_and_the_yield_have_separate_requirements() {
    let mx = matter();
    let rows = rows();
    assert_eq!(rows.len(), 33);
    let mut cap = history::capability(1750, &mx.e.top);
    let count = |c: &isostate_matter::Capability| rows.iter().filter(|r| r.known(c)).count();
    assert_eq!(count(&cap), 3);
    cap.keys.insert("inv:reaper".into());
    assert_eq!(count(&cap), 3);
    cap.keys.insert("reaper".into());
    assert_eq!(count(&cap), 6);
    cap.keys.remove("reaper");
    cap.keys.insert("superphosphate".into());
    assert_eq!(count(&cap), 7);
    cap.keys.insert("dwarf_wheat".into());
    assert_eq!(count(&cap), 11);
    cap.keys.remove("superphosphate");
    assert_eq!(count(&cap), 3);
    for year in [1750, 1831, 1842, 1917, 1960] {
        let c = history::capability(year, &mx.e.top);
        for r in &rows {
            let source = &mx.hm.rows[mx.row(&r.row).unwrap()];
            assert_eq!(r.known(&c), c.allows(&source.req), "{}", r.row);
        }
    }
}

#[test]
fn a_hectare_keeps_seed_and_has_one_source_of_draught_or_engine_work() {
    let rows = rows();
    let at = |key: &str| rows.iter().find(|r| r.key == key && (r.gross_kg_ha - 1500.0).abs() < 1e-9).unwrap();
    for (key, hours, pulled, engine) in [("sickle", 165.0, 300.0, 0.0), ("reaper", 59.0, 400.0, 0.0), ("tractor", 11.5, 0.0, 800.0)] {
        let r = at(key);
        close(r.seed_kg_ha, 120.0);
        close(r.net_kg_ha, 1380.0);
        close(r.labour_h_ha, hours);
        close(r.plant_h_ha, hours * 0.2);
        close(r.draught_mj_ha, pulled);
        close(r.engine_mj_ha, engine);
        close(r.n_kg_ha, 7.5);
        close(r.p_kg_ha, 0.75);
        close(r.k_kg_ha, 0.0);
    }
    let (h, _, land) = draught::harness();
    let per_ha = |r: &Method| (r.labour_h_ha + h * r.draught_mj_ha, 1.0 + land * r.draught_mj_ha);
    let (a, b) = (per_ha(at("sickle")), per_ha(at("reaper")));
    close(a.0 - b.0, 106.0 - 100.0 * h);
    close(b.1 - a.1, 100.0 * land);
}

#[test]
fn missing_work_bad_numbers_unknown_requirements_and_duplicates_are_refused() {
    let mx = matter();
    let mut m = mx.hm.clone();
    let idx = mx.row("wheat at 1.5 t a hectare by reaper and thresher").unwrap();
    let original = m.rows[idx].clone();
    let draught = m.index["draught"];
    let mut reject = |change: &dyn Fn(&mut Row)| {
        m.rows[idx] = original.clone();
        change(&mut m.rows[idx]);
        assert!(names().wheat(&m, &mx.e.top).is_err());
    };
    reject(&|r| r.ins.retain(|(g, _)| *g != draught));
    reject(&|r| r.ins.retain(|(g, _)| *g != r.main));
    reject(&|r| r.labour = f64::NAN);
    reject(&|r| r.plant = -1.0);
    reject(&|r| r.outs[0].1 = r.in_of(r.main));
    reject(&|r| r.req.keys.push("superphosphate"));
    reject(&|r| r.req.keys.push("unknown"));
    reject(&|r| r.req.t_c = 500.0);
    m.rows[idx] = original.clone();
    m.rows.push(original);
    assert!(names().wheat(&m, &mx.e.top).is_err());
}

fn farm(mx: &Matter) -> compile::Land {
    let game = compile::read_game(CONTENT).unwrap();
    let hand = compile::read_hand(include_str!("../data/hand.toml")).unwrap();
    let (map, _) = compile::build_map(mx, &game, &hand).unwrap();
    let sector = game.sectors.iter().find(|s| s.name == "farm").unwrap();
    compile::land_card(mx, &game, &hand, &map, &Default::default(), sector).unwrap()
}

#[test]
fn both_bills_match_the_whole_diet_with_only_the_field_operation_changed() {
    let mut mx = Matter::new();
    let field = staple::field(&mx, &names(), &rows(), CONTENT).unwrap();
    let baseline = farm(&mx);
    assert_eq!(baseline.acc.folds["draught"].0, draught::HORSE_DRAUGHT.0);
    // Compare with a fresh fold of every part of the basket. Use the same
    // name the diet calls for, replacing the row and its hours in memory only.
    let first = mx.row(&field.method[0].method.row).unwrap();
    let second = mx.row(&field.method[1].method.row).unwrap();
    let name = mx.hm.rows[first].name.clone();
    mx.hm.rows[first] = mx.hm.rows[second].clone();
    mx.hm.rows[first].name = name;
    mx.split[first] = mx.split[second];
    for (choice, card) in field.method.iter().zip([baseline, farm(&mx)]) {
        let b = field.unit(choice);
        close(b.labour_h, card.h);
        close(b.land_ha, card.acc.sites["farmland"]);
        close(b.land_ha * field.rent_h_ha, card.rent);
        close(b.wheat_ha * choice.method.net_kg_ha, field.basket.wheat_kg);
        close(b.feed_ha, b.wheat_ha * choice.method.draught_mj_ha * draught::harness().2);
    }
}

#[test]
fn a_different_source_of_draught_cannot_be_hidden_in_the_other_foods() {
    let mut mx = Matter::new();
    let drive = mx.hm.index["draught"];
    mx.p.best[drive] = Some(mx.row(draught::MAN_DRAUGHT.0).unwrap());
    let err = staple::field(&mx, &names(), &rows(), CONTENT).unwrap_err();
    assert!(err.contains(draught::MAN_DRAUGHT.0), "{err}");
}

#[test]
fn the_file_keeps_only_the_pair_in_stable_order_with_the_named_idea() {
    let mut rows = rows();
    let f = staple::field(matter(), &names(), &rows, CONTENT).unwrap();
    let text = f.text().unwrap();
    rows.reverse();
    assert_eq!(text, staple::field(matter(), &names(), &rows, CONTENT).unwrap().text().unwrap());
    let file: toml::Table = toml::from_str(&text).unwrap();
    let pair = file["method"].as_array().unwrap();
    assert_eq!(pair.len(), 2);
    assert_eq!(pair[0]["key"].as_str(), Some("sickle"));
    assert!(pair[0].get("machine").is_none() && pair[0].get("idea").is_none());
    assert_eq!(pair[1]["key"].as_str(), Some("reaper"));
    assert_eq!(pair[1]["machine"].as_str(), Some("inv:reaper"));
    assert_eq!(pair[1]["idea"].as_str(), Some("farm_machinery"));
    for m in pair {
        close(m["gross_kg_ha"].as_float().unwrap(), 1500.0);
        assert!(m["yield_keys"].as_array().unwrap().is_empty());
    }
    let broken: Names = toml::from_str(&crops::NAMES.replace("farm_machinery", "missing_idea")).unwrap();
    assert!(staple::field(matter(), &broken, &rows, CONTENT).is_err());
    let wrong_machine: Names = toml::from_str(&crops::NAMES.replace("inv:reaper", "inv:tractor")).unwrap();
    assert!(wrong_machine.wheat(matter().m(), &matter().e.top).is_err());
}
