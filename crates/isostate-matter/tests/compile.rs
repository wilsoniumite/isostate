//! The compile (src/compile.rs, docs/worlds/matter.md at v0.6.0): the same bytes twice, every row the hand file names
//! in matter's menu, every method at work in one kind of the world's tasks file, mass kept at the card.

use std::path::PathBuf;
use std::sync::OnceLock;

use isostate_matter::compile::{self, Arm, Matter, Prices};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn read(p: PathBuf) -> String {
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn matter() -> &'static Matter {
    static M: OnceLock<Matter> = OnceLock::new();
    M.get_or_init(Matter::new)
}

struct Texts {
    content: String,
    tasks: String,
    hand: String,
    commit: String,
}

fn texts() -> &'static Texts {
    static T: OnceLock<Texts> = OnceLock::new();
    T.get_or_init(|| Texts {
        content: read(root().join("data").join("content.toml")),
        tasks: read(root().join("data").join("tasks.toml")),
        hand: read(root().join("crates").join("isostate-matter").join("data").join("hand.toml")),
        commit: compile::tasks_commit(&root()),
    })
}

fn world(arm: &Arm) -> compile::Written {
    let t = texts();
    compile::compile(matter(), &t.content, &t.tasks, &t.hand, arm, &t.commit).unwrap()
}

#[test]
fn the_compile_gives_the_same_bytes_twice() {
    let a = world(&Arm::default());
    let b = world(&Arm::default());
    assert_eq!(a.files, b.files);
    assert_eq!(a.gap, b.gap);
}

const COKE: &str = include_str!("../data/trades/coke.toml");
const FIREBRICK: &str = include_str!("../data/trades/firebrick.toml");
const BARS: &str = include_str!("../data/trades/bar_iron.toml");
const SHAFT: &str = include_str!("../data/plant_trials/clay_shaft.toml");
const RENEWED: &str = include_str!("../data/plant_trials/renewed_shaft.toml");
const CLAMP: &str = include_str!("../data/plant_trials/brick_clamp.toml");

fn with_trades(extra: &str) -> Result<compile::Written, String> {
    let t = texts();
    compile::compile(matter(), &t.content, &t.tasks, &format!("{}\n{extra}", t.hand), &Arm::default(), &t.commit)
}

#[test]
fn a_plant_bill_prices_the_yard_in_loads_per_month_of_capacity() {
    let irons = format!("{COKE}\n{FIREBRICK}\n{BARS}");
    let old = with_trades(&irons).unwrap();
    let new = with_trades(&format!("{irons}\n{SHAFT}\n{CLAMP}")).unwrap();
    let file = |w: &compile::Written| compile::read_game(&w.files.iter().find(|(k, _)| k == "content.toml").unwrap().1).unwrap();
    let (a, b) = (file(&old), file(&new));
    assert_eq!(a.methods.len(), b.methods.len());
    // The clay shaft with its bellows and shelter (clay_shaft.toml) buys nothing a region without iron lacks,
    // where the ordinary bill is a share of a puddling works of iron and machines. At 260 kg a year it costs more
    // a load of capacity than that large works' share (until 20 December 2026 its iron was dearer by less than a
    // tenth, 0.1117 to 0.1214 on 18 December; since the bloomery's hours were read from Cleere's smelt the finery
    // sets bar iron's price, and the bill moves the bloomery's own plant alone).
    let plant = |f: &compile::Game| -> f64 {
        let m = f.methods.iter().find(|m| m.name == "bloomery").unwrap();
        m.capital.iter().map(|(k, a)| a * f.good(k).unwrap().price).sum()
    };
    let (va, vb) = (plant(&a), plant(&b));
    assert!(vb > va, "{va} {vb}");
    let (pa, pb) = (a.good("bar_iron").unwrap().price, b.good("bar_iron").unwrap().price);
    assert!(pb >= pa && pb < 1.1 * pa, "{pa} {pb}");
    let shaft_plant = &b.methods.iter().find(|m| m.name == "bloomery").unwrap().capital;
    assert!(shaft_plant.keys().all(|k| ["clay", "lumber", "timber"].contains(&k.as_str())), "{shaft_plant:?}");
    assert!(a.methods.iter().find(|m| m.name == "bloomery").unwrap().capital.keys().any(|k| ["iron", "bar_iron", "machinery"].contains(&k.as_str())));
    assert!(b.good("bricks").unwrap().price < a.good("bricks").unwrap().price);
    for (before, after) in old.cards.iter().zip(&new.cards) {
        assert_eq!((&before.method, &before.output, &before.inputs, before.heat, before.labor),
            (&after.method, &after.output, &after.inputs, after.heat, after.labor));
        if !matches!(after.method.as_str(), "bloomery" | "brickworks") {
            assert_eq!(before.capital, after.capital);
        }
    }
    let shaft = [("clay", 70.0, 36.3), ("lumber", 20.0, 21.8), ("timber", 300.0, 29.0)];
    let clamp = [("timber", 18000.0, 29.0)];
    for (works, materials, output, annual) in [("bloomery", &shaft[..], 18.1, 260.0), ("brickworks", &clamp[..], 29.0, 4380954.0)] {
        let c = new.cards.iter().find(|c| c.method == works).unwrap();
        let bill = c.capital.as_ref().unwrap();
        // the materials alone: the hours of erecting them are left out, as every bill's are
        assert_eq!(bill.len(), materials.len());
        assert!(c.bill.contains("estimated") && !c.bill_left.is_empty());
        let written = &b.methods.iter().find(|m| m.name == works).unwrap().capital;
        assert_eq!(written.len(), materials.len());
        for &(material, kg, unit) in materials {
            let expected = kg / unit * 12.0 * output / annual;
            assert!((bill[material] - expected).abs() < 1e-12, "{works} {material}");
            assert!((written[material] / expected - 1.0).abs() < 0.0005, "{works} {material}");
        }
    }
}

#[test]
fn the_first_cast_can_buy_its_stack_and_kilns_without_castings_or_machinery() {
    let stack = include_str!("../data/plant_trials/dry_stack.toml");
    let mill = include_str!("../data/plant_trials/stone_mill.toml");
    let kiln = include_str!("../data/plant_trials/field_kiln.toml");
    let start = format!("{COKE}\n{FIREBRICK}\n{BARS}\n{SHAFT}\n{CLAMP}");
    let old = with_trades(&start).unwrap();
    let new = with_trades(&format!("{start}\n{stack}\n{mill}\n{kiln}")).unwrap();
    let overlay = |w: &compile::Written| compile::read_game(&w.files.iter().find(|(k, _)| k == "content.toml").unwrap().1).unwrap();
    let (a, b) = (overlay(&old), overlay(&new));
    assert_eq!(a.methods.len(), b.methods.len());
    for (before, after) in old.cards.iter().zip(&new.cards) {
        assert_eq!((&before.method, &before.output, &before.inputs, before.heat, before.labor),
            (&after.method, &after.output, &after.inputs, after.heat, after.labor));
        if !matches!(after.method.as_str(), "charcoal_furnace" | "firebrick_kiln" | "lime_kiln") {
            assert_eq!(before.capital, after.capital);
        }
    }

    // Per monthly load of capacity. The stack still buys firebrick to
    // run, and the yard still needs ordinary brick and sawn timber.
    let stack_kg = [("bar_iron", 2862.0 + 2422.0, 18.1), ("stone", 339802.0 + 1019406.0, 39.9),
        ("bricks", 28000.0, 29.0), ("clay", 7000.0, 36.3), ("lumber", 6000.0, 21.8), ("timber", 10000.0, 29.0)];
    let mill_kg = [("bricks", 259228.0 + 36000.0 + 135453.0, 29.0), ("lumber", 20000.0, 21.8), ("stone", 2000.0, 39.9)];
    let kiln_kg = [("stone", 123000.0, 39.9), ("bar_iron", 1160.0, 18.1)];
    for (name, output, annual, materials) in [
        ("charcoal_furnace", 18.1, 690912.0, &stack_kg[..]),
        ("firebrick_kiln", 29.0, 4380954.0, &mill_kg[..]),
        ("lime_kiln", 27.2, 549000.0, &kiln_kg[..]),
    ] {
        let before = a.methods.iter().find(|m| m.name == name).unwrap();
        let after = b.methods.iter().find(|m| m.name == name).unwrap();
        // the trial plant is the least works a source names (least-sizes, 21 December 2026): for a row of the
        // game's own its year's make over twelve months, in loads, is K0 (with no trial the row kept today's); the
        // firebrick kiln is a trade, sized by its trade's own rule before and after
        if name == "firebrick_kiln" {
            assert_eq!(before.k0, after.k0);
        } else {
            assert_eq!(after.k0, compile::sig3(annual / (12.0 * output)), "{name}");
        }
        assert_eq!(after.capital.len(), materials.len());
        let card = new.cards.iter().find(|c| c.method == name).unwrap();
        let bill = card.capital.as_ref().unwrap();
        for &(material, kg, unit) in materials {
            let expected = kg / unit * 12.0 * output / annual;
            assert!((bill[material] - expected).abs() < 1e-12);
            assert!((after.capital[material] / expected - 1.0).abs() < 0.0005);
        }
    }
    let furnace = b.methods.iter().find(|m| m.name == "charcoal_furnace").unwrap();
    assert!(furnace.inputs["firebrick"] > 0.0);
}

