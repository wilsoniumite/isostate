//! Hands and machines in the works (docs/rules/tasks.md).
//! With the switch off the golden test (tests/golden.rs) covers that the port
//! did not move.
//!
//! The island runs here are played on island 7 to 1925 (to 1949 for the
//! ceiling on yield, to 1959 for the office machines, to 1975 for office
//! computing and to 2030 for models) under the game's rules with six
//! families, with the switches they lean on set by name (`tasks.enabled`,
//! `tasks.land`, `tasks.yield_cap`, `tasks.computing`, `tasks.models`,
//! `tasks.office_machines`; the lorry, `tasks.lorry` and `lorry`, off) and
//! every other rule as the game has it. What they check
//! holds on any island's history (a run against another run, a new works
//! against its town, shares within their bounds, money that adds up), so a
//! later rule that changes island 7's history cannot break them; only one
//! that stopped the electric drive (in the works) or the hoist (at the pits)
//! being found by 1925 would, and the test says so (the two that wait for the
//! drive to run play to 1931, `DRIVE_END`). The tree is laid as the
//! game lays it (stage 6, with the drive); the one test of a town without a
//! station sets `tree.stage` by name.
#![allow(non_snake_case)]

use isostate_core::tasks::{self, TasksParams};
use isostate_core::*;

const END: i64 = 1925;

/// The end of the runs that wait for the hoist on the land: 1945. (1925, as the
/// rest, until 4 December 2026, when the people came to be kept by age on the
/// 1740s' bare living and island 7's first century grew slower.)
const LAND_END: i64 = 1945;

/// The end of the two runs that wait for the drive to run in a works: 1931.
/// (1925, as the rest, until 14 December 2026, when the planet came to be made
/// in libm's maths: planet 7 now finds the drive in 1917 and has no town with
/// electricity until 1930, when its first works are built with drives.)
const DRIVE_END: i64 = 1931;

fn params(on: bool) -> Params {
    let mut P = test_params();
    P.seed = 7;
    P.n_families = 6;
    P.end_year = Some(END);
    // played without the lorry and its roads (docs/rules/lorry.md), which came after:
    // its series is in the run's fingerprint, and from 1901 it changes island 7's history
    P.tasks = TasksParams { enabled: on, lorry: false, ..TasksParams::game() };
    P.lorry = Default::default();
    P
}

/// The game's content as a run under `P` plays it (with the tree laid).
fn content(P: &Params) -> Content {
    isostate_core::tree::content(P, test_content()).expect("the game's tree lays")
}

/// `replaces`, and a use whose goods are missing, read from a file of their own.
#[test]
fn a_use_replaces_another_where_it_is_laid() {
    let C = content(&test_params());
    let head = "[tasks]\nclasses = [\"haul\", \"tend\", \"clerk\", \"judge\", \"presence\"]\nclosed = [\"presence\"]\n[tasks.spread]\nhaul = [[0.0, 0.3], [1.0, 100.0]]\n";
    let one = |name: &str, on: &str, good: &str, replaces: &str| {
        format!(
            "[[use]]\nname = \"{name}\"\nclass = \"haul\"\non = [{on}]\nfrom = 0.0\nreach = 1.0\nplant = {{ {good} = 1.0 }}\nrun = {{}}\nminders = 0.1\nlife = 10.0\npace = 0.0\ncap = 1.0\nfound_after = 1900\ndiscover = {{}}\nscale = 1.0\n{replaces}\n"
        )
    };
    let old = one("old", "\"works\", \"farm\", \"quarry\"", "machinery", "");
    let farm = C.sector_name.iter().position(|x| x == "farm").unwrap();
    let quarry = C.sector_name.iter().position(|x| x == "quarry").unwrap();
    // laid: the old use loses the places the new one is used, and keeps the rest
    let t = tasks::table_from(&C, &format!("{head}{old}{}", one("new", "\"quarry\"", "machinery", "replaces = \"old\""))).unwrap();
    assert!(t.uses[0].on_works && t.uses[0].on_sector[farm] && !t.uses[0].on_sector[quarry]);
    assert!(t.uses[1].on_sector[quarry]);
    // not laid (a good the content lacks): nothing is replaced
    let t = tasks::table_from(&C, &format!("{head}{old}{}", one("new", "\"quarry\"", "unobtainium", "replaces = \"old\""))).unwrap();
    assert_eq!(t.uses.len(), 1);
    assert!(t.uses[0].on_sector[quarry]);
    // a name that is no use of the file is an error
    assert!(tasks::table_from(&C, &format!("{head}{old}{}", one("new", "\"quarry\"", "machinery", "replaces = \"nothing\""))).is_err());
}

