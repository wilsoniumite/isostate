//! The spots where a way of forming could have left something: which place, from which
//! age, how deep it lies now, and how well it suits.

use super::{Ground, quarried};
use crate::Layer;
use crate::strata::column::{of_age, of_rock};
use crate::work::Marks;
use base::*;
use facts::{Formed, Ore, Origin};
use rayon::prelude::*;

base::givens! { pub(crate) GIVENS:
    /// How far coal has gone, in metres of cover on it for a hundred million years; less cover does as much in more time, with the root of it. Brown coal turns black here, black coal cokes from the next on, and from the last on it is anthracite.
    TURNS_BLACK = 650.0, "m", Chosen, "the Earth asks for two to three kilometres; basins on a small ball are shallower";
    COKES = 1300.0, "m", Chosen, "the same";
    TURNS_HARD = 3200.0, "m", Chosen, "the same";
    /// From here on the mud of shut-in seas gives oil, and from the next on gas.
    GIVES_OIL = 700.0, "m", Chosen, "the same";
    GIVES_GAS = 900.0, "m", Chosen, "the same";
    /// Loose ground of the last age holds beds from this depth on. Less is soil.
    LOOSE_BED_M = 8.0, "m", Chosen, "deeper than frost, roots and ploughs mix it";
    /// A stream from this flow on has banks of gravel and sand that are worth a pit.
    GRAVEL_FROM = 1.0, "m³ a second", Chosen, "a stream some five metres wide";
    /// How far a river carries heavy grains before two thirds are left behind.
    GRAINS_GO = 28.0, "km", Unchecked, "placers lie within some tens of kilometres of their veins";
}

/// How a body lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lie {
    /// In a layer, and dips with it.
    Layer,
    /// In a crack: long, thin and steep.
    Crack,
    /// A lump, about as wide as long.
    Lump,
    /// A sheet on the surface.
    Skin,
    River,
    Coast,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Spot {
    /// A point of the ages' net.
    pub p: u32,
    /// And of the finished one.
    pub fine: u32,
    pub age: u8,
    pub weight: f64,
    pub deep_m: f32,
    pub lie: Lie,
}

/// Looks through all land for spots that suit one way of forming.
pub(super) fn suited(g: &Ground, ore: &Ore, f: &Formed, luck: Chance) -> Vec<Spot> {
    (0..g.now.len())
        .into_par_iter()
        .with_min_len(1024)
        .flat_map_iter(|p| {
            let mut out = Vec::new();
            if g.now[p].land { at(g, ore, f, luck.nth(p as i64), p, &mut out); }
            out
        })
        .collect()
}

