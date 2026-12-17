//! The bridge as a test (docs/designs/units.md; docs/designs/matter-core.md at v0.6.0, M2):
//! matter's full-chain hours a unit beside the game's content, at the content's
//! units (`unit_t`), for 1750 and 1900. A report, not a gate: it prints the table
//! (run with `-- --nocapture` to read it) and fails only if a good of the content
//! has neither a mass a unit nor a reason for none.
//!
//!   cargo test --profile work -p isostate-matter --test core_bridge -- --nocapture

#[path = "../examples/core_bridge.rs"]
#[allow(dead_code)]
mod core_bridge;

#[test]
fn every_good_has_a_unit_and_the_bridge_prints_at_it() {
    let b = core_bridge::run(&[]);
    println!("{}", b.md);
    assert!(b.without_unit.is_empty(), "goods with no unit_t and no no_mass in data/content.toml: {}", b.without_unit.join(", "));
    // both dates were reckoned, each good a line
    assert!(b.md.contains("### 1750") && b.md.contains("### 1900"), "{}", b.md);
}
