//! Other worlds (docs/worlds/README.md): a run may read its own table of years
//! abroad (`abroad.file`) and its own machines for tasks (`tasks.file`) in
//! place of those built in, as it may read its own tree (`tree.file`). These
//! tests read content only and play no run.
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
    let P = default_params();
    let C = tree::content(&P, default_content()).unwrap();
    assert_eq!(&C.abroad, abroad::table());
    let built_in = tasks::table_from(&C, tasks::TASKS_TOML).unwrap();
    assert_eq!(format!("{:?}", C.tasks), format!("{built_in:?}"));
}

#[test]
fn a_table_of_years_abroad_from_a_file_is_the_one_read() {
    let mut P = default_params();
    let C0 = tree::content(&P, default_content()).unwrap();
    let t = C0.tech_name.iter().position(|n| n == "railway").unwrap();
    assert_eq!(abroad::idea_year(&C0, t), abroad::table().idea.get("railway").copied());
    // the table built in, with the railway a century late
    let text = abroad::ABROAD_TOML.lines().map(|l| if l.starts_with("railway =") { "railway = 1925".to_string() } else { l.to_string() }).collect::<Vec<_>>().join("\n");
    let dir = TempDir::new("abroad");
    P.abroad.file = dir.file("abroad.toml", &text);
    let C = tree::content(&P, default_content()).unwrap();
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
    let mut P = default_params();
    let C0 = tree::content(&P, default_content()).unwrap();
    let hoist = C0.tasks.uses.iter().find(|u| u.name == "hoist").expect("the hoist").found_after;
    assert_eq!(hoist, 1901);
    // the file built in, read from a file, is the table built in
    let dir = TempDir::new("machines");
    P.tasks.file = dir.file("tasks-same.toml", tasks::TASKS_TOML);
    let same = tree::content(&P, default_content()).unwrap();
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
    let early = tree::content(&P, default_content()).unwrap();
    assert_eq!(early.tasks.uses.iter().find(|u| u.name == "hoist").unwrap().found_after, 1820);
    assert_eq!(early.tasks.uses.len(), C0.tasks.uses.len());
}

#[test]
fn a_file_that_is_not_there_is_refused_by_name() {
    let mut P = default_params();
    P.abroad.file = "no/such/abroad.toml".to_string();
    let e = tree::content(&P, default_content()).unwrap_err();
    assert!(e.contains("no/such/abroad.toml"), "{e}");
    let mut P = default_params();
    P.tasks.file = "no/such/tasks.toml".to_string();
    let e = tree::content(&P, default_content()).unwrap_err();
    assert!(e.contains("no/such/tasks.toml"), "{e}");
}

#[test]
fn the_files_left_empty_are_not_written_into_the_params() {
    // so that a run's params.json, and every hash taken of it, is as it was
    let P = default_params();
    let json = serde_json::to_value(&P).unwrap();
    assert!(json["abroad"].get("file").is_none());
    assert!(json["tasks"].get("file").is_none());
    assert!(json["tree"].get("leave_out").is_none());
    assert!(json["tree"].get("world").is_none());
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
    let mut P = default_params();
    P.tree.stage = 0;
    P.tree.leave_out = vec!["electricity".to_string()];
    let e = played(&P).unwrap_err();
    assert!(e.contains("tree.leave_out") && e.contains("tree.stage is 0"), "{e}");
    P.tree.leave_out.clear();
    P.tree.world = "worlds/w.toml".to_string();
    let e = played(&P).unwrap_err();
    assert!(e.contains("tree.world") && e.contains("tree.stage is 0"), "{e}");
    // and lay_world, asked to lay a world on stage 0, says the same
    let e = tree::lay_world(&default_content(), isostate_core::content::DEFAULT_CONTENT_TOML, 0, false, &["oil".to_string()], None).unwrap_err();
    assert!(e.contains("tree.leave_out"), "{e}");
    // with neither set, stage 0 is the content as given
    P.tree.world.clear();
    played(&P).unwrap();
}

