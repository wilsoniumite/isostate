//! The making of a town, or of the region, as flows as wide as their value (design page 18):
//! on the left the land, the mines and other towns, in the middle the works, on the right
//! households, builders and other towns again.
//!
//! The board says of every good how much was made, used, brought and sent, and of every
//! works what it makes. What a works takes follows from its recipe. Nobody writes down
//! which loaf went to whom, so where a good comes from several sides and goes to several,
//! each source is taken to feed each use in the same proportion.

use super::{Asking, FlowKnot, Flowing, Plotted, named};
use crate::folk::{lot_name, lot_of};
use base::*;
use board::{Thing, WorksState};
use facts::Ware;
use std::collections::{BTreeMap, BTreeSet};

/// Pounds a year of one good, by where it comes from and where it goes.
#[derive(Clone, Default)]
struct Sums {
    land: f64,
    mines: f64,
    home: f64,
    came: f64,
    went: f64,
    used: f64,
    /// Out of works and into them, by their knot.
    out: BTreeMap<usize, f64>,
    into: BTreeMap<usize, f64>,
}

const LEFT: [&str; 4] = ["graph.from.land", "graph.from.mines", "graph.from.homes", "graph.from.towns"];
const RIGHT: [&str; 3] = ["graph.to.households", "graph.to.builders", "graph.to.towns"];
/// Works that a town shows by themselves. The others are one knot.
const WORKS_SHOWN: usize = 8;
/// Streams are drawn until so much of the value is there.
const DRAWN: f32 = 0.97;

pub(super) fn flows(ask: &Asking) -> Plotted {
    let town = ask.town();
    let (names, of_works) = knots(ask, town);
    let goods = sums(ask, town, &of_works);

    // The middle holds the works, then what is sold as it comes, in its own town or carried
    // to another.
    let mut middle_names = names;
    let plain = middle_names.len();
    middle_names.push((Said::new("graph.through.market"), None));
    let carried = middle_names.len();
    if town.is_none() { middle_names.push((Said::new("graph.through.towns"), None)); }

    let middle_from = LEFT.len();
    let right_from = middle_from + middle_names.len();
    let mut streams: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    let mut within = 0.0;
    for (g, s) in goods.iter().enumerate() {
        // Within the region what comes to one town has left another.
        let (came, went) = if town.is_some() { (s.came, s.went) } else { (0.0, 0.0) };
        let from_left = [s.land, s.mines, s.home, came];
        let into_works: f64 = s.into.values().sum();
        let rest = (s.used - into_works).max(0.0);
        let serves = !ask.sight.facts.goods[GoodId::new(g)].serves.is_empty();
        let to_right = [if serves { rest } else { 0.0 }, if serves { 0.0 } else { rest }, went];
        let supply = from_left.iter().sum::<f64>() + s.out.values().sum::<f64>();
        let demand = into_works + to_right.iter().sum::<f64>();
        // What goes into a store or comes out of one is neither made nor used this year.
        let by = supply.max(demand);
        if by <= 0.0 { continue; }
        // Of what is sold as it comes, the share that crosses from town to town.
        let shipped = if town.is_none() { (s.went / supply.max(1e-9)).min(1.0) } else { 0.0 };
        let mut add = |a: usize, b: usize, v: f64| if v > 0.0 { *streams.entry((a, b)).or_default() += v; };
        for (i, v) in from_left.iter().enumerate() {
            for (w, n) in &s.into { add(i, middle_from + w, v * n / by); }
            for (r, n) in to_right.iter().enumerate() {
                let much = v * n / by;
                for (knot, share) in [(plain, 1.0 - shipped), (carried, shipped)] {
                    if share <= 0.0 { continue; }
                    add(i, middle_from + knot, much * share);
                    add(middle_from + knot, right_from + r, much * share);
                }
            }
        }
        for (m, v) in &s.out {
            for (r, n) in to_right.iter().enumerate() { add(middle_from + m, right_from + r, v * n / by); }
            // From works to works the stream would run back on itself: it is counted, not drawn.
            within += v * into_works / by;
        }
    }

    let mut streams: Vec<(usize, usize, f32)> = streams.into_iter().map(|((a, b), v)| (a, b, v as f32)).collect();
    streams.sort_by(|a, b| b.2.total_cmp(&a.2).then((a.0, a.1).cmp(&(b.0, b.1))));
    let all = streams.len();
    let whole = streams.iter().map(|s| s.2).sum::<f32>() + within as f32;
    let mut drawn = 0.0;
    streams.retain(|s| {
        let keep = drawn < whole * DRAWN;
        if keep { drawn += s.2; }
        keep
    });
    // A knot is as high as what runs through it: the larger of what comes and what goes.
    let through = |k: usize| {
        let (a, b) = streams.iter().fold((0.0f32, 0.0f32), |s, x| (s.0 + if x.1 == k { x.2 } else { 0.0 }, s.1 + if x.0 == k { x.2 } else { 0.0 }));
        a.max(b)
    };
    let knot = |k: usize, name: Said, of: Option<Thing>| FlowKnot { name, pounds: through(k), of };
    let flows = Flowing {
        left: LEFT.iter().enumerate().map(|(i, n)| knot(i, Said::new(*n), None)).collect(),
        middle: middle_names.into_iter().enumerate().map(|(i, (n, of))| knot(middle_from + i, n, of)).collect(),
        right: RIGHT.iter().enumerate().map(|(i, n)| knot(right_from + i, Said::new(*n), None)).collect(),
        all,
        drawn: streams.len(),
        value: if whole > 0.0 { drawn / whole } else { 0.0 },
        streams,
    };
    Plotted { flows, unit: Some(Unit::PoundsAYear), ..Plotted::default() }
}

