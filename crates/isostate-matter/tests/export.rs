//! The export (src/export.rs): the files of `data/matter/` in the repository are what
//! `cargo run -p isostate-matter -- compile` writes, and what it writes is true by its own checks.

use isostate_matter::export;

#[test]
fn data_matter_is_what_the_export_writes() {
    let root = export::root();
    let e = export::export(&root).unwrap_or_else(|err| panic!("the export refuses: {err}"));
    assert_eq!(e.files.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), export::WRITTEN);
    let differ = export::differ(&root, &e.files);
    assert!(differ.is_empty(), "data/matter/ differs from what the export writes: {}. Run cargo run -p isostate-matter -- compile", differ.join(", "));
}

#[test]
fn the_export_is_the_same_twice() {
    let root = export::root();
    let a = export::export(&root).unwrap();
    let b = export::export(&root).unwrap();
    assert_eq!(a.files, b.files);
}

#[test]
fn names_come_from_matters_keys_not_its_rows() {
    let root = export::root();
    let e = export::export(&root).unwrap();
    let csv = &e.files.iter().find(|(n, _)| n == "markets.csv").unwrap().1;
    for line in csv.lines().skip(1) {
        let name = line.split(',').next().unwrap();
        assert!(!name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'), "{name}");
        // a row number would be the letter m and digits, as the first export wrote them
        assert!(!(name.starts_with('m') && name[1..].chars().all(|c| c.is_ascii_digit())), "{name}");
    }
}

/// No idea waits on itself: the export refuses a ring of `needs`, and what it wrote has none. (Until 19
/// December 2026 nine rings did, copper wire and the telegraph instrument among them: a works of old
/// know-how waiting for its first buyer, and that buyer waiting for it.)
#[test]
fn no_idea_waits_on_itself() {
    let ring: toml::Value = toml::from_str(
        "[[method]]\nname = \"make_wire\"\nneeds = [\"make_telegraph\"]\n\n[[method]]\nname = \"make_telegraph\"\nneeds = [\"make_magnet\", \"make_wire\"]\n\n[[method]]\nname = \"make_magnet\"\n",
    )
    .unwrap();
    let e = export::no_wait_in_a_ring(&ring).unwrap_err();
    assert!(e.contains("make_telegraph -> make_wire -> make_telegraph"), "{e}");
    let line: toml::Value = toml::from_str("[[method]]\nname = \"make_wire\"\n\n[[method]]\nname = \"make_telegraph\"\nneeds = [\"make_wire\"]\n").unwrap();
    assert!(export::no_wait_in_a_ring(&line).is_ok());
    let written = std::fs::read_to_string(export::root().join("data/matter/content.toml")).unwrap();
    export::no_wait_in_a_ring(&toml::from_str(&written).unwrap()).unwrap();
}

/// History's year (docs/designs/schedule.md): the world written holds one table, `[history]`, with a year for every
/// idea of the game not known in 1750, and history's own table's year wherever that has the idea; no idea of the
/// world waits on a count of goods, only on goods named (`uses`).
#[test]
fn every_idea_has_historys_year_and_no_count() {
    let root = export::root();
    let written: toml::Value = toml::from_str(&std::fs::read_to_string(root.join("data/matter/content.toml")).unwrap()).unwrap();
    let years: toml::Value = toml::from_str(&std::fs::read_to_string(root.join("crates/isostate-matter/data/abroad_history.toml")).unwrap()).unwrap();
    let history = written["history"].as_table().expect("a [history] table");
    // an entry laid later replaces an earlier one's table whole: the last `discover` written for a name is the one read
    let mut last: std::collections::BTreeMap<&str, (bool, usize)> = std::collections::BTreeMap::new();
    for t in ["method", "tech"].iter().flat_map(|k| written[*k].as_array().unwrap()) {
        let name = t["name"].as_str().unwrap();
        let idea = t.get("known").and_then(|k| k.as_bool()) == Some(false) || t.get("causes").is_some();
        let e = last.entry(name).or_insert((false, 0));
        e.0 |= idea;
        if let Some(d) = t.get("discover").and_then(|d| d.as_table()) {
            e.1 = d.len();
        }
        assert!(t.get("uses").is_none_or(|u| u.as_array().is_some_and(|u| u.iter().all(|g| g.is_str()))), "{name}: uses names goods");
    }
    let mut ideas = 0;
    for (name, &(idea, counts)) in &last {
        if !idea {
            continue;
        }
        ideas += 1;
        let y = history.get(*name).and_then(|y| y.as_integer()).unwrap_or_else(|| panic!("{name} has no year in [history]"));
        if let Some(h) = years["idea"].get(*name).and_then(|v| v.as_integer()) {
            assert_eq!(y, h, "{name}: history's table says {h}");
        }
        assert_eq!(counts, 0, "{name} waits on a count of goods");
    }
    assert!(ideas > 150, "{ideas} ideas");
}

/// What a household buys for a need is a thing it keeps and uses itself, never the plant of a service. A
/// thing every way of inventions.toml takes a millionth of or less a use (a letter 5e-9 of a sorting office,
/// a seat-km 1e-7 of a bus) serves a million uses and more: a works' plant. Households once bought sorting
/// offices for comfort (data/choices.toml, the comfort pick, 21 December 2026).
#[test]
fn a_comfort_pick_names_no_plant_of_a_service() {
    let root = export::root();
    let text = std::fs::read_to_string(root.join("crates/isostate-matter/data/choices.toml")).unwrap();
    let ch = export::read_choices(&text).unwrap();
    let file = isostate_matter::inventions::file();
    let mut plant = Vec::new();
    for p in ch.pick.iter().filter(|p| p.need != "works") {
        for k in &p.keys {
            let Some(inv) = k.strip_prefix("prod:inv:") else { continue };
            // the reckoning's unit is one sum (a laptop 3e-14 of one a sum), so its share says nothing of who owns the thing
            let uses: Vec<f64> = file
                .way
                .iter()
                .filter(|w| w.service != "reckoning")
                .flat_map(|w| w.ins.iter())
                .filter(|(i, _)| i.strip_prefix("inv:") == Some(inv))
                .map(|(_, q)| *q)
                .collect();
            if !uses.is_empty() && uses.iter().all(|&q| q <= 1e-6) {
                plant.push(format!("{} in the {} pick ({:e} a use at most)", k, p.need, uses.iter().cloned().fold(0.0, f64::max)));
            }
        }
    }
    assert!(plant.is_empty(), "a household's pick names a service's plant: {}", plant.join("; "));
}
