//! The rungs of the machines for tasks (step 4, stage 3; docs/rules/tasks.md,
//! "Rungs"): born asleep behind `tasks.rungs`.
//!
//! Off, the game is main's: the switch is left out of params.json, the rungs'
//! ideas are not laid (so `tree.causes` alone lays what stage 1 laid), and the
//! golden hashes (tests/golden_game.rs) hold. On, a use's quality is kept town
//! by town, its ladder (`[[use]]`'s `rungs`, data/tasks.toml) summed on the
//! town's know of each rung's idea (`ladder::ceiling`), and no use's `pace` or
//! `cap` is read. Every case here is played under the game's rules with
//! `tree.causes` set by name, since the switch is refused without it.
#![allow(non_snake_case)]

use isostate_core::*;

/// The game's rules with `tree.causes` and `tasks.rungs` as given.
fn params(causes: bool, rungs: bool) -> Params {
    let mut P = test_params();
    P.tree.causes = causes;
    P.tasks.rungs = rungs;
    P
}

#[test]
fn the_switch_is_refused_without_the_rule_or_causes_and_with_the_freeze() {
    let refused = |P: Params, word: &str| {
        let e = P.check().unwrap_err();
        assert!(e.contains(word), "{e}");
    };
    let mut P = params(true, true);
    P.tasks.enabled = false;
    refused(P, "tasks.enabled");
    refused(params(false, true), "tree.causes");
    let mut P = params(true, true);
    P.tasks.freeze_from = Some(1960);
    refused(P, "freeze_from");
    let e = test_params().with_json_overrides(r#"{"tasks": {"rungs": true}}"#).unwrap_err();
    assert!(e.contains("tree.causes"), "{e}");
    // and taken otherwise, and written while on
    let P = test_params().with_json_overrides(r#"{"tree": {"causes": true}, "tasks": {"rungs": true}}"#).unwrap();
    assert!(P.tasks.rungs);
    assert!(serde_json::to_string(&P.tasks).unwrap().contains("\"rungs\":true"));
    // fixed as the run begins: its ideas are laid on the content then
    assert!(edits::fixed_at_start("tasks.rungs"));
}
