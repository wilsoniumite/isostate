//! Energy counted as history counts it (docs/designs/matter-energy-count.md at v0.6.0): `history::fuel_by_source` counts a fuel at its
//! heating value where a row burns it and not where a row takes it as a material, on a menu made by hand; on Earth's menu, with
//! every switch off and with all seven on, every row that takes a fuel is counted as burning it, as making another fuel of it,
//! or as taking it for a use a list names, and none is in none; the heating value is the one the furnaces reckon; and every new
//! measure is in `MEASURES` and `Measures::get` gives it. No test here solves a year, so none leans on an island's history.
//! Every test here is set aside since 15 December 2026 (`#[ignore]`, with its reason; the crate's README, "Matter's own
//! dynamics"): energy counted as history counts it was a measure of matter's own run, which is no longer read against history.

use isostate_matter::history;
use isostate_matter::principles::Settings;
use isostate_matter::rulers::{self, Measures};
use isostate_matter::solve::Prices;
use isostate_matter::{worlds, Data, Good, Kind, Menu, Req, Row};

fn all_on() -> Settings {
    let mut s = Settings::default();
    for k in ["tasks", "plant", "carting", "back", "reach", "drilling"] {
        s.set(&format!("era.{k}"), 1.0).unwrap();
    }
    s
}

fn row(class: &'static str, name: &str, ins: Vec<(usize, f64)>, outs: Vec<(usize, f64)>) -> Row {
    let main = outs[0].0;
    Row { class, name: name.into(), ins, outs, waste: vec![], labour: 0.0, plant: 0.0, sites: vec![], req: Req::default(), main }
}

#[test]
#[ignore = "matter's own history run is no longer read against history since 15 December 2026: the game engine computes with matter's compiled content; see docs/designs/matter-route.md at v0.6.0"]
fn a_fuel_is_counted_where_it_is_burnt_and_not_where_it_is_a_material() {
    let d = Data::earth();
    let mut m = Menu::default();
    // crude oil, CH1.85 a kilogram
    let mut atoms = vec![0.0; d.el.n()];
    let mol = 1000.0 / (d.el.get("C").mass + 1.85 * d.el.get("H").mass);
    atoms[d.el.idx("C")] = mol;
    atoms[d.el.idx("H")] = 1.85 * mol;
    let mut add = |key: &str, kind: Kind, atoms: Vec<f64>| m.add_good(key.into(), Good { name: key.trim_start_matches("min:").into(), kind, atoms }).0;
    let oil = add("min:crude oil", Kind::Mineral(d.mins.idx("crude oil")), atoms);
    let heat = add("heat:200", Kind::Heat(200), vec![]);
    let light = add("prod:light", Kind::Mix(vec![]), vec![]);
    let ic = add("prod:work:ic", Kind::Mix(vec![]), vec![]);
    let travel = add("prod:svc:travel", Kind::Mix(vec![]), vec![]);
    let plastic = add("mat:plastic", Kind::Mix(vec![]), vec![]);
    m.rows = vec![
        row("concentrate", "draw the oil", vec![], vec![(oil, 4.0)]),
        row("furnace", "burn crude oil with natural draught in fireclay at 200 C", vec![(oil, 1.0)], vec![(heat, 20.0)]),
        row("light", "an oil lamp", vec![(oil, 0.1)], vec![(light, 1.0)]),
        row("engine", "an oil engine", vec![(oil, 0.2)], vec![(ic, 1.0)]),
        row("way", "by motor car", vec![(oil, 0.3)], vec![(travel, 1.0)]),
        row("material", "plastic from oil", vec![(oil, 2.0)], vec![(plastic, 1.0)]),
    ];
    let n = m.goods.len();
    let p = Prices { p: vec![0.0; n], best: vec![None; n], sweeps: 0, converged: true };
    let x = vec![1.0; m.rows.len()];
    let f = history::fuel_by_source(&m, &d, &p, &x);
    let h = history::heating_value(&d, &m, oil);
    assert!(h > 40.0 && h < 50.0, "crude oil's heating value {h} MJ a kg");
    let near = |a: f64, b: f64| (a - b).abs() <= 1e-9 * b.abs().max(1.0);
    assert!(near(f.burnt_total(), 1.6 * h), "burnt {} against {}", f.burnt_total(), 1.6 * h);
    assert_eq!(f.burnt.keys().copied().collect::<Vec<_>>(), vec!["oil"]);
    for (k, q) in [("furnaces", 1.0), ("lamps", 0.1), ("engines", 0.2), ("ways", 0.3)] {
        assert!(near(f.burnt_by_kind[k], q * h), "{k}: {} against {}", f.burnt_by_kind[k], q * h);
    }
    assert!(near(f.material_total(), 2.0 * h), "as a material {} against {}", f.material_total(), 2.0 * h);
    assert!(near(f.drawn_total(), 4.0 * h) && f.drawn.contains_key("oil"), "drawn {:?}", f.drawn);
    assert_eq!(f.unnamed, 0.0);
    assert!(near(f.left, 0.4 * h), "left over {} against {}", f.left, 0.4 * h);
    // the measure as history counts it takes the fuel drawn, never the fuel burnt
    let hc = history::energy_as_history(&m, &d, &p, &x);
    assert!(near(hc.parts["oil"], 4.0 * h) && near(hc.total(), 4.0 * h), "{:?}", hc.parts);
}

