//! The laundry bar is a wet product. Test the preparatory alkali, the
//! unmarketed residues and what the compiler actually puts on a card.

use isostate_matter::catalogue::Catalogue;
use isostate_matter::compile::{self, Arm, GGood, GMethod, HandMethod, Matter};
use isostate_matter::{plant_bills, soap};
use std::sync::OnceLock;

const HAND: &str = include_str!("../data/hand.toml");
const CONTENT: &str = include_str!("../../../data/content.toml");
const TASKS: &str = include_str!("../../../data/tasks.toml");

fn matter() -> &'static Matter {
    static M: OnceLock<Matter> = OnceLock::new();
    M.get_or_init(|| {
        let mut mx = Matter::new();
        assert_eq!(mx.good(soap::GOOD), None);
        assert!(mx.e.pr.extra_bills.is_empty());
        soap::add(&mut mx).unwrap();
        assert!(soap::add(&mut mx).is_err());
        mx
    })
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} instead of {b}");
}

#[test]
fn one_kg_of_bars_keeps_its_water_and_leaves_three_residues() {
    let mx = matter();
    let r = mx.row(soap::ROW).unwrap();
    let g = mx.good(soap::GOOD).unwrap();
    assert_eq!(mx.e.pr.product(soap::GOOD), Some(g));
    assert_eq!(mx.key(g), soap::GOOD);
    close(mx.kg(g), 1.0);
    close(mx.row_mass(r, g, 0).unwrap(), 1.0);
    for m in [&mx.e.m, mx.m()] {
        let row = &m.rows[r];
        assert_eq!(row.main, g);
        assert_eq!(row.outs.len(), 1);
        assert!(!m.from_nature(row));
        for n in m.imbalance(row, mx.e.d.el.n()) {
            close(n, 0.0);
        }
        let q = row.out_of(g);
        let input = |key| row.in_of(mx.good(key).unwrap()) / q;
        close(input("nat:tallow"), 0.6528640451);
        close(input("cp:Carbonate:Na"), 0.1164257041);
        close(input("mat:slaked_lime"), 0.0813885842);
        close(input("cp:Hydroxide:Na"), 0.0);
        assert!(input("heat:200") > 0.0);
        assert_eq!(row.waste.len(), 3);
        let waste = |i: usize| mx.e.d.el.mass_kg(&row.waste[i].1) / q;
        close(waste(0), 0.0674422815);
        close(input("water") - waste(1), 0.3267064229);
        close(waste(2), 0.1099424748);
        let lye = &mx.m().rows[mx.row("causticise soda with lime").unwrap()];
        let extra = lye.labour / lye.out_of(lye.main) * 0.08787181353;
        close(row.labour / q, 432.0 / (25_000.0 * 0.45359237) + extra);
        close(mx.split[r].split.iter().sum(), row.labour);
    }
}

#[test]
fn the_idea_and_the_supply_of_soda_are_different_tests() {
    let mx = matter();
    let g = mx.good(soap::GOOD).unwrap();
    let r = mx.row(soap::ROW).unwrap();
    assert!(!mx.allowed_1750[r]);
    assert_eq!(mx.first_year(r), Some(1800));
    let game = compile::read_game(CONTENT).unwrap();
    let hand = compile::read_hand(HAND).unwrap();
    let world = compile::compile(mx, CONTENT, TASKS, HAND, &Arm::default(), "trial").unwrap();
    let cat = Catalogue::new(mx, &game, &hand, &world).unwrap();
    assert_eq!(cat.goods[g].unit, "kg");
    assert_eq!(cat.goods[g].suppliers, [r]);
    assert_eq!(cat.goods[g].supplied, Some(1860));
    assert_eq!(cat.missing(mx.m(), r, 1850), [mx.good("cp:Carbonate:Na").unwrap()]);
    assert!(cat.missing(mx.m(), r, 1860).is_empty());

    // Registering the option alone cannot change any existing buyer.
    let old = compile::compile(&Matter::new(), CONTENT, TASKS, HAND, &Arm::default(), "trial").unwrap();
    assert_eq!(old.files, world.files);
    assert_eq!(old.gap, world.gap);
}

