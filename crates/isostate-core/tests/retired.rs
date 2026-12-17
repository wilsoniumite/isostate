//! The retired settings (`params::RETIRED`). Stage 5 of the pass over the rules
//! (`docs/designs/rules-pass.md`, section 4.5) retired eighteen: sixteen numbers
//! the sweeps found to move nothing are constants of their modules now, with the
//! values they had, and two pairs that were one number under two names are
//! folded. Two more went with the rule they served on 4 December 2026:
//! `people.growth_floor` with the people's yearly rate of increase, and
//! `people.ease` with births compared against a fixed bare living. A settings
//! file or a `--set` that still names one is refused by every road, in a
//! sentence that says it is no longer a setting and what it became, not as a
//! name nobody has heard of. No island is played here: the runs are held where
//! they were by the golden tests and by the sweep.
#![allow(non_snake_case)]

use std::path::PathBuf;

use isostate_core::params::{self, RETIRED};
use isostate_core::*;
use serde_json::json;

fn scratch(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("isostate-retired-test-{}-{name}", std::process::id()))
}

/// The refusal says which setting, that it is retired, and what became of it,
/// and is not serde's word for a field it does not know.
fn says_retired(err: &str, key: &str, became: &str) {
    assert!(err.contains(&format!("{key} is no longer a setting: ")), "{key}: {err}");
    assert!(err.contains(became), "{key}: the refusal does not say what it became: {err}");
    assert!(!err.contains("unknown field") && !err.contains("there is no parameter"), "{key}: refused as an unknown name: {err}");
}

/// `canals.induced` as `[canals]` with `induced = 1` in TOML, and as
/// `{"canals": {"induced": 1}}` in JSON.
fn as_files(key: &str) -> (String, String) {
    let (group, name) = key.split_once('.').expect("every retired setting belongs to a mechanism");
    (format!("[{group}]\n{name} = 1\n"), format!("{{\"{group}\": {{\"{name}\": 1}}}}"))
}

#[test]
fn every_retired_setting_is_refused_by_every_road_and_says_what_it_became() {
    assert_eq!(RETIRED.len(), 19, "sixteen constants, two folded pairs, and two that went with the rule they served");
    for (n, &(key, became)) in RETIRED.iter().enumerate() {
        // the sweep's --set, over either set of rules (a mechanism left at its default is started from there)
        for P in [test_params(), test_params()] {
            let err = params::set_field(&P, key, &json!(1)).expect_err(key);
            assert!(err.starts_with(&format!("--set {key}: ")), "{err}");
            says_retired(&err, key, became);
        }
        // and the whole of a sweep's settings, refused before anything runs

        // a settings file, in TOML and in JSON, laid over the game's rules or read on its own
        let (toml, json) = as_files(key);
        for err in [
            test_params().with_toml_overrides(&toml).expect_err(key),
            test_params().with_json_overrides(&json).expect_err(key),
            Params::from_toml_str(&toml).expect_err(key),
            Params::from_json_str(&json).expect_err(key),
        ] {
            assert!(err.starts_with("params: "), "{err}");
            says_retired(&err, key, became);
        }
        // and from a file on disk, which names the file; every other one a JSON file
        let file = scratch(&format!("{n}.{}", if n % 2 == 0 { "toml" } else { "json" }));
        std::fs::write(&file, if n % 2 == 0 { &toml } else { &json }).unwrap();
        let err = test_params().load_over(&file).expect_err(key);
        let _ = std::fs::remove_file(&file);
        assert!(err.contains(&file.display().to_string()), "{err}");
        says_retired(&err, key, became);
    }
}

/// The command lines refuse one before anything is run or written.
#[test]
fn the_command_lines_refuse_a_retired_setting_before_anything_runs() {
    let out = scratch("out");
    let dir = out.to_str().unwrap();
    let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let file = scratch("params.toml");
    std::fs::write(&file, "[canals]\nhurdle = 0.1\ninduced = 1.0\n").unwrap();
    let err = cli::main_with_args(&args(&["run", "--out", dir, "--rules", "game", "--params", file.to_str().unwrap()])).unwrap_err();
    let _ = std::fs::remove_file(&file);
    assert!(err.contains("params.toml") && err.contains("canals.induced is no longer a setting") && err.contains("folded into canals.hurdle"), "{err}");
    assert!(!out.exists(), "nothing is written when a setting is refused");
}