#[test]
fn the_schedule_adds_up() {
    let haul = [(0.0, 0.3), (1.0, 100.0)];
    let (lo, hi): (f64, f64) = (0.3, 100.0);
    // units for a part of an even spread: lo * ((hi/lo)^b - (hi/lo)^a) / ln(hi/lo)
    for (a, b) in [(0.0, 1.0), (0.0, 0.2), (0.2, 0.5), (0.37, 0.91)] {
        let want = lo * ((hi / lo).powf(b) - (hi / lo).powf(a)) / (hi / lo).ln();
        let got = tasks::units(&haul, a, b);
        assert!((got - want).abs() < 1e-12 * want.max(1.0), "[{a}, {b}]: {got} against {want}");
    }
    assert_eq!(tasks::units(&haul, 0.5, 0.5), 0.0);
    // a part split in two holds what the whole holds, also across a bend
    let bent = [(0.0, 1.0), (0.4, 30.0), (1.0, 3000.0)];
    let whole = tasks::units(&bent, 0.1, 0.9);
    let parts = tasks::units(&bent, 0.1, 0.4) + tasks::units(&bent, 0.4, 0.9);
    assert!((whole - parts).abs() < 1e-12 * whole);
    // the share held at a given wage and cost: a hand worth w/c units
    for (w, c) in [(8.18, 8.50), (10.0, 2.0), (1.0, 5.0), (100.0, 0.5)] {
        let x = tasks::share_at(&haul, w / c);
        let want = ((w / c / lo).ln() / (hi / lo).ln()).clamp(0.0, 1.0);
        assert!((x - want).abs() < 1e-12, "{w}/{c}: {x} against {want}");
        if x > 0.0 && x < 1.0 {
            assert!((tasks::worth(&haul, x) - w / c).abs() < 1e-9 * w / c);
        }
    }
    // a unit costing 1.04 of a month's wage takes a fifth of hauling
    assert!((tasks::share_at(&haul, 1.0 / 1.04) - 0.20).abs() < 0.005);
    // the inverse on a bent schedule
    let x = tasks::share_at(&bent, 100.0);
    assert!((tasks::worth(&bent, x) - 100.0).abs() < 1e-9);
    assert!((tasks::rank_correlation(&[1.0, 2.0, 3.0, 4.0], &[10.0, 20.0, 15.0, 40.0]) - 0.8).abs() < 1e-12);
}

/// The place of the use named in the game's table.
fn use_of(C: &Content, name: &str) -> usize {
    C.tasks.uses.iter().position(|u| u.name == name).unwrap_or_else(|| panic!("no use {name:?} in the table"))
}

/// Runs `P` on content `C` to its end, and gives `save::check` of it.
fn check_of(P: Params, C: Content) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        let mut s = sim::start(&P, C);
        while s.year <= s.end_year {
            sim::run_year(&mut s).expect("money is conserved every month");
        }
        save::check(&s)
    })
}

