//! The era's hooks (docs/designs/matter-era.md at v0.6.0): asleep, they change nothing; every row the three
//! stages write has exactly one kind of process; every kind's neighbour is the game's; the switches
//! parse. Every test here plays with the switches named in it, and every other off.

use std::borrow::Cow;
use std::collections::BTreeSet;

use isostate_matter::era::{self, Before, Carry, EraCtx, EraSettings};
use isostate_matter::history;
use isostate_matter::kinds::{self, Flag};
use isostate_matter::principles::{self, Settings};
use isostate_matter::solve::{self, Joint};
use isostate_matter::{inventions, worlds, Data, Good, Kind, Menu, Req, Row, World};

fn earth_with(s: &Settings) -> worlds::Setup {
    worlds::setup_with(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None, s)
}

fn same_rows(a: &Menu, b: &Menu) -> bool {
    a.rows.len() == b.rows.len()
        && a.goods.len() == b.goods.len()
        && a.rows.iter().zip(&b.rows).all(|(x, y)| {
            x.class == y.class && x.name == y.name && x.ins == y.ins && x.outs == y.outs && x.labour.to_bits() == y.labour.to_bits()
                && x.plant.to_bits() == y.plant.to_bits() && x.sites == y.sites && x.req == y.req
        })
}

#[test]
fn the_year_s_menu_with_every_switch_off_is_the_menu_itself() {
    let e = earth_with(&Settings::default());
    let cap = history::capability_with(1850, &e.top, &EraSettings::default());
    let before = Before::at_step(&e.m, &e.pr, &cap);
    let carry = Carry::default();
    let s = EraSettings::default();
    let cx = EraCtx { year: 1850, at_step: false, cap: &cap, d: &e.d, pr: &e.pr, s: &s, before: &before, carry: &carry };
    match era::menu_at(&e.m, &cx) {
        Cow::Borrowed(m) => assert!(std::ptr::eq(m, &e.m), "the year's menu is another menu"),
        Cow::Owned(_) => panic!("with every switch off the year's menu was copied"),
    }
    // the capability with every switch off is history's own, its reach infinite
    let c0 = history::capability(1850, &e.top);
    assert_eq!(cap.keys, c0.keys);
    assert!(cap.deepest_m.is_infinite() && cap.deepest_well_m.is_infinite());
    // a step's prices through era's entry are principles::prices, to the bit
    for c in principles::steps() {
        let a = era::step_prices(&e.m, &e.d, &e.pr, &c);
        let b = principles::prices(&e.m, &e.pr.settings, &c);
        assert!(matches!(a.menu, Cow::Borrowed(_)));
        assert!(a.p.p.iter().zip(&b.p).all(|(x, y)| x.to_bits() == y.to_bits()), "step {}", c.name);
    }
}

#[test]
fn each_switch_alone_with_the_stubs_moves_nothing() {
    let base = earth_with(&Settings::default());
    // hand and tasks are no stubs since the hand pass was filled (tests/tasks.rs holds them: off is main, on moves hours only)
    // plant is filled (matter-plant): tests/plant.rs holds its own test that off is main's
    // carting and back are filled (tests/carting.rs holds what they write)
    // reach and drilling are filled, and move what they are for: tests/depth.rs holds them
    // no stub is left; the loop stays for the next switch that comes in as one
    for name in [] as [&str; 0] {
        let mut s = Settings::default();
        s.set(&format!("era.{name}"), 1.0).unwrap();
        let e = earth_with(&s);
        assert!(same_rows(&base.m, &e.m), "{name}: the build wrote another menu");
        let cap = history::capability_with(1900, &e.top, &s.era);
        let c0 = history::capability(1900, &e.top);
        assert_eq!(cap.keys, c0.keys, "{name}");
        assert!(cap.deepest_m.is_infinite() && cap.deepest_well_m.is_infinite(), "{name}: the stub's reach is not infinite");
        let before = Before::at_step(&e.m, &e.pr, &cap);
        let carry = Carry::default();
        let cx = EraCtx { year: 1900, at_step: false, cap: &cap, d: &e.d, pr: &e.pr, s: &s.era, before: &before, carry: &carry };
        let y = era::menu_at(&e.m, &cx);
        assert!(same_rows(&e.m, &y), "{name}: the stubs' passes moved the year's menu");
        assert!(carry.extra_demand(&cx, &y).is_none(), "{name}: the stubs' carry added demand");
        let a = era::step_prices(&e.m, &e.d, &e.pr, &principles::step("1900"));
        let b = principles::prices(&e.m, &e.pr.settings, &principles::step("1900"));
        assert!(a.settled && a.p.p.iter().zip(&b.p).all(|(x, y)| x.to_bits() == y.to_bits()), "{name}: a step's prices moved");
    }
}

#[test]
fn the_switches_parse_and_tasks_turns_hand_on() {
    let args: Vec<String> = ["--set", "p.era.tasks=1"].iter().map(|s| s.to_string()).collect();
    let (_, s, rest) = Settings::from_args(&args);
    assert!(rest.is_empty());
    assert!(s.era.tasks && s.era.hand && s.era.hand_on());
    let mut e = EraSettings::default();
    assert!(!e.any() && e.r == 0.06);
    for (name, v) in [("hand", 2.0), ("plant", 1.0), ("carting", -1.0), ("back", 0.5), ("reach", 1.0), ("drilling", 1.0)] {
        e.set(name, v).unwrap();
    }
    assert!(e.hand && e.plant && e.carting && e.back && e.reach && e.drilling && !e.tasks);
    e.set("hand", 0.0).unwrap();
    assert!(!e.hand);
    e.set("r", 0.12).unwrap();
    assert_eq!(e.r, 0.12);
    assert!(e.set("nothing", 1.0).is_err());
}

