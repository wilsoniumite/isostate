//! What is new on the land, and who has taken to it (design page 13; `comparison/reading/ideas.md`).
//!
//! By 1710 over half of Norfolk's farmers grew turnips, and they stood on 7 in 100 of the sown
//! land. Another century went by before they stood on 24. So a town that knows clover is no country
//! of clover. Each tract comes to it for itself: on its own day, once a year, whoever farms it
//! thinks of something he does not do yet, the likelier the more it would bring him and the more
//! of his neighbours do it (`cost::pace`). Then he reckons his whole year with it and without.
//!
//! These are things that cost little and change much: another crop, better seed, another way with
//! the beasts. What has to be bought first, a reaper or a tractor, stands in [`crate::tools`].

use crate::Fields;
use crate::given::*;
use crate::lay::*;
use crate::plot::*;
use base::*;
use board::{Look, SIZES, UseLine, Users, WhyNot};
use cost::Gain;
use facts::Catalogue;

/// As many as a tract can keep in mind: one bit for each.
const MOST: usize = 32;

/// Everything new that a farmer takes up or leaves: ideas that a crop or a herd needs, and those
/// that change what the land and the beasts give.
pub fn learn(lay: &mut Lay, all: &Catalogue) {
    let of_things = all.crops.rows().iter().map(|c| &c.knows).chain(all.herds.rows().iter().map(|h| &h.knows)).flat_map(|k| cost::newest(all, k));
    let mut new: Vec<IdeaId> = of_things.chain(all.ideas.iter().filter(|(_, i)| cost::changes_land(i)).map(|(id, _)| id)).collect();
    new.sort_unstable_by_key(|i| (all.ideas[*i].year, *i));
    new.dedup();
    new.truncate(MOST);
    let place = |ideas: &[IdeaId]| cost::newest(all, ideas).and_then(|i| new.iter().position(|n| *n == i)).map(|n| n as u8);
    lay.new_crop = lay.crops.iter().map(|c| place(&all.crops[c.id].knows)).collect();
    lay.new = new;
}

/// What a tract of the old country does already of what was new in its farmers' lives.
pub fn at_first(look: &Look, lay: &Lay, tract: Key, town: TownId) -> u32 {
    let mut took = 0;
    for (n, id) in lay.new.iter().enumerate() {
        let idea = &look.facts.ideas[*id];
        if idea.year > look.day.year() { break; }
        let Some(years) = cost::had_for(look, *id, town) else { continue };
        let share = cost::share_after(look.givens, cost::first_pace(look, idea), years);
        if luck(look, tract, idea).nth(-1).happens(share) { took |= 1 << n; }
    }
    took
}

fn luck(look: &Look, tract: Key, idea: &facts::Idea) -> Chance { look.chance.who(tract).why("takes to something new on the land").who(idea.key) }

/// A farmer's evening once a year: which of the new things that somebody in his town knows he
/// takes to, and which would not pay him. `whole` is what the land costs him in a year, and
/// `more` what he would have beside that with one of them, in pounds.
pub fn goes_over(look: &Look, lay: &Lay, farm: &Farm, town: TownId, whole: f64, more: impl Fn(usize, u32) -> Option<f64>) -> (u32, u32) {
    let (mut took, mut dear) = (farm.took, farm.dear);
    if town.index() >= look.board.known.rows() || whole <= 0.0 { return (took, dear); }
    for (n, id) in lay.new.iter().enumerate().filter(|(n, _)| farm.took & (1 << n) == 0) {
        let known = &look.board.known[(town, *id)];
        if known.skill <= 0.0 { continue; }
        let idea = &look.facts.ideas[*id];
        let luck = luck(look, farm.key, idea).nth(look.day.year() as i64).unit();
        // Even if it paid best of all things, this is not the year in which he thinks of it.
        let best = cost::pace(look, Some(town), &idea.branch, Gain { pays: f64::INFINITY, weighs: 0.0 });
        if luck >= cost::takes_to_it(look.givens, best, known.seen as f64, 1.0) { continue; }
        let Some(more) = more(n, took) else { continue };
        // Better seed costs the seed. Another course of crops goes round in four years, wants fences and
        // more beasts, and until it has gone round the farm lives on less.
        let course = lay.new_crop.contains(&Some(n as u8)) || idea.effects.iter().any(|e| e.what.starts_with("soil."));
        let laid_out = if course { whole * look.given(&NEW_ROTATION) } else { 0.0 };
        let gain = Gain::of(look.givens, whole, whole - more, laid_out, 0.0);
        if gain.pays < 1.0 {
            dear |= 1 << n;
            continue;
        }
        dear &= !(1 << n);
        let pace = cost::pace(look, Some(town), &idea.branch, gain);
        if luck < cost::takes_to_it(look.givens, pace, known.seen as f64, 1.0) { took |= 1 << n; }
    }
    (took, dear)
}

