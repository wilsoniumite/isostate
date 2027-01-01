//! What had been dug before the first day.
//!
//! An old country has been lived in for centuries, and where ore came to the surface near a town somebody found it
//! long ago. Of iron, clay or stone as much was dug as was used, for they fetch what they cost and no more; how deep
//! that has led the pits of the first day says the plan of a usual year ([`crate::mine::after_years`]).
//!
//! It is otherwise with a thing for which somebody gives the same price today and always, however much of it is
//! brought: a pound is so many grams of silver, and whoever has silver takes it to the mint. Of that nobody ever had
//! enough. As long as a tonne cost less to dig than it brought somebody dug it, and so the old outcrops were followed
//! down to where the next tonne just pays: too lean, too far from the smelter, or deeper than any rope of the day
//! reaches. That is worked out here, bed by bed, from the ways of digging that are known, what they cost in the
//! nearest town on the first day, and the cart. There is no list of old mines, and no ore is named.
//!
//! Beyond the settled land, and farther from every town than its last villages, nobody has dug, and the rich ore still lies at the
//! surface there. So it was in Mexico and Peru.
//!
//! The holes stay ([`crate::commons`], as places that were left), and what came out of them is gone from the bed.

use crate::given::*;
use crate::mine::{self, Workings};
use crate::open::{FAR_M, one_walks, spots_of};
use crate::sums::{known, plant_of};
use base::*;
use board::{Look, OldDigging, Opening, Start, Takes};
use facts::load::Lies;
use std::collections::BTreeMap;

/// A way of digging one ore from a town: at which depths and in how rich rock, pounds for a tonne of it, how deep a rope
/// of the day reaches, and barren tonnes beside each.
struct Way { lies: Lies, each: f64, rope_m: f64, barren: f64 }

/// Somebody digs a little beyond the last metre for which a sum was made, so that the next sum is for the next stretch.
const BEYOND_M: f64 = 0.01;

/// What it costs to dig an ore and what it brings, in every town that asks: each is worked out once.
struct Sums<'a> {
    look: &'a Look<'a>,
    /// Pounds for a tonne and a kilometre as the crow flies.
    km: f64,
    always: &'a [(GoodId, Price)],
    brings: BTreeMap<(TownId, GoodId), Option<f64>>,
    ways: BTreeMap<(TownId, OreId), Vec<Way>>,
}

