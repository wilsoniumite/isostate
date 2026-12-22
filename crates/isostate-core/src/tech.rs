//! Knowledge: discovery from use, diffusion between towns, learning by doing.
//!
//! In the game (`tree.causes`) an idea is found on history's schedule
//! (docs/designs/schedule.md): never before history's year, and after it once
//! its parents are known and the region makes the goods of its practice, in
//! the town that makes most of what it waits on. It spreads along trade routes,
//! and its productivity climbs a learning curve with cumulative output. The
//! tests' thirty goods keep the older rule: found once the economy has handled
//! enough of the goods it combines (Weitzman-style recombination).

use isostate_globe::m;
use crate::content::Content;
use crate::edits::Pinned;
use crate::names::surname;
use crate::params::Params;
use crate::rng::{Rng, choice_index, choice_p, random};
use crate::state::{Event, State};
use crate::util::pairwise_sum_by;

pub const FIRST_NAMES: &[&str] = &[
    "Abraham", "Benjamin", "Caleb", "Daniel", "Edmund", "Ezra", "George", "Hannah",
    "Isaac", "Jedediah", "John", "Josiah", "Lydia", "Martha", "Matthew", "Nathaniel",
    "Obadiah", "Richard", "Samuel", "Sarah", "Thomas", "William", "Zachariah", "Eliza",
];

/// How an idea came to the island (`State::tech_way`, `tech_way` in
/// `run.bin`), by its byte: not yet; known before the start; found on the
/// island (`discovery`); by sea (no rule brings one now; the byte is kept so
/// that old records read as they did); by hand (a pin, or found by an edit).
/// No rule buys an idea yet: when one does, its way is the next byte.
pub const WAYS: [&str; 5] = ["none", "start", "found", "sea", "hand"];
pub const WAY_NONE: u8 = 0;
pub const WAY_START: u8 = 1;
pub const WAY_FOUND: u8 = 2;
pub const WAY_SEA: u8 = 3;
pub const WAY_HAND: u8 = 4;

/// Marks idea `t` as come by `way`, if the state keeps the ways (a state
/// made by hand in a test may not).
pub fn came(st: &mut State, t: usize, way: u8) {
    if let Some(w) = st.tech_way.get_mut(t) {
        *w = way;
    }
}

/// The chance that an idea is found in a year, at `progress`. The one chance
/// of every finding on the island: the tree's ideas (`discovery`), the canal
/// before step 4 (`canals::knowledge`), and what the ideas' plate and the
/// inspector say of a wait.
///
/// Off, as it has been since the port: `discovery_rate * p^4 / (1 + p^4)`, a
/// chance that is never quite nothing below the thresholds and half the rate
/// at them, `progress` the least over an idea's goods of what the island has
/// made over what the idea waits on. Under `tree.causes` the gate is hard and
/// `progress` is 1 or nothing (`ready`): no chance at all until the idea's
/// year, parents and goods in use allow it, and `discovery_rate` (0.18 a year)
/// after, so that half of all finds come within 3.9 years of the day they may
/// and nine in ten within 12.8 (docs/designs/schedule.md). A progress that is
/// not a number (no goods to wait on) is no chance.
pub fn chance(P: &Params, progress: f64) -> f64 {
    if !progress.is_finite() {
        return 0.0;
    }
    if P.tree.causes {
        return if progress >= 1.0 { P.discovery_rate } else { 0.0 };
    }
    let p4 = m::powf(progress, 4.0);
    P.discovery_rate * p4 / (1.0 + p4)
}

/// The first year idea `t` may be found on the island. Under `tree.causes`
/// history's year (`Content::tech_target`, the world's `[history]`) moved by
/// the world's pace (`tree.pace`), or none for an idea with no year;
/// otherwise the content's floor (`found_after`, 0 for none).
pub fn sought_from(C: &Content, P: &Params, t: usize) -> i64 {
    if C.causes {
        let y = C.tech_target.get(t).copied().unwrap_or(0);
        return if y > 0 { y + P.tree.pace } else { 0 };
    }
    C.tech_after.get(t).copied().unwrap_or(0)
}

/// What the region made of good `g` in the year just ended, over its towns.
pub fn made_in_year(st: &State, g: usize) -> f64 {
    crate::util::pairwise_sum_by(st.T_max, |i| st.town_prod_year[(i, g)])
}

/// Whether good `g` is in use in the region: made in the year just ended, more
/// than a crumb of it (`prices::UNIT_CRUMB`, a hundredth of a load). The scale
/// is one: a works or a worked field or mine makes it at all. The year
/// (`sought_from`) holds the pace, and what this asks is the cause alone, so a
/// region's size moves neither (docs/designs/schedule.md).
pub fn in_use(st: &State, g: usize) -> bool {
    made_in_year(st, g) > crate::prices::UNIT_CRUMB
}

