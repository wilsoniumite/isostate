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
