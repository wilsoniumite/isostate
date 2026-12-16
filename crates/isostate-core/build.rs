//! The core's build script: the key of what makes a planet (src/globeland/maker.rs
//! says what it is taken from and why), handed to the code as
//! `ISOSTATE_PLANET_MAKER`, with the compiler's version it was taken with as
//! `ISOSTATE_PLANET_RUSTC` and how many files and which crates were hashed.
//! Cargo runs it again whenever a hashed file changes.

#[path = "src/globeland/maker.rs"]
#[allow(dead_code)]
mod maker;

use std::path::PathBuf;

fn main() {
    let here = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo names the crate's folder"));
    let root = here.join("../..");
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let version = std::process::Command::new(&rustc).arg("-V").output().expect("rustc -V runs");
    let rustc_line = String::from_utf8_lossy(&version.stdout).lines().next().unwrap_or("").trim().to_string();
    assert!(rustc_line.starts_with("rustc "), "rustc -V said {rustc_line:?}");
    let m = maker::maker(&root, &rustc_line).unwrap_or_else(|e| panic!("the planet's key: {e}"));
    println!("cargo:rustc-env=ISOSTATE_PLANET_MAKER={}", m.key);
    println!("cargo:rustc-env=ISOSTATE_PLANET_RUSTC={}", m.rustc);
    // what was hashed, for `isostate-core planet-key` to say
    println!("cargo:rustc-env=ISOSTATE_PLANET_FILES={}", m.files.len());
    let crates: Vec<String> = m.crates.iter().map(|c| c.split_whitespace().take(2).collect::<Vec<_>>().join(" ")).collect();
    println!("cargo:rustc-env=ISOSTATE_PLANET_CRATES={}", crates.join(", "));
    // the folder, so that a file added to it is seen too
    println!("cargo:rerun-if-changed={}", root.join(maker::GLOBE).join("src").display());
    for f in &m.files {
        println!("cargo:rerun-if-changed={}", root.join(f).display());
    }
    println!("cargo:rerun-if-changed={}", root.join("Cargo.lock").display());
    println!("cargo:rerun-if-changed=src/globeland/maker.rs");
    println!("cargo:rerun-if-changed=build.rs");
}
