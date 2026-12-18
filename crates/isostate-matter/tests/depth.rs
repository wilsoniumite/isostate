//! The reach and drilling (docs/designs/matter-depth.md at v0.6.0): no row deeper than its era's reach is allowed or
//! run; a well's price rises with its depth; atoms balance and every row has its kind with drilling on; a
//! decade still solves with both on; and with both off nothing moves. Every test names the switches it
//! plays with (p.era.reach and p.era.drilling); every other switch is off. The test that runs every decade of the
//! history run is set aside since 15 December 2026 (`#[ignore]`, with its reason; the crate's README, "Matter's own
//! dynamics"): matter's own history run is no longer read against history.

use isostate_matter::capability::{Dug, KEYS};
use isostate_matter::era::EraSettings;
use isostate_matter::history::{self, Opts};
use isostate_matter::menu::Kind;
use isostate_matter::principles::{self, Settings};
use isostate_matter::{drilling, inventions, kinds, reach, worlds, Data, Menu};

fn settings(reach: bool, drilling: bool) -> Settings {
    let mut s = Settings::default();
    s.era.reach = reach;
    s.era.drilling = drilling;
    s
}

fn earth_with(s: &Settings) -> worlds::Setup {
    worlds::setup_with(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None, s)
}

/// The rows that take a metre of well.
fn drilled(m: &Menu) -> Vec<usize> {
    let products: Vec<usize> = reach::METHODS.iter().filter_map(|k| m.good(&format!("prod:drilling:{k}"))).collect();
    (0..m.rows.len()).filter(|&r| m.rows[r].ins.iter().any(|i| products.contains(&i.0))).collect()
}

#[test]
fn no_row_deeper_than_its_era_s_reach_is_allowed() {
    let s = settings(true, true);
    let e = earth_with(&s);
    let mut barred = 0;
    for y in history::decades() {
        let cap = history::capability_with(y, &e.top, &s.era);
        assert_eq!(cap.deepest_m, reach::shaft_m(y));
        assert_eq!(cap.deepest_pit_m, reach::pit_m(y));
        assert_eq!(cap.deepest_well_m, reach::well_m(y));
        let allowed = e.m.allowed(&cap);
        for (r, row) in e.m.rows.iter().enumerate() {
            let deep = row.req.depth_m > reach::of(row.req.dug, y) + 1e-9;
            if deep {
                assert!(!allowed[r], "{y}: {} at {} m is allowed past its reach", row.name, row.req.depth_m);
                barred += 1;
            }
        }
    }
    assert!(barred > 0, "the reach barred no row in any decade");
    // the reach grows, and a well's is never shallower than a shaft's
    for w in history::decades().windows(2) {
        assert!(reach::shaft_m(w[1]) >= reach::shaft_m(w[0]) && reach::pit_m(w[1]) >= reach::pit_m(w[0]) && reach::well_m(w[1]) >= reach::well_m(w[0]));
        assert!(reach::well_m(w[0]) >= reach::shaft_m(w[0]));
    }
    // a step takes the reach of its year; a capability named by no year keeps an infinite one
    let st = principles::step_with("1900", &s);
    assert_eq!(st.deepest_well_m, reach::well_m(1900));
    let none = isostate_matter::era::step_capability(principles::step("1900").named("a step"), &s.era);
    assert!(none.deepest_m.is_infinite() && none.deepest_pit_m.is_infinite() && none.deepest_well_m.is_infinite());
}

#[test]
#[ignore = "matter's own history run is no longer read against history since 15 December 2026: the game engine computes with matter's compiled content; see docs/designs/matter-route.md at v0.6.0"]
fn every_ore_mined_in_every_decade_comes_from_within_the_reach_and_a_decade_solves() {
    let s = settings(true, true);
    let e = earth_with(&s);
    let o = Opts { era: s.era.clone(), ..Opts::default() };
    let solves = history::run_with(&e.m, &e.top, &e.d, &e.pr, &o);
    let mut deepest = (0.0f64, String::new());
    for v in &solves {
        for (r, row) in e.m.rows.iter().enumerate() {
            if row.class != "mine" || v.x[r] <= 1e-12 {
                continue;
            }
            let reach = reach::of(row.req.dug, v.year);
            assert!(row.req.depth_m <= reach + 1e-9, "{}: {} mined at {} m, past its reach of {reach:.0} m", v.year, row.name, row.req.depth_m);
            if row.req.depth_m > deepest.0 {
                deepest = (row.req.depth_m, format!("{} in {}", row.name, v.year));
            }
        }
        if !v.unmet.is_empty() {
            let names: Vec<&str> = v.unmet.iter().map(|&g| e.m.goods[g].name.as_str()).collect();
            println!("{}: unmet with the reach on: {}", v.year, names.join(", "));
        }
    }
    println!("the deepest ore mined: {} m, {}", deepest.0, deepest.1);
    // 1850 and 1950 solve with their books balanced (rounds and books asserted; unmet needs printed above)
    for y in [1850, 1950] {
        let v = &solves[((y - 1750) / 10) as usize];
        assert_eq!(v.year, y);
        assert!(v.rounds < 150, "{y}: the rents did not settle in {} rounds", v.rounds);
        let (under, gap) = history::books_recursion(&e.m, &v.allowed, &v.p, &v.rent);
        assert!(under < 1e-9 && gap < 1e-9, "{y}: books {under} {gap}");
    }
}