/// The year island 7 has found every machine of the table for hauling (the
/// drive for the works, the hoist for the pits, and the tractor and the
/// cutter) under `params(true)`, as the tests below lean on it: they stop ten
/// years on. The combine, which tends and comes from 1935, is not waited for.
fn starts(s: &sim::Sim) -> Option<i64> {
    let f = &s.st.tasks.found;
    // (the lorry, a haul use behind its own switch, off in these runs, is never found)
    let haul: Vec<i64> = s.content.tasks.uses.iter().zip(f).filter(|(u, _)| u.class == tasks::HAUL && u.allowed(&s.params)).map(|(_, &y)| y).collect();
    if haul.is_empty() || haul.iter().any(|&y| y < 0) { None } else { haul.iter().copied().max() }
}

/// A machine works once it stands, on island 7 played a month at a time to
/// ten years past the find (under the game's rules with `tasks.enabled` and
/// `tasks.land` set by name). Every month: no works and no town's sector
/// holds more than it means to (`f_held` against `f_auto`, `land_held`
/// against `land_auto`); a works whose hands a unit fell had plant in place
/// when the month began; and a works founded after the find, which means to
/// hold its town's target, works its first month by hand at its recipe and
/// holds nothing then. Some of those come to hold part of their hauling once
/// their plant is delivered. Played on the old island, with the land off: since
/// the game's rules took the new land (docs/rules/land.md, "The switch") island 7
/// is another island, which does not find both the drive and the hoist by the
/// test's last year. And with the year's mean of works' hands on
/// (`towns.mean_hands`), which the game's rules switched off on 20 November
/// 2026 (docs/rules/towns.md): without it the old island 7 goes down another
/// path and finds the hoist too late for the test's years. And with haulage
/// off (`haulage.handling`, `haulage.wear`, docs/rules/haulage.md), which the
/// game's rules switched on on 26 November 2026: with the station's charge from
/// 1901 the old island 7 goes down another path and does not find both by then.
#[test]
#[ignore = "the case was the old island's under the older rule of people, which went on 4 December 2026 (S6); with the people kept by age it no longer comes, and another island must be found"]
fn machines_work_once_they_stand() {
    let mut P = params(true);
    isostate_core::params::test_old_island(&mut P);
    P.towns.mean_hands = true;
    P.haulage = Default::default();
    let mut s = sim::start(&P, content(&P));
    let mut fresh: Vec<usize> = Vec::new();
    let (mut first_months, mut came) = (0, 0);
    let mut seen: Vec<usize> = Vec::new();
    while s.year <= s.end_year && starts(&s).is_none_or(|y| s.year <= y + 10) {
        let year = s.year;
        for month in 0..12 {
            let plant: Vec<bool> = s.st.tasks.f_plant.iter().map(|p| p.iter().any(|&v| v > 0.0)).collect();
            sim::run_month(&mut s, month).expect("money is conserved every month");
            let st = &s.st;
            for f in 0..st.F_count.min(st.tasks.f_held.len()) {
                let (held, auto) = (st.tasks.f_held[f], st.tasks.f_auto[f]);
                assert!((0..tasks::K).all(|k| held[k] <= auto[k]), "{year}-{month}: works {f} holds {held:?}, more than it means to, {auto:?}");
                if st.f_alive[f] && st.tasks.f_factor[f] < 1.0 {
                    assert!(plant.get(f) == Some(&true), "{year}-{month}: works {f}'s hands fell with no plant in place");
                }
            }
            for f in fresh.drain(..) {
                if st.f_alive[f] {
                    assert_eq!(st.tasks.f_factor[f], 1.0, "{year}-{month}: works {f}'s first month is not by hand");
                    assert_eq!(st.tasks.f_held[f], [0.0; tasks::K]);
                    first_months += 1;
                }
            }
            for (t, row) in st.tasks.land_held.iter().enumerate() {
                for (k, held) in row.iter().enumerate() {
                    let auto = st.tasks.land_auto[t][k];
                    assert!((0..tasks::K).all(|c| held[c] <= auto[c]), "{year}-{month}: sector {k} of town {t} holds {held:?} over {auto:?}");
                }
            }
        }
        sim::end_year(&mut s);
        let st = &s.st;
        for &f in &st.new_firms_year {
            if st.f_alive[f] && starts(&s).is_some() && st.tasks.f_auto.get(f).is_some_and(|a| a[tasks::HAUL] > 0.0) {
                fresh.push(f);
                seen.push(f);
            }
        }
    }
    let y = starts(&s).expect("island 7 finds the drive and the hoist (if a later rule stops that, this test must be set again)");
    for &f in &seen {
        if s.st.f_alive[f] && s.st.tasks.f_held[f][tasks::HAUL] > 0.0 {
            came += 1;
        }
    }
    assert!(first_months > 0, "no works was founded meaning to hold machines after {y}");
    assert!(came > 0, "no works founded after {y} came to hold any of its hauling");
}