#[test]
fn a_world_on_content_that_already_carries_the_tree_is_refused_by_name() {
    // the game's tree already laid: laying a world now would change nothing
    let mut P = default_params();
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

#[test]
fn machines_on_content_with_no_table_of_tasks_are_refused_by_name() {
    // a content read from a file alone (--content) has no table of tasks
    let alone = isostate_core::content::content_from_str(isostate_core::content::DEFAULT_CONTENT_TOML).unwrap();
    assert!(alone.tasks.is_empty());
    let mut P = default_params();
    tree::content(&P, alone.clone()).unwrap();
    let dir = TempDir::new("no-tasks");
    P.tasks.file = dir.file("tasks.toml", tasks::TASKS_TOML);
    let e = tree::content(&P, alone).unwrap_err();
    assert!(e.contains("tasks.file") && e.contains("no table of tasks"), "{e}");
    // the same file on the game's content is read
    played(&P).unwrap();
}

/// The game's content as a run under `P` is played on it.
fn played(P: &Params) -> Result<Content, String> {
    tree::content(P, default_content())
}

const POWER: [&str; 4] = ["electricity", "electricals", "oil", "fertiliser"];

#[test]
fn goods_left_out_take_their_works_and_whatever_names_them() {
    let mut P = default_params();
    let game = played(&P).unwrap();
    assert!(game.good_name.iter().any(|g| g == "electricity"));
    P.tree.leave_out = POWER.iter().map(|s| s.to_string()).collect();
    let C = played(&P).unwrap();
    for g in POWER {
        assert!(!C.good_name.iter().any(|n| n == g), "{g} is still a good");
    }
    // the works that make them go with them
    for m in ["electrical_works", "coal_power_station", "oil_from_coal", "nitrogen_works"] {
        assert!(!C.method_name.iter().any(|n| n == m), "{m} is still a method");
    }
    // and nothing else goes: the offices are kept, lit by what is left of their recipe
    assert!(C.method_name.iter().any(|n| n == "offices"));
    assert_eq!(C.method_name.len() + 4, game.method_name.len());
    // an idea found on electrical goods alone has nothing left to be found on
    let robot = C.tech_name.iter().position(|n| n == "industrial_robot").expect("the robot is still an idea");
    assert!(C.tech_disc.row(robot).iter().all(|&x| x == 0.0), "the robot's thresholds: {:?}", C.tech_disc.row(robot));
    // the machines that run on electricity or oil are not laid; the hoist is
    for u in ["electric_drive", "cutter", "tractor", "combine", "lorry"] {
        assert!(!C.tasks.uses.iter().any(|x| x.name == u), "{u} is still laid");
    }
    assert!(C.tasks.uses.iter().any(|x| x.name == "hoist"));
    // naming the works too changes nothing (the index of goods aside: a map
    // with no order of its own)
    let mut Q = P.clone();
    Q.tree.leave_out.extend(["coal_power_station".to_string(), "oil_from_coal".to_string()]);
    let (mut a, mut b) = (played(&Q).unwrap(), C.clone());
    a.good_index.clear();
    b.good_index.clear();
    assert_eq!(format!("{a:?}"), format!("{b:?}"));
}

#[test]
fn a_name_left_out_that_the_tree_does_not_have_is_refused() {
    let mut P = default_params();
    P.tree.leave_out = vec!["electricty".to_string()];
    let e = played(&P).unwrap_err();
    assert!(e.contains("electricty"), "{e}");
    // nor may the content's first stage be left out: the code needs it
    P.tree.leave_out = vec!["coal".to_string()];
    assert!(played(&P).is_err());
}

#[test]
fn a_world_file_changes_and_adds_by_name() {
    let world = r##"
[meta]
goods = [
  { name = "aether", label = "Aether", weight = 0.2, price = 12.0, color = "#b0e0ff" },
]

[[tech]]
name = "motor_vehicle"
label = "The steam wagon"
discover = { machinery = 900000.0, aether = 50.0 }

[[tech]]
name = "aether_engine"
label = "The aether engine"
discover = { aether = 1000.0 }
headline = "An aether engine at {town}"
story = "{who} lights a flask of aether at {town}."
"##;
    let mut P = default_params();
    let dir = TempDir::new("world");
    P.tree.world = dir.file("world.toml", world);
    let C = played(&P).unwrap();
    assert!(C.good_name.iter().any(|g| g == "aether"));
    let wagon = C.tech_name.iter().position(|n| n == "motor_vehicle").unwrap();
    assert_eq!(C.tech_label[wagon], "The steam wagon");
    // a table written replaces the tree's whole: no oil in the wagon's thresholds
    let oil = C.good_name.iter().position(|g| g == "oil").unwrap();
    assert_eq!(C.tech_disc.row(wagon)[oil], 0.0);
    assert!(C.tech_name.iter().any(|n| n == "aether_engine"));
    // the rest is the game's
    let game = played(&default_params()).unwrap();
    assert_eq!(C.method_name, game.method_name);
}

#[test]
fn a_world_may_lay_again_what_it_left_out_of_the_tree() {
    // electricity left out of the tree, and laid by the world with numbers of its own
    let world = r##"
[meta]
goods = [
  { name = "electricity", label = "Aetheric current", weight = 20.0, price = 3.0, color = "#c0a0ff", traded = false, stock_months = 0.0 },
]
"##;
    let mut P = default_params();
    P.tree.leave_out = vec!["electricity".to_string()];
    let dir = TempDir::new("lay-again");
    P.tree.world = dir.file("world-again.toml", world);
    let C = played(&P).unwrap();
    let e = C.good_name.iter().position(|g| g == "electricity").expect("laid again by the world");
    assert_eq!(C.good_label[e], "Aetheric current");
    // the station that made it stays out: the world did not lay it
    assert!(!C.method_name.iter().any(|n| n == "coal_power_station"));
}

/// The parameters of a world kept in `data/worlds/NAME/params.toml`, laid over
/// the game's, with its files' paths (from the repository's root, where a run
/// is begun) made whole for a test, which runs in the crate's folder.
fn world_params(name: &str) -> Params {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut P = default_params().load_over(&root.join(format!("data/worlds/{name}/params.toml"))).unwrap();
    let whole = |p: &mut String| {
        if !p.is_empty() {
            *p = root.join(&*p).to_string_lossy().into_owned();
        }
    };
    whole(&mut P.tree.file);
    whole(&mut P.tree.world);
    whole(&mut P.tasks.file);
    whole(&mut P.abroad.file);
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

#[test]
fn the_still_world_is_read_whole() {
    // every key of its params.toml is a parameter of the game (the reader refuses any other)
    let P = world_params("still");
    assert_eq!(P.discovery_rate, 0.0);
    assert_eq!(P.money.growth, 0.0);
    assert_eq!(P.urban_density_growth, 0.0);
    assert_eq!(P.towns.d_old_growth, 0.0);
    assert!(!P.tasks.enabled);
    assert!(P.state.book_from > 10_000 && P.city.from > 10_000 && P.highways.trunk_from > 10_000);
    played(&P).unwrap();
}
