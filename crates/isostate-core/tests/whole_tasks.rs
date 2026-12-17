//! Machines that take a whole task (`tasks.whole`, docs/rules/tasks.md,
//! "Whole tasks"; docs/designs/pit-machines.md, form A): born asleep.
//!
//! Off, nothing is read, so that the game's golden hashes (tests/golden_game.rs)
//! hold. The table carries the collieries' `theta` alone, read from the page;
//! every other place's is nothing. The form's arithmetic is held here on its
//! own numbers, and one short run says that the switch moves nothing before a
//! hauling machine is held. Every case is played under the game's rules.
#![allow(non_snake_case)]

use isostate_core::tasks::{whole_freed, whole_share, HAUL, JUDGE, K, TEND};
use isostate_core::*;

/// The collieries' `theta`, as data/tasks.toml writes it.
const PIT: [f64; K] = [0.0, 0.81, 0.0, 0.51, 0.0];

#[test]
fn only_the_collieries_have_a_theta() {
    for causes in [false, true] {
        for rungs in [false, true] {
            let mut P = test_params();
            P.tree.causes = causes;
            P.tasks.rungs = rungs && causes;
            let C = tree::content(&P, test_content()).unwrap();
            for (s, n) in C.sector_name.iter().enumerate() {
                let want = if n == "coalmine" { PIT } else { [0.0; K] };
                assert_eq!(C.tasks.whole_sector[s], want, "{n} (causes {causes}, rungs {rungs})");
            }
            assert_eq!(C.tasks.whole_carting, [0.0; K]);
            assert!(C.tasks.whole_method.iter().all(|t| *t == [0.0; K]), "no works has a theta");
        }
    }
}

#[test]
fn a_bad_theta_is_refused() {
    let C = test_content();
    let base = isostate_core::tasks::TASKS_TOML;
    for bad in ["[0.1, 0.81, 0.0, 0.51, 0.0]", "[0.0, 1.2, 0.0, 0.51, 0.0]", "[0.0, 0.81, 0.0, 0.51, 0.5]", "[0.0, -0.1, 0.0, 0.0, 0.0]"] {
        let text = base.replace("theta = [0.0, 0.81, 0.0, 0.51, 0.0]", &format!("theta = {bad}"));
        assert_ne!(text, base, "the collieries' line is where the test looks for it");
        let e = isostate_core::tasks::table_from(&C, &text).unwrap_err();
        assert!(e.contains("theta"), "{bad}: {e}");
    }
}

/// The form on the colliery's own line (0.72, 0.19, 0.03, 0.04, 0.02) with
/// hauling held 0.4 and nothing else: tend and judge shrink by their theta
/// times 0.4, and the hauling machines are charged a fifth again and more for
/// the hands they free.
#[test]
fn the_form_on_the_colliery_line() {
    let sh = [0.72, 0.19, 0.03, 0.04, 0.02];
    let h = 0.4;
    assert_eq!(whole_share(&sh, &PIT, HAUL, h), 0.72, "hauling goes one for one");
    assert!((whole_share(&sh, &PIT, TEND, h) - 0.19 * (1.0 - 0.81 * 0.4)).abs() < 1e-15);
    assert!((whole_share(&sh, &PIT, JUDGE, h) - 0.04 * (1.0 - 0.51 * 0.4)).abs() < 1e-15);
    for k in [2, 4] {
        assert_eq!(whole_share(&sh, &PIT, k, h), sh[k], "clerk and presence stay");
    }
    let r = whole_freed(&sh, &PIT);
    assert!((r - (0.81 * 0.19 + 0.51 * 0.04) / 0.72).abs() < 1e-15, "{r}");
    // the hands freed for each hand of hauling taken, times the hauling taken,
    // are the hands the shares lost
    let lost: f64 = (0..K).map(|k| sh[k] - whole_share(&sh, &PIT, k, h)).sum::<f64>() - 0.0;
    assert!((lost - r * 0.72 * h).abs() < 1e-15, "{lost} against {}", r * 0.72 * h);
    // nothing anywhere with no theta: each share to the bit
    for k in 0..K {
        assert_eq!(whole_share(&sh, &[0.0; K], k, h).to_bits(), sh[k].to_bits());
    }
    assert_eq!(whole_freed(&sh, &[0.0; K]), 0.0);
    assert_eq!(whole_freed(&[0.0, 0.5, 0.0, 0.5, 0.0], &PIT), 0.0, "no hauling, nothing freed");
}
