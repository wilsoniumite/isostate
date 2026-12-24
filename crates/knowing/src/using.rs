//! How many go by what is known.
//!
//! Works, farms and hands at home post themselves what they go by. What is left are ideas that
//! nobody buys a machine for: a cure, a rotation, a savings bank. They get about among people as
//! everything does, slowly while few have seen it and then faster (`cost::pace`).
//!
//! From all of it comes what people have before their eyes: of the work in the town and a day's
//! travel round about that could be done by a thing, the share that is.

use crate::{Knowing, given::*, seen::ROUND};
use base::*;
use board::{Look, UseLine, Users, WhyNot};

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
        if by_itself(idea) && !cost::changes_land(idea) && !idea.effects.iter().all(|e| cost::comes_in_a_good(look.facts, idea, e)) && people > 0.0 {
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

fn before_their_eyes(k: &mut Knowing, look: &Look, t: TownId) {
    let ideas = k.known.columns();
    let (mut could, mut does) = (vec![0.0f64; ideas], vec![0.0f64; ideas]);
    let routes = look.board.routes.get(t);
    for (s, _) in look.board.towns_alive() {
        let near = if s == t {
            1.0
        } else {
            let hours = routes.and_then(|r| r.people.get(s)).and_then(|r| r.as_ref()).map(|r| r.hours as f64);
            hours.map_or(0.0, |h| maths::exp(-h / look.given(&VISIT_HOURS).max(1e-6)))
        };
        if near < 0.01 { continue; }
        for l in look.board.uses.get(s).into_iter().flatten().filter(|l| l.idea.index() < ideas) {
            could[l.idea.index()] += near * l.could();
            does[l.idea.index()] += near * l.does();
        }
    }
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
