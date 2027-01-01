//! Mines, pits and wells (design page 14).
//!
//! A mine takes its best and nearest ore first. What is near its shaft goes, the workings
//! follow the bed down, and every metre deeper costs more, until the next tonne costs more
//! than it brings. Then the mine closes with ore still in it, and opens again if the price
//! rises or somebody knows a better way down. Which way of digging belongs to a depth and a
//! richness, `facts` says.
//!
//! **The ground remembers.** What was dug near a spot is gone for whoever comes after, so
//! every place that was ever dug, a mine or a village's own pits, counts for all that are
//! within reach of it ([`Workings`]). A mine that has closed keeps its hole, its tip and its
//! name for as long as there is ore under it.

use crate::Works;
use crate::given::*;
use crate::memory::*;
// Also a line on the ground, in `base`. Here it is a plant.
use crate::memory::Line;
use crate::sums::*;
use base::*;
use board::{Look, Tray};
use facts::Worked;
use facts::load::{suits, way_name};
use land::GroundAct;
use rayon::prelude::*;

/// Everything that was ever brought up from each bed, and where. Made afresh every morning. Not from heaps: they are no deeper for having been dug ([`next_ore`]).
#[derive(Clone, Debug, Default)]
pub struct Workings { all: Vec<(BedId, Spot, f64)> }

impl Workings {
    pub fn of(all: &Works, land: &land::Land) -> Workings {
        let mines = all.works.rows().par_iter().filter_map(|w| w.lode.map(|l| (l.bed, w.at, l.dug_t)));
        let own = all.commons.par_iter().map(|c| (c.bed, c.at, c.lode.dug_t));
        let mut all: Vec<(BedId, Spot, f64)> = mines.chain(own).filter(|x| x.2 > 0.0 && land.beds[x.0].heap.is_none()).collect();
        // The order is that of the works, whatever order they were found in.
        all.par_sort_by_key(|x| x.0);
        Workings { all }
    }

    /// What was dug before the first day.
    pub fn of_old(opening: &board::Opening) -> Workings {
        let mut all: Vec<(BedId, Spot, f64)> = opening.dug.iter().map(|d| (d.bed, d.at, d.tonnes.iter().map(|t| t.to_f64()).sum())).collect();
        all.sort_by_key(|x| x.0);
        Workings { all }
    }
    pub fn add(&mut self, bed: BedId, at: Spot, tonnes: f64) {
        let n = self.all.partition_point(|x| x.0 <= bed);
        self.all.insert(n, (bed, at, tonnes));
    }

    /// Tonnes that are gone from round a spot: all that was dug there, and of what was dug
    /// farther off the less the farther it is, as two circles overlap less and less.
    pub fn near(&self, look: &Look, bed: BedId, at: Spot) -> f64 {
        let reach = look.given(&MINE_REACH);
        let from = self.all.partition_point(|x| x.0 < bed);
        self.all[from..].iter().take_while(|x| x.0 == bed).map(|x| x.2 * (1.0 - at.far(x.1) / (2.0 * reach)).max(0.0)).sum()
    }
}

impl Workings {
    /// The same for whoever may be no mine at all.
    pub fn near_of(&self, look: &Look, lode: Option<Working>, at: Spot) -> f64 { lode.map_or(0.0, |l| self.near(look, l.bed, at)) }
}

impl Working {
    /// Does this recipe win what lies there? True for whatever does not dig.
    pub fn is_won_by(&self, recipe: &facts::Recipe, look: &Look) -> bool { suits(recipe, look.land.beds[self.bed].bed.origin, self.depth_m as f64, self.grade as f64) }
}

/// Would this way of digging win ore from under a spot? A bed that comes to the surface at one
/// place lies deep at the next. True for whatever does not dig.
pub fn is_there(look: &Look, bed: Option<BedId>, recipe: RecipeId, at: Spot, gone_t: f64) -> bool {
    let Some(bed) = bed else { return true };
    next_ore(look, bed, at, gone_t).is_some_and(|l| l.is_won_by(&look.facts.recipes[recipe], look))
}

