//! Work has a place (docs/designs/matter-draught.md at v0.6.0): draught for what moves or works the field, power at a
//! shaft for what stands. On Earth and on mithril, with every switch off and with the build switches on
//! (carting, back, drilling and plant, together): every maker of draught and of steam aboard is in the menu,
//! found by name; no row that moves takes `work`, by draught.rs's list; every row that takes draught is
//! served from 1750, by muscle; the new rows keep their atoms; the books balance; and the build and its
//! prices are the same to the bit at any thread count. Every test plays with the switches named in it and
//! every other off.

use isostate_matter::capability::KEYS;
use isostate_matter::lp::Status;
use isostate_matter::principles::{self, Settings};
use isostate_matter::{draught, history, inventions, solve, worlds, Data, Menu, World};

const MAKERS: [(&str, &str); 8] = [("work", "a man's draught"), ("work", "a horse's draught"), ("engine", "a traction engine's draught"),
    ("engine", "steam aboard: condensing engine"), ("engine", "steam aboard: compound engine"), ("engine", "steam aboard: triple-expansion engine"),
    ("engine", "steam aboard: steam turbine"), ("engine", "steam aboard: modern steam turbine")];

fn mithril() -> Data {
    let mut w = World::default();
    w.extras.push(worlds::dir().join("mithril.toml").to_string_lossy().into_owned());
    Data::load(w)
}

fn settings(switches: &[&str]) -> Settings {
    let mut s = Settings::default();
    for k in switches {
        s.set(&format!("era.{k}"), 1.0).unwrap();
    }
    s
}

fn check(switches: &[&str]) {
    let s = settings(switches);
    for (world, d) in [("Earth", Data::earth()), ("mithril", mithril())] {
        let (m, _, top) = inventions::build(&d, &s);
        let at = format!("{world}, {switches:?} on");
        let g = |k: &str| m.good(k).unwrap_or_else(|| panic!("{at}: no good {k}"));
        let (work, dr, aboard) = (g("work"), g("draught"), g("steam_aboard"));
        // every maker, by name (main's old key would have dropped all but the first of each kind)
        for (class, name) in MAKERS {
            assert!(m.rows.iter().any(|r| r.class == class && r.name == name), "{at}: no row '{name}'");
        }
        assert_eq!(m.rows.iter().filter(|r| r.out_of(dr) > 0.0).count(), 3, "{at}: draught's makers");
        // the place of work: each row that moves takes its mover's good and never work; every row that takes
        // draught or steam aboard is on the list (or turns steam aboard into draught)
        let mut seen = std::collections::BTreeSet::new();
        for r in &m.rows {
            if let Some(k) = draught::movers(r.class, &r.name) {
                seen.insert(k);
                assert!(r.in_of(g(k)) > 0.0, "{at}: '{}' does not take {k}", r.name);
                assert!(r.in_of(work) == 0.0, "{at}: '{}' moves and takes work", r.name);
            } else if r.class == "tunnel" {
                // a tunnel's spoil moves and its hoist stands, so it takes both: its mover is cover.rs's list (matter-cover)
                assert!(isostate_matter::cover::mover_of(&r.name).map_or(true, |k| r.in_of(g(k)) > 0.0), "{at}: '{}' does not take its haul's mover", r.name);
            } else if r.name != "a traction engine's draught" {
                assert!(r.in_of(dr) == 0.0 && r.in_of(aboard) == 0.0, "{at}: '{}' takes draught or steam aboard and is not on the list", r.name);
            }
            if r.out_of(dr) > 0.0 || r.out_of(aboard) > 0.0 {
                let x = m.imbalance(r, d.el.n()).iter().fold(0.0f64, |a, b| a.max(b.abs()));
                assert!(x <= 1e-9, "{at}: '{}' loses or makes {x:e} mol of some element", r.name);
            }
        }
        assert_eq!(seen.len(), 3, "{at}: the list found rows for {seen:?} only");
        // served from 1750 by muscle, and at every step after
        for y in [1750, 1800, 1850, 1900, 1950, 2000] {
            let cap = history::capability(y, &top);
            let p = principles::prices(&m, &s, &cap);
            assert!(p.p[dr].is_finite() && p.p[dr] > 0.0, "{at}: draught has no price in {y}");
            if y == 1750 {
                let best = p.best[dr].map(|r| m.rows[r].name.as_str()).unwrap_or("none");
                assert!(best == "a man's draught" || best == "a horse's draught", "{at}: draught in 1750 is made by '{best}'");
                // each use of draught has a row that can run in 1750 (a row whose wagons are of a metal not yet
                // made, as duralumin, waits for its metal, not for its draught)
                let allowed = m.allowed(&cap);
                for want in ["crops by plough and sickle", "horses on a wagonway", "a horse and cart", "earth moved by hand"] {
                    let ok = m.rows.iter().enumerate().any(|(r, row)| allowed[r] && row.in_of(dr) > 0.0 && (row.name.starts_with(want) || (want.starts_with("crops")
                        && row.class == "crop" && row.name.ends_with("by plough and sickle"))) && row.ins.iter().all(|i| p.p[i.0].is_finite()));
                    assert!(ok, "{at}: no row of '{want}' can be served in 1750");
                }
            }
        }
    }
}

