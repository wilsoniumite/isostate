//! What ideas change that is no way of making something, posted for whoever asks by name.
//!
//! An effect holds in the towns that know the idea, as far as they can do it. Once nine in
//! ten of the region live where it is known it is common knowledge, and is posted once for
//! everybody. What sets something is posted so only when the region as a whole can do it as well
//! as a town has to: until then the first towns, which have done it for years, keep it on their own pages.

use crate::{Knowing, seen::ROUND};
use base::*;
use board::{Board, Change, Look, Night};
use facts::{Effect, Idea};
use serde::{Deserialize, Serialize};

type Line = (String, Option<String>, Change);

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Posted {
    common: Table<IdeaId, bool>,
    region: Vec<Line>,
    region_new: Day,
    towns: Table<TownId, Vec<Line>>,
    towns_new: Table<TownId, Day>,
}

/// Common from this share of the people on, and no longer from below that. Two numbers so
/// that it does not go to and fro. They are bookkeeping: they move an effect from one page
/// to the other.
const COMMON_FROM: f64 = 0.9;
const COMMON_TO: f64 = 0.8;

/// Laws are posted by `state` on the same page, under names that begin so.
const OF_LAWS: &str = "law.";

/// The effects of one idea at some skill, in the hands of that share of all who go by it. A multiplier
/// works as far as people can do it and as many as do; a setting holds once half of that is there ([`SETS_FROM`]).
fn lines(look: &Look, idea: &Idea, skill: f64, used: f64, out: &mut Vec<Line>) {
    for e in &idea.effects {
        let skill = works(look, idea, e, skill, used);
        if skill <= 0.0 { continue; }
        if let Some(times) = e.times {
            out.push((e.what.clone(), e.of.clone(), Change::Times(1.0 + (times - 1.0) * skill)));
        }
        if let Some(to) = e.to.filter(|_| skill >= SETS_FROM) {
            out.push((e.what.clone(), e.of.clone(), Change::To(to)));
        }
    }
}

const SETS_FROM: f64 = 0.5;

/// How far an effect works at some skill, in the hands of that share of all. Of what comes in a good it is for whoever buys it to have it or not. In steps of a
/// fiftieth, so that the page is not written anew for every grain of skill.
fn works(look: &Look, idea: &Idea, e: &Effect, skill: f64, used: f64) -> f64 { ((if cost::comes_in_a_good(look.facts, idea, e) { skill } else { skill * used }) * 50.0).round() / 50.0 }

impl Posted {
    pub fn grow(&mut self, towns: usize, ideas: usize, day: Day) {
        self.common.grow_to(ideas, false);
        self.towns.grow_to(towns, Vec::new());
        self.towns_new.grow_to(towns, day);
    }

    pub fn post(&self, night: &Night, board: &mut Board) {
        let page = &mut board.effects;
        let mine = page.region.iter().filter(|l| !l.0.starts_with(OF_LAWS)).count();
        if self.region_new >= night.day - 1i32 || mine != self.region.len() {
            page.region.retain(|l| l.0.starts_with(OF_LAWS));
            page.region.extend(self.region.iter().cloned());
            // Even: two settings of one name stay in the order of the ideas.
            page.region.sort_by(|a, b| a.0.cmp(&b.0));
        }
        page.towns.grow_to(self.towns.len(), Vec::new());
        for (t, lines) in self.towns.iter() {
            let here = &mut page.towns[t];
            if self.towns_new[t] >= night.day - 1i32 || here.iter().filter(|l| !l.0.starts_with(OF_LAWS)).count() != lines.len() {
                here.retain(|l| l.0.starts_with(OF_LAWS));
                here.extend(lines.iter().cloned());
                here.sort_by(|a, b| a.0.cmp(&b.0));
            }
        }
    }
}

/// One town's page, on its day.
pub(crate) fn town(k: &mut Knowing, look: &Look, t: TownId) {
    if t.index() >= k.said.towns.len() { return; }
    let mut out = Vec::new();
    for (id, idea) in look.facts.ideas.iter() {
        if idea.effects.is_empty() || k.said.common[id] { continue; }
        let skill = k.skill(t, id) as f64;
        if skill > 0.0 { lines(look, idea, skill, crate::using::share(k, look, t, id), &mut out); }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    if out != k.said.towns[t] {
        k.said.towns[t] = out;
        k.said.towns_new[t] = look.day;
    }
}

/// The region's page, once a month. `now` asks for it at once, on the first day.
pub(crate) fn region(k: &mut Knowing, look: &Look, now: bool) {
    if !now && !look.turn(key_of("common knowledge"), ROUND, "is looked over") { return; }
    // On the first day there are no towns on the board yet: then each counts as one.
    let weights: Vec<(TownId, f64)> = (0..k.known.rows())
        .map(TownId::new)
        .filter_map(|t| match look.board.towns.get(t) {
            Some(l) if l.gone.is_none() => Some((t, l.everybody() as f64)),
            Some(_) => None,
            None => Some((t, 1.0)),
        })
        .collect();
    let people: f64 = weights.iter().map(|w| w.1).sum();
    if people <= 0.0 { return; }
    let mut out = Vec::new();
    let mut moved = false;
    for (id, idea) in look.facts.ideas.iter() {
        if idea.effects.is_empty() { continue; }
        let (mut know, mut can, mut do_it) = (0.0, 0.0, 0.0);
        for (t, w) in &weights {
            let s = k.skill(*t, id) as f64;
            if s > 0.0 {
                know += w;
                can += w * s;
                do_it += w * s * crate::using::share(k, look, *t, id);
            }
        }
        let share = know / people;
        let known = if k.said.common[id] { share >= COMMON_TO } else { share >= COMMON_FROM };
        // Nobody forgets how to bore since the last villages have heard of it.
        let common = known && idea.effects.iter().all(|e| e.to.is_none() || works(look, idea, e, can / know, do_it / can) >= SETS_FROM);
        moved |= common != k.said.common[id];
        k.said.common[id] = common;
        if common { lines(look, idea, can / know, do_it / can, &mut out); }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    if out != k.said.region {
        k.said.region = out;
        k.said.region_new = look.day;
    }
    // What has gone from one page to the other must not stand on both, not for a day.
    if moved {
        for t in (0..k.said.towns.len()).map(TownId::new).collect::<Vec<_>>() { town(k, look, t); }
    }
}
