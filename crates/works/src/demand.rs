//! Who would buy, and what a price would be once everything that is rising stands.
//!
//! This is what keeps five mills from being founded for one mill's worth of cloth, and
//! works from multiplying while people starve. Whoever thinks of founding something counts
//!
//! * what is bought now in the towns within reach, and what was lacking there;
//! * what the works there have lately been **able** to make, for as long as the price still
//!   pays them a run: an old mill with its plant paid for is a stubborn rival, and one that
//!   gets no wheat or cannot pay its hands is none;
//! * what is being built, for as much of it as will come within a year;
//!
//! and only then what is left for them. The same sum serves a founder, a works that thinks
//! of growing, and one that thinks of making for itself what it buys.

use crate::Works;
use crate::given::*;
use crate::memory::*;
// Also a line on the ground, in `base`. Here it is a plant.
use crate::memory::Line;
use crate::sums::*;
use base::calendar::DAYS_IN_YEAR;
use base::*;
use board::{Look, ProjectState, WareLine};
use market::Habit;

/// A town where a good could be sold.
#[derive(Clone, Debug)]
pub struct Outlet {
    pub town: TownId,
    /// What it fetches there, and what it costs to bring a measure there.
    pub price: f64,
    pub way: f64,
    /// Measures a month that would be bought there, and the price at which: what is used now
    /// and what was lacking, at the old cost before a shortage drove the price up.
    pub wants: f64,
    pub at: f64,
    /// Works there, and those on the way: pounds a run costs them for a measure, and
    /// measures a month they could make.
    pub makers: Vec<(f64, f64)>,
    /// Measures a month from kitchens, fields and far away.
    pub others: f64,
}

/// Every outlet that somebody in one town thinks of, their own first.
#[derive(Clone, Debug, Default)]
pub struct Buyers {
    pub outlets: Vec<Outlet>,
    bends: f64,
    others_bend: f64,
}

impl Buyers {
    /// The best that is paid now, less the way there.
    pub fn best(&self) -> f64 {
        self.outlets.iter().filter(|o| o.wants > 0.0).map(|o| o.price - o.way).fold(0.0, f64::max)
    }

    /// Measures a month that nobody would bring to market if a measure cost so much here.
    pub fn room(&self, at: f64) -> f64 {
        let mut room = 0.0;
        for (n, o) in self.outlets.iter().enumerate() {
            if o.price <= 0.0 { continue; }
            let there = (at + o.way).max(1e-9);
            // Nobody sends goods where they cost more than what is there.
            if n > 0 && there >= o.price { continue; }
            let wants = o.wants * maths::pow(there / o.at.max(1e-9), -self.bends);
            let others = o.others * maths::pow(there / o.price, self.others_bend);
            let makers: f64 = o
                .makers
                .iter()
                .map(|(cost, most)| if *cost <= 0.0 { *most } else { most * maths::ease(cost * 0.97, cost * 1.03, there) })
                .sum();
            let left = wants - others - makers;
            // What the makers at home have too much goes the same ways.
            room += if n == 0 { left } else { left.max(0.0) };
        }
        room
    }

    /// What a measure would still fetch here if so many more came each month. Never more
    /// than now: nobody counts on a price rising.
    pub fn left(&self, more: f64) -> f64 {
        let now = self.best();
        if now <= 0.0 || self.room(now) >= more { return now; }
        let (mut lo, mut hi) = (0.0, now);
        for _ in 0..24 {
            let mid = (lo + hi) / 2.0;
            if self.room(mid) >= more { lo = mid } else { hi = mid }
        }
        lo
    }
}

/// The towns a maker in one town thinks of, the nearest first, itself at the head.
pub fn reach(look: &Look, town: TownId) -> Vec<TownId> {
    let mut near: Vec<(f64, TownId)> = look
        .board
        .routes
        .get(town)
        .map(|r| {
            r.loads
                .iter()
                .filter(|(id, _)| *id != town && look.board.towns.get(*id).is_some_and(|t| t.gone.is_none()))
                .filter_map(|(id, way)| way.as_ref().map(|w| (w.tonne, id)))
                .collect()
        })
        .unwrap_or_default();
    near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    near.truncate(look.given(&BUYERS_SEEN) as usize);
    std::iter::once(town).chain(near.into_iter().map(|n| n.1)).collect()
}

