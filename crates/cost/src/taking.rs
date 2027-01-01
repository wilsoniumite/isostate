//! How fast a new way is taken up by those who know of it (design page 13).
//!
//! Between knowing and using stands taking up. In every count that has been made the share of
//! users draws a long S: slow while there is hardly anybody to copy, then quick, then slow again.
//! How steep it is follows from what there is to be gained: Mansfield found it for twelve machines
//! in large American firms, and it is used here for its shape. How steep it was in the usual case
//! is read from some fifteen counts between 1712 and 1970 (`comparison/reading/ideas.md`).
//!
//! `cost` has no memory. It says how likely somebody is to think of it, and those who
//! decide (works, farms, hands at home) ask on their own day of the year and remember the answer.

use crate::given::*;
use base::*;
use board::Look;

/// What somebody would have of a new way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gain {
    /// How many times over it pays for itself: what it leaves in a year, for each pound that has to
    /// be laid by in that year for its price and for waiting. At 1 it is no better than what is there.
    pub pays: f64,
    /// What has to be put down at once as a share of everything the buyer owns: one machine, where
    /// they can be had one by one, and the whole of a furnace.
    pub weighs: f64,
}

impl Gain {
    /// From what one measure costs by the old way and by the new one, and how much of the new cost is
    /// for things that have to be bought first. Changing over costs something too, beside the
    /// price: hands that have to learn, stuff that is spoiled, days on which all stands still.
    pub fn of(givens: &Givens, old: f64, new: f64, laid_out: f64, weighs: f64) -> Gain {
        let laid_out = laid_out.max(0.0) + givens.get(&CHANGING_OVER) * new.max(0.0);
        Gain { pays: if laid_out > 0.0 { (1.0 + (old - new) / laid_out).max(0.0) } else { 0.0 }, weighs }
    }
}

/// How steep the S is, a year: from a tenth of the users to nine tenths takes 4.4 years divided by
/// this. Nought where it does not pay. It goes by how fast word gets about in the town (`Board::word`):
/// by letters, papers and whatever else people hear one another with. `branch` is that of the idea: schools
/// carry some kinds of it further than others.
pub fn pace(look: &Look, town: Option<TownId>, branch: &str, gain: Gain) -> f64 { pace_with(look.givens, news(look, town, branch), gain) }

fn news(look: &Look, town: Option<TownId>, branch: &str) -> f64 { look.board.word(town) * look.board.effects.times(town, "idea.spread", Some(branch)) }

/// The same by the rule alone, for whoever has no board: `news` is how much faster word gets about
/// than in 1750.
pub fn pace_with(givens: &Givens, news: f64, gain: Gain) -> f64 {
    if gain.pays < 1.0 { return 0.0; }
    // Mansfield's machines paid for themselves up to about three times over, and nobody has shown that
    // people hurry any more for thirty times. They mostly do not believe it.
    let pays = gain.pays.min(givens.get(&PAYS_WELL));
    let shape = givens.get(&GAIN_HURRIES) * pays - givens.get(&PRICE_SLOWS) * gain.weighs * 100.0 - givens.get(&HOLDS_BACK);
    let usual = givens.get(&TAKES_UP) * news / givens.get(&USUAL_SHAPE).max(1e-6);
    // What only just pays, or costs as much as its buyer owns, would by that line be taken up in
    // centuries. That has not been counted anywhere, so the line ends where the counts end.
    (usual * shape).clamp(givens.get(&SLOWEST), givens.get(&QUICKEST))
}

/// The same where nobody can say what there is to gain: a cure, a way of keeping books.
pub fn usual_pace(look: &Look, town: Option<TownId>, branch: &str) -> f64 { look.given(&TAKES_UP) * news(look, town, branch) }

/// Has somebody who is not bound to any old plant given an idea a thought by now, of those that his
/// town knows? He has had all the years since the first there had it. `who` is his luck for life:
/// whoever has once thought of it does not forget.
pub fn has_thought_of(look: &Look, town: TownId, idea: IdeaId, who: Chance) -> bool {
    let k = &look.board.known[(town, idea)];
    let i = &look.facts.ideas[idea];
    // Whether it pays him he reckons himself. This is only about how much there is to talk of.
    let pace = k.pays.map_or_else(|| usual_pace(look, Some(town), &i.branch), |p| pace(look, Some(town), &i.branch, Gain { pays: p.max(1.0) as f64, weighs: 0.0 }));
    who.why("has heard of it").who(i.key).happens(takes_to_it(look.givens, pace, k.seen as f64, look.day.years_since(k.since)))
}

/// Does an idea change what the land and the beasts give, beside bringing any new thing? Then it is
/// for whoever farms to take it up.
pub fn changes_land(idea: &facts::Idea) -> bool { idea.effects.iter().any(|e| ["crop.", "herd.", "soil.", "wood."].iter().any(|of| e.what.starts_with(of))) }

/// Does an effect come in something that has to be bought, as a cure does? Then it holds for those who
/// have had that, home by home (`people`), and not by how many have heard of it.
/// How much people like a thing is no such effect, though it names the thing.
pub fn comes_in_a_good(facts: &facts::Catalogue, idea: &facts::Idea, effect: &facts::Effect) -> bool { !changes_land(idea) && effect.what != LIKED && effect.of.as_ref().is_some_and(|of| facts.good(of).is_some()) }

