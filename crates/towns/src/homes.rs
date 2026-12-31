//! Which homes can be built here, what each costs to build, to keep and to live in.
//!
//! Nothing says which house belongs to which country. A home is dear or cheap by what is
//! quarried, felled and fired near by; it is warm or cold by how much it leaks and how
//! dear fuel is; and in a hot land it is cool by its heavy walls, where the nights are
//! cool, or by the wind that goes through it, where they are not. So thick clay walls
//! stand in the desert, posts and thatch in the rainforest and brick on the clay of a cool
//! plain, and nobody wrote that down.

use crate::carting;
use crate::given::*;
use crate::memory::Town;
use base::*;
use board::Look;
use facts::{Build, BuildKind, Catalogue};
use land::{Land, Tract};
use serde::{Deserialize, Serialize};

/// One kind of house at one height, as the builders of a town reckon it. Pounds; on the
/// first day, when nothing has a price, hours of work.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Home {
    pub build: BuildId,
    pub storeys: u8,
    pub rooms: f32,
    /// Ground under it and round it, and the part under its walls.
    pub plot_m2: f32,
    pub floor_m2: f32,
    pub cost: f32,
    /// To mend it for a year.
    pub keep: f32,
    /// To keep one of its rooms warm in winter and bearable in summer, for a year, less what its
    /// people grow behind it.
    pub warm: f32,
    pub years: f32,
    pub months: f32,
    pub steepest: f32,
    pub wall: Option<MaterialId>,
    /// Metres of street that it takes.
    pub front_m: f32,
}

impl Home {
    pub fn front_m(&self) -> f64 { self.front_m as f64 }
    /// How far the plots of a street of such houses reach back, with what lies behind them: a
    /// path, a drain, a ditch. Nobody lays one house's back wall against another's.
    pub fn deep_m(&self) -> f64 {
        const BEHIND_M: f64 = 7.0;
        const LEAST_M: f64 = 25.0;
        (self.plot_m2 as f64 / self.front_m() + BEHIND_M).max(LEAST_M)
    }
    /// What a year of it costs whoever builds it and whoever lives in it, all together, for
    /// each room, at so much for waiting.
    pub fn a_year(&self, rate: f64) -> f64 {
        (self.cost as f64 / maths::annuity(rate, self.years as f64) + self.keep as f64) / self.rooms as f64 + self.warm as f64
    }
}

/// Months of a usual year.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sky { pub warmth: [f64; 12], pub rain: [f64; 12] }

impl Sky {
    pub fn of(t: &Tract) -> Sky { Sky { warmth: t.warmth_c.map(|c| c as f64), rain: t.rain_mm.map(|r| r as f64) } }
    pub fn at(land: &Land, at: Spot) -> Sky {
        land.tract_at(at).map_or(Sky { warmth: [10.0; 12], rain: [60.0; 12] }, |t| Sky::of(&land.tracts[t]))
    }

    /// Gigajoules a year that keep a room warm, and degrees too hot, added up over the
    /// months.
    pub fn asks(&self, leaks: f64, weighs_t_m2: f64, g: &Givens) -> (f64, f64) {
        const MONTH_S: f64 = rate::YEAR * 86_400.0 / rate::MONTHS_IN_YEAR;
        let holds = weighs_t_m2 / (weighs_t_m2 + g.get(&HOLDS_T_M2));
        let airy = leaks / (leaks + 1.0);
        let (mut gj, mut hot) = (0.0, 0.0);
        for m in 0..12 {
            let t = self.warmth[m];
            gj += (g.get(&WARM_C) - t).max(0.0) * MONTH_S * g.get(&ROOM_LOSES) * leaks * g.get(&HEATED) / 1.0e9;
            // Dry air lets the ground cool at night. Heavy walls bring some of that cool
            // into the day, and light ones let the wind take the heat of the roof.
            let swing = g.get(&SWING_WET_C) + g.get(&SWING_DRY_C) * (1.0 - (self.rain[m] / 100.0).min(1.0));
            let roof = g.get(&SUN_C) * (1.0 - airy);
            let noon = t + swing / 2.0 * (1.0 - holds) - holds * swing / 4.0 + roof;
            let night = t - swing / 2.0 * (1.0 - holds / 2.0) + roof;
            hot += ((noon - g.get(&HOT_DAY_C)).max(0.0) + (night - g.get(&HOT_NIGHT_C)).max(0.0)) / 2.0;
        }
        (gj, hot)
    }
}

