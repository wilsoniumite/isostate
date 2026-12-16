//! The pit's own machines and the face's ladder read again
//! (docs/designs/pit-machines.md; docs/rules/tasks.md, "Rungs"): born asleep
//! behind `tasks.rungs`.
//!
//! Off, nothing is laid: neither the pit's haulage nor its minding, nor their
//! ideas, and the collieries keep the line they share with the woods, so that
//! the game's golden hashes (tests/golden_game.rs) hold. On, both uses are
//! laid with their ladders and parents, the colliery's own line stands in place
//! of the shared one for the collieries alone, and each use is sized as its
//! comment in data/tasks.toml says. Every case is played under the game's
//! rules with `tree.causes` set by name (the switch is refused without it).
#![allow(non_snake_case)]

use isostate_core::ladder::Known;
use isostate_core::*;

/// The pit's two uses, each waiting on a rung idea of its own name.
const PIT_USES: [&str; 2] = ["pit_haulage", "pit_minding"];

/// The game's rules with `tree.causes` and `tasks.rungs` as given.
fn params(causes: bool, rungs: bool) -> Params {
    let mut P = default_params();
    P.tree.causes = causes;
    P.tasks.rungs = rungs;
    P
}

fn idea(C: &Content, name: &str) -> usize {
    C.tech_name.iter().position(|n| n == name).unwrap_or_else(|| panic!("no idea {name}"))
}

fn use_of(C: &Content, name: &str) -> usize {
    C.tasks.uses.iter().position(|u| u.name == name).unwrap_or_else(|| panic!("no use {name}"))
}

fn sector(C: &Content, name: &str) -> usize {
    C.sector_name.iter().position(|n| n == name).unwrap_or_else(|| panic!("no sector {name}"))
}

/// The line the pits share with the woods, and the colliery's own.
const SHARED: [f64; 5] = [0.60, 0.30, 0.0, 0.10, 0.0];
const COLLIERY: [f64; 5] = [0.72, 0.19, 0.03, 0.04, 0.02];

#[test]
fn off_nothing_is_laid_and_the_collieries_keep_the_shared_line() {
    let P = default_params();
    assert!(!P.tasks.rungs);
    assert!(!serde_json::to_string(&P).unwrap().contains("rungs"), "params.json names a sleeping switch");
    for causes in [false, true] {
        let C = tree::content(&params(causes, false), default_content()).unwrap();
        for n in PIT_USES {
            assert!(!C.tech_name.iter().any(|x| x == n), "the idea {n} is laid with the switch off (causes {causes})");
            assert!(!C.tasks.uses.iter().any(|u| u.name == n), "the use {n} is laid with the switch off (causes {causes})");
        }
        for s in ["forestry", "quarry", "claypit", "ironmine", "coalmine"] {
            assert_eq!(C.tasks.sector[sector(&C, s)], SHARED, "{s} (causes {causes})");
        }
        // the cutter's ladder is not laid either
        assert!(C.tasks.uses[use_of(&C, "cutter")].rungs.is_empty());
    }
}

