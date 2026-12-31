//! What everything is made of, and what can be won back from it (design page 6, "Matter stays").
//!
//! The facts name some forty stuffs and the goods that are nothing but one of them. Ores follow from their
//! minerals, and everything else from its recipes: a plough is as much iron and wood as goes into ploughs, a door
//! wood and glass. So nobody writes down what a new machine is made of.
//!
//! **The ways back** are worked out here too, and no list says what they are. Whatever lies in a heap can be got
//! out of it, and a heap is dug like an ore: a stuff in it has a share of the whole, which is its grade, and
//! the hours for a tonne of it grow as the share falls (`spine::lodes`). For the most part metals, nitrogen and
//! magnesium are priced along one such line too, a thousand times as dear where they are a thousand times as thin
//! (Sherwood's plot, from memory). What comes out is what went before the finished thing: broken brick, broken
//! glass, scrap, firewood, limestone where there was mortar. A thing that still stands whole in its wall is
//! an ore of itself, and a rich one: nobody has to sort a tonne of rubble for a door that hangs in its frame.

use crate::nature::formula::Atoms;
use facts::stuffs::{Bare, Falls, NOTHING, REST, Row, Stuff, StuffKind, WATCHED};
use facts::{Catalogue, Formed, Old, Origin, Stuffs, raw};
use base::*;
use std::collections::{BTreeMap, BTreeSet};

base::givens! { pub(crate) GIVENS:
    /// What whoever holds a ruin has of what comes out of it whole, as a share of its price.
    HELD_WHOLE = 0.3, "share", Chosen, "a guess: whoever had a house pulled down in 1800 sold the materials to the breaker before he began, and was paid for them and not billed";
    /// The same for a tip and what is picked out of it.
    HELD_LOOSE = 0.05, "share", Chosen, "a guess: less than for an ore, since nobody waits for it";
    /// Rounds in which make-ups are followed from recipe to recipe, as from a steelworks to a car.
    LONGEST = 12.0, "steps", WorkedOut, "the longest chain has fewer";
}

/// How rich a heap can be in something for there to be a way of picking it out; one way is written for each. A
/// thing that still hangs in its wall lies as rich as an ore can.
const LOOSE: [f64; 3] = [0.7, 0.12, 0.02];
const THIN: [f64; 3] = [0.003, 0.000_4, 0.000_05];
const HANGS: [f64; 3] = [0.95, 0.9, 0.8];

/// Whether an ore is one of those that lie only where people left them.
pub(crate) fn is_old(ore: &raw::Ore) -> bool { ore.formed.iter().any(|f| f.origin == Origin::LeftByPeople) }
/// And of these, one that is taken out whole.
pub(crate) fn is_whole(ore: &raw::Ore) -> bool { is_old(ore) && ore.formed[0].grade == HANGS }

fn heap(grade: [f64; 3]) -> Formed {
    Formed { origin: Origin::LeftByPeople, grade, split: [0.0, 1.0, 0.0], depth_m: [0.0, 8.0], thick_m: [1.0, 5.0], across_km2: [0.0, 0.01], share: 0.0 }
}

