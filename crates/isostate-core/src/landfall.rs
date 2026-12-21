//! The three starts (`docs/rules/landfall.md`).
//!
//! **The settled island** is the start every run had until 20 December 2026:
//! towns where the land's makers would put them (`n_towns`, twelve on the map
//! of 120 by 168 cells), `pop0` people shared among them by the fertile land
//! round each, and the woods thinned round every one.
//!
//! **Half settled**, the game's start since 20 December 2026 (`start.half`):
//! the settled island's towns, people and woods on one half of the land, an
//! old country reached by land from one end of the region (`halve`), and the
//! other half empty land its people spread into by the frontier's rules
//! (`frontier`: births that answer to free land, hamlets), the old country's
//! land counted as taken from the first year. Nobody comes by sea: the
//! region is an isolated state, and the new land is peopled from the old.
//!
//! **Landfall** is one town in a corner of the island, a harbour at the coast,
//! with `people` settlers in it, and nobody and nothing else on the island: the
//! woods are thinned round that town alone, and the rest is the land as the
//! makers left it. The island itself is the same island, made from the same
//! streams; only the sites are chosen afresh after it is made, and nothing is
//! drawn to choose them.
//!
//! The start is a choice, not a rule: it is the settled island under both sets
//! of rules, and landfall only where it is asked for (`--start landfall` on the
//! command line and in the sweep, `--landfall` in the viewer). Asked for by that
//! word, landfall comes with the three rules that make a colony a colony
//! (`landfall`): births that answer to free land and founding at a hamlet's size
//! (`frontier`), and settlers from abroad (`immigration`). Each can be turned off
//! again by its own switch, and `start.landfall` alone (`--set`) is the start
//! with none of them.

use isostate_globe::m;
use serde::{Deserialize, Serialize};

use crate::ndimage::{self, Mode};
use crate::params::Params;
use crate::world::{MOUNTAINS, World};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StartParams {
    /// One town in a corner in place of the settled island.
    pub landfall: bool,
    /// Half settled: the settled island's towns on one half of the land, the
    /// other half empty (`halve`). The game's start (`params::default_params`),
    /// off in `Default` as every rule's default is.
    pub half: bool,
    /// Half settled: the old country's people in 1750, a km² of its open
    /// land (`halve`'s cells), since 21 December 2026 in place of `pop0`'s
    /// share. The game's is England's (`ENGLAND_1751`). Nothing, 0, is the
    /// rule before then, the kept towns' share of `pop0`: what a game saved
    /// before then says, since its parameters do not name it (it opens with
    /// the people it was saved with either way; this decides only a start).
    pub density: f64,
    /// The settlers the one town begins with.
    ///
    /// 5,000: a colony some years after its first ships, as Pennsylvania was
    /// about 1685 and South Australia about 1838, big enough to hold a market
    /// of its own (from memory, not from the repository). Fewer is less like
    /// a town: the founding rule wants a district of 40 cells, and the works'
    /// table wants hands; the trial of 26 November ran 5,000 to 2050 on three
    /// islands with no run failing.
    pub people: f64,
}

/// Fixed whole when the island is made: its towns are placed then.
impl crate::params::Rule for StartParams {
    const AT_START: crate::params::AtStart = crate::params::AtStart::Whole;
}

impl Default for StartParams {
    /// The settled island.
    fn default() -> StartParams {
        StartParams { landfall: false, half: false, density: 0.0, people: 5_000.0 }
    }
}

/// England's people a km² of its land in 1751: 5.92 million (Wrigley and
/// others 1997, p. 614, as docs/designs/opening.md reads them) on 130,310
/// km², England's land without its inland water (the Office for National
/// Statistics' Standard Area Measurements, December 2023, as the article
/// "Geography of England" quotes it, read 21 December 2026): 45.43, taken to
/// the tenth, so that the rules read back as written in every form (params.json
/// keeps fewer figures than a quotient has).
pub const ENGLAND_1751: f64 = 45.4;

/// A square's area, km²: 2 km a side (`landform::CELL_M`).
pub const SQUARE_KM2: f64 = (crate::landform::CELL_M / 1000.0) * (crate::landform::CELL_M / 1000.0);

/// The half start's people in 1750: `density` a km² of the old country's
/// open land (`old`, `halve`'s), or before 21 December 2026, with `density`
/// nothing, the kept towns' `share` of `pop0`.
pub fn half_people(P: &Params, old: &[bool], share: f64) -> f64 {
    if P.start.density > 0.0 {
        P.start.density * SQUARE_KM2 * old.iter().filter(|&&o| o).count() as f64
    } else {
        people(P) * share
    }
}

/// The first year whose freight follows the price level on the landfall start:
/// the first year of the run, so a colony whose money cannot keep up with its
/// people does not cart at the coin price of 1750 (`longrun.freight_from`).
pub const FREIGHT_FROM: i64 = 1750;

/// The names of the three starts, as the command line takes them: the
/// game's own, half settled, first.
pub const STARTS: [&str; 3] = ["half", "settled", "landfall"];

