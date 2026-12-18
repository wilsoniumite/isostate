//! Matter mended (docs/designs/matter-mended.md at v0.6.0): every switch of the era on together, at one step. The
//! year's menu keeps its atoms, products included, and its books to 1e-9; its prices are the same to the
//! bit at one thread and at four; and every row of work or draught is counted as the source its maker
//! names. No whole history run: the run's own checks are `examples/mended.rs`'s. Every test here plays
//! with the switches it names and every other off. Every test here is set aside since 15 December 2026 (`#[ignore]`,
//! with its reason; the crate's README, "Matter's own dynamics"): every switch on together was matter-mended's run,
//! which is no longer read against history; each switch's own file still checks it alone.

use std::collections::BTreeSet;

use isostate_matter::era::{self, EraSettings};
use isostate_matter::principles::{self, Settings};
use isostate_matter::{draught, history, rules, worlds, Kind};

/// Every switch of the route on, at the rate the core's rail hurdle gives (0.06): tasks (which turns hand
/// on), plant, carting, back, reach and drilling. Tending stays off, as the game's own switch does.
fn all_on() -> Settings {
    let mut s = Settings::default();
    for k in ["tasks", "plant", "carting", "back", "reach", "drilling"] {
        s.set(&format!("era.{k}"), 1.0).unwrap();
    }
    s
}

fn earth_with(s: &Settings) -> worlds::Setup {
    worlds::setup_with(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None, s)
}

#[test]
#[ignore = "matter's own history run is no longer read against history since 15 December 2026: the game engine computes with matter's compiled content; see docs/designs/matter-route.md at v0.6.0"]
fn every_row_of_work_or_draught_has_the_source_its_maker_names() {
    for s in [Settings::default(), all_on()] {
        let e = earth_with(&s);
        let mut named = BTreeSet::new();
        for row in &e.m.rows {
            if row.class == "work" {
                let src = history::work_source(&row.name).unwrap_or_else(|| panic!("the row of work '{}' has no maker's source", row.name));
                assert!(["muscle", "water", "wind"].contains(&src), "{}: {src}", row.name);
                named.insert(row.name.clone());
            }
            // draught and steam aboard come only from rows of work (named above) and from engines, whose heat is
            // counted where their fuel is burnt
            let moves = row.outs.iter().any(|o| matches!(e.m.goods[o.0].kind, Kind::Work) && ["draught", "steam aboard"].contains(&e.m.goods[o.0].name.as_str()));
            if moves {
                assert!(row.class == "work" || row.class == "engine", "'{}' makes draught or steam aboard as a {}", row.name, row.class);
            }
        }
        // every maker's row is written, under the name it is listed by
        for (name, _) in rules::SHAFT_MAKERS.iter().chain(draught::MAKERS.iter()) {
            assert!(named.contains(*name), "no row '{name}' in the menu");
        }
    }
}

#[test]
#[ignore = "matter's own history run is no longer read against history since 15 December 2026: the game engine computes with matter's compiled content; see docs/designs/matter-route.md at v0.6.0"]
fn with_every_switch_on_a_step_keeps_its_atoms_and_its_books() {
    let s = all_on();
    let e = earth_with(&s);
    let n_el = e.d.el.n();
    for name in ["1850", "1900"] {
        let cap = era::step_capability(principles::step(name), &s.era);
        let at = era::step_prices(&e.m, &e.d, &e.pr, &cap);
        let ym = &*at.menu;
        assert_eq!(ym.rows.len(), e.m.rows.len(), "{name}: the year's menu added rows");
        // atoms: every row but nature's, products included, to 1e-9 mol
        let mut worst = (0.0f64, String::new());
        for r in &ym.rows {
            let x = ym.imbalance(r, n_el).iter().fold(0.0f64, |a, b| a.max(b.abs()));
            if x > worst.0 {
                worst = (x, r.name.clone());
            }
        }
        assert!(worst.0 <= 1e-9, "{name}: row '{}' is out by {:e} mol", worst.1, worst.0);
        // the books on the step's own menu, at its rents: no row undercuts a price, the chosen meet theirs
        let allowed = ym.allowed(&cap);
        let rents = principles::rents(ym, &e.pr.settings);
        let (under, gap) = history::books_recursion(ym, &allowed, &at.p, &rents);
        assert!(under < 1e-9 && gap < 1e-9, "{name}: books {under:e} {gap:e}");
        // no NaN taken as a free good: every price is a number or none (infinite), never NaN
        assert!(at.p.p.iter().all(|x| !x.is_nan()), "{name}: a NaN price");
        assert!(at.settled, "{name}: the step's prices did not settle in {} rounds", at.rounds);
    }
}

#[test]
#[ignore = "matter's own history run is no longer read against history since 15 December 2026: the game engine computes with matter's compiled content; see docs/designs/matter-route.md at v0.6.0"]
fn with_every_switch_on_a_step_s_prices_are_bit_identical_at_any_thread_count() {
    let run = |threads: usize| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        pool.install(|| {
            let s = all_on();
            let e = earth_with(&s);
            let cap = era::step_capability(principles::step("1900"), &s.era);
            let at = era::step_prices(&e.m, &e.d, &e.pr, &cap);
            let mut f: Vec<u64> = at.p.p.iter().map(|x| x.to_bits()).collect();
            for r in &at.menu.rows {
                f.push(r.labour.to_bits());
                f.push(r.plant.to_bits());
            }
            f.push(at.rounds as u64);
            f
        })
    };
    let a = run(1);
    assert_eq!(a, run(4));
}

#[test]
#[ignore = "matter's own history run is no longer read against history since 15 December 2026: the game engine computes with matter's compiled content; see docs/designs/matter-route.md at v0.6.0"]
fn the_switches_named_here_are_the_route_s() {
    let s = all_on();
    let want = EraSettings { hand: true, tasks: true, plant: true, carting: true, back: true, reach: true, drilling: true, tending: false, rungs: false, warmth: false, warmth_end: 0.0, warmth_air: false, farms: false, coalprep: false, r: 0.06 };
    assert_eq!(s.era, want);
}