/// Everybody who would buy a good made in the first of these towns. `but` is a works that
/// is not to be counted as a rival, since it is the one that asks.
pub fn buyers(all: &Works, look: &Look, mind: &Habit, towns: &[TownId], good: GoodId, but: Option<WorksId>) -> Buyers {
    let mut out = Buyers { outlets: Vec::with_capacity(towns.len()), bends: look.given(&BENDS), others_bend: look.given(&OTHERS_BEND) };
    let home = towns[0];
    let travels = look.facts.goods[good].travels != facts::Travels::Never;
    for (n, town) in towns.iter().enumerate() {
        if n > 0 && !travels { break; }
        let line = good_line(look, *town, good);
        let lacking = lacking(look, &line, good);
        let price = match expects(look, mind, *town, good, None) {
            Some(p) if line.price.is_some() => p,
            // Nobody sells it, but somebody stood there and asked for it.
            _ if lacking > 0.0 => line.turned_away.map_or(0.0, Price::to_f64),
            _ => 0.0,
        };
        // How much was lacking is known for the price before it climbed. Set beside the high
        // price it would count the same want twice.
        let at = if line.price.is_some() && lacking > 0.0 { line.slow.map_or(price, |s| s.to_f64().min(price)) } else { price };
        let way = if n == 0 { 0.0 } else { cost::carriage(look, home, *town, good).unwrap_or(f64::INFINITY) };
        let makers = makers(all, look, *town, good, but);
        if n > 0 && (price <= 0.0 || !way.is_finite() || way >= price) { continue; }
        let made: f64 = made_there(all, look, *town, good);
        let from_home = if n == 0 { 0.0 } else { sent(look, good, home, *town) };
        let used = (line.sold - line.went).to_f64().max(0.0);
        out.outlets.push(Outlet { town: *town, price, way, wants: used + lacking, at, makers, others: (used - made - from_home).max(0.0) });
    }
    out
}

/// Measures a month that another maker could sell because they were lacking.
///
/// What is eaten or used up is wanted again every week. What lasts is wanted once: somebody
/// who waits for fifteen looms asks for the same fifteen every week, and an order that was
/// not filled is not added to the next (design page 10). So such a want is taken for one
/// order that is filled in the course of a year, and for the few that will wear out.
pub fn lacking(look: &Look, line: &WareLine, good: GoodId) -> f64 {
    let much = line.lacking().to_f64();
    let Some(years) = lasts(look, good) else { return much };
    much / WEEKS_IN_MONTH / 12.0 * (1.0 + 1.0 / years)
}

/// How many years a good serves, if it is something that is bought once and kept: what a
/// home keeps, and what goes into walls, machines and carriages and into nothing else.
fn lasts(look: &Look, good: GoodId) -> Option<f64> {
    let g = &look.facts.goods[good];
    if g.lasts_years >= 1.0 { return Some(g.lasts_years); }
    let used_up = quick(g) || g.burns.is_some() || !g.serves.is_empty() || look.facts.find.used_by[good].iter().any(|r| of(&look.facts.recipes[*r].takes, good) > 0.0);
    (!used_up).then(|| look.given(&HORIZON))
}