/// What a pit would find under a spot, and pounds to sink it down to there. None where this way of digging wins nothing, or from
/// where no rope of the town reaches. A bed that dips lies a hundred metres deeper some way off, and whoever staked his ground there paid for the
/// shaft that he had thought of and had the other hundred metres for nothing.
pub fn under(look: &Look, town: TownId, build: BuildId, size: f64, recipe: RecipeId, bed: BedId, at: Spot, dug: &Workings) -> Option<(Working, f64)> {
    let lode = next_ore(look, bed, at, dug.near(look, bed, at)).filter(|l| l.is_won_by(&look.facts.recipes[recipe], look))?;
    if lode.depth_m as f64 > cost::winds_to(look, town, build) { return None; }
    let shaft = cost::shaft(look, town, build, size, lode.depth_m as f64)?;
    Some((Working { open: from_above(look, build), ..lode }, shaft.coin))
}

/// The ground for a pit that a firm opens for itself, and what lies under it: the plot over the bed, near the spot at which the ore was found,
/// where earth, neighbours and the shaft come to least.
pub fn ground_for(look: &Look, town: TownId, build: BuildId, size: f64, recipe: RecipeId, bed: BedId, at: Spot, dug: &Workings, luck: Chance) -> Option<(land::Plot, Working)> {
    let b = look.facts.builds.get(build)?;
    let (floor, yard) = (b.floor_m2 * size, b.yard_m2 * size);
    [4.0 * maths::sqrt(floor + yard), 2.0 * look.given(&MINE_REACH)].into_iter().find_map(|within_m| {
        let want = land::PlotWant { floor_m2: floor, yard_m2: yard, steepest: b.steepest, weighs_t_m2: b.weighs_t_m2, on_water: None, over: Some(bed), within_m };
        look.land
            .plots(at, &want, look.facts, luck.why("which plot"))
            .into_iter()
            .filter_map(|plot| {
                let (lode, shaft) = under(look, town, build, size, recipe, bed, plot.gate, dug)?;
                Some((cost::ground(look, town, &plot.work).coin + cost::clearing(look, town, &plot.work, false)? + shaft, plot, lode))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.gate.cmp(&b.1.gate)))
            .map(|p| (p.1, p.2))
    })
}

/// Tonnes in one measure of what is dug.
pub fn tonnes(look: &Look, good: GoodId) -> f64 {
    let t = look.facts.goods[good].weight_t;
    if t > 0.0 { t } else { 1.0 }
}

/// Where the next tonne of a body of ore would come from, at a spot round which so much has
/// been brought up already: which part of it, how deep, how rich. None when all in reach is
/// gone.
pub fn next_ore(look: &Look, bed: BedId, at: Spot, gone_t: f64) -> Option<Working> {
    let lode = look.land.beds.get(bed)?;
    let b = &lode.bed;
    let (class, grade) = lode.next().map(|n| (n.0 as u8, n.1 as f32))?;
    let area = lode.edge.area_m2().max(1.0);
    let reach = look.given(&MINE_REACH);
    if lode.heap.is_some() {
        // The number of a heap that is used up is given to the next one, wherever that lies (`world/weighed.rs`). Of 660 works on heaps in a country of 1885 a third dug in one that lay eighty kilometres away,
        // and none of these ever noticed that its own was gone. A plot is staked within twice this reach (`prospect::stake`), and its gate lies a little beyond.
        if lode.edge.middle().far(at) > maths::sqrt(area / maths::PI) + 2.5 * reach { return None; }
        // It is dug from its edge, and is no deeper for having been dug.
        return Some(Working { bed, class, grade, depth_m: 0.0, dug_t: 0.0, hole_m3: 0.0, tip_m3: 0.0, open: false });
    }
    let near = (maths::PI * reach * reach / area).min(1.0);
    let all: f64 = b.tonnes.iter().sum::<f64>().max(1.0);
    let gone = gone_t / (all * near);
    if gone >= 1.0 { return None; }
    let top = look.land.lode_top_m(bed, at).unwrap_or(b.top_m as f64).max(0.0);
    Some(Working { bed, class, grade, depth_m: (top + lode.span_m(reach) * gone) as f32, dug_t: 0.0, hole_m3: 0.0, tip_m3: 0.0, open: false })
}