/// What living in a house costs beside its rent: pounds for a gigajoule that stays in the
/// room, and for a room one degree too hot over a month. And what an hour is worth.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Comfort { pub gj: f64, pub hot: f64, pub hour: f64 }

/// What people give more for in a house than for one that has it not: daylight, a dry wall, current;
/// and the year in which each was found out. What a house of two storeys waits for is wanted by those
/// who live in it, and what only tall ones wait for by those who build them. So an idea counts if
/// more than one kind of low house waits for it.
fn sought(all: &Catalogue) -> Vec<(IdeaId, i32)> {
    let mut wait: Vec<IdeaId> = all.builds.iter().filter(|(_, b)| is_home(b) && b.storeys[1] <= 3).flat_map(|(_, b)| { let mut k = b.knows.clone(); k.sort_unstable(); k.dedup(); k }).collect();
    wait.sort_unstable();
    wait.chunk_by(|a, b| a == b).filter(|c| c.len() > 1).map(|c| (c[0], all.ideas[c[0]].year)).collect()
}

/// What those who live in a house of a kind give for all of that which it has. It has what is known
/// there and was found out before the newest thing it waits for itself: a tower that waits for lifts
/// and concrete has large panes and current as well, though its entry in the facts names only what
/// it could not stand without.
fn better(all: &Catalogue, b: &Build, sought: &[(IdeaId, i32)], comfort: Comfort, g: &Givens) -> f64 {
    let Some(newest) = b.knows.iter().map(|i| all.ideas[*i].year).max() else { return 0.0 };
    sought.iter().filter(|s| s.1 <= newest).count() as f64 * g.get(&BETTER_HOURS) * comfort.hour
}

/// What it costs a year that a house can burn, where houses stand close: the fire in one is the
/// fire in all of them. Walls of timber and a roof of straw each bear half of it.
fn fire(all: &Catalogue, b: &Build, cost: f64, g: &Givens) -> f64 {
    let burns = |p: &facts::BuildPart| p.ways.first().is_some_and(|w| {
        let t = |good: GoodId, n: f64| all.goods[good].weight_t * n;
        let (whole, wood) = w.goods.iter().fold((0.0, 0.0), |s, (g, n)| (s.0 + t(*g, *n), s.1 + if all.goods[*g].burns.is_some() { t(*g, *n) } else { 0.0 }));
        wood > 0.5 * whole
    });
    let roof = b.parts.iter().filter(|p| p.name.contains("cover")).any(burns);
    let walls = b.parts.first().is_some_and(burns);
    cost * g.get(&BURNT) * 0.5 * (roof as u8 + walls as u8) as f64
}

/// What the garden of a house is worth to those who live in it, a year: cabbages, a pig, and
/// a place to sit. It is why a cottage in the fields has one and a terrace in town, where the
/// ground would cost more than the cabbages, has none. The higher one lives above it the less
/// it is worth.
fn garden(b: &Build, storeys: u32, comfort: Comfort, g: &Givens) -> f64 {
    // As much as those who live there can dig.
    let dug = b.yard_m2.min(b.rooms * g.get(&GARDEN_M2));
    let near = if storeys <= 3 { 1.0 } else { 0.2 };
    dug * near * g.get(&GARDEN_HOURS) * comfort.hour
}