/// Works in a town that make a good, and plants on their way: what a run costs them, and
/// measures a month beyond what they use themselves.
fn makers(all: &Works, look: &Look, town: TownId, good: GoodId, but: Option<WorksId>) -> Vec<(f64, f64)> {
    let facts = look.facts;
    let mut out = Vec::new();
    let use_ = look.given(&USE);
    for id in all.works_in(town) {
        if Some(*id) == but { continue; }
        let w = &all.works[*id];
        let mut inside = w.shelf(good).map_or(0.0, |s| w.shelves[s].need) * WEEKS_IN_MONTH;
        for l in &w.lines {
            let amount = of(&facts.recipes[l.recipe].makes, good);
            if amount <= 0.0 { continue; }
            // Not its size, but what its inputs, its hands and its coin have let it do of late.
            let most = l.most(facts) * amount * WEEKS_IN_MONTH * use_ * l.able * lit_again(look, w, l);
            let own = inside.min(most);
            inside -= own;
            // Whoever makes it beside something else makes it whatever it fetches, but no
            // more of it than of the other.
            let main = l.main(facts) == good;
            let could = if main { most - own } else { l.runs * amount * WEEKS_IN_MONTH };
            // A plant that stands cold is lit again a little later than another stops.
            let cost = if !main { 0.0 } else { l.sum.each * if l.cold.is_some() { look.given(&LIGHT_AGAIN) } else { 1.0 } };
            if could > 0.0 { out.push((cost, could)); }
        }
        for c in &w.coming {
            let r = &facts.recipes[c.recipe];
            let comes = match c.project {
                Some(p) => within_a_year(look, p),
                // Still on paper: as long as it takes to build, from the day it was thought of.
                None => {
                    let b = &facts.builds[c.build];
                    let left = b.months * facts::Grows::Edge.at(c.size) * DAYS_IN_YEAR as f64 / 12.0 - (look.day - c.since) as f64;
                    in_a_year(left)
                }
            };
            out.push((0.0, of(&r.makes, good) * r.runs_a_year * c.size / 12.0 * use_ * comes));
        }
    }
    for (t, recipe, size) in &all.others_rising {
        if *t != town { continue; }
        let r = &facts.recipes[*recipe];
        out.push((0.0, of(&r.makes, good) * r.runs_a_year * size / 12.0 * use_));
    }
    out.retain(|m| m.1 > 0.0);
    out
}

/// How much of a rival a cold plant still is. Its owner may light it any year, but the hands
/// have gone and the coin with them, and every year it is less likely. One that the player
/// has closed is none.
fn lit_again(look: &Look, w: &Workplace, l: &Line) -> f64 {
    match l.cold {
        None => 1.0,
        Some(_) if w.shut => 0.0,
        Some(since) => (1.0 - look.day.years_since(since) / look.given(&RUIN_YEARS).max(1.0)).clamp(0.0, 1.0),
    }
}

/// Which part of a building will come within a year, as far as anybody can see. One that has
/// stopped brings nothing until it goes on.
pub fn within_a_year(look: &Look, project: ProjectId) -> f64 {
    match look.board.projects.get(project) {
        Some(p) if matches!(p.state, ProjectState::Waiting | ProjectState::Rising) => in_a_year((p.ready - look.day) as f64),
        Some(p) if p.state == ProjectState::Finished => 1.0,
        _ => 0.0,
    }
}

/// Of something that will be ready in so many days, the part that is done within a year.
fn in_a_year(days: f64) -> f64 { (DAYS_IN_YEAR as f64 / days.max(1.0)).min(1.0) }

/// Measures a month that the works of a town really make of a good.
fn made_there(all: &Works, look: &Look, town: TownId, good: GoodId) -> f64 {
    all.works_in(town)
        .iter()
        .map(|id| {
            let w = &all.works[*id];
            let need = w.shelf(good).map_or(0.0, |s| w.shelves[s].need);
            (w.makes_a_week(good, look.facts) - need).max(0.0)
        })
        .sum::<f64>()
        * WEEKS_IN_MONTH
}

/// Measures a month that go from one town to another now.
fn sent(look: &Look, good: GoodId, from: TownId, to: TownId) -> f64 {
    let flows = &look.board.flows;
    let at = flows.partition_point(|f| (f.good, f.from, f.to) < (good, from, to));
    flows.get(at).filter(|f| f.good == good && f.from == from && f.to == to).map_or(0.0, |f| f.a_month.to_f64())
}

