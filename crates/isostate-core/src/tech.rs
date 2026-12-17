//! Knowledge: discovery from use, diffusion between towns, learning by doing.
//!
//! Nothing is unlocked by a tree. A method becomes discoverable once the economy
//! has handled enough of the goods it combines (Weitzman-style recombination),
//! appears first in the town that handles most of them, and spreads along trade
//! routes. Its productivity then climbs a learning curve with cumulative output.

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
/// island (`discovery`); by sea (`abroad::landed`); by hand (a pin, or found
/// by an edit). No rule buys an idea yet: when one does, its way is the next
/// byte.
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

/// The chance that an idea is found in a year, at `progress`, the least over
/// its goods of what the island has made over what the idea waits on. The one
/// chance of every finding on the island: the tree's ideas (`discovery`), the
/// canal before step 4 (`canals::knowledge`), and what the ideas' plate and
/// the inspector say of a wait.
///
/// Off, as it has been since the port: `discovery_rate * p^4 / (1 + p^4)`, a
/// chance that is never quite nothing below the thresholds and half the rate
/// at them. Under `tree.causes` (docs/rules/causes.md) the gate is hard: no
/// chance at all below the thresholds, and `discovery_rate` (0.18 a year) at
/// or above them, so the mean wait from the year they are met is 5.6 years.
/// A progress that is not a number (no goods to wait on) is no chance.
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

/// The first year idea `t` may be found on the island: the content's floor
/// (`found_after`, 0 for none). Under `tree.causes` there is no floor, but
/// while ideas come by sea (`abroad.ideas`) the island finds nothing before
/// the world has it: the year of the table abroad, history's under the
/// switch. An idea the table lacks is the island's own to find, with no cap.
pub fn sought_from(C: &Content, P: &Params, t: usize) -> i64 {
    if C.causes {
        return if P.abroad.ideas { crate::abroad::idea_year(C, t).unwrap_or(0) } else { 0 };
    }
    C.tech_after.get(t).copied().unwrap_or(0)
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
        // docs/rules/tending.md) is sought only while a use
        // that names it may be found, and draws its year's numbers afresh from
        // the seed, its name and the year, so that the tree's own stream, and
        // every other idea's find, stand as they were
        let own = crate::tasks::idea_of_use(C, t);
        if own && !crate::tasks::idea_sought(C, P, t) {
            continue;
        }
        // care's method (docs/rules/care.md) likewise: sought
        // only while its rule is on, with draws of its own
        let care = crate::care::is_idea(C, t);
        if care && !crate::care::sought(P) {
            continue;
        }
        // and medicine's three ideas (docs/rules/medicine.md): in the content only
        // while the people are played, sought only while they are read
        let cure = crate::ages::is_cure(C, t);
        if cure && !crate::ages::by_ideas(P) {
            continue;
        }
        // and the canal, an idea under step 4's first stage (docs/rules/causes.md):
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
        // nothing is sought before the year the content says (the overlay's
        // `found_after`; never in the port's content; under `tree.causes` the
        // world's year while ideas come by sea, `sought_from`), and managed
        // woodland only with its rule on (woods, docs/rules/woods.md): no
        // number is drawn for it
        if year < sought_from(C, P, t) ||!crate::woods::sought(C, P, t) {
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
        // an idea with parents (`needs`: the rungs of step 4's stage 3, laid only
        // under `tasks.rungs`) waits on them; one with parents and no goods is
        // found by the one chance at a progress of 1 once every parent is known
        let parents = C.tech_needs.get(t).map_or(&[][..], |v| &v[..]);
        let parents_wait = parents.iter().any(|&p| !parent_known(st, C, p));
        if req.is_empty() && parents.is_empty() {
            if pinned == Pinned::Find {
                crate::edits::find_pinned(st, C, t, year, events);
                if st.tech_year[t] == year {
                    came(st, t, WAY_HAND);
                }
                found.push(t);
            }
            continue;
        }
        let min_ratio = req.iter().map(|&g| made_for(st, C, t, g) / X0[g]).fold(f64::INFINITY, f64::min);
        let progress = if parents_wait { 0.0 } else if req.is_empty() { 1.0 } else { min_ratio.max(0.0) };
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
            let i = act[choice_p(rng, &p)];
            st.know[(i, t)] = st.know[(i, t)].max(0.25);
            st.tech_year[t] = year;
            st.tech_town[t] = i as i64;
            came(st, t, WAY_FOUND);
            let who = format!("{} {}", FIRST_NAMES[choice_index(rng, FIRST_NAMES.len())], surname(rng));
            let town = st.town_name[i].clone();
            let fill = |s: &str| s.replace("{town}", &town).replace("{who}", &who);
            let mut ev = Event::new(year as f64 + 0.5, "discovery", 0.9, fill(&C.tech_headline[t]), fill(&C.tech_story[t]));
            ev.town = Some(i);
            ev.cell = Some(st.town_node[i]);
            ev.tech = Some(t);
            events.push(ev);
            found.push(t);
        }
    }
    found
}

pub fn diffusion(st: &mut State, C: &Content, P: &Params) {
    diffusion_with(st, C, P, None);
}

/// The spreading of ideas with what the sea brings (abroad, docs/rules/abroad.md):
/// each port has abroad as one more neighbour, its weight shared out with the
/// towns' own, and an idea abroad knows counts as found. With no sea it is the
/// spreading without abroad, to the bit.
pub fn diffusion_with(st: &mut State, C: &Content, P: &Params, sea: Option<&crate::abroad::Sea>) {
    let T = st.T_max;
    let act = &st.town_active;
    let c = &st.town_cost;
    let mut Wn = vec![0.0; T * T];
    // abroad: its share of each town's contact
    let mut Wa = vec![0.0; if sea.is_some() { T } else { 0 }];
    for i in 0..T {
        let mut row = vec![0.0; T];
        for j in 0..T {
            if i != j && act[i] && act[j] && c[(i, j)].is_finite() {
                row[j] = m::exp(-c[(i, j)] / P.diffusion_dist);
            }
        }
        let mut rs = crate::util::pairwise_sum(&row);
        if let Some(s) = sea {
            let wa = if act[i] { s.weight[i] } else { 0.0 };
            rs += wa;
            Wa[i] = if rs > 0.0 { wa / rs.max(1e-12) * rs.min(1.0) } else { 0.0 };
        }
        for j in 0..T {
            Wn[i * T + j] = (if rs > 0.0 { row[j] / rs.max(1e-12) } else { 0.0 }) * rs.min(1.0);
        }
    }
    let k = st.know.clone();
    let discovered: Vec<bool> = (0..C.NT).map(|t| st.tech_year[t] >= 0 || C.tech_known[t] || sea.is_some_and(|s| s.know[t] > 0.0)).collect();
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
            if let Some(s) = sea {
                contact += Wa[i] * s.know[t];
            }
            let kv = k[(i, t)];
            let dk = P.diffusion_rate * (1.0 - kv) * (kv + 0.7 * contact);
            let on = if discovered[t] && act[i] { 1.0 } else { 0.0 };
            st.know[(i, t)] = (kv + dk * on).clamp(0.0, 1.0);
        }
    }
}