/// Heights to choose among: the fewest storeys a house is built with, the most, and between.
fn heights(b: &Build) -> impl Iterator<Item = u32> {
    let lo = b.storeys[0].max(1);
    let hi = b.storeys[1].max(lo);
    let mid = (lo + hi) / 2;
    [Some(lo), (mid > lo).then_some(mid), (hi > mid && hi > lo).then_some(hi)].into_iter().flatten()
}

/// The facts give a house at its usual height, the middle of its storeys. More storeys are
/// more of the same on the same ground, and each is a little dearer than the one below.
pub(crate) fn times(b: &Build, storeys: u32) -> f64 {
    let lo = b.storeys[0].max(1) as f64;
    let hi = (b.storeys[1] as f64).max(lo);
    storeys as f64 / ((lo + hi) / 2.0)
}

/// Metres of a street that a house of a kind takes. What is put into old walls takes none.
pub(crate) fn front_of(b: &Build) -> f64 { if b.within { 0.0 } else { land::plot_of(b).front_m } }

/// Rooms in one house of a kind at a height.
pub(crate) fn rooms_in(all: &Catalogue, build: BuildId, storeys: u8) -> f64 { cost::rooms_in(all, build, storeys) }

#[allow(clippy::too_many_arguments)]
fn at_heights(out: &mut Vec<Home>, all: &Catalogue, id: BuildId, b: &Build, cost: f64, keep: f64, wall: Option<MaterialId>, sought: &[(IdeaId, i32)], sky: &Sky, comfort: Comfort, close: bool, g: &Givens) {
    let (gj, hot) = sky.asks(b.leaks_warmth, b.weighs_t_m2, g);
    let front_m = land::plot_of(b).front_m as f32;
    let better = better(all, b, sought, comfort, g);
    let fire = if close { fire(all, b, cost, g) / b.rooms.max(0.5) } else { 0.0 };
    for storeys in heights(b) {
        let n = times(b, storeys);
        let dearer = 1.0 + g.get(&STOREY_DEARER) * (storeys - b.storeys[0].max(1)) as f64;
        out.push(Home {
            build: id,
            storeys: storeys.min(255) as u8,
            rooms: (b.rooms * n) as f32,
            plot_m2: (b.floor_m2 + b.yard_m2).max(1.0) as f32,
            floor_m2: b.floor_m2 as f32,
            cost: (cost * n * dearer) as f32,
            keep: (keep * n * dearer) as f32,
            warm: (gj * comfort.gj + hot * comfort.hot - garden(b, storeys, comfort, g) / (b.rooms * n).max(1.0) - better + fire) as f32,
            years: walls_last(all, b, wall) as f32,
            months: b.months as f32,
            steepest: b.steepest as f32,
            wall,
            front_m,
        });
    }
}

/// Goods that are laid in one house of a kind and a height, as it would be built in a town today: all for which a site has to wait. What the builders'
/// machines wear out and burn, and what their teams eat, is on the bill as well, and nobody waits for it: where it is not to be had hands do that work
/// (`building`, `Stage`). While it was counted nobody began a log cabin where no oats were for sale, and one builder went home since the next
/// windmill was 647 months off.
pub(crate) fn takes(look: &Look, town: TownId, build: BuildId, storeys: u8) -> Vec<(GoodId, f64)> {
    let Some(b) = look.facts.builds.get(build) else { return Vec::new() };
    let Some(bill) = cost::build(look, town, build, times(b, storeys.max(1) as u32)) else { return Vec::new() };
    let laid = |good: GoodId| b.parts.iter().flat_map(|p| &p.ways).any(|w| w.goods.iter().any(|g| g.0 == good));
    let worn = |good: GoodId| bill.hired.iter().filter(|h| h.machine == good).map(|h| h.worn).sum::<f64>();
    bill.goods.iter().filter(|g| laid(g.0)).map(|(g, n)| (*g, n - worn(*g))).filter(|g| g.1 > 0.0).collect()
}

