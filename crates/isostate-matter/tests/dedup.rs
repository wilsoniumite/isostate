//! The menu's dedup key and its map (docs/designs/matter-dedup.md at v0.6.0): the key reads everything a solve reads,
//! so the horse, the water wheel, the windmill and the way on horseback are in the menu; and the map of
//! keys matches the rows after every build, with every switch off and with the build switches on (carting,
//! back, drilling and plant, alone and together). Every test here plays with the switches named in it,
//! and every other off.

use isostate_matter::capability::Dug;
use isostate_matter::menu::Rekeyed;
use isostate_matter::principles::Settings;
use isostate_matter::{generate, inventions, worlds, Data, Good, Kind, Menu, Req, Row, World};

/// The rows main's key dropped before it was widened, by class and name.
const FOUR: [(&str, &str); 4] = [("work", "a horse's work"), ("work", "a water wheel"), ("work", "a windmill"), ("way", "on horseback")];

fn mithril() -> Data {
    let mut w = World::default();
    w.extras.push(worlds::dir().join("mithril.toml").to_string_lossy().into_owned());
    Data::load(w)
}

/// Build all three stages on Earth and on mithril with these build switches on, and ask of each menu: the
/// four rows are there, found by name; every row's own key is in the map and points at that row; every
/// way of the top layer points at its own row; a second rekey moves no key and finds no shared pair.
fn check(switches: &[&str]) {
    let mut s = Settings::default();
    for k in switches {
        s.set(&format!("era.{k}"), 1.0).unwrap();
    }
    for (world, d) in [("Earth", Data::earth()), ("mithril", mithril())] {
        let (m, _, top) = inventions::build(&d, &s);
        let at = format!("{world}, {switches:?} on");
        for (class, name) in FOUR {
            assert!(m.rows.iter().any(|r| r.class == class && r.name == name), "{at}: no row '{name}'");
        }
        for (i, r) in m.rows.iter().enumerate() {
            assert_eq!(m.keyed(&Menu::row_key(r)), Some(i), "{at}: row {i} '{}' is not filed under its own key", r.name);
        }
        for w in &top.ways {
            let r = w.row.unwrap_or_else(|| panic!("{at}: the way '{}' has no row", w.name));
            assert_eq!(m.rows[r].name, w.name, "{at}: the way '{}' points at another row", w.name);
        }
        let mut again = m.clone();
        assert_eq!(again.rekey(), Rekeyed::default(), "{at}: a second rekey moved something");
    }
}

#[test]
fn every_switch_off() {
    check(&[]);
}

#[test]
fn carting_alone() {
    check(&["carting"]);
}

#[test]
fn back_alone() {
    check(&["back"]);
}

#[test]
fn drilling_alone() {
    check(&["drilling"]);
}

#[test]
fn plant_alone() {
    check(&["plant"]);
}

#[test]
fn the_four_build_switches_together() {
    check(&["carting", "back", "drilling", "plant"]);
}

#[test]
fn stage_1_s_burn_rows_are_filed_again() {
    // stage 1 sets each burn row's hours after add_row filed it; rekey files those rows again, and only them
    let (mut m, _) = generate::bottom_up(&Data::earth());
    let k = m.rekey();
    assert!(!k.moved.is_empty());
    assert_eq!(k.stale, k.moved.len());
    assert!(k.shared.is_empty());
    for &r in &k.moved {
        assert!(m.rows[r].class == "furnace" && m.rows[r].name.starts_with("burn "), "row '{}' moved", m.rows[r].name);
    }
}

#[test]
fn the_key_reads_what_a_solve_reads_and_no_more() {
    let mut m = Menu::default();
    let (a, _) = m.add_good("a".into(), Good { name: "a".into(), kind: Kind::Work, atoms: vec![] });
    let site = m.add_site("land", None, "ha a year");
    let row = |name: &str, labour: f64| Row { class: "work", name: name.into(), ins: vec![], outs: vec![(a, 1.0)], waste: vec![], labour, plant: 0.0, sites: vec![],
        req: Req::default(), main: a };
    let first = m.add_row(row("one", 1.0)).unwrap();
    // the same in all a solve reads, another name: one row
    assert_eq!(m.add_row(row("two", 1.0)), Some(first));
    // each of these differs in one thing a solve reads: a row of its own
    let mut v = vec![row("labour", 2.0)];
    let mut r = row("plant", 1.0);
    r.plant = 0.5;
    v.push(r);
    let mut r = row("sites", 1.0);
    r.sites = vec![(site, 0.1)];
    v.push(r);
    let mut r = row("engine", 1.0);
    r.req.engine = 0.03;
    v.push(r);
    let mut r = row("depth", 1.0);
    r.req.depth_m = 100.0;
    v.push(r);
    let mut r = row("dug", 1.0);
    r.req.dug = Dug::Pit;
    v.push(r);
    for r in v {
        let name = r.name.clone();
        let i = m.add_row(r).unwrap();
        assert_eq!(m.rows[i].name, name, "the row that differs in its {name} was merged");
    }
    assert_eq!(m.rows.len(), 7);
    // a row changed in place keeps its old key until rekey files it again
    m.rows[first].labour = 3.0;
    assert_eq!(m.keyed(&Menu::row_key(&m.rows[first])), None);
    let k = m.rekey();
    assert_eq!((k.moved, k.stale, k.shared.len()), (vec![first], 1, 0));
    assert_eq!(m.keyed(&Menu::row_key(&m.rows[first])), Some(first));
}
