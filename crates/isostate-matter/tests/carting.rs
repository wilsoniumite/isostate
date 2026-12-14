//! Carting, pipelines and the journey back (docs/designs/matter-carting.md), asleep behind p.era.carting and
//! p.era.back. Every test here plays with the switches named in it, and every other off.

use std::collections::HashSet;

use isostate_matter::carting;
use isostate_matter::haul::{Course, Haulage, Mode};
use isostate_matter::kinds;
use isostate_matter::principles::{self, Principles, Settings};
use isostate_matter::{Data, Menu};

fn menu(carting: bool, back: bool) -> (Data, Menu, Principles) {
    let d = Data::earth();
    let mut s = Settings::default();
    s.era.carting = carting;
    s.era.back = back;
    let (m, pr) = principles::build(&d, &s);
    (d, m, pr)
}

fn step(name: &str) -> isostate_matter::capability::Capability {
    principles::steps().into_iter().find(|c| c.name == name).unwrap()
}

fn ore(m: &Menu, d: &Data, deposit: &str) -> usize {
    let i = principles::shallow_typical(d, deposit).unwrap();
    m.good(&format!("ore:{i}")).unwrap()
}

#[test]
fn atoms_balance_and_no_hours_below_nought_with_both_on() {
    let (d, m, pr) = menu(true, true);
    let mut worst = 0.0f64;
    for r in &m.rows {
        assert!(r.labour.is_finite() && r.labour >= 0.0 && r.plant.is_finite() && r.plant >= 0.0, "row '{}' has hours {} and {}", r.name, r.labour, r.plant);
        assert!(r.ins.iter().chain(&r.outs).all(|x| x.1.is_finite() && x.1 >= 0.0), "row '{}' has an amount past sense", r.name);
        if m.from_nature(r) {
            continue;
        }
        worst = worst.max(m.imbalance(r, d.el.n()).iter().fold(0.0f64, |a, b| a.max(b.abs())));
    }
    assert!(worst <= 1e-9, "a row loses or makes {worst:e} mol");
    // a mine row that takes its lead stays nature's: the lead is a product, with no atoms
    let coal = ore(&m, &d, "bituminous coal field");
    let mine = m.rows.iter().find(|r| r.class == "mine" && r.main == coal).unwrap();
    assert!(m.from_nature(mine) && mine.ins.iter().any(|x| m.goods[x.0].atoms.is_empty() && m.goods[x.0].name.contains("sold as mined")));
    // no price is NaN at any step: a cost that cannot be computed is no price, never a free good
    for c in principles::steps() {
        let p = principles::prices(&m, &pr.settings, &c);
        assert!(p.p.iter().all(|x| !x.is_nan() && *x >= 0.0), "step {}: a NaN or a price below nought", c.name);
    }
}

#[test]
fn a_mine_row_s_price_rises_with_its_lead() {
    let (d, off, _) = menu(false, false);
    let (_, on, pr) = menu(true, false);
    let cap = step("1750");
    let s = &pr.settings;
    for dep in ["bituminous coal field", "limestone", "fireclay and kaolin", "ironstone of the coal measures"] {
        let (a, b) = (ore(&off, &d, dep), ore(&on, &d, dep));
        let p0 = principles::prices(&off, &Settings::default(), &cap).p[a];
        let p1 = principles::prices(&on, s, &cap).p[b];
        assert!(p1 > p0, "{dep}: at the works {p1} is not above the face's {p0}");
        // twice the lead: dearer again
        let mut longer = on.clone();
        let lead = on.good("prod:lead:bulk").unwrap();
        for r in longer.rows.iter_mut().filter(|r| r.class == "mine" && r.main == b) {
            for x in r.ins.iter_mut().filter(|x| x.0 == lead) {
                x.1 *= 2.0;
            }
        }
        let p2 = principles::prices(&longer, s, &cap).p[b];
        // nearly as much again (not exactly: coal is carted, and carriage burns coal, so the step is not linear)
        assert!(p2 > p1 && ((p2 - p1) / (p1 - p0) - 1.0).abs() < 0.05, "{dep}: twice the lead gives {p2} against {p1} and {p0}");
    }
}

#[test]
fn oil_costs_more_delivered_and_gas_no_longer_comes_free() {
    let (_, off, _) = menu(false, false);
    let (_, on, pr) = menu(true, false);
    let cap = step("1900");
    let p0 = principles::prices(&off, &Settings::default(), &cap);
    let p1 = principles::prices(&on, &pr.settings, &cap);
    for k in ["min:crude oil", "min:methane"] {
        let (a, b) = (off.good(k).unwrap(), on.good(k).unwrap());
        assert!(p1.p[b].is_finite() && p1.p[b] > p0.p[a], "{k}: delivered {} against the well's {}", p1.p[b], p0.p[a]);
    }
    // gas goes by pipe alone, and the pipe has a price
    let gp = on.good("prod:carriage:gas_pipe").unwrap();
    assert!(p1.p[gp].is_finite() && p1.p[gp] > 0.0);
    let gas_plants: Vec<_> = on.rows.iter().filter(|r| r.class == "concentrate" && r.name.starts_with("gas plant")).collect();
    assert!(!gas_plants.is_empty() && gas_plants.iter().all(|r| r.in_of(gp) > 0.0));
    for lead in ["prod:lead:bulk", "prod:lead:ore"] {
        let g = on.good(lead).unwrap();
        assert!(on.rows.iter().filter(|r| r.main == g).all(|r| r.in_of(gp) == 0.0 && on.good("prod:carriage:pipe").is_none_or(|p| r.in_of(p) == 0.0)),
            "{lead}: a solid by pipe");
    }
    // the pipe waits for the oil industry
    let early = principles::prices(&on, &pr.settings, &step("1850"));
    assert!(early.p[gp].is_infinite());
}

