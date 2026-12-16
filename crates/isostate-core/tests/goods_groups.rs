//! Goods groups (goods_groups.rs, docs/designs/goods-ui.md): the content's key
//! holds every good once, the worlds keep the groups they can tell, and the
//! reader's figures for a played game add up as the books do. Nothing here
//! moves a number of the game: the key is read by no rule.
#![allow(non_snake_case)]

use isostate_core::goods_groups::{self, Figures, Key};
use isostate_core::*;

fn sentence_case(label: &str) -> bool {
    let words: Vec<&str> = label.split(' ').collect();
    (1..=3).contains(&words.len())
        && words.iter().all(|w| !w.is_empty())
        && words[0].chars().next().is_some_and(|c| c.is_uppercase())
        && words.iter().enumerate().all(|(i, w)| w.chars().skip(if i == 0 { 1 } else { 0 }).all(|c| !c.is_uppercase()))
}

#[test]
fn every_good_of_the_game_is_in_exactly_one_group_and_every_group_in_a_section() {
    // the game's content at its last stage, which has every good
    let C = tree::game_content_at(tree::GAME_STAGE);
    for g in 0..C.G {
        let n = C.goods_groups.iter().filter(|l| l.members.contains(&C.good_name[g])).count();
        assert_eq!(n, 1, "{} is named by {n} groups", C.good_name[g]);
    }
    // every member is a good of the game, and every group's section is one the content has
    for l in &C.goods_groups {
        assert!(C.goods_sections.iter().any(|s| s.name == l.section), "{}: no section {}", l.name, l.section);
        for m in &l.members {
            assert!(C.good_index.contains_key(m), "{}: no good {m}", l.name);
        }
    }
    // every label is one to three words in sentence case, every hue a colour
    for label in C.goods_sections.iter().map(|s| &s.label).chain(C.goods_groups.iter().map(|g| &g.label)) {
        assert!(sentence_case(label), "{label:?}");
    }
    for s in &C.goods_sections {
        assert!(s.hue.len() == 7 && s.hue.starts_with('#') && u32::from_str_radix(&s.hue[1..], 16).is_ok(), "{}: {}", s.name, s.hue);
    }
    // the key: nine sections, twenty groups, nothing under Other goods
    let key = Key::of(&C);
    assert_eq!(key.sections.len(), 9);
    assert_eq!(key.groups.len(), 20);
    assert!(key.sections.iter().all(|s| s.name != goods_groups::OTHER));
    // and every stage keeps the lines whole, its key holding the goods it has
    for stage in 0..=tree::GAME_STAGE {
        let c = tree::game_content_at(stage);
        assert_eq!(c.goods_groups, C.goods_groups, "stage {stage}");
        let k = Key::of(&c);
        assert!(k.sections.iter().all(|s| s.name != goods_groups::OTHER), "stage {stage}");
        assert_eq!(k.groups.iter().map(|g| g.goods.len()).sum::<usize>(), c.G);
    }
}

fn world_params(name: &str) -> Params {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut P = default_params().load_over(&root.join(format!("data/worlds/{name}/params.toml"))).unwrap();
    for p in [&mut P.tree.file, &mut P.tree.world, &mut P.tasks.file, &mut P.abroad.file, &mut P.state.book_file] {
        if !p.is_empty() {
            *p = root.join(&*p).to_string_lossy().into_owned();
        }
    }
    P
}

#[test]
fn a_world_without_some_goods_keeps_the_groups_it_can_tell() {
    let game = Key::of(&tree::game_content_at(tree::GAME_STAGE));
    for world in ["steampunk", "still"] {
        let C = tree::content(&world_params(world), default_content()).unwrap();
        let key = Key::of(&C);
        // every good of the world in a group of the game's, none under Other goods
        assert!(key.sections.iter().all(|s| s.name != goods_groups::OTHER), "{world}");
        // the groups lost are those with none of the world's goods, and no other
        let lost: Vec<&str> = game.groups.iter().filter(|g| !key.groups.iter().any(|k| k.name == g.name)).map(|g| g.name.as_str()).collect();
        for name in &lost {
            let line = C.goods_groups.iter().find(|l| l.name == *name).unwrap();
            assert!(line.members.iter().all(|m| !C.good_index.contains_key(m)), "{world} lost {name}, which it has goods of");
        }
        if world == "steampunk" {
            // its goods of the twentieth century are gone, and with them Electricity, Fertiliser and Electrical goods
            assert_eq!(lost, ["electricity", "fertiliser", "electrical_goods"], "{world}");
        }
    }
}

