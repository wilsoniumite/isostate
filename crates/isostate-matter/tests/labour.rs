//! The tasks pass (docs/designs/matter-labour.md): machines take tasks by the game's copied rule, at the decade
//! before's prices. Every test plays with `p.era.tasks` on (which turns `p.era.hand` on) unless it says
//! otherwise, and every other switch off; the decade before is the history run's solve of the year ten years
//! earlier with every switch off, and at a step its first pricing with every switch off (era's convention). The
//! game's data/tasks.toml is read at test time, never compiled in.

use std::borrow::Cow;

use isostate_matter::era::{self, Before, Carry, EraCtx, EraSettings};
use isostate_matter::history::{self, Opts};
use isostate_matter::kinds;
use isostate_matter::principles::{self, Settings};
use isostate_matter::tasks_rule::PRESENCE;
use isostate_matter::{labour, machines, tasks, worlds, Capability, Menu};

fn earth() -> worlds::Setup {
    // the tasks and hand passes write nothing at build time, so one menu serves every setting here
    worlds::setup_with(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None, &Settings::default())
}

fn tasks_on() -> EraSettings {
    let mut s = EraSettings::default();
    s.set("tasks", 1.0).unwrap();
    s
}

fn hand_on() -> EraSettings {
    let mut s = EraSettings::default();
    s.set("hand", 1.0).unwrap();
    s
}

/// A decade's capability and its decade before (the history run's solve ten years earlier, every switch off).
fn decade(e: &worlds::Setup, y: i32, s: &EraSettings) -> (Capability, Before) {
    let cap = history::capability_with(y, &e.top, s);
    let before = Before::from_solve(&history::solve_year(&e.m, &e.top, y - 10, &Opts::default()));
    (cap, before)
}

/// A step's capability and its stand-in for the decade before.
fn step(e: &worlds::Setup, name: &str) -> (Capability, Before) {
    let cap = principles::step(name);
    let before = Before::at_step(&e.m, &e.pr, &cap);
    (cap, before)
}

fn year_menu<'m>(e: &'m worlds::Setup, y: i32, at_step: bool, cap: &Capability, before: &Before, s: &EraSettings) -> Cow<'m, Menu> {
    let carry = Carry::default();
    let cx = EraCtx { year: y, at_step, cap, d: &e.d, pr: &e.pr, s, before, carry: &carry };
    era::menu_at(&e.m, &cx)
}

/// Every case: some decades and every step, (year, at a step, capability, decade before).
fn cases(e: &worlds::Setup) -> Vec<(i32, bool, Capability, Before)> {
    let mut v: Vec<(i32, bool, Capability, Before)> = [1850, 1870, 1900, 1950, 2000].iter().map(|&y| {
        let (c, b) = decade(e, y, &tasks_on());
        (y, false, c, b)
    }).collect();
    for name in ["1750", "1800", "1850", "1900", "1950", "2000"] {
        let (c, b) = step(e, name);
        v.push((name.parse().unwrap(), true, c, b));
    }
    v
}

#[test]
fn before_any_machine_every_row_takes_its_hand_hours() {
    let e = earth();
    let first = machines::table().iter().map(|m| m.found).min().unwrap();
    assert!(first > 1800, "a machine found by {first}");
    let mut seen = 0;
    for (y, at, cap, before) in [(first - 10, false), (1800, true), (1750, true)].map(|(y, at)| {
        let (c, b) = if at { step(&e, &y.to_string()) } else { decade(&e, y, &tasks_on()) };
        (y, at, c, b)
    }) {
        let h = year_menu(&e, y, at, &cap, &before, &hand_on());
        let t = year_menu(&e, y, at, &cap, &before, &tasks_on());
        for (a, b) in h.rows.iter().zip(&t.rows) {
            assert!((a.labour - b.labour).abs() <= 1e-12 * a.labour.abs(), "{y}: {} {} against {}", a.name, b.labour, a.labour);
            assert_eq!(a.ins, b.ins, "{y}: {} took an input", a.name);
            seen += 1;
        }
    }
    assert!(seen > 30_000);
}