#[test]
fn on_the_uses_are_laid_with_their_ladders_and_parents_and_the_colliery_has_its_line() {
    let C = tree::content(&params(true, true), default_content()).unwrap();
    let needs = |n: &str| -> Vec<String> { C.tech_needs[idea(&C, n)].iter().map(|&p| C.tech_name[p].clone()).collect() };
    assert_eq!(needs("pit_haulage"), ["face_conveyor", "motor_vehicle"]);
    assert_eq!(needs("pit_minding"), ["office_computing"]);
    for (n, year) in [("pit_haulage", 1912), ("pit_minding", 1976)] {
        let t = idea(&C, n);
        assert_eq!(C.tech_target[t], year, "{n}");
        assert_eq!(abroad::history().idea[n], year, "{n}: history's table");
        assert!(C.tech_disc.row(t).iter().all(|&x| x == 0.0), "{n} has goods to wait on");
        let us = &C.tasks.uses[use_of(&C, n)];
        assert_eq!(us.idea, Some(t), "{n} waits on its own idea");
        assert!(us.switch.is_none() && us.found_after == 0 && us.discover.is_empty(), "{n} stands behind a switch or a floor");
        assert_eq!(us.rungs.len(), 1, "{n}");
        assert_eq!((us.rungs[0].known, us.rungs[0].ceiling), (Known::Idea(t), 1.0), "{n}");
        let coal = sector(&C, "coalmine");
        assert!(us.on_sector[coal] && us.on_sector.iter().filter(|&&b| b).count() == 1 && !us.on_works && !us.on_carting, "{n} is used elsewhere than the collieries");
    }
    let (h, m) = (use_of(&C, "pit_haulage"), use_of(&C, "pit_minding"));
    assert_eq!((C.tasks.uses[h].class, C.tasks.uses[h].from, C.tasks.uses[h].reach), (0, 0.0, 0.33));
    assert_eq!((C.tasks.uses[m].class, C.tasks.uses[m].from, C.tasks.uses[m].reach), (1, 0.0, 0.55));
    assert_eq!(C.tasks.uses[m].needs, [h]);
    // the face's ladder as read again
    let cutter = &C.tasks.uses[use_of(&C, "cutter")];
    let ladder: Vec<(String, f64)> = cutter.rungs.iter().map(|r| (r.idea.clone(), r.ceiling)).collect();
    let want = [("cutter", 1.0), ("face_conveyor", 1.08), ("power_loader", 1.52), ("powered_supports", 2.88)];
    assert_eq!(ladder, want.map(|(i, c)| (i.to_string(), c)));
    // the colliery's own line, for the collieries alone
    assert_eq!(C.tasks.sector[sector(&C, "coalmine")], COLLIERY);
    for s in ["forestry", "quarry", "claypit", "ironmine"] {
        assert_eq!(C.tasks.sector[sector(&C, s)], SHARED, "{s}");
    }
    // sought as any use with no switch is
    let P = params(true, true);
    assert!(tasks::idea_sought(&C, &P, idea(&C, "pit_haulage")) && tasks::idea_sought(&C, &P, idea(&C, "pit_minding")));
}

/// A world that lacks a new use's idea leaves that use out, and the minding,
/// which needs the haulage, with it; and an idea whose parent is left out goes
/// too (the haulage without the face conveyor), and the face's ladder keeps
/// only the rungs whose parents are laid (the power loader needs the face
/// conveyor, and the powered supports the power loader).
#[test]
fn a_world_lacking_a_new_idea_leaves_its_use_out() {
    let laid = |leave: &[&str]| -> Content {
        let mut P = params(true, true);
        P.tree.leave_out = leave.iter().map(|s| s.to_string()).collect();
        tree::content(&P, default_content()).unwrap()
    };
    let has = |C: &Content, n: &str| C.tasks.uses.iter().any(|u| u.name == n);
    let C = laid(&["pit_minding"]);
    assert!(has(&C, "pit_haulage") && !has(&C, "pit_minding"));
    let C = laid(&["pit_haulage"]);
    assert!(!has(&C, "pit_haulage") && !has(&C, "pit_minding"), "the minding is laid without the haulage it needs");
    let C = laid(&["face_conveyor"]);
    assert!(!C.tech_name.iter().any(|n| n == "pit_haulage"), "an idea is laid without its parent");
    assert!(!has(&C, "pit_haulage") && !has(&C, "pit_minding"));
    let cutter = &C.tasks.uses[use_of(&C, "cutter")];
    assert_eq!(cutter.rungs.iter().map(|r| r.ceiling).collect::<Vec<_>>(), [1.0], "the power loader needs the face conveyor, and goes with it");
}

