//! The limestone trade can end at crushed stone or go on to the compound
//! bought by glasshouses and soda works. Both offers are optional.

use isostate_matter::compile::{self, Arm, Matter};
use isostate_matter::menu::Kind;
use std::sync::OnceLock;

fn matter() -> &'static Matter {
    static M: OnceLock<Matter> = OnceLock::new();
    M.get_or_init(Matter::new)
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} instead of {b}");
}

#[test]
fn the_crusher_takes_the_grade_the_quarry_supplies() {
    let mx = matter();
    let d = &mx.e.d;
    let hand = compile::read_hand(&hand_file("")).unwrap();
    let trade = hand.trade.iter().find(|t| t.good == "crushed_limestone").unwrap();
    let mine = &mx.m().rows[mx.row(&hand.sector["quarry"].row).unwrap()];
    let crush = &mx.m().rows[mx.row(&trade.row).unwrap()];
    let Kind::Ore(i) = mx.m().goods[mine.main].kind else { panic!("the quarry must supply ore") };
    let j = crush.ins.iter().find_map(|&(g, _)| match mx.m().goods[g].kind {
        Kind::Ore(j) => Some(j),
        _ => None,
    }).unwrap();
    let (quarry, crusher) = (&d.ores[i], &d.ores[j]);
    assert_eq!(quarry.name, "limestone ore, typical");
    assert_eq!(crusher.name, "limestone ore, rich");
    assert_eq!(quarry.minerals, crusher.minerals);
    assert_eq!(quarry.depth_m, crusher.depth_m);
    for (mineral, share) in [("calcite", 0.9), ("dolomite", 0.06), ("quartz", 0.04)] {
        let (_, fraction) = quarry.minerals.iter().find(|(i, _)| d.mins.list[*i].name == mineral).unwrap();
        close(*fraction, share);
    }
    let calcite = mx.good("min:calcite").unwrap();
    for grade in ["rich", "typical"] {
        let row = mx.row(&format!("hand-sorting of crushed limestone ore, {grade}")).unwrap();
        close(mx.m().rows[row].out_of(calcite), 0.45);
    }
}

fn hand_file(fold: &str) -> String {
    [
        fold,
        include_str!("../data/hand.toml"),
        include_str!("../data/trades/coke.toml"),
        include_str!("../data/trades/firebrick.toml"),
        include_str!("../data/trades/crushed_limestone.toml"),
        include_str!("../data/trades/calcium_carbonate.toml"),
    ]
    .join("\n")
}

fn world(fold: &str) -> compile::Written {
    let content = include_str!("../../../data/content.toml");
    let tasks = include_str!("../../../data/tasks.toml");
    compile::compile(matter(), content, tasks, &hand_file(fold), &Arm::default(), "trial").unwrap()
}

#[test]
fn selling_both_stages_preserves_the_stone_work_and_plant_of_every_buyer() {
    let old = world(r#"fold_good = ["crushed_limestone", "calcium_carbonate"]"#);
    let new = world("");
    let crusher = new.cards.iter().find(|c| c.method == "limestone_crusher").unwrap();
    let works = new.cards.iter().find(|c| c.method == "carbonate_works").unwrap();
    let mx = matter();
    let crushed = mx.key(mx.m().rows[mx.row(&crusher.row).unwrap()].main);
    let stone = compile::read_game(include_str!("../../../data/content.toml")).unwrap().unit_kg("stone").unwrap();
    close(crusher.per_unit, stone);
    close(works.per_unit, stone);
    assert_eq!(crusher.acc.inputs.len(), 1);
    assert_eq!(works.acc.inputs.len(), 1);
    close(crusher.acc.inputs["stone"], 1.0);
    let per_load = 1.0 / (0.45 * 0.98);
    close(works.acc.inputs["crushed_limestone"], per_load);
    for c in [crusher, works] {
        assert!(c.acc.dropped.is_empty());
        assert!(!c.capital.as_ref().unwrap().is_empty());
        assert!(c.acc.labour_h() > 0.0);
    }

    let mut crusher_buyers = Vec::new();
    let mut carbonate_buyers = Vec::new();
    assert_eq!(old.cards.len(), new.cards.len());
    for (a, b) in old.cards.iter().zip(&new.cards) {
        assert_eq!(a.method, b.method);
        assert_eq!(a.capital, b.capital, "{}", b.method);
        let x = b.acc.inputs.get("crushed_limestone").copied().unwrap_or_default();
        let y = b.acc.inputs.get("calcium_carbonate").copied().unwrap_or_default();
        if x > 0.0 {
            crusher_buyers.push(b.method.as_str());
        }
        if y > 0.0 {
            carbonate_buyers.push(b.method.as_str());
        }
        // The compound's own order for crushed stone must be counted
        // exactly once. Rebuild the old card before size and skill.
        let loads = x + per_load * y;
        let folded = |key: &str| a.acc.folds.get(key).map_or(0.0, |(_, q)| q * a.share);
        close(loads * stone, folded(&crushed));
        close(y * stone, folded("cp:Carbonate:Ca"));
        // All three goods weigh the same. A buyer's size and skill
        // multiply each by the same factor on the written card.
        let used = |good: &str| b.inputs.get(good).copied().unwrap_or_default();
        let before = a.inputs.get("stone").copied().unwrap_or_default();
        close(before, used("stone") + used("crushed_limestone") + per_load * used("calcium_carbonate"));
        assert!(!b.acc.folds.contains_key(&crushed));
        assert!(!b.acc.folds.contains_key("cp:Carbonate:Ca"));
        let mut inputs = b.acc.inputs.clone();
        inputs.remove("crushed_limestone");
        inputs.remove("calcium_carbonate");
        if loads > 0.0 {
            *inputs.entry("stone".into()).or_default() += loads;
        }
        assert_eq!(a.acc.inputs.len(), inputs.len());
        for (g, &q) in &a.acc.inputs {
            close(q, inputs[g]);
        }
        close(a.acc.heat, b.acc.heat + loads * crusher.acc.heat + y * works.acc.heat);
        for k in 0..5 {
            close(a.acc.hours[k], b.acc.hours[k] + loads * crusher.acc.hours[k] + y * works.acc.hours[k]);
        }
    }
    assert_eq!(crusher_buyers, ["charcoal_furnace", "coke_furnace", "lime_kiln", "cement_works", "hot_blast", "carbonate_works"]);
    assert_eq!(carbonate_buyers, ["alkali_works", "ammonia_soda", "glasshouse", "sheet_glass", "tank_furnace"]);
}
