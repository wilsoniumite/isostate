//! Stage 3's invariants: the top layer written whole, atoms conserved on all three layers, the same
//! menu every time, every world's file read, and a decade of the run solved with its books balanced,
//! its quantities met and its rents settled. That last is set aside since 15 December 2026 (`#[ignore]`, with its
//! reason; the crate's README, "Matter's own dynamics"): it pins matter's own history run, which is no longer read
//! against history. `cargo test --profile work -p isostate-matter --test history -- --ignored` still runs it.

use isostate_matter::history::{self, Opts};
use isostate_matter::worlds;

fn earth() -> worlds::Setup {
    worlds::setup(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None)
}

#[test]
fn the_top_layer_is_written_whole() {
    let e = earth();
    assert!(e.top.failed.is_empty(), "failed: {:?}", e.top.failed);
    assert!(e.top.inventions.len() >= 100, "only {} inventions", e.top.inventions.len());
    assert!(e.top.inventions.iter().all(|i| i.row.is_some()));
    assert!(e.top.ways.iter().all(|w| w.row.is_some()));
    // every invention dated, the few before 1750 (the press, the coach) known from the start
    for i in &e.top.inventions {
        assert!(i.year >= 1400 && i.year <= 2050, "{} in {}", i.key, i.year);
    }
    assert!(history::atoms(&e.m, e.d.el.n()) < 1e-9, "atoms out by {}", history::atoms(&e.m, e.d.el.n()));
}

#[test]
fn the_menu_is_the_same_every_time() {
    let a = earth();
    let b = earth();
    assert_eq!(a.m.rows.len(), b.m.rows.len());
    for (x, y) in a.m.rows.iter().zip(&b.m.rows) {
        assert_eq!(x.name, y.name);
        assert_eq!(x.ins, y.ins);
        assert_eq!(x.outs, y.outs);
    }
}

#[test]
fn every_world_reads() {
    let list = worlds::list();
    assert!(list.len() >= 7, "only {} worlds", list.len());
    for p in list {
        let wf = worlds::load(&p);
        assert!(!wf.name.is_empty());
    }
}

#[test]
#[ignore = "matter's own history run is no longer read against history since 15 December 2026: the game engine computes with matter's compiled content; see docs/designs/matter-route.md at v0.6.0"]
fn a_decade_solves_with_its_books_balanced() {
    let e = earth();
    for y in [1850, 1950] {
        let v = history::solve_year(&e.m, &e.top, y, &Opts::default());
        assert!(v.rounds < 150, "{y}: the rents did not settle");
        assert!(v.excess_ore < 0.01, "{y}: ore past capacity {}", v.excess_ore);
        assert!(v.unmet.is_empty(), "{y}: unmet {:?}", v.unmet);
        let (under, gap) = history::books_recursion(&e.m, &v.allowed, &v.p, &v.rent);
        assert!(under < 1e-9 && gap < 1e-9, "{y}: books {under} {gap}");
        assert!(history::shortfall(&e.m, &v.x, &v.demand) < 1e-2, "{y}: short");
        let hours: f64 = history::need_hours(&e.m, &e.top, &v.p, y).iter().map(|x| x.1).sum();
        assert!(hours.is_finite() && hours > 0.0, "{y}: hours {hours}");
    }
}