#[test]
#[ignore = "matter's own history run is no longer read against history since 15 December 2026: the game engine computes with matter's compiled content; see docs/designs/matter-route.md at v0.6.0"]
fn on_earths_menu_every_row_that_takes_a_fuel_is_counted_one_way() {
    for (what, s) in [("every switch off", Settings::default()), ("all seven on", all_on())] {
        let e = worlds::setup_with(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None, &s);
        let m = &e.m;
        let fuel = history::fuel_goods(m);
        let primary = history::primary_fuels(&e.d, m);
        let keys = history::good_keys(m);
        let mut kinds = std::collections::BTreeSet::new();
        let mut neither = Vec::new();
        for (r, row) in m.rows.iter().enumerate() {
            if !row.ins.iter().any(|i| fuel[i.0] || primary[i.0]) {
                continue;
            }
            let makes = row.outs.iter().any(|o| fuel[o.0] || primary[o.0]);
            if let Some(k) = history::burner(m, r, &keys[row.main]) {
                kinds.insert(k);
            } else if !(makes || row.class == "fuel") && history::material_use(row.class, &keys[row.main]).is_none() {
                neither.push(format!("{} (class {})", row.name, row.class));
            }
        }
        assert!(neither.is_empty(), "{what}: rows that take a fuel and are counted neither as burning it nor as taking it for a named use: {neither:?}");
        for k in ["furnaces", "lamps", "engines", "carriage", "ways"] {
            assert!(kinds.contains(k), "{what}: no row burns a fuel as {k}");
        }
        // the ways that take a fuel and burn it: the cars, the airliners, the lorry, the container ship, the gas station
        for name in ["by motor bus", "a diesel lorry", "a combined-cycle gas station", "by jet airliner"] {
            let r = m.rows.iter().position(|x| x.class == "way" && x.name == name).unwrap_or_else(|| panic!("{what}: no way '{name}'"));
            assert_eq!(history::burner(m, r, &keys[m.rows[r].main]), Some("ways"), "{what}: {name}");
        }
        // one heating value a good: each furnace's hours of firing are 1e-4 h a MJ of its fuel at rules::furnace_rows' value
        if what == "every switch off" {
            let mut n = 0;
            for row in m.rows.iter().filter(|r| r.class == "furnace" && r.name.starts_with("burn ") && r.labour > 0.0) {
                let g = row.ins.iter().find(|i| !m.goods[i.0].is_free()).unwrap();
                let theirs = row.labour / 1e-4 / g.1;
                let ours = history::heating_value(&e.d, m, g.0);
                assert!((theirs / ours - 1.0).abs() < 1e-9, "{}: the furnace's {theirs} MJ a kg, the count's {ours}", row.name);
                n += 1;
            }
            assert!(n > 100, "{n} furnaces checked");
        }
    }
}

#[test]
#[ignore = "matter's own history run is no longer read against history since 15 December 2026: the game engine computes with matter's compiled content; see docs/designs/matter-route.md at v0.6.0"]
fn every_new_measure_is_named_and_given() {
    let m = Measures::default();
    for k in ["energy_hist_gj", "coal_share_hist", "wood_share_hist", "oil_share_hist", "gas_share_hist", "food_share_hist", "fodder_share_hist", "muscle_share_hist",
        "water_share_hist", "wind_share_hist", "elec_share_hist", "fuel_drawn_gj", "coal_share_of_drawn", "wood_share_of_drawn", "oil_share_of_drawn",
        "gas_share_of_drawn", "fuel_burnt_gj", "coal_share_of_burnt", "wood_share_of_burnt", "oil_share_of_burnt", "gas_share_of_burnt", "hay_kg"]
    {
        assert!(rulers::MEASURES.contains(&k), "{k} is not in MEASURES");
        assert!(m.get(k).is_some(), "Measures::get gives no {k}");
    }
    // the energy rulers of Warde and the EIA are set against the new count
    let t = rulers::table();
    for (key, measure) in [("energy_gj_ew", "energy_hist_gj"), ("coal_share_ew", "coal_share_hist"), ("oil_share_ew", "oil_share_hist"),
        ("muscle_share_ew_1870", "muscle_share_hist"), ("coal_share_fuels_us", "coal_share_of_drawn"), ("wood_share_fuels_us", "wood_share_of_drawn"),
        ("oil_share_fuels_us", "oil_share_of_drawn")]
    {
        assert_eq!(t.ruler(key).map(|r| r.measure.as_str()), Some(measure), "{key}");
    }
}
