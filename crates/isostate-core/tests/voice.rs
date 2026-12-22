//! Laws by voice (docs/rules/voice.md) in a played game: under everybody's
//! vote a step is made only once its support has held for the span, a law the
//! player set is never weighed, laws by the book leave the voice empty, and a
//! game saved with the voice's years half held opens as the same game.

use isostate_core::edits::Edit;
use isostate_core::save::{self, Game, Order};
use isostate_core::state_file;
use isostate_core::voice::{self, SPAN};
use serde_json::json;

fn edit(g: &mut Game, name: &str, value: serde_json::Value) {
    g.give(Order::ByHand { edit: Edit::Rule { name: name.into(), value } }).unwrap_or_else(|e| panic!("{name}: {e}"));
}

fn years(g: &mut Game, n: usize) {
    for _ in 0..n {
        g.year().unwrap();
        g.turn();
    }
}

/// A small game whose laws come by voice, everybody voting from its first January.
fn by_voice(vote: f64) -> Game {
    let mut g = Game::small(7, 0);
    edit(&mut g, "state.voice", json!(1.0));
    edit(&mut g, "state.vote", json!(vote));
    g
}

#[test]
fn a_step_is_made_only_after_its_support_has_held_for_the_span() {
    let mut g = by_voice(3.0);
    // the player holds the pension's share: it is never weighed
    edit(&mut g, "state.pension_share", json!(0.0));
    years(&mut g, 14);
    let v = &g.sim.st.voice;
    assert!(v.begun);
    assert!(!v.acts.is_empty(), "under everybody's vote nothing was carried in fourteen years");
    let start = g.sim.content.start_year;
    // the edits take force on the first January after them, so the first year weighed is
    // the start's: a step held from it is made at the close of its SPAN-th year
    for a in &v.acts {
        assert!(a.year >= start + SPAN as i64 - 1, "{a:?} came before its span");
        assert!(a.support > 0.0, "{a:?}");
        assert_ne!(a.law, "state.pension_share");
        assert_ne!(a.law, "state.vote", "the vote was held by the player");
    }
    // a law's steps come a span apart at least
    for w in v.acts.windows(2).filter(|w| w[0].law == w[1].law) {
        assert!(w[1].year - w[0].year >= SPAN as i64, "{w:?}");
    }
    // each answer the voice holds is in force: the rent's part in the parameters the month reads
    assert_eq!(g.sim.params.rent_part(), voice::answer(&g.sim.st, "rent_by_head"));
    assert_eq!(g.sim.st.purse.tax, voice::answer(&g.sim.st, "state.tax"));
    // and the news says who carried each
    let said: Vec<&str> = g.sim.events.iter().filter(|e| e.title.ends_with("by vote")).map(|e| e.text.as_str()).collect();
    assert_eq!(said.len(), v.acts.iter().filter(|a| a.year < g.last_year()).count(), "{said:?}");
}

#[test]
fn under_the_owners_alone_nothing_that_costs_them_is_carried() {
    let mut g = by_voice(0.0);
    years(&mut g, 10);
    for a in &g.sim.st.voice.acts {
        assert!(a.shares[1] > 0.0, "the owners carried a step that cost them: {a:?}");
    }
}

#[test]
fn by_the_book_the_voice_is_empty_and_the_rent_part_untouched() {
    let mut g = Game::small(7, 0);
    years(&mut g, 4);
    assert_eq!(g.sim.st.voice, Default::default());
    assert_eq!(g.sim.params.rent_voice, 0.0);
}

#[test]
fn a_game_saved_with_the_voices_years_half_held_opens_as_the_same_game() {
    let mut g = by_voice(3.0);
    years(&mut g, 6);
    for _ in 0..5 {
        g.month().unwrap();
    }
    assert!(g.sim.st.voice.held.iter().any(|h| h[0] + h[1] > 0) || !g.sim.st.voice.acts.is_empty());
    let dir = std::env::temp_dir().join(format!("isostate-voice-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("game.isosave");
    save::write_file(&path, &g, "voice", false, None, 0, &state_file::Packed::default()).unwrap();
    let (_, mut h, _) = save::open_file(&path).unwrap();
    assert_eq!(g.sim.st.voice, h.sim.st.voice);
    assert_eq!(g.sim.params, h.sim.params);
    years(&mut g, 5);
    years(&mut h, 5);
    assert_eq!(save::check(&g.sim), save::check(&h.sim));
    assert_eq!(g.sim.st.voice, h.sim.st.voice);
    let _ = std::fs::remove_dir_all(&dir);
}
