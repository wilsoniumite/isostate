//! How many go by what is known.
//!
//! Works, farms and hands at home post themselves what they go by. What is left are ideas that
//! nobody buys a machine for: a cure, a rotation, a savings bank. They get about among people as
//! everything does, slowly while few have seen it and then faster (`cost::pace`).
//!
//! From all of it comes what people have before their eyes: of the work in the town, and in those of which
//! they hear, that could be done by a thing, the share that is.

use crate::{Knowing, seen::ROUND};
use base::*;
use board::{LivesOn, Look, UseLine, Users, WhyNot};

/// Of those in a town who could go by an idea, the share that does, for what it changes beside ways
/// of making. Farmers say for themselves how much of their land lies in turnips.
pub(crate) fn share(k: &Knowing, look: &Look, t: TownId, id: IdeaId) -> f64 {
    let farms = look.board.uses_of(t, id).iter().find(|l| l.who == Users::Farms).filter(|l| l.could() > 0.0);
    farms.map_or_else(|| k.used[(t, id)] as f64, |l| l.does() / l.could())
}

/// A town's month.
pub(crate) fn month(k: &mut Knowing, look: &Look, t: TownId) {
    if t.index() >= k.known.rows() { return; }
    let years = ROUND as f64 / calendar::DAYS_IN_YEAR as f64;
    let people = look.board.towns[t].everybody() as f64;
    let mut lines = Vec::new();
    for (id, idea) in look.facts.ideas.iter() {
        if k.skill(t, id) <= 0.0 { continue; }
        let used = k.used[(t, id)] as f64;
        let pace = cost::usual_pace(look, Some(t), &idea.branch);
        let more = (1.0 - used) * cost::takes_to_it(look.givens, pace, used, years);
        k.used[(t, id)] = (used + more).min(1.0) as f32;
        // What farmers take up they say themselves, and so do homes of the cures they have had.
        if by_itself(idea) && !cost::changes_land(idea) && !cost::homes_say(look.facts, idea) && people > 0.0 {
            let mut line = UseLine::new(id, Users::All);
            line.enter(0, people, people, used, WhyNot::NotThought);
            lines.push(line);
        }
    }
    if k.lines[t].1 != lines { k.lines[t] = (look.day, lines); }
    before_their_eyes(k, look, t);
}

/// Is it nobody's trade: no way of making, no plant? Then only people at large can go by it.
fn by_itself(idea: &facts::Idea) -> bool { idea.opens_recipes.is_empty() && idea.opens_builds.is_empty() && !idea.effects.is_empty() }

/// Of all whom somebody here hears and who could go by an idea, the share that does. A farmer hears
/// of a drill from farmers and a master of an engine from masters, most of them at home (`hearing`).
fn before_their_eyes(k: &mut Knowing, look: &Look, t: TownId) {
    let ideas = k.known.columns();
    let (mut could, mut does) = (vec![0.0f64; ideas], vec![0.0f64; ideas]);
    let line = look.board.hearing.towns.get(t);
    let mut hear = |s: TownId, share: &dyn Fn(LivesOn) -> f64| {
        let people = look.board.towns.get(s).map_or(0.0, |l| l.everybody() as f64);
        if people <= 0.0 { return; }
        let of = [Users::Works, Users::Farms, Users::Homes, Users::All].map(|who| share(match who {
            Users::Works => LivesOn::Business,
            Users::Farms => LivesOn::Land,
            Users::Homes | Users::All => LivesOn::Shopwork,
        }) / people);
        for l in look.board.uses.get(s).into_iter().flatten().filter(|l| l.idea.index() < ideas) {
            could[l.idea.index()] += of[l.who as usize] * l.could();
            does[l.idea.index()] += of[l.who as usize] * l.does();
        }
    };
    hear(t, &|lives| line.map_or(1.0, |l| l.at_home(lives)));
    for e in line.into_iter().flat_map(|l| &l.from) { hear(e.town, &|lives| e.share[lives as usize] as f64); }
    let mut moved = false;
    for (n, k) in k.known.row_mut(t).iter_mut().enumerate() {
        let seen = if could[n] > 0.0 { (does[n] / could[n]) as f32 } else { 0.0 };
        // In steps, so that not every town's page is written anew every month.
        if (seen - k.seen).abs() > 0.002 || (seen == 0.0) != (k.seen == 0.0) {
            k.seen = seen;
            moved = true;
        }
    }
    if moved { k.fresh[t] = look.day; }
}