#[test]
fn a_whole_stack_changes_only_the_first_size_on_its_own_bill() {
    let stack = include_str!("../data/plant_trials/dry_stack.toml");
    let extra = format!("{COKE}\n{FIREBRICK}\n{BARS}\n{stack}");
    let unchanged = with_trades(&extra).unwrap();
    let whole = with_trades(&format!("{extra}\nmin_capacity = 3181.125")).unwrap();
    let card = whole.cards.iter().find(|c| c.method == "charcoal_furnace").unwrap();
    assert_eq!(card.min_capacity, Some(3181.125));
    assert!(whole.cards.iter().all(|c| c.method == card.method || c.min_capacity.is_none()));
    let mut files = whole.files.clone();
    let text = &mut files.iter_mut().find(|(k, _)| k == "content.toml").unwrap().1;
    let g = compile::read_game(text).unwrap();
    let m = g.methods.iter().find(|m| m.name == "charcoal_furnace").unwrap();
    assert_eq!(m.min_capacity, 3181.125);
    assert_eq!(m.capital["bar_iron"], 0.09177);
    assert_eq!(text.matches("min_capacity = ").count(), 1);
    *text = text.replace("min_capacity = 3181.125\n", "");
    // Same stocks, tasks, input quantities, prices and K0.
    assert_eq!(unchanged.files, files);
}

#[test]
fn the_minimum_must_be_buildable_from_a_real_delivery() {
    let stack = include_str!("../data/plant_trials/dry_stack.toml");
    for size in ["-1.0", "0.0", "1e-9", "nan", "inf", "1e308"] {
        let extra = format!("{COKE}\n{FIREBRICK}\n{BARS}\n{stack}\nmin_capacity = {size}");
        let err = with_trades(&extra).err().unwrap();
        assert!(err.contains("plant_bill") && err.contains("min_capacity"), "{err}");
    }
}

#[test]
fn a_plant_bill_leaves_a_new_trades_least_size_alone() {
    // A synthetic change of bill. The new trade must already have an
    // ordinary plant with a minimum size. That plant still fixes K0.
    let bill = CLAMP.replace("brickworks", "firebrick_kiln")
        .replace("brick (fired clay) by mould and burn in a clamp or kiln", "fireclay brick (refractory) by fire kaolin and quartz");
    let kiln = |extra: &str| {
        let w = with_trades(&format!("{FIREBRICK}\n{extra}")).unwrap();
        let overlay = &w.files.iter().find(|(k, _)| k == "content.toml").unwrap().1;
        compile::read_game(overlay).unwrap().methods.into_iter().find(|m| m.name == "firebrick_kiln").unwrap()
    };
    let (a, b) = (kiln(""), kiln(&bill));
    assert!(a.k0 > 0.0);
    assert_eq!(a.k0, b.k0);
    assert_ne!(a.capital, b.capital);
    assert_eq!(b.capital["timber"], 0.0493);
}

#[test]
fn a_plant_bill_needs_a_matching_method_and_positive_masses() {
    for bad in [
        format!("{SHAFT}\n{SHAFT}"),
        SHAFT.replace("method = \"bloomery\"", "method = \"missing\""),
        SHAFT.replace("wrought iron by bloomery", "wrought iron by finery"),
        SHAFT.replace("260.0", "0.0"),
        SHAFT.replace("{ clay = 70.0, lumber = 20.0, timber = 300.0 }", "{}"),
        SHAFT.replace("clay = 70.0", "unknown = 70.0"),
        SHAFT.replace("clay = 70.0", "clay = nan"),
        SHAFT.replace("clay = 70.0", "clay = -1.0"),
    ] {
        let err = with_trades(&bad).err().unwrap();
        assert!(err.contains("plant_bill"), "{err}");
    }
}

#[test]
fn the_bloomery_renews_clay_per_bar_without_buying_a_larger_furnace() {
    let t = texts();
    let trials = format!("{COKE}\n{FIREBRICK}\n{BARS}");
    let build = |b: &str| {
        let h = format!("fixed_inputs = [\"bloomery\"]\n{}\n{trials}\n{b}", t.hand);
        compile::compile(matter(), &t.content, &t.tasks, &h, &Arm::default(), &t.commit).unwrap()
    };
    let before = build(SHAFT);
    let after = build(RENEWED);
    let c = before.cards.iter().find(|c| c.method == "bloomery").unwrap();
    let d = after.cards.iter().find(|c| c.method == "bloomery").unwrap();
    assert_eq!((&c.capital, c.heat, c.labor), (&d.capital, d.heat, d.labor));
    let mut expected = c.inputs.clone();
    expected.insert("clay".into(), 14.0 * 18.1 / 36.3);
    assert_eq!(d.inputs, expected);
    assert_eq!(d.inputs, d.acc.inputs);
    let file = |w: &compile::Written| compile::read_game(&w.files.iter().find(|(k, _)| k == "content.toml").unwrap().1).unwrap();
    let (a, b) = (file(&before), file(&after));
    let written = b.methods.iter().find(|m| m.name == "bloomery").unwrap();
    assert!(written.fixed_inputs);
    assert!((written.inputs["clay"] * 36.3 / 18.1 - 14.0).abs() < 0.002);
    // the clay renewed makes the bloomery's inputs dearer; bar iron's price is the finery's since 20 December 2026
    let inputs = |f: &compile::Game| -> f64 {
        let m = f.methods.iter().find(|m| m.name == "bloomery").unwrap();
        m.inputs.iter().map(|(k, a)| a * f.good(k).unwrap().price).sum()
    };
    assert!(inputs(&b) > inputs(&a));
    assert!(b.good("bar_iron").unwrap().price >= a.good("bar_iron").unwrap().price);
    // Material already in the recipe is added to, not overwritten.
    let mixed = build(&RENEWED.replace("clay =", "stone ="));
    let e = mixed.cards.iter().find(|c| c.method == "bloomery").unwrap();
    let unit = compile::read_game(&t.content).unwrap().unit_kg("stone").unwrap();
    assert!(((e.inputs["stone"] - c.inputs["stone"]) * unit / 18.1 - 14.0).abs() < 1e-10);
}

#[test]
fn only_fixed_recipes_may_renew_a_real_part_of_the_plant() {
    assert!(with_trades(RENEWED).err().unwrap().contains("renewal needs fixed_inputs"));
    let t = texts();
    for bad in [
        RENEWED.replace("clay = 14.0", "iron = 14.0"),
        RENEWED.replace("clay = 14.0", "clay = -1.0"),
        RENEWED.replace("clay = 14.0", "clay = 0.0"),
        RENEWED.replace("clay = 14.0", "clay = nan"),
        RENEWED.replace("clay = 14.0", "clay = 1e308"),
        RENEWED.replace("clay =", "iron ="),
    ] {
        let h = format!("fixed_inputs = [\"bloomery\"]\n{}\n{bad}", t.hand);
        let err = compile::compile(matter(), &t.content, &t.tasks, &h, &Arm::default(), &t.commit).err().unwrap();
        assert!(err.contains("plant_bill") && err.contains("renewal"), "{err}");
    }
}

#[test]
fn the_mill_replaces_hand_work_on_the_same_stone() {
    let t = texts();
    let rock = include_str!("../data/trades/crushed_limestone.toml");
    let manual = include_str!("../data/plant_trials/hand_breaking.toml");
    let stamps = include_str!("../data/trades/limestone_stamps.toml");
    let build = |b: &str, s: &str| {
        let h = format!("fixed_inputs = [\"limestone_crusher\", \"limestone_stamps\"]\n{}\n{rock}\n{b}\n{s}", t.hand);
        compile::compile(matter(), &t.content, &t.tasks, &h, &Arm::default(), &t.commit)
    };
    let w = build(manual, stamps).unwrap();
    let file: toml::Value = toml::from_str(&w.files.iter().find(|(k, _)| k == "content.toml").unwrap().1).unwrap();
    let method = |n: &str| file["method"].as_array().unwrap().iter().find(|m| m["name"].as_str() == Some(n)).unwrap();
    let a = method("limestone_crusher");
    let b = method("limestone_stamps");
    assert_eq!(a["known"].as_bool(), Some(true));
    assert_eq!(b["known"].as_bool(), Some(false));
    assert_eq!(b["needs"][0].as_str(), Some("limestone_crusher"));
    assert_eq!(b["discover"]["crushed_limestone"].as_float(), Some(136440.0));
    assert_eq!(b["output"], a["output"]);
    assert_eq!(b["K0"], a["K0"]);
    assert_eq!(b["inputs"]["stone"], a["inputs"]["stone"]);
    assert!(a["labor"].as_float().unwrap() > b["labor"].as_float().unwrap());
    assert!(b["capital"]["iron"].as_float().unwrap() > 0.0);
    // the breakers' tools, and the timber and lumber of their lean-to, riddles and barrow (hand_breaking.toml)
    assert_eq!(a["capital"].as_table().unwrap().len(), 3);
    assert!(w.cards.iter().find(|c| c.method == "limestone_stamps").unwrap().acc.folds.contains_key("work"));
    assert!(build("", stamps).is_err());
    for bad in [
        stamps.replace("needs = [\"limestone_crusher\"]", "needs = []"),
        stamps.replace("loads = 136440.0", ""),
        stamps.replace("136440.0", "nan"),
        stamps.replace("136440.0", "-1.0"),
        format!("{stamps}\nexperience = 1.0"),
        format!("{stamps}\n{}", stamps.replace("limestone_stamps", "second_mill")),
    ] {
        assert!(build(manual, &bad).is_err(), "{bad}");
    }
}