/// Years until a house has to be built anew. The walls are written first; when they are
/// through the house is.
pub(crate) fn walls_last(all: &Catalogue, b: &Build, wall: Option<MaterialId>) -> f64 {
    let Some(p) = b.parts.first() else { return 60.0 };
    p.ways.iter().find(|w| w.material == wall).or(p.ways.first()).map_or(p.years, |w| cost::lasts(all, p, w)).max(10.0)
}

/// A house of its own that somebody would build to let. What is put into old walls is reckoned where those stand (`lofts`).
fn is_home(b: &Build) -> bool { b.kind == BuildKind::Home && b.rooms > 0.0 && !b.within && !b.for_oneself }

/// Every home that is known in a town and can be had there, at the prices of the place.
pub(crate) fn known(look: &Look, town: TownId, sky: &Sky, comfort: Comfort) -> Vec<Home> {
    let mut out = Vec::new();
    let sought: Vec<_> = sought(look.facts).into_iter().filter(|s| knows(look, town, s.0)).collect();
    for (id, b) in look.facts.builds.iter().filter(|(_, b)| is_home(b)) {
        if !b.knows.iter().all(|i| knows(look, town, *i)) { continue; }
        let Some(bill) = cost::build(look, town, id, 1.0) else { continue };
        if bill.coin <= 0.0 { continue; }
        let wall = bill.made_of.iter().find_map(|m| m.1.material);
        at_heights(&mut out, look.facts, id, b, bill.coin, bill.upkeep.0, wall, &sought, sky, comfort, true, look.givens);
    }
    out
}

/// A flat put into walls that were made for something else, as it stands and as somebody reckons with it who thinks of one: with what it takes to keep up, and as warm as the
/// usual room. For the plots in a street it is none (`known`), and it takes no metre of its front.
pub(crate) fn flat(look: &Look, build: BuildId, bill: &cost::Bill, usual_warm: f32) -> Home {
    let b = &look.facts.builds[build];
    Home {
        build, storeys: b.storeys[0].max(1) as u8, rooms: b.rooms as f32, plot_m2: 0.0, floor_m2: b.floor_m2 as f32, cost: bill.coin as f32, keep: bill.upkeep.0 as f32, warm: usual_warm,
        years: look.given(&OLD_WALLS) as f32, months: b.months as f32, steepest: 0.0, wall: None, front_m: 1.0,
    }
}

/// What a house that stands in a street or a lane of a town takes and is worth to those who live in it: that of its kind and height which its builders would put up today, or the
/// nearest to it that they know; and for flats in old walls, which nobody puts on a plot, those flats. None for a kind that is built here no more, and for a hut that a family put up for itself.
pub(crate) fn standing(look: &Look, town: TownId, t: &Town, build: BuildId, storeys: u8, lane: bool) -> Option<Home> {
    let known = t.homes.iter().find(|x| x.build == build && x.storeys == storeys).or_else(|| t.homes.iter().find(|x| x.build == build));
    known.copied().or_else(|| {
        look.facts.builds.get(build).filter(|b| b.within)?;
        Some(flat(look, build, &cost::build(look, town, build, 1.0)?, if lane { t.lane_warm } else { t.usual_warm }))
    })
}

/// A town founded today has no line on the board of what is known yet.
pub(crate) fn knows(look: &Look, town: TownId, idea: IdeaId) -> bool {
    town.index() < look.board.known.rows() && idea.index() < look.board.known.columns() && look.board.knows(town, idea)
}