/// Where a pit of the first day digs that brings up so many tonnes a year: as deep as the years have led it in which it did that already.
/// The plan had reckoned with the ore at the top. A third of the coal of 1950 was to come from less than ten metres, out of one
/// bed near one town, and by March none of its pits was less deep than that: it cost three times as much there, and the power stations stood still.
/// `old` is what had been dug before anybody dug there who still does.
pub fn after_years(look: &Look, old: &Workings, bed: BedId, at: Spot, tonnes_a_year: f64) -> Option<Working> {
    let before = old.near(look, bed, at);
    let top = next_ore(look, bed, at, before)?;
    let gone = (tonnes_a_year * look.given(&OLD_PACE)).min(crate::prospect::ore_near(look, &top) * look.given(&OLD_TAKEN));
    next_ore(look, bed, at, before + gone).or(Some(top))
}

/// The recipes that would win this ore from there, of those a works here could use.
pub fn ways_to_dig(look: &Look, town: TownId, lode: &Working) -> Vec<(RecipeId, BuildId)> {
    let ore = look.land.beds[lode.bed].bed.ore;
    let good = look.facts.ores[ore].good;
    look.facts.find.made_by[good]
        .iter()
        .filter(|r| {
            let r = &look.facts.recipes[**r];
            r.digs == Some(ore) && lode.is_won_by(r, look)
        })
        .filter_map(|r| plant_for(look, town, *r).map(|b| (*r, b)))
        .filter(|(_, b)| lode.depth_m as f64 <= cost::winds_to(look, town, *b))
        .collect()
}

/// Is it worked from above, and not down a shaft or a bore?
pub fn from_above(look: &Look, build: BuildId) -> bool { look.facts.builds.get(build).and_then(|b| b.mine).is_some_and(|m| m.worked == Worked::FromAbove) }

/// Has the ore near the shaft gone down or grown poorer? Then the same plant digs by the
/// recipe that belongs to where the ore is now. One that has no such recipe stands still from
/// today, and so does one from which no rope of the day would reach down there: nobody gets at that
/// ore with it any more.
pub fn follow(w: &mut Workplace, dug: &Workings, look: &Look) {
    let Some(old) = w.lode else { return };
    let ore = look.land.beds[old.bed].bed.ore;
    let Some(now) = next_ore(look, old.bed, w.at, dug.near(look, old.bed, w.at)) else {
        for n in 0..w.lines.len() { if look.facts.recipes[w.lines[n].recipe].digs == Some(ore) { w.lets_go(n, look.day); } }
        return;
    };
    let now = Working { dug_t: old.dug_t, hole_m3: old.hole_m3, tip_m3: old.tip_m3, open: old.open, ..now };
    w.lode = Some(now);
    let mut stops = Vec::new();
    for (n, line) in w.lines.iter_mut().enumerate() {
        let r = &look.facts.recipes[line.recipe];
        if r.digs != Some(ore) { continue; }
        if !cost::winds_on(look, w.town, line.build, old.depth_m as f64, now.depth_m as f64) {
            stops.push(n);
            continue;
        }
        if now.is_won_by(r, look) { continue; }
        // The same way of digging, written out for another depth or richness. One with powder
        // and one without are two ways, and nobody goes from one to the other unasked.
        let same = way_name(&r.name);
        let next = look.facts.find.made_by[r.main()].iter().copied().find(|id| {
            let x = &look.facts.recipes[*id];
            x.digs == Some(ore) && x.plant == Some(line.build) && !x.forbidden && way_name(&x.name) == same && now.is_won_by(x, look)
        });
        if let Some(next) = next {
            // The hole is the same size; from deeper down less comes out of it. Its run is
            // reckoned afresh right after this. If that cannot be done, the old sum is a better
            // guess than none: a run that costs nothing would always seem to pay.
            line.recipe = next;
        } else {
            stops.push(n);
        }
    }
    for n in stops { w.lets_go(n, look.day); }
}