#[test]
fn the_breaker_has_two_hammers_and_no_drive() {
    let t = texts();
    let rock = include_str!("../data/trades/crushed_limestone.toml");
    let manual = include_str!("../data/plant_trials/hand_breaking.toml");
    let build = |b: &str| {
        let h = format!("fixed_inputs = [\"limestone_crusher\"]\n{}\n{rock}\n{b}", t.hand);
        compile::compile(matter(), &t.content, &t.tasks, &h, &Arm::default(), &t.commit)
    };
    let before = build("").unwrap();
    let after = build(manual).unwrap();
    let c = before.cards.iter().find(|c| c.method == "limestone_crusher").unwrap();
    let d = after.cards.iter().find(|c| c.method == "limestone_crusher").unwrap();
    assert_eq!(d.inputs, c.inputs);
    assert_eq!(d.inputs.len(), 1);
    assert!((d.inputs["stone"] - 1.0).abs() < 1e-12);
    assert!(c.acc.folds.contains_key("work"));
    assert!(d.acc.folds.is_empty() && d.acc.dropped.is_empty());
    assert_eq!(d.heat, 0.0);
    assert_eq!(d.acc.hours, d.acc.est);
    assert_eq!(d.acc.hours, d.own);
    assert_eq!(&d.own[1..], &[0.0; 4]);
    assert!((d.own[0] - 17.6155 * 39.9 / 1000.0).abs() < 1e-12);
    let kg = compile::read_game(&t.content).unwrap().unit_kg("tools").unwrap();
    let kit = d.capital.as_ref().unwrap();
    assert_eq!(kit.len(), 3);
    assert!(kit["timber"] > 0.0 && kit["lumber"] > 0.0);
    assert!((kit["tools"] * kg * 170305.0 / (12.0 * 39.9) - 2.722).abs() < 1e-10);
    let written = |w: &compile::Written| compile::read_game(&w.files.iter().find(|(k, _)| k == "content.toml").unwrap().1).unwrap();
    let (a, b) = (written(&before), written(&after));
    let size = |g: &compile::Game| g.methods.iter().find(|m| m.name == "limestone_crusher").unwrap().k0;
    assert_eq!(size(&a), size(&b));
    assert!(b.good("crushed_limestone").unwrap().price > a.good("crushed_limestone").unwrap().price);
    let invalid = with_trades(&format!("{rock}\n{manual}")).err().unwrap();
    assert!(invalid.contains("fixed_inputs"), "{invalid}");
    for bad in ["0.0", "nan", "-5.0", "inf"] {
        let err = build(&manual.replace("17.6155", bad)).err().unwrap();
        assert!(err.contains("hand breaking"), "{err}");
    }
    let wrong = build(&format!("{SHAFT}\nhand_breaking_h_t = 3.0")).err().unwrap();
    assert!(wrong.contains("hand breaking"), "{wrong}");
}

#[test]
fn a_fixed_soda_works_buys_the_whole_carbonate_bill() {
    let t = texts();
    let rock = include_str!("../data/trades/crushed_limestone.toml");
    let chalk = include_str!("../data/trades/calcium_carbonate.toml");
    let extra = format!("{rock}\n{chalk}");
    let ordinary = with_trades(&extra).unwrap();
    let hand = format!("fixed_inputs = [\"ammonia_soda\", \"carbonate_works\"]\n{}\n{extra}", t.hand);
    let w = compile::compile(matter(), &t.content, &t.tasks, &hand, &Arm::default(), &t.commit).unwrap();
    let overlay = &w.files.iter().find(|(k, _)| k == "content.toml").unwrap().1;
    let read = compile::read_game(overlay).unwrap();
    for (a, b) in ordinary.cards.iter().zip(&w.cards) {
        assert_eq!(a.method, b.method);
        assert_eq!((a.heat, a.labor, &a.capital), (b.heat, b.labor, &b.capital));
        assert!(!a.fixed_inputs);
        let fixed = matches!(b.method.as_str(), "ammonia_soda" | "carbonate_works");
        assert_eq!(b.fixed_inputs, fixed);
        assert_eq!(read.methods.iter().find(|m| m.name == b.method).unwrap().fixed_inputs, fixed);
        if fixed {
            assert_ne!(a.inputs, b.inputs);
            assert_eq!(b.inputs, b.acc.inputs);
        } else {
            assert_eq!(a.inputs, b.inputs);
        }
    }
    let soda = w.cards.iter().find(|c| c.method == "ammonia_soda").unwrap();
    assert!((soda.inputs["calcium_carbonate"] * 39.9 - 15.3923).abs() < 0.0001);
}

#[test]
fn fixing_an_input_needs_one_compiled_physical_bill() {
    let t = texts();
    for names in [r#""no_method""#, r#""smithy", "smithy""#, r#""steel_rolling""#, r#""coal_power_station""#, r#""gasworks""#] {
        let hand = format!("fixed_inputs = [{names}]\n{}", t.hand);
        let e = compile::compile(matter(), &t.content, &t.tasks, &hand, &Arm::default(), &t.commit).err().unwrap();
        assert!(e.contains("fixed_inputs"), "{e}");
    }
}

#[test]
fn a_furnace_can_buy_coke_and_its_lining_separately() {
    let t = texts();
    let both = format!("{COKE}\n{FIREBRICK}");
    let control = compile::compile(matter(), &t.content, &t.tasks, &format!("fold_good = [\"firebrick\"]\n{}\n{both}", t.hand), &Arm::default(), &t.commit).unwrap();
    let traded = with_trades(&both).unwrap();
    let kiln = traded.cards.iter().find(|c| c.method == "firebrick_kiln").unwrap();
    assert!(!kiln.inputs.contains_key("firebrick"));
    assert!(kiln.inputs["clay"] > 0.0 && kiln.heat > 0.0);
    let mut buyers = Vec::new();
    let mut builders = Vec::new();
    let close = |a: f64, b: f64| assert!((a - b).abs() < 1e-9, "{a} instead of {b}");
    for (a, b) in control.cards.iter().zip(&traded.cards) {
        assert_eq!(a.method, b.method);
        assert_eq!(a.inputs.get("coke"), b.inputs.get("coke"));
        if matches!(b.method.as_str(), "coke_furnace" | "hot_blast") {
            assert!(b.inputs["coke"] > 0.0);
        }
        // A lining also goes into the plant of two trades. The plant
        // bill used to charge only the clay and stone behind the brick.
        if a.capital != b.capital {
            builders.push(a.method.as_str());
            let (before, after) = (a.capital.as_ref().unwrap(), b.capital.as_ref().unwrap());
            let brick = after["firebrick"];
            for g in before.keys().chain(kiln.acc.inputs.keys()) {
                let used = |m: &std::collections::BTreeMap<String, f64>| m.get(g).copied().unwrap_or_default();
                close(used(before), used(after) + brick * used(&kiln.acc.inputs));
            }
        }
        let Some(&n) = b.acc.inputs.get("firebrick") else {
            assert_eq!(a.acc.inputs, b.acc.inputs);
            continue;
        };
        buyers.push(a.method.as_str());
        close(n * kiln.per_unit, a.acc.folds["mat:fireclay_brick"].1);
        assert!(!b.acc.folds.contains_key("mat:fireclay_brick"));
        for g in a.acc.inputs.keys().chain(kiln.acc.inputs.keys()) {
            let amount = |c: &compile::Card| c.acc.inputs.get(g).copied().unwrap_or_default();
            close(amount(a), amount(b) + n * amount(kiln));
        }
        close(a.acc.heat, b.acc.heat + n * kiln.acc.heat);
        for k in 0..5 {
            close(a.acc.hours[k], b.acc.hours[k] + n * kiln.acc.hours[k]);
        }
    }
    assert_eq!(buyers, ["charcoal_furnace", "coke_furnace", "crucible_steel", "bessemer", "hot_blast"]);
    assert_eq!(builders, ["gasworks", "coke_oven"]);
}

#[test]
fn smiths_take_wrought_iron_and_the_converter_still_takes_pig() {
    let old = world(&Arm::default());
    let new = with_trades(BARS).unwrap();
    let card = |name: &str| new.cards.iter().find(|c| c.method == name).unwrap();
    let finery = card("finery");
    let bloomery = card("bloomery");
    assert_eq!(finery.output, "bar_iron");
    assert_eq!(bloomery.output, "bar_iron");
    assert!(finery.acc.inputs["iron"] > 1.0);
    assert!(!bloomery.inputs.contains_key("iron"));
    assert!(bloomery.inputs["iron_ore"] > 0.0);
    for maker in ["charcoal_furnace", "coke_furnace", "hot_blast"] {
        assert_eq!(card(maker).output, "iron");
    }
    for maker in ["smithy", "crucible_steel"] {
        let before = old.cards.iter().find(|c| c.method == maker).unwrap();
        let after = card(maker);
        assert_eq!(before.acc.inputs["iron"], after.acc.inputs["bar_iron"]);
        assert!(!after.acc.inputs.contains_key("iron"));
    }
    for maker in ["bessemer", "forge_rails", "rolling_mill"] {
        assert!(card(maker).inputs["iron"] > 0.0);
        assert!(!card(maker).inputs.contains_key("bar_iron"));
    }
    let overlay: toml::Value = toml::from_str(&new.files.iter().find(|(k, _)| k == "content.toml").unwrap().1).unwrap();
    let lines = overlay["method"].as_array().unwrap();
    let outputs: Vec<_> = lines.iter().filter(|m| m.get("output").and_then(|v| v.as_str()) == Some("bar_iron"))
        .map(|m| m["name"].as_str().unwrap()).collect();
    assert_eq!(outputs, ["bloomery", "finery"]);
}

