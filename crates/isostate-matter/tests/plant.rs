//! Plant as goods with a life (docs/designs/matter-plant-bills.md, "What matter does with a bill"), behind `p.era.plant`. Every test here runs with
//! the switches it names and every other off, and with plant.rs's TEST VALUES for bills (`test_values`), not the
//! game's (the crate's own, data/plant.toml, landed with plant in one batch; examples/plant.rs runs them).

use isostate_matter::era::{self, Before, Carry, EraCtx, EraSettings};
use isostate_matter::lp::Status;
use isostate_matter::plant::{self, test_values, Census, Plan, RowBills, Source};
use isostate_matter::plant_bills::Bill;
use isostate_matter::principles::{self, Principles, Settings};
use isostate_matter::solve::{self, Joint};
use isostate_matter::{history, kinds, worlds, Data, Menu};

fn earth_with(s: &Settings) -> worlds::Setup {
    worlds::setup_with(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None, s)
}

fn plant_on(r: f64) -> Settings {
    let mut s = Settings::default();
    s.era.plant = true;
    s.era.r = r;
    s
}

/// Earth's menu with plant on, built from the test bills.
fn earth_test(r: f64) -> worlds::Setup {
    plant::with_source(test_values::SOURCE, || earth_with(&plant_on(r)))
}

fn same_rows(a: &Menu, b: &Menu) -> bool {
    a.rows.len() == b.rows.len()
        && a.goods.len() == b.goods.len()
        && a.rows.iter().zip(&b.rows).all(|(x, y)| {
            x.class == y.class && x.name == y.name && x.ins == y.ins && x.outs == y.outs && x.labour.to_bits() == y.labour.to_bits()
                && x.plant.to_bits() == y.plant.to_bits() && x.sites == y.sites && x.req == y.req
        })
}

/// The year's menu of `e` at `year`, the decade before stood for by the year priced with every switch off.
fn year_menu(e: &worlds::Setup, year: i32) -> (Menu, isostate_matter::Capability) {
    let cap = history::capability(year, &e.top);
    let before = Before::at_step(&e.m, &e.pr, &cap);
    let carry = Carry::default();
    let cx = EraCtx { year, at_step: false, cap: &cap, d: &e.d, pr: &e.pr, s: &e.pr.settings.era, before: &before, carry: &carry };
    let y = plant::with_source(test_values::SOURCE, || era::menu_at(&e.m, &cx).into_owned());
    (y, cap)
}

#[test]
fn off_is_main_s() {
    let base = earth_with(&Settings::default());
    // the build with the switch off writes nothing, whatever the bills
    let off = plant::with_source(test_values::SOURCE, || earth_with(&Settings::default()));
    assert!(same_rows(&base.m, &off.m), "with plant off the build wrote rows");
    assert!(!off.pr.failed.iter().any(|f| f.starts_with("plant:")));
    // the pass with the switch off returns the menu unchanged
    let cap = history::capability(1850, &base.top);
    let before = Before::at_step(&base.m, &base.pr, &cap);
    let carry = Carry::default();
    let s = EraSettings::default();
    let cx = EraCtx { year: 1850, at_step: false, cap: &cap, d: &base.d, pr: &base.pr, s: &s, before: &before, carry: &carry };
    let rb = RowBills::with(&base.m, &base.d, &base.pr, &test_values::SOURCE);
    let mut y = base.m.clone();
    let c = plant::year_pass_with(&cx, &mut y, &rb, &[]);
    assert_eq!(c, Census::default());
    assert!(same_rows(&base.m, &y), "with plant off the pass moved the menu");
    // and with the crate's own bills (plant_bills', since the batch that landed them with plant) the build with plant on
    // writes two rows for each bill, its goods and its way in, all of plant's class, and leaves every other row as it was
    // (by name: goods' indices differ between menus built with plant on and off)
    let on = earth_with(&plant_on(0.06));
    assert!(!on.pr.failed.iter().any(|f| f.starts_with("plant:")), "{:?}", on.pr.failed);
    let added = on.m.rows.iter().filter(|r| r.class == "plant").count();
    assert_eq!(added, 2 * isostate_matter::plant_bills::bills().len(), "two rows for each of the crate's bills");
    let names = |m: &Menu| m.rows.iter().filter(|r| r.class != "plant").map(|r| r.name.clone()).collect::<Vec<_>>();
    assert_eq!(names(&base.m), names(&on.m), "with the crate's bills the build wrote rows other than plant's");
}