#[test]
fn every_switch_off() {
    check(&[]);
}

#[test]
fn the_build_switches_on() {
    check(&["carting", "back", "drilling", "plant"]);
}

/// The traction engine's key and its year in data/draught.toml agree; the horse's numbers are the sources'.
#[test]
fn the_data_and_the_keys_agree() {
    let t = draught::table();
    for mv in &t.mover {
        let k = KEYS.iter().find(|k| k.0 == mv.key).unwrap_or_else(|| panic!("no key {}", mv.key));
        assert_eq!(k.2, mv.year, "{}", mv.key);
    }
    // Rankine's horse in draught, 432 ft-lb a second, and in a gin, 300
    assert!((t.horse_draught.mj_an_hour() - 432.0 * draught::FT_LB_J * 3600.0 / 1e6).abs() < 1e-9);
    assert!((t.horse_gin.mj_an_hour() - 300.0 * draught::FT_LB_J * 3600.0 / 1e6).abs() < 1e-9);
}

/// The books on the full menu at 1750's know-how, a kilogram of grain wanted: no row profitable, every row run
/// breaking even, with the horse eating the grain it helps to grow.
#[test]
fn the_books_balance() {
    let d = Data::earth();
    let (m, _, top) = inventions::build(&d, &Settings::default());
    let allowed = m.allowed(&history::capability(1750, &top));
    let mut demand = vec![0.0; m.goods.len()];
    demand[m.good("nat:grain").unwrap()] = 1.0;
    let (sol, rows) = solve::activity(&m, &allowed, &demand, true);
    assert_eq!(sol.status, Status::Optimal);
    let (pmax, active) = solve::books(&m, &allowed, &sol.prices, &sol.rents, &sol.x, &rows);
    assert!(pmax < 1e-9 && active < 1e-9, "books {pmax:e} {active:e}");
}

fn fingerprint(m: &Menu, p: &[f64]) -> Vec<u64> {
    let mut v = vec![m.goods.len() as u64, m.rows.len() as u64];
    for r in &m.rows {
        for &(g, q) in r.ins.iter().chain(&r.outs) {
            v.push(g as u64);
            v.push(q.to_bits());
        }
        v.push(r.hours().to_bits());
    }
    v.extend(p.iter().map(|x| x.to_bits()));
    v
}

#[test]
fn bit_identical_at_any_thread_count() {
    let run = |threads: usize| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        pool.install(|| {
            let s = Settings::default();
            let (m, _, top) = inventions::build(&Data::earth(), &s);
            let p = principles::prices(&m, &s, &history::capability(1850, &top));
            fingerprint(&m, &p.p)
        })
    };
    let a = run(1);
    assert_eq!(a, run(4));
    assert_eq!(a, run(16));
}
