//! A world's file that is not what it should be is an error naming the file, not a panic.

use isostate_matter::world::World;
use isostate_matter::Data;

#[test]
fn a_malformed_world_file_is_an_error() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    let bad = dir.join("try_load_malformed.toml");
    std::fs::write(&bad, "[[element]]\nsym = \"Mi\"\nname = \n").unwrap();
    let mut w = World::default();
    w.extras.push(bad.to_string_lossy().into_owned());
    let e = Data::try_load(w).err().expect("a malformed file should not load");
    assert!(e.contains("try_load_malformed.toml"), "{e}");

    let mut w = World::default();
    w.extras.push(dir.join("no_such_world_file.toml").to_string_lossy().into_owned());
    let e = Data::try_load(w).err().expect("a missing file should not load");
    assert!(e.contains("no_such_world_file.toml"), "{e}");

    assert!(Data::try_load(World::default()).is_ok());
}