#[test]
fn a_well_s_price_rises_with_its_depth_in_the_same_year() {
    let s = settings(true, true);
    let e = earth_with(&s);
    for y in [1900, 1950] {
        let cap = history::capability_with(y, &e.top, &s.era);
        let p = principles::prices(&e.m, &e.pr.settings, &cap);
        for ty in ["oil field", "natural gas field"] {
            for grade in ["rich", "typical", "lean"] {
                let mut by_depth: Vec<(f64, f64)> = e
                    .m
                    .goods
                    .iter()
                    .enumerate()
                    .filter_map(|(g, good)| match good.kind {
                        Kind::Ore(i) if e.d.deposits[e.d.ores[i].deposit].name == ty && e.d.ores[i].grade == grade => Some((e.d.ores[i].depth_m, p.p[g])),
                        _ => None,
                    })
                    .filter(|x| x.1.is_finite())
                    .collect();
                by_depth.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
                for w in by_depth.windows(2) {
                    assert!(w[1].1 > w[0].1, "{y}: {ty}, {grade}: {} h/kg at {} m, not above {} h/kg at {} m", w[1].1, w[1].0, w[0].1, w[0].0);
                }
                if y == 1950 {
                    assert!(by_depth.len() >= 2, "{y}: {ty}, {grade}: fewer than two bands priced");
                }
            }
        }
    }
    // a metre of well by each method takes hours, and a deeper ore takes more metres a kilogram
    for m in reach::METHODS {
        let (l, p, w, b, _) = drilling::metre(m);
        assert!(l > 0.0 && p > 0.0 && w > 0.0 && b > 0.0, "{m}");
    }
}

#[test]
fn atoms_balance_and_every_row_has_its_kind_with_drilling_on() {
    let s = settings(false, true);
    let d = Data::earth();
    let (m, pr, _) = inventions::build(&d, &s);
    let rows = drilled(&m);
    let products: Vec<usize> = (0..m.rows.len()).filter(|&r| m.rows[r].class == "drilling").collect();
    assert_eq!(products.len(), 3, "a row for each method's metre");
    // no well row is free of drilling, and each stays nature's
    for (r, row) in m.rows.iter().enumerate() {
        if row.class == "mine" && row.req.dug == Dug::Well {
            assert!(rows.contains(&r), "{} is free of drilling", row.name);
            assert!(m.from_nature(row), "{} stopped being nature's", row.name);
        }
    }
    let mut worst: f64 = 0.0;
    for row in &m.rows {
        worst = worst.max(m.imbalance(row, d.el.n()).iter().fold(0.0f64, |a, b| a.max(b.abs())));
    }
    assert!(worst <= 1e-9, "a row loses or makes {worst:e} mol");
    for r in rows.iter().chain(&products) {
        let c = kinds::candidates(&m, &d, &pr, *r);
        assert_eq!(c.len(), 1, "{} [{}]: {} kinds", m.rows[*r].name, m.rows[*r].class, c.len());
    }
}

#[test]
fn off_gives_main() {
    let base = earth_with(&Settings::default());
    let s = settings(false, false);
    let e = earth_with(&s);
    assert_eq!(base.m.rows.len(), e.m.rows.len());
    assert!(drilled(&e.m).is_empty() && e.m.good("prod:drilling:rotary").is_none());
    // the three keys of drilling join the capability with their years, and no row asks for them
    let new = ["spring_pole", "cable_tool", "rotary"];
    assert!(new.iter().all(|k| KEYS.iter().any(|x| x.0 == *k)));
    assert!(e.m.rows.iter().all(|r| !r.req.keys.iter().any(|k| new.contains(k))));
    for y in history::decades() {
        let cap = history::capability_with(y, &e.top, &EraSettings::default());
        assert!(cap.deepest_m.is_infinite() && cap.deepest_pit_m.is_infinite() && cap.deepest_well_m.is_infinite());
        let mut without = cap.clone();
        for k in new {
            without = without.without(k);
        }
        assert_eq!(e.m.allowed(&cap), e.m.allowed(&without), "{y}: the keys of drilling moved what is allowed");
    }
    // the steps: the reach off leaves them as they were
    for (a, b) in principles::steps_with(&s).iter().zip(principles::steps()) {
        assert!(a.deepest_m.is_infinite() && a.deepest_pit_m.is_infinite() && a.deepest_well_m.is_infinite());
        assert_eq!(a.keys, b.keys);
    }
}