/// Writes the ores that lie only in heaps: one for each stuff out of which some good can be won back, and one for
/// each thing in the walls of a build that comes out whole.
pub(crate) fn add_old(file: &mut raw::File) {
    let goods: BTreeMap<&str, &raw::Good> = file.good.iter().map(|g| (g.key.as_str(), g)).collect();
    let mut out: Vec<raw::Ore> = Vec::new();
    for s in &file.stuff {
        let Some(good) = s.back.as_deref().and_then(|b| goods.get(b)) else { continue };
        // What was thrown away in a trace is worth looking for where it is a metal.
        let metal = s.holds.len() == 1 && s.holds.keys().any(|e| ["Cu", "Pb", "Sn", "Ag", "Au"].contains(&e.as_str()));
        out.push(raw::Ore {
            key: format!("left_{}", s.key),
            good: good.key.clone(),
            formed: std::iter::once(LOOSE).chain(metal.then_some(THIN)).map(heap).collect(),
            hardness: 1.0,
            density: 1.6,
            shows: true,
            royalty: HELD_LOOSE.value,
            smelts_mj: s.smelts_mj,
            mark: Mark::WorkedOut,
            source: "worked out from facts/nature/stuffs.toml".to_string(),
            ..Default::default()
        });
    }
    let backs: BTreeSet<&str> = file.stuff.iter().filter_map(|s| s.back.as_deref()).collect();
    let in_walls: BTreeSet<&str> = file.build.iter().flat_map(|b| &b.parts).flat_map(|p| p.goods.keys().chain(p.instead.values().flat_map(|i| i.takes.keys()))).chain(file.material.iter().map(|m| &m.good)).map(String::as_str).collect();
    for key in in_walls {
        let raw = ["chemical", "cloth", "food", "fuel"];
        let Some(good) = goods.get(key).filter(|g| g.weight_kg > 0.0 && !backs.contains(key) && !raw.contains(&g.family.as_str())) else { continue };
        let of: Vec<(&raw::Stuff, f64)> = file.stuff.iter().filter_map(|s| Some((s, *s.goods.get(key)?))).collect();
        // What nobody names is put together of several things, and comes out as it was put in.
        let (whole, fast) = if of.is_empty() {
            (if ["machine", "house", "vehicle", "metal", "message"].contains(&good.family.as_str()) { 0.5 } else { 0.0 }, 2.0)
        } else {
            let all: f64 = of.iter().map(|x| x.1).sum();
            (of.iter().map(|(s, n)| s.whole * n).sum::<f64>() / all, of.iter().map(|(s, n)| s.holds_fast * n).sum::<f64>() / all)
        };
        if whole <= 0.1 { continue; }
        out.push(raw::Ore {
            key: format!("old_{key}"),
            good: key.to_string(),
            formed: vec![heap(HANGS)],
            hardness: fast,
            density: 1.6,
            shows: true,
            royalty: HELD_WHOLE.value,
            mark: Mark::WorkedOut,
            source: "worked out from facts/nature/stuffs.toml".to_string(),
            ..Default::default()
        });
    }
    file.ore.extend(out);
}

/// The table of stuffs with the make-up of every good. The catalogue has to stand already, all but this.
pub(crate) fn work_out(file: &raw::File, all: &Catalogue) -> Stuffs {
    let id: BTreeMap<&str, StuffId> = file.stuff.iter().enumerate().map(|(n, s)| (s.key.as_str(), StuffId::new(n))).collect();
    let mut table = Stuffs {
        all: Table::from_vec(
            file.stuff
                .iter()
                .map(|s| {
                    let mut holds = [0.0; facts::stuffs::ELEMENTS];
                    for (h, sign) in holds.iter_mut().zip(WATCHED) { *h = s.holds.get(sign).copied().unwrap_or(0.0); }
                    holds[REST] = (1.0 - holds.iter().sum::<f64>()).max(0.0);
                    Stuff {
                        key: key_of(&s.key),
                        name: s.key.clone(),
                        holds,
                        kind: s.kind,
                        back: s.back.as_deref().and_then(|b| all.good(b)),
                        smelts_mj: s.smelts_mj,
                        whole: s.whole,
                        holds_fast: s.holds_fast,
                        lies_years: s.lies_years,
                        into: s.into.as_deref().and_then(|k| id.get(k).copied()),
                    }
                })
                .collect(),
        ),
        ..Stuffs::default()
    };
    let mut binds: Vec<(u8, StuffId)> = file.stuff.iter().filter_map(|s| Some((s.binds?, id[s.key.as_str()]))).collect();
    binds.sort_unstable();
    table.binds = binds.into_iter().map(|b| b.1).collect();
    // For each element the stuff that holds it and nothing else that is watched: a floating one before one that
    // is laid down, and that before any other.
    table.alone = (0..facts::stuffs::ELEMENTS)
        .map(|e| {
            let only = |s: &Stuff| if e == REST { s.holds[REST] >= 1.0 } else { s.holds[e] > 0.0 && (0..REST).all(|x| x == e || s.holds[x] <= 0.0) };
            let rank = |x: &(StuffId, &Stuff)| (x.1.kind != StuffKind::Air, !table.binds.contains(&x.0), x.0);
            table.all.iter().filter(|x| only(x.1)).min_by_key(rank).map_or(StuffId::new(0), |x| x.0)
        })
        .collect();
    table.lives = Table::from_vec(all.goods.rows().iter().map(|g| g.family == "food" || g.family == "chemical").collect());
    table.same = Table::filled(all.goods.len(), true);
    let (of, same) = goods(file, all, &table);
    (table.of, table.same) = (of, same);
    table
}