fn at(g: &Ground, ore: &Ore, f: &Formed, luck: Chance, p: usize, out: &mut Vec<Spot>) {
    let (now, past, column) = (&g.now[p], &g.planet.past, &g.planet.layers[p]);
    let (least, most) = (f.depth_m[0] as f32, f.depth_m[1] as f32);
    let r = &g.rocks;
    let mut found = |age: usize, weight: f64, deep_m: f32, lie: Lie| {
        // Deeper than it is ever found. And a layer nearer to the surface than its kind is
        // found has been washed out: rain takes salt, and oil and gas seep away.
        let lost = lie == Lie::Layer && deep_m < least;
        if weight > 0.0 && deep_m <= most && !lost {
            out.push(Spot { p: p as u32, fine: now.fine, age: age as u8, weight, deep_m: deep_m.max(least), lie });
        }
    };
    let was = |age: usize, mark: u32| past.was(age, p, mark);
    let last = g.ages - 1;
    // What the last age laid lies loose at the top wherever it is not thick enough to have
    // been pressed: the brown coal of the Rhine lies in sand and clay.
    let loose = (now.cover_m > LOOSE_BED_M.value as f32).then_some((0.0, now.cover_m));
    let layer = |age: usize| of_age(column, age as u8).or(loose.filter(|_| age == last));
    // Somewhere inside a layer, not always at its top.
    let within = |l: (f32, f32), age: usize| l.0 + (l.1 - l.0).min(1500.0) * luck.nth(age as i64).why("within").unit() as f32;
    let fold = past.fold.get(p).copied().unwrap_or(0.0) as f64;
    let y = now.year;

    match f.origin {
        Origin::BandedIron => {
            let oldest = [r.schist, r.quartzite, r.slate, r.gneiss, r.granite];
            if was(0, Marks::FIRST_SEA) && let Some(l) = of_rock(column, &oldest, Some(0)) {
                // The old belts between the granites were the floors of those seas.
                let belt = l.rock == r.schist || l.rock == r.quartzite || l.rock == r.slate;
                found(0, if belt { 3.0 } else { 1.0 }, l.from_m + luck.why("deep").between(0.0, 250.0) as f32, Lie::Layer);
            }
        }
        Origin::SwampCoal => {
            for a in 0..g.ages {
                if !was(a, Marks::SWAMP) { continue; }
                let Some(l) = layer(a) else { continue };
                let deep = within(l, a);
                if coal_is(ore, gone_through(g, p, a, deep), folded_since(g, p, a)) {
                    found(a, 1.0 + ((l.1 - l.0) as f64 / 150.0).min(3.0), deep, Lie::Layer);
                }
            }
        }
        Origin::Bog => {
            if now.wet > 0.5 && (0.0..13.5).contains(&y.mean_c) && y.wet > 1.0 && now.slope < 0.02 {
                found(last, (now.wet as f64 - 0.4) * 2.0, 0.0, Lie::Skin);
            }
        }
        Origin::ShallowSeaIron => {
            for a in 1..g.ages {
                if was(a, Marks::SHALLOW_SEA) && !was(a, Marks::REEF) && let Some(l) = layer(a) {
                    // Iron comes down the rivers of a hot land.
                    found(a, if was(a, Marks::DELTA) { 2.5 } else { 1.0 }, within(l, a), Lie::Layer);
                }
            }
        }
        Origin::Porphyry => {
            for a in 0..g.ages {
                if was(a, Marks::ARC) && let Some(l) = of_rock(column, &[r.granite], Some(a as u8)) {
                    found(a, 1.0, (l.from_m - luck.nth(a as i64).why("above").between(0.0, 350.0) as f32).max(0.0), Lie::Lump);
                }
            }
        }
        Origin::SeaFloorVent => {
            for a in 0..g.ages {
                let pushed = was(a, Marks::SEA_FLOOR_PUSHED_UP);
                if !pushed && !(was(a, Marks::ARC | Marks::RIFT) && was(a, Marks::SHALLOW_SEA | Marks::SHUT_IN_SEA | Marks::FIRST_SEA)) { continue; }
                if let Some(l) = of_rock(column, &[r.ophiolite, r.basalt, r.schist], Some(a as u8)).map(|l| (l.from_m, l.to_m)).or(layer(a)) {
                    found(a, if pushed { 1.5 } else { 1.0 }, within(l, a), Lie::Lump);
                }
            }
        }
        Origin::RiftShale => {
            for a in 0..g.ages {
                if !was(a, Marks::RIFT) { continue; }
                // The mud of the lakes in the rift, or of the sea that came in after.
                if let Some((b, l)) = (a..=(a + 1).min(last)).rev().find_map(|b| layer(b).map(|l| (b, l))) {
                    found(b, 1.0, within(l, b), Lie::Layer);
                }
            }
        }
        Origin::LimestoneLead => {
            // Warm brine pressed out of a range runs into the limestone beside it.
            if !g.to_range[p].is_some() { return; }
            let near = 1.0 - g.to_range[p].km as f64 / 80.0;
            if let Some(l) = of_rock(column, &[r.limestone, r.chalk, r.marble], None) {
                found(l.age as usize, near, within((l.from_m, l.to_m), l.age as usize), Lie::Layer);
            }
        }
        Origin::Vein => {
            for a in 0..g.ages {
                let hot = was(a, Marks::COLLISION) as u8 as f64 * 1.0 + was(a, Marks::ARC) as u8 as f64 * 0.8;
                // Veins fill cracks kilometres down. Only a worn range shows its roots.
                let worn = past.cut_since(a, p);
                if hot > 0.0 && (worn > 350.0 || a < last) {
                    let deep = luck.nth(a as i64).why("deep").unit();
                    found(a, hot * (0.4 + (worn as f64 / 1500.0).min(1.5)), (deep * deep) as f32 * most, Lie::Crack);
                }
            }
            if fold > 0.0 && was(0, Marks::FIRST_SEA) && column.first().is_some_and(|l| l.age == 0) {
                found(0, 0.3, luck.why("old vein").unit() as f32 * most, Lie::Crack);
            }
        }
        Origin::CollisionGranite => {
            for a in 0..g.ages {
                if was(a, Marks::COLLISION) && let Some(l) = of_rock(column, &[r.granite], Some(a as u8)) {
                    found(a, 1.0, l.from_m + luck.nth(a as i64).why("above").between(0.0, 120.0) as f32, Lie::Lump);
                }
            }
        }
        // For stone and sand; what rivers wash together from veins is found by `below`.
        Origin::RiverGravel => {
            if sells(g, now.rock, ore) {
                found(last, 2.0, 0.0, Lie::River);
            } else if now.river.1 as f64 > GRAVEL_FROM.value {
                // In the bed and the banks of the river itself.
                out.push(Spot { p: p as u32, fine: now.river.0, age: last as u8, weight: 1.5, deep_m: least, lie: Lie::River });
            } else if yields(g, now.rock, ore) {
                found(last, 1.0, 0.0, Lie::Skin);
            }
        }
        Origin::SeaFloorOnLand => {
            if let Some(l) = of_rock(column, &[r.ophiolite], None) {
                found(l.age as usize, 1.0, within((l.from_m, l.to_m), l.age as usize), Lie::Lump);
            }
        }
        Origin::DarkMeltBody => {
            for a in 0..g.ages {
                let from_below = if was(a, Marks::HOTSPOT) { 2.0 } else if was(a, Marks::RIFT) { 1.0 } else { 0.0 };
                if from_below <= 0.0 { continue; }
                if let Some(l) = column.iter().rfind(|l| l.age as usize == a && l.rock == r.basalt) {
                    found(a, from_below, within((l.from_m, l.to_m), a), Lie::Lump);
                }
            }
            // And in the oldest rock, from fires nobody can place any more.
            if let Some(l) = column.iter().find(|l| l.age == 0 && l.rock == r.gneiss) {
                found(0, 0.12, l.from_m + luck.why("deep").between(0.0, 1200.0) as f32, Lie::Lump);
            }
        }
        Origin::TropicalSoil => {
            // Rain leaves behind what it cannot dissolve. Nickel is left only where there
            // was some, on dark rock from below the sea floor.
            let dark = now.rock == r.ophiolite || now.rock == r.basalt || column.first().is_some_and(|l| l.rock == r.ophiolite || l.rock == r.basalt);
            if from_dark_rock(ore) && !dark { return; }
            if y.mean_c > 21.0 && y.wet > 1.0 && now.slope < 0.05 {
                found(last, 2.0, 0.0, Lie::Skin);
            } else if last > 0 && was(last, Marks::TROPICAL_SOIL) && past.cut_since(last, p) < 5.0 && now.slope < 0.02 {
                found(last, 0.7, luck.why("under").between(0.0, 25.0) as f32, Lie::Skin);
            }
        }
        Origin::ShutInSeaMud => {
            for a in 0..g.ages {
                if !was(a, Marks::SHUT_IN_SEA) { continue; }
                let Some(l) = layer(a) else { continue };
                let gone = gone_through(g, p, a, l.1);
                // Gas asks for more cover than oil and seeps out through less.
                let asks = if ore.shows { GIVES_OIL.value } else { GIVES_GAS.value };
                if gone < asks || folded_since(g, p, a) && fold > 0.8 { continue; }
                // It rises from its mud until clay or salt stops it.
                let up = luck.nth(a as i64).why("rises").between(0.25, 1.0) as f32;
                found(a, 1.0 + (gone / 3000.0).min(1.0), l.1 * up, Lie::Layer);
            }
        }
        Origin::ShutInSeaSalt => {
            for a in 0..g.ages {
                if let Some(l) = of_rock(column, &[r.salt], Some(a as u8)) {
                    found(a, ((l.to_m - l.from_m) as f64 / 100.0).clamp(0.2, 3.0), l.from_m, Lie::Layer);
                }
            }
        }
        Origin::SaltDome => {
            // Salt is lighter than the rock on it. Under enough of that it breaks through
            // and lifts what lies above.
            for a in 0..g.ages {
                if let Some(l) = of_rock(column, &[r.salt], Some(a as u8)) && l.to_m - l.from_m > 60.0 && l.from_m > 450.0 {
                    let up = luck.nth(a as i64).why("rises").between(0.1, 0.7) as f32;
                    found(a, 1.0, l.from_m * up, Lie::Lump);
                }
            }
        }
        Origin::DrySaltLake => {
            if now.salt_lake { found(last, 3.0, 0.0, Lie::Skin); }
            for a in last.saturating_sub(2)..=last {
                if was(a, Marks::SALT_LAKE) && let Some(l) = layer(a) { found(a, 1.0, l.0, Lie::Layer); }
            }
        }
        Origin::DesertCoast => {
            if y.wet < 0.12 && g.to_sea[p].is_some() && g.to_sea[p].km < 45.0 { found(last, 1.0, 0.0, Lie::Skin); }
        }
        Origin::UpwellingSea => {
            for a in 0..g.ages {
                if was(a, Marks::UPWELLING) && let Some(l) = layer(a) { found(a, 1.0, l.0, Lie::Layer); }
            }
        }
        Origin::HotSpring => {
            // Springs work near the surface, and what they leave is soon worn away.
            for a in g.ages.saturating_sub(4)..g.ages {
                let hot = was(a, Marks::ARC) || was(a, Marks::HOTSPOT);
                let worn = past.cut_since(a, p);
                if (hot || was(a, Marks::RIFT)) && worn < 700.0 {
                    let deep = luck.nth(a as i64).why("deep").unit() as f32 * 400.0 - worn * 0.5;
                    found(a, if hot { 1.0 } else { 0.3 }, deep.max(0.0), Lie::Crack);
                }
            }
        }
        Origin::RedSandstone => {
            if let Some(l) = of_rock(column, &[r.red_sandstone], None) {
                found(l.age as usize, 1.0, within((l.from_m, l.to_m), l.age as usize), Lie::Layer);
            }
        }
        Origin::Beach => {
            if g.to_sea[p].is_some() && (g.to_sea[p].km as f64) < g.spacing_km * 1.6 && now.slope < 0.03 { found(last, 1.0, 0.0, Lie::Coast); }
        }
        Origin::BakedMud => {
            // Slate is sold as slate; what lies in baked mud lies in either.
            let mine: Vec<RockId> = [r.slate, r.schist].into_iter().filter(|k| !quarried(g.all, ore) || sells(g, *k, ore)).collect();
            if let Some(l) = of_rock(column, &mine, None) {
                found(l.age as usize, 1.0, l.from_m + luck.why("deep").between(0.0, 150.0) as f32, Lie::Layer);
            }
        }
        Origin::Contact => {
            let Some(l) = of_rock(column, &[r.granite], None).filter(|l| l.age > 0) else { return };
            // Best where the granite ate into limestone.
            let beside = |k: &Layer| k.to_m > l.from_m - 1500.0 && k.from_m < l.to_m + 200.0;
            let lime = column.iter().any(|k| (k.rock == r.limestone || k.rock == r.marble || k.rock == r.chalk) && beside(k));
            found(l.age as usize, if lime { 3.0 } else { 0.25 }, l.from_m, Lie::Lump);
        }
        Origin::OrdinaryRock => {
            if sells(g, now.rock, ore) {
                found(last, 3.0, 0.0, Lie::Skin);
            } else if yields(g, now.rock, ore) {
                found(last, 2.0, 0.0, Lie::Skin);
            } else {
                let sand = !quarried(g.all, ore);
                let good = |k: &Layer| yields(g, k.rock, ore) || sand && (k.rock == r.sandstone || k.rock == r.quartzite);
                // The columns begin below the loose ground.
                if let Some(l) = column.iter().find(|l| good(l)) { found(l.age as usize, 1.0, l.from_m + now.cover_m, Lie::Layer); }
            }
        }
        // People leave it, and there are none yet.
        Origin::LeftByPeople => {}
        Origin::SeaWater => {
            if g.to_sea[p].is_some() && (g.to_sea[p].km as f64) < g.spacing_km * 1.3 { found(last, 1.0, 0.0, Lie::Coast); }
        }
    }
}

