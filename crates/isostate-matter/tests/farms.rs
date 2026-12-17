//! Farm size and machines that come whole (docs/designs/matter-farm-size.md at v0.6.0): `p.era.farms` off writes nothing;
//! on, every horse-method crop takes a whole hectare of tillage in the classes' shares, no year allows the
//! traction engine's general draught, each class's factor is its stated ratio, a step keeps its atoms and books
//! and its prices are the same at any thread count, and every new row has a kind. Every test plays with the
//! switches it names and every other off; no whole history run (examples/farms.rs runs it).

use isostate_matter::era;
use isostate_matter::farms::{self, Maker};
use isostate_matter::principles::{self, Settings};
use isostate_matter::{history, kinds, worlds};

fn with(on: &[&str]) -> Settings {
    let mut s = Settings::default();
    for k in on {
        s.set(&format!("era.{k}"), 1.0).unwrap();
    }
    s
}

/// The route's six (tasks turns hand on) and farms.
const SIX: [&str; 6] = ["tasks", "plant", "carting", "back", "reach", "drilling"];

fn earth_with(s: &Settings) -> worlds::Setup {
    worlds::setup_with(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None, s)
}

#[test]
fn off_writes_nothing() {
    let e = earth_with(&Settings::default());
    let m = &e.m;
    assert!(m.index.keys().all(|k| !k.starts_with("prod:tillage")), "a tillage good with the switch off");
    assert!(m.rows.iter().all(|r| r.class != farms::CLASS), "a tillage row with the switch off");
    let (draught, land) = (m.good("draught").unwrap(), m.good("nat:land").unwrap());
    let df = farms::draft(e.d.world.g);
    let mut n = 0;
    for r in m.rows.iter().filter(|r| farms::is_horse_crop(r)) {
        // living.rs's methods table: 300 MJ a hectare by plough and sickle, 400 by reaper and thresher, times draft
        let w_ha = if r.name.ends_with("by plough and sickle") { 300.0 } else { 400.0 };
        let got = r.in_of(draught) / r.in_of(land);
        assert!((got - w_ha * df).abs() <= 1e-9 * w_ha, "{}: {got} MJ of draught a hectare", r.name);
        n += 1;
    }
    assert!(n > 0);
    let tr: Vec<_> = m.rows.iter().filter(|r| r.name == farms::TRACTION_ROW).collect();
    assert_eq!(tr.len(), 1);
    assert_eq!(tr[0].req.keys, vec!["traction_engine"]);
}

#[test]
fn on_each_horse_crop_takes_a_whole_hectare_of_tillage_and_no_year_allows_the_general_traction_engine() {
    let s = with(&["farms"]);
    let e = earth_with(&s);
    let m = &e.m;
    let land = m.good("nat:land").unwrap();
    let goods: Vec<usize> = farms::table().class.iter().map(|c| m.good(&farms::good_key(c)).unwrap()).collect();
    let mut n = 0;
    for r in m.rows.iter().filter(|r| farms::is_horse_crop(r)) {
        let sum: f64 = goods.iter().map(|&g| r.in_of(g)).sum::<f64>() / r.in_of(land);
        assert!((sum - 1.0).abs() <= 1e-12, "{}: its classes' shares sum to {sum}", r.name);
        n += 1;
    }
    assert!(n > 0);
    // the tractor's rows are left alone
    assert!(m.rows.iter().filter(|r| r.class == "crop" && r.name.ends_with("by tractor and combine")).all(|r| goods.iter().all(|&g| r.in_of(g) == 0.0)));
    let tr = m.rows.iter().position(|r| r.name == farms::TRACTION_ROW).unwrap();
    for y in history::decades() {
        let cap = history::capability_with(y, &e.top, &s.era);
        assert!(!cap.allows(&m.rows[tr].req), "{y} allows the traction engine's general draught");
    }
    // and the set's own rows are allowed from the key's year
    let set_rows: Vec<usize> = m.rows.iter().enumerate().filter(|(_, r)| matches!(farms::row_of(r), Some((_, Maker::Own | Maker::Hire)))).map(|x| x.0).collect();
    assert_eq!(set_rows.len(), 2 * farms::table().class.len());
    let cap = history::capability_with(1860, &e.top, &s.era);
    assert!(set_rows.iter().all(|&r| cap.allows(&m.rows[r].req)));
}