#[test]
fn separating_the_two_irons_conserves_both_the_materials_and_the_plant() {
    let old = with_trades(&format!("{COKE}\n{FIREBRICK}")).unwrap();
    let new = with_trades(&format!("{COKE}\n{FIREBRICK}\n{BARS}")).unwrap();
    let reunite = |bill: &std::collections::BTreeMap<String, f64>| {
        let mut bill = bill.clone();
        if let Some(bars) = bill.remove("bar_iron") {
            *bill.entry("iron".into()).or_default() += bars;
        }
        bill
    };
    for (a, b) in old.cards.iter().zip(&new.cards) {
        assert_eq!(a.method, b.method);
        assert_eq!((a.heat, a.labor), (b.heat, b.labor));
        assert_eq!(a.capital.is_some(), b.capital.is_some());
        let plant = a.capital.as_ref().zip(b.capital.as_ref());
        for (before, after) in std::iter::once((&a.inputs, &b.inputs)).chain(plant) {
            let joined = reunite(after);
            assert!(before.keys().eq(joined.keys()), "{}", a.method);
            for (g, n) in before {
                assert!((n - joined[g]).abs() < 1e-10, "{}: {g}", a.method);
            }
        }
    }
}

#[test]
fn the_comparison_keeps_both_old_irons_under_one_name() {
    let t = texts();
    let old = with_trades(COKE).unwrap();
    let hand = format!("fold_good = [\"bar_iron\"]\n{}\n{COKE}\n{BARS}", t.hand);
    let control = compile::compile(matter(), &t.content, &t.tasks, &hand, &Arm::default(), &t.commit).unwrap();
    assert_eq!(control.cards.last().unwrap().method, "finery");
    for (a, b) in old.cards.iter().zip(&control.cards) {
        assert_eq!((&a.method, &a.output, &a.inputs, &a.capital), (&b.method, &b.output, &b.inputs, &b.capital));
        assert_eq!((a.heat, a.labor), (b.heat, b.labor));
    }
}

#[test]
fn separating_a_product_keeps_the_old_unit_and_the_principal_good() {
    for extra in [
        BARS.replace("kg = 18.1", "kg = 29"),
        BARS.replace("good = \"iron\"", "good = \"steel\""),
        BARS.replace("wrought iron by finery", "blast furnace 9 m, charcoal, cold blast"),
    ] {
        assert!(with_trades(&extra).is_err());
    }
}

#[test]
fn opening_dear_does_not_change_base_prices_or_quote_an_oven_out_of_reach() {
    let t = texts();
    let ordinary = with_trades(COKE).unwrap();
    let hand = format!("open_dear = true\n{}\n{COKE}", t.hand);
    let dear = compile::compile(matter(), &t.content, &t.tasks, &hand, &Arm::default(), &t.commit).unwrap();
    let overlay = |w: &compile::Written| -> toml::Value {
        toml::from_str(&w.files.iter().find(|(k, _)| k == "content.toml").unwrap().1).unwrap()
    };
    let mut actual = overlay(&dear);
    let mut changed = Vec::new();
    for g in actual["meta"]["goods"].as_array_mut().unwrap() {
        if let Some(flag) = g.as_table_mut().unwrap().remove("opens_dear") {
            assert_eq!(flag.as_bool(), Some(true));
            changed.push(g["name"].as_str().unwrap().to_string());
        }
    }
    assert_eq!(changed, ["steel", "gas"]);
    assert_eq!(overlay(&ordinary), actual);
}

#[test]
fn a_comparison_must_only_name_new_goods_and_each_just_once() {
    let t = texts();
    for key in ["[\"coal\"]", "[\"coke\", \"coke\"]", "[\"coke\"]\nkeep_folded = true"] {
        let hand = format!("fold_good = {key}\n{}\n{COKE}", t.hand);
        let error = compile::compile(matter(), &t.content, &t.tasks, &hand, &Arm::default(), &t.commit).err().unwrap();
        assert!(error.contains("fold_good"), "{error}");
    }
}

#[test]
fn the_oven_and_the_furnace_together_still_need_the_same_coal_heat_and_work() {
    let old = world(&Arm::default());
    let new = with_trades(COKE).unwrap();
    let oven = new.cards.iter().find(|c| c.method == "coke_oven").unwrap();
    let close = |a: f64, b: f64| assert!((a - b).abs() < 1e-9, "{a} instead of {b}");
    assert!(oven.capital.as_ref().unwrap()["bricks"] > 0.0);
    for a in &old.cards {
        let b = new.cards.iter().find(|c| c.method == a.method).unwrap();
        if !matches!(a.method.as_str(), "coke_furnace" | "hot_blast") {
            assert_eq!(a.inputs, b.inputs, "{}", a.method);
            assert_eq!((a.heat, a.labor, &a.capital), (b.heat, b.labor, &b.capital));
            continue;
        }
        let n = b.acc.inputs["coke"];
        close(n * oven.per_unit, a.acc.folds["nat:coke"].1);
        assert!(!b.acc.folds.contains_key("nat:coke"));
        assert!(!b.acc.inputs.contains_key("coal"));
        close(a.acc.inputs["coal"], n * oven.acc.inputs["coal"]);
        close(a.acc.heat, b.acc.heat + n * oven.acc.heat);
        for k in 0..5 {
            close(a.acc.hours[k], b.acc.hours[k] + n * oven.acc.hours[k]);
        }
    }
}

#[test]
fn the_comparison_offers_the_same_oven_but_keeps_both_furnace_bills() {
    let t = texts();
    let old = world(&Arm::default());
    let control = compile::compile(matter(), &t.content, &t.tasks, &format!("keep_folded = true\n{}\n{COKE}", t.hand), &Arm::default(), &t.commit).unwrap();
    let traded = with_trades(COKE).unwrap();
    assert_eq!(control.cards.len(), old.cards.len() + 1);
    for (a, b) in old.cards.iter().zip(&control.cards) {
        assert_eq!((&a.method, &a.inputs, a.labor, a.heat, &a.capital), (&b.method, &b.inputs, b.labor, b.heat, &b.capital));
    }
    let oven = |w: &compile::Written| -> toml::Value {
        let text = &w.files.iter().find(|(k, _)| k == "content.toml").unwrap().1;
        let file: toml::Value = toml::from_str(text).unwrap();
        file["method"].as_array().unwrap().last().unwrap().clone()
    };
    assert_eq!(oven(&control), oven(&traded));
    assert_eq!(oven(&control)["name"].as_str(), Some("coke_oven"));
}

const MULE: &str = include_str!("../data/trades/spinning_mule.toml");

#[test]
fn the_mule_joins_the_cloth_market_when_the_island_learns_it() {
    let extra = with_trades(MULE).unwrap();
    let file = |w: &compile::Written, name| -> toml::Value {
        toml::from_str(&w.files.iter().find(|(k, _)| k == name).unwrap().1).unwrap()
    };
    let before = file(&world(&Arm::default()), "content.toml");
    let overlay = file(&extra, "content.toml");
    assert_eq!(overlay["meta"]["goods"], before["meta"]["goods"]);
    let methods = overlay["method"].as_array().unwrap();
    assert_eq!(&methods[..methods.len() - 1], before["method"].as_array().unwrap());
    let m = methods.last().unwrap();
    assert_eq!(m["name"].as_str(), Some("spinning_mule"));
    assert_eq!(m["output"].as_str(), Some("cloth"));
    assert_eq!(m["known"].as_bool(), Some(false));
    assert_eq!(m["discover"]["cloth"].as_str(), Some("x40"));
    assert!(m.get("found_after").is_none() && m.get("target").is_none());
    assert!(m["capital"]["machinery"].as_float().unwrap() > 0.0);
    let card = |name| extra.cards.iter().find(|c| c.method == name).unwrap();
    let c = card("spinning_mule");
    assert_eq!(c.year, 1780);
    assert!(card("hand_loom").acc.labour_h() > c.acc.labour_h());
    assert!(c.acc.labour_h() > card("textile_mill").acc.labour_h());
    // The bill is in square metres per year. The card is in loads per month.
    assert!((m["K0"].as_float().unwrap() * 12.0 * c.per_unit - 483835.0).abs() <= 0.5 * 12.0 * c.per_unit);
    let tasks = file(&extra, "tasks.toml");
    assert_eq!(tasks["kind"].as_array().unwrap().iter().filter(|k| k["name"].as_str() == Some("spinning_mule")).count(), 1);
}

#[test]
fn a_spinning_mill_can_leave_the_weaving_to_hand_looms_at_the_same_capacity() {
    let spinning = include_str!("../data/plant_trials/spinning.toml");
    let old = with_trades(MULE).unwrap();
    let new = with_trades(&format!("{MULE}\n{spinning}")).unwrap();
    let content = |w: &compile::Written| -> toml::Value {
        toml::from_str(&w.files.iter().find(|(k, _)| k == "content.toml").unwrap().1).unwrap()
    };
    let before = content(&old);
    let mut after = content(&new);
    let last = before["method"].as_array().unwrap().len() - 1;
    let a = &before["method"][last]["capital"];
    let b = &after["method"][last]["capital"];
    assert_eq!(before["method"][last]["name"].as_str(), Some("spinning_mule"));
    // The machinery in the ordinary bill wears out at one rate.
    // Keep 60 t of spinning frames and 20 t of gearing.
    let machines = a["machinery"].as_float().unwrap() * 80.0 / 148.0;
    let lumber = a["lumber"].as_float().unwrap() * (110000.0 + 1454.0 * 46.5) / 110000.0;
    assert!((b["machinery"].as_float().unwrap() - machines).abs() < 0.0005);
    assert!((b["lumber"].as_float().unwrap() - lumber).abs() < 0.0005);
    for k in ["machinery", "lumber"] {
        after["method"][last]["capital"][k] = a[k].clone();
    }
    // Including the mill's least size, the wool and labour, and every other method.
    assert_eq!(after, before);
}