fn mithril() -> Data {
    let mut w = World::default();
    w.extras.push(worlds::dir().join("mithril.toml").to_string_lossy().into_owned());
    Data::load(w)
}

#[test]
fn every_row_the_three_stages_write_has_exactly_one_kind() {
    for (world, d) in [("Earth", Data::earth()), ("mithril", mithril())] {
        let (m, pr, _) = inventions::build(&d, &Settings::default());
        let mut bad: Vec<String> = Vec::new();
        for r in 0..m.rows.len() {
            let c = kinds::candidates(&m, &d, &pr, r);
            if c.len() != 1 {
                let names: Vec<&str> = c.iter().map(|&i| kinds::all()[i].name.as_str()).collect();
                bad.push(format!("{} [{}] {:?}", m.rows[r].name, m.rows[r].class, names));
            }
        }
        assert!(bad.is_empty(), "{world}: {} rows without exactly one kind, e.g. {:?}", bad.len(), &bad[..bad.len().min(10)]);
    }
}

fn good(m: &mut Menu, k: &str) -> usize {
    m.add_good(k.to_string(), Good { name: k.to_string(), kind: Kind::Mix(vec![]), atoms: vec![] }).0
}

fn row(class: &'static str, ins: Vec<(usize, f64)>, out: usize, labour: f64) -> Row {
    Row { class, name: class.to_string(), ins, outs: vec![(out, 1.0)], waste: vec![], labour, plant: 0.0, sites: vec![], req: Req::default(), main: out }
}

#[test]
fn a_nan_cost_is_no_price_never_a_free_good() {
    // a: made only by a row whose hours are NaN; b: made from a; c: by a sound row of 2 hours and a NaN row
    let mut m = Menu::default();
    let (a, b, c) = (good(&mut m, "a"), good(&mut m, "b"), good(&mut m, "c"));
    m.add_row(row("nan a", vec![], a, f64::NAN)).unwrap();
    m.add_row(row("b from a", vec![(a, 1.0)], b, 1.0)).unwrap();
    m.add_row(row("sound c", vec![], c, 2.0)).unwrap();
    m.add_row(row("nan c", vec![], c, f64::NAN)).unwrap();
    let allowed = vec![true; m.rows.len()];
    let p = solve::recursion(&m, &allowed, Joint::Whole, &[], 100);
    assert!(p.p[a].is_infinite() && p.best[a].is_none(), "a's price {} where it should have none", p.p[a]);
    assert!(p.p[b].is_infinite(), "b's price {}", p.p[b]);
    assert_eq!(p.p[c], 2.0, "c is priced by its NaN row");
    assert_eq!(p.best[c], Some(2));
    // the logit's shares and the books pass over the NaN rows too
    let sh = history::shares(&m, &allowed, &p, &[], history::THETA);
    assert!(sh[a].is_empty());
    assert!(sh[c].len() == 1 && sh[c][0].0 == 2 && sh[c][0].1 == 1.0, "c's makers {:?}", sh[c]);
    let (under, gap) = history::books_recursion(&m, &allowed, &p, &[]);
    assert!(under <= 1e-12 && gap <= 1e-12, "books {under} {gap}");
    // and Earth's menu has no row whose hours are not a number: the guard finds no free good on main
    let (em, _, _) = inventions::build(&Data::earth(), &Settings::default());
    assert!(em.rows.iter().all(|r| !r.labour.is_nan() && !r.plant.is_nan()));
}

#[test]
fn every_kind_is_well_formed_and_its_neighbour_is_the_game_s() {
    // the game's table of tasks, read at run time
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/tasks.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let t: toml::Value = toml::from_str(&text).expect("tasks.toml");
    let mut game: BTreeSet<String> = BTreeSet::new();
    for k in t.get("kind").and_then(|v| v.as_array()).expect("kinds") {
        game.insert(k["name"].as_str().unwrap().to_string());
    }
    for s in t.get("sector").and_then(|v| v.as_array()).expect("sectors") {
        for n in s["names"].as_array().unwrap() {
            game.insert(n.as_str().unwrap().to_string());
        }
    }
    let ks = kinds::all();
    let mut names = BTreeSet::new();
    for k in ks {
        assert!(names.insert(k.name.clone()), "{} twice", k.name);
        assert!(game.contains(&k.neighbour), "{}: its neighbour {} is no kind or sector of data/tasks.toml", k.name, k.neighbour);
        assert!(!k.classes.is_empty(), "{} holds no class", k.name);
        assert!(matches!(k.layer.as_str(), "" | "rules" | "templates"), "{}: layer {}", k.name, k.layer);
        // presence and fallback are the tending piece's, filled since: tests/tasks.rs checks them (tending::check)
        assert!(k.presence.is_some() && !k.fallback.is_empty(), "{}: no presence or fallback", k.name);
    }
    // the rows the build writes under a switch have their kinds already, by the class each stub names
    for (class, flag) in [("plant", Flag::Schedule), ("carriage", Flag::Keyed), ("drilling", Flag::Keyed)] {
        let holding: Vec<&kinds::ProcessKind> = ks.iter().filter(|k| k.classes.iter().any(|c| c == class)).collect();
        assert_eq!(holding.len(), 1, "class {class}");
        assert_eq!(holding[0].flag, flag, "class {class}");
    }
    // the reader passes over fields it does not know, at the head and in a kind
    let k = kinds::parse("[rates]\nlot_t = 1.0\n\n[[kind]]\nname = \"x\"\nclasses = [\"x\"]\nneighbour = \"farm\"\nflag = \"keyed\"\npresence = 0.5\nrate = 2.0\n");
    assert_eq!(k.len(), 1);
    assert_eq!(k[0].presence, Some(0.5));
}