fn played(seed: u64, end: i64) -> RunResult {
    let mut P = Rules::Game.params();
    P.seed = seed;
    P.n_families = 6;
    P.end_year = Some(end);
    sim::run_with(&P, Rules::Game.content(), false, true).expect("a run")
}

/// Played under the game's rules, seed 7, six families, to 1760: the
/// figures of every year add up by good, group and section, unmet is never
/// netted, and the books' parts add up to output to within 0.001%.
#[test]
fn a_played_games_figures_add_up_as_the_books_do() {
    let r = played(7, 1760);
    let (C, h) = (&r.content, &r.state.acct.hist);
    let key = Key::of(C);
    assert!(h.n >= 10, "{} years of books", h.n);
    let mut worst: f64 = 0.0;
    for k in 0..h.n {
        let y = goods_groups::year_of_books(&key, C, h, k).expect("a year of books");
        let sum = |v: &[Figures]| v.iter().fold(Figures::default(), |mut a, f| {
            a.add(f);
            a
        });
        let (a, b, c) = (sum(&y.goods), sum(&y.groups), sum(&y.sections));
        for (x, z) in [(a, b), (b, c)] {
            for (u, v) in [(x.output, z.output), (x.demand, z.demand), (x.unmet, z.unmet), (x.own_use, z.own_use)] {
                assert!((u - v).abs() <= 1e-9 * u.abs().max(1.0), "year {k}: {u} against {v}");
            }
        }
        assert!(a.output > 0.0 && a.demand > 0.0);
        assert!(y.goods.iter().chain(&y.groups).all(|f| f.unmet >= 0.0 && f.unmet <= f.demand + 1e-6 && f.own_use >= 0.0));
        // the parts of the books add up to output less timber cleared, for every group
        let parts = goods_groups::with_books(C, h, k, |m, b| goods_groups::parts(&key, m, b, r.params.merchant_spread)).unwrap();
        for (gr, p) in parts.iter().enumerate() {
            let want = y.groups[gr].output - y.groups[gr].cleared;
            if want > 0.0 {
                let gap = (p.sum() - want).abs() / want;
                worst = worst.max(gap);
                assert!(gap <= 1e-5, "year {k}, {}: parts {} against output {want}", key.groups[gr].label, p.sum());
            }
        }
    }
    println!("the parts' worst gap to output: {:.2e}", worst);
}

/// GOODS-CARD: every group's and every good's card of every year of a game
/// played under the game's rules (seed 7, six families) to 1760: the value of
/// output by part adds up to the methods' and the land's value within
/// 0.001%, the balance holds with its remainder, a group of one good gives
/// that good's card, and the card's goods rows are the list's.
#[test]
fn a_cards_parts_add_up_its_balance_holds_and_a_group_of_one_is_its_good() {
    use goods_groups::{card_of_books, Set};
    let r = played(7, 1760);
    let (C, h) = (&r.content, &r.state.acct.hist);
    let key = Key::of(C);
    let spread = r.params.merchant_spread;
    let (mut worst_parts, mut worst_rest): (f64, (f64, String)) = (0.0, (0.0, String::new()));
    for k in 0..h.n {
        let y = goods_groups::year_of_books(&key, C, h, k).unwrap();
        for gr in 0..key.groups.len() {
            let c = card_of_books(&key, C, h, k, Set::Group(gr), spread, None).unwrap();
            // the goods rows and the head are the list's
            assert_eq!(c.head, y.groups[gr]);
            assert_eq!(c.rows, key.groups[gr].goods.iter().map(|&g| y.goods[g]).collect::<Vec<_>>());
            // the parts add up to the makers' value
            let value: f64 = c.makers.iter().map(|m| m.1).sum();
            if value > 0.0 {
                let gap = (c.parts.sum() - value).abs() / value;
                worst_parts = worst_parts.max(gap);
                assert!(gap <= 1e-5, "year {k}, {}: parts {} against value {value}", key.groups[gr].label, c.parts.sum());
                // and today, with one output to a method, the card's output is the list's
                assert!((c.output - y.groups[gr].output).abs() <= 1e-6 * value.max(1.0), "{}: {} against {}", key.groups[gr].label, c.output, y.groups[gr].output);
            }
            // the balance, with its remainder
            let lhs = c.output + c.between.gain();
            let rhs = c.bought() + c.store + c.spoiled + c.remainder;
            assert!((lhs - rhs).abs() <= 1e-6 * lhs.abs().max(1.0));
            if c.output > 0.0 {
                let share = c.remainder.abs() / c.output;
                if share > worst_rest.0 {
                    worst_rest = (share, format!("{} in year {k}", key.groups[gr].label));
                }
            }
            // a group of one good gives that good's card
            if key.groups[gr].goods.len() == 1 {
                let one = card_of_books(&key, C, h, k, Set::Good(key.groups[gr].goods[0]), spread, None).unwrap();
                assert_eq!(Card { set: c.set, ..one }, c, "{}", key.groups[gr].label);
            }
        }
        for g in 0..C.G {
            let c = card_of_books(&key, C, h, k, Set::Good(g), spread, None).unwrap();
            assert_eq!(c.head, y.goods[g]);
        }
    }
    println!("the parts' worst gap to the makers' value: {worst_parts:.2e}; the remainder's largest share of output: {:.2}% ({})", worst_rest.0 * 100.0, worst_rest.1);
}

