//! How people judge (design page 23). Tools that lie ready for everybody who decides: a family with
//! corn, a mill with coal and a bank with coin in its till ask the same questions, and work the
//! answers out in the same way.
//!
//! Knows: what a person carries, a temper drawn once for life ([`Temper`]) and a few fading figures of
//! what he has been through ([`Lived`]); and one sum for each question that many ask alike.
//! Does not know: who is asking, places, prices, the board. It cannot look anything up. Whoever asks
//! hands in what he carries and what he has seen or heard, so nobody judges by what he cannot know.
//! Promises: holds nothing. The same memories in the same place give the same answer. An answer is no
//! decision: whoever asked weighs it against others.
//!
//! `cost` says what a thing costs, and has no memory. This says what somebody of this temper and with
//! these memories would do about it, and has none either. It stands under `board`, because the line of
//! a family there carries its temper, and because `cost` itself asks here how likely a loss is.
//!
//! | The question | Asked by |
//! |---|---|
//! | How likely am I to lose this? [`expects_to_lose`], [`Lived::loses`] | banks (`till`), neighbours who lend (`lends`), buyers of shares (`stakes`), founders (`works::found`), whoever sells on trust (`cost::trust`), whoever believes a bill (`building::unforeseen`) |
//! | What do I ask for a year without my coin? [`asks`] | whoever lends, joins or founds |
//! | What would those give who go without? [`would_pay`] | founders, benches, merchants |
//!
//! # When something belongs here
//!
//! At least two kinds of people ask it. It never asks who is asking: where it needs a line for banks
//! alone, the bank goes its own way, with the reason written beside it. No tool of tools: when one
//! judgement needs another's answer it asks for it like anybody else.
//!
//! # What is to come
//!
//! * How much of a thing to keep, and with it what one has run short of: another row of [`Lived`].
//! * What others have lost ([`Risked::and`]): it is mixed in before anybody asks, by whoever knows who
//!   hears whom (page 22). The sum stays as it is.
//! * A trade that somebody has learnt belongs to what a person carries too, beside the temper.

mod lost;
mod temper;

pub use lost::{Lived, ON, On, Risked, asks, expects_to_lose};
pub use temper::Temper;

use base::*;

base::givens! { pub GIVENS:
    /// How far people differ in what they carry for life: how patient and how bold they are, and what they go by when they
    /// reckon with a price.
    UNLIKE = 0.3, "spread by ratio", Chosen, "Stella, 22 Dec 2026: patience differs from person to person; how much is a guess: two in three within a third of the middle";
    /// How far what somebody hopes for lies from what his sums say of a thing that is not there yet.
    HOPES_DIFFER = 0.15, "spread by ratio", Chosen, "a guess: two in three within a seventh of the sum. That it does not wear off is found in life: owners of 1,000 small firms in Utah thought that the next month would bring 5 in 100 more than it did, and still 4 where the firm was seven years old or more (Yang, Gaulin and Seegert 2022, preliminary, p. 2)";
    /// How long somebody goes by what he has lost. Afterwards a third of it is left.
    REMEMBERS = 10.0, "years", Chosen, "a guess: long enough to have seen a bad year; and Stella, 24 Dec 2026: 'low in the past, like, I don't know, 10 years'";
}

/// What those would give who go without a thing: pounds for a measure, and the part of them that would
/// take it at that. Everybody who thinks of making it asks here, at a bench or for a works.
///
/// Their offers run from `most`, what a tenth of them would give (`WareLine::turned_away`), down to
/// `was`, what it has cost or would cost to make, at which all of them would buy (`WareLine::was`).
/// Whoever thinks of making it reckons with the middle of that. Where one of the two is not known only
/// a tenth is sure to buy.
pub fn would_pay(most: Option<f64>, was: Option<f64>) -> Option<(f64, f64)> {
    const SURE: f64 = market::IN_EARNEST;
    match (most, was) {
        (Some(most), Some(was)) if was < most => Some((maths::sqrt(was * most), (SURE + 1.0) / 2.0)),
        (most, was) => most.or(was).map(|p| (p, SURE)),
    }
}