/// `P` set to a start by its word, from the game's parameters: "half" leaves
/// them as they are (the half-settled start and the frontier's rules);
/// "settled" takes the whole island settled, without the frontier's rules;
/// "landfall" takes the one town and the three rules that come with it.
pub fn set_start(P: &mut Params, word: &str) -> Result<(), String> {
    match word {
        "half" => {
            half(P);
            Ok(())
        }
        "settled" => {
            settled(P);
            Ok(())
        }
        "landfall" => {
            landfall(P);
            Ok(())
        }
        w => Err(format!("--start {w:?}: the starts are {}", STARTS.join(", "))),
    }
}

/// The start's word, as `set_start` takes it.
pub fn word(P: &Params) -> &'static str {
    if P.start.landfall {
        "landfall"
    } else if P.start.half {
        "half"
    } else {
        "settled"
    }
}

/// The half-settled start, its old country as full as England (`start.density`), and the rules that come with it: the frontier's
/// (births that answer to free land, hamlets, land that stays taken). The
/// game's parameters have them already (`params::default_params`).
pub fn half(P: &mut Params) {
    P.start.landfall = false;
    P.start.half = true;
    // its old country as full as England (since 21 December 2026); the island's `density` may change it after
    P.start.density = ENGLAND_1751;
    P.frontier = crate::frontier::FrontierParams::game();
}

/// The whole island settled, as every game began until 20 December 2026: no
/// half left empty and no frontier.
pub fn settled(P: &mut Params) {
    P.start.landfall = false;
    P.start.half = false;
    P.start.density = 0.0;
    P.frontier = crate::frontier::FrontierParams::default();
}

/// The landfall start and the rules that come with it: births that answer to
/// free land, hamlets, settlers from abroad, carriage that follows prices from
/// 1750, land that stays taken, no settlers
/// to a hungry port. The hands' rule is the game's on both
/// starts (docs/rules/landfall.md, "The trap").
pub fn landfall(P: &mut Params) {
    P.start.landfall = true;
    P.start.half = false;
    P.start.density = 0.0;
    P.frontier = crate::frontier::FrontierParams::game();
    P.immigration = crate::immigration::ImmigrationParams::game();
    // carriage that follows prices from 1750, a stopgap (docs/rules/landfall.md,
    // "Carriage that follows prices"); `--set longrun.freight_from=1900` puts it back
    P.longrun.freight_from = FREIGHT_FROM;
    // The ships bring settlers. Knowledge travels between towns on this island.
}

/// The people the start shares among its towns, on the settled island and at
/// landfall (the half start's are `half_people`).
pub fn people(P: &Params) -> f64 {
    if P.start.landfall { P.start.people } else { P.pop0 as f64 }
}

/// The landfall site: the best harbour near a corner of the land.
///
/// The land's box is its least rectangle. A cell is near a corner when it is
/// within 12 cells (24 km) of the nearest coastal cell to that corner; the islands
/// are round, so a true corner is sea. Among the coastal cells near a corner,
/// on land below the mountains and three cells from the map's edge, the best
/// is the one the makers' rule for a town would score highest (the fertile land
/// within five cells, navigable water, and on the new land the places towns
/// grew), with a river's mouth counted as the makers count the coast. Nothing is
/// drawn, so the island is the same island.
pub fn site(world: &World) -> Option<usize> {
    let (W, H) = (world.W, world.H);
    let N = W * H;
    let (mut x0, mut x1, mut y0, mut y1) = (W, 0, H, 0);
    for c in 0..N {
        if world.land[c] {
            let (y, x) = (c / W, c % W);
            x0 = x0.min(x);
            x1 = x1.max(x);
            y0 = y0.min(y);
            y1 = y1.max(y);
        }
    }
    if x0 > x1 {
        return None;
    }
    let corners = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)];
    let ok: Vec<bool> = (0..N)
        .map(|c| {
            let (y, x) = (c / W, c % W);
            world.land[c] && world.coast[c] && world.terrain[c] != MOUNTAINS && y >= 3 && y < H - 3 && x >= 3 && x < W - 3
        })
        .collect();
    let dist = |c: usize, k: usize| m::hypot((c % W) as f64 - corners[k].0 as f64, (c / W) as f64 - corners[k].1 as f64);
    // the nearest a harbour comes to each corner
    let mut nearest = [f64::INFINITY; 4];
    for c in (0..N).filter(|&c| ok[c]) {
        for (k, n) in nearest.iter_mut().enumerate() {
            *n = n.min(dist(c, k));
        }
    }
    let fert_sum = ndimage::uniform_filter(&world.fertility, H, W, 11, Mode::Reflect);
    let near_nav = ndimage::binary_dilation(&world.navigable, H, W, false);
    let mut best: Option<(f64, usize)> = None;
    for c in (0..N).filter(|&c| ok[c]) {
        if !(0..4).any(|k| dist(c, k) <= nearest[k] + 12.0) {
            continue;
        }
        let made = world.landform.as_ref().map_or(0.0, |lf| lf.site[c] as f64);
        let s = fert_sum[c] + 0.35 * (near_nav[c] as u8 as f64) + 0.25 * (world.river[c] as u8 as f64) + 0.4 * made;
        if best.is_none_or(|(b, _)| s > b) {
            best = Some((s, c));
        }
    }
    best.map(|(_, c)| c)
}

