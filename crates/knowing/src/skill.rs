//! How well a town can do what it knows: it begins part of the way, grows with all that is
//! made, and fades where nobody does it any more.

use crate::{Knowing, given::*, seen::ROUND};
use base::*;
use board::{Call, Happening, Known, Look, Thing, Tray, What, WorksState};

/// Why somebody knows something from today.
pub(crate) struct Heard {
    pub from: Option<TownId>,
    pub because: Option<Said>,
    pub by_hand: bool,
}

/// Skill in an idea that a town had known for some years when the game began.
pub(crate) fn of_old(g: &Givens, years: f64) -> f64 {
    let young = g.get(&YOUNG_IN_1750);
    let age = years.max(0.0) / g.get(&OLD_AFTER).max(1.0);
    young + (1.0 - young) * age.min(1.0)
}

/// The best skill a town has in each craft.
pub(crate) fn crafts(k: &Knowing, look: &Look, t: TownId) -> Vec<f32> {
    let most = look.facts.ideas.rows().iter().map(|i| i.craft as usize + 1).max().unwrap_or(0);
    let mut best = vec![0.0f32; most];
    for (id, idea) in look.facts.ideas.iter() {
        let b = &mut best[idea.craft as usize];
        *b = b.max(k.skill(t, id));
    }
    best
}

/// From today a town can do it. Tells everybody, with the reason.
pub(crate) fn learn(k: &mut Knowing, look: &Look, tray: &mut Tray, t: TownId, idea: IdeaId, heard: Heard) {
    if t.index() >= k.known.rows() || idea.index() >= k.known.columns() || k.skill(t, idea) > 0.0 { return; }
    let of_craft = crafts(k, look, t)[look.facts.ideas[idea].craft as usize] as f64;
    let of_teacher = heard.from.map_or(0.0, |f| k.skill(f, idea) as f64);
    let skill = look.given(&BEGINS) + look.given(&FROM_CRAFT) * of_craft + look.given(&FROM_TEACHER) * of_teacher;
    // Three shares that a player can change; together no more than all there is to know.
    let skill = limit::hold("knowing.begins", skill, 0.0, 1.0);
    // What some towns had of old was never new here, whoever hears of it now.
    let first = k.ideas[idea].first.is_none() && k.ideas[idea].towns == 0;
    k.set(look.day, t, idea, Known { skill: skill as f32, since: look.day, from: heard.from, ..k.known[(t, idea)] });
    k.done[(t, idea)] = look.day;
    if first { k.ideas[idea].first = Some((look.day, t)); }
    tray.call(Call::Learnt { town: t, idea, from: heard.from });

    let what = if heard.by_hand { What::ByHand } else if first { What::IdeaFirst } else { What::IdeaSpread };
    let mut said = Said::new(match (first, heard.from) {
        (true, _) => "knowing.first",
        (_, Some(_)) => "knowing.learnt_from",
        _ => "knowing.learnt",
    });
    said = said.with(Arg::Idea(idea)).with(Arg::Town(t));
    if let (false, Some(f)) = (first, heard.from) { said = said.with(Arg::Town(f)); }
    let mut of = vec![Thing::Idea(idea), Thing::Town(t)];
    of.extend(heard.from.map(Thing::Town));
    let opens = look.facts.ideas[idea].opens_recipes.len() + look.facts.ideas[idea].opens_builds.len();
    tray.tell(Happening {
        day: look.day,
        what,
        of,
        at: look.board.towns.get(t).map(|l| l.middle),
        said,
        because: heard.because,
        // Something had for the first time is news, more so the more it opens.
        weight: if first { 1.0 + maths::ln(1.0 + opens as f64) as f32 } else { 0.3 },
    });
}

/// Nobody in the town can do it any more.
pub(crate) fn forget(k: &mut Knowing, look: &Look, tray: &mut Tray, t: TownId, idea: IdeaId, by_hand: bool) {
    if k.skill(t, idea) <= 0.0 { return; }
    k.set(look.day, t, idea, Known { skill: 0.0, from: None, ..k.known[(t, idea)] });
    k.used[(t, idea)] = 0.0;
    let nowhere = k.ideas[idea].towns == 0;
    tray.tell(Happening {
        day: look.day,
        what: if by_hand { What::ByHand } else { What::IdeaForgotten },
        of: vec![Thing::Idea(idea), Thing::Town(t)],
        at: look.board.towns.get(t).map(|l| l.middle),
        said: Said::new(if nowhere { "knowing.forgotten.everywhere" } else { "knowing.forgotten" }).with(Arg::Idea(idea)).with(Arg::Town(t)),
        because: (!by_hand).then(|| Said::new("knowing.because.unused")),
        weight: if nowhere { 1.5 } else { 0.3 },
    });
}