#[test]
fn no_row_takes_more_than_its_hand_hours_and_presence_is_never_taken() {
    let e = earth();
    let of = kinds::of_menu(&e.m, &e.d, &e.pr);
    let ks = kinds::all();
    let s = tasks_on();
    let mut held_rows = 0;
    for (y, at, cap, before) in cases(&e) {
        let h = year_menu(&e, y, at, &cap, &before, &hand_on());
        let t = year_menu(&e, y, at, &cap, &before, &s);
        assert!(h.rows.len() == t.rows.len() && h.goods.len() == t.goods.len(), "{y}: a row or a good added");
        let carry = Carry::default();
        let cx = EraCtx { year: y, at_step: at, cap: &cap, d: &e.d, pr: &e.pr, s: &s, before: &before, carry: &carry };
        let (takes, _) = labour::takes_from(&cx, &e.m);
        let sp = tasks::split_with(&cx, &e.m, &of);
        for (r, (a, b)) in h.rows.iter().zip(&t.rows).enumerate() {
            assert!(b.labour <= a.labour * (1.0 + 1e-12) + 1e-300, "{y}{}: {} takes {} hours, its hand hours {}", if at { " (step)" } else { "" }, a.name, b.labour, a.labour);
            assert!(b.labour.is_finite() && b.labour >= 0.0, "{y}: {} {}", a.name, b.labour);
            let k = of[r].unwrap();
            if !labour::through_rule(&ks[k]) {
                // keyed rows, work and draught: as the hand pass leaves them, to the bit
                assert_eq!(a.labour.to_bits(), b.labour.to_bits(), "{y}: keyed row {} ({}) moved", a.name, ks[k].name);
                assert_eq!(a.ins, b.ins, "{y}: keyed row {} took an input", a.name);
                assert!(takes[r].is_none(), "{y}: keyed row {} has a take", a.name);
            }
            if let Some(tk) = &takes[r] {
                held_rows += 1;
                assert_eq!(tk.held[PRESENCE], 0.0, "{y}: presence held in {}", a.name);
                assert!((tk.hand[PRESENCE] - sp[r].split[PRESENCE]).abs() <= 1e-12 * sp[r].split[PRESENCE].abs(), "{y}: {}'s presence moved", a.name);
                // the row keeps its presence whole
                assert!(b.labour >= tk.hand[PRESENCE] * (1.0 - 1e-12), "{y}: {} below its presence", a.name);
            }
        }
    }
    assert!(held_rows > 10_000, "machines held tasks in only {held_rows} rows");
}

#[test]
fn deterministic_at_one_and_four_threads() {
    let run = |threads: usize| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        pool.install(|| {
            let e = earth();
            let mut f: Vec<u64> = Vec::new();
            let s = tasks_on();
            let (cap, before) = decade(&e, 1950, &s);
            let t = year_menu(&e, 1950, false, &cap, &before, &s);
            for r in &t.rows {
                f.push(r.labour.to_bits());
                for &(g, q) in &r.ins {
                    f.push(g as u64);
                    f.push(q.to_bits());
                }
            }
            let mut pr = e.pr.clone();
            pr.settings.era = s.clone();
            let at = era::step_prices(&e.m, &e.d, &pr, &principles::step("1900"));
            f.extend(at.p.p.iter().map(|x| x.to_bits()));
            f
        })
    };
    let a = run(1);
    assert_eq!(a, run(4));
}

#[test]
fn atoms_and_books_balance_with_machines() {
    let e = earth();
    let s = tasks_on();
    let opts = Opts { era: s.clone(), ..Opts::default() };
    for y in [1850, 1900, 1950] {
        let (cap, before) = decade(&e, y, &s);
        let t = year_menu(&e, y, false, &cap, &before, &s);
        // the machines' products and run are among its inputs
        let machine_goods: Vec<usize> = machines::table().iter().filter_map(|m| t.good(&m.product())).collect();
        assert!(t.rows.iter().any(|r| r.ins.iter().any(|i| machine_goods.contains(&i.0))), "{y}: no row takes a machine");
        assert!(history::atoms(&t, e.d.el.n()) < 1e-9, "{y}: atoms out by {}", history::atoms(&t, e.d.el.n()));
        let v = history::solve_year(&t, &e.top, y, &opts);
        assert!(v.unmet.is_empty(), "{y}: {} goods unmet", v.unmet.len());
        let (under, gap) = history::books_recursion(&t, &v.allowed, &v.p, &v.rent);
        assert!(under < 1e-9 && gap < 1e-9, "{y}: books {under} {gap}");
        assert!(v.x.iter().all(|x| x.is_finite()) && v.p.p.iter().all(|p| !p.is_nan()), "{y}: a NaN in the solve");
    }
}

#[test]
fn off_is_main_and_tasks_off_is_the_hand_pass() {
    let e = earth();
    let (cap, before) = decade(&e, 1950, &tasks_on());
    // every switch off: the menu itself, not a copy
    match year_menu(&e, 1950, false, &cap, &before, &EraSettings::default()) {
        Cow::Borrowed(m) => assert!(std::ptr::eq(m, &e.m)),
        Cow::Owned(_) => panic!("with every switch off the year's menu was copied"),
    }
    // tending on and tasks off: the hand pass's menu, to the bit
    let mut s = hand_on();
    s.set("tending", 1.0).unwrap();
    let a = year_menu(&e, 1950, false, &cap, &before, &hand_on());
    let b = year_menu(&e, 1950, false, &cap, &before, &s);
    for (x, y) in a.rows.iter().zip(&b.rows) {
        assert!(x.labour.to_bits() == y.labour.to_bits() && x.ins == y.ins, "{}", x.name);
    }
    // the switch is off by default, and named
    assert!(!EraSettings::default().tending);
    let mut t = EraSettings::default();
    t.set("tending", 1.0).unwrap();
    assert!(t.tending && !t.tasks && !t.passes());
}