#[test]
fn a_new_technique_can_wait_on_an_earlier_method_and_keep_its_ingredients() {
    let t = texts();
    let h = format!("fixed_inputs = [\"spinning_mule\"]\n{}\n{COKE}\n{MULE}\nneeds = [\"hand_loom\"]", t.hand);
    let w = compile::compile(matter(), &t.content, &t.tasks, &h, &Arm::default(), &t.commit).unwrap();
    let s = &w.files.iter().find(|(k, _)| k == "content.toml").unwrap().1;
    let overlay: toml::Value = toml::from_str(s).unwrap();
    let m = overlay["method"].as_array().unwrap().last().unwrap();
    assert_eq!(m["needs"][0].as_str(), Some("hand_loom"));
    assert_eq!(m["fixed_inputs"].as_bool(), Some(true));
    assert_eq!(m["inputs"]["wool"].as_float().unwrap(), 0.4991);
}

#[test]
fn only_distinct_later_processes_for_the_named_good_can_be_learned() {
    for h in [
        MULE.replace("spinning_mule", "textile_mill"),
        MULE.replace("spinning_mule", "steam_pumping"),
        MULE.replace("wool spun and woven by mule and hand loom", "wool spun and woven by hand"),
        MULE.replace("cloth\"", "iron\""),
        MULE.replace("40.0", "nan"),
        MULE.replace("40.0", "0.0"),
        format!("{MULE}\nneeds = [\"spinning_mule\"]"),
        format!("{MULE}\nneeds = [\"hand_loom\", \"hand_loom\"]"),
        format!("{MULE}\n{}", MULE.replace("spinning_mule", "second_mule")),
    ] {
        assert!(with_trades(&h).is_err(), "{h}");
    }
}

// A second fibre makes a market of its own. Use it as a fixture for
// the transition from a single composite household good to two trades.
const SECOND_CLOTH: &str = r##"
[[trade]]
good = "cotton_cloth"
label = "Cotton cloth"
color = "#cecfcc"
decay = 0.003
kg = 5.44
method = "cotton_mill"
works = "Cotton mill"
group = "textiles"
row = "cotton spun and woven by mule and power loom"
needs = ["textile_mill"]
fold = { "prod:dye" = "grow madder and woad for dye" }
wares = { value = 1.3, replaces = "chemicals" }
"##;

#[test]
fn the_first_method_for_a_new_market_can_be_learned() {
    let written = with_trades(SECOND_CLOTH).unwrap();
    let s = &written.files.iter().find(|(k, _)| k == "content.toml").unwrap().1;
    let overlay: toml::Value = toml::from_str(s).unwrap();
    let method = overlay["method"].as_array().unwrap().last().unwrap();
    assert_eq!(method["known"].as_bool(), Some(false));
    assert_eq!(method["needs"][0].as_str(), Some("textile_mill"));
    assert!(method.get("found_after").is_none());
    let good = overlay["meta"]["goods"].as_array().unwrap().last().unwrap();
    assert_eq!(good["begins"].as_str(), Some("cotton_mill"));
    assert!(good["price"].as_float().unwrap() > 0.0);
    let services = &overlay["services"]["props"];
    assert_eq!(services["chemicals"]["wares"].as_float(), Some(0.0));
    assert_eq!(services["cotton_cloth"]["wares"].as_float(), Some(1.3));
    let c = written.cards.last().unwrap();
    assert_eq!(c.acc.folds["prod:dye"].0, "grow madder and woad for dye");
}

#[test]
fn a_new_trade_cannot_rely_on_unknown_parents_or_an_unused_process() {
    for h in [
        SECOND_CLOTH.replace("textile_mill", "cotton_mill"),
        SECOND_CLOTH.replace("textile_mill", "missing"),
        SECOND_CLOTH.replace("needs = [\"textile_mill\"]", "needs = []"),
        SECOND_CLOTH.replace("prod:dye", "nat:grass"),
        SECOND_CLOTH.replace("chemicals", "wool"),
        SECOND_CLOTH.replace("1.3,", "-1.0,"),
        SECOND_CLOTH.replace("prod:dye", "nat:grass").replace("grow madder and woad for dye", "hay at 3 t a hectare by plough and sickle"),
    ] {
        assert!(with_trades(&h).is_err(), "{h}");
    }
}

#[test]
fn a_new_trade_has_its_own_price_plant_and_tasks() {
    let new = with_trades(COKE).unwrap();
    let file = |name| -> toml::Value {
        toml::from_str(&new.files.iter().find(|(k, _)| k == name).unwrap().1).unwrap()
    };
    let c = file("content.toml");
    let goods = c["meta"]["goods"].as_array().unwrap();
    let g = goods.iter().find(|g| g["name"].as_str() == Some("coke")).unwrap();
    assert_eq!(g["unit_t"].as_float(), Some(0.029));
    assert_eq!(g["begins"].as_str(), Some("coke_oven"));
    assert!(g["price"].as_float().unwrap() > 0.0);
    let oven = c["method"].as_array().unwrap().iter().find(|m| m["name"].as_str() == Some("coke_oven")).unwrap();
    assert_eq!(oven["output"].as_str(), Some("coke"));
    assert_eq!(oven["known"].as_bool(), Some(true));
    // The bill's capacity is annual and in kg. Allow for printing to four figures.
    assert!((oven["K0"].as_float().unwrap() * 12.0 * 29.0 - 403879.0).abs() < 174.0);
    let tasks = file("tasks.toml");
    assert_eq!(tasks["kind"].as_array().unwrap().iter().filter(|k| k["name"].as_str() == Some("coke_oven")).count(), 1);
    assert_eq!(new.files, with_trades(COKE).unwrap().files);
}

#[test]
fn a_second_name_for_an_existing_trade_or_a_joint_row_is_refused() {
    assert!(with_trades(&format!("{COKE}\n{COKE}")).err().unwrap().contains("duplicate"));
    assert!(with_trades(&COKE.replace("kg = 29.0", "kg = -1.0")).is_err());
    assert!(with_trades(&COKE.replace("bake coal to lump coke", "coke bituminous coal (dry and ash-free)"))
        .err().unwrap().contains("single-product"));
}

#[test]
fn tool_hours_follow_the_shop_and_the_metal_used_up() {
    let mx = matter();
    let game = compile::read_game(&texts().content).unwrap();
    let w = world(&Arm::default());
    // The survey (machines.toml, unit 261) reports a dozen six-pound mattocks.
    // The factory buys its power separately, so leave out the engineer's 1.3 minutes.
    let kg = 12.0 * 6.0 * 0.45359237;
    for (name, hours) in [("smithy", 132.0), ("edge_tool_works", 132.0), ("tool_factory", 7.0 + (9.9 - 1.3) / 60.0)] {
        let card = w.cards.iter().find(|c| c.method == name).unwrap();
        let r = mx.row(&card.row).unwrap();
        let row = &mx.hm.rows[r];
        let metal = mx.row_mass(r, row.main, 0).unwrap();
        let h = row.labour / row.out_of(row.main);
        assert!((h / metal - hours / kg).abs() < 0.00001, "{name}: {h} hours on {metal} kg");
        // The lifetime of the implement changes how many implement-years a unit contains.
        // It must not discount the metal or the work a second time.
        assert!((card.per_unit * metal - game.unit_kg("tools").unwrap()).abs() < 1e-9);
        if name == "tool_factory" {
            assert!(!mx.allowed_1750[r]);
            assert_eq!(card.acc.folds["work"].0, "compound engine");
            assert!(card.heat > 0.0);
        } else {
            assert!(!card.acc.folds.contains_key("work"));
        }
    }
}

#[test]
fn engines_also_drive_the_preparation_of_their_own_coal() {
    let mx = matter();
    let w = world(&Arm::default());
    let work = mx.good("work").unwrap();
    for name in ["tool_factory", "coal_power_station"] {
        let card = w.cards.iter().find(|c| c.method == name).unwrap();
        let gross = card.acc.folds["work"].1;
        let drive = &mx.hm.rows[mx.row(&card.row).unwrap()];
        let net = card.per_unit * drive.in_of(work) / drive.out_of(drive.main);
        let mut own = 0.0;
        for (key, (name, quantity)) in &card.acc.folds {
            let r = &mx.hm.rows[mx.row(name).unwrap()];
            let g = mx.good(key).unwrap();
            if g != work {
                own += quantity / (r.out_of(g) - r.in_of(g)) * r.in_of(work);
            }
        }
        assert!(own > 0.0 && (gross - own - net).abs() < 1e-10 * net, "{name}: {gross} - {own} for {net} MJ");
        assert!(!card.acc.dropped.keys().any(|k| k.starts_with("work ")));
    }
}

#[test]
fn a_fold_that_uses_up_its_whole_output_is_reported() {
    // Give the engine a heater that needs one MJ of work per MJ the engine can turn out.
    let mut mx = Matter::new();
    let work = mx.good("work").unwrap();
    let heat = mx.good("heat:200").unwrap();
    let engine = mx.row("compound engine").unwrap();
    let heater = mx.p.best[heat].unwrap();
    mx.hm.rows[engine].ins = vec![(heat, mx.hm.rows[heater].out_of(heat))];
    mx.hm.rows[heater].ins = vec![(work, mx.hm.rows[engine].out_of(work))];
    let map = compile::Map { of: Default::default(), fuel: Default::default() };
    let folder = compile::Folder {
        mx: &mx, map: &map, fold: [(work, engine), (heat, heater)].into(),
        count: Default::default(), depth: 24, year: 1850, best: &Default::default(), fold_inv: false, soil: Default::default(),
    };
    let mut acc = compile::Acc::default();
    folder.take(&mut acc, work, 1.0, false, 1);
    assert_eq!(acc.dropped["work (a loop: its fold takes as much as it gives)"], 1.0);
    assert_eq!(acc.folds["work"].1, 1.0);
}

