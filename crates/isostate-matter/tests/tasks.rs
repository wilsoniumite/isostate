//! The hand hours by class (docs/designs/matter-labour.md, "Each row's hours by class"): the rates well formed; every row at work at any
//! decade of the run or any of the six steps has a kind and a split, with no NaN and no class below nought;
//! presence never in a machine's reach; with `p.era.hand` off the year's menu is the menu itself; a keyed
//! row's classes sum to its written labour; with `p.era.hand` on, atoms and books still balance. Every test
//! plays with the switches named in it and every other off. The game's table of tasks is read at test time.

use std::borrow::Cow;

use isostate_matter::era::{self, Before, Carry, EraCtx, EraSettings};
use isostate_matter::kinds::{self, Flag};
use isostate_matter::principles::{self, Settings};
use isostate_matter::tasks::{self, CLASSES, CLOSED};
use isostate_matter::{history, tending, worlds, Menu};

fn earth_with(s: &Settings) -> worlds::Setup {
    worlds::setup_with(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None, s)
}

fn hand() -> Settings {
    let mut s = Settings::default();
    s.set("era.hand", 1.0).unwrap();
    s
}

/// Every row allowed at any decade of the run or at any of the six steps.
fn at_work(e: &worlds::Setup) -> Vec<bool> {
    let mut any = vec![false; e.m.rows.len()];
    let caps = history::decades().into_iter().map(|y| history::capability(y, &e.top)).chain(principles::steps());
    for c in caps {
        for (a, ok) in any.iter_mut().zip(e.m.allowed(&c)) {
            *a |= ok;
        }
    }
    any
}

#[test]
fn the_hand_rates_are_well_formed() {
    let bad = tending::check();
    assert!(bad.is_empty(), "{bad:#?}");
    let r = tending::rates();
    for (n, v) in [("road lot", r.road_lot_kg), ("waggon lot", r.waggon_lot_kg), ("clerk", r.clerk_h_lot), ("assay", r.assay_h), ("fee", r.fee_share),
        ("stoker", r.stoker_h_t)] {
        assert!(v.is_finite() && v > 0.0, "{n}: {v}");
    }
}

#[test]
fn every_row_at_work_has_a_kind_and_a_split() {
    let e = earth_with(&hand());
    let work = at_work(&e);
    let of = kinds::of_menu(&e.m, &e.d, &e.pr);
    let carry = Carry::default();
    // the decade before as each step prices it, and a decade before with no price at all (the fee then falls
    // to the row's own cost, and past that to none)
    let mut befores: Vec<(String, Before)> = principles::steps().iter().map(|c| (c.name.clone(), Before::at_step(&e.m, &e.pr, c))).collect();
    befores.push(("no prices".into(), Before { p: vec![f64::INFINITY; e.m.goods.len()], rent: vec![0.0; e.m.sites.len()], x: None }));
    let cap = principles::step("2000");
    let n_work = work.iter().filter(|w| **w).count();
    assert!(n_work > 10_000, "only {n_work} rows at work");
    for (name, before) in &befores {
        let cx = EraCtx { year: 1900, at_step: true, cap: &cap, d: &e.d, pr: &e.pr, s: &e.pr.settings.era, before, carry: &carry };
        let sp = tasks::split_with(&cx, &e.m, &of);
        for (r, row) in e.m.rows.iter().enumerate() {
            if !work[r] {
                continue;
            }
            let s = &sp[r];
            assert!(s.kind.is_some(), "{name}: row {} ({}) is at work with no kind, so no classes", row.name, row.class);
            for i in 0..5 {
                assert!(s.split[i].is_finite() && s.split[i] >= 0.0, "{name}: row {} ({}): {} is {}", row.name, row.class, CLASSES[i], s.split[i]);
                assert!(s.est[i].is_finite() && s.est[i] >= 0.0 && s.est[i] <= s.split[i] * (1.0 + 1e-12) + 1e-300, "{name}: row {}: estimated {} of {}",
                    row.name, s.est[i], s.split[i]);
            }
        }
    }
}

