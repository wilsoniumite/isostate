//! Joins what nature gives, what properties give and what is written by hand; folds away
//! the steps that never leave a yard; checks that what goes in comes out; and gives
//! everything its number.
//!
//! In between, a recipe is a [`draft::Draft`]: hours already given to trades, everything
//! else still by its written key.
//!
//! It is all gone through twice. The first time every step counts as a good, and costs in
//! hours are reckoned. They say which ways of a step are worth keeping when it is folded.

pub(crate) mod builds;
pub(crate) mod draft;
pub(crate) mod fold;
pub(crate) mod hands;
pub(crate) mod lodes;
pub(crate) mod number;
pub(crate) mod weigh;

use crate::inner::{Choice, Grown};
use crate::{Terms, burning, closing, lacking};
use base::calendar;
use draft::{Draft, HAND, NATURE, PROPERTY, asked};
use facts::{Catalogue, Here, load, raw};
use fold::Folder;
use hands::Hands;
use number::Making;
use std::collections::{BTreeMap, BTreeSet};
use weigh::Stuff;

/// An entry in every way in which it can be done: with all that it names, and without each
/// thing that it says it can do without (`instead` in the files). Beside each stands what its
/// name gets added, "+without_explosives".
pub(crate) fn told_out<T: Clone>(
    entry: &T,
    instead: impl Fn(&T) -> &BTreeMap<String, raw::Instead>,
    without: impl Fn(&T, &str) -> Option<T>,
) -> Vec<(T, String)> {
    let mut all = vec![(entry.clone(), String::new())];
    let mut left: Vec<&String> = instead(entry).keys().collect();
    // A thing that only stands in for another has its turn after that one.
    while let Some((n, spared)) = left.iter().enumerate().find_map(|(n, key)| {
        let spared: Vec<(T, String)> =
            all.iter().filter_map(|(one, name)| Some((without(one, key)?, format!("{name}+without_{key}")))).collect();
        (!spared.is_empty()).then_some((n, spared))
    }) {
        left.remove(n);
        all.extend(spared);
    }
    all
}

/// The facts as the rest of this crate reads them: whatever leads nowhere is gone, and a
/// recipe that can do without something stands there once with it and once without.
pub(crate) fn made_ready(facts: &raw::File) -> facts::Standing {
    let mut whole = facts.clone();
    lodes::without_powder(&mut whole);
    let mut ready = facts::standing(&whole);
    crate::makeup::add_old(&mut ready.file);
    // A fresh food keeps for as long as what it is made of says.
    for (key, days) in crate::keeping::days_of(&ready.file) {
        if let Some(good) = ready.file.good.iter_mut().find(|g| g.key == key) { good.half_spoiled_days = days; }
    }
    let written = std::mem::take(&mut ready.file.recipe);
    for recipe in &written {
        for (mut one, spared) in told_out(recipe, |r| &r.instead, raw::Recipe::without) {
            one.key.push_str(&spared);
            one.instead.clear();
            ready.file.recipe.push(one);
        }
    }
    ready
}

pub(crate) struct Joined {
    pub catalogue: Catalogue,
    /// Recipes in the catalogue from nature, from properties and by hand.
    pub levels: [usize; 3],
    pub unbalanced: Vec<(String, f64)>,
    pub notes: BTreeSet<(String, String)>,
}

