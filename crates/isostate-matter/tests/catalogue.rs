//! Inventory checks alongside the compiler's own balance and hand-file tests.

use isostate_matter::catalogue::{Catalogue, Role};
use isostate_matter::compile::{self, Arm, Matter};
use isostate_matter::{Menu, history};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

fn read() -> (Matter, Catalogue) {
    let mx = Matter::new();
    let content = include_str!("../../../data/content.toml");
    let tasks = include_str!("../../../data/tasks.toml");
    let text = include_str!("../data/hand.toml");
    let game = compile::read_game(content).unwrap();
    let hand = compile::read_hand(text).unwrap();
    let world = compile::compile(&mx, content, tasks, text, &Arm::default(), "catalogue").unwrap();
    let cat = Catalogue::new(&mx, &game, &hand, &world).unwrap();
    assert_eq!(
        cat.uses.iter().filter(|u| u.role == Role::Method).count() + world.kept.len(),
        game.methods.len()
    );
    (mx, cat)
}

fn fixture() -> &'static (Matter, Catalogue) {
    static DATA: OnceLock<(Matter, Catalogue)> = OnceLock::new();
    DATA.get_or_init(read)
}

#[test]
fn the_same_menu_twice_keeps_the_same_keys_rows_and_folds() {
    let (mx, cat) = fixture();
    let (_, second) = read();
    assert_eq!(*cat, second);
    let mut keys = BTreeSet::new();
    for (i, good) in cat.goods.iter().enumerate() {
        assert!(keys.insert(&good.key));
        assert_eq!(mx.good(&good.key), Some(i));
        if let Some((_, scale)) = &good.world {
            assert!(scale.is_finite() && *scale > 0.0);
        }
    }
    let mut rows = BTreeMap::new();
    for (i, r) in mx.m().rows.iter().enumerate() {
        assert_eq!(cat.processes[i].distinct, *rows.entry(Menu::row_key(r)).or_insert(i));
    }
    for u in &cat.uses {
        assert!(cat.goods[u.good].suppliers.contains(&u.row), "{u:?}");
    }
}

#[test]
fn know_how_still_needs_inputs_and_a_net_output() {
    let (mx, cat) = fixture();
    let m = mx.m();
    let cache = Default::default();
    let mut waited = 0;
    for y in [1750, 1850, 1900, 2050] {
        let n = cat.counts(y);
        let prices = mx.prices_at(&cache, y);
        assert_eq!(n.goods, prices.p.iter().filter(|p| p.is_finite()).count());
        let cap = history::capability(y, &mx.e.top);
        for (i, row) in m.rows.iter().enumerate() {
            let process = &cat.processes[i];
            let allowed = cap.allows(&row.req);
            assert_eq!(allowed, process.allowed.is_some_and(|d| d <= y));
            let missing: Vec<_> = row
                .ins
                .iter()
                .filter(|&&(g, _)| !prices.p[g].is_finite())
                .map(|&(g, _)| g)
                .collect();
            assert_eq!(cat.missing(m, i, y), missing);
            if allowed && !missing.is_empty() {
                waited += 1;
            }
            assert_eq!(
                allowed && missing.is_empty() && process.net_output,
                process.supplied.is_some_and(|d| d <= y),
                "row {i} in {y}"
            );
        }
    }
    assert!(waited > 0);
}

#[test]
fn lump_coke_feeds_the_furnaces_and_the_gasworks_selects_methane_from_a_different_process() {
    let (mx, cat) = fixture();
    let m = mx.m();
    let lump = mx.good("nat:coke").unwrap();
    let carbon = mx.good("el:C").unwrap();
    let gas = mx.good("cpd:CH4").unwrap();
    let bake = mx.row("bake coal to lump coke").unwrap();
    let heat = mx.good("heat:1000").unwrap();
    assert_ne!(lump, carbon);
    assert_eq!(cat.goods[lump].unit, "kg");
    assert_eq!(cat.goods[heat].unit, "MJ");
    assert!(cat.goods[lump].suppliers.contains(&bake));
    assert!(!cat.goods[carbon].suppliers.contains(&bake));
    assert_eq!(cat.processes[bake].supplied, Some(1750));
    let use_of = |card: &str| cat.uses.iter().find(|u| u.card == card && u.role == Role::Method).unwrap();
    for card in ["coke_furnace", "hot_blast"] {
        let i = use_of(card).row;
        assert!(cat.goods[lump].users.contains(&i));
        assert!(cat.unmapped(m, i).contains(&lump));
        assert!(
            cat.uses
                .iter()
                .any(|u| u.card == card && u.role == Role::Fold && u.row == bake && u.good == lump)
        );
    }
    let works = use_of("gasworks");
    assert_eq!(works.good, gas);
    assert_eq!(m.rows[works.row].main, carbon);
    assert!(cat.goods[carbon].suppliers.contains(&works.row));
    assert!(cat.goods[gas].suppliers.contains(&works.row));
    assert!(!cat.goods[lump].suppliers.contains(&works.row));
}

#[test]
fn an_explicit_lump_coke_card_stops_the_fold_at_the_furnaces() {
    // Change the compiler's input in memory. No market settings are needed
    // to check the physical quantities. Use the same unit mass as coal.
    use compile::{GGood, GMethod, HandGood, HandMethod, build_map, method_card, read_game, read_hand};
    let (mx, _) = fixture();
    let mut game = read_game(include_str!("../../../data/content.toml")).unwrap();
    let mut hand = read_hand(include_str!("../data/hand.toml")).unwrap();
    let kg = game.unit_kg("coal").unwrap();
    game.goods.push(GGood {
        name: "coke".into(),
        unit_t: Some(kg / 1000.0),
        ..Default::default()
    });
    hand.good.insert(
        "coke".into(),
        HandGood {
            counterpart: Some("nat:coke".into()),
            ..Default::default()
        },
    );
    game.methods.push(GMethod {
        name: "coke_oven".into(),
        output: "coke".into(),
        a0: 1.0,
        ..Default::default()
    });
    hand.method.insert(
        "coke_oven".into(),
        HandMethod {
            row: Some("bake coal to lump coke".into()),
            ..Default::default()
        },
    );

    let (map, _) = build_map(mx, &game, &hand).unwrap();
    let lump = mx.good("nat:coke").unwrap();
    assert_eq!(map.of[&lump], ("coke".into(), kg));
    assert!(!map.of.contains_key(&mx.good("el:C").unwrap()));
    let cache = Default::default();
    let card = |name: &str| {
        let gm = game.methods.iter().find(|m| m.name == name).unwrap();
        method_card(mx, &game, &hand, &map, &cache, gm, &hand.method[name]).unwrap()
    };

    let oven = card("coke_oven");
    assert_eq!(oven.per_unit, kg);
    assert!(oven.acc.inputs["coal"] > 0.0 && oven.acc.heat > 0.0);
    assert!(oven.acc.dropped.is_empty());
    assert!(!oven.inputs.contains_key("coke"));
    for name in ["coke_furnace", "hot_blast"] {
        let c = card(name);
        let row = &mx.m().rows[mx.row(&c.row).unwrap()];
        let expected = row.in_of(lump) * c.per_unit / row.out_of(row.main) / kg;
        assert!((c.acc.inputs["coke"] - expected).abs() < 1e-10);
        assert!(c.inputs["coke"] > 0.0);
        assert!(!c.acc.folds.contains_key("nat:coke"));
    }
    let gas = card("gasworks");
    assert!(!gas.inputs.contains_key("coke"));
    assert!(gas.others.iter().any(|note| note.starts_with("el:C ")));
}