use goods_groups::Card;

/// GOODS-CARD's measures, played under the game's rules (seed 7, six
/// families, the settled start) to 1900: the parts' worst gap, the
/// remainder's largest share over every group and year, the groups that gain
/// most between towns in 1800, 1850 and 1900, and the two cards of the design
/// page's screen 5. Slow (a game to 1900), so run by name:
/// cargo test --profile work -p isostate-core --test all goods_groups::the_cards_measured_to_1900 -- --ignored --nocapture
#[test]
#[ignore]
fn the_cards_measured_to_1900() {
    use goods_groups::{card_of_books, Buyer, Set, Source};
    let r = played(7, 1900);
    let (C, h) = (&r.content, &r.state.acct.hist);
    let key = Key::of(C);
    let spread = r.params.merchant_spread;
    let y0 = r.state.acct.start_year;
    let (mut worst_parts, mut rest) = (0.0f64, Vec::new());
    let mut below = 0usize;
    let mut input_gap = 0.0_f64;
    for k in 0..h.n {
        for gr in 0..key.groups.len() {
            let c = card_of_books(&key, C, h, k, Set::Group(gr), spread, None).unwrap();
            let value: f64 = c.makers.iter().map(|m| m.1).sum();
            if value > 0.0 {
                worst_parts = worst_parts.max((c.parts.sum() - value).abs() / value);
            }
            if c.output > 0.0 {
                rest.push((c.remainder / c.output, key.groups[gr].label.clone(), y0 + k as i64, c.remainder, c.output));
            }
            input_gap = input_gap.max((c.inputs_check.0 - c.inputs_check.1).abs());
            for &(a, b, good, margin) in &c.between.below {
                println!("{} {} from {} to {}: margin {margin:.2}", y0 + k as i64, C.good_label[good], r.state.town_name[a], r.state.town_name[b]);
            }
            below += c.between.below.len();
        }
    }
    assert!(worst_parts <= 1e-5, "a group's parts missed by {worst_parts:.3e}");
    println!("worst gap between uses and materials, fuel and inward carting: {input_gap:.3}");
    rest.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs()));
    println!("years {} to {}: the parts' worst gap {worst_parts:.2e}; flows with a margin below nothing {below}", y0, y0 + h.n as i64 - 1);
    for x in rest.iter().take(8) {
        println!("  remainder {:+.2}% of output: {} {} ({:.0} of {:.0})", x.0 * 100.0, x.1, x.2, x.3, x.4);
    }
    let name = |gr: usize| key.groups[gr].label.clone();
    for year in [1800i64, 1850, 1900] {
        let k = (year - y0) as usize;
        let mut v: Vec<(f64, String, f64, f64)> = (0..key.groups.len())
            .map(|gr| {
                let c = card_of_books(&key, C, h, k, Set::Group(gr), spread, None).unwrap();
                (if c.output > 0.0 { c.between.gain() / c.output } else { 0.0 }, name(gr), c.between.gain(), c.between.margin())
            })
            .collect();
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("{year}, gained between towns as a share of output: {}", v.iter().take(6).map(|x| format!("{} {:.1}% (£{:.0}, margin £{:.0})", x.1, x.0 * 100.0, x.2, x.3)).collect::<Vec<_>>().join(" · "));
    }
    let town = |t: usize| r.state.town_name.get(t).cloned().unwrap_or_default();
    for label in ["Iron and steel", "Coal and charcoal"] {
        let gr = key.groups.iter().position(|g| g.label == label).unwrap();
        let c = card_of_books(&key, C, h, (1900 - y0) as usize, Set::Group(gr), spread, None).unwrap();
        let p = &c.parts;
        println!("\n{label}, 1900: output {:.0} (list {:.0}), unmet {:.2}%", c.output, c.head.output, c.head.unmet_share() * 100.0);
        println!("  parts: materials {:.0} fuel {:.0} land's inputs {:.0} transport {:.0} wages {:.0} rent {:.0} managers {:.0} profit {:.0} merchants {:.0} cleared {:.0}", p.materials, p.fuel, p.land_inputs, p.transport, p.wages, p.rent, p.managers, p.profit, p.merchants, c.cleared);
        let src = |s: &Source| match *s {
            Source::Group(g) => name(g),
            Source::Land(s) => format!("{} machines", C.sector_label[s]),
        };
        println!("  inputs {:.0}: {}; check: uses {:.0} against materials+fuel+carting in {:.0}", c.input_cost(), c.inputs.iter().map(|i| format!("{} {:.0}", src(&i.0), i.1)).collect::<Vec<_>>().join(", "), c.inputs_check.0, c.inputs_check.1);
        let by = |b: &Buyer| match *b {
            Buyer::Households => "Households".to_string(),
            Buyer::Land => "Farms and pits".into(),
            Buyer::Building => "Equipment".into(),
            Buyer::Projects => "Railways and canals".into(),
            Buyer::Works(g) => name(g),
        };
        println!("  buyers {:.0}: {}; store {:+.0}; spoiled {:.0}", c.bought(), c.buyers.iter().map(|b| format!("{} {:.0}", by(&b.0), b.1)).collect::<Vec<_>>().join(", "), c.store, c.spoiled);
        println!("  between towns: {:.0} units, sent {:.0}, received {:.0}, gain {:+.0}, transport {:.0}, margin {:.0}; remainder {:.0}", c.between.qty, c.between.sent, c.between.received, c.between.gain(), c.between.transport, c.between.margin(), c.remainder);
        let tot: f64 = c.by_town.iter().map(|x| x.1).sum();
        println!("  by town: {}", c.by_town.iter().take(5).map(|x| format!("{} {:.0}%", town(x.0), 100.0 * x.1 / tot)).collect::<Vec<_>>().join(" · "));
        for b in &c.between.below {
            println!("  margin below nothing: {} to {}, {}: {:.0}", town(b.0), town(b.1), C.good_label[b.2], b.3);
        }
    }
}