#[test]
fn the_return_raises_a_mode_s_price_by_the_factor_its_data_say() {
    let (_, off, _) = menu(false, false);
    let (_, on, pr) = menu(false, true);
    assert_eq!(off.rows.len(), on.rows.len(), "the journey back adds no row");
    for (mode, key) in [("road", "prod:carriage:road"), ("rail", "prod:carriage:rail"), ("sea", "prod:carriage:sea")] {
        let k = carting::empty_k(mode, false);
        assert!(k > 0.0 && k < 1.0, "{mode}: {k}");
        let g = off.good(key).unwrap();
        let mut n = 0;
        for (a, b) in off.rows.iter().zip(&on.rows).filter(|(a, _)| a.main == g && a.class == "carriage") {
            assert_eq!(a.name, b.name);
            // per unit carried: add_row scales a row by the mass of its inputs, products and work among them
            let f = (b.labour / b.out_of(g)) / (a.labour / a.out_of(g));
            assert!((f - (1.0 + k)).abs() < 1e-9, "{mode}: '{}' hours x {f} not {}", a.name, 1.0 + k);
            n += 1;
        }
        assert!(n > 0);
        // the mode's price rises, by no more than the factor (the load's own rolling does not come back)
        for c in principles::steps() {
            let p0 = principles::prices(&off, &Settings::default(), &c).p[g];
            let p1 = principles::prices(&on, &pr.settings, &c).p[g];
            if p0.is_finite() {
                assert!(p1 > p0 && p1 <= p0 * (1.0 + k) * (1.0 + 1e-9), "{mode} at {}: {p1} against {p0} and the factor {}", c.name, 1.0 + k);
            }
        }
    }
    // a mineral lead takes the extra empty running of its mode's mineral traffic, as more tonne-km
    let (_, both, _) = menu(true, true);
    let bulk = both.good("prod:lead:bulk").unwrap();
    let road = both.good("prod:carriage:road").unwrap();
    let r = both.rows.iter().find(|r| r.main == bulk && r.in_of(road) > 0.0).unwrap();
    assert!((r.in_of(road) / r.out_of(bulk) - (1.0 + carting::empty_k("road", true) - carting::empty_k("road", false))).abs() < 1e-12);
}

#[test]
fn every_row_the_build_writes_has_carriage_s_kind() {
    let (d, off, _) = menu(false, false);
    let (_, on, pr) = menu(true, true);
    let carriage = kinds::by_name("carriage").unwrap();
    assert!(on.rows.len() > off.rows.len());
    for r in off.rows.len()..on.rows.len() {
        assert_eq!(on.rows[r].class, "carriage");
        assert_eq!(kinds::kind_of(&on, &d, &pr, r), Some(carriage), "row '{}'", on.rows[r].name);
    }
    // and every row of the menu still has exactly one kind
    let k = kinds::of_menu(&on, &d, &pr);
    assert!(k.iter().all(|x| x.is_some()), "{} rows with no kind or two", k.iter().filter(|x| x.is_none()).count());
}

#[test]
fn no_row_twice() {
    // the lead is laid on rows already in the menu, after their key was filed; no two rows may be alike
    let (_, m, _) = menu(true, true);
    let mut seen = HashSet::new();
    for r in &m.rows {
        let key = format!("{}|{:?}|{:?}|{:?}|{:?}", r.class, r.ins.iter().map(|x| (x.0, (x.1 * 1e9).round() as i64)).collect::<Vec<_>>(),
            r.outs.iter().map(|x| (x.0, (x.1 * 1e9).round() as i64)).collect::<Vec<_>>(), r.req.keys, (r.req.t_c * 10.0).round() as i64);
        assert!(seen.insert(key), "row '{}' is written twice", r.name);
    }
}

#[test]
fn off_gives_main() {
    let (d, m, _) = menu(false, false);
    for k in ["prod:lead:bulk", "prod:lead:ore", "prod:lead:oil", "prod:carriage:pipe", "prod:carriage:gas_pipe"] {
        assert!(m.good(k).is_none(), "{k} is written with carting off");
    }
    assert!(carting::carted(&m, &d).is_empty());
    // every road and rail row wears its way by a thousandth, its travel one way
    for key in ["prod:carriage:road", "prod:carriage:rail"] {
        let g = m.good(key).unwrap();
        for r in m.rows.iter().filter(|r| r.main == g) {
            let way = r.ins[0].1 / r.out_of(g);
            assert!((way / 1e-3 - 1.0).abs() < 1e-12, "'{}': {way}", r.name);
        }
    }
    // Haulage's prices are unchanged: the core's figure is a charged freight, which pays the way back
    let h = Haulage { g: 9.81, climb: true, modes: Mode::ALL.to_vec() };
    let flat = Course { length_km: 20.0, ..Default::default() };
    let up = Course { length_km: 20.0, up_m: 400.0, ..Default::default() };
    let sea = Course { length_km: 20.0, by_sea: true, ..Default::default() };
    let pinned = [(h.price(&flat, Mode::Pack), 6.948775055679286), (h.price(&flat, Mode::Cart), 3.126948775055679), (h.price(&flat, Mode::Canal), 0.9033407572383072),
        (h.price(&flat, Mode::Rail), 1.0423162583518928), (h.price(&sea, Mode::Sea), 2.3625835189309576), (h.price(&up, Mode::Cart), 5.211581291759464),
        (h.price(&up, Mode::Rail), 5.906458797327393)];
    for (i, (a, b)) in pinned.iter().enumerate() {
        let a = a.unwrap();
        assert!((a - b).abs() <= 1e-12 * b, "Haulage's price {i}: {a} against {b}");
    }
}