/// Could a plant that stands cold get at the ore where it lies now, with a rope that is to be had? True for whatever does not dig.
pub fn gets_at_it(w: &Workplace, l: &Line, look: &Look) -> bool {
    let r = &look.facts.recipes[l.recipe];
    r.digs.is_none() || w.lode.is_some_and(|x| x.is_won_by(r, look) && x.depth_m as f64 <= cost::winds_to(look, w.town, l.build))
}

/// Is there ore within reach of a mine, though none that its plant could win?
pub fn too_deep(w: &Workplace, dug: &Workings, look: &Look) -> bool {
    let Some(lode) = w.lode else { return false };
    let ore = look.land.beds[lode.bed].bed.ore;
    let digs = |l: &Line| look.facts.recipes[l.recipe].digs == Some(ore);
    let serves = |l: &Line| lode.is_won_by(&look.facts.recipes[l.recipe], look) && cost::winds_on(look, w.town, l.build, lode.depth_m as f64, lode.depth_m as f64);
    !is_spent(w, dug, look) && w.lines.iter().any(digs) && !w.lines.iter().any(|l| digs(l) && serves(l))
}

/// Why nothing more is brought up there, if it is the ore.
pub fn why_no_more(w: &Workplace, dug: &Workings, look: &Look) -> Option<Said> {
    let word = if is_spent(w, dug, look) { "works.closed.spent" } else if too_deep(w, dug, look) { "works.closed.too_deep" } else { return None };
    Some(Said::new(word).with(Arg::Good(w.good)).with(Arg::Number(w.lode.map_or(0.0, |l| l.depth_m as f64), Unit::Metres)))
}

/// Has it brought up everything within its reach?
pub fn is_spent(w: &Workplace, dug: &Workings, look: &Look) -> bool {
    w.lode.is_some_and(|l| next_ore(look, l.bed, w.at, dug.near(look, l.bed, w.at)).is_none())
}

/// So much ore has come up, and so much barren rock with it: the hole both leave, and the heap
/// of what is no use to anybody.
pub fn brought_up(lode: &mut Working, ore_t: f64, barren_t: f64, look: &Look) {
    let ore = &look.facts.ores[look.land.beds[lode.bed].bed.ore];
    lode.dug_t += ore_t;
    lode.hole_m3 += (ore_t + barren_t) / ore.density.max(1.0);
    lode.tip_m3 += barren_t / look.given(&HEAPED);
}

/// Square metres that a hole takes at its mouth, and the tip beside it at its foot. A pit is a
/// cone turned over: its hole is a third of its depth times its mouth. A tip is the same cone
/// the right way up, as steep as loose rock lies.
pub fn takes_m2(lode: &Working, look: &Look) -> f64 {
    let mouth = if lode.open { lode.hole_m3 * 3.0 / (lode.depth_m as f64).max(look.given(&LEAST_DEEP)) } else { 0.0 };
    let round = maths::pow(3.0 * lode.tip_m3 / (maths::PI * look.given(&TIP_RISES)), 1.0 / 3.0);
    mouth + maths::PI * round * round
}

