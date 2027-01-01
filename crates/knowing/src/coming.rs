//! How an idea is had for the first time (design page 13).
//!
//! It waits for its year. After that it is luck, a little more of it where people study, and a good deal
//! less for every idea that it builds on and nobody knows yet, and for goods it works with that nobody uses
//! ([`UNFOUNDED`]): the same rule by which it is understood when one town tells another. **Nothing is locked.** There is one draw a month for
//! each idea, on a day of its own, so no year brings them all at once. And what one town has found another may find by
//! itself, without anybody having come from there.
//!
//! Until 30 December 2026 all of it had to be there, and an idea came once. On new land with four thousand settlers, where cast iron was never made, the coke furnace came in 1897 and the
//! pumping engine in 1879, and eleven ideas waited for a current that nobody raised.

use crate::{Knowing, given::*, seen::ROUND, skill, skill::Heard};
use base::*;
use board::{Look, Tray};

/// What an idea is still waiting for.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Waits { Held, Never, Year(i32), Idea(IdeaId), Goods(Vec<GoodId>) }

/// The first year in which an idea can be had. None for one that is guessed to come after today, where
/// nothing is to come of such guesses. A year that the player has written himself stands as it is.
pub(crate) fn year_of(k: &Knowing, look: &Look, id: IdeaId) -> Option<i32> {
    let (own, written) = (k.ideas[id].year, look.facts.ideas[id].year);
    if own == written { comes_in(look.givens, own) } else { Some(own + late(look.givens)) }
}

fn late(givens: &Givens) -> i32 { givens.get(&CALENDAR_LATE).round() as i32 }

/// The same by the facts alone.
pub(crate) fn comes_in(givens: &Givens, year: i32) -> Option<i32> {
    let today = givens.get(&TODAY).round() as i32;
    if year <= today { return Some(year + late(givens)); }
    let pace = givens.get(&AFTER_TODAY);
    (pace > 0.0).then(|| today + ((year - today) as f64 / pace).ceil().min(10_000.0) as i32 + late(givens))
}

pub(crate) fn waits_for(k: &Knowing, look: &Look, id: IdeaId) -> Vec<Waits> {
    let idea = &look.facts.ideas[id];
    let mut out = Vec::new();
    if k.ideas[id].held { out.push(Waits::Held); }
    match year_of(k, look, id) {
        None => out.push(Waits::Never),
        Some(year) if look.day.year() < year => out.push(Waits::Year(year)),
        Some(_) => {}
    }
    out.extend(idea.after.iter().filter(|a| k.ideas[**a].towns == 0).map(|a| Waits::Idea(*a)));
    // One good of each list. A list that is empty asks for goods this world does not have
    // written down, and nobody waits for those.
    out.extend(idea.in_use.iter().filter(|l| !l.is_empty() && !l.iter().any(|g| k.seen.in_use(look, *g))).map(|l| Waits::Goods(l.clone())));
    out
}

/// How many times as often ideas come where so many of a thousand people study. By the root: the second
/// laboratory finds much of what the first did.
pub(crate) fn by_study(g: &Givens, of_a_thousand: f64) -> f64 { maths::sqrt(1.0 + of_a_thousand / g.get(&STUDY_DOUBLES).max(1e-9) * 3.0) }

/// How often in a year an idea for which nothing is missing comes to so many people, of whom so many in a thousand study. A large country finds more than
/// a small one, but a small one does not find less than what the calendar says: its settlers read the same books and write to the same cousins.
pub(crate) fn a_year(g: &Givens, people: f64, of_a_thousand: f64) -> f64 { g.get(&COMES) * maths::sqrt(people / g.get(&TINKERERS).max(1.0)).max(1.0) * by_study(g, of_a_thousand) }

/// How much rarer an idea is that lacks so many of those it builds on and of the goods it works with.
pub(crate) fn rarer(g: &Givens, missing: usize) -> f64 { maths::pow(g.get(&UNFOUNDED), missing as f64) }

/// How much rarer it is for what is missing. None as long as its day has not come.
pub(crate) fn odds(k: &Knowing, look: &Look, id: IdeaId) -> Option<f64> {
    let waits = waits_for(k, look, id);
    if waits.iter().any(|w| matches!(w, Waits::Held | Waits::Never | Waits::Year(_))) { return None; }
    Some(rarer(look.givens, waits.len()))
}