impl<'a> Sums<'a> {
    fn new(look: &'a Look<'a>, carts: &Takes<f64>, always: &'a [(GoodId, Price)]) -> Sums<'a> {
        let km: f64 = carts.goods.iter().map(|(g, n)| n * cost::to_have(look, TownId(0), *g).unwrap_or(0.0)).sum::<f64>() + carts.hours.iter().map(|(k, h)| h * cost::wage(look, TownId(0), *k)).sum::<f64>();
        Sums { look, km: km * look.given(&WINDS), always, brings: BTreeMap::new(), ways: BTreeMap::new() }
    }
    /// Is it for this ore's sake that somebody always pays: is what he buys the very element that the ore is dug for? Of hardly any, and most
    /// beds are done with here. (The coal under the crucible goes into silver too, and is worth no more for that.)
    fn asked_for(&self, ore: OreId) -> bool {
        let facts = self.look.facts;
        let Some(n) = facts.ores[ore].wanted_for.as_ref().and_then(|sign| facts::stuffs::WATCHED.iter().position(|w| w == sign)) else { return false };
        let is_it = |g: GoodId| { let bare = facts.stuffs.bare(&facts.stuffs.row_of([(g, 1.0)])); bare[n] > 0.5 * bare.iter().sum::<f64>() };
        facts.find.used_by[facts.ores[ore].good].iter().any(|r| self.always.iter().any(|a| a.0 == facts.recipes[*r].main() && is_it(a.0)))
    }
    /// Pounds that a tonne of it brings at a pit so far from its town, when the cart is paid and whoever holds the ground has his part.
    fn brings(&mut self, town: TownId, ore: OreId, far_m: f64) -> Option<f64> {
        let (look, good) = (self.look, self.look.facts.ores[ore].good);
        let there = *self.brings.entry((town, good)).or_insert_with(|| worth(look, town, good, self.always));
        there.map(|w| (w - far_m / 1000.0 * self.km) * (1.0 - cost::royalty(look, ore)))
    }
    /// The way by which a bed is dug for least from so deep, in rock with so much of the ore. None where no rope reaches.
    fn way(&mut self, town: TownId, lode: &land::Lode, deep_m: f64, rock: f64) -> Option<&Way> {
        let (look, ore) = (self.look, lode.bed.ore);
        self.ways.entry((town, ore)).or_insert_with(|| ways_of(look, town, ore)).iter().filter(|w| w.lies.holds(lode.bed.origin, deep_m, rock) && deep_m <= w.rope_m).min_by(|a, b| a.each.total_cmp(&b.each))
    }
}

/// `carts` is what a tonne and a kilometre take, and `always` the goods for which somebody pays so much however many are brought.
pub fn dug_of_old(look: &Look, opening: &Opening, carts: &Takes<f64>, always: &[(GoodId, Price)]) -> Vec<OldDigging> {
    if opening.beginning.start == Start::NewLand || opening.towns.is_empty() { return Vec::new(); }
    let mut sums = Sums::new(look, carts, always);
    let reach = look.given(&MINE_REACH);
    let lands = look.land.large_lands();
    let mut settled = vec![false; look.land.tracts.len()];
    for t in &opening.old_country { settled[t.index()] = true; }
    let mut out = Vec::new();
    for (bed, lode) in look.land.beds.iter().filter(|(_, l)| l.heap.is_none()) {
        let ore = lode.bed.ore;
        if !sums.asked_for(ore) { continue; }
        // Whoever ploughs over a vein knows of it, however far he lives from a town (`knowing` has the same of the first day). For silver no way
        // to the mint is too long.
        let ours = look.land.tracts_in(&lode.edge).iter().any(|t| settled[t.index()]);
        let mut spots = spots_of(look, opening, &lands, bed, lode);
        spots.retain(|s| ours || s.1 <= FAR_M);
        spots.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.2.cmp(&b.2)));
        let mut left = lode.left.map(|a| a.to_f64());
        let area = lode.edge.area_m2().max(1.0);
        // All that a mine here can ever reach, and how far down that goes.
        let near = lode.bed.tonnes.iter().sum::<f64>() * (maths::PI * reach * reach / area).min(1.0);
        let span = lode.span_m(reach).max(0.1);
        let mut gone = Workings::default();
        for (town, far, at) in spots {
            let id = TownId::new(town);
            let Some(brings) = sums.brings(id, ore, far) else { continue };
            let Some(top) = look.land.lode_top_m(bed, at).map(|m| m.max(0.0)) else { continue };
            let before = gone.near(look, bed, at);
            let (mut own, mut barren, mut deep) = ([0.0f64; 3], 0.0, top);
            loop {
                let so_far = before + own.iter().sum::<f64>();
                let Some(part) = (0..3).find(|c| left[*c] > 1.0 && lode.bed.grade[*c] > 0.0).filter(|_| so_far < near) else { break };
                deep = top + span * so_far / near;
                let rock = lode.rock(part);
                let Some(way) = sums.way(id, lode, deep, rock).filter(|w| w.each <= brings) else { break };
                // It costs as much down to where this way of digging ends, or as long as the richer ore lasts.
                let down = (way.lies.to_m.min(way.rope_m) + BEYOND_M - deep) / span * near;
                let takes = down.min(near - so_far).min(left[part]);
                (own[part], left[part], barren) = (own[part] + takes, left[part] - takes, barren + takes * way.barren);
            }
            let tonnes = own.map(Amount::from_f64);
            if tonnes.iter().any(|t| t.is_some()) {
                gone.add(bed, at, own.iter().sum());
                out.push(OldDigging { bed, at, town: town as u32, tonnes, barren_t: barren, deep_m: deep as f32 });
            }
        }
    }
    out
}

/// A place at which somebody would do well to dig for what always finds a buyer: the next tonne costs so many pounds there and brings so many.
#[derive(Clone, Copy, Debug)]
pub struct Bonanza { pub town: TownId, pub bed: BedId, pub at: Spot, pub deep_m: f64, pub rock: f64, pub each: f64, pub brings: f64 }

impl crate::Works {
    /// Every place that the towns know of where the next tonne of such an ore brings more than it costs, the best first.
    pub fn bonanzas(&self, look: &Look, carts: &Takes<f64>) -> Vec<Bonanza> {
        let always: Vec<(GoodId, Price)> = look.board.treasury.mint.into_iter().collect();
        let mut sums = Sums::new(look, carts, &always);
        let (dug, lands) = (Workings::of(self, look.land), look.land.large_lands());
        let mut out = Vec::new();
        for (bed, lode) in look.land.beds.iter().filter(|(_, l)| l.heap.is_none() && l.bed.shows) {
            if !sums.asked_for(lode.bed.ore) { continue; }
            let known = look.board.lodes.get(bed).is_some_and(|l| l.found.is_some());
            for at in crate::commons::spots(look, bed) {
                let Some((town, far)) = look.board.towns_alive().map(|(id, t)| (id, t.middle.far(at))).min_by(|a, b| a.1.total_cmp(&b.1)).filter(|t| known || t.1 <= FAR_M && one_walks(look, &lands, look.board.towns[t.0].middle, at)) else { continue };
                let Some(next) = mine::next_ore(look, bed, at, dug.near(look, bed, at)) else { continue };
                let (deep_m, rock) = (next.depth_m as f64, next.grade as f64);
                let (Some(brings), Some(way)) = (sums.brings(town, lode.bed.ore, far), sums.way(town, lode, deep_m, rock)) else { continue };
                if way.each < brings { out.push(Bonanza { town, bed, at, deep_m, rock, each: way.each, brings }); }
            }
        }
        out.sort_by(|a, b| (b.brings - b.each).total_cmp(&(a.brings - a.each)).then(a.bed.cmp(&b.bed)).then(a.at.cmp(&b.at)));
        out
    }
    /// Where people dug and dig no more, with the tonnes that came out: the holes of the villages and those of the centuries before.
    pub fn left_places(&self) -> Vec<(TownId, BedId, Spot, crate::memory::Working)> {
        self.commons.iter().filter(|c| c.left && c.lode.dug_t > 0.0).map(|c| (c.town, c.bed, c.at, c.lode)).collect()
    }
}