/// Office computing on island 7 to 1975, under the game's rules with
/// `tasks.enabled`, `tasks.land` and `tasks.computing` set by name and every
/// other rule as the game has it. Three runs side by side:
///
/// - with the switch on: money is conserved every month, through the find
///   (`run_year` checks); the use is found, from 1960 (nothing is found
///   before); no works' clerking meant for machines is ever below nothing or
///   above the use's reach, and none held is above what is meant; a works
///   whose method has no clerking (the hand trades) holds none; the land,
///   which has no clerking, holds none; and some works comes to hold part of
///   its clerking;
/// - with the switch off: the same run as the first to the end of 1940, by
///   `save::check` (nothing is found before 1960);
/// - with the switch on and the use taken out of the table in code: the same
///   run as with the switch off, to the end (the switch touches that use and
///   nothing else).
///
/// What it checks holds on any island's history, but for the find by 1975:
/// a later rule that stopped island 7 finding it by then breaks the test, and
/// the test says so.
#[test]
#[ignore = "the case was the old island's under the older rule of people, which went on 4 December 2026 (S6); with the people kept by age it no longer comes, and another island must be found"]
fn computing_off_is_off_and_on_stays_in_reach() {
    const TO: i64 = 1975;
    // played with the office machines off (`tasks.office_machines`, found from
    // 1901): with them a hand trade founded after their find means to hold its
    // town's clerking target, as every new works means to hold its town's target
    // in every class (it holds none of it, having no clerking), and this case
    // asks that a hand trade mean none. Played too with the first city's three
    // rules off (docs/rules/city.md), as it was written: with them island 7's
    // history after 1900 founds a saw pit in 1960 in a town whose clerking
    // target office computing has already raised, and it means to hold it. And
    // with the state's purse off (docs/rules/state.md), which came after: its
    // history after 1900 founds such a saw pit too (in 1971). And, until 4 December
    // 2026, with who works by age off (docs/rules/who-works.md), which came after: with
    // the purse off it still counted the hands by age from 1901, and its history founded
    // such a saw pit in 1971 too; it has no switch since. And with care off (docs/rules/care.md), which came after: its works
    // have no clerking either (every hour of theirs is presence), and one founded after
    // office computing raised its town's target means to hold it, as such a saw pit does.
    // And with the ground by method off (works.md, part I), which came after: its
    // history has a charcoal burning of 1960 that means to hold some clerking it has not
    let comp = |on: bool| {
        let mut P = params(true);
        P.end_year = Some(TO);
        P.tasks.computing = on;
        P.tasks.office_machines = false;
        P.city.follow_jobs = false;
        P.city.gather = false;
        P.city.dear_room = false;
        P.state = Default::default();
        P.care = Default::default();
        P.works.by_method = false;
        P
    };
    // a run to TO, with save::check at the end of 1940 and at the end
    let played = |P: Params, C: Content| {
        std::thread::spawn(move || {
            let mut s = sim::start(&P, C);
            let mut at1940 = String::new();
            while s.year <= s.end_year {
                let year = s.year;
                sim::run_year(&mut s).expect("money is conserved every month");
                if year == 1940 {
                    at1940 = save::check(&s);
                }
            }
            (at1940, save::check(&s))
        })
    };
    let on = std::thread::spawn(move || {
        let P = comp(true);
        let mut s = sim::start(&P, content(&P));
        let c = use_of(&s.content, "office_computing");
        let us = s.content.tasks.uses[c].clone();
        let k = us.class;
        let (mut at1940, mut most, mut hand) = (String::new(), 0.0f64, 0);
        while s.year <= s.end_year {
            let year = s.year;
            sim::run_year(&mut s).expect("money is conserved every month, through the find");
            if year == 1940 {
                at1940 = save::check(&s);
            }
            let (st, C) = (&s.st, &s.content);
            let found = st.tasks.found[c];
            assert!(found < 0 || found >= us.found_after.max(1960), "{year}: found in {found}");
            // the threshold is read per head: electrical goods made over the
            // island's people (a hundredth of slack, for the people counted
            // after the turn of the year)
            let per_head = |g: usize| st.cumprod[g] / st.pop.iter().sum::<f64>();
            if found == year + 1 {
                assert!(us.discover.iter().all(|&(g, x)| per_head(g) >= 0.99 * x), "{year}: found below its threshold a head");
            } else if found < 0 && year + 1 >= us.found_after {
                assert!(us.discover.iter().any(|&(g, x)| per_head(g) < 1.01 * x), "{year}: past its threshold a head and not found");
            }
            for f in 0..st.F_count.min(st.tasks.f_auto.len()) {
                let (x, h) = (st.tasks.f_auto[f][k], st.tasks.f_held[f][k]);
                assert!((0.0..=us.reach).contains(&x), "{year}: works {f} means to hold {x} of its clerking");
                assert!((0.0..=x).contains(&h), "{year}: works {f} holds {h} of its clerking, meaning {x}");
                if C.tasks.method[st.f_method[f]][k] == 0.0 {
                    assert!(x == 0.0 && h == 0.0, "{year}: works {f}, a {}, has no clerking and holds {h} of it", C.method_name[st.f_method[f]]);
                    if st.f_alive[f] {
                        hand += 1;
                    }
                }
                if st.f_alive[f] {
                    most = most.max(h);
                }
            }
            assert!(st.tasks.land_auto.iter().flatten().all(|a| a[k] == 0.0), "{year}: the land holds clerking");
        }
        let y = s.st.tasks.found[c];
        assert!(y >= 1960, "island 7 finds office computing by {TO} (if a later rule stops that, this test must be set again)");
        assert!(most > 0.0, "no works came to hold any of its clerking by {TO}, found in {y}");
        eprintln!("office computing found in {y}; the most a works held of its clerking by {TO}: {most:.3}; {hand} works-years of hand trades held none");
        (at1940, save::check(&s))
    });
    let off = played(comp(false), content(&comp(false)));
    let P = comp(true);
    let mut out = content(&P);
    let c = use_of(&out, "office_computing");
    out.tasks.uses.remove(c);
    let pg: Vec<usize> = {
        let mut v: Vec<usize> = out.tasks.uses.iter().flat_map(|u| u.plant.iter().map(|p| p.0)).collect();
        v.sort_unstable();
        v.dedup();
        v
    };
    out.tasks.plant_goods = pg;
    let out = played(P, out);
    let (on, off, out) = (on.join().unwrap(), off.join().unwrap(), out.join().unwrap());
    assert_eq!(on.0, off.0, "the switch on moved the run before 1941, though nothing is found before 1960");
    assert_eq!(out.1, off.1, "with the switch off the run to {TO} is not the run with office computing taken out of the table");
    assert_ne!(on.1, off.1, "office computing moved nothing by {TO}");
}