pub(crate) fn join(file: &raw::File, here: &Here, hands: &Hands, nature: Grown, property: Grown) -> Joined {
    let mut notes: BTreeSet<(String, String)> = BTreeSet::new();
    let mut choices: BTreeMap<String, Vec<Choice>> = nature.choices;
    for (ask, more) in property.choices {
        choices.entry(ask).or_default().extend(more);
    }
    let sold: BTreeSet<&str> = file.good.iter().map(|g| g.key.as_str()).collect();

    let mut drafts = Vec::new();
    let (dug, stood_for) = lodes::spread(file, here);
    for digging in dug {
        let mut draft = Draft::of(&digging.recipe, digging.level, hands);
        draft.digs = Some(digging.ore);
        draft.lies = Some(digging.lies);
        draft.waste_t += digging.spoil_t;
        if let Some(year) = digging.hand_hours {
            // As often as its hands get round to it, with somebody at the windlass.
            let mut all = draft.hours.clone();
            hands.crank(&mut all, draft.power_kwh);
            draft.runs_a_year = year / all.values().sum::<f64>().max(1e-9);
        }
        drafts.push(draft);
    }
    drafts.extend(file.recipe.iter().filter(|r| !stood_for.contains(&r.key)).map(|r| Draft::of(r, HAND, hands)));
    let written: BTreeSet<&str> = file.recipe.iter().map(|r| r.key.as_str()).collect();
    for (level, recipes) in [(NATURE, &nature.recipes), (PROPERTY, &property.recipes)] {
        for recipe in recipes {
            // Whoever wrote a way down by hand knew more of it than the rule does.
            if written.contains(recipe.key.as_str()) {
                notes.insert((recipe.key.clone(), "is written by hand as well, and that one stands".to_string()));
            } else {
                drafts.push(Draft::of(recipe, level, hands));
            }
        }
    }

    // Steps: what nature makes on the way and nobody sells, and whatever is asked for by
    // what it must do.
    let mut step_goods: BTreeMap<String, raw::Good> = BTreeMap::new();
    for step in nature.steps.into_iter().chain(property.steps) {
        if !sold.contains(step.key.as_str()) {
            step_goods.insert(step.key.clone(), step);
        }
    }
    let marks: BTreeMap<&str, base::Mark> = file.ask.iter().map(|a| (a.key.as_str(), load::honest(a.mark, &a.source))).collect();
    for (ask, ways) in &choices {
        let key = asked(ask);
        let good = raw::Good { key: key.clone(), family: "step".to_string(), measure: raw::Measure::Piece, ..Default::default() };
        step_goods.insert(key, good);
        let mark = marks.get(ask.as_str()).copied().unwrap_or(base::Mark::WorkedOut);
        drafts.extend(ways.iter().map(|choice| Draft::of_choice(ask, mark, choice, hands)));
    }
    // An ask that no material meets is still a step, or its takers would look for a good.
    for ask in file.ask.iter().filter(|a| !choices.contains_key(&a.key)) {
        let key = asked(&ask.key);
        step_goods.insert(key.clone(), raw::Good { key, family: "step".to_string(), measure: raw::Measure::Piece, ..Default::default() });
    }

    let mut stuff: BTreeMap<String, Stuff> = file.good.iter().map(|g| (g.key.clone(), stuff_of(g))).collect();
    stuff.extend(step_goods.iter().map(|(key, g)| (key.clone(), stuff_of(g))));

    let rank = if step_goods.is_empty() { Rank::default() } else { rank(file, here, hands, &step_goods, &drafts) };
    let steps: BTreeSet<String> = step_goods.into_keys().collect();
    let (mut folder, rest) = Folder::new(drafts, &steps, &rank, file, hands);
    let mut drafts: Vec<Draft> = Vec::new();
    for draft in rest {
        drafts.extend(folder.complete(draft));
    }
    let builds = builds::all(file, hands, Some(&mut folder));
    notes.append(&mut folder.notes);

    for draft in &mut drafts {
        // A step that falls off here and that nobody under this roof takes is lost.
        let lost: Vec<String> = draft.makes.keys().filter(|key| steps.contains(*key)).cloned().collect();
        for key in lost {
            let amount = draft.makes.remove(&key).unwrap_or(0.0);
            let of = stuff[&key];
            draft.waste_t += if of.goes_up { 0.0 } else { amount * of.weight_t };
        }
    }
    drafts.sort_by(|a, b| a.key.cmp(&b.key));
    drafts.dedup_by(|later, first| {
        let twice = later.key == first.key;
        if twice {
            notes.insert((later.key.clone(), "came out twice under one name; the first stands".to_string()));
        }
        twice
    });
    let unbalanced = weigh::weigh(&mut drafts, &stuff);

    let level_of: BTreeMap<String, usize> = drafts.iter().map(|d| (d.key.clone(), d.level)).collect();
    let making = Making { file, here, hands, goods: file.good.clone(), drafts, builds };
    let (catalogue, mut left_out) = number::number(making);
    notes.append(&mut left_out);
    let mut levels = [0; 3];
    for recipe in catalogue.recipes.rows() {
        if let Some(level) = level_of.get(&recipe.name) {
            levels[*level] += 1;
        }
    }
    Joined { catalogue, levels, unbalanced, notes }
}