/// Is a good to be had by somebody who works here: for sale in the town, or in one that
/// merchants would fetch it from?
pub fn to_be_had(look: &Look, towns: &[TownId], good: GoodId) -> bool {
    let travels = look.facts.goods[good].travels != facts::Travels::Never;
    towns.iter().enumerate().any(|(n, t)| {
        if n > 0 && !travels { return false; }
        let w = good_line(look, *t, good);
        w.price.is_some() || w.offered.is_some() || (n == 0 && w.stored.is_some())
    })
}

/// What a good that nobody sells yet might fetch, and how much of it in a month, from what
/// it would stand in for.
///
/// Nobody can ask buyers about something they have never seen. A founder looks at what
/// people pay now for the same want, or what a works would save that could use it, and
/// supposes that a small part of them will try it (design page 10, "How a new good
/// begins").
pub fn instead_of(look: &Look, mind: &Habit, towns: &[TownId], good: GoodId, deep: u8) -> Option<(f64, f64)> {
    let facts = look.facts;
    let g = &facts.goods[good];
    let town = towns[0];
    let share = look.given(&NEW_SHARE);
    // What it needs beside it has to be there already: no lamp without a wire.
    if g.needs_at_home.iter().any(|n| !to_be_had(look, towns, *n)) { return None; }
    let mut best: Option<(f64, f64)> = None;
    let mut better = |price: f64, month: f64| {
        if price > 0.0 && month > 0.0 && best.is_none_or(|b| price * month > b.0 * b.1) { best = Some((price, month)); }
    };
    let years = |g: &facts::Good| g.lasts_years.max(1.0);
    let running: f64 = g.uses.iter().map(|(x, a)| a * cost::to_have(look, town, *x).unwrap_or(f64::INFINITY)).sum::<f64>() * years(g);
    let mut worth = 0.0;
    let mut spent = 0.0;
    for (want, units) in &g.serves {
        // The cheapest that serves the same want here, by the unit.
        let mut cheapest = f64::INFINITY;
        for other in facts.find.serves[*want].iter().filter(|o| **o != good) {
            let Some(price) = expects(look, mind, town, *other, None) else { continue };
            let o = &facts.goods[*other];
            let gives = of(&o.serves, *want) * years(o);
            if gives > 0.0 { cheapest = cheapest.min(price / gives); }
            spent += price * towns.iter().map(|t| good_line(look, *t, *other).sold.to_f64()).sum::<f64>();
        }
        if cheapest.is_finite() { worth += cheapest * units * years(g); }
    }
    if worth > running { better(worth - running, share * spent / worth); }

    // As something that goes into other things: what a run could pay for it.
    if deep > 0 {
        for recipe in facts.find.used_by[good].iter().take(12) {
            let Some(_) = plant_for(look, town, *recipe) else { continue };
            let r = &facts.recipes[*recipe];
            let amount = of(&r.takes, good);
            if amount <= 0.0 { continue; }
            let main = r.main();
            let (price, month) = match expects(look, mind, town, main, None) {
                Some(p) => (p, towns.iter().map(|t| good_line(look, *t, main).sold.to_f64()).sum::<f64>() * share),
                None => match instead_of(look, mind, towns, main, deep - 1) {
                    Some(x) => x,
                    None => continue,
                },
            };
            let Some(run) = run_of(look, town, *recipe, 1.0, r.runs_a_year, None, None, mind.patience, 0.0, false) else { continue };
            let own = cost::to_have(look, town, good).unwrap_or(0.0) * amount;
            let could = (price * r.makes[0].1 - (run.whole - own)) / amount;
            better(could, month * amount / r.makes[0].1);
        }
    }
    best
}

/// Buyers of a good that nobody sells yet, by such a guess.
pub fn new_buyers(look: &Look, town: TownId, price: f64, month: f64) -> Buyers {
    Buyers {
        outlets: vec![Outlet { town, price, way: 0.0, wants: month, at: price, makers: Vec::new(), others: 0.0 }],
        bends: look.given(&BENDS),
        others_bend: look.given(&OTHERS_BEND),
    }
}