/// One works makes two units of A and one of B a run. At £2 and £12
/// their revenue shares are a quarter and three quarters, even where A
/// is itself an input. Every attribution follows the same split.
#[test]
fn a_joint_run_splits_its_outputs_its_buyers_and_its_costs() {
    use accounts::{Use, GOODS_FIELDS, KG, KM, METHOD_FIELDS};
    use goods_groups::{card, Buyer, Outputs, Set, Source, Tables};
    let names = ["a".to_string(), "b".to_string()];
    let key = Key::over(&names, &names, &[], &[]);
    assert_ne!(key.group_of[0], key.group_of[1]);
    let mut goods = vec![0.0; KG * 2];
    let price = GOODS_FIELDS.iter().position(|&n| n == "price").unwrap();
    goods[price] = 2.0;
    goods[KG + price] = 12.0;
    let mut methods = vec![0.0; KM];
    for (name, value) in [("works", 1.0), ("value", 160.0), ("inputs", 12.0), ("wages", 148.0)] {
        methods[METHOD_FIELDS.iter().position(|&n| n == name).unwrap()] = value;
    }
    let uses = [Use { town: 0, method: 0, good: 0, used: 6.0, burnt: 0.0, cost: 12.0 }];
    let tables = Tables { towns: 1, goods: &goods, methods: &methods, land: &[], uses: &uses, trade: &[] };
    let out = Outputs { methods: &[vec![(0, 2.0), (1, 1.0)]], sectors: &[] };
    for (g, share) in [(0, 0.25), (1, 0.75)] {
        let c = card(&key, &out, &tables, Set::Group(key.group_of[g]), 0.0, None);
        assert_eq!(c.output, 160.0 * share);
        assert_eq!(c.head.output, c.output);
        assert_eq!(c.parts.sum(), c.output);
        assert_eq!(c.inputs, vec![(Source::Group(key.group_of[0]), 12.0 * share)]);
        assert_eq!(c.inputs_check, (12.0 * share, 12.0 * share));
        if g == 0 {
            assert_eq!(c.head.own_use, 3.0);
            assert_eq!(c.buyers, vec![(Buyer::Works(key.group_of[1]), 9.0), (Buyer::Works(key.group_of[0]), 3.0)]);
        }
    }
}