/// No setting that is still a setting is on the list: a name that came back
/// as a setting while the list still refused it could never be set.
#[test]
fn no_retired_name_is_a_setting_again() {
    for P in [test_params(), test_params()] {
        let doc = serde_json::to_value(&P).unwrap();
        for &(key, _) in RETIRED {
            let (group, name) = key.split_once('.').unwrap();
            assert!(doc.get(group).and_then(|g| g.get(name)).is_none(), "{key} is a setting again: take it off params::RETIRED");
        }
        assert_eq!(params::retired(&doc), None);
    }
    // the settings that stay beside them are still settings (the critic's three wait for stage 6)
    for key in ["people.found_cells", "people.found_spacing", "carting.max_share", "canals.hurdle", "mines.sink", "mines.open_at", "railways.districts"] {
        params::set_field(&test_params(), key, &json!(2)).unwrap_or_else(|e| panic!("{key}: {e}"));
    }
}

/// The constants have the values the settings had, and are what the planners
/// and the mechanisms are given.
#[test]
fn the_constants_are_the_values_the_settings_had() {
    assert_eq!(railways::MAX_PROJECTS, 40);
    assert_eq!((canals::MAX_PROJECTS, canals::DISTRICTS, canals::COOL_YEARS), (12, 6, 5));
    assert_eq!((canals::BRANCH_GAP, canals::DISTRICT_SPACING, canals::NAVVY_MAX_SHARE, canals::NAVVY_ADJUST), (3.0, 6.0, 0.2, 0.25));
    assert_eq!(mines::CELL_LIMIT, 0.5);
    assert_eq!((towns::DECLINE_YEARS, towns::BACK_SPAN), (15, 40));
    assert_eq!(prices::GLUT_FLOOR, 0.0);
    assert_eq!((chronicle::AT_LEAST, chronicle::FILL_FLOOR, chronicle::BASE_YEARS), (2, 0.45, 5));
    // the mines' threshold is the old one to the last bit: sink over payback, 40 over 4
    let m = mines::MineParams::game();
    assert_eq!((m.sink, m.open_at.to_bits()), (40.0, (40.0f64 / 4.0).to_bits()));

    let (C, P, st) = (test_content(), test_params(), State::default());
    let w = railways::way(&st, &C, &P);
    assert_eq!(w.max_projects, railways::MAX_PROJECTS);
    // the railway keeps the port's two numbers that are one (docs/rules/railways.md)
    assert_eq!((w.hurdle, w.induced), (P.rail_hurdle, P.rail_induced));
    let w = canals::way(&st, &C, &P);
    assert_eq!((w.max_projects, w.districts, w.cool_years), (canals::MAX_PROJECTS, canals::DISTRICTS, canals::COOL_YEARS));
    assert_eq!((w.branch_gap, w.district_spacing), (canals::BRANCH_GAP, canals::DISTRICT_SPACING));
    // the canals' induced traffic is folded into the hurdle: one times the saving
    assert_eq!((w.hurdle, w.induced), (P.canals.hurdle, 1.0));
}

