//! The planet view's build script: the key of the code that makes a kept
//! globe (`src/globe.rs`, `Globe::of` and its file), handed to the code as
//! `ISOSTATE_GLOBE_VIEW_KEY`, so that a globe kept by other code is never read
//! (`globe::path`). The planet under it is named by the core's own key
//! (`globeland::planet_name`); this one is the view's part. It reads the file
//! as the core's key reads its files (the core's `globeland/maker.rs`).

#[path = "../isostate-core/src/globeland/maker.rs"]
#[allow(dead_code)]
mod maker;

fn main() {
    let text = std::fs::read_to_string("src/globe.rs").expect("src/globe.rs is there");
    let key = maker::fnv(maker::code(&text).as_bytes(), maker::fnv(b"isostate globe view 1\n", maker::FNV0));
    println!("cargo:rustc-env=ISOSTATE_GLOBE_VIEW_KEY={key:016x}");
    println!("cargo:rerun-if-changed=src/globe.rs");
    println!("cargo:rerun-if-changed=../isostate-core/src/globeland/maker.rs");
    println!("cargo:rerun-if-changed=build.rs");
}
