//! Mines, pits and wells (design page 14).
//!
//! A mine takes its best and nearest ore first. What is near its shaft goes, the workings
//! follow the bed down, and every metre deeper costs more, until the next tonne costs more
//! than it brings. Then the mine closes with ore still in it, and opens again if the price
//! rises. Which way of digging belongs to a depth and a richness, `facts` says.

use crate::given::*;
use crate::memory::*;
use crate::sums::*;
use base::*;
use board::{Look, Tray};
use facts::Worked;
use facts::load::{suits, way_name};
use land::GroundAct;

/// Tonnes in one measure of what is dug.
pub fn tonnes(look: &Look, good: GoodId) -> f64 {
    let t = look.facts.goods[good].weight_t;
    if t > 0.0 { t } else { 1.0 }
}

/// Where the next tonne of a body of ore would come from, for somebody at this spot who
/// has brought up so much: which part of it, how deep, how rich. None when all in reach is
/// gone.
pub fn next_ore(look: &Look, bed: BedId, at: Spot, dug_t: f64) -> Option<Working> {
    let lode = look.land.beds.get(bed)?;
    let b = &lode.bed;
    let class = (0..3).find(|c| lode.left[*c].to_f64() > 1.0 && b.grade[*c] > 0.0)?;
    let area = lode.edge.area_m2().max(1.0);
    let reach = look.given(&MINE_REACH);
    let near = (maths::PI * reach * reach / area).min(1.0);
    let all: f64 = b.tonnes.iter().sum::<f64>().max(1.0);
    let gone = (dug_t / (all * near)).max(1.0 - lode.left.iter().map(|a| a.to_f64()).sum::<f64>() / all);
    if gone >= 1.0 { return None; }
    let top = look.land.lode_top_m(bed, at).unwrap_or(b.top_m as f64).max(0.0);
    // Down the bed as far as the workings reach, and through its thickness.
    let across = (maths::sqrt(area / maths::PI)).min(reach) / 1000.0;
    let span = b.thick_m.max(0.0) as f64 + b.dips_m_km.abs() as f64 * across;
    Some(Working { bed, class: class as u8, grade: b.grade[class], depth_m: (top + span * gone) as f32, dug_t, hole_m3: 0.0, open: false })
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
        .collect()
}

/// Is it worked from above, and not down a shaft or a bore?
pub fn from_above(look: &Look, build: BuildId) -> bool { look.facts.builds.get(build).and_then(|b| b.mine).is_some_and(|m| m.worked == Worked::FromAbove) }

/// Has the ore near the shaft gone down or grown poorer? Then the same plant digs by the
/// recipe that belongs to where the ore is now. Tells whether anything is left that this
/// plant can win.
pub fn follow(w: &mut Workplace, look: &Look) -> bool {
    let Some(old) = w.lode else { return true };
    let Some(mut now) = next_ore(look, old.bed, w.at, old.dug_t) else { return false };
    now.hole_m3 = old.hole_m3;
    now.open = old.open;
    w.lode = Some(now);
    let ore = look.land.beds[old.bed].bed.ore;
    let mut any = false;
    for line in &mut w.lines {
        let r = &look.facts.recipes[line.recipe];
        if r.digs != Some(ore) { continue; }
        if suits(r, now.depth_m as f64, now.grade as f64) {
            any = true;
            continue;
        }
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
            any = true;
        } else if line.cold.is_none() {
            line.cold = Some(look.day);
        }
    }
    any
}

/// A mine has brought up so much ore: the hole it leaves, with the barren rock.
pub fn brought_up(w: &mut Workplace, ore_t: f64, look: &Look) {
    let Some(lode) = &mut w.lode else { return };
    let ore = &look.facts.ores[look.land.beds[lode.bed].bed.ore];
    lode.dug_t += ore_t;
    lode.hole_m3 += ore_t / (lode.grade as f64).max(1e-6) / ore.density.max(1.0);
}

/// An open pit gets wider as it gets deeper. Once a year its owner looks whether the fence
/// has to be moved.
pub fn wider(id: WorksId, w: &Workplace, look: &Look, tray: &mut Tray) {
    let (Some(lode), Some(site)) = (w.lode, w.site) else { return };
    if !lode.open { return; }
    let Some(site_) = look.land.sites.get(site) else { return };
    // A pit is a cone turned over: its hole is a third of its depth times its mouth.
    let mouth = lode.hole_m3 * 3.0 / (lode.depth_m as f64).max(5.0);
    let has = site_.edge.area_m2();
    let yard: f64 = w.lines.iter().map(|l| look.facts.builds[l.build].floor_m2 * l.size).sum();
    if mouth + yard <= has * 1.05 || has <= 0.0 { return; }
    // Not all at once: a tenth more ground in a year is much for a pit.
    let times = maths::sqrt(((mouth + yard) / has).min(1.25));
    tray.ground(Party::Works(id), 0, GroundAct::Grow { site, edge: swollen(&site_.edge, times) });
}

/// The same outline, so many times as wide.
pub fn swollen(edge: &Ring, times: f64) -> Ring {
    let middle = edge.middle();
    Ring(edge.0.iter().map(|s| middle.toward(*s, times)).collect())
}

/// Lodes that somebody has found, that still hold ore, and whose ore would be brought to
/// one of these towns.
pub fn lodes_of(look: &Look, good: GoodId, towns: &[TownId]) -> Vec<(BedId, TownId, Spot)> {
    look.land
        .beds
        .iter()
        .filter(|(id, l)| {
            look.facts.ores[l.bed.ore].good == good
                && look.board.lodes.get(*id).is_some_and(|x| x.found.is_some())
                && l.left.iter().any(|a| a.to_f64() > 1.0)
        })
        .filter_map(|(id, l)| {
            // A large bed runs under several towns; each digs where it is nearest.
            let middle = l.edge.middle();
            let nearest = towns.iter().copied().filter(|t| look.board.towns[*t].gone.is_none()).min_by(|a, b| {
                let far = |t: &TownId| look.board.towns[*t].middle.far(middle);
                far(a).total_cmp(&far(b)).then(a.cmp(b))
            })?;
            let town = look.board.towns[nearest].middle;
            let at = if l.edge.holds(town) { town } else { nearest_in(&l.edge, town, middle) };
            let market = look.land.tract_at(at).and_then(|t| look.board.tracts.get(t)).and_then(|t| t.market).unwrap_or(nearest);
            towns.contains(&market).then_some((id, market, at))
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