/// Pounds a year that an idea would bring a tract which changes what is there and brings no new crop:
/// what its fields and its woods bring in, and each of its herds by what it gives living and by its
/// young; and how much more that would be in the hands of people who know it so well.
pub fn would_bring(look: &Look, idea: &facts::Idea, skill: f64, [fields, woods]: [f64; 2], crops: &[(&str, f64)], herds: &[(&str, [f64; 2])]) -> f64 {
    let rest = look.given(&REST_SHARE);
    let more = idea.effects.iter().map(|e| {
        let times = 1.0 + (e.times.unwrap_or(1.0) - 1.0) * skill;
        let beasts = |k: usize| herds.iter().filter(|h| e.of.as_ref().is_none_or(|of| h.0 == of)).map(|h| h.1[k]).sum::<f64>();
        match e.what.as_str() {
            "crop.yield" => fields * (times - 1.0) * e.of.as_ref().map_or(1.0, |of| crops.iter().filter(|c| c.0 == of).map(|c| c.1).sum()),
            // So much less of the ploughland lies fallow, beside what bears.
            "soil.rest" => fields * rest * (1.0 - times) / (1.0 - rest).max(0.1),
            // What comes back by itself is about a fifth of what a crop lives by.
            "soil.back" => fields * (times - 1.0) * 0.2,
            "herd.gives" => beasts(0) * (times - 1.0),
            "herd.meat" => beasts(1) * (times - 1.0),
            "wood.grows" => woods * (times - 1.0),
            _ => 0.0,
        }
    });
    more.sum()
}

/// Of some farmland, the part that lies in small, middling and large farms. The small are those of
/// families who work for themselves ([`crate::held`]): so far as one can get with its own hands.
pub fn land_by_size(look: &Look, own: f64) -> [f64; SIZES] {
    let own = own.clamp(0.0, 1.0);
    let middling = (1.0 - own) * look.given(&LAND_MIDDLING);
    [own, middling, (1.0 - own - middling).max(0.0)]
}

/// Hectares of the usual farm of each size.
pub const USUAL_HA: [f64; SIZES] = [10.0, 45.0, 150.0];

/// Once a month, each town on a day of its own.
pub(crate) fn count(f: &mut Fields, look: &Look) {
    let due: Vec<TownId> = look.board.towns_alive().filter(|(_, t)| look.turn(t.key, 30, "who farms by what")).map(|(id, _)| id).collect();
    for town in due {
        let lines = who_does(f, look, town);
        if f.uses.len() <= town.index() { f.uses.resize(town.index() + 1, (look.day, Vec::new())); }
        f.uses[town.index()] = (look.day, lines);
    }
}

/// Who does what of the new things in a town, for the board: every tract with the hands that work
/// on it.
pub(crate) fn who_does(f: &Fields, look: &Look, town: TownId) -> Vec<UseLine> {
    let Some(tf) = f.towns.get(town.index()).filter(|t| t.alive) else { return Vec::new() };
    if town.index() >= look.board.known.rows() { return Vec::new(); }
    let known: Vec<usize> = (0..f.lay.new.len()).filter(|n| look.board.knows(town, f.lay.new[*n])).collect();
    let mut out: Vec<UseLine> = known.iter().map(|n| UseLine::new(f.lay.new[*n], Users::Farms)).collect();
    if !known.is_empty() {
        // The hands of the great farm on its part, and those of the families on theirs.
        let day = cost::day_hours(look, town).max(1.0);
        let hands = [tf.small.hands as f64 / day, tf.hands as f64 / day];
        let mine: Vec<(usize, f64)> = (0..f.farms.len()).filter(|i| f.town_of[*i] == town.0 && !f.farms[*i].gone).map(|i| (i, farmed(&f.ground[i]) as f64)).filter(|x| x.1 > 0.0).collect();
        let small: f64 = mine.iter().map(|x| x.1 * f.farms[x.0].own as f64).sum();
        let great = mine.iter().map(|x| x.1).sum::<f64>() - small;
        for (i, ha) in mine {
            let sizes = land_by_size(look, f.farms[i].own as f64);
            for (line, n) in out.iter_mut().zip(&known) {
                let (took, dear) = (f.farms[i].took & (1 << n) != 0, f.farms[i].dear & (1 << n) != 0);
                for s in 0..SIZES {
                    let part = ha * sizes[s];
                    // A tract holds several small farms and a piece of a large one.
                    let farms = part / USUAL_HA[s];
                    let (all, does) = (farms, if took { 1.0 } else { 0.0 });
                    let at_work = if s == 0 { hands[0] * part / small.max(1e-9) } else { hands[1] * part / great.max(1e-9) };
                    line.enter(s, all, at_work, does, if dear { WhyNot::TooDear } else { WhyNot::NotThought });
                }
            }
        }
    }
    let sizes = tf.land_by_size(look);
    let year = look.given(&cost::YEAR_HOURS).max(1.0);
    for t in &tf.newer {
        // Machines that are meant and have not come yet do nothing.
        let ways = f.lay.helpers.iter().filter(|h| cost::newest(look.facts, &look.facts.helpers[h.helper].knows) == Some(t.idea));
        for h in ways {
            let hours = t.hours as f64;
            let there = if tf.fleet.get(h.good as usize).is_some_and(|n| *n > 0.01) { 1.0 } else { 0.0 };
            for idea in &look.facts.helpers[h.helper].knows {
                if out.iter().any(|l| l.idea == *idea) { continue; }
                let mut line = UseLine::new(*idea, Users::Farms);
                for s in 0..SIZES {
                    let farms = tf.farmed_ha as f64 * sizes[s] / USUAL_HA[s];
                    let share = t.share[s] as f64;
                    let hands = hours * sizes[s] / year;
                    // Those who have it in mind, and the rest.
                    line.enter(s, (farms * share).max(1.01), hands * share, there, WhyNot::Waits);
                    line.enter(s, (farms * (1.0 - share)).max(1.01), hands * (1.0 - share), 0.0, t.why[s]);
                }
                out.push(line);
            }
        }
    }
    out
}