/// The forgotten settings (`params::FORGOTTEN`): `decay`, the port's table of
/// each good's monthly loss of stock, which each good's card in the content
/// carries since 10 December 2026, and `cluster_K_mult`, which nothing read. An
/// old `params.json` that still names them reads, by every road a settings
/// file is read, as the same file without them; a `--set` typed today is
/// refused, as any name that is not a setting is.
#[test]
fn an_old_params_file_that_names_a_forgotten_setting_still_reads() {
    assert_eq!(params::FORGOTTEN, &["decay", "cluster_K_mult", "railways.climb", "canals.climb", "canals.water", "roads", "ways.rail_bank_price", "ways.rail_route", "abroad", "state.book_file", "wants", "trade", "fuel.fallback", "works.order_queue", "works.build_extension", "people.enabled", "people.shelves_go", "people.far_cost", "people.school_cut", "people.medicine", "growth_slope", "growth_base", "growth_cap", "found_activity", "found_distance", "towns.enabled", "towns.donor_wage", "towns.rent_floor", "urban_density0", "urban_density_growth", "carting.enabled", "carting.sourced", "ground.room", "ground.reach", "ground.fill", "ground.belt", "city.follow_jobs", "city.gather", "city.dear_room", "hands.short_rise"]);
    let P = test_params();
    let mut old = serde_json::to_value(&P).unwrap();
    for key in params::FORGOTTEN {
        assert!(old.pointer(&format!("/{}", key.replace('.', "/"))).is_none(), "{key} is a setting again: take it off params::FORGOTTEN");
    }
    // a params.json written before 10 December 2026 held both, with these numbers
    let decay = [0.03, 0.01, 0.005, 0.002, 0.002, 0.002, 0.003, 0.01, 0.002, 0.002, 0.003, 0.005, 0.002, 0.003, 0.002, 0.5];
    old["decay"] = json!(decay);
    old["cluster_K_mult"] = json!(6.0);
    let json = serde_json::to_string_pretty(&old).unwrap();
    // (in TOML the two go first: a key after the first table would be the table's)
    let toml = format!("decay = {decay:?}\ncluster_K_mult = 6.0\n{}", toml::to_string(&P).unwrap());
    assert!(json.contains("\"decay\"") && json.contains("\"cluster_K_mult\"") && toml.contains("cluster_K_mult = 6.0"));
    assert_eq!(Params::from_json_str(&json).unwrap(), P, "params.json");
    assert_eq!(Params::from_toml_str(&toml).unwrap(), P, "TOML");
    assert_eq!(test_params().with_json_overrides(&json).unwrap(), P, "laid over the game's rules");
    assert_eq!(test_params().with_toml_overrides("seed = 7\ncluster_K_mult = 2.0\ndecay = [0.1]\n").unwrap().seed, 7);
    for (n, text) in [&json, &toml].into_iter().enumerate() {
        let file = scratch(&format!("forgotten.{}", if n == 0 { "json" } else { "toml" }));
        std::fs::write(&file, text).unwrap();
        let (read, over) = (Params::load(&file), test_params().load_over(&file));
        let _ = std::fs::remove_file(&file);
        assert_eq!((read.unwrap(), over.unwrap()), (P.clone(), P.clone()), "{}", file.display());
    }
    // the same numbers are on the goods' cards, and decay is read from there alone
    let C = tree::content(&P, test_content()).unwrap();
    for (g, d) in decay.iter().enumerate() {
        assert_eq!((C.decay[g], tree::decay(&C)[g]), (Some(*d), *d), "{}", C.good_name[g]);
    }
    // typed today, they are not settings
    for key in params::FORGOTTEN {
        assert!(params::set_field(&P, key, &json!(1)).is_err(), "--set {key}");
    }
}

/// `railways.climb` (forgotten on 14 December 2026, when the railway's route
/// came to read the course's card, `ways.rail_route`): a run's `params.json`
/// written before then names it under `railways`, as `"climb": false`, and
/// still reads, by every road a settings file is read, as the same file
/// without it, the other railway settings kept; typed today it is refused.
#[test]
fn an_old_params_file_that_names_railways_climb_still_reads() {
    let mut P = test_params();
    P.railways.cool_years = 7;
    let mut old = serde_json::to_value(&P).unwrap();
    old["railways"]["climb"] = json!(false);
    let json = serde_json::to_string_pretty(&old).unwrap();
    assert!(json.contains("\"climb\": false"));
    let toml = toml::to_string(&P).unwrap().replace("[railways]\n", "[railways]\nclimb = true\n");
    assert!(toml.contains("climb = true"), "{toml}");
    assert_eq!(Params::from_json_str(&json).unwrap(), P, "params.json");
    assert_eq!(Params::from_toml_str(&toml).unwrap(), P, "TOML");
    assert_eq!(test_params().with_json_overrides(&json).unwrap(), P, "laid over the game's rules");
    assert_eq!(test_params().with_toml_overrides("[railways]\nclimb = true\ncool_years = 7\n").unwrap(), P);
    assert!(params::set_field(&P, "railways.climb", &json!(true)).is_err());
}

