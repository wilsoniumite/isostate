//! Wheat in Matter and the two operations carried across for the mixed staple.

use isostate_matter::compile::{self, Matter};
use isostate_matter::crops::{self, Method, Names, service, staple};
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
    for (key, hours, pulled, engine, h_t) in [("sickle", 165.0, 300.0, 0.0, 30.0), ("reaper", 59.0, 400.0, 0.0, 6.0), ("tractor", 11.5, 0.0, 800.0, 1.0)] {
        let r = at(key);
        close(r.seed_kg_ha, 120.0);
        close(r.net_kg_ha, 1380.0);
        // the field's work and the year's, which follows the crop and which machines cut as they cut the field's
        // (living::year_h_t): 330, 66 and 11 hours a tonne
        let hours = hours + isostate_matter::living::year_h_t(h_t, 30.0) * 1.5;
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
    // the field's 106 hours, and the year's work the thresher does in place of the flail (living::year_h_t)
    let year = 1.5 * (isostate_matter::living::year_h_t(30.0, 30.0) - isostate_matter::living::year_h_t(6.0, 30.0));
    close(a.0 - b.0, 106.0 + year - 100.0 * h);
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

#[test]
fn a_hiring_circle_replaces_one_pair_over_its_life_and_pays_for_repairs_separately() {
    let mx = matter();
    let field = staple::field(mx, &names(), &rows(), CONTENT).unwrap();
    let game = compile::read_game(CONTENT).unwrap();
    let bill = service::bill(mx, &field, &game).unwrap();
    let [cut, thresh] = &bill.item;
    assert_eq!((cut.machine, thresh.machine), ("inv:reaper", "inv:threshing_machine"));
    let hand = compile::read_hand(include_str!("../data/hand.toml")).unwrap();
    assert_eq!(hand.good[bill.good].per_unit, Some(bill.kg_unit));
    close(bill.kg_unit, 21.8);
    close(cut.kg_machine, 200.0 + 150.0 + 20.0 + 100.0);
    close(thresh.kg_machine, 1000.0 + 300.0 + 200.0);
    close(cut.life_years, 7.0);
    close(thresh.life_years, 90.0 / 3.15);
    for item in &bill.item {
        close(item.renewal_units_year * item.life_years * bill.kg_unit, item.kg_machine);
    }
    // Three customers share the same two machines. Their combined bill
    // in a year covers each machine's wear once, however the area splits.
    let farms = [1.0, 10.0, 29.468564224];
    close(farms.iter().sum(), bill.shared_ha_year);
    let kg = |per_ha: f64| farms.iter().map(|ha| ha * per_ha * bill.kg_unit).sum::<f64>();
    close(kg(bill.renewal_units_ha), 470.0 / 7.0 + 1500.0 * 3.15 / 90.0);
    close(kg(bill.repair_equivalent_units_ha), 470.0 * 1.25 / 100.0 + 1500.0 * 1.25 / 90.0);
    let file: toml::Table = toml::from_str(&bill.text().unwrap()).unwrap();
    assert_eq!(file["item"].as_array().unwrap().len(), 2);
    assert_eq!(file["operation"].as_str(), Some("reaper"));
    assert_eq!(file["good"].as_str(), Some("machinery"));
    close(file["renewal_units_ha"].as_float().unwrap() + file["repair_equivalent_units_ha"].as_float().unwrap(), bill.units_ha());
}

#[test]
fn the_pair_pays_for_extra_feed_and_care_before_it_bids_for_machinery() {
    let mx = matter();
    let mut field = staple::field(mx, &names(), &rows(), CONTENT).unwrap();
    let game = compile::read_game(CONTENT).unwrap();
    let bill = service::bill(mx, &field, &game).unwrap();
    let [hand, machine] = field.method.each_ref().map(|choice| field.unit(choice));
    let available = (hand.labour_h - machine.labour_h) - field.rent_h_ha * (machine.land_ha - hand.land_ha);
    // 63.34 before the year's work followed the crop and the thresher did the flail's (living::year_h_t)
    close(available / machine.wheat_ha, 459.34026798127144);
    let extra_keep = (400.0 - 300.0) * field.draught.plant_h_mj;
    close(available / machine.wheat_ha - extra_keep, 446.6842414083534);
    close(machine.wheat_ha * bill.units_ha(), 0.00139826870550339);
    // At a quoted price of 0.4135 and a wage of 2.5 a month, in the
    // same money, either way of expressing the bill gives the same bid.
    let per_unit = machine.wheat_ha * bill.units_ha();
    let wage = 2.5 / compile::HOURS_A_MONTH;
    close(bill.units_ha() * 0.4135 / wage, 5.70717000715998);
    // the hours saved bid 33.3 for a unit quoted at 5.7 (25.9 at 1850's hours a tonne): with the flail's work saved the reaper and thresher pay
    // (4.59 when they saved the field's hours alone)
    close(available * wage / per_unit, 33.28045258367429);
    close((available - machine.wheat_ha * extra_keep) * wage / per_unit, 32.36348901305415);
    // Neither of the two indicative plant charges buys the machinery.
    field.method[1].method.plant_h_ha = 900.0;
    field.draught.plant_h_mj = 800.0;
    assert_eq!(bill.text(), service::bill(mx, &field, &game).unwrap().text());
    field.method[1].method.gross_kg_ha = 2000.0;
    assert!(service::bill(mx, &field, &game).is_err());
}

#[test]
fn one_field_and_one_order_with_the_extra_pasture_counted() {
    let mx = matter();
    let field = staple::field(mx, &names(), &rows(), CONTENT).unwrap();
    let bill = service::bill(mx, &field, &compile::read_game(CONTENT).unwrap()).unwrap();
    let [old, new] = crops::trial::pair(&field, &bill, 0.4032).unwrap();
    let [a, b] = field.method.each_ref().map(|c| field.unit(c));
    for line in [&old, &new] {
        let file: toml::Table = toml::from_str(&line.text().unwrap()).unwrap();
        let rows = file["improvement"].as_array().unwrap();
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert_eq!(row["name"].as_str(), Some("farm machinery"));
        assert_eq!(row["known_by"].as_str(), Some("farm_machinery"));
        assert_eq!(file["tech"][0]["name"], row["known_by"]);
        assert!(file["tech"][0]["story"].as_str().unwrap().contains("horses"));
        assert_eq!(row["adds"].as_bool(), Some(true));
        assert!(row.get("rides").is_none());
        close(row["lift"]["farm"].as_float().unwrap(), line.lift["farm"]);
        close(row["buys"]["machinery"].as_float().unwrap(), line.buys["machinery"]);
    }
    assert_eq!((old.lift["farm"], old.buys["machinery"]), (0.0, 0.0));
    close(new.buys["machinery"], bill.units_ha() * b.wheat_ha);
    let hands_only = (a.labour_h / b.labour_h).powf(1.0 - 0.4032);
    assert!(1.0 + new.lift["farm"] < hands_only);
    // 0.0419 before the year's work beyond the field joined the wheat rows (living::WHEAT_YEAR_H_T), 0.202 at 1850's hours; the
    // reaper and thresher save most of it, the flail's work and the carting (living::year_h_t)
    close(new.lift["farm"], 0.24927436111735757);
}

#[test]
fn the_comparison_refuses_a_mismatched_bill_or_an_impossible_share() {
    let mx = matter();
    let mut field = staple::field(mx, &names(), &rows(), CONTENT).unwrap();
    let mut bill = service::bill(mx, &field, &compile::read_game(CONTENT).unwrap()).unwrap();
    for a in [f64::NAN, 0.0, 1.0, -0.5, 1.2] {
        assert!(crops::trial::pair(&field, &bill, a).is_err());
    }
    bill.gross_kg_ha *= 2.0;
    assert!(crops::trial::pair(&field, &bill, 0.4).is_err());
    bill.gross_kg_ha *= 0.5;
    field.method[1].idea = None;
    assert!(crops::trial::pair(&field, &bill, 0.4).is_err());
}