type Named = (Said, Option<Thing>);

/// The knots in the middle, and to which of them each works belongs. In a town they are its
/// goods, the largest first; in the region the lots of the map of works.
fn knots(ask: &Asking, town: Option<TownId>) -> (Vec<Named>, BTreeMap<WorksId, usize>) {
    let (board, all) = (&ask.sight.board, &ask.sight.facts);
    let runs = |w: &board::WorksLine| !matches!(w.state, WorksState::Gone | WorksState::Rising | WorksState::Derelict | WorksState::Homes) && w.lode.is_none() && !w.makes.is_empty();
    let Some(town) = town else {
        // The lot of mines stands on the left, so the others move up by one.
        let names = (1..6).map(|l| (Said::new(lot_name(l)), None)).collect();
        return (names, board.works.iter().filter(|(_, w)| runs(w)).map(|(id, w)| (id, lot_of(all, w).max(1) - 1)).collect());
    };
    let main = |w: &board::WorksLine| w.makes.iter().max_by(|a, b| a.a_month.total_cmp(&b.a_month)).and_then(|o| all.recipes.get(o.recipe)?.makes.first().map(|m| m.0));
    let here: Vec<(WorksId, GoodId, f64)> = board
        .works
        .iter()
        .filter(|(_, w)| w.town == town && runs(w))
        .filter_map(|(id, w)| {
            let good = main(w)?;
            Some((id, good, w.makes.iter().map(|o| o.a_month.to_f64().0).sum::<f64>() * worth(ask, town, good)))
        })
        .collect();
    let mut by_good: BTreeMap<GoodId, f64> = BTreeMap::new();
    for (_, g, v) in &here { *by_good.entry(*g).or_default() += v; }
    let mut order: Vec<(GoodId, f64)> = by_good.into_iter().collect();
    order.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let shown: Vec<GoodId> = order.iter().take(WORKS_SHOWN).map(|o| o.0).collect();
    let mut names: Vec<Named> = shown.iter().map(|g| (named(Arg::Good(*g)), Some(Thing::Good(*g)))).collect();
    if order.len() > shown.len() { names.push((Said::new("graph.other_works"), None)); }
    let place = |g: GoodId| shown.iter().position(|s| *s == g).unwrap_or(shown.len());
    let of = here.iter().map(|(id, g, _)| (*id, place(*g))).collect();
    (names, of)
}