#[test]
fn the_hand_pass_keeps_shaping_fitting_and_cutting() {
    let mx = matter();
    let mut seen = [false; 2];
    for (i, row) in mx.hm.rows.iter().enumerate() {
        let key = mx.key(row.main);
        let group = if key.starts_with("prod:machinery:") { 0 } else if key.starts_with("prod:machining:") { 1 } else { continue };
        let written = mx.e.m.rows[i].labour;
        assert!(written > 0.0 && (row.labour - written).abs() < 1e-10 * written, "{}", row.name);
        seen[group] = true;
    }
    assert_eq!(seen, [true, true]);
    // 0.64 kg cast, 0.30 forged at unit 391's hours per kg, then 0.06 h fitting.
    // The chips cost extra in their own row. Metal lost in the foundry needs no fitting.
    let i = mx.row("general: iron frame, forgings of wrought iron, bearings of brass (copper and 30% zinc)").unwrap();
    let row = &mx.hm.rows[i];
    let expected = (0.64 * 5.0 + 0.30 * 36.0) / (150.0 * 0.45359237) + 0.06;
    assert!((row.labour / row.out_of(row.main) - expected).abs() < 0.00001);
}

#[test]
fn paper_keeps_the_mills_hours_and_leather_keeps_the_pits() {
    let mx = matter();
    let kinds = isostate_matter::kinds::all();
    let vat = 8.0 * 12.0 / (111.1 * 0.45359237);
    let machine = 75_978.0 * 60.0 * 52.0 / (4_216_708.0 * 907.18474);
    for (name, h_kg) in [("paper from rags", vat), ("paper from linen rags", vat), ("paper from wood pulp", machine)] {
        let i = mx.row(name).unwrap();
        let row = &mx.hm.rows[i];
        let split = &mx.split[i];
        assert_eq!(kinds[split.kind.unwrap()].name, "papermaking");
        assert!(!isostate_matter::labour::through_rule(&kinds[split.kind.unwrap()]));
        let expected = h_kg * row.out_of(row.main);
        assert!((mx.e.m.rows[i].labour - expected).abs() < 1e-10, "{name}");
        assert!((row.labour - expected).abs() < 1e-10, "{name}");
        assert!((split.split.iter().sum::<f64>() - expected).abs() < 1e-10, "{name}");
        assert!(split.split[1] > 0.0 && split.split[3] > 0.0);
    }
    let i = mx.row("tan hides with bark").unwrap();
    let split = &mx.split[i];
    assert_eq!(kinds[split.kind.unwrap()].name, "tanning and paper");
    assert!((split.split[1] - 0.02 * 6205.0 / 2500.0).abs() < 1e-10);
}

#[test]
fn dressing_stone_takes_the_masons_hours_by_volume() {
    let mx = matter();
    let kinds = isostate_matter::kinds::all();
    let i = mx.row("mix stone masonry (dressed limestone in lime mortar)").unwrap();
    let split = &mx.split[i];
    assert_eq!(kinds[split.kind.unwrap()].name, "dressed stone");
    // McAlpine's face stone. Twelve hours for half a cubic yard cut or three laid.
    let hours = 12.0 * (1.0 / 0.50 + 1.0 / 3.0) / 0.9144_f64.powi(3) / 2400.0;
    for labour in [mx.e.m.rows[i].labour, mx.hm.rows[i].labour, split.split.iter().sum()] {
        assert!((labour / hours - 1.0).abs() < 0.0001);
    }
    for name in ["mix brickwork in lime mortar", "mix brickwork in cement mortar"] {
        let j = mx.row(name).unwrap();
        assert_eq!(kinds[mx.split[j].kind.unwrap()].name, "masonry and concrete");
        assert_eq!(mx.e.m.rows[j].labour, isostate_matter::rules::H_OP / 1000.0);
    }
}

#[test]
fn each_works_forms_its_own_material_once_and_keeps_its_kiln() {
    let mx = matter();
    let game = compile::read_game(&texts().content).unwrap();
    let hand = compile::read_hand(&texts().hand).unwrap();
    let (map, _) = compile::build_map(mx, &game, &hand).unwrap();
    let cache = std::cell::RefCell::default();
    assert_eq!(map.of[&mx.good("mat:fired_clay").unwrap()].0, "bricks");
    for k in ["mat:porcelain", "mat:glass", "mat:glass_potash"] {
        assert!(!map.of.contains_key(&mx.good(k).unwrap()), "{k} is still an industrial material");
    }
    let sheet = 1.0 / (0.709 * 58.64 * 0.45359237);
    for (name, rate) in [
        ("potbank", 2.0 * 3000.0 * 1.5125 / (22.0 * 907.185) - 0.0054),
        ("pottery_works", 23.0 * 72.0 * 1.709 / (4.5 * 1016.0) - 0.0054),
        ("glasshouse", 180.0 / 135.0),
        ("sheet_glass", sheet),
        ("tank_furnace", sheet),
    ] {
        let gm = game.methods.iter().find(|m| m.name == name).unwrap();
        let mut hm = hand.method[name].clone();
        let make = |h: &compile::HandMethod| compile::method_card(mx, &game, &hand, &map, &cache, gm, h);
        let c = make(&hm).unwrap();
        let end = mx.row(hm.finish.take().unwrap().as_str()).unwrap();
        let base = make(&hm).unwrap();
        let kg = game.unit_kg(&gm.output).unwrap();
        assert_eq!(c.per_unit, kg);
        assert!(!c.inputs.contains_key(&gm.output));
        assert!(!c.inputs.contains_key("bricks"));
        assert_eq!(c.capital, base.capital);
        let bill = c.capital.as_ref().unwrap();
        assert!(bill["bricks"] > 0.0 && !bill.contains_key("pottery"));
        // The two kilns, working floor and roof in plant.toml, per unit of monthly capacity.
        let kg_in_brick = bill["bricks"] * game.unit_kg("bricks").unwrap();
        let expected = kg * 12.0 * (259228.0 + 135453.0 + 36000.0) / 4380954.0;
        assert!((kg_in_brick - expected).abs() < 1e-10);
        let n = mx.hm.rows[end].out_of(mx.hm.rows[end].main);
        for h in [mx.e.m.rows[end].labour, mx.hm.rows[end].labour, mx.split[end].split.iter().sum()] {
            assert!((h / n - rate).abs() < 1e-10, "{name}");
        }
        for i in 0..5 {
            assert!((c.own[i] - base.own[i] - kg * mx.split[end].split[i] / n).abs() < 1e-10);
        }
        if gm.output == "pottery" {
            assert!((base.own.iter().sum::<f64>() / kg - 0.0054).abs() < 0.0001);
        }
        if name == "pottery_works" {
            assert!((c.heat - 2.0 * base.heat).abs() < 1e-10);
            let lining = |card: &compile::Card| card.acc.folds["prod:furnace:1200"].1;
            assert!((lining(&c) - lining(&base) - kg / 1000.0).abs() < 1e-10);
            assert_eq!(c.inputs["clay"], base.inputs["clay"]);
            assert!(c.inputs["stone"] > base.inputs["stone"]);
        } else {
            assert_eq!(c.inputs, base.inputs);
            assert_eq!(c.heat, base.heat);
            assert!((c.acc.labour_h() - base.acc.labour_h() - kg * rate).abs() < 1e-10);
        }
        hm.finish = Some("form porcelain tableware".into());
        assert!(make(&hm).unwrap_err().contains("must form"), "{name} cannot form porcelain");
    }
}

#[test]
fn a_year_at_table_pays_for_the_finished_ware_over_its_life() {
    let mx = matter();
    for (service, product, life) in [
        ("tableware", "earthenware", 1.0), ("tableware", "creamware", 1.0), ("tableware", "china", 3.0),
        ("tableware", "forest_glass", 1.0), ("tableware", "tumblers", 1.5), ("wares", "earthenware", 2.0),
    ] {
        let g = mx.good(&format!("prod:{product}")).unwrap();
        let s = mx.good(&format!("prod:{service}")).unwrap();
        let row = mx.hm.rows.iter().find(|r| r.main == s && r.in_of(g) > 0.0).unwrap();
        assert_eq!(row.ins.len(), 1);
        assert_eq!(row.in_of(g) * life, row.out_of(s));
        assert_eq!(row.hours(), 0.0);
        assert_eq!(mx.mass(g, 0), Some(1.0));
    }
    let sheet = mx.good("prod:sheet_glass").unwrap();
    for (name, h) in [
        ("form porcelain tableware", 168.75 * 3200.0 / 225_000.0 * 0.9 - 0.0054),
        ("blow and finish drinking glasses", 737.13 * 4.7 / (88_998.0 * 0.180)),
    ] {
        let r = mx.row(name).unwrap();
        for row in [&mx.e.m.rows[r], &mx.hm.rows[r]] {
            assert!((row.labour / row.out_of(row.main) - h).abs() < 1e-10);
        }
    }
    let env = mx.good("prod:envelope").unwrap();
    let melt = mx.good("mat:glass").unwrap();
    assert!(mx.hm.rows.iter().any(|r| r.main == env && r.in_of(sheet) > 0.0));
    assert!(!mx.hm.rows.iter().any(|r| r.main == env && r.in_of(melt) > 0.0));
}