fn goods(file: &raw::File, all: &Catalogue, table: &Stuffs) -> (Table<GoodId, Vec<(StuffId, f64)>>, Table<GoodId, bool>) {
    let damp = table.alone[REST];
    // Shares by weight, for those that are named.
    let mut share: Table<GoodId, Option<Row>> = Table::filled(all.goods.len(), None);
    for (n, s) in file.stuff.iter().enumerate() {
        for (key, x) in &s.goods {
            if let Some(g) = all.good(key) { share[g].get_or_insert(NOTHING)[n] += x; }
        }
    }
    let weights: BTreeMap<String, f64> = file.element.iter().map(|e| (e.key.clone(), e.weight)).collect();
    for ore in file.ore.iter().filter(|o| !o.made_of.is_empty()) {
        let Some(g) = all.good(&ore.good).filter(|g| share[*g].is_none()) else { continue };
        let mut loose: Bare = [0.0; facts::stuffs::ELEMENTS];
        for (key, x) in &ore.made_of {
            let Some(m) = file.mineral.iter().find(|m| m.key == *key) else { continue };
            let Some(atoms) = Atoms::read(&m.formula) else { continue };
            let Some(whole) = atoms.weight(&weights) else { continue };
            for (sign, n) in atoms.iter() {
                let e = WATCHED.iter().position(|w| *w == sign).unwrap_or(REST);
                loose[e] += x * n * weights[sign] / whole;
            }
            // Silver in galena, gold in copper ore.
            for (sign, t) in &m.traces { if let Some(e) = WATCHED.iter().position(|w| w == sign) { loose[e] += x * t; } }
        }
        let sum: f64 = loose.iter().sum();
        if sum <= 0.0 { continue; }
        loose.iter_mut().for_each(|x| *x /= sum);
        let mut falls = Falls { here: NOTHING, air: NOTHING, soil: NOTHING, nowhere: NOTHING };
        table.laid_down(loose, &mut falls);
        let mut row = falls.here;
        for (r, a) in row.iter_mut().zip(&falls.air) { *r += a; }
        share[g] = Some(row);
    }
    // Raw goods that nobody names: what most of their family is.
    for (id, g) in all.goods.iter().filter(|(_, g)| g.weight_t > 0.0) {
        if share[id].is_some() || all.find.made_by[id].iter().any(|r| !all.recipes[*r].takes.is_empty()) { continue; }
        share[id] = family(file, &g.family);
    }
    let named = share.clone();
    let now = follow(all, table, share, &|r| !r.takes.is_empty());
    let rows: Vec<Vec<(StuffId, f64)>> = all
        .goods
        .iter()
        .map(|(id, g)| {
            if g.weight_t <= 0.0 { return Vec::new(); }
            filled(now[id].or_else(|| family(file, &g.family)).unwrap_or(NOTHING), g.weight_t, damp)
        })
        .collect();
    (Table::from_vec(rows), Table::from_vec(named.rows().iter().map(Option::is_some).collect()))
}

fn family(file: &raw::File, family: &str) -> Option<Row> {
    let mut row = NOTHING;
    for (n, s) in file.stuff.iter().enumerate() { row[n] += s.families.get(family).copied().unwrap_or(0.0); }
    row.iter().any(|x| *x > 0.0).then_some(row)
}

/// Follows make-ups from recipe to recipe, over those ways that are `open`: the mean of what goes into a thing.
fn follow(all: &Catalogue, table: &Stuffs, share: Table<GoodId, Option<Row>>, open: &dyn Fn(&facts::Recipe) -> bool) -> Table<GoodId, Option<Row>> {
    let weight = |g: GoodId| all.goods[g].weight_t;
    let ways: Vec<&facts::Recipe> = all.recipes.rows().iter().filter(|r| r.digs.is_none() && open(r)).collect();
    let mut made: Table<GoodId, Vec<&facts::Recipe>> = Table::filled(all.goods.len(), Vec::new());
    for r in ways { made[r.main()].push(r); }
    let named = share.clone();
    let mut now = share;
    for _ in 0..LONGEST.value as usize {
        let mut next = now.clone();
        for id in all.goods.ids().filter(|id| weight(*id) > 0.0 && named[*id].is_none()) {
            let (mut sum, mut ways) = (NOTHING, 0.0);
            for r in &made[id] {
                let mut row = NOTHING;
                for (g, n) in &r.takes {
                    let Some(s) = &now[*g] else { continue };
                    for (a, b) in row.iter_mut().zip(s) { *a += b * n * weight(*g); }
                }
                // What burns, is washed out or only feeds the work is not in the thing.
                for (n, x) in row.iter_mut().enumerate().take(table.all.len()) { if !table.stays(id, StuffId::new(n)) { *x = 0.0; } }
                let total: f64 = row.iter().sum();
                if total <= 0.0 { continue; }
                // More goes in than the thing weighs: the rest was cut off. Less: water or air came in.
                let made = r.makes[0].1 * weight(id);
                let part = if total > made { 1.0 / total } else { 1.0 / made };
                for (s, x) in sum.iter_mut().zip(&row) { *s += x * part; }
                ways += 1.0;
            }
            if ways > 0.0 { next[id] = Some(sum.map(|x| x / ways)); }
        }
        now = next;
    }
    now
}