/// Pounds for one of a good in a town: its price, or what it was, or what making it costs.
fn worth(ask: &Asking, town: TownId, good: GoodId) -> f64 {
    let board = &ask.sight.board;
    if town.index() >= board.wares.rows() { return 0.0; }
    let line = &board.wares[(town, ask.sight.facts.ware(Ware::Good(good)))];
    let cost = || (town.index() < board.costs.rows()).then(|| board.costs[(town, good)].shown.cost).flatten();
    line.went_for().or(line.slow).or_else(cost).map_or(0.0, |p| p.to_f64())
}

/// What fields, woods and beasts give, and what no recipe makes, so that it can come from nowhere else. Timber has recipes, for it is picked out of ruins too.
pub fn grown(all: &facts::Catalogue) -> BTreeSet<GoodId> {
    let mut grown: BTreeSet<GoodId> = all.crops.iter().flat_map(|c| c.1.gives.iter().map(|g| g.0)).chain(all.good(facts::load::TIMBER)).collect();
    grown.extend(all.herds.iter().flat_map(|h| h.1.leaves().chain([h.1.good])));
    grown.extend(all.goods.ids().filter(|g| all.find.made_by.get(*g).is_none_or(|r| r.is_empty())));
    grown
}

fn sums(ask: &Asking, only: Option<TownId>, knots: &BTreeMap<WorksId, usize>) -> Vec<Sums> {
    let (board, all) = (&ask.sight.board, &ask.sight.facts);
    let mut goods = vec![Sums::default(); all.goods.len()];
    let grown = grown(all);

    // Out of works and into them.
    let mut by_works: BTreeMap<(TownId, GoodId), f64> = BTreeMap::new();
    for (id, w) in board.works.iter() {
        if only.is_some_and(|t| t != w.town) || matches!(w.state, WorksState::Gone | WorksState::Rising) { continue; }
        let knot = knots.get(&id).copied();
        for o in &w.makes {
            let Some(r) = all.recipes.get(o.recipe) else { continue };
            let Some(main) = r.makes.first() else { continue };
            let runs = o.a_month.a_year().0 / main.1.max(1e-12);
            for (g, n) in &r.makes {
                let v = runs * n * worth(ask, w.town, *g);
                *by_works.entry((w.town, *g)).or_default() += v;
                match knot {
                    Some(k) => *goods[g.index()].out.entry(k).or_default() += v,
                    None => goods[g.index()].mines += v,
                }
            }
            if let Some(k) = knot {
                for (g, n) in &r.takes { *goods[g.index()].into.entry(k).or_default() += runs * n * worth(ask, w.town, *g); }
            }
        }
    }
    // What the market saw of each good, and what is left when the works are taken off.
    for (t, _) in board.towns_alive().filter(|(t, _)| only.is_none_or(|o| o == *t) && t.index() < board.wares.rows()) {
        for g in all.goods.ids() {
            let ware = all.ware(Ware::Good(g));
            let line = &board.wares[(t, ware)];
            let used = ask.sight.used(ware, line);
            if !(line.made.is_some() || used.is_some() || line.came.is_some() || line.went.is_some()) { continue; }
            let each = worth(ask, t, g);
            let s = &mut goods[g.index()];
            let rest = (line.made.a_year().0 * each - by_works.get(&(t, g)).copied().unwrap_or(0.0)).max(0.0);
            if grown.contains(&g) { s.land += rest; } else { s.home += rest; }
            s.used += used.a_year().0 * each;
            s.came += line.came.a_year().0 * each;
            s.went += line.went.a_year().0 * each;
        }
    }
    goods
}