/// The goods idea `t`'s finding town is read by, under `tree.causes`: the goods
/// of its practice (`Content::tech_uses`) and the output of each parent that
/// is a works, in the goods' order. Only the first are a gate (`ready`): a
/// parent's works may wait on its child for a buyer, as copper wire waited on
/// the telegraph, and a gate on it would hold both for ever.
pub fn precursors(C: &Content, t: usize) -> Vec<usize> {
    let mut gs: Vec<usize> = C.tech_uses.get(t).cloned().unwrap_or_default();
    gs.extend(C.tech_needs.get(t).into_iter().flatten().filter(|&&p| p < C.M).map(|&p| C.method_out[p]));
    gs.sort_unstable();
    gs.dedup();
    gs
}

/// Whether idea `t` may be found this year under `tree.causes`
/// (docs/designs/schedule.md): its year is come (`sought_from`), every parent
/// is known (`parent_known`), and every good of its practice is in use in the
/// region (`in_use`). An idea with no year, no parent and no good waits on
/// nothing and is never found.
pub fn ready(st: &State, C: &Content, P: &Params, t: usize, year: i64) -> bool {
    let from = sought_from(C, P, t);
    let parents = C.tech_needs.get(t).map_or(&[][..], |v| &v[..]);
    let uses = C.tech_uses.get(t).map_or(&[][..], |v| &v[..]);
    if from <= 0 && parents.is_empty() && uses.is_empty() {
        return false;
    }
    year >= from && parents.iter().all(|&p| parent_known(st, C, p)) && uses.iter().all(|&g| in_use(st, g))
}

/// The town that finds idea `t` under `tree.causes`: the one that makes most of
/// what it waits on (`precursors`), each good read as the town's share of the
/// region's making, so that a good made by the million does not drown one made
/// by the load; where the region makes none of them, the town that knows its
/// parents best; the larger town on a tie, and the first of equals.
pub fn finding_town(st: &State, C: &Content, t: usize, act: &[usize]) -> usize {
    let gs: Vec<(usize, f64)> = precursors(C, t).into_iter().map(|g| (g, made_in_year(st, g))).filter(|&(_, m)| m > 0.0).collect();
    let parents = C.tech_needs.get(t).map_or(&[][..], |v| &v[..]);
    let score = |i: usize| -> f64 {
        if gs.is_empty() {
            crate::util::pairwise_sum_by(parents.len(), |k| st.know[(i, parents[k])])
        } else {
            crate::util::pairwise_sum_by(gs.len(), |k| st.town_prod_year[(i, gs[k].0)] / gs[k].1)
        }
    };
    let mut best = act[0];
    let mut top = (score(best), st.pop[best]);
    for &i in &act[1..] {
        let s = (score(i), st.pop[i]);
        if s.0 > top.0 || (s.0 == top.0 && s.1 > top.1) {
            best = i;
            top = s;
        }
    }
    best
}

/// What the island has made of good `g` since the start, as idea `t` reads it:
/// the whole, or a head of the island's people at the year's end where the
/// idea says so (`Content::tech_per_head`).
pub fn made_for(st: &State, C: &Content, t: usize, g: usize) -> f64 {
    if C.tech_per_head.get(t).copied().unwrap_or(false) {
        st.cumprod[g] / st.pop.iter().sum::<f64>().max(1.0)
    } else {
        st.cumprod[g]
    }
}

/// Whether idea `p`, a parent of another (`Content::tech_needs`), is known on
/// the island: known from the start, or found there or come by sea.
pub fn parent_known(st: &State, C: &Content, p: usize) -> bool {
    C.tech_known.get(p).copied().unwrap_or(false) || st.tech_year.get(p).is_some_and(|&y| y >= 0)
}

