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

// ---------------------------------------------------------------- step 4, stage 1