#[test]
fn atoms_and_books_balance_with_plant_goods_counted() {
    let base = earth_with(&Settings::default());
    let e = earth_test(0.06);
    let added: Vec<usize> = (0..e.m.rows.len()).filter(|&r| e.m.rows[r].class == "plant").collect();
    assert_eq!(added.len(), 2 * test_values::BILLS.len(), "two rows for each test bill, its goods and its way in: {:?}", e.pr.failed);
    assert_eq!(e.m.rows.len(), base.m.rows.len() + added.len());
    // every row the build writes has a kind, and it is plant's
    let plant_kind = kinds::by_name("plant").unwrap();
    for &r in &added {
        assert_eq!(kinds::kind_of(&e.m, &e.d, &e.pr, r), Some(plant_kind), "{}", e.m.rows[r].name);
    }
    for year in [1850, 1900] {
        let (y, cap) = year_menu(&e, year);
        let rb = RowBills::with(&e.m, &e.d, &e.pr, &test_values::SOURCE);
        assert!(rb.billed() > 0);
        let n_el = e.d.el.n();
        let mut worst = 0.0f64;
        for r in &y.rows {
            if y.from_nature(r) {
                continue;
            }
            worst = worst.max(y.imbalance(r, n_el).iter().fold(0.0f64, |a, b| a.max(b.abs())));
        }
        assert!(worst <= 1e-9, "{year}: a row loses or makes {worst:e} mol");
        // nature's rows stay nature's: the product carries no atoms
        assert_eq!(y.rows.iter().filter(|r| y.from_nature(r)).count(), e.m.rows.iter().filter(|r| e.m.from_nature(r)).count());
        // a row with a bill takes a unit of its plant for each unit of its good (the bill's unit: nothing converted)
        for (i, p) in rb.plan.iter().enumerate() {
            if let Plan::Billed(b) = p {
                let row = &y.rows[i];
                assert!((row.in_of(b.prod) - row.out_of(row.main)).abs() <= 1e-15 * row.out_of(row.main), "{}", row.name);
            }
        }
        // the books at the recursion's prices on the year's menu
        let allowed = y.allowed(&cap);
        let rents = principles::rents(&y, &e.pr.settings);
        let p = solve::recursion(&y, &allowed, Joint::Whole, &rents, 50_000);
        assert!(p.converged);
        let (under, gap) = history::books_recursion(&y, &allowed, &p, &rents);
        assert!(under <= 1e-9 && gap <= 1e-9, "{year}: books {under:e} {gap:e}");
        // and at the linear programme's, the plant of an ironworks and of a mine wanted (each chain holds iron, its
        // works made of iron, and the mines that feed it)
        for k in ["prod:plant:ironworks", "prod:plant:underground mines"] {
            let g = y.good(k).unwrap();
            let mut demand = vec![0.0; y.goods.len()];
            demand[g] = 1.0;
            let (sol, rows) = solve::activity(&y, &allowed, &demand, true);
            assert_eq!(sol.status, Status::Optimal, "{year}: {k}");
            let (pmax, active) = solve::books(&y, &allowed, &sol.prices, &sol.rents, &sol.x, &rows);
            assert!(pmax < 1e-9 && active < 1e-9, "{year}: {k}: the programme's books {pmax:e} {active:e}");
        }
    }
}

