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

#[test]
fn the_worlds_machine_takes_the_place_of_the_old_one() {
    let dir = TempDir::new("reaper");
    let mut P = default_params();
    let game = played(&P).unwrap();
    let sector = game.sector_name.iter().position(|k| k == "farm").unwrap();
    let slot = |c: &Content| machines::column_named(c, sector, "farm machinery").unwrap();
    P.tree.world = dir.file("field.toml", REAP);
    let world = played(&P).unwrap();
    assert_eq!(slot(&world), slot(&game));
    assert_eq!(world.improvements.len(), game.improvements.len());
    let mut changed = 0;
    for (old, new) in game.improvements.iter().zip(&world.improvements) {
        if new.name == "farm machinery" {
            changed += 1;
            assert_eq!(new.lift_on(sector, &P, 8.0), Some(0.04));
            assert_eq!(new.known_by, old.known_by);
            assert_eq!(new.buys, [(world.good_index["machinery"], machines::Amount::Is(0.0003))]);
            assert_eq!(new.rides, machines::Rides::No);
        } else {
            assert_eq!(new, old);
        }
    }
    assert_eq!(changed, 1);
}

#[test]
fn the_worlds_machine_needs_knowledge_a_buyer_and_delivery() {
    // Change the one line in the file. The island supplies everything else.
    let dir = TempDir::new("reaper-market");
    let mut P = default_params();
    P.tree.world = dir.file("field.toml", REAP);
    P.machines.life_months = 2.0;
    let mut sim = sim::start(&P, default_content());
    let (st, C) = (&mut sim.st, &sim.content);
    let s = C.sector_name.iter().position(|k| k == "farm").unwrap();
    let t = st.town_active.iter().position(|&x| x).unwrap();
    let g = C.good_index["machinery"];
    let idea = C.improvements.iter().find(|u| u.name == "farm machinery").unwrap().known_by;
    let col = C.land_goods.iter().position(|&x| x == g).unwrap();
    let plan = |st: &State| {
        let (m, bill) = machines::sector_tfp(st, C, &P, s, t, &st.pexp, 1.0);
        (m, bill.units[col])
    };
    st.know.row_mut(t).fill(0.0);
    st.machine_stock.row_mut(t).fill(0.0);
    st.pexp[(t, C.sector_good[s])] = 1.0;
    st.pexp[(t, g)] = 1.0;
    assert_eq!(plan(st), (1.0, 0.0));
    st.know[(t, idea)] = 1.0;
    st.pexp[(t, g)] = 1000.0;
    assert_eq!(plan(st), (1.0, 0.0));
    st.pexp[(t, g)] = 1.0;
    assert!(plan(st).1 > 0.0);
    st.fill[(t, g)] = 0.0;
    machines::end_month(st, C, &P);
    assert_eq!(plan(st).0, 1.0);
    st.fill[(t, g)] = 0.5;
    machines::end_month(st, C, &P);
    // Half the order on a two-month life equips one quarter of the farms.
    assert!((plan(st).0 - 1.01).abs() < 1e-12);
}

#[test]
fn the_worlds_machine_orders_a_good_from_the_same_file() {
    let dir = TempDir::new("horse-gear");
    let mut P = default_params();
    P.tree.world = dir.file("gear.toml", r##"
[[meta.goods]]
name = "harness"
label = "Harness"
price = 2.0
weight = 0.01
unit_t = 0.01
color = "#443322"

[[improvement]]
name = "cart harness"
known_by = "farm_machinery"
lift = { forestry = 0.02 }
buys = { harness = 0.005 }
adds = true
"##);
    let world = played(&P).unwrap();
    let u = world.improvements.last().unwrap();
    assert_eq!(u.name, "cart harness");
    let g = world.good_index["harness"];
    assert_eq!(u.buys, [(g, machines::Amount::Is(0.005))]);
    assert!(world.land_goods.contains(&g));
}

#[test]
fn the_worlds_machine_cannot_vanish_or_overrun_the_table() {
    let dir = TempDir::new("bad-reaper");
    let mut P = default_params();
    for (text, what) in [
        (REAP.replace("farm_machinery", "unheard_of"), "unheard_of"),
        (REAP.replace("machinery =", "scythes ="), "scythes"),
        (REAP.replace("0.04", "nan"), "lift"),
        (REAP.replace("0.0003", "-0.1"), "buys"),
        (REAP.repeat(2), "farm machinery"),
        // The farm already uses three columns. Husbandry names no
        // sector in the game and takes no column until it does.
        (REAP.replace("farm machinery", "fourth") + &REAP.replace("farm machinery", "fifth"), "fifth"),
    ] {
        P.tree.world = dir.file("bad.toml", &text);
        let Err(e) = played(&P) else { panic!("invalid machine accepted: {text}") };
        assert!(e.contains(what), "{what}: {e}");
    }
}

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
    let game = played(&default_params()).unwrap();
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

/// The still world meets no act under either book: under the default its acts
/// wait past any run's end (`state.book_from`), and under history's, which
/// reads no year, its own empty book is read in place of history's, so there
/// is no line for either start and made roads are never kept by an act.
#[test]
fn the_still_world_meets_no_act_under_either_book() {
    use isostate_core::purse::{Book, history};
    for book in [Book::Default, Book::History] {
        let mut P = world_params("still");
        P.state.book = book;
        played(&P).unwrap();
        history::check(&P).unwrap();
        for landfall in [false, true] {
            P.start.landfall = landfall;
            assert!(history::lines(&P).is_empty(), "{book:?}, landfall {landfall}");
            assert_eq!(history::roads_from(&P), None);
        }
    }
    // and the file is the world's own, with nothing in it
    let P = world_params("still");
    assert!(P.state.book_file.ends_with("book.toml"));
    let t = history::table_for(&P).unwrap();
    assert!(t.settled.is_empty() && t.landfall.is_empty());
}

// ---------------------------------------------------------------- step 4, stage 1

/// Step 4's first stage (`tree.causes`, docs/rules/causes.md), laid on the
/// game's content: no idea and no machine for tasks has a floor year, every
/// machine waits on an idea and on no thresholds of its own, the canal is an
/// idea, and the years abroad are history's. With the switch off none of it is
/// laid.
#[test]
fn under_causes_the_floors_go_and_every_machine_waits_on_an_idea() {
    let mut P = default_params();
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
    let mut P = default_params();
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
    let mut S = default_params();
    landfall::landfall(&mut S);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let S = S.load_over(&root.join("data/worlds/still/params.toml")).unwrap();
    assert!(!S.abroad.ideas);
}
