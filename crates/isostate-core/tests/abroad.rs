//! Ideas by sea (`docs/rules/abroad.md`): every port has
//! abroad for one more neighbour, which knows each idea from the year
//! `data/abroad.toml` gives. Off under both sets of rules; on with the landfall
//! start.
#![allow(non_snake_case)]

use isostate_core::*;

/// The game's content as a run is played on it: the tree's overlay laid on.
fn content() -> Content {
    tree::content(&test_params(), test_content()).unwrap()
}

#[test]
fn a_plural_name_takes_a_plural_verb_in_the_news() {
    // "Offices comes by sea to Sandport" was told in an experimental game of
    // 1888. The verb agrees with the content's `plural` mark, never with a
    // final s: glass, gasworks and the air-blown converter are one thing each.
    let C = content();
    let at = |name: &str| C.tech_name.iter().position(|n| n == name).unwrap_or_else(|| panic!("no idea {name}"));
    for many in ["offices", "railway", "masons", "antibiotics"] {
        assert_eq!(C.agree(at(many), "comes", "come"), "come", "{} takes a plural verb", C.tech_label[at(many)]);
    }
    for one in ["gasworks", "brickworks", "sheet_glass", "bessemer", "glasshouse", "farm_machinery"] {
        assert_eq!(C.agree(at(one), "comes", "come"), "comes", "{} takes a singular verb", C.tech_label[at(one)]);
    }
    // a use of the tasks rule has its own mark, since its label is its name
    let uses: Vec<(&str, bool)> = C.tasks.uses.iter().map(|u| (u.name.as_str(), u.plural)).collect();
    assert!(uses.contains(&("office_machines", true)) && uses.contains(&("models", true)) && uses.contains(&("combine", false)), "{uses:?}");
}

#[test]
fn abroad_knows_an_idea_as_a_town_that_found_it_alone() {
    // nothing before its year, a quarter in it, then the logistic of a town with
    // nobody to learn from (dk = diffusion_rate (1 - k) k), to nearly all of it
    let P = test_params();
    assert_eq!(abroad::know(&P, 1800, 1799), 0.0);
    assert!((abroad::know(&P, 1800, 1800) - 0.25).abs() < 1e-12);
    let mut was = 0.25;
    for y in 1801..1840 {
        let k = abroad::know(&P, 1800, y);
        assert!(k > was && k < 1.0);
        was = k;
    }
    assert!(was > 0.999);
    // the step of the logistic is the rule's own step, to within a hundredth
    let (k0, k1) = (abroad::know(&P, 1800, 1803), abroad::know(&P, 1800, 1804));
    assert!((k1 - k0 - P.diffusion_rate * (1.0 - k0) * k0).abs() < 0.01);
}

#[test]
fn a_sea_of_no_weight_spreads_ideas_as_the_island_alone() {
    // with abroad weighing nothing at every town and knowing nothing, the spreading
    // is the island's own, to the bit (seed 7 under the game's rules, played to 1760)
    let mut P = test_params();
    P.seed = 7;
    P.end_year = Some(1760);
    let mut sim = sim::start(&P, test_content());
    while sim.year <= sim.end_year {
        sim::run_year(&mut sim).unwrap();
    }
    let C = sim.content.clone();
    let mut a = sim.st.clone();
    let mut b = sim.st.clone();
    tech::diffusion(&mut a, &C, &P);
    let sea = abroad::Sea { weight: vec![0.0; b.T_max], know: vec![0.0; C.NT] };
    tech::diffusion_with(&mut b, &C, &P, Some(&sea));
    assert_eq!(a.know.data, b.know.data);
}