pub fn discovery(st: &mut State, C: &Content, P: &Params, tech_rng: &mut Rng, year: i64, events: &mut Vec<Event>) -> Vec<usize> {
    let mut found = Vec::new();
    for t in 0..C.NT {
        if st.tech_year[t] >= 0 {
            continue;
        }
        // an idea a machine for tasks waits on (the tending machines,
        // docs/rules/tasks.md) is sought only while a use
        // that names it may be found, and draws its year's numbers afresh from
        // the seed, its name and the year, so that the tree's own stream, and
        // every other idea's find, stand as they were
        let own = crate::tasks::idea_of_use(C, t);
        if own && !crate::tasks::idea_sought(C, t) {
            continue;
        }
        // care's method (docs/rules/care.md) likewise: sought
        // only while its rule is on, with draws of its own
        let care = crate::care::is_idea(C, t);
        if care && !crate::care::sought(P) {
            continue;
        }
        // (medicine's three ideas, docs/rules/people.md, are sought as any other)
        let cure = crate::ages::is_cure(C, t);
        // and the canal, an idea under step 4's first stage (docs/rules/tree.md):
        // sought only while canals may be dug, with draws of its own
        let canal = crate::canals::is_idea(C, t);
        if canal && !crate::canals::sought(P) {
            continue;
        }
        // and under `tree.causes` every idea has draws of its own, so that no
        // find moves another's numbers
        let own = own || care || cure || canal || C.causes;
        let mut drawn;
        let rng: &mut Rng = if own {
            drawn = crate::rng::idea_stream(P.seed, &C.tech_name[t], year);
            &mut drawn
        } else {
            &mut *tech_rng
        };
        // a pin by hand (edits::Pin): held back, or found in
        // its year with no draw of its own. A run with no edits has no pins,
        // and then this is the port's loop, draw for draw
        let pinned = if st.by_hand.pins.is_empty() { Pinned::Free } else { crate::edits::pin_says(st, crate::edits::Idea::Tech(t), year) };
        // nothing is sought before the year the content says (`sought_from`:
        // history's, moved by the world's pace, under `tree.causes`; the overlay's
        // `found_after` otherwise, never in the port's content), and managed
        // woodland only with its rule on (woods, docs/rules/woods.md): no
        // number is drawn for it
        #[cfg(feature = "caps-count")]
        {
            // an idea whose causes are met, asked as if its year had come
            let from = sought_from(C, P, t);
            if C.causes && from > 0 && ready(st, C, P, t, year.max(from)) {
                crate::caps!(IdeaYear, t, 1.0, if year < from { 1.0 + (from - year) as f64 } else { 1.0 }, 1.0);
            }
        }
        if year < sought_from(C, P, t) || !crate::woods::sought(C, P, t) {
            if pinned == Pinned::Find && crate::woods::sought(C, P, t) {
                crate::edits::find_pinned(st, C, t, year, events);
                if st.tech_year[t] == year {
                    came(st, t, WAY_HAND);
                }
                found.push(t);
            }
            continue;
        }
        let X0 = st.disc_X0.row(t).to_vec();
        let req: Vec<usize> = (0..C.G).filter(|&g| X0[g] > 0.0).collect();
        // an idea with parents (`needs`) waits on them; under the older rule one
        // with parents and no goods is found by the one chance at a progress of
        // 1 once every parent is known. Under `tree.causes` the schedule's gate
        // (`ready`): its year, its parents and the goods of its practice in use
        let parents = C.tech_needs.get(t).map_or(&[][..], |v| &v[..]);
        let parents_wait = parents.iter().any(|&p| !parent_known(st, C, p));
        let waits_on_nothing = if C.causes { sought_from(C, P, t) <= 0 && parents.is_empty() && C.tech_uses.get(t).is_none_or(|u| u.is_empty()) } else { req.is_empty() && parents.is_empty() };
        if waits_on_nothing {
            if pinned == Pinned::Find {
                crate::edits::find_pinned(st, C, t, year, events);
                if st.tech_year[t] == year {
                    came(st, t, WAY_HAND);
                }
                found.push(t);
            }
            continue;
        }
        let progress = if C.causes {
            if ready(st, C, P, t, year) { 1.0 } else { 0.0 }
        } else {
            let min_ratio = req.iter().map(|&g| made_for(st, C, t, g) / X0[g]).fold(f64::INFINITY, f64::min);
            if parents_wait { 0.0 } else if req.is_empty() { 1.0 } else { min_ratio.max(0.0) }
        };
        let hz = chance(P, progress);
        let hit = random(rng) < hz;
        // a pinned idea takes its year's number as the loop would, so that the
        // island's draws stay its own until the pin changes a find
        if pinned != Pinned::Free {
            if pinned == Pinned::Find {
                crate::edits::find_pinned(st, C, t, year, events);
                if st.tech_year[t] == year {
                    came(st, t, WAY_HAND);
                }
                found.push(t);
            }
            continue;
        }
        if hit {
            let act: Vec<usize> = (0..st.T_max).filter(|&i| st.town_active[i]).collect();
            let i = if C.causes {
                // the town that makes most of what it waits on (docs/designs/schedule.md)
                finding_town(st, C, t, &act)
            } else {
                // the likeliest place is the one handling most of the ingredients,
                // but any town that handles them at all has a chance (an idea with
                // parents and no goods: the town that knows its parents best)
                let w: Vec<f64> = act
                    .iter()
                    .map(|&i| {
                        let score = if req.is_empty() { parents.iter().map(|&p| st.know[(i, p)]).sum() } else { pairwise_sum_by(req.len(), |k| st.town_prod_year[(i, req[k])] / X0[req[k]]) };
                        let v = score + 1e-9 * st.pop[i];
                        v * v
                    })
                    .collect();
                let total: f64 = crate::util::pairwise_sum(&w);
                let p: Vec<f64> = w.iter().map(|&x| x / total).collect();
                act[choice_p(rng, &p)]
            };
            st.know[(i, t)] = st.know[(i, t)].max(0.25);
            st.tech_year[t] = year;
            st.tech_town[t] = i as i64;
            came(st, t, WAY_FOUND);
            let who = format!("{} {}", FIRST_NAMES[choice_index(rng, FIRST_NAMES.len())], surname(rng));
            let town = st.town_name[i].clone();
            let fill = |s: &str| s.replace("{town}", &town).replace("{who}", &who);
            // an idea the books wrote no headline for (most of matter's) is told by its label
            let (head, story) = if C.tech_headline[t].trim().is_empty() {
                (plain_headline(&C.tech_label[t], C.tech_plural[t]), "{who} is the first in the region to try it.".to_string())
            } else {
                (C.tech_headline[t].clone(), C.tech_story[t].clone())
            };
            let mut ev = Event::new(year as f64 + 0.5, "discovery", 0.9, fill(&head), fill(&story));
            ev.town = Some(i);
            ev.cell = Some(st.town_node[i]);
            ev.tech = Some(t);
            events.push(ev);
            found.push(t);
        }
    }
    found
}