#[test]
fn every_row_the_hand_file_names_is_in_the_menu_of_1750() {
    let mx = matter();
    let hand = compile::read_hand(&texts().hand).unwrap();
    let game = compile::read_game(&texts().content).unwrap();
    for m in &game.methods {
        let hm = hand.method.get(&m.name).unwrap_or_else(|| panic!("no [method.{}]", m.name));
        assert!(hm.row.is_some() != hm.keep.is_some(), "{}: row or keep", m.name);
        if let Some(r) = &hm.row {
            assert!(mx.row(r).is_some(), "{}: no row {r:?}", m.name);
        }
        for r in hm.fold.values() {
            assert!(mx.row(r).is_some(), "{}: no row {r:?} to fold", m.name);
        }
    }
    for s in &game.sectors {
        let hs = hand.sector.get(&s.name).unwrap_or_else(|| panic!("no [sector.{}]", s.name));
        let r = mx.row(&hs.row).unwrap_or_else(|| panic!("{}: no row {:?}", s.name, hs.row));
        assert!(mx.allowed_1750[r], "{}: its row is not known in 1750", s.name);
        assert!(hand.measured.contains_key(&s.name), "{}: not measured", s.name);
    }
    for g in &game.goods {
        assert!(hand.good.contains_key(&g.name), "no [good.{}]", g.name);
    }
}

#[test]
fn every_method_at_work_is_in_one_kind() {
    let w = world(&Arm::default());
    let tasks = &w.files.iter().find(|f| f.0 == "tasks.toml").unwrap().1;
    let v: toml::Value = toml::from_str(tasks).unwrap();
    let game = compile::read_game(&texts().content).unwrap();
    let mut named: Vec<String> = Vec::new();
    for k in v["kind"].as_array().unwrap() {
        let s: f64 = k["tasks"].as_array().unwrap().iter().map(|x| x.as_float().unwrap()).sum();
        assert!((s - 1.0).abs() < 1e-9, "{}: shares add to {s}", k["name"]);
        for m in k["methods"].as_array().unwrap() {
            named.push(m.as_str().unwrap().to_string());
        }
    }
    for m in &game.methods {
        assert_eq!(named.iter().filter(|n| **n == m.name).count(), 1, "{} is not in exactly one kind", m.name);
    }
}

/// Mass at the card: a compiled method's unit weighs no more than its inputs by over 2 per cent, unless its row
/// takes air or water; the cards that break it are the ones named here, each a finding of the compile's
/// (docs/worlds/matter.md at v0.6.0, "Mass"), so that a new one is seen.
#[test]
fn mass_is_kept_at_the_card_but_where_listed() {
    let w = world(&Arm::default());
    let broken: Vec<&str> = w.mass.iter().filter(|m| !m.3).map(|m| m.0.as_str()).collect();
    // the millwright's brass, leather and machining fold to no world good; the rag paper's rags fold to flax
    // grown on matter's farmland
    assert_eq!(broken, ["millwright", "paper_mill"], "{:?}", w.mass);
}

#[test]
fn local_delivery_prices_wood_once_and_keeps_the_fellers_hours() {
    let t = texts();
    let w = world(&Arm::default());
    let wood = w.land.iter().find(|l| l.good == "timber").unwrap();
    let hand = compile::read_hand(&t.hand).unwrap();
    let game = compile::read_game(&t.content).unwrap();
    let kg = game.unit_kg("timber").unwrap();
    // Clark's price a dry pound over the mean of the five farm day wages in 1700-49.
    let day = (10.2 + 9.9 + 9.6 + 10.8 + 10.8) / 5.0;
    let days = kg * 0.8 / 0.45359237 * 0.062 / day;
    let expected = days * hand.chosen.wage / 26.0;
    let price = |world: &compile::Written, good: &str| {
        let content = &world.files.iter().find(|f| f.0 == "content.toml").unwrap().1;
        let v: toml::Value = toml::from_str(content).unwrap();
        let item = v["meta"]["goods"].as_array().unwrap().iter().find(|g| g["name"].as_str() == Some(good)).unwrap();
        item["price"].as_float().unwrap()
    };
    assert!((price(&w, "timber") - expected).abs() < 0.000005);
    // Removing the value leaves the old labour-share price. No change in cutting time, land
    // productivity or task shares, but the works making charcoal pays for the same dearer wood.
    let without = t.hand.replace("delivered_h_t = 85.26", "");
    let old = compile::compile(matter(), &t.content, &t.tasks, &without, &Arm::default(), &t.commit).unwrap();
    let cut = old.land.iter().find(|l| l.good == "timber").unwrap();
    assert_eq!((wood.h, wood.a, wood.alpha, wood.own), (cut.h, cut.a, cut.alpha, cut.own));
    assert!(cut.delivered_h.is_none());
    assert!((price(&old, "timber") - cut.h / compile::HOURS_A_MONTH * hand.chosen.wage / (1.0 - cut.alpha)).abs() < 1e-6);
    assert!(price(&w, "charcoal") > price(&old, "charcoal"));
    assert_eq!(price(&w, "grain"), price(&old, "grain"));
    for arm in [Arm { methods: true, land: false, prices: Prices::Compiled, ..Arm::default() }, Arm { prices: Prices::Today, ..Arm::default() }] {
        assert_eq!(price(&world(&arm), "timber"), game.good("timber").unwrap().price);
    }
}

#[test]
fn a_delivered_value_must_be_positive_and_finite() {
    let t = texts();
    for bad in ["0.0", "-1.0", "nan", "inf"] {
        let hand = t.hand.replace("delivered_h_t = 85.26", &format!("delivered_h_t = {bad}"));
        let Err(err) = compile::compile(matter(), &t.content, &t.tasks, &hand, &Arm::default(), &t.commit) else {
            panic!("accepted a delivered price of {bad}");
        };
        assert!(err.contains("[sector.forestry]") && err.contains("delivered_h_t"), "{err}");
    }
}

#[test]
fn only_the_land_compile_sets_the_stock_of_wood_per_cell() {
    let t = texts();
    let capacity = |world: &compile::Written| {
        let params = &world.files.iter().find(|f| f.0 == "params.toml").unwrap().1;
        let v: toml::Value = toml::from_str(params).unwrap();
        assert!(v.get("clearing_timber").is_none());
        assert!(v.get("forest_regrow").is_none());
        v.get("forest_capacity").map(|x| x.as_float().unwrap())
    };
    let kg = compile::read_game(&t.content).unwrap().unit_kg("timber").unwrap();
    let stock = capacity(&world(&Arm::default())).unwrap();
    assert!((stock * kg / 1000.0 / 400.0 - 118.57).abs() < 1e-6);
    assert_eq!(capacity(&world(&Arm { land: true, methods: false, prices: Prices::Today, ..Arm::default() })), Some(stock));
    assert_eq!(capacity(&world(&Arm { land: false, ..Arm::default() })), None);
    let field = "standing_timber_t_ha = 118.57";
    let compile_with = |value: &str| compile::compile(matter(), &t.content, &t.tasks, &t.hand.replace(field, value), &Arm::default(), &t.commit);
    assert_eq!(capacity(&compile_with("").unwrap()), None);
    let less = compile_with("standing_timber_t_ha = 59.285").unwrap();
    assert!((capacity(&less).unwrap() / stock - 0.5).abs() < 1e-10);
    let tiny = compile_with("standing_timber_t_ha = 1e-13").unwrap();
    assert!(capacity(&tiny).unwrap() > 0.0);
    for bad in ["0.0", "-1.0", "nan", "inf"] {
        let Err(err) = compile_with(&format!("standing_timber_t_ha = {bad}")) else {
            panic!("accepted a timber stock of {bad}");
        };
        assert!(err.contains("standing_timber_t_ha"), "{err}");
    }
}

#[test]
fn a_base_price_keeps_skill_and_capital_but_leaves_the_size_premium_to_the_works() {
    use compile::{Game, GGood, GMethod, Rule, Scale};
    let make = GMethod {
        name: "mill".into(), output: "flour".into(), inputs: [("grain".into(), 1.25)].into(),
        capital: [("plant".into(), 3.0)].into(), labor: 0.5, heat: 4.0, a0: 0.64, known: true,
        ..Default::default()
    };
    let care = GMethod {
        name: "care_homes".into(), output: "care".into(), labor: 0.5, a0: 0.64, known: true,
        ..Default::default()
    };
    let goods = ["grain", "flour", "plant", "coal", "care"].map(|k| GGood {
        name: k.into(), heat: if k == "coal" { 2.0 } else { 0.0 }, ..Default::default()
    }).to_vec();
    let game = Game { goods, methods: vec![make, care], sectors: vec![] };
    let given = [("plant".into(), 5.0), ("grain".into(), 2.0), ("coal".into(), 3.0)].into();
    for (scale, labor, input, heat) in [(Scale::Usual, 1.8, 1.1, 1.2), (Scale::Established, 1.0, 1.0, 1.0)] {
        let rule = Rule { scale, wage: 2.5, margin: 0.03, plant: 0.16 };
        let (p, by) = compile::recursion(&game, &given, rule);
        let bill = labor * 0.5 * 2.5 / 0.64 + input * 1.25 * 2.0 / 0.64f64.powf(0.35)
            + heat * 4.0 * 1.5 / 0.8 + 3.0 * 5.0 * 0.16 / 12.0;
        assert!((p["flour"] - bill / 0.97).abs() < 1e-10);
        assert_eq!(by["flour"], "mill");
        assert_eq!(p["care"], 0.5 * 2.5 / 0.97);
        let mut fixed = game.clone();
        fixed.methods[0].fixed_inputs = true;
        let (p, _) = compile::recursion(&fixed, &given, rule);
        let actual = labor * 0.5 * 2.5 / 0.64 + 1.25 * 2.0
            + heat * 4.0 * 1.5 / 0.8 + 3.0 * 5.0 * 0.16 / 12.0;
        assert!((p["flour"] - actual / 0.97).abs() < 1e-10);
    }
}