/// Heavy grains washed out of veins and granite and dropped where a river slackens: along
/// the way of the water below every spot that has lost rock.
pub(super) fn below(g: &Ground, sources: &[Spot], f: &Formed, luck: Chance) -> Vec<Spot> {
    let (skin, net, radius) = (&g.planet.skin, &g.planet.net, g.planet.settings.radius_km);
    let old = &g.planet.old_net;
    let last = (g.ages - 1) as u8;
    // A thousand springs are enough to find every river that has something.
    let sum: f64 = sources.iter().map(|s| s.weight).sum();
    let mut best: std::collections::BTreeMap<u32, Spot> = std::collections::BTreeMap::new();
    for (i, s) in sources.iter().enumerate() {
        let worn = g.planet.past.cut_since(s.age as usize, s.p as usize);
        if worn < 60.0 && s.deep_m > 40.0 { continue; }
        if !luck.why("spring").nth(i as i64).happens(1000.0 * s.weight / sum.max(1e-9)) { continue; }
        let (mut p, mut far, mut near) = (s.fine as usize, 0.0, s.p as usize);
        while far < GRAINS_GO.value * 3.0 {
            let q = skin.down[p] as usize;
            if q == p || skin.water[p] != crate::Water::Dry { break; }
            let km = crate::net::arrow::far(net.arrow(p), net.arrow(q)) * radius;
            let slope = (skin.height[p] - skin.height[q]).max(0.0) as f64 / (km * 1000.0).max(1.0);
            // Fast water keeps the grains, still water never got them.
            if skin.flow[p] > 0.3 && slope < 0.02 {
                near = old.nearest_from(net.arrow(p), near);
                let weight = s.weight * maths::exp(-far / GRAINS_GO.value) * if slope < 0.006 { 1.0 } else { 0.4 };
                let spot = Spot {
                    p: near as u32,
                    fine: p as u32,
                    age: last,
                    weight,
                    deep_m: (luck.why("deep").nth(p as i64).unit() * f.depth_m[1] * 0.4).max(f.depth_m[0]) as f32,
                    lie: Lie::River,
                };
                let have = best.entry(near as u32).or_insert(spot);
                if have.weight < weight { *have = spot; }
            }
            far += km;
            p = q;
        }
    }
    best.into_values().filter(|s| g.now[s.p as usize].land).collect()
}