/// A thirtieth of all works each day: what a works does, its town learns by doing.
///
/// Works of one town differ. What is known in the town follows the better of them, by the hands that
/// work there: whoever begins goes to look at those and not at the bungler. So a trade gets better in
/// two ways. Each works learns, and gets a little ahead of the others, who come after; and those that
/// are badly run close (`works::year`).
pub(crate) fn practise(k: &mut Knowing, look: &Look, tray: &mut Tray) {
    let at = look.day.0.rem_euclid(ROUND) as usize;
    let years = ROUND as f64 / rate::YEAR;
    let hands_a_step = look.given(&LEARNT_BY_HANDS).max(1e-6);
    for w in look.board.works.rows().iter().skip(at).step_by(ROUND as usize) {
        if !matches!(w.state, WorksState::Running | WorksState::Slack) || w.town.index() >= k.known.rows() { continue; }
        let going = w.makes.iter().filter(|m| m.a_month.is_some()).count();
        if going == 0 { continue; }
        let closes = 1.0 - maths::exp(-(w.hands.max(0.0) as f64 * years / going as f64) / hands_a_step);
        for m in w.makes.iter().filter(|m| m.a_month.is_some()) {
            let Some(recipe) = look.facts.recipes.get(m.recipe) else { continue };
            let plant = recipe.plant.or(w.plant).and_then(|b| look.facts.builds.get(b));
            let of_plant: &[IdeaId] = match plant {
                Some(b) => &b.knows,
                None => &[],
            };
            for (n, idea) in recipe.knows.iter().chain(of_plant).enumerate() {
                // What both the recipe and its plant ask for counts once.
                if n >= recipe.knows.len() && recipe.knows.contains(idea) { continue; }
                let now = k.known[(w.town, *idea)];
                if now.skill <= 0.0 {
                    // A works does it, so it is known there. A player can have founded it.
                    let because = Some(Said::new("knowing.because.works").with(Arg::Recipe(m.recipe)));
                    learn(k, look, tray, w.town, *idea, Heard { from: None, because, by_hand: false });
                } else {
                    // A few are better than the recipe says, and no town is as a whole. Nobody forgets a
                    // trade by looking on while it is done badly.
                    let better = ((m.skill as f64).min(1.0) - now.skill as f64).max(0.0);
                    let skill = now.skill as f64 + better * closes;
                    k.set(look.day, w.town, *idea, Known { skill: skill as f32, ..now });
                    k.done[(w.town, *idea)] = look.day;
                }
            }
        }
    }
}

/// A town's month: what everybody has at hand is learnt with the years, and what nobody
/// does is slowly lost.
pub(crate) fn month(k: &mut Knowing, look: &Look, tray: &mut Tray, t: TownId) {
    if t.index() >= k.known.rows() { return; }
    let years = ROUND as f64 / rate::YEAR;
    let grows = 1.0 - maths::exp(-years / look.given(&LEARNT_BY_YEARS).max(1e-6));
    let fades = 1.0 - maths::exp(-years / look.given(&FADES).max(1e-6));
    let read = look.board.living.get(t).map_or(0.0, |l| l.schooled as f64).clamp(0.0, 1.0);
    let stays = look.given(&IN_BOOKS) * read;
    let lost = look.given(&LOST);
    for id in look.facts.ideas.ids() {
        let now = k.known[(t, id)];
        if now.skill <= 0.0 { continue; }
        let skill = now.skill as f64;
        let next = if at_hand(k, look, t, id) {
            k.done[(t, id)] = look.day;
            skill + (1.0 - skill) * grows
        } else if look.day - k.done[(t, id)] > calendar::DAYS_IN_YEAR && skill > stays {
            stays + (skill - stays) * (1.0 - fades)
        } else {
            continue;
        };
        if next < lost {
            forget(k, look, tray, t, id, false);
        } else if next != skill {
            k.set(look.day, t, id, Known { skill: next as f32, ..now });
        }
    }
}

/// What people do for themselves once they know how, and borers with their rods: nothing has to be bought for it.
const BY_THEMSELVES: [&str; 2] = ["deaths.", "find."];

/// Does somebody here do it, beside the works that say so themselves ([`practise`])? Everybody has about them what opens no recipe at all (a cure, a rotation),
/// and what goes into goods that cannot be had without it and are made or used here: a loom keeps its idea alive in the town that weaves on it. Of an idea that
/// helps to make a thing which is made without it as well, that says nothing; but what it changes beside ([`facts::Effect`]) is done by people all the same: they
/// wash their hands whether or not anybody makes medicines of tar. What it changes of a thing that is bought is done where that is had, a nurse's rules on a
/// ward. What comes by a machine that cannot be built without it is done where such a machine is, and nobody loads quicker for having heard of a fork lift.
fn at_hand(k: &Knowing, look: &Look, t: TownId, id: IdeaId) -> bool {
    let (facts, idea) = (look.facts, &look.facts.ideas[id]);
    if idea.opens_recipes.is_empty() { return true; }
    let here = |good: GoodId| k.seen.makes(t, good) > 0.0;
    let only_by_it = |good: &GoodId| facts.find.made_by[*good].iter().all(|o| facts.recipes[*o].knows.contains(&id));
    let mut things = idea.opens_recipes.iter().filter_map(|r| Some(facts.recipes[*r].makes.first()?.0)).filter(only_by_it).peekable();
    let by_people = things.peek().is_none();
    things.any(here)
        || idea.effects.iter().any(|e| match e.of.as_deref().and_then(|g| facts.good(g)) {
            Some(good) if cost::comes_in_a_good(facts, idea, e) => here(good),
            _ => by_people || BY_THEMSELVES.iter().any(|b| e.what.starts_with(b)),
        })
}