/// The rules deleted on 17 December 2026, never switched on in a game: an old
/// `params.json` names `canals.climb`, `canals.water`, the whole `roads` table
/// the two railway switches `ways.rail_bank_price` and `ways.rail_route`
/// the merchants' `trade` table (`trade.routes`, `trade.local_first`) and
/// `fuel.fallback`, and still reads as the same file without them; typed today they are refused.
#[test]
fn an_old_params_file_that_names_the_rules_deleted_on_17_december_still_reads() {
    let P = test_params();
    let mut old = serde_json::to_value(&P).unwrap();
    old["canals"]["climb"] = json!(false);
    old["canals"]["water"] = json!(false);
    old["roads"] = json!({"enabled": false, "toll": 0.05, "turnpike_stone": 110.0});
    old["ways"]["rail_bank_price"] = json!(false);
    old["ways"]["rail_route"] = json!(false);
    old["trade"] = json!({"routes": false, "local_first": false});
    old["fuel"]["fallback"] = json!(false);
    let json = serde_json::to_string_pretty(&old).unwrap();
    assert_eq!(Params::from_json_str(&json).unwrap(), P, "params.json");
    assert_eq!(test_params().with_json_overrides(&json).unwrap(), P, "laid over the game's rules");
    let toml = format!("{}\n[roads]\nenabled = true\n[trade]\nroutes = true\n", toml::to_string(&P).unwrap());
    assert_eq!(Params::from_toml_str(&toml).unwrap(), P, "TOML");
    for key in ["canals.climb", "canals.water", "roads.enabled", "ways.rail_bank_price", "ways.rail_route", "trade.routes", "trade.local_first", "fuel.fallback"] {
        assert!(params::set_field(&P, key, &json!(true)).is_err(), "--set {key}");
    }
}

/// Ideas by sea (`abroad`) and history's book of acts went on 17 December
/// 2026, never on in a game: an old `params.json` that names the `abroad`
/// table or `state.book_file` reads as the same file without them; one that
/// asks for `state.book = "history"` played another game, and is refused in a
/// sentence that says the book is gone, by every road.
#[test]
fn ideas_by_sea_and_historys_book_are_forgotten_and_the_book_refused() {
    let P = test_params();
    let mut old = serde_json::to_value(&P).unwrap();
    old["abroad"] = json!({"ideas": false, "sea": 105.0, "lag": 5, "file": "worlds/a.toml"});
    old["state"]["book_file"] = json!("data/worlds/still/book.toml");
    let json = serde_json::to_string_pretty(&old).unwrap();
    assert_eq!(Params::from_json_str(&json).unwrap(), P, "params.json");
    assert_eq!(test_params().with_json_overrides(&json).unwrap(), P, "laid over the game's rules");
    assert_eq!(test_params().with_toml_overrides("[abroad]\nideas = true\n").unwrap(), P, "TOML");
    for key in ["abroad.ideas", "state.book_file"] {
        assert!(params::set_field(&P, key, &json!(true)).is_err(), "--set {key}");
    }
    old["state"]["book"] = json!("history");
    let json = serde_json::to_string_pretty(&old).unwrap();
    for err in [Params::from_json_str(&json).unwrap_err(), test_params().with_toml_overrides("[state]\nbook = \"history\"\n").unwrap_err(), params::set_field(&P, "state.book", &json!("history")).unwrap_err()] {
        assert!(err.contains("state.book = \"history\" is no longer a book"), "{err}");
    }
}
