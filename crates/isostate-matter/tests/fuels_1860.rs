//! Oil and gas by their dated ways (docs/designs/matter-fuels-1860.md at v0.6.0), on Earth's menu with every switch off: every row
//! that burns a liquid fuel, crude or refined, needs the atomising burner (`oil_burner`); every gas well needs the gas
//! main (`gas_main`) and no oil well does; an oil well's hours hold its care (`tend_oil_h_t` of data/reach.toml times its
//! crude); and the hand pass leaves no well's hours at nought. Each test plays with every switch off but the one it
//! names (`p.era.hand` in the last).

use isostate_matter::capability::Dug;
use isostate_matter::era::{self, Before, Carry, EraCtx};
use isostate_matter::menu::Kind;
use isostate_matter::principles::{self, Settings};
use isostate_matter::{history, kinds, reach, worlds};

fn earth_with(s: &Settings) -> worlds::Setup {
    worlds::setup_with(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None, s)
}

const LIQUIDS: [&str; 4] = ["C8H18", "C12H26", "C16H34", "C30H62"];

/// The rows that mine an ore drawn by a well: (row, the ore's first mineral's class, the ore's share of crude oil).
fn wells(e: &worlds::Setup) -> Vec<(usize, String, f64)> {
    let mut out = vec![];
    for (r, row) in e.m.rows.iter().enumerate() {
        if row.class != "mine" {
            continue;
        }
        let Kind::Ore(i) = e.m.goods[row.main].kind else { continue };
        let o = &e.d.ores[i];
        if e.d.deposits[o.deposit].method != "well" {
            continue;
        }
        let crude: f64 = o.minerals.iter().filter(|&&(m, _)| e.d.mins.list[m].name == "crude oil").map(|x| x.1).sum();
        out.push((r, e.d.mins.list[o.minerals[0].0].class.clone(), crude));
    }
    out
}

#[test]
fn a_liquid_fuel_is_burnt_only_through_the_burner() {
    let e = earth_with(&Settings::default());
    let crude = e.m.good("min:crude oil").expect("crude oil is a good");
    let liquids: Vec<usize> = LIQUIDS.iter().filter_map(|k| e.m.good(&format!("cpd:{k}"))).collect();
    assert_eq!(liquids.len(), LIQUIDS.len(), "a refined liquid is not on the menu");
    let (mut n_crude, mut n_liquid) = (0, 0);
    for row in e.m.rows.iter().filter(|r| r.class == "furnace" && r.name.starts_with("burn ")) {
        let fuel = row.ins[0].0;
        if fuel == crude || liquids.contains(&fuel) {
            assert!(row.req.keys.contains(&"oil_burner"), "{} burns a liquid fuel without the atomising burner", row.name);
            if fuel == crude {
                n_crude += 1;
            } else {
                n_liquid += 1;
            }
        }
    }
    // crude is burnt raw through the burner (no ban), and the refined liquids too
    assert!(n_crude > 0 && n_liquid > 0, "burn rows: crude {n_crude}, refined {n_liquid}");
    // the key is known from 1870, not before
    let top = &e.top;
    assert!(!history::capability(1860, top).keys.contains("oil_burner") && history::capability(1870, top).keys.contains("oil_burner"));
}

#[test]
fn a_gas_well_waits_for_the_gas_main() {
    let e = earth_with(&Settings::default());
    let ws = wells(&e);
    let (mut n_gas, mut n_oil) = (0, 0);
    for (r, class, crude) in &ws {
        let row = &e.m.rows[*r];
        assert_eq!(row.req.dug, Dug::Well);
        if class == "gas" {
            n_gas += 1;
            assert!(row.req.keys.contains(&"gas_main"), "the gas well {} does not need the gas main", row.name);
            assert!(!row.req.keys.contains(&"refinery"), "the gas well {} still needs the refinery", row.name);
        } else {
            assert!(!row.req.keys.contains(&"gas_main"), "the well {} needs the gas main", row.name);
            if *crude > 0.0 {
                n_oil += 1;
                assert!(row.req.keys.contains(&"refinery"), "the oil well {} lost the refinery's key", row.name);
            }
        }
    }
    assert!(n_gas > 0 && n_oil > 0, "wells: gas {n_gas}, oil {n_oil}");
    let top = &e.top;
    assert!(!history::capability(1880, top).keys.contains("gas_main") && history::capability(1890, top).keys.contains("gas_main"));
}

#[test]
fn an_oil_well_s_hours_hold_its_care() {
    let e = earth_with(&Settings::default());
    let care = reach::file().rate("any", "tend_oil_h_t").expect("data/reach.toml's tend_oil_h_t");
    assert!(care > 0.0);
    let mut n = 0;
    for (r, _, crude) in wells(&e) {
        if crude <= 0.0 {
            continue;
        }
        n += 1;
        let row = &e.m.rows[r];
        // a row's labour is hours a kilogram of ore; the care is hours a tonne of crude
        let q = row.out_of(row.main);
        assert!(row.labour * 1000.0 >= care * crude * q * (1.0 - 1e-12), "{}: {} h a tonne, its care {}", row.name, row.labour * 1000.0 / q, care * crude);
    }
    assert!(n > 0, "no oil well on Earth's menu");
}

#[test]
fn the_hand_pass_leaves_no_well_at_nought() {
    let mut s = Settings::default();
    s.set("era.hand", 1.0).unwrap();
    let e = earth_with(&s);
    let of = kinds::of_menu(&e.m, &e.d, &e.pr);
    let ks = kinds::all();
    let cap = principles::step("1900");
    let before = Before::at_step(&e.m, &e.pr, &cap);
    let carry = Carry::default();
    let cx = EraCtx { year: 1900, at_step: false, cap: &cap, d: &e.d, pr: &e.pr, s: &e.pr.settings.era, before: &before, carry: &carry };
    let y = era::menu_at(&e.m, &cx);
    let mut n = 0;
    for (r, row) in y.rows.iter().enumerate() {
        if of[r].map(|k| ks[k].name.as_str()) != Some("wells and brines") {
            continue;
        }
        n += 1;
        assert!(row.labour > 0.0, "{}: the hand pass set its hours to nought (written {})", row.name, e.m.rows[r].labour);
    }
    assert!(n > 0, "no row of the kind 'wells and brines'");
}