/// The headline of a discovery whose idea has none of its own, from its label:
/// "First rolling mill at {town}", "Railways begin at {town}".
pub fn plain_headline(label: &str, plural: bool) -> String {
    if plural {
        return format!("{label} begin at {{town}}");
    }
    let mut cs = label.chars();
    let lower = match (cs.next(), cs.clone().next()) {
        // (an initialism such as "AC" keeps its capitals)
        (Some(a), Some(b)) if !b.is_uppercase() => a.to_lowercase().chain(cs).collect::<String>(),
        _ => label.to_string(),
    };
    format!("First {lower} at {{town}}")
}

pub fn diffusion(st: &mut State, C: &Content, P: &Params) {
    let T = st.T_max;
    let act = &st.town_active;
    let c = &st.town_cost;
    let mut Wn = vec![0.0; T * T];
    for i in 0..T {
        let mut row = vec![0.0; T];
        for j in 0..T {
            if i != j && act[i] && act[j] && c[(i, j)].is_finite() {
                row[j] = m::exp(-c[(i, j)] / P.diffusion_dist);
            }
        }
        let rs = crate::util::pairwise_sum(&row);
        #[cfg(feature = "caps-count")]
        if act[i] {
            crate::caps!(KnowReach, i, 1.0, rs, rs.min(1.0));
        }
        for j in 0..T {
            Wn[i * T + j] = (if rs > 0.0 { row[j] / rs.max(1e-12) } else { 0.0 }) * rs.min(1.0);
        }
    }
    let k = st.know.clone();
    let discovered: Vec<bool> = (0..C.NT).map(|t| st.tech_year[t] >= 0 || C.tech_known[t]).collect();
    for i in 0..T {
        for t in 0..C.NT {
            let mut contact = 0.0;
            for j in 0..T {
                let skill = match &st.market_news {
                    Some(news) => news.skill(i, j, t),
                    None => k[(j, t)],
                };
                contact += Wn[i * T + j] * skill;
            }
            let kv = k[(i, t)];
            let dk = P.diffusion_rate * (1.0 - kv) * (kv + 0.7 * contact);
            let on = if discovered[t] && act[i] { 1.0 } else { 0.0 };
            st.know[(i, t)] = (kv + dk * on).clamp(0.0, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::plain_headline;

    /// A discovery whose idea has no headline is told by its label, never left blank.
    #[test]
    fn a_discovery_without_a_headline_is_told_by_its_label() {
        assert_eq!(plain_headline("Rolling mill", false), "First rolling mill at {town}");
        assert_eq!(plain_headline("Masons and carpenters", true), "Masons and carpenters begin at {town}");
        assert_eq!(plain_headline("AC motor works", false), "First AC motor works at {town}");
    }
}