/// The island made ready for landfall: the one town's site in place of the
/// makers' sites, and the woods of 1750 thinned round it alone, as the makers
/// thin them round every town they place.
pub fn settle(world: &mut World) {
    let Some(c) = site(world) else { return };
    world.town_sites = vec![c];
    let W = world.W;
    world.forest0 = (0..world.W * world.H)
        .map(|i| {
            let dist = m::hypot((i / W) as f64 - (c / W) as f64, (i % W) as f64 - (c % W) as f64);
            world.forest_pot[i] * (1.0 - 0.85 * m::exp(-dist / 9.0))
        })
        .collect();
}

/// The half-settled start's island (`start.half`): the old country, half the
/// land reached by land from the end of the region nearer the best town's
/// site (the makers' first, `World::town_sites[0]`), keeps the settled
/// island's towns that stand in it and the woods thinned round them; the
/// rest is the land as the makers left it. Returns which cells are the old
/// country's, and its towns' share of the settled island's people: each kept
/// town has the people it has on the settled island (`sim::town_weights`).
///
/// The old country grows from the land of the region's northern or southern
/// row (the map's long sides run north to south) through land, a step to
/// each of eight neighbours at its length, nearest first, until it holds
/// half the land inside the frontier's ring; land the growth cannot reach is
/// taken up from the nearest row to that end. Nothing is drawn, so the island
/// is the same island as the settled one.
pub fn halve(world: &mut World) -> (Vec<bool>, f64) {
    let (W, H) = (world.W, world.H);
    let N = W * H;
    let wild = |c: usize| world.landform.as_ref().is_some_and(|lf| lf.is_wild(c));
    let open: Vec<bool> = (0..N).map(|c| world.land[c] && !wild(c)).collect();
    let all = open.iter().filter(|&&o| o).count();
    let mut old = vec![false; N];
    let Some(&first) = world.town_sites.first() else { return (old, 0.0) };
    let rows: Vec<usize> = (0..N).filter(|&c| open[c]).map(|c| c / W).collect();
    let (Some(&y0), Some(&y1)) = (rows.iter().min(), rows.iter().max()) else { return (old, 0.0) };
    // from the end nearer the best site
    let north = (first / W) * 2 <= y0 + y1;
    let from_end = |c: usize| if north { c / W - y0 } else { y1 - c / W };
    // the length of a step, in thousandths of a cell, so that the order is whole numbers'
    const STRAIGHT: u64 = 1000;
    const DIAGONAL: u64 = 1414;
    let mut heap: std::collections::BinaryHeap<std::cmp::Reverse<(u64, usize)>> = std::collections::BinaryHeap::new();
    let mut best = vec![u64::MAX; N];
    let mut taken = 0usize;
    let mut base = 0u64;
    while taken * 2 < all {
        if heap.is_empty() {
            // the land not yet reached nearest the end, taken up from there
            let Some(row) = (0..N).filter(|&c| open[c] && !old[c]).map(from_end).min() else { break };
            for c in (0..N).filter(|&c| open[c] && !old[c] && from_end(c) == row) {
                best[c] = base;
                heap.push(std::cmp::Reverse((base, c)));
            }
        }
        let Some(std::cmp::Reverse((d, c))) = heap.pop() else { break };
        if old[c] || d > best[c] {
            continue;
        }
        old[c] = true;
        taken += 1;
        base = d;
        let (y, x) = ((c / W) as isize, (c % W) as isize);
        for (dy, dx) in [(-1isize, -1isize), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)] {
            let (ny, nx) = (y + dy, x + dx);
            if ny < 0 || nx < 0 || ny >= H as isize || nx >= W as isize {
                continue;
            }
            let k = ny as usize * W + nx as usize;
            let nd = d + if dy != 0 && dx != 0 { DIAGONAL } else { STRAIGHT };
            if open[k] && !old[k] && nd < best[k] {
                best[k] = nd;
                heap.push(std::cmp::Reverse((nd, k)));
            }
        }
    }
    let weights = crate::sim::town_weights(world);
    let sum: f64 = weights.iter().sum();
    let kept: Vec<usize> = (0..world.town_sites.len()).filter(|&k| old[world.town_sites[k]]).collect();
    let share = if sum > 0.0 { kept.iter().map(|&k| weights[k]).sum::<f64>() / sum } else { 0.0 };
    world.town_sites = kept.iter().map(|&k| world.town_sites[k]).collect();
    // the woods of 1750 thinned round the kept towns alone, as the makers thin them round every town
    let sites = world.town_sites.clone();
    world.forest0 = (0..N)
        .map(|i| {
            let near = sites.iter().map(|&c| m::exp(-m::hypot((i / W) as f64 - (c / W) as f64, (i % W) as f64 - (c % W) as f64) / 9.0)).fold(0.0, f64::max);
            world.forest_pot[i] * (1.0 - 0.85 * near)
        })
        .collect();
    (old, share)
}
