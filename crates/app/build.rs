//! Puts every word the player reads into the program, as `matter` does with the facts, so
//! that the game needs no folder beside it. Writes a list of language, file and text, which
//! `src/carried.rs` takes in.

use std::path::PathBuf;
use std::{env, fs};

fn main() {
    let here = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("cargo says where the crate lies"));
    let root = here.ancestors().nth(2).expect("the crate lies in crates/ of the project").to_path_buf();
    let folder = root.join("words");
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed={}", folder.display());

    let mut list = String::from("[\n");
    for language in entries(&folder).into_iter().filter(|p| p.is_dir()) {
        println!("cargo::rerun-if-changed={}", language.display());
        for path in entries(&language).into_iter().filter(|p| p.extension().is_some_and(|e| e == "toml")) {
            println!("cargo::rerun-if-changed={}", path.display());
            let name = |p: &PathBuf| p.file_name().and_then(|n| n.to_str()).expect("words lie in files whose names can be written").to_string();
            let full = path.to_str().expect("the project lies under a name that can be written");
            list.push_str(&format!("    ({:?}, {:?}, include_str!({full:?})),\n", name(&language), name(&path)));
        }
    }
    list.push_str("]\n");

    let out = PathBuf::from(env::var_os("OUT_DIR").expect("cargo says where to write"));
    fs::write(out.join("words.rs"), list).expect("the list of words can be written");
}

/// What lies in a folder, by name, so that the list is the same on every machine.
fn entries(folder: &PathBuf) -> Vec<PathBuf> {
    let read = fs::read_dir(folder).unwrap_or_else(|e| panic!("{} cannot be read: {e}", folder.display()));
    let mut all: Vec<PathBuf> = read.map(|e| e.unwrap_or_else(|e| panic!("{} cannot be read: {e}", folder.display())).path()).collect();
    all.sort();
    all
}