/// Where no row has two products and no site's capacity binds, the least labour of the linear programme is
/// the recursion's price, on the year's menu with the interest in its hours.
#[test]
fn the_solvers_agree_where_they_should() {
    let e = earth_test(0.06);
    let (mut y, cap) = year_menu(&e, 1850);
    for s in y.sites.iter_mut() {
        s.cap = None;
    }
    let mut allowed = y.allowed(&cap);
    for (i, r) in y.rows.iter().enumerate() {
        if r.outs.len() > 1 {
            allowed[i] = false;
        }
    }
    let rent = vec![0.0; y.sites.len()];
    let p = solve::recursion(&y, &allowed, Joint::Whole, &rent, 50_000);
    assert!(p.converged);
    // the goods whose chosen row takes a plant product, and the plant products themselves
    let rb = RowBills::with(&e.m, &e.d, &e.pr, &test_values::SOURCE);
    let mut goods: Vec<usize> = Vec::new();
    for g in 0..y.goods.len() {
        let Some(ri) = p.best[g] else { continue };
        if p.p[g].is_finite() && p.p[g] > 0.0 && (matches!(rb.plan[ri], Plan::Billed(_)) || y.rows[ri].class == "plant") && goods.len() < 8 {
            goods.push(g);
        }
    }
    let mut n = 0;
    for g in goods {
        let mut demand = vec![0.0; y.goods.len()];
        demand[g] = 1.0;
        let (sol, _) = solve::activity(&y, &allowed, &demand, true);
        assert_eq!(sol.status, Status::Optimal, "{}", y.goods[g].name);
        // (to 1e-5: the programme perturbs the right-hand side of a degenerate row by 1e-7 of its scale, lp.rs :123,
        // which the cycles through plant meet more often than the menu without it)
        let rel = sol.objective / p.p[g] - 1.0;
        assert!(rel.abs() < 1e-5, "{}: LP {} recursion {}", y.goods[g].name, sol.objective, p.p[g]);
        n += 1;
    }
    assert!(n >= 3, "{n} goods priced");
}

#[test]
fn the_step_s_fixed_point_converges_and_the_identity_holds() {
    for r in [0.05, 0.10] {
        let e = earth_test(r);
        for step in ["1850", "1950"] {
            let cap = principles::step(step);
            let a = plant::with_source(test_values::SOURCE, || era::step_prices(&e.m, &e.d, &e.pr, &cap));
            assert!(a.settled && a.rounds < era::STEP_ROUNDS, "r {r} step {step}: {} rounds, settled {}", a.rounds, a.settled);
            // p = Ap + wl + (r + 1/life)Kp, row by row: each good's chosen row priced again with its interest at
            // the fixed point's own prices
            let rents = principles::rents(&e.m, &e.pr.settings);
            let before = Before { p: a.p.p.clone(), rent: rents.clone(), x: None };
            let carry = Carry::default();
            let cx = EraCtx { year: step.parse().unwrap(), at_step: true, cap: &cap, d: &e.d, pr: &e.pr, s: &e.pr.settings.era, before: &before, carry: &carry };
            let y = plant::with_source(test_values::SOURCE, || era::menu_at(&e.m, &cx).into_owned());
            let rb = RowBills::with(&e.m, &e.d, &e.pr, &test_values::SOURCE);
            let mut checked = 0;
            let mut billed = 0;
            let mut worst = 0.0f64;
            for g in 0..y.goods.len() {
                let Some(ri) = a.p.best[g] else { continue };
                if !a.p.p[g].is_finite() || a.p.p[g] <= 0.0 {
                    continue;
                }
                let row = &y.rows[ri];
                let q = row.out_of(g);
                let s = row.in_of(g);
                let mut c = row.hours();
                for &(h, x) in &row.ins {
                    if h != g {
                        c += x * a.p.p[h];
                    }
                }
                for &(si, x) in &row.sites {
                    c += x * rents[si];
                }
                let u = c / (q - s);
                worst = worst.max((u - a.p.p[g]).abs() / a.p.p[g]);
                checked += 1;
                if matches!(rb.plan[ri], Plan::Billed(_)) {
                    billed += 1;
                }
            }
            assert!(worst <= 1e-6, "r {r} step {step}: a price is {worst:e} off its row's cost");
            assert!(checked > 100 && billed > 0, "r {r} step {step}: {checked} goods, {billed} by rows with a bill");
        }
    }
}