/// Each new use is sized against the cutter as its comment in data/tasks.toml
/// says: plant by mass, run by energy, minders by crew, scale by hands. The
/// numbers are recomputed here from the cutter's line and the goods' units, to
/// the digits the file writes.
#[test]
fn each_new_use_is_sized_as_its_comment_says() {
    let C = tree::content(&params(true, true), default_content()).unwrap();
    let g = |n: &str| C.good_index[n];
    let kg = |n: &str| C.unit_t[g(n)].expect("a good with a mass") * 1000.0;
    let cutter = &C.tasks.uses[use_of(&C, "cutter")];
    let amount = |u: &tasks::Use, n: &str, of: &[(usize, f64)]| of.iter().find(|x| x.0 == g(n)).unwrap_or_else(|| panic!("{} has no {n}", u.name)).1;
    let cutter_kg = amount(cutter, "machinery", &cutter.plant) * kg("machinery") + amount(cutter, "electricals", &cutter.plant) * kg("electricals");
    assert!((cutter_kg - 2011.63).abs() < 0.01, "{cutter_kg}");
    let cutter_run = amount(cutter, "electricity", &cutter.run);
    // the chain cutter's twin in matter: 1,067 kg, 9,734 MJ a month, two men, 18 hands of haul
    let (m_kg, mj, crew, hands) = (1067.0, 9734.0, 2.0, 18.0);
    let near = |x: f64, want: f64, digits: f64, what: &str| assert!((x - want).abs() <= 0.5 * digits + 1e-9, "{what}: {x} against the file's {want}");

    // the haulage: 15 tonnes split as the tractor's plant by mass, 18,500 MJ of work as oil, one man, ten hands
    let u = &C.tasks.uses[use_of(&C, "pit_haulage")];
    let tractor = &C.tasks.uses[use_of(&C, "tractor")];
    let (tm, ts) = (amount(tractor, "machinery", &tractor.plant) * kg("machinery"), amount(tractor, "steel", &tractor.plant) * kg("steel"));
    let mass = cutter_kg * 15000.0 / m_kg;
    near(mass * tm / (tm + ts) / kg("machinery"), amount(u, "machinery", &u.plant), 0.1, "the haulage's machinery");
    near(mass * ts / (tm + ts) / kg("steel"), amount(u, "steel", &u.plant), 0.1, "the haulage's steel");
    let coal_eq = cutter_run * 18500.0 / mj * 1.1;
    near(coal_eq * kg("coal") * 29.3 / (kg("oil") * 41.868), amount(u, "oil", &u.run), 0.01, "the haulage's oil");
    near(0.104 * 1.0 / crew, u.minders, 0.001, "the haulage's minders");
    near(1.0 * (hands * 0.3) / (10.0 * C.tasks.spread[0][0].1), u.scale, 0.1, "the haulage's scale");
    assert_eq!(u.life, 20.0);

    // the minding: 2 tonnes of electrical goods, 26,300 MJ of electricity, a third of a man, three hands of tend
    let u = &C.tasks.uses[use_of(&C, "pit_minding")];
    near(cutter_kg * 2000.0 / m_kg / kg("electricals"), amount(u, "electricals", &u.plant), 0.1, "the minding's electrical goods");
    near(cutter_run * 26300.0 / mj, amount(u, "electricity", &u.run), 0.01, "the minding's electricity");
    near(0.104 * 0.33 / crew, u.minders, 0.0001, "the minding's minders");
    near(1.0 * (hands * 0.3) / (3.0 * C.tasks.spread[1][0].1), u.scale, 0.1, "the minding's scale");
    assert_eq!(u.life, 20.0);
}

/// A use with no `pace` or no `cap` is refused where it would be laid with the
/// switch off, and taken where it is laid under it.
#[test]
fn a_use_without_pace_or_cap_laid_off_the_switch_is_refused() {
    let bare = "\n[[use]]\nname = \"bare\"\nclass = \"haul\"\non = [\"coalmine\"]\nfrom = 0.0\nreach = 0.5\nplant = { machinery = 1.0 }\nrun = {}\nminders = 0.1\nlife = 10.0\nscale = 1.0\n";
    let text = format!("{}{bare}", tasks::TASKS_TOML);
    let off = tree::content(&params(false, false), default_content()).unwrap();
    let e = tasks::table_from(&off, &text).expect_err("a use with no pace laid with the switch off");
    assert!(e.contains("\"bare\"") && e.contains("tasks.rungs"), "{e}");
    let with_pace = format!("{}{bare}pace = 0.02\n", tasks::TASKS_TOML);
    assert!(tasks::table_from(&off, &with_pace).unwrap_err().contains("\"bare\""), "a use with a pace and no cap");
    let both = format!("{}{bare}pace = 0.02\ncap = 2.0\n", tasks::TASKS_TOML);
    assert!(tasks::table_from(&off, &both).is_ok());
    // under the switch (causes on: the use waits on an idea of its name, which no content has, so it is
    // not laid at all; named outright on a rung idea it is laid, with neither read)
    let on = tree::content(&params(true, true), default_content()).unwrap();
    let t = tasks::table_from(&on, &format!("{}{bare}idea = \"face_conveyor\"\n", tasks::TASKS_TOML)).expect("laid under the switch");
    let us = t.uses.iter().find(|u| u.name == "bare").expect("laid");
    assert_eq!((us.pace, us.cap), (0.0, 1.0));
}