/// Pounds that a tonne of something is worth to a town for the sake of what can be made of it, if that is something for which somebody always
/// pays: what he gives, less everything else that goes into it. None where nobody here can make it.
fn worth(look: &Look, town: TownId, good: GoodId, always: &[(GoodId, Price)]) -> Option<f64> {
    let facts = look.facts;
    let one = |id: &RecipeId| {
        let r = &facts.recipes[*id];
        let pays = always.iter().find(|a| a.0 == r.main())?.1.to_f64();
        if r.forbidden || r.makes[0].1 <= 0.0 || !known(look, town, &r.knows) { return None; }
        let build = if r.at_home { None } else { Some(plant_of(look, *id).filter(|b| known(look, town, &facts.builds[*b].knows))?) };
        let run = run(look, town, *id, build)?;
        let takes = crate::memory::of(&run.takes, good);
        (takes > 0.0).then(|| cost::to_have(look, town, good).unwrap_or(0.0) + (pays - run.each) * r.makes[0].1 / takes)
    };
    facts.find.used_by[good].iter().filter_map(one).filter(|w| w.is_finite()).max_by(f64::total_cmp).map(|w| w / mine::tonnes(look, good))
}

/// What a run costs in a plant of the usual size, everything counted.
fn run(look: &Look, town: TownId, recipe: RecipeId, build: Option<BuildId>) -> Option<cost::RunCost> {
    let size = build.map_or(1.0, |b| { let [least, most] = look.facts.builds[b].sizes; 1.0f64.clamp(least, most.max(least)) });
    let ask = cost::RunAsk { recipe, town, runs_a_year: 0.0, size, skill: None, but: &[], patience: look.given(&WAITING), river_kw: 0.0, ground: None, only_run: false, has: &[], lacks: &[] };
    cost::run(look, &ask).filter(|r| r.each.is_finite())
}

fn ways_of(look: &Look, town: TownId, ore: OreId) -> Vec<Way> {
    let facts = look.facts;
    let good = facts.ores[ore].good;
    let tonne = mine::tonnes(look, good);
    let one = |id: &RecipeId| {
        let r = &facts.recipes[*id];
        let lies = r.lies.filter(|_| r.digs == Some(ore) && !r.forbidden && known(look, town, &r.knows))?;
        let build = plant_of(look, *id).filter(|b| known(look, town, &facts.builds[*b].knows))?;
        Some(Way { lies, each: run(look, town, *id, Some(build))?.each / tonne, rope_m: cost::winds_to(look, town, build), barren: r.waste_t / (r.makes[0].1 * tonne).max(1e-12) })
    };
    facts.find.made_by[good].iter().filter_map(one).collect()
}

/// The places of old, with the holes that are still to be seen there.
pub(crate) fn places(look: &Look, opening: &Opening) -> Vec<crate::commons::Common> {
    let seen = (look.given(&OLD_HOLES) / look.given(&OLD_SINCE)).min(1.0);
    let one = |d: &OldDigging| {
        let lode = look.land.beds.get(d.bed)?;
        let town = opening.towns.get(d.town as usize)?;
        let ore = d.tonnes.iter().map(|t| t.to_f64()).sum::<f64>();
        let class = (0..3).rev().find(|c| d.tonnes[*c].is_some()).unwrap_or(0);
        let mut hole = crate::memory::Working { bed: d.bed, class: class as u8, grade: lode.rock(class) as f32, depth_m: d.deep_m, dug_t: 0.0, hole_m3: 0.0, tip_m3: 0.0, open: true };
        // Most of it has long been filled again with what came out of the next pit, and grass grows on the tips.
        mine::brought_up(&mut hole, ore * seen, d.barren_t * seen, look);
        hole.dug_t = ore;
        let cart = town.at.far(d.at).min(FAR_M) / 1000.0 * look.given(&FIRST_CART) * look.given(&FIRST_WAGE);
        Some(crate::commons::Common { town: TownId(d.town), good: look.facts.ores[lode.bed.ore].good, bed: d.bed, at: d.at, lode: hole, cart, owner: crate::commons::owner(look, d.at), site: None, left: true, looks: Vec::new() })
    };
    opening.dug.iter().filter_map(one).collect()
}
