//! Other worlds (docs/worlds/README.md): a run may read its own table of years
//! abroad (`abroad.file`) and its own machines for tasks (`tasks.file`) in
//! place of those built in, as it may read its own tree (`tree.file`). These
//! tests read content. The farm purchase check also opens a working island.
#![allow(non_snake_case)]

use isostate_core::*;

/// A folder of one test's own in the temporary folder, removed with what is in
/// it when the test is done (when it is dropped, a failing test too). One a
/// test, since the tests run side by side in one program.
struct TempDir(std::path::PathBuf);

impl TempDir {
    fn new(test: &str) -> TempDir {
        let dir = std::env::temp_dir().join(format!("isostate-worlds-{}-{test}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }

    /// A file in the folder, by its whole path.
    fn file(&self, name: &str, text: &str) -> String {
        let path = self.0.join(name);
        std::fs::write(&path, text).unwrap();
        path.to_string_lossy().into_owned()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn without_files_the_content_reads_the_tables_built_in() {
    let P = test_params();
    let C = tree::content(&P, test_content()).unwrap();
    assert_eq!(&C.abroad, abroad::table());
    let built_in = tasks::table_from(&C, tasks::TASKS_TOML).unwrap();
    assert_eq!(format!("{:?}", C.tasks), format!("{built_in:?}"));
}

#[test]
fn a_table_of_years_abroad_from_a_file_is_the_one_read() {
    let mut P = test_params();
    let C0 = tree::content(&P, test_content()).unwrap();
    let t = C0.tech_name.iter().position(|n| n == "railway").unwrap();
    assert_eq!(abroad::idea_year(&C0, t), abroad::table().idea.get("railway").copied());
    // the table built in, with the railway a century late
    let text = abroad::ABROAD_TOML.lines().map(|l| if l.starts_with("railway =") { "railway = 1925".to_string() } else { l.to_string() }).collect::<Vec<_>>().join("\n");
    let dir = TempDir::new("abroad");
    P.abroad.file = dir.file("abroad.toml", &text);
    let C = tree::content(&P, test_content()).unwrap();
    assert_eq!(abroad::idea_year(&C, t), Some(1925));
    // every other idea as built in
    for (name, &y) in &abroad::table().idea {
        if name != "railway" {
            assert_eq!(C.abroad.idea.get(name), Some(&y), "{name}");
        }
    }
}

#[test]
fn machines_for_tasks_from_a_file_are_the_ones_read() {
    let mut P = test_params();
    let C0 = tree::content(&P, test_content()).unwrap();
    let hoist = C0.tasks.uses.iter().find(|u| u.name == "hoist").expect("the hoist").found_after;
    assert_eq!(hoist, 1901);
    // the file built in, read from a file, is the table built in
    let dir = TempDir::new("machines");
    P.tasks.file = dir.file("tasks-same.toml", tasks::TASKS_TOML);
    let same = tree::content(&P, test_content()).unwrap();
    assert_eq!(format!("{:?}", same.tasks), format!("{:?}", C0.tasks));
    // the hoist found from 1820: only its year differs
    let mut in_hoist = false;
    let text = tasks::TASKS_TOML
        .lines()
        .map(|l| {
            if l.starts_with("name = ") {
                in_hoist = l == "name = \"hoist\"";
            }
            if in_hoist && l.starts_with("found_after = ") { "found_after = 1820".to_string() } else { l.to_string() }
        })
        .collect::<Vec<_>>()
        .join("\n");
    P.tasks.file = dir.file("tasks-early.toml", &text);
    let early = tree::content(&P, test_content()).unwrap();
    assert_eq!(early.tasks.uses.iter().find(|u| u.name == "hoist").unwrap().found_after, 1820);
    assert_eq!(early.tasks.uses.len(), C0.tasks.uses.len());
}

#[test]
fn a_file_that_is_not_there_is_refused_by_name() {
    let mut P = test_params();
    P.abroad.file = "no/such/abroad.toml".to_string();
    let e = tree::content(&P, test_content()).unwrap_err();
    assert!(e.contains("no/such/abroad.toml"), "{e}");
    let mut P = test_params();
    P.tasks.file = "no/such/tasks.toml".to_string();
    let e = tree::content(&P, test_content()).unwrap_err();
    assert!(e.contains("no/such/tasks.toml"), "{e}");
}

#[test]
fn the_files_left_empty_are_not_written_into_the_params() {
    // so that a run's params.json, and every hash taken of it, is as it was
    let P = test_params();
    let json = serde_json::to_value(&P).unwrap();
    assert!(json["abroad"].get("file").is_none());
    assert!(json["tasks"].get("file").is_none());
    assert!(json["tree"].get("leave_out").is_none());
    assert!(json["tree"].get("world").is_none());
    assert!(json["state"].get("book_file").is_none());
    // and each, once set, is written and read back
    let mut Q = P.clone();
    Q.abroad.file = "worlds/a.toml".to_string();
    Q.tasks.file = "worlds/t.toml".to_string();
    Q.tree.leave_out = vec!["electricity".to_string(), "oil".to_string()];
    Q.tree.world = "worlds/w.toml".to_string();
    let back: Params = serde_json::from_value(serde_json::to_value(&Q).unwrap()).unwrap();
    assert_eq!(back.abroad.file, "worlds/a.toml");
    assert_eq!(back.tasks.file, "worlds/t.toml");
    assert_eq!(back.tree.leave_out, ["electricity", "oil"]);
    assert_eq!(back.tree.world, "worlds/w.toml");
}

/// What would do nothing is refused by the name of its setting: a world's
/// changes to the tree where no tree is laid, and machines where the content
/// has no table of tasks to lay them on.
#[test]
fn a_world_with_no_tree_to_lay_it_on_is_refused_by_name() {
    // tree.stage 0: the content's stage 0 alone, no tree laid
    let mut P = test_params();
    P.tree.stage = 0;
    P.tree.leave_out = vec!["electricity".to_string()];
    let e = played(&P).unwrap_err();
    assert!(e.contains("tree.leave_out") && e.contains("tree.stage is 0"), "{e}");
    P.tree.leave_out.clear();
    P.tree.world = "worlds/w.toml".to_string();
    let e = played(&P).unwrap_err();
    assert!(e.contains("tree.world") && e.contains("tree.stage is 0"), "{e}");
    // and lay_world, asked to lay a world on stage 0, says the same
    let e = tree::lay_world(&test_content(), isostate_core::content::DEFAULT_CONTENT_TOML, 0, false, &["oil".to_string()], None).unwrap_err();
    assert!(e.contains("tree.leave_out"), "{e}");
    // with neither set, stage 0 is the content as given
    P.tree.world.clear();
    played(&P).unwrap();
}

#[test]
fn a_world_on_content_that_already_carries_the_tree_is_refused_by_name() {
    // the game's tree already laid: laying a world now would change nothing
    let mut P = test_params();
    let laid = played(&P).unwrap();
    assert_eq!(laid.stage, P.tree.stage);
    P.tree.leave_out = vec!["electricity".to_string()];
    let e = tree::content(&P, laid.clone()).unwrap_err();
    assert!(e.contains("tree.leave_out") && e.contains("already carries"), "{e}");
    P.tree.leave_out.clear();
    P.tree.world = "worlds/w.toml".to_string();
    let e = tree::content(&P, laid.clone()).unwrap_err();
    assert!(e.contains("tree.world") && e.contains("already carries"), "{e}");
    // without a world, laid content passes through as it was
    P.tree.world.clear();
    tree::content(&P, laid).unwrap();
}

/// The game's content as a run under `P` is played on it.
fn played(P: &Params) -> Result<Content, String> {
    tree::content(P, test_content())
}

const POWER: [&str; 4] = ["electricity", "electricals", "oil", "fertiliser"];

// A trial on the same field. The line replaces the old machine in its
// standing column, including the old way it rode on quality.
const REAP: &str = r#"
[[improvement]]
name = "farm machinery"
known_by = "farm_machinery"
lift = { farm = 0.04 }
buys = { machinery = 0.0003 }
adds = true
"#;

/// The parameters of a world kept in `data/worlds/NAME/params.toml`, laid over
/// the game's, with its files' paths (from the repository's root, where a run
/// is begun) made whole for a test, which runs in the crate's folder.
fn world_params(name: &str) -> Params {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut P = test_params().load_over(&root.join(format!("data/worlds/{name}/params.toml"))).unwrap();
    let whole = |p: &mut String| {
        if !p.is_empty() {
            *p = root.join(&*p).to_string_lossy().into_owned();
        }
    };
    whole(&mut P.tree.file);
    whole(&mut P.tree.world);
    whole(&mut P.tasks.file);
    whole(&mut P.abroad.file);
    whole(&mut P.state.book_file);
    P
}

#[test]
fn the_steam_world_is_read_whole() {
    let P = world_params("steampunk");
    let C = played(&P).unwrap();
    for g in POWER {
        assert!(!C.good_name.iter().any(|n| n == g), "{g} is still a good");
    }
    for t in ["difference_engine", "analytical_engine"] {
        assert!(C.tech_name.iter().any(|n| n == t), "{t} is not an idea");
    }
    let wagon = C.tech_name.iter().position(|n| n == "motor_vehicle").unwrap();
    assert_eq!(C.tech_label[wagon], "The steam wagon");
    // every machine of the world is laid, and each runs on coal
    let names: Vec<&str> = C.tasks.uses.iter().map(|u| u.name.as_str()).collect();
    assert_eq!(names, ["hoist", "tractor", "combine", "office_machines", "office_computing", "moving_line", "automatic_machine", "lorry"]);
    assert!(P.tasks.tending);
}

/// The matter world (docs/worlds/matter.md): today's goods, sectors and methods as
/// matter writes them, laid over the game's by name, with a kind of task for every
/// method. Read and played as content (no run): the world's files are the
/// compile's, and this fails any change that stops them being laid.
#[test]
fn the_matter_world_is_read_whole() {
    let P = world_params("matter");
    let C = played(&P).unwrap();
    let game = played(&test_params()).unwrap();
    assert_eq!(C.good_name, game.good_name, "the world re-keys today's goods by name");
    assert_eq!(C.method_name, game.method_name, "the world re-keys today's methods by name");
    assert_eq!(C.sector_name, game.sector_name, "the world re-keys today's sectors by name");
    assert_eq!((C.good_name.len(), C.method_name.len(), C.NS), (30, 51, 7));
    // one output each
    for m in 0..C.method_name.len() {
        assert_eq!(C.method_outputs[m].len(), 1, "{} has more than one output", C.method_name[m]);
    }
    for s in 0..C.NS {
        assert_eq!(C.sector_outputs[s].len(), 1, "{} has more than one output", C.sector_name[s]);
    }
    // a kind for every method: none is left with no classes
    for m in 0..C.method_name.len() {
        let total: f64 = C.tasks.method[m].iter().sum();
        assert!((total - 1.0).abs() < 1e-9, "{} has no kind of task", C.method_name[m]);
    }
    // the world changes the cards: the bloomery is matter's, not today's
    let b = C.method_name.iter().position(|n| n == "bloomery").unwrap();
    assert!(C.m_labor[b] != game.m_labor[b], "the bloomery's labour is today's");
}

// ---------------------------------------------------------------- step 4, stage 1

/// Step 4's first stage (`tree.causes`, docs/rules/causes.md), laid on the
/// game's content: no idea and no machine for tasks has a floor year, every
/// machine waits on an idea and on no thresholds of its own, the canal is an
/// idea, and the years abroad are history's. With the switch off none of it is
/// laid.
#[test]
fn under_causes_the_floors_go_and_every_machine_waits_on_an_idea() {
    let mut P = test_params();
    let off = played(&P).unwrap();
    assert!(!off.causes);
    assert!(off.tech_after.iter().any(|&y| y > 0), "the floors are laid while the switch is off");
    assert!(!off.tech_name.iter().any(|n| n == "canal" || n == "tractor"));
    assert_eq!(&off.abroad, abroad::table());
    assert!(off.tasks.uses.iter().any(|u| u.idea.is_none() && !u.discover.is_empty()));
    P.tree.causes = true;
    let on = played(&P).unwrap();
    assert!(on.causes);
    assert!(on.tech_after.iter().all(|&y| y == 0), "a floor is laid under the switch");
    // the methods are as they were, and the switch's ideas come after every other
    assert_eq!(on.method_name, off.method_name);
    assert_eq!(&on.tech_name[..off.NT], &off.tech_name[..]);
    for n in ["canal", "hoist", "electric_drive", "tractor", "cutter", "combine", "office_machines", "office_computing", "models"] {
        assert!(on.tech_name[off.NT..].iter().any(|x| x == n), "{n} is not an idea of the switch");
    }
    // the same machines, each on an idea and nothing else
    let names = |C: &Content| C.tasks.uses.iter().map(|u| u.name.clone()).collect::<Vec<_>>();
    assert_eq!(names(&on), names(&off));
    for u in &on.tasks.uses {
        assert_eq!(u.found_after, 0, "{}", u.name);
        assert!(u.discover.is_empty(), "{}", u.name);
        let t = u.idea.unwrap_or_else(|| panic!("{} waits on no idea", u.name));
        // where it had thresholds of its own, its idea has them now, a head where they were
        let was = off.tasks.uses.iter().find(|v| v.name == u.name).unwrap();
        for &(g, x) in &was.discover {
            assert_eq!(on.tech_disc[(t, g)], x, "{}: {}", u.name, on.good_name[g]);
        }
        if !was.discover.is_empty() {
            assert_eq!(on.tech_per_head[t], was.discover_per_head, "{}", u.name);
        }
    }
    // abroad is history's, with no line for a machine apart from its idea
    assert_eq!(&on.abroad, abroad::history());
    assert!(on.abroad.uses.is_empty());
}

/// History's table of years abroad has a year for every idea the game's content
/// can find under the switch, each line with its source.
#[test]
fn history_has_a_sourced_year_for_every_idea() {
    let mut P = test_params();
    P.tree.causes = true;
    let C = played(&P).unwrap();
    for t in (0..C.NT).filter(|&t| !C.tech_known[t]) {
        assert!(abroad::history().idea.contains_key(&C.tech_name[t]), "{} has no year in history's table", C.tech_name[t]);
    }
    for line in abroad::HISTORY_TOML.lines().filter(|l| l.contains(" = ") && !l.starts_with('#')) {
        let (_, after) = line.split_once(" = ").unwrap();
        let (year, source) = after.split_once("  # ").unwrap_or_else(|| panic!("no source on {line:?}"));
        let year: i64 = year.trim().parse().unwrap();
        assert!((1600..=2050).contains(&year), "{line}");
        assert!(source.len() > 20, "a source too short to settle {line:?}");
    }
}

/// Both worlds are written in step 4's form, and read the same with the
/// switch off and on.
#[test]
fn the_worlds_read_the_same_with_causes_off_and_on() {
    for world in ["steampunk", "still", "matter"] {
        let mut P = world_params(world);
        let off = played(&P).unwrap();
        P.tree.causes = true;
        let on = played(&P).unwrap();
        // the same machines; the steam world's on the same ideas (the still world
        // reads the game's machines, which take ideas under the switch, and it
        // finds none of them: no draw finds anything there, and its tasks are off;
        // the matter world copies the game's machines as they stand, so it too
        // has the same machines but not the same ideas: eight of them take an
        // idea only under the switch, as the game's do)
        let names = |C: &Content| C.tasks.uses.iter().map(|u| (u.name.clone(), if world != "steampunk" { None } else { u.idea.map(|t| C.tech_name[t].clone()) })).collect::<Vec<_>>();
        assert_eq!(names(&on), names(&off), "{world}");
    }
    // the steam world's machines each name their idea, so they do in either form
    let C = played(&world_params("steampunk")).unwrap();
    for u in &C.tasks.uses {
        assert!(u.idea.is_some() && u.discover.is_empty() && u.found_after == 0, "{} is not in step 4's form", u.name);
    }
    // and its own ideas have no floor (the game's tree keeps its own while the switch is off)
    for n in ["motor_vehicle", "moving_line", "automatic_machine", "steam_hoist", "traction_engine", "steam_harvester", "difference_engine", "analytical_engine"] {
        let t = C.tech_name.iter().position(|x| x == n).unwrap();
        assert_eq!(C.tech_after[t], 0, "the steam world's {n} has a floor year");
    }
    // and the still world takes nothing from the sea, on either start
    let mut S = test_params();
    landfall::landfall(&mut S);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let S = S.load_over(&root.join("data/worlds/still/params.toml")).unwrap();
    assert!(!S.abroad.ideas);
}