/// How often in a year an idea for which nothing is missing comes to this region. What makes ideas come sooner (a laboratory) does so for as many people as live
/// in the towns that have it.
pub(crate) fn how_often(k: &Knowing, look: &Look, branch: &str) -> f64 {
    let (mut people, mut sooner) = (0.0, 0.0);
    for (id, t) in look.board.towns_alive() {
        let here = t.everybody() as f64;
        people += here;
        sooner += here * look.board.effects.times(Some(id), "idea.pace", Some(branch));
    }
    if people <= 0.0 { return 0.0; }
    a_year(look.givens, people, k.seen.study_in_all() / people * 1000.0) * sooner / people
}

pub(crate) fn today(k: &mut Knowing, look: &Look, tray: &mut Tray) {
    for (id, idea) in look.facts.ideas.iter() {
        if !look.turn(idea.key, ROUND, "an idea may come") || k.ideas[id].towns > 0 && look.board.towns_alive().all(|(t, _)| k.skill(t, id) > 0.0) { continue; }
        let Some(odds) = odds(k, look, id) else { continue };
        let likely = 1.0 - maths::exp(-how_often(k, look, &idea.branch) * odds * ROUND as f64 / rate::YEAR);
        let luck = look.luck(idea.key, "an idea comes");
        if !luck.happens(likely) { continue; }
        let Some((town, because)) = where_to(k, look, id, luck.nth(1)) else { continue };
        skill::learn(k, look, tray, town, id, Heard { from: None, because: Some(because), by_hand: false });
    }
}

/// The town it comes to, of those that do not know it, and why there: mostly the one that makes most of what the idea
/// works with, and more likely one where people study.
fn where_to(k: &Knowing, look: &Look, id: IdeaId, luck: Chance) -> Option<(TownId, Said)> {
    let idea = &look.facts.ideas[id];
    let towns: Vec<TownId> = look.board.towns_alive().map(|(t, _)| t).filter(|t| t.index() < k.known.rows() && k.skill(*t, id) <= 0.0).collect();
    let people: f64 = towns.iter().map(|t| look.board.towns[*t].everybody() as f64).sum::<f64>().max(1.0);
    let study = k.seen.study_in_all().max(1e-9);
    let lists: Vec<&Vec<GoodId>> = idea.in_use.iter().filter(|l| !l.is_empty()).collect();
    // Of each list, the good this town has the largest part of.
    let best = |t: TownId, l: &[GoodId]| {
        l.iter().map(|g| (k.seen.share(t, *g), *g)).max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)))
    };
    let weigh = |t: &TownId| {
        let of_people = look.board.towns[*t].everybody() as f64 / people;
        let makes = if lists.is_empty() {
            of_people
        } else {
            // A tenth goes by people, so that a precursor on its last shelf still has a town.
            lists.iter().filter_map(|l| best(*t, l)).map(|b| b.0).sum::<f64>() / lists.len() as f64 * 0.9 + of_people * 0.1
        };
        let unheard = idea.after.iter().filter(|a| k.skill(*t, **a) <= 0.0).count();
        let at_study = 1.0 + look.given(&STUDY_DRAWS) * k.seen.study(*t) / study;
        let w = makes * at_study * rarer(look.givens, unheard);
        // By the square, so that the town with most of it stands well before the next.
        w * w
    };
    let weights: Vec<f64> = towns.iter().map(weigh).collect();
    let t = towns[luck.pick(&weights)?];
    let most = lists.iter().filter_map(|l| best(t, l)).max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
    let because = match most {
        Some((share, good)) if share >= k.seen.study(t) / study && share > 0.0 => {
            Said::new("knowing.because.makes").with(Arg::Town(t)).with(Arg::Good(good)).with(Arg::Number(share, Unit::Share))
        }
        _ if k.seen.study(t) > 0.0 => Said::new("knowing.because.study").with(Arg::Town(t)).with(Arg::Number(k.seen.study(t), Unit::Count)),
        _ => Said::new("knowing.because.people").with(Arg::Town(t)),
    };
    Some((t, because))
}