#[test]
fn the_copy_of_the_game_s_replaces_needs_and_switch_holds() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/tasks.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let v: toml::Value = toml::from_str(&text).unwrap();
    let uses = v.get("use").and_then(|u| u.as_array()).expect("the game's [[use]]s");
    // what the copy has beyond the game's uses is the tending of machines, which the game has not got
    let own = labour::GAME_USES.iter().filter(|c| !uses.iter().any(|u| u.get("name").and_then(|x| x.as_str()) == Some(c.name)));
    for c in own {
        assert_eq!(c.switch, Some("tending"), "the game has no use {}", c.name);
    }
    for u in uses {
        let name = u.get("name").and_then(|x| x.as_str()).unwrap();
        let c = labour::game_use(name).unwrap_or_else(|| panic!("the copy lacks the game's use {name}"));
        let replaces = u.get("replaces").and_then(|x| x.as_str());
        let switch = u.get("switch").and_then(|x| x.as_str());
        let needs: Vec<&str> = u.get("needs").and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|x| x.as_str()).collect()).unwrap_or_default();
        assert_eq!(c.replaces, replaces, "{name}: replaces");
        assert_eq!(c.switch, switch, "{name}: switch");
        assert_eq!(c.needs, needs.as_slice(), "{name}: needs");
    }
    // every machine of matter's that is not keyed stands for a use of the copy and of the rule
    let rule = isostate_matter::tasks_rule::rule();
    for m in machines::table() {
        assert!(labour::game_use(&m.use_).is_some() && rule.find(&m.use_).is_some(), "{}: no use {}", m.key, m.use_);
    }
}

#[test]
fn with_tending_off_no_tending_machine_holds_anything() {
    let e = earth();
    let table = machines::table();
    let tending: Vec<usize> = table.iter().enumerate().filter(|(_, m)| labour::game_use(&m.use_).and_then(|g| g.switch) == Some("tending")).map(|x| x.0).collect();
    assert!(tending.len() >= 4);
    let held = |s: &EraSettings, y: i32| -> usize {
        let (cap, before) = decade(&e, y, s);
        let carry = Carry::default();
        let cx = EraCtx { year: y, at_step: false, cap: &cap, d: &e.d, pr: &e.pr, s, before: &before, carry: &carry };
        labour::takes_from(&cx, &e.m).0.iter().flatten().filter(|t| t.machines.iter().any(|(i, n)| tending.contains(i) && *n > 0.0)).count()
    };
    let off = tasks_on();
    assert_eq!(held(&off, 1950), 0);
    assert_eq!(held(&off, 2000), 0);
    let mut on = tasks_on();
    on.set("tending", 1.0).unwrap();
    assert!(held(&on, 1950) > 0, "with p.era.tending on no tending machine holds anything in 1950");
}

#[test]
fn a_machine_with_no_price_is_not_offered() {
    let e = earth();
    let s = tasks_on();
    let (cap, mut before) = decade(&e, 1950, &s);
    let table = machines::table();
    let carry = Carry::default();
    let base: Vec<bool> = {
        let cx = EraCtx { year: 1950, at_step: false, cap: &cap, d: &e.d, pr: &e.pr, s: &s, before: &before, carry: &carry };
        labour::offers(&cx, &e.m).iter().map(|o| o.is_some()).collect()
    };
    let i = table.iter().position(|m| m.key == "electric_drive").unwrap();
    assert!(base[i]);
    let g = e.m.good(&table[i].product()).unwrap();
    for bad in [f64::INFINITY, f64::NAN] {
        before.p[g] = bad;
        let cx = EraCtx { year: 1950, at_step: false, cap: &cap, d: &e.d, pr: &e.pr, s: &s, before: &before, carry: &carry };
        let of = labour::offers(&cx, &e.m);
        assert!(of[i].is_none(), "the electric drive offered at a price of {bad}");
        // its rows keep the hand hours of the class it would hold, or take another machine: never priced out
        let t = era::menu_at(&e.m, &cx);
        assert!(t.rows.iter().all(|r| r.labour.is_finite()));
        assert!(!t.rows.iter().any(|r| r.in_of(g) > 0.0), "a row takes the electric drive with no price");
    }
    // the hoist's hands are the handling around a lift, not the lift
    let h = labour::hoist_handling_hands();
    assert!((h - 18.558).abs() < 1e-3, "{h}");
    assert_eq!(table.iter().find(|m| m.key == "hoist").map(labour::hands_of), Some(h));
}
