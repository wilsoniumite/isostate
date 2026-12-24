//! How an idea is had for the first time (design page 13).
//!
//! It waits for its year, for the ideas it builds on, and for goods that are in use. After
//! that it is luck, a little more of it where people study. There is one draw a month for
//! each idea, on a day of its own, so no year brings them all at once.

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

/// How many times as often ideas come for so many who study among so many people. By the root: the second
/// laboratory finds much of what the first did.
pub(crate) fn by_study(look: &Look, study: f64, people: f64) -> f64 {
    maths::sqrt(1.0 + study / people.max(1.0) * 1000.0 / look.given(&STUDY_DOUBLES).max(1e-9) * 3.0)
}

/// How often in a year an idea for which nothing is missing comes to this region.
pub(crate) fn how_often(k: &Knowing, look: &Look, branch: &str) -> f64 {
    let people: f64 = look.board.towns_alive().map(|(_, t)| t.everybody() as f64).sum();
    if people <= 0.0 { return 0.0; }
    look.given(&COMES)
        * maths::sqrt(people / look.given(&TINKERERS).max(1.0))
        * by_study(look, k.seen.study_in_all(), people)
        * look.board.effects.times(None, "idea.pace", Some(branch))
}

pub(crate) fn today(k: &mut Knowing, look: &Look, tray: &mut Tray) {
    for (id, idea) in look.facts.ideas.iter() {
        if k.ideas[id].towns > 0 || !look.turn(idea.key, ROUND, "an idea may come") { continue; }
        if !waits_for(k, look, id).is_empty() { continue; }
        let likely = 1.0 - maths::exp(-how_often(k, look, &idea.branch) * ROUND as f64 / calendar::DAYS_IN_YEAR as f64);
        let luck = look.luck(idea.key, "an idea comes");
        if !luck.happens(likely) { continue; }
        let Some((town, because)) = where_to(k, look, id, luck.nth(1)) else { continue };
        skill::learn(k, look, tray, town, id, Heard { from: None, because: Some(because), by_hand: false });
    }
}

/// The town it comes to, and why there: mostly the one that makes most of what the idea
/// works with, and more likely one where people study.
fn where_to(k: &Knowing, look: &Look, id: IdeaId, luck: Chance) -> Option<(TownId, Said)> {
    let idea = &look.facts.ideas[id];
    let towns: Vec<TownId> = look.board.towns_alive().map(|(t, _)| t).filter(|t| t.index() < k.known.rows()).collect();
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
        let w = makes * at_study * maths::pow(look.given(&UNFOUNDED), unheard as f64);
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