/// What a first reckoning with everything known says, in which every step counts as a good.
#[derive(Default)]
pub(crate) struct Rank {
    /// What each recipe costs in hours for one of what it makes. Those that cannot be begun
    /// are left out.
    pub cost: BTreeMap<String, f64>,
    /// The first year in which each good and each plant can be had, if every idea came in its
    /// own year, and the year of each idea. What can never be had is left out.
    pub goods: BTreeMap<String, i32>,
    pub builds: BTreeMap<String, i32>,
    pub ideas: BTreeMap<String, i32>,
}

impl Rank {
    /// The first year in which something can be done as it is written. A material may be older
    /// than the furnace that makes it cheap enough to be had, and what it is made of may be
    /// younger than the idea of using it.
    pub fn when(&self, draft: &Draft) -> i32 {
        let of = |known: &BTreeMap<String, i32>, key: &str| known.get(key).copied().unwrap_or(lacking::NEVER);
        let ideas = draft.knows.iter().map(|key| of(&self.ideas, key));
        let goods = draft.uses().into_iter().map(|key| of(&self.goods, key));
        let plant = draft.plant.iter().map(|key| of(&self.builds, key));
        let fire = (draft.heat_mj > 0.0 && !draft.fuels.is_empty()).then(|| draft.fuels.iter().map(|key| of(&self.goods, key)).min());
        ideas.chain(goods).chain(plant).chain(fire.flatten()).fold(calendar::FIRST_YEAR, i32::max)
    }
}

fn rank(
    file: &raw::File,
    here: &Here,
    hands: &Hands,
    steps: &BTreeMap<String, raw::Good>,
    drafts: &[Draft],
) -> Rank {
    let mut goods = file.good.clone();
    goods.extend(steps.values().cloned());
    let drafts = drafts
        .iter()
        .map(|draft| {
            let mut one = draft.clone();
            one.hours = hands::Crew::new();
            hands.give(&mut one.hours, &draft.hours, 1.0, None);
            one
        })
        .collect();
    let making = Making { file, here, hands, goods, drafts, builds: builds::all(file, hands, None) };
    let (all, _) = number::number(making);
    let (closed, dawn) = rayon::join(
        || closing::close(&all, &|_| true, &Terms::default(), &[]),
        || lacking::dawn(&all, calendar::FIRST_YEAR),
    );
    let there = |year: &i32| *year != lacking::NEVER;
    Rank {
        cost: all.recipes.iter().filter_map(|(id, r)| Some((r.name.clone(), closed.recipes[id]?))).collect(),
        goods: dawn.goods.iter().filter(|(_, y)| there(y)).map(|(g, y)| (all.goods[g].name.clone(), *y)).collect(),
        builds: dawn.builds.iter().filter(|(_, y)| there(y)).map(|(b, y)| (all.builds[b].name.clone(), *y)).collect(),
        ideas: all.ideas.rows().iter().map(|i| (i.name.clone(), i.year)).collect(),
    }
}

fn stuff_of(good: &raw::Good) -> Stuff {
    let weight_t = burning::weight_t(good);
    let lived = matches!(good.family.as_str(), "food" | "cloth" | "wood");
    // A tonne of any solid or liquid fits into a few cubic metres, a tonne of gas does not.
    let is_gas = weight_t > 0.0 && good.bulk_m3 / weight_t > 100.0;
    Stuff { weight_t, goes_up: lived || is_gas || burning::burns(good).is_some() }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Steel rails, else iron ones, else cast ones: three ways and three lives, and no fourth of nothing.
    #[test]
    fn what_stands_in_may_be_done_without_as_well() {
        let one = |good: &str, years: f64| raw::Instead { takes: raw::Bill::from([(good.to_string(), 0.09)]), years, ..Default::default() };
        let track = raw::Part {
            goods: raw::Bill::from([("steel_rails".to_string(), 0.09)]),
            instead: BTreeMap::from([("steel_rails".to_string(), one("rails", 15.0)), ("rails".to_string(), one("cast_rails", 5.0))]),
            years: 45.0,
            ..Default::default()
        };
        let ways: Vec<(String, f64)> = told_out(&track, |p| &p.instead, raw::Part::without).into_iter().map(|(p, _)| (p.goods.keys().cloned().collect::<Vec<_>>().join("+"), p.years)).collect();
        assert_eq!(ways, [("steel_rails".to_string(), 45.0), ("rails".to_string(), 15.0), ("cast_rails".to_string(), 5.0)]);
    }
}