#[test]
fn the_carry_builds_for_growth_and_not_for_a_steady_activity() {
    let e = earth_test(0.06);
    let rb = RowBills::with(&e.m, &e.d, &e.pr, &test_values::SOURCE);
    let (ib, b) = rb.plan.iter().enumerate().find_map(|(i, p)| if let Plan::Billed(b) = p { Some((i, b.clone())) } else { None }).unwrap();
    let (id, st) = rb.plan.iter().enumerate().find_map(|(i, p)| if let Plan::Durable(_, s) = p { Some((i, s.clone())) } else { None }).unwrap();
    let n = e.m.rows.len();
    let q = e.m.rows[ib].out_of(e.m.rows[ib].main);
    let mut x = vec![0.0; n];
    // a billed row whose least size does not bind: its output is far above one least works
    let big = 10.0 * b.least.max(1.0) / q;
    x[ib] = big;
    x[id] = 500.0;
    let mut c = plant::Carry::default();
    // the first decade starts with what it needs
    c.after_year_with(1750, &e.m, &rb, &x);
    assert!(c.extra_demand_with().is_none());
    // the billed row grows threefold: its new works, life years of the product, spread over the next decade
    let mut x2 = x.clone();
    x2[ib] = 3.0 * big;
    assert_eq!(c.least[ib], 1.0);
    c.after_year_with(1760, &e.m, &rb, &x2);
    let d = c.extra_demand_with().expect("growth adds new plant");
    let want = 2.0 * big * q * b.life / plant::YEARS_A_DECADE;
    assert!((d[b.prod] - want).abs() <= 1e-12 * want, "{} against {want}", d[b.prod]);
    assert_eq!(d.iter().filter(|&&v| v > 0.0).count(), 1, "the steady durable row built something");
    // held steady: nothing more
    c.after_year_with(1770, &e.m, &rb, &x2);
    assert!(c.extra_demand_with().is_none(), "a steady activity added new plant after its first decade");
    // the durable row grows: its stock's goods, each its amount times its life
    let mut x3 = x2.clone();
    x3[id] = 1500.0;
    c.after_year_with(1780, &e.m, &rb, &x3);
    let d = c.extra_demand_with().expect("durable growth adds new stock");
    for &(g, a, life) in &st {
        let want = 1000.0 * a * life / plant::YEARS_A_DECADE;
        assert!(d[g] >= want * (1.0 - 1e-12), "{}: {} against {want}", e.m.goods[g].name, d[g]);
    }
    // a fall leaves plant idle, and growing back to what stands builds nothing
    let mut x4 = x3.clone();
    x4[ib] = 2.0 * big;
    c.after_year_with(1790, &e.m, &rb, &x4);
    c.after_year_with(1800, &e.m, &rb, &x3);
    let d = c.extra_demand_with().map(|d| d[b.prod]).unwrap_or(0.0);
    assert!(d < big * q * b.life / plant::YEARS_A_DECADE, "what stood idle was built again in full");
    // and the hook's way in: a whole run's carry adds demand where activity grows (asked of the log)
    assert_eq!(c.log.len(), 6);
}

fn broken_all() -> Vec<Bill> {
    Vec::new()
}

/// Bills that are not numbers: a life of nought, a least size that is not a number, a good that is not one,
/// and a least size of nought (which is sound: no least size).
fn broken_for_row(m: &Menu, d: &Data, pr: &Principles, r: usize) -> Option<Bill> {
    let k = kinds::kind_of(m, d, pr, r)?;
    let name = kinds::all()[k].name.as_str();
    let b = |life: f64, least: f64, q: f64| Bill { key: name.to_string(), goods: vec![("mat:cast_iron".into(), q)], build_hours: 0.01, life_years: life, least, estimated: true };
    match name {
        "ironworks" => Some(b(0.0, 1e6, 0.2)),
        "underground mines" => Some(b(20.0, f64::NAN, 0.01)),
        "roasting and smelting" => Some(b(20.0, 1e5, f64::NAN)),
        "food" => Some(b(40.0, 0.0, 0.01)),
        _ => None,
    }
}

