//! Puts every file under `facts/` into the program, so that the game carries its facts
//! inside itself and needs no folder beside it. Writes a list of names and texts, sorted
//! by path, which `src/carried.rs` takes in.

use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() {
    let here = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("cargo says where the crate lies"));
    let root = here.ancestors().nth(2).expect("the crate lies in crates/ of the project").to_path_buf();
    let folder = root.join("facts");
    println!("cargo::rerun-if-changed=build.rs");
    // A folder named here is looked through for anything new, changed or gone.
    println!("cargo::rerun-if-changed={}", folder.display());

    let mut names = Vec::new();
    gather(&folder, "", &mut names);
    names.sort();

    let mut list = String::from("[\n");
    for name in &names {
        let path = folder.join(name);
        println!("cargo::rerun-if-changed={}", path.display());
        let path = path.to_str().expect("the project lies under a name that can be written");
        list.push_str(&format!("    ({name:?}, include_str!({path:?})),\n"));
    }
    list.push_str("]\n");

    let out = PathBuf::from(env::var_os("OUT_DIR").expect("cargo says where to write"));
    fs::write(out.join("facts.rs"), list).expect("the list of facts can be written");
}

fn gather(folder: &Path, under: &str, names: &mut Vec<String>) {
    let entries = fs::read_dir(folder).unwrap_or_else(|e| panic!("{} cannot be read: {e}", folder.display()));
    for entry in entries {
        let entry = entry.unwrap_or_else(|e| panic!("{} cannot be read: {e}", folder.display()));
        let own = entry.file_name().into_string().expect("facts have names that can be written");
        let name = if under.is_empty() { own } else { format!("{under}/{own}") };
        let path = entry.path();
        if path.is_dir() {
            gather(&path, &name, names);
        } else if name.ends_with(".toml") {
            names.push(name);
        }
    }
}