#[test]
fn the_soap_trade_waits_for_soda_and_keeps_the_feed_in_the_bill() {
    let extra = include_str!("../data/trades/hard_soap.toml");
    let h = format!("fixed_inputs = [\"soap_works\"]\n{HAND}\n{extra}");
    let w = compile::compile(matter(), CONTENT, TASKS, &h, &Arm::default(), "test").unwrap();
    let overlay: toml::Value = toml::from_str(&w.files.iter().find(|(k, _)| k == "content.toml").unwrap().1).unwrap();
    let good = overlay["meta"]["goods"].as_array().unwrap().last().unwrap();
    assert_eq!(good["name"].as_str(), Some("hard_soap"));
    assert_eq!(good["begins"].as_str(), Some("soap_works"));
    assert_eq!(good["shop_when_known"].as_bool(), Some(true));
    assert!(good["price"].as_float().unwrap() > 0.0);
    let services = &overlay["services"]["props"];
    assert_eq!(services["hard_soap"]["wares"].as_float(), Some(1.3));
    assert!(services.get("chemicals").is_none());
    let m = overlay["method"].as_array().unwrap().last().unwrap();
    assert_eq!(m["known"].as_bool(), Some(false));
    assert_eq!(m["needs"][0].as_str(), Some("alkali_works"));
    assert!(m.get("found_after").is_none() && m.get("discover").is_none());
    assert_eq!(m["fixed_inputs"].as_bool(), Some(true));
    assert_eq!(m["inputs"]["chemicals"].as_float(), Some(0.1164));
    assert_eq!(m["inputs"]["lime"].as_float(), Some(0.04877));
    assert!((m["K0"].as_float().unwrap() * 12.0 * 16.3 - 3000.0 * 0.45359237 * 40.0).abs() < 10.0);
    let c = w.cards.last().unwrap();
    assert_eq!(c.acc.folds["nat:grass"].0, "hay at 3 t a hectare by plough and sickle");
    close(c.acc.folds["nat:grass"].1 / (7.0 * 16.3), 0.6528640451);
    assert!(c.acc.rent > 0.0);
}

#[test]
fn the_card_buys_soda_and_lime_and_pays_for_the_animals_keep() {
    let mx = matter();
    let r = mx.row(soap::ROW).unwrap();
    let bill = plant_bills::bill_for(&mx.e.m, &mx.e.d, &mx.e.pr, r).unwrap();
    assert_eq!(bill.key, "heavy chemicals:soap pan");
    assert!(bill.estimated);
    close(bill.least, 3000.0 * 0.45359237 * 40.0);
    assert!(plant_bills::unsourced(mx.e.pr.extra_bills[0]).is_empty());

    let mut game = compile::read_game(CONTENT).unwrap();
    let hand = compile::read_hand(HAND).unwrap();
    let (map, _) = compile::build_map(mx, &game, &hand).unwrap();
    let kg = game.unit_kg("chemicals").unwrap();
    game.goods.push(GGood { name: "hard_soap".into(), unit_t: Some(kg / 1000.0), ..Default::default() });
    let gm = GMethod { name: "soap_works".into(), output: "hard_soap".into(), a0: 1.0, ..Default::default() };
    let diet = compile::read_diet(compile::DIET).unwrap();
    let hm = HandMethod { row: Some(soap::ROW.into()), fold: diet.basket["staple"].fold.clone(), ..Default::default() };
    let c = compile::method_card(mx, &game, &hand, &map, &Default::default(), &gm, &hm).unwrap();
    close(c.per_unit, kg);
    close(c.share, 1.0);
    close(c.acc.inputs["chemicals"], 0.1164257041);
    close(c.acc.inputs["lime"] * game.unit_kg("lime").unwrap() / kg, 0.0813885842);
    let (source, tallow) = &c.acc.folds["nat:tallow"];
    assert_eq!(source, "keep a dairy cow (a year): its tallow");
    close(tallow / kg, 0.6528640451);
    close(c.acc.folds["nat:grass"].1, 7.0 * tallow);
    assert!(c.acc.sites["farmland"] > 0.0);
    assert!(c.acc.dropped.is_empty(), "{:?}", c.acc.dropped);
    assert!(c.acc.heat > 0.0);
    assert!(c.acc.labour_h() > c.own.iter().sum::<f64>());
    let cap = c.capital.unwrap();
    for (good, amount) in [("iron", 345.5), ("bricks", 1715.0), ("lumber", 104.3)] {
        close(cap[good] * game.unit_kg(good).unwrap(), amount / bill.least * kg * 12.0);
    }
}