/// Each share up to the whole weight, with water for what is missing.
fn filled(mut row: Row, weight: f64, damp: StuffId) -> Vec<(StuffId, f64)> {
    let sum: f64 = row.iter().sum();
    if sum > 1.0 { row.iter_mut().for_each(|x| *x /= sum); } else { row[damp.index()] += 1.0 - sum; }
    row.iter().enumerate().filter(|(_, x)| x.abs() > 1e-9).map(|(n, x)| (StuffId::new(n), x * weight)).collect()
}

/// The same table, with everything made as it is by whoever knows only so much: a cart of 1750 has no rubber on its wheels. What
/// nobody knows yet how to make is what it will be.
pub(crate) fn as_known(all: &Catalogue, known: &dyn Fn(IdeaId) -> bool) -> Stuffs {
    let mut table = all.stuffs.clone();
    let damp = table.alone[REST];
    let share: Table<GoodId, Option<Row>> = Table::from_vec(
        all.goods
            .iter()
            .map(|(id, g)| {
                (table.same[id] && g.weight_t > 0.0).then(|| {
                    let mut row = NOTHING;
                    for (s, t) in &table.of[id] { row[s.index()] += t / g.weight_t; }
                    row
                })
            })
            .collect(),
    );
    let knows = |ideas: &[IdeaId]| ideas.iter().all(|i| known(*i));
    let now = follow(all, &all.stuffs, share, &|r| !r.takes.is_empty() && knows(&r.knows) && r.plant.is_none_or(|b| knows(&all.builds[b].knows)));
    for (id, g) in all.goods.iter() {
        if table.same[id] || g.weight_t <= 0.0 { continue; }
        if let Some(row) = now[id] { table.of[id] = filled(row, g.weight_t, damp); }
    }
    table
}

/// What digging a tonne of the good of an old ore takes out of its heap. A metal that lies there as its ash, more of that than it weighs.
pub(crate) fn old_of(ore: &raw::Ore, good: GoodId, table: &Stuffs, all: &Catalogue) -> Option<Old> {
    if !is_old(ore) { return None; }
    if is_whole(ore) { return Some(Old::Whole); }
    let from = table.all.iter().find(|(_, s)| ore.key.strip_prefix("left_") == Some(s.name.as_str()))?;
    let weight = all.goods[good].weight_t.max(1e-12);
    let made: Vec<(StuffId, f64)> = table.of[good].iter().map(|(s, t)| (*s, t / weight)).collect();
    // The good is this very stuff, and at most some water beside it.
    if let Some((s, t)) = made.iter().find(|m| m.0 == from.0) { return Some(Old::Out(vec![(*s, *t)])); }
    // Or the same element in another shape: so much of it that the element is there.
    let holds = table.bare(&{ let mut r = NOTHING; made.iter().for_each(|(s, t)| r[s.index()] += t); r });
    let (e, share) = from.1.holds.iter().enumerate().filter(|(e, _)| *e != REST).max_by(|a, b| a.1.total_cmp(b.1))?;
    Some(Old::Out(vec![(from.0, (holds[e] / share).max(1e-6))]))
}

/// Ways of making out of which more of an element comes than went in: which, the element, and tonnes too much
/// for each tonne of the thing. The largest first.
pub(crate) fn out_of_nothing(all: &Catalogue) -> Vec<(String, &'static str, f64)> {
    let t = &all.stuffs;
    let mut out = Vec::new();
    for r in all.recipes.rows().iter().filter(|r| r.digs.is_none() && !r.takes.is_empty()) {
        let made: f64 = r.makes.iter().map(|(g, n)| n * all.goods[*g].weight_t).sum();
        if made <= 0.0 { continue; }
        let mut row = t.row_of(r.takes.iter().copied());
        for (g, n) in &r.makes { t.becomes(&mut row, *g, *n); }
        let bare = t.bare(&row);
        for (e, x) in bare.iter().enumerate().take(REST) {
            if [8, 13].contains(&e) || *x > -0.01 * made { continue; }
            out.push((r.name.clone(), WATCHED[e], -x / made));
        }
    }
    out.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
    out
}
