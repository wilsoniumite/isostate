//! Coal's own preparation (docs/designs/matter-coal-prep.md at v0.6.0): `p.era.coalprep` off writes nothing; the file's years are
//! the keys'; on, every rich enough coal ore's old crushing and washing is out of reach and its coal comes as it is
//! mined, the coke rows take washed coal and a home's coal hearth screened coal, kilogram for kilogram, every new row
//! has a kind and no row is written twice, and a step keeps its atoms and its books. Every test plays with the switches
//! it names and every other off; no whole history run (examples/coal_price.rs runs it).

use std::collections::HashSet;

use isostate_matter::capability::KEYS;
use isostate_matter::coalprep::{self, CLASS};
use isostate_matter::era;
use isostate_matter::menu::Menu;
use isostate_matter::principles::{self, Settings};
use isostate_matter::{history, kinds, worlds};

fn with(on: &[&str]) -> Settings {
    let mut s = Settings::default();
    for k in on {
        s.set(&format!("era.{k}"), 1.0).unwrap();
    }
    s
}

fn earth_with(s: &Settings) -> worlds::Setup {
    worlds::setup_with(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None, s)
}

#[test]
fn the_file_s_years_are_the_keys_and_its_numbers_are_in_range() {
    let f = coalprep::file();
    assert!(f.way.iter().any(|w| w.service == "screened" && w.key.is_empty()), "no way to screen coal from 1750");
    assert!(f.way.iter().any(|w| w.service == "washed" && w.key.is_empty()), "no way to clean the oven's coal from 1750");
    for w in &f.way {
        assert!(matches!(w.service.as_str(), "screened" | "washed"), "{}: service {}", w.name, w.service);
        assert!(w.recovery > 0.5 && w.recovery <= 1.0 && w.crew_h_t > 0.0 && w.work_mj_t >= 0.0, "{}: a number out of range", w.name);
        if w.key.is_empty() {
            assert_eq!(w.year, 1750, "{}", w.name);
        } else {
            let k = KEYS.iter().find(|k| k.0 == w.key).unwrap_or_else(|| panic!("no key {}", w.key));
            assert_eq!(k.2, w.year, "{}: the file says {}, capability::KEYS {}", w.name, w.year, k.2);
        }
    }
    assert!(f.min_coal_share > 0.4 && f.min_coal_share < 0.75);
}

#[test]
fn off_writes_nothing() {
    let e = earth_with(&Settings::default());
    assert!(e.m.index.keys().all(|k| !k.starts_with("prod:coal:")), "a coal service with the switch off");
    assert!(e.m.rows.iter().all(|r| r.class != CLASS), "a coal preparation row with the switch off");
    assert!(e.m.rows.iter().all(|r| r.req.t_c.is_finite()), "a row out of reach with the switch off");
}

#[test]
fn on_coal_comes_as_mined_and_its_uses_take_their_services() {
    let e = earth_with(&with(&["coalprep", "warmth"]));
    let (m, d) = (&e.m, &e.d);
    let mut n = 0;
    for i in 0..d.ores.len() {
        let Some(og) = m.good(&format!("ore:{i}")) else { continue };
        let rich = coalprep::coal_of(d, i).is_some();
        let as_mined = m.rows.iter().filter(|r| r.class == CLASS && r.in_of(og) > 0.0).count();
        let crush_open = m.rows.iter().any(|r| r.class == "crush" && r.in_of(og) > 0.0 && r.req.t_c.is_finite());
        if rich {
            assert_eq!(as_mined, 1, "{}: {as_mined} rows as mined", m.goods[og].name);
            assert!(!crush_open, "{}: still crushed", m.goods[og].name);
            n += 1;
        } else {
            assert_eq!(as_mined, 0, "{}", m.goods[og].name);
        }
    }
    assert!(n >= 8, "only {n} coal ores as mined");
    let coal = m.good("min:bituminous coal (dry and ash-free)").unwrap();
    let washed = m.good("prod:coal:washed:bituminous coal").unwrap();
    let screened = m.good("prod:coal:screened:bituminous coal").unwrap();
    let mut coke = 0;
    for r in m.rows.iter().filter(|r| r.in_of(coal) > 0.0) {
        match r.class {
            "coke" | "fuel" => {
                assert!((r.in_of(washed) - r.in_of(coal)).abs() <= 1e-12 * r.in_of(coal), "{}: not washed kilogram for kilogram", r.name);
                coke += 1;
            }
            "hearth" => assert!((r.in_of(screened) - r.in_of(coal)).abs() <= 1e-12 * r.in_of(coal), "{}: not screened", r.name),
            "furnace" => assert!(r.in_of(washed) == 0.0 && r.in_of(screened) == 0.0, "{}: a furnace asks for prepared coal", r.name),
            _ => {}
        }
    }
    assert!(coke >= 2, "{coke} coke rows");
    // every way for every rank
    let ways = m.rows.iter().filter(|r| r.class == CLASS && (r.out_of(washed) > 0.0 || r.out_of(screened) > 0.0)).count();
    assert_eq!(ways, coalprep::file().way.len());
}

#[test]
fn every_new_row_has_a_kind_and_none_is_written_twice() {
    let e = earth_with(&with(&["coalprep", "warmth", "tasks", "plant"]));
    let rows: Vec<usize> = e.m.rows.iter().enumerate().filter(|(_, r)| r.class == CLASS).map(|x| x.0).collect();
    assert!(!rows.is_empty());
    let k = kinds::by_name("coal preparation").unwrap();
    for &r in &rows {
        assert_eq!(kinds::kind_of(&e.m, &e.d, &e.pr, r), Some(k), "'{}'", e.m.rows[r].name);
    }
    let mut seen = HashSet::new();
    for r in &e.m.rows {
        assert!(seen.insert(Menu::row_key(r)), "row '{}' is written twice", r.name);
    }
}

#[test]
fn on_a_step_keeps_its_atoms_and_its_books_alone_and_with_the_eight() {
    let eight = ["tasks", "plant", "carting", "back", "reach", "drilling", "farms", "warmth"];
    for s in [with(&["coalprep"]), with(&[&eight[..], &["coalprep"]].concat())] {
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
        let coal = ym.good("min:bituminous coal (dry and ash-free)").unwrap();
        let washed = ym.good("prod:coal:washed:bituminous coal").unwrap();
        assert!(at.p.p[coal].is_finite() && at.p.p[washed].is_finite(), "no price for coal or its washing at 1900");
    }
}