const BROKEN: Source = Source { name: "broken test values", all: broken_all, for_row: broken_for_row };

#[test]
fn a_nan_is_never_a_free_good() {
    // the reader
    for (v, life, r, f) in [(f64::NAN, 30.0, 0.06, 1.0), (100.0, 0.0, 0.06, 1.0), (100.0, f64::NAN, 0.06, 1.0), (f64::INFINITY, 30.0, 0.0, 1.0), (100.0, 30.0, f64::NAN, 1.0)] {
        let c = plant::charge(v, life, r, f);
        assert!(c.interest_h.is_infinite() && c.wear_h.is_infinite(), "{v} {life} {r}: {c:?}");
    }
    let c = plant::charge(100.0, 30.0, 0.06, f64::NAN);
    assert_eq!(c.take, 1.0);
    assert!((c.interest_h - 6.0).abs() < 1e-12);
    // the build refuses the bills that are not numbers, and says so
    let e = plant::with_source(BROKEN, || earth_with(&plant_on(0.06)));
    let failed: Vec<&String> = e.pr.failed.iter().filter(|f| f.starts_with("plant:")).collect();
    assert_eq!(failed.len(), 3, "{failed:?}");
    assert_eq!(e.m.rows.iter().filter(|r| r.class == "plant").count(), 2, "only the sound bill (food's) is built, its goods and its way in");
    // no good priced by the step with plant off is priced at nought, or not at all, with plant on
    let base = earth_with(&Settings::default());
    for step in ["1850", "1950"] {
        let cap = principles::step(step);
        let off = principles::prices(&base.m, &base.pr.settings, &cap);
        let on = plant::with_source(BROKEN, || era::step_prices(&e.m, &e.d, &e.pr, &cap));
        assert!(on.settled);
        // (goods by key: the build's goods come before the inventions', so indices differ between the menus)
        for (k, &g) in &base.m.index {
            let h = e.m.good(k).unwrap();
            if off.p[g].is_finite() && off.p[g] > 0.0 {
                assert!(on.p.p[h].is_finite() && on.p.p[h] > 0.0, "{step}: {k} priced {} with plant on, {} off", on.p.p[h], off.p[g]);
            }
        }
    }
    // least sizes: an output of nought and a least size of nought give no rise, never a NaN
    let rb = RowBills::with(&e.m, &e.d, &e.pr, &BROKEN);
    let mut c = plant::Carry::default();
    let x = vec![0.0; e.m.rows.len()];
    c.after_year_with(1750, &e.m, &rb, &x);
    c.after_year_with(1760, &e.m, &rb, &x);
    assert!(c.least.iter().all(|f| *f == 1.0));
    let mut x = x;
    for (i, p) in rb.plan.iter().enumerate() {
        if matches!(p, Plan::Billed(_)) {
            x[i] = 1.0;
        }
    }
    c.after_year_with(1770, &e.m, &rb, &x);
    assert!(c.least.iter().all(|f| f.is_finite() && *f >= 1.0));
}

#[test]
fn every_entry_of_the_durable_table_finds_its_rows() {
    let e = earth_with(&Settings::default());
    let keys = plant::good_keys(&e.m);
    let seen = plant::Seen { m: &e.m, pr: &e.pr, keys: &keys };
    let mut found = vec![0usize; plant::DURABLE.len()];
    for r in 0..e.m.rows.len() {
        if let Some((entry, stock)) = plant::durable_of(&seen, r) {
            found[entry] += 1;
            for (i, life) in stock {
                let g = e.m.rows[r].ins[i].0;
                assert!(life.is_finite() && life > 0.0, "{}: a life of {life}", e.m.rows[r].name);
                assert!(!e.m.goods[g].is_energy(), "{}: {} is no stock", e.m.rows[r].name, e.m.goods[g].name);
            }
        }
    }
    for (d, n) in plant::DURABLE.iter().zip(&found) {
        assert!(*n > 0, "the durable entry '{}' ({}) finds no row: has its writer ({}) changed?", d.name, d.makes, d.writer);
    }
}