#[test]
fn every_class_s_factor_is_at_least_one_and_its_stated_ratio() {
    let (_, _, ha_year, ..) = farms::set();
    for c in &farms::table().class {
        let f = farms::factor(c);
        assert!(f >= 1.0, "{}: {f}", c.name);
        assert_eq!(f, (ha_year / farms::tilled_ha(c)).max(1.0));
        // the own set's wear a hectare is the set's year's wear over the class's tilled hectares (or the set's)
        let w = farms::way(c, Maker::Own, 0.06, false);
        let (_, _, _, value_h, life, _) = farms::set();
        assert!((w.wear - value_h / life * f / ha_year).abs() <= 1e-12 * w.wear);
        assert_eq!(w.interest, 0.0);
    }
    assert!((farms::shares().iter().sum::<f64>() - 1.0).abs() <= 1e-12);
}

#[test]
fn on_a_step_keeps_its_atoms_and_its_books_alone_and_with_the_six() {
    for s in [with(&["farms"]), with(&[&SIX[..], &["farms"]].concat())] {
        let e = earth_with(&s);
        let n_el = e.d.el.n();
        let cap = era::step_capability(principles::step("1900"), &s.era);
        let at = era::step_prices(&e.m, &e.d, &e.pr, &cap);
        let ym = &*at.menu;
        let mut worst = (0.0f64, String::new());
        for r in &ym.rows {
            let x = ym.imbalance(r, n_el).iter().fold(0.0f64, |a, b| a.max(b.abs()));
            if x > worst.0 {
                worst = (x, r.name.clone());
            }
        }
        assert!(worst.0 <= 1e-9, "row '{}' is out by {:e} mol", worst.1, worst.0);
        let allowed = ym.allowed(&cap);
        let rents = principles::rents(ym, &e.pr.settings);
        let (under, gap) = history::books_recursion(ym, &allowed, &at.p, &rents);
        assert!(under < 1e-9 && gap < 1e-9, "books {under:e} {gap:e}");
        assert!(at.p.p.iter().all(|x| !x.is_nan()), "a NaN price");
        // every tillage good has a price at 1900
        for c in &farms::table().class {
            let g = ym.good(&farms::good_key(c)).unwrap();
            assert!(at.p.p[g].is_finite(), "{}: no price", c.name);
        }
    }
}

#[test]
fn on_with_the_six_a_step_s_prices_are_bit_identical_at_any_thread_count() {
    let run = |threads: usize| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        pool.install(|| {
            let s = with(&[&SIX[..], &["farms"]].concat());
            let e = earth_with(&s);
            let cap = era::step_capability(principles::step("1900"), &s.era);
            let at = era::step_prices(&e.m, &e.d, &e.pr, &cap);
            let mut f: Vec<u64> = at.p.p.iter().map(|x| x.to_bits()).collect();
            for r in &at.menu.rows {
                f.push(r.labour.to_bits());
                f.push(r.plant.to_bits());
            }
            f
        })
    };
    assert_eq!(run(1), run(4));
}

#[test]
fn every_new_row_has_a_kind() {
    let e = earth_with(&with(&["farms"]));
    let rows: Vec<usize> = e.m.rows.iter().enumerate().filter(|(_, r)| r.class == farms::CLASS).map(|x| x.0).collect();
    assert_eq!(rows.len(), 3 * farms::table().class.len());
    for r in rows {
        assert!(kinds::kind_of(&e.m, &e.d, &e.pr, r).is_some(), "'{}' has no kind", e.m.rows[r].name);
    }
}