fn sells(g: &Ground, rock: RockId, ore: &Ore) -> bool { g.all.rocks.get(rock).is_some_and(|r| r.good == Some(ore.good)) }

/// Is it dug there at all, be it as the rock's own good or beside that?
fn yields(g: &Ground, rock: RockId, ore: &Ore) -> bool { sells(g, rock, ore) || g.all.rocks.get(rock).is_some_and(|r| r.also.contains(&ore.good)) }

/// Is it one of the metals that only dark rock from deep below holds?
fn from_dark_rock(ore: &Ore) -> bool { matches!(ore.wanted_for.as_deref(), Some("Ni" | "Co" | "Cr" | "Pt")) }

/// Was the rock folded after the end of an age, or in it?
fn folded_since(g: &Ground, p: usize, age: usize) -> bool { (age..g.ages).any(|a| g.planet.past.was(a, p, Marks::COLLISION)) }

/// How much cover and time have done to what was laid in an age: the deepest it ever lay,
/// as near as can be told from what is on it now and what was taken off since, times the
/// root of the time in hundreds of millions of years.
fn gone_through(g: &Ground, p: usize, age: usize, deep_m: f32) -> f64 {
    let deepest = deep_m as f64 + g.planet.past.cut_since(age, p) as f64;
    let since = (g.ages - age) as f64 * crate::crust::AGE_MY.value / 100.0;
    deepest * maths::sqrt(since)
}

/// Is this what the swamp has turned into? Longer and deeper burial turns brown coal into
/// black, and folding turns black into anthracite (design page 3). Ironstone, fireclay
/// and the rest of what lies between the seams are there whatever the coal has become.
fn coal_is(ore: &Ore, gone: f64, folded: bool) -> bool {
    let named = |name: &str| ore.name == name || ore.key == key_of(name);
    let (black, cokes, hard) = (TURNS_BLACK.value, COKES.value, TURNS_HARD.value);
    if named("brown_coal") {
        gone < black && !folded
    } else if named("black_coal") {
        gone >= black && gone < hard && !folded
    } else if named("coking_coal") {
        gone >= cokes && gone < hard && !folded
    } else if named("anthracite") {
        gone >= hard || folded && gone >= black * 0.6
    } else if named("natural_gas") {
        gone >= GIVES_GAS.value
    } else {
        true
    }
}
