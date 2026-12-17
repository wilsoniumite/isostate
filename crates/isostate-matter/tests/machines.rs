//! Machinery as a template and the machines that take tasks (docs/designs/matter-machines.md): every use of
//! the game's data/tasks.toml has a machine with a price from the year history found it, every kind of
//! machinery has a row and a price at every step, and no price written before them moves.

use isostate_matter::history;
use isostate_matter::machines::{self, MACHINERY_KINDS};
use isostate_matter::principles::{self, Settings};
use isostate_matter::solve::{self, Joint};
use isostate_matter::worlds;

fn earth() -> worlds::Setup {
    worlds::setup(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None)
}

/// The names of the game's uses, read from the root's data/tasks.toml at run time, and the four
/// machines that tend, which are matter's own since the game dropped them.
fn uses() -> Vec<String> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/tasks.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let v: toml::Value = toml::from_str(&text).expect("tasks.toml");
    let game = v.get("use").and_then(|u| u.as_array()).expect("no [[use]]").iter().map(|u| u["name"].as_str().expect("a use's name").to_string());
    game.chain(isostate_matter::labour::GAME_USES.iter().filter(|u| u.switch == Some("tending")).map(|u| u.name.to_string())).collect()
}

#[test]
fn every_use_has_a_price_from_its_year_found() {
    let e = earth();
    let table = machines::table();
    let names = uses();
    assert_eq!(names.len(), isostate_matter::tasks_rule::rule().uses.len(), "the game's uses and matter's own are {}, the copy's another number", names.len());
    for n in &names {
        assert!(table.iter().any(|m| &m.key == n && &m.use_ == n), "no machine for the use {n}");
    }
    for m in &table {
        assert!(names.contains(&m.use_), "{} stands for {}, which is not a use", m.key, m.use_);
        assert!(["haul", "tend", "clerk", "judge", "presence"].contains(&m.class.as_str()), "{}: class {}", m.key, m.class);
        assert!(!(m.keyed && m.rented));
        for (g, _) in &m.run {
            assert!(g == "work" || g == "electricity" || g.starts_with("prod:work:") || g.starts_with("heat:") || (m.rented && *g == m.product()),
                "{} runs on {g}, which is not an energy good", m.key);
        }
    }
    let s = Settings::default();
    for y in history::decades() {
        let cap = history::capability(y, &e.top);
        let p = principles::prices(&e.m, &s, &cap);
        for m in table.iter().filter(|m| m.found <= y) {
            let g = e.m.good(&m.product()).unwrap_or_else(|| panic!("no good {}", m.product()));
            let v = p.p[g];
            assert!(v.is_finite() && v > 0.0, "{} (found {}) has no price in {y}: {v}", m.key, m.found);
        }
    }
}

#[test]
fn machinery_writes_rows_at_every_step() {
    let e = earth();
    let f = machines::machines_file();
    let kinds: Vec<&str> = f.kind.iter().map(|k| k.key.as_str()).collect();
    assert_eq!(kinds, MACHINERY_KINDS.to_vec(), "the kinds' names are kept as first written");
    let s = Settings::default();
    for cap in principles::steps() {
        let allowed = e.m.allowed(&cap);
        let p = principles::prices(&e.m, &s, &cap);
        for k in MACHINERY_KINDS {
            let g = e.m.good(&format!("prod:machinery:{k}")).unwrap();
            let rows = e.m.rows.iter().enumerate().filter(|(i, r)| allowed[*i] && r.main == g).count();
            assert!(rows > 0, "{k}: no row allowed in {}", cap.name);
            assert!(p.p[g].is_finite() && p.p[g] > 0.0, "{k}: no price in {}", cap.name);
        }
    }
}

#[test]
fn existing_prices_do_not_move() {
    let e = earth();
    let s = Settings::default();
    let rent = principles::rents(&e.m, &s);
    let ours: Vec<usize> = e.pr.info.iter().filter(|(_, i)| i.template == "machinery" || i.template == "machine").map(|(r, _)| *r).collect();
    assert!(!ours.is_empty());
    let new: Vec<usize> = e.pr.products.iter().filter(|p| p.template == "machinery" || p.template == "machine").map(|p| p.good).collect();
    for cap in principles::steps() {
        let full = solve::recursion(&e.m, &e.m.allowed(&cap), Joint::Whole, &rent, 50_000);
        let mut a = e.m.allowed(&cap);
        for &r in &ours {
            a[r] = false;
        }
        let without = solve::recursion(&e.m, &a, Joint::Whole, &rent, 50_000);
        for g in 0..e.m.goods.len() {
            if new.contains(&g) {
                continue;
            }
            assert_eq!(full.p[g].to_bits(), without.p[g].to_bits(), "{}: {} moved in {}", g, e.m.goods[g].name, cap.name);
        }
    }
}
