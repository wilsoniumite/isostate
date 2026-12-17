//! IDEAS-PLATE: the island's ideas as a timeline (`island_ideas.rs`, the
//! viewer's panel of the island's ideas; asked for as `inspect::Thing::Ideas`).
//!
//! - Every idea of the data the run plays has one row: each method and
//!   technique of the tree (those known in 1750 among them) and each use of
//!   the tasks rule, and nothing else.
//! - The years on the panel are the game's own finds: island 7 played to 1830
//!   with the thread's watch of the towns (`inspect::Learnt`) gives, row for
//!   row, the year and town of every find and the year every town came to know
//!   each idea that the atlas's third plate notes of the same island
//!   (`atlas_ideas::one_island`), which watches the run for itself.
//! - An idea held back is not found before its year: the railway, which island
//!   7 finds before 1880 untouched, is held back from 1800 until 1880 and is
//!   not found before it.
//! - A drop offers nothing that does nothing, and says why nothing can be done
//!   to a find.
//!
//! Played under the game's rules with six families, as `atlas ideas` plays
//! them. The second case leans on nothing of the island's history; the third
//! leans on when island 7 finds the railway untouched under today's rules
//! (it asserts it), and plays with `tasks.enabled` and `woods.enabled` as the
//! game's rules have them, since neither the railway nor its thresholds are
//! theirs.
#![allow(non_snake_case)]

use isostate_core::edits::{self, Dated, Edit, PinWhen};
use isostate_core::inspect::{Learnt, Thing, tell_with};
use isostate_core::island_ideas::{IslandIdeas, drop_choices};
use isostate_core::params::{Params, Rules};
use isostate_core::sim::Sim;

fn game(end: i64) -> (Params, isostate_core::content::Content) {
    let mut P = test_params();
    P.n_families = 6;
    P.seed = 7;
    P.end_year = Some(end);
    (P, test_content())
}

fn play(P: &Params, content: isostate_core::content::Content, list: &[Dated]) -> (Sim, Learnt) {
    let mut learnt = Learnt::default();
    let sim = edits::play_noting(P, content, list, |s, m| {
        if m.is_none() {
            learnt.year_end(s);
        }
    })
    .expect("the island plays");
    (sim, learnt)
}

/// The island as it stands in January of `until`, in a run to `end`, watched as the thread watches it.
fn to_january(end: i64, until: i64) -> (Sim, Learnt) {
    let (P, content) = game(end);
    let mut sim = isostate_core::sim::start(&P, content);
    sim.check_money = true;
    let mut learnt = Learnt::default();
    while sim.year < until {
        for month in 0..12 {
            isostate_core::sim::run_month(&mut sim, month).expect("a month plays");
        }
        isostate_core::sim::end_year(&mut sim);
        learnt.year_end(&sim);
    }
    (sim, learnt)
}

fn ideas(sim: &Sim, learnt: &Learnt) -> IslandIdeas {
    tell_with(sim, Thing::Ideas, Some(learnt)).expect("the island's ideas are told").timeline.expect("a timeline")
}

#[test]
fn a_drop_offers_nothing_that_does_nothing() {
    let (sim, learnt) = to_january(2050, 1800);
    let i = ideas(&sim, &learnt);
    // a find, and an idea known in 1750: nothing to drag, and the sentence says so
    let start = i.rows().find(|r| r.at_start).expect("ideas known in 1750");
    assert!(drop_choices(start, 1820, i.end).unwrap_err().contains("known before"));
    if let Some(f) = i.rows().find(|r| r.found.is_some() && !r.at_start && r.kind != "use") {
        assert!(drop_choices(f, 1820, i.end).unwrap_err().contains("cannot be unmade but by taking it back"));
    }
    // an idea of the tree not yet found: now is found now; a year ahead is found or held then
    let r = i.rows().find(|r| r.kind != "use" && r.found.is_none() && r.drag.is_ok()).expect("an idea not yet found that may be dragged");
    let now = drop_choices(r, i.now, i.end).unwrap();
    assert_eq!(now.len(), 1);
    assert!(matches!(&now[0].edit, Edit::Discover { tech, .. } if *tech == r.name), "{:?}", now[0]);
    let ahead = drop_choices(r, i.now + 5, i.end).unwrap();
    assert_eq!(ahead.len(), 2);
    // pinned already to that year: that chip is not offered again
    let mut pinned = r.clone();
    pinned.pin = Some((i.now + 5, PinWhen::In));
    let again = drop_choices(&pinned, i.now + 5, i.end).unwrap();
    assert_eq!(again.len(), 1);
    assert!(matches!(again[0].edit, Edit::Pin { when: PinWhen::NotBefore, .. }));
    // a use is found at a year's turn, so the soonest is the turn into next year; a hold must hold something back
    if let Some(u) = i.rows().find(|r| r.kind == "use" && r.found.is_none() && r.drag.is_ok()) {
        let soon = drop_choices(u, i.now, i.end).unwrap();
        assert_eq!(soon.len(), 1);
        assert_eq!(soon[0].edit, Edit::Pin { idea: u.name.clone(), year: i.now + 1, when: PinWhen::In });
        let next = drop_choices(u, i.now + 2, i.end).unwrap();
        assert_eq!(next.len(), 2);
    }
    // a drop past the run's end is a drop on its last year
    let last = drop_choices(r, i.end + 40, i.end).unwrap();
    assert!(last.iter().all(|o| matches!(o.edit, Edit::Pin { year, .. } if year == i.end)));
}

#[allow(unused_imports)]
use isostate_core::{test_content, test_params};