/// Every string a TOML value holds, anywhere in it.
fn strings(v: &toml::Value, out: &mut Vec<String>) {
    match v {
        toml::Value::String(s) => out.push(s.clone()),
        toml::Value::Array(a) => a.iter().for_each(|x| strings(x, out)),
        toml::Value::Table(t) => t.iter().for_each(|(k, x)| {
            out.push(k.clone());
            strings(x, out)
        }),
        _ => {}
    }
}

#[test]
fn presence_is_never_in_a_machine_s_reach() {
    // the game's own table of tasks, read now: its classes in matter's order, presence its one closed class
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let text = std::fs::read_to_string(root.join("data").join("tasks.toml")).expect("the game's data/tasks.toml");
    let t: toml::Value = toml::from_str(&text).expect("tasks.toml");
    let classes: Vec<&str> = t["tasks"]["classes"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    let closed: Vec<&str> = t["tasks"]["closed"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    assert_eq!(classes, CLASSES, "the game's classes are not matter's, in matter's order");
    assert_eq!(closed, CLOSED, "the game's closed classes are not matter's");
    // what the split hands on for machines never holds presence, on every row of the menu
    let e = earth_with(&hand());
    let cap = principles::step("1900");
    let before = Before::at_step(&e.m, &e.pr, &cap);
    let carry = Carry::default();
    let cx = EraCtx { year: 1900, at_step: true, cap: &cap, d: &e.d, pr: &e.pr, s: &e.pr.settings.era, before: &before, carry: &carry };
    let mut presence = 0.0;
    for s in tasks::split(&cx, &e.m) {
        let open = tasks::open_hours(&s);
        assert!(open.iter().all(|(c, _)| !CLOSED.contains(c)), "{open:?}");
        let sum: f64 = open.iter().map(|x| x.1).sum::<f64>() + s[4];
        let all: f64 = s.iter().sum();
        assert!((sum - all).abs() <= 1e-12 * all.abs().max(1e-300), "the open classes and presence are not the whole");
        presence += s[4];
    }
    assert!(presence > 0.0, "no row holds presence: the ways' share is lost");
    // the copied tasks rule, where it is on this branch: no use of a machine names presence
    let rule = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data").join("task_rule.toml");
    if let Ok(text) = std::fs::read_to_string(&rule) {
        let v: toml::Value = toml::from_str(&text).expect("task_rule.toml");
        if let Some(uses) = v.get("use") {
            let mut s = Vec::new();
            strings(uses, &mut s);
            assert!(s.iter().all(|x| !CLOSED.contains(&x.as_str())), "a use of data/task_rule.toml names a closed class");
        }
    }
}

fn same_but_labour(a: &Menu, b: &Menu) -> bool {
    a.rows.len() == b.rows.len()
        && a.goods.len() == b.goods.len()
        && a.rows.iter().zip(&b.rows).all(|(x, y)| x.class == y.class && x.name == y.name && x.ins == y.ins && x.outs == y.outs
            && x.plant.to_bits() == y.plant.to_bits() && x.sites == y.sites && x.req == y.req && x.main == y.main)
}

#[test]
fn off_is_main_and_on_moves_hours_only() {
    // off: the year's menu is the menu itself, not a copy
    let e = earth_with(&Settings::default());
    let cap = history::capability_with(1850, &e.top, &EraSettings::default());
    let before = Before::at_step(&e.m, &e.pr, &cap);
    let carry = Carry::default();
    let off = EraSettings::default();
    let cx = EraCtx { year: 1850, at_step: false, cap: &cap, d: &e.d, pr: &e.pr, s: &off, before: &before, carry: &carry };
    match era::menu_at(&e.m, &cx) {
        Cow::Borrowed(m) => assert!(std::ptr::eq(m, &e.m)),
        Cow::Owned(_) => panic!("with p.era.hand off the year's menu was copied"),
    }
    // the switch builds the same menu (the hand pass writes nothing at build time)
    let h = earth_with(&hand());
    assert!(same_but_labour(&e.m, &h.m) && e.m.rows.iter().zip(&h.m.rows).all(|(x, y)| x.labour.to_bits() == y.labour.to_bits()));
    // on: hours only, and a keyed row's to the bit
    let on = hand().era;
    let cx = EraCtx { year: 1850, at_step: false, cap: &cap, d: &h.d, pr: &h.pr, s: &on, before: &before, carry: &carry };
    let y = era::menu_at(&h.m, &cx);
    assert!(same_but_labour(&h.m, &y), "the hand pass moved more than hours");
    let of = kinds::of_menu(&h.m, &h.d, &h.pr);
    let ks = kinds::all();
    let mut moved = 0;
    for (r, (a, b)) in h.m.rows.iter().zip(&y.rows).enumerate() {
        if ks[of[r].unwrap()].flag == Flag::Keyed {
            assert_eq!(a.labour.to_bits(), b.labour.to_bits(), "keyed row {} moved", a.name);
        } else if a.labour != b.labour {
            moved += 1;
        }
    }
    assert!(moved > 1000, "the hand pass moved only {moved} schedule rows");
}

#[test]
fn a_keyed_row_s_classes_sum_to_its_written_labour() {
    let e = earth_with(&hand());
    let cap = principles::step("1850");
    let before = Before::at_step(&e.m, &e.pr, &cap);
    let carry = Carry::default();
    let cx = EraCtx { year: 1850, at_step: true, cap: &cap, d: &e.d, pr: &e.pr, s: &e.pr.settings.era, before: &before, carry: &carry };
    let of = kinds::of_menu(&e.m, &e.d, &e.pr);
    let sp = tasks::split_with(&cx, &e.m, &of);
    let (ks, hs) = (kinds::all(), tending::kinds());
    let mut n = 0;
    for (r, row) in e.m.rows.iter().enumerate() {
        let k = of[r].unwrap();
        if tasks::reads_total(&ks[k], &hs[k]) {
            continue;
        }
        let sum: f64 = sp[r].split.iter().sum();
        assert!((sum - row.labour).abs() <= 1e-9 * row.labour.abs(), "{} ({}): classes {sum} against written {}", row.name, ks[k].name, row.labour);
        if ks[k].flag == Flag::Keyed {
            n += 1;
        }
    }
    assert!(n > 500, "only {n} keyed rows");
}

#[test]
fn with_the_hand_pass_on_atoms_and_books_balance() {
    let e = earth_with(&hand());
    let on = hand().era;
    let opts = history::Opts { era: on.clone(), ..history::Opts::default() };
    let off = history::Opts::default();
    for y in [1850, 1950] {
        let before = Before::from_solve(&history::solve_year(&e.m, &e.top, y, &off));
        let cap = history::capability_with(y, &e.top, &on);
        let carry = Carry::default();
        let cx = EraCtx { year: y, at_step: false, cap: &cap, d: &e.d, pr: &e.pr, s: &on, before: &before, carry: &carry };
        let ym = era::menu_at(&e.m, &cx);
        assert!(history::atoms(&ym, e.d.el.n()) < 1e-9, "{y}: atoms out by {}", history::atoms(&ym, e.d.el.n()));
        let v = history::solve_year(&ym, &e.top, y, &opts);
        let (under, gap) = history::books_recursion(&ym, &v.allowed, &v.p, &v.rent);
        assert!(under < 1e-9 && gap < 1e-9, "{y}: books {under} {gap}");
        assert!(v.x.iter().all(|x| x.is_finite()) && v.p.p.iter().all(|p| !p.is_nan()), "{y}: a NaN in the solve");
    }
}
