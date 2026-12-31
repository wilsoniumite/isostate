//! Engineers in a large works.
//!
//! A works gets a little ahead of its trade by what its own hands learn (`week::done`). Whoever pays
//! somebody who has studied it gets there sooner, and somewhat further: he tries things, measures and
//! writes down. Whether that pays is the works' own sum, made once a year: what a year's making would
//! cost less if it were as far ahead again as it can be by itself, against what an engineer is paid. A
//! large plant with a new way of making saves much with every step, and a mill that has done the same
//! for sixty years has nothing left to learn, so nobody keeps one there.
//!
//! What such people find belongs to everybody in the end. The town follows its best works
//! (`knowing::skill`), and all who study bring the next idea sooner (`knowing::seen`). No works counts
//! that in its sum.

use crate::given::*;
use crate::memory::*;
use crate::sums::*;
use base::*;
use board::Look;
use facts::Catalogue;

/// The trade that somebody studies for who works at such a plant: one that its recipe asks for already, a
/// chemist in an acid works, or an engineer.
fn learned(w: &Workplace, facts: &Catalogue) -> Option<TradeId> {
    let studied = |t: &TradeId| facts.trades[*t].study_years > 0.0;
    w.lines.iter().filter(|l| l.cold.is_none()).flat_map(|l| &facts.recipes[l.recipe].hours).map(|h| h.trade).find(studied).or_else(|| facts.trade("engineer").filter(studied))
}

/// How many hands an engineer's work reaches: with one to so many a works has half of all that study
/// can do for it.
fn reached(w: &Workplace, look: &Look) -> f64 {
    let hours: f64 = w.lines.iter().filter(|l| l.cold.is_none()).map(|l| l.runs * l.sum.hands.iter().map(|h| h.1).sum::<f64>()).sum();
    hours / DAYS / cost::day_hours(look, w.town).max(1e-9) / look.given(&HANDS_AN_ENGINEER)
}

/// The trade and the hours a day of those it would keep to study its own work, by its own sum. None where
/// that does not pay for one of them.
pub fn keeps(w: &Workplace, look: &Look) -> Option<(TradeId, f64)> {
    if w.small || !w.stands() { return None; }
    let trade = learned(w, look.facts)?;
    let but = crate::taking::does_without(look, w);
    let saves: f64 = w
        .lines
        .iter()
        .filter(|l| l.cold.is_none() && l.runs > 0.0)
        .filter_map(|l| {
            let year = l.runs * rate::WEEKS_IN_YEAR;
            let kw = w.river.map_or(0.0, |r| r.1 as f64);
            let at = |skill: f64| run_but(look, &but, w.town, l.recipe, l.size, year, Some(skill), l.fuel, w.mind.patience, kw, true, &l.engines(look), &[]).map(|s| s.whole);
            let skill = w.skill_of(l);
            let further = (skill + look.given(&AHEAD)).min(1.0);
            if further <= skill { return None; }
            Some((at(skill)? - at(further)?).max(0.0) * year)
        })
        .sum::<f64>()
        // It is some years until that has been learnt, and the pay begins today.
        * maths::discount(w.mind.patience, look.given(&LEARN_YEARS));
    let reached = reached(w, look);
    let pay = cost::wage(look, w.town, trade) * cost::year_hours(look, w.town).0;
    if saves <= 0.0 || reached <= 0.0 || pay <= 0.0 { return None; }
    // With `n` of them it has n / (n + reached) of the saving: the last one just pays for himself.
    let n = maths::sqrt(saves * reached / pay) - reached;
    (n >= 0.5).then(|| (trade, n * cost::day_hours(look, w.town)))
}

/// Hours a day that it has of them. A chemist in an acid works stands at the pans first: only what is left over
/// when the making has its hands goes into study.
pub fn has(w: &Workplace) -> f64 {
    let Some((trade, wants)) = w.studies else { return 0.0 };
    w.post(trade).map(|p| &w.posts[p]).map_or(0.0, |p| (p.have - (p.want - wants).max(0.0)).clamp(0.0, wants))
}

/// Of all that study can do for a works, the part that those do whom it has: nought to one.
pub fn does(w: &Workplace, look: &Look) -> f64 {
    let n = has(w) / cost::day_hours(look, w.town).max(1e-9);
    if n > 0.0 { n / (n + reached(w, look)) } else { 0.0 }
}