/// The effect that says how much people like a good beside others that serve the same want.
pub const LIKED: &str = "good.liked";
/// The effect that says that somebody here knows how a family is planned. How many do it each group
/// of people says for itself (`people::couples`): it goes from couple to couple where people have more
/// children than they want, and at no pace of its own.
pub const PLANNED: &str = "births.planned";
/// Do homes say themselves how many of them go by all that an idea changes?
pub fn homes_say(facts: &facts::Catalogue, idea: &facts::Idea) -> bool { idea.effects.iter().all(|e| e.what == PLANNED || comes_in_a_good(facts, idea, e)) }

/// How steep the S was for what was new before the game began. On the land it was as flat as any
/// that was counted: turnips and clover took from 1700 to 1836 to get about in Norfolk, which had
/// them first in England.
pub fn first_pace(look: &Look, idea: &facts::Idea) -> f64 { if changes_land(idea) { look.given(&SLOWEST) } else { usual_pace(look, None, &idea.branch) } }

/// How likely somebody takes to a way within some years, where a share of all who could use it does
/// (`seen`). A few come to it by themselves, from a paper or a fair.
pub fn takes_to_it(givens: &Givens, pace: f64, seen: f64, years: f64) -> f64 { 1.0 - maths::exp(-pace * (seen.clamp(0.0, 1.0) + givens.get(&BY_THEMSELVES)) * years.max(0.0)) }

/// Which share of the users has it when it has been known for some years: the S itself, for what
/// was on its way already when the game begins.
pub fn share_after(givens: &Givens, pace: f64, years: f64) -> f64 {
    if pace <= 0.0 || years <= 0.0 { return 0.0; }
    let few = givens.get(&BY_THEMSELVES).max(1e-6);
    let grown = maths::exp((pace * (1.0 + few) * years).min(200.0));
    few * (grown - 1.0) / (1.0 + few * grown)
}

/// How many years ago the first in a town of the old country had an idea, if anybody there has yet:
/// some towns have it at once, and in some it is news fifty years later. All who begin on the first
/// day ask here and get the same answer: what stands on the board, once somebody has written that
/// (`knowing`, which knows more of it for a game that opens later).
pub fn had_for(look: &Look, idea: IdeaId, town: TownId) -> Option<f64> {
    let known = &look.board.known;
    if town.index() < known.rows() && idea.index() < known.columns() {
        let k = known[(town, idea)];
        return (k.skill > 0.0).then(|| look.day.years_since(k.since)).filter(|years| *years > 0.0);
    }
    let i = look.facts.ideas.get(idea)?;
    let luck = look.chance.who(i.key).why("when the first in a town had it").nth(town.0 as i64);
    // Nine tenths lie 1.28 spreads above the middle of a bell.
    let spread = (look.given(&HAD_BY_MOST) - look.given(&HAD_BY_HALF)) / 1.28;
    let waits = (look.given(&HAD_BY_HALF) + spread * luck.bell()).max(0.0);
    let years = (look.day.year() - i.year) as f64 - waits;
    (years > 0.0).then_some(years)
}

/// The same for a thing that takes some ideas together: nobody began on it before a town had the last of them, whichever that was. A binder waits for cheap
/// steel however long reapers have been known.
pub fn all_had_for(look: &Look, ideas: &[IdeaId], town: TownId) -> Option<f64> { ideas.iter().map(|i| had_for(look, *i, town)).reduce(|a, b| Some(a?.min(b?))).flatten() }

/// How much sooner or later an idea comes to a town for what it would bring there. Sellers and
/// copiers go first where the gain is. Where that cannot be said it travels as fast as talk does.
pub fn draws(givens: &Givens, pays: Option<f64>) -> f64 {
    let Some(pays) = pays else { return 1.0 };
    if pays < 1.0 { return 0.0; }
    let far = ((pays - 1.0) / (givens.get(&PAYS_WELL) - 1.0).max(1e-6)).min(1.0);
    maths::lerp(givens.get(&DRAWN_LEAST), givens.get(&DRAWN_MOST), far)
}

/// How many times over a machine would pay for itself in a town, in the hands of people who are
/// so good at it, where so many hours of the work that it takes are done in a year at one place.
/// Beside the way in which that work is done there now, which may be another machine. None where
/// it cannot be had, or does no work of that town's.
pub fn machine_pays(look: &Look, town: TownId, helper: usize, skill: f64, a_year: f64) -> Option<f64> {
    crate::town::with(look, town, |t| crate::hands::pays(&t.reckon(t.waiting), helper, skill, a_year, t.wheels()))
}

/// What makes a way new: of the ideas in it, the one that came last. Looms, motors and hard steel
/// are all in a loom that fills its own shuttle, and whoever has weaving sheds and motors has not
/// taken to it before he has that.
pub fn newest(facts: &facts::Catalogue, ideas: &[IdeaId]) -> Option<IdeaId> { ideas.iter().copied().max_by_key(|i| (facts.ideas[*i].year, *i)) }