/// A pit gets wider as it gets deeper, and a tip as it gets higher. Once a year the owner looks
/// whether the fence has to be moved.
pub fn wider(id: WorksId, w: &Workplace, look: &Look, tray: &mut Tray) {
    let (Some(lode), Some(site)) = (w.lode, w.site) else { return };
    let Some(site_) = look.land.sites.get(site).filter(|s| s.gone.is_none()) else { return };
    let has = site_.edge.area_m2();
    // The ground a mine begins with has room for its first hole; sheds stand beside any.
    let ground = |f: fn(&facts::Build) -> f64| w.lines.iter().map(|l| f(&look.facts.builds[l.build]) * l.size).sum::<f64>();
    let wants = (takes_m2(&lode, look) + ground(|b| b.floor_m2)).max(ground(|b| b.floor_m2 + b.yard_m2));
    if wants <= has * 1.05 || has <= 0.0 { return; }
    // Not all at once: a quarter more ground in a year is much for a pit.
    let times = maths::sqrt((wants / has).min(1.25));
    if let Some(edge) = swollen(look, &site_.edge, times) { tray.ground(Party::Works(id), 0, GroundAct::Grow { site, edge }); }
}

/// The same outline with as much more ground as if it were so many times as wide. It stops at the water, and what a bank keeps from it on one side it takes on the others. None where that gives it nothing.
pub fn swollen(look: &Look, edge: &Ring, times: f64) -> Option<Ring> {
    /// So often one sees what the bank has left of it.
    const TRIES: usize = 4;
    let (middle, has) = (edge.middle(), edge.area_m2().max(1.0));
    let wants = has * times * times;
    let mut out = edge.clone();
    for _ in 0..TRIES {
        let wider = maths::sqrt(wants / out.area_m2().max(1.0));
        out = look.land.up_to_the_water(middle, &Ring(out.0.iter().map(|s| middle.toward(*s, wider)).collect()))?;
        if out.area_m2() > wants * 0.99 { break; }
    }
    (out.area_m2() > has).then_some(out)
}

/// The spot of a bed that is nearest to a town.
pub(crate) fn nearest_spot(look: &Look, bed: BedId, middle: Spot, town: Spot) -> Spot {
    let edge = &look.land.beds[bed].edge;
    if edge.holds(town) { town } else { nearest_in(edge, town, middle) }
}

/// Where it lies deep there, the spot nearest to the town at which the bed comes to the surface, if there is any.
pub(crate) fn at_the_top(look: &Look, bed: BedId, town: Spot, nearest: Spot) -> Option<Spot> {
    let deep = |s: Spot| look.land.lode_top_m(bed, s).is_none_or(|m| m > look.given(&AT_THE_TOP));
    if !look.land.beds[bed].bed.shows || !deep(nearest) { return None; }
    // The nearest first, so that hardly any has to be asked how deep it lies there.
    let mut spots = crate::commons::spots(look, bed);
    spots.sort_by(|a, b| a.far(town).total_cmp(&b.far(town)).then(a.cmp(b)));
    spots.into_iter().find(|s| !deep(*s))
}

/// A spot inside an outline on the side that looks towards somewhere.
fn nearest_in(edge: &Ring, to: Spot, middle: Spot) -> Spot {
    let corner = edge.0.iter().copied().min_by(|a, b| a.far(to).total_cmp(&b.far(to)).then(a.cmp(b))).unwrap_or(middle);
    // A little inside the corner, if that is inside at all.
    let inside = corner.toward(middle, 0.15);
    if edge.holds(inside) { inside } else { middle }
}

/// Pounds to bring a tonne from a spot to the market of its town, at a glance and by a farmer's way, from the middle of
/// the field: for whoever compares many spots where he digs with his own spade. What a works pays, from a gate on the lane, is told by its road
/// ([`crate::road::tonne`]).
pub fn cart(look: &Look, at: Spot, town: TownId) -> f64 {
    let by_board = look.land.tract_at(at).and_then(|t| look.board.reach.get(t)).and_then(|r| r.near).filter(|n| n.0 == town).map(|n| n.1 as f64);
    by_board.unwrap_or_else(|| {
        let km = look.board.towns.get(town).map_or(0.0, |t| t.middle.far(at) / 1000.0);
        km * look.board.rates.open.tonne_km + 2.0 * look.board.rates.open.tonne_load
    })
}
