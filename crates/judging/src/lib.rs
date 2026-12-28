//! How people judge (design page 23). Tools that lie ready for everybody who decides: a family with
//! corn, a mill with coal and a bank with coin in its till ask the same questions, and work the
//! answers out in the same way.
//!
//! Knows: what a person carries, a temper drawn once for life ([`Temper`]) and a few fading figures of
//! what he has been through ([`Lived`]): what he lost, what came of what he began, and what he ran short of; and one sum for each
//! question that many ask alike.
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
//! | How likely am I to lose this? [`expects_to_lose`], [`Lived::loses`] | banks (`till`), neighbours who lend (`lends`), buyers of shares (`stakes`), founders (`works::found`), whoever sells on trust (`cost::trust`), whoever believes a bill (`building::unforeseen`), whoever keeps coin with a bank or would (`people::purse`, `banks::till`) |
//! | What do I ask for a year without my coin? [`asks`] | whoever lends, joins or founds |
//! | What would those give who go without? [`would_pay`] | founders, benches, merchants |
//! | How much of a thing do I keep, and how much coin? [`keeps`], [`keeps_at`], [`divides`] | families (`people::stores`), benches (`making`), works (`works::market_day`), what a farm holds back (`fields`), merchants (`trade::sack`) |
//! | How often will it run short? [`Lacks`], [`Lived::reckons`] | the same |
//! | What will it fetch next year, and in ten? [`Ahead`] | farmers who choose a crop, plant a wood or rear a colt (`fields::choose`), and all of the next line |
//! | What is a sack worth that is kept? [`Ahead::to_keep`] | farms (`fields::sell`), families with corn of their own (`people::own`), merchants (`trade::sack`) |
//! | How far can a founder's sum be believed? [`Heard::hopes`], [`Temper::hopes_of`] | whoever founds something or adds to it (`works::prospect`), and by what was told the made-up country of `iso-run together` |
//! | Do I go into this again, or does what I found last time still hold? [`Answered`] | promoters of lines, today and in the years before the first day (`building::promote`, `since`) |
//! | What part has he who joins a row of alike shops, and how many of them fail? [`parts_for`], [`how_many_fail`] | firms of small shops (`works::begin`, `ending`) |
//! | What do I believe of a thing that I have not lived through? [`Heard`] | all of these, by way of the board (`Board::first_short`, `Board::first_lost`, `Board::hopes`) |
//!
//! # When something belongs here
//!
//! At least two kinds of people ask it. It never asks who is asking: where it needs a line for banks
//! alone, the bank goes its own way, with the reason written beside it. No tool of tools: when one
//! judgement needs another's answer it asks for it like anybody else.
//!
//! # What is to come
//!
//! * A trade that somebody has learnt belongs to what a person carries too, beside the temper.

mod ahead;
mod alike;
mod answered;
mod hope;
mod keeps;
mod lost;
mod temper;
mod told;

pub use ahead::{Ahead, Lies, Store};
pub use alike::{how_many_fail, parts_for};
pub use answered::Answered;
pub use keeps::{Costs, Kept, Lacks, Need, Of, Short, divides, keeps, keeps_at};
pub use hope::Outcome;
pub use lost::{Lived, ON, On, Risked, asks, expects_to_lose};
pub use temper::Temper;
pub use told::{Heard, Tells, Told};

use base::*;

base::givens! { pub GIVENS:
    /// How far people differ in what they carry for life: how patient and how bold they are, and what they go by when they
    /// reckon with a price.
    UNLIKE = 0.3, "spread by ratio", Chosen, "Stella, 22 Dec 2026: patience differs from person to person; how much is a guess: two in three within a third of the middle";
    /// How far what somebody hopes for lies from what his sums say of a thing that is not there yet.
    HOPES_DIFFER = 0.15, "spread by ratio", Chosen, "a guess: two in three within a seventh of the sum. That it does not wear off is found in life: owners of 1,000 small firms in Utah thought that the next month would bring 5 in 100 more than it did, and still 4 where the firm was seven years old or more (Yang, Gaulin and Seegert 2022, preliminary, p. 2)";
    /// How long somebody goes by what he has lost. Afterwards a third of it is left.
    REMEMBERS = 10.0, "years", Chosen, "a guess: long enough to have seen a bad year; and Stella, 24 Dec 2026: 'low in the past, like, I don't know, 10 years'";
    /// What one has heard of shortages counts for as much as having had an eye on the thing for so long.
    HEARD_FOR = 10.0, "years", Chosen, "a guess: as long as anybody goes by what he lost. A few bad years of one's own then outweigh what the old people say";
    /// How often anything that is sold runs short, by what one hears who has not lived through it.
    SHORT_TIMES = 1.0, "times a year", Chosen, "a guess: a carter who does not come, a mill without water";
    /// For how long, on the mean.
    SHORT_WEEKS = 3.0, "weeks", Chosen, "a guess: the next cart, or the one after it";
    /// And what it costs meanwhile, beside the usual.
    SHORT_DEAR = 1.5, "ratio", Chosen, "a guess: what the last sack in town goes for";
    /// What a store of goods brings that has to be sold this week, beside what it usually costs; and so much of that is lent on it.
    IN_A_HURRY = 0.6, "share", Unchecked, "from memory: grain was lent on to about two thirds of its price, and a lender leaves room for what he would lose by selling the pledge in a hurry";
    /// How long a dear or a cheap time lasts: after so many years a third is left of what a price was over or under what it has
    /// always cost.
    SPELL = 2.0, "years", Unchecked, "from memory: the price of maize or wheat in one year goes with that of the year before by some three quarters to four fifths in the world of 1900 to 1987 (A. Deaton and G. Laroque 1992, table 1), and by less where every valley lives by its own harvest: 0.6 is taken";
    /// What somebody who brings corn to market expects of the day, beside what it went for last week.
    KEPT_WORTH = 0.8, "share", Chosen, "others have kept theirs for today too";
    /// How little people do without corn when it gets dearer: the share they buy less, beside
    /// the share it costs more.
    DO_WITHOUT = 0.4, "ratio", ReadBefore, "0.42 for rye in Saxony, 1789 to 1830, from real harvests, stores and prices (Uebele, Gruenebaum and Kopsidis 2013, table 4; comparison/reading/weather.md, point 6). Davenant 1699: a tenth less corn and it is three tenths dearer, half of it and it is some five times as dear";
    /// Whoever gets less than this part of what he needs has run short.
    ENOUGH = 0.75, "share", Chosen, "a guess: with a quarter less one makes do";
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