/// Homes of a year before there was any price, reckoned in hours of work by what was known
/// then. Whatever the rock under the tract gives needs no cart. `close` says that they stand side
/// by side, as in a town.
pub(crate) fn of_old(all: &Catalogue, hours: &[f64], knew: &dyn Fn(IdeaId) -> bool, t: &Tract, sky: &Sky, close: bool, g: &Givens) -> Vec<Home> {
    let known = |ideas: &[IdeaId]| ideas.iter().all(|i| knew(*i));
    let near = all.rocks.get(t.rock).and_then(|r| r.good);
    // Beside its making a tonne has to be brought from some miles away.
    let brought = carting::least(all, hours, knew, g).km * 8.0;
    let of = |good: GoodId, n: f64| {
        let own = hours[good.index()];
        n * if Some(good) == near { own } else { own + brought * all.goods[good].weight_t }
    };
    let comfort = Comfort { gj: hours_for_heat(all, hours), hot: g.get(&HOT_HOURS) * g.get(&CHORE_WORTH), hour: 1.0 };
    // Whatever was found out before something that is known is known.
    let sought = sought(all);
    let mut out = Vec::new();
    for (id, b) in all.builds.iter().filter(|(_, b)| is_home(b) && known(&b.knows)) {
        let (mut cost, mut keep) = (b.hours.iter().map(|h| h.hours).sum::<f64>(), 0.0);
        let mut wall = None;
        let mut whole = true;
        for p in &b.parts {
            // What costs least for each year that it lasts, and not what costs least today
            // (treaty 40): that is how a village comes to be of stone.
            let mut best: Option<(f64, f64, f64, Option<MaterialId>)> = None;
            for w in p.ways.iter().filter(|w| known(&w.knows)) {
                let h = w.goods.iter().map(|x| of(x.0, x.1)).sum::<f64>() + w.hours.iter().map(|h| h.hours).sum::<f64>();
                let years = cost::lasts(all, p, w).max(1.0);
                let a_year = h / maths::annuity(g.get(&cost::WAITING), years);
                if best.is_none_or(|b| a_year < b.0) { best = Some((a_year, h, years, w.material)); }
            }
            let Some((_, h, years, material)) = best else { whole = p.ways.is_empty(); if whole { continue } else { break } };
            cost += h;
            keep += h / years;
            if wall.is_none() { wall = material; }
        }
        if whole { at_heights(&mut out, all, id, b, cost, keep, wall, &sought, sky, comfort, close, g); }
    }
    out
}

/// Hours of work in a gigajoule that stays in the room, by the cheapest thing to burn.
fn hours_for_heat(all: &Catalogue, hours: &[f64]) -> f64 {
    warm_goods(all).map(|(g, gj)| hours[g.index()] / gj).fold(f64::INFINITY, f64::min).min(1.0e3)
}

/// Goods that warm a room, and gigajoules of one measure that stay in it.
fn warm_goods(all: &Catalogue) -> impl Iterator<Item = (GoodId, f64)> + '_ {
    let want = all.want("warmth");
    all.goods.iter().filter_map(move |(id, g)| {
        let gj: f64 = g.serves.iter().filter(|s| Some(s.0) == want).map(|s| s.1).sum();
        (gj > 0.0).then_some((id, gj))
    })
}

/// Pounds for a gigajoule that stays in the room, by the cheapest fuel sold in the town.
/// `hour` is what an hour of common work is paid.
pub(crate) fn comfort(look: &Look, town: TownId, hour: f64) -> Comfort {
    let mut gj = f64::INFINITY;
    for (g, warms) in warm_goods(look.facts) {
        let seen = look.board.seen(town, look.facts.ware(facts::Ware::Good(g)));
        // What it has cost for years: nobody builds a house for one cold winter.
        if let Some(p) = seen.slow.or(seen.last) { gj = gj.min(p.to_f64() / warms); }
    }
    // Where no fuel is sold people fetch it from the woods with their own hands.
    let own = look.given(&FETCHED_HOURS) * hour * look.given(&CHORE_WORTH);
    Comfort { gj: gj.min(own), hot: look.given(&HOT_HOURS) * hour * look.given(&CHORE_WORTH), hour }
}
