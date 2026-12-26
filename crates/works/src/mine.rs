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
use board::{LivesOn, Look, Tray};
use facts::Worked;
use facts::load::{suits, way_name};
use land::GroundAct;

/// Everything that was ever brought up from each bed, and where. Made afresh every morning.
#[derive(Clone, Debug, Default)]
pub struct Workings { all: Vec<(BedId, Spot, f64)> }

impl Workings {
    pub fn of(all: &Works) -> Workings {
        let mines = all.works.rows().iter().filter_map(|w| w.lode.map(|l| (l.bed, w.at, l.dug_t)));
        let own = all.commons.iter().map(|c| (c.bed, c.at, c.lode.dug_t));
        let mut all: Vec<(BedId, Spot, f64)> = mines.chain(own).filter(|x| x.2 > 0.0).collect();
        // The order is that of the works, whatever order they were found in.
        all.sort_by_key(|x| x.0);
        Workings { all }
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

/// Would this way of digging win ore from under a spot? A bed that comes to the surface at one
/// place lies deep at the next. True for whatever does not dig.
pub fn is_there(look: &Look, bed: Option<BedId>, recipe: RecipeId, at: Spot, gone_t: f64) -> bool {
    let Some(bed) = bed else { return true };
    next_ore(look, bed, at, gone_t).is_some_and(|l| suits(&look.facts.recipes[recipe], l.depth_m as f64, l.grade as f64))
}

/// What a pit would find under a spot, and pounds to sink it down to there. None where this way of digging wins nothing, or from
/// where no rope of the town reaches. A bed that dips lies a hundred metres deeper some way off, and whoever staked his ground there paid for the
/// shaft that he had thought of and had the other hundred metres for nothing.
pub fn under(look: &Look, town: TownId, build: BuildId, size: f64, recipe: RecipeId, bed: BedId, at: Spot, dug: &Workings) -> Option<(Working, f64)> {
    let lode = next_ore(look, bed, at, dug.near(look, bed, at)).filter(|l| suits(&look.facts.recipes[recipe], l.depth_m as f64, l.grade as f64))?;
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
        let want = land::PlotWant { floor_m2: floor, yard_m2: yard, steepest: b.steepest, weighs_t_m2: b.weighs_t_m2, on_water: false, over: Some(bed), within_m, mine: None };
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
    let class = (0..3).find(|c| lode.left[*c].to_f64() > if lode.heap.is_some() { 0.0 } else { 1.0 } && b.grade[*c] > 0.0)?;
    // A heap is dug from its edge, and is no deeper for having been dug.
    if lode.heap.is_some() { return Some(Working { bed, class: class as u8, grade: b.grade[class], depth_m: 0.0, dug_t: 0.0, hole_m3: 0.0, tip_m3: 0.0, open: false }); }
    let area = lode.edge.area_m2().max(1.0);
    let reach = look.given(&MINE_REACH);
    let near = (maths::PI * reach * reach / area).min(1.0);
    let all: f64 = b.tonnes.iter().sum::<f64>().max(1.0);
    let gone = gone_t / (all * near);
    if gone >= 1.0 { return None; }
    let top = look.land.lode_top_m(bed, at).unwrap_or(b.top_m as f64).max(0.0);
    // Down the bed as far as the workings reach, and through its thickness.
    let across = (maths::sqrt(area / maths::PI)).min(reach) / 1000.0;
    let span = b.thick_m.max(0.0) as f64 + b.dips_m_km.abs() as f64 * across;
    Some(Working { bed, class: class as u8, grade: b.grade[class], depth_m: (top + span * gone) as f32, dug_t: 0.0, hole_m3: 0.0, tip_m3: 0.0, open: false })
}

/// Where a pit of the first day digs that brings up so many tonnes a year: as deep as the years have led it in which it did that already.
/// The plan had reckoned with the ore at the top. A third of the coal of 1950 was to come from less than ten metres, out of one
/// bed near one town, and by March none of its pits was less deep than that: it cost three times as much there, and the power stations stood still.
pub fn after_years(look: &Look, bed: BedId, at: Spot, tonnes_a_year: f64) -> Option<Working> {
    let top = next_ore(look, bed, at, 0.0)?;
    let gone = (tonnes_a_year * look.given(&OLD_PACE)).min(crate::prospect::ore_near(look, &top) * look.given(&OLD_TAKEN));
    next_ore(look, bed, at, gone).or(Some(top))
}

/// The recipes that would win this ore from there, of those a works here could use.
pub fn ways_to_dig(look: &Look, town: TownId, lode: &Working) -> Vec<(RecipeId, BuildId)> {
    let ore = look.land.beds[lode.bed].bed.ore;
    let good = look.facts.ores[ore].good;
    look.facts.find.made_by[good]
        .iter()
        .filter(|r| {
            let r = &look.facts.recipes[**r];
            r.digs == Some(ore) && suits(r, lode.depth_m as f64, lode.grade as f64)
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
        for l in w.lines.iter_mut().filter(|l| look.facts.recipes[l.recipe].digs == Some(ore)) { stop(l, look); }
        return;
    };
    let now = Working { dug_t: old.dug_t, hole_m3: old.hole_m3, tip_m3: old.tip_m3, open: old.open, ..now };
    w.lode = Some(now);
    for line in &mut w.lines {
        let r = &look.facts.recipes[line.recipe];
        if r.digs != Some(ore) { continue; }
        if !cost::winds_on(look, w.town, line.build, old.depth_m as f64, now.depth_m as f64) {
            stop(line, look);
            continue;
        }
        if suits(r, now.depth_m as f64, now.grade as f64) { continue; }
        // The same way of digging, written out for another depth or richness. One with powder
        // and one without are two ways, and nobody goes from one to the other unasked.
        let same = way_name(&r.name);
        let next = look.facts.find.made_by[r.main()].iter().copied().find(|id| {
            let x = &look.facts.recipes[*id];
            x.digs == Some(ore) && x.plant == Some(line.build) && !x.forbidden && way_name(&x.name) == same && suits(x, now.depth_m as f64, now.grade as f64)
        });
        if let Some(next) = next {
            // The hole is the same size; from deeper down less comes out of it. Its run is
            // reckoned afresh right after this. If that cannot be done, the old sum is a better
            // guess than none: a run that costs nothing would always seem to pay.
            line.recipe = next;
        } else {
            stop(line, look);
        }
    }
}

/// The hands of one plant go home today, whatever its owner decides on the day for that.
fn stop(line: &mut Line, look: &Look) {
    if line.cold.is_none() { line.cold = Some(look.day); }
    line.runs = 0.0;
    line.wished = 0.0;
}

/// Is there ore within reach of a mine, though none that its plant could win?
pub fn too_deep(w: &Workplace, dug: &Workings, look: &Look) -> bool {
    let Some(lode) = w.lode else { return false };
    let ore = look.land.beds[lode.bed].bed.ore;
    let digs = |l: &Line| look.facts.recipes[l.recipe].digs == Some(ore);
    let serves = |l: &Line| suits(&look.facts.recipes[l.recipe], lode.depth_m as f64, lode.grade as f64) && cost::winds_on(look, w.town, l.build, lode.depth_m as f64, lode.depth_m as f64);
    !is_spent(w, dug, look) && w.lines.iter().any(digs) && !w.lines.iter().any(|l| digs(l) && serves(l))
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
    tray.ground(Party::Works(id), 0, GroundAct::Grow { site, edge: swollen(&site_.edge, times) });
}

/// The same outline, so many times as wide.
pub fn swollen(edge: &Ring, times: f64) -> Ring {
    let middle = edge.middle();
    Ring(edge.0.iter().map(|s| middle.toward(*s, times)).collect())
}

/// Lodes of which somebody in the first of these towns has heard, that still hold ore, and whose ore would be
/// brought to one of them. Of each the spot nearest to the town; and where that lies deep, the
/// nearest one at which the bed comes to the surface as well, if there is any.
pub fn lodes_of(look: &Look, good: GoodId, towns: &[TownId]) -> Vec<(BedId, TownId, Spot)> {
    look.land
        .beds
        .iter()
        .filter(|(id, l)| {
            look.facts.ores[l.bed.ore].good == good
                && towns.first().is_some_and(|here| look.board.has_heard_of_bed(*here, LivesOn::Business, *id))
                && l.left.iter().any(|a| a.to_f64() > 1.0)
        })
        .flat_map(|(id, l)| {
            // A large bed runs under several towns; each digs where it is nearest.
            let middle = l.edge.middle();
            let nearest = towns.iter().copied().filter(|t| look.board.towns[*t].gone.is_none()).min_by(|a, b| {
                let far = |t: &TownId| look.board.towns[*t].middle.far(middle);
                far(a).total_cmp(&far(b)).then(a.cmp(b))
            });
            let Some(nearest) = nearest else { return Vec::new() };
            let town = look.board.towns[nearest].middle;
            let at = if l.edge.holds(town) { town } else { nearest_in(&l.edge, town, middle) };
            let deep = |s: Spot| look.land.lode_top_m(id, s).is_none_or(|m| m > look.given(&AT_THE_TOP));
            let top = if l.bed.shows && deep(at) {
                // The nearest first, so that hardly any has to be asked how deep it lies there.
                let mut spots = crate::commons::spots(look, id);
                spots.sort_by(|a, b| a.far(town).total_cmp(&b.far(town)).then(a.cmp(b)));
                spots.into_iter().find(|s| !deep(*s))
            } else {
                None
            };
            [Some(at), top]
                .into_iter()
                .flatten()
                .filter_map(|at| {
                    let market = look.land.tract_at(at).and_then(|t| look.board.tracts.get(t)).and_then(|t| t.market).unwrap_or(nearest);
                    towns.contains(&market).then_some((id, market, at))
                })
                .collect()
        })
        .collect()
}

/// A spot inside an outline on the side that looks towards somewhere.
fn nearest_in(edge: &Ring, to: Spot, middle: Spot) -> Spot {
    let corner = edge.0.iter().copied().min_by(|a, b| a.far(to).total_cmp(&b.far(to)).then(a.cmp(b))).unwrap_or(middle);
    // A little inside the corner, if that is inside at all.
    let inside = corner.toward(middle, 0.15);
    if edge.holds(inside) { inside } else { middle }
}

/// Pounds to bring a tonne from a spot to the market of its town, at a glance: for whoever
/// compares many spots. What is really paid from a gate that stands is told by its road
/// ([`crate::road`]).
pub fn cart(look: &Look, at: Spot, town: TownId) -> f64 {
    let by_board = look.land.tract_at(at).and_then(|t| look.board.reach.get(t)).and_then(|r| r.near).filter(|n| n.0 == town).map(|n| n.1 as f64);
    by_board.unwrap_or_else(|| {
        let km = look.board.towns.get(town).map_or(0.0, |t| t.middle.far(at) / 1000.0);
        km * look.board.rates.open.tonne_km + 2.0 * look.board.rates.open.tonne_load
    })
}