#[test]
fn a_price_comparison_does_not_change_physical_cards_or_the_hours_trace() {
    let normal = world(&Arm::default());
    let usual = world(&Arm { prices: Prices::Usual, ..Arm::default() });
    let parsed = |w: &compile::Written| -> toml::Value {
        toml::from_str(&w.files.iter().find(|f| f.0 == "content.toml").unwrap().1).unwrap()
    };
    let a = parsed(&normal);
    let b = parsed(&usual);
    assert_eq!(a["method"], b["method"]);
    assert_eq!(a["sector"], b["sector"]);
    assert_ne!(a["meta"]["goods"], b["meta"]["goods"]);
    assert_eq!(normal.gap.split("### Base prices").next(), usual.gap.split("### Base prices").next());
}

#[test]
fn a_delivered_quote_prices_the_good_without_suppressing_its_domestic_method() {
    let t = texts();
    let run = |g: &str, price: &str| {
        let key = format!("[good.{g}]");
        let hand = t.hand.replace(&key, &format!("{key}\nimport_price = {price}"));
        compile::compile(matter(), &t.content, &t.tasks, &hand, &Arm::default(), &t.commit)
    };
    let quoted = run("oil", "1.25").unwrap();
    let content = &quoted.files.iter().find(|f| f.0 == "content.toml").unwrap().1;
    let v: toml::Value = toml::from_str(content).unwrap();
    let oil = v["meta"]["goods"].as_array().unwrap().iter().find(|g| g["name"].as_str() == Some("oil")).unwrap();
    assert_eq!(oil["price"].as_float(), Some(1.25));
    assert!(quoted.kept.iter().any(|k| k.0 == "oil_from_coal"));
    assert!(content.contains("delivered import price"));
    assert!(!world(&Arm::default()).gap.contains("delivered import price"));
    for p in ["-0.1", "0.0", "nan", "inf"] {
        assert!(run("oil", p).err().unwrap().contains("import_price"));
    }
    assert!(run("timber", "1.0").err().unwrap().contains("land already prices"));
}

#[test]
fn every_arm_writes_a_world_and_today_s_prices_are_today_s() {
    for arm in [Arm { methods: true, land: false, prices: Prices::Compiled, ..Arm::default() }, Arm { methods: false, land: true, prices: Prices::Compiled, sizes: None },
        Arm { methods: true, land: true, prices: Prices::Today, sizes: None }] {
        let w = world(&arm);
        assert_eq!(w.files.len(), 4);
        let content = &w.files.iter().find(|f| f.0 == "content.toml").unwrap().1;
        let v: toml::Value = toml::from_str(content).unwrap();
        assert_eq!(v.get("method").is_some(), arm.methods);
        assert_eq!(v.get("sector").is_some(), arm.land);
        if arm.prices == Prices::Today {
            let grain = v["meta"]["goods"].as_array().unwrap().iter().find(|g| g["name"].as_str() == Some("grain")).unwrap();
            assert_eq!(grain["price"].as_float(), Some(1.0));
        }
    }
}

fn opening() -> String {
    read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/opening.toml")).replace("\r\n", "\n")
}

fn measured_world(sales: &str) -> Result<compile::Written, String> {
    let t = texts();
    compile::compile_with_opening(matter(), &t.content, &t.tasks, &t.hand, &Arm::default(), &t.commit, Some(sales))
}

#[test]
fn room_for_firms_is_set_by_the_world() {
    let t = texts();
    let hand = t.hand.replace("works_capacity = 500000", "works_capacity = 350000");
    let w = compile::compile(matter(), &t.content, &t.tasks, &hand, &Arm::default(), &t.commit).unwrap();
    let params = &w.files.iter().find(|f| f.0 == "params.toml").unwrap().1;
    let v: toml::Value = toml::from_str(params).unwrap();
    assert_eq!(v["F_max"].as_integer(), Some(350000));
    let no_room = hand.replace("works_capacity = 350000", "works_capacity = 0");
    let e = compile::compile(matter(), &t.content, &t.tasks, &no_room, &Arm::default(), &t.commit).err().unwrap();
    assert!(e.contains("works_capacity"), "{e}");
}

#[test]
fn incomplete_invalid_or_stale_sales_are_never_silently_inherited() {
    let table = opening();
    let bad = |text: &str, message: &str| {
        let err = measured_world(text).err().unwrap();
        assert!(err.contains(message), "{err}");
    };
    bad(table.rsplit_once("[[sale]]").unwrap().0, "missing good");
    bad(&format!("{table}\n[[sale]]\ngood = \"grain\"\nper_head = 0.0\ntarget_months = 2.0"), "duplicate good");
    bad(&table.replacen("good = \"grain\"", "good = \"unlisted\"", 1), "unknown good");
    for v in ["nan", "inf", "-1.0"] {
        bad(&table.replacen("target_months = 2.0", &format!("target_months = {v}"), 1), "invalid rate or target");
    }
    let rate = table.lines().find(|line| line.starts_with("per_head = ")).unwrap();
    for v in ["nan", "inf", "-1.0", "1.79e308"] {
        bad(&table.replacen(rate, &format!("per_head = {v}"), 1), "invalid rate or target");
    }
    bad(&table.replacen("fingerprint = \"", "fingerprint = \"stale-", 1), "stale table");
}

#[test]
#[ignore = "the recorded sales must match the full world, checked with the generated files"]
fn opening_inventory_is_the_target_number_of_months_once() {
    let table = opening();
    let rates: toml::Value = toml::from_str(&table).unwrap();
    let world = measured_world(&table).unwrap();
    let content = &world.files.iter().find(|f| f.0 == "content.toml").unwrap().1;
    let v: toml::Value = toml::from_str(content).unwrap();
    let goods = v["meta"]["goods"].as_array().unwrap();
    for r in rates["sale"].as_array().unwrap() {
        let k = r["good"].as_str().unwrap();
        let g = goods.iter().find(|g| g["name"].as_str() == Some(k)).unwrap();
        let stock = g["stock0"].as_float().unwrap();
        let sales = r["per_head"].as_float().unwrap();
        let months = r["target_months"].as_float().unwrap();
        assert!((2.0 * stock - sales * months).abs() <= 1e-11 * sales, "{k}");
        if matches!(k, "care" | "electricity" | "oil" | "steel") {
            assert_eq!(stock, 0.0, "{k}");
        }
        if k == "grain" {
            assert!(sales > 0.0);
            assert_eq!(stock, sales);
        }
    }
    // The fingerprint excludes stock itself, so a change of target needs no simulation here.
    let one = table.replacen("target_months = 2.0", "target_months = 1.0", 1);
    let shifted = measured_world(&one).unwrap();
    let changed = &shifted.files.iter().find(|f| f.0 == "content.toml").unwrap().1;
    let v1: toml::Value = toml::from_str(changed).unwrap();
    let grain = |v: &toml::Value| v["meta"]["goods"].as_array().unwrap().iter().find(|g| g["name"].as_str() == Some("grain")).unwrap()["stock0"].as_float().unwrap();
    assert!((2.0 * grain(&v1) - grain(&v)).abs() < 1e-11);
}

/// The staple food (data/diet.toml): each period's parts add up to its total and name a source that is there;
/// each basket holds every food of its period once, in a part or left out; its rows are in the menu of 1750;
/// and a unit's own food (bread grain) is counted at the unit's own Mcal a kilogram, so that a basket of bread
/// grain alone would be today's 18.1 kg of wheat.
#[test]
fn the_diet_adds_up_and_each_basket_holds_every_food_once() {
    let mx = matter();
    let d = compile::read_diet(compile::DIET).unwrap();
    for p in &d.period {
        let sum: f64 = p.parts.iter().map(|f| f.kcal).sum();
        assert!((sum - p.kcal).abs() < 0.05, "period {}: its parts add up to {sum}, not {}", p.key, p.kcal);
        assert!(d.source.iter().any(|s| s.id == p.source), "period {}: no source {:?}", p.key, p.source);
        for f in &p.parts {
            assert!(f.status.is_none() || f.why.is_some(), "period {}, {}: estimated with no why", p.key, f.name);
        }
    }
    for (key, b) in &d.basket {
        let p = d.period(&b.period).unwrap();
        for f in &p.parts {
            let n = b.parts.iter().filter(|x| x.names.contains(&f.name)).count() + b.left.iter().filter(|x| x.name == f.name).count();
            assert_eq!(n, 1, "basket {key}: {} is held {n} times", f.name);
        }
        for part in &b.parts {
            let r = mx.row(&part.row).unwrap_or_else(|| panic!("basket {key}: no row {:?}", part.row));
            assert!(mx.allowed_1750[r], "basket {key}: {:?} is not known in 1750", part.row);
            assert!(mx.good(&part.good).is_some(), "basket {key}: no good {:?}", part.good);
        }
        for r in b.fold.values() {
            assert!(mx.row(r).is_some(), "basket {key}: no row {r:?} to fold");
        }
        let bread = b.parts.iter().find(|x| x.names.iter().any(|n| n == "wheat")).unwrap();
        assert_eq!(bread.mcal_kg, b.unit_mcal_kg, "basket {key}: the unit's own food at another Mcal a kilogram");
        let shares: f64 = d.shares(b).unwrap().iter().map(|x| x.1).sum();
        assert!((shares - 1.0).abs() < 1e-12);
    }
    let hand = compile::read_hand(&texts().hand).unwrap();
    for (g, hg) in &hand.good {
        if let Some(k) = &hg.diet {
            assert!(d.basket.contains_key(k), "[good.{g}] names basket {k:?}, which data/diet.toml has not");
        }
    }
}
