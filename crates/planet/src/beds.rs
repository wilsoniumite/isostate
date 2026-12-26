//! Where every ore came to lie, and why (design page 3, "What the ground holds").
//!
//! Nothing is strewn. Each way in which an ore can form asks for a history: a swamp that
//! was buried, granite that rose where two lands met, a sea that dried up. The marks of
//! the ages say where that history happened, the layers say how deep its rock lies now,
//! and if rivers have taken it away there is no ore. [`places`] finds those spots for
//! each way of forming, this file decides how many of them hold a body worth the name,
//! and [`shape`] gives each its outline, its lie and its tonnes.
//!
//! The facts say how much of the land has an ore in reach on a usual planet. That is what
//! is hoped for, and the planet has the last word: a ground that is rarely suited holds
//! few beds whatever the facts hope, and one that is nowhere suited holds none.
//!
//! Stone, sand and clay are another matter. A quarry sells the rock it stands on, so there
//! is one wherever that rock lies near enough to the surface ([`QUARRY_FOUND`]).

pub(crate) mod places;
pub(crate) mod shape;

use crate::net::LOT;
use crate::net::spread::{Near, nearness, round_about};
use crate::strata::{Rocks, Year};
use crate::{Bed, Planet, Settings, Water};
use base::*;
use facts::{Catalogue, Formed, Ore, Origin};
use places::Spot;
use rayon::prelude::*;

base::givens! { pub(crate) GIVENS:
    /// How far one planet's wealth in an ore strays from the usual: one in twenty has four times as much, or a quarter.
    LUCK = 0.7, "spread", Chosen, "one planet can have ten times as much of an ore as the next (design page 3)";
    /// The most of a suited ground that holds a body worth digging.
    SUITED_HOLDS = 0.6, "share", Chosen, "the richest coalfields are workable under some two thirds of their area";
    /// The same for the ordinary rock that quarries sell: here and there it is too broken, too wet or too mixed.
    QUARRY_FOUND = 0.9, "share", Chosen, "ordinary rock is nearly everywhere (design page 3)";
    /// How the wealth of a planet in an element divides: so much goes into more beds, so much into richer ones and so much into thicker ones. The three powers add up to one.
    MORE_BEDS = 0.5, "power", Chosen, "how common an element is has to show in how rich and how many its beds are (design page 6)";
    RICHER_BEDS = 0.3, "power", Chosen, "the same";
    THICKER_BEDS = 0.2, "power", Chosen, "the same";
}

/// The planet as whoever looks for ore sees it: one entry for each point of the ages' net.
pub(crate) struct Ground<'a> {
    pub planet: &'a Planet,
    pub all: &'a Catalogue,
    pub rocks: Rocks,
    pub ages: usize,
    pub now: Vec<Now>,
    /// Kilometres to the sea of today, as far as sixty.
    pub to_sea: Vec<Near>,
    /// Kilometres to rock that was folded hard.
    pub to_range: Vec<Near>,
    pub land_km2: f64,
    pub spacing_km: f64,
    pub chance: Chance,
}

/// What a point is like today.
#[derive(Clone, Copy)]
pub(crate) struct Now {
    /// The point of the finished net that lies here.
    pub fine: u32,
    pub land: bool,
    pub salt_lake: bool,
    pub year: Year,
    pub rock: RockId,
    pub wet: f32,
    pub slope: f32,
    /// Metres of loose ground on the rock.
    pub cover_m: f32,
    /// The largest river that passes within the ground this point stands for: where on the
    /// finished net, and its cubic metres a second.
    pub river: (u32, f32),
}

impl<'a> Ground<'a> {
    fn of(planet: &'a Planet, all: &'a Catalogue) -> Ground<'a> {
        let (old, radius) = (&planet.old_net, planet.settings.radius_km);
        let skin = &planet.skin;
        let same = planet.net.len() == old.len();
        let now: Vec<Now> = (0..old.len())
            .into_par_iter()
            .with_min_len(LOT)
            .map(|p| {
                let f = if same { p } else { planet.net.nearest(old.points[p]) };
                let down = skin.down[f] as usize;
                let mut river = (f as u32, skin.flow[f]);
                if !same {
                    // Some two neighbours of neighbours reach as far as half way to the next point.
                    for q in planet.net.around(f).iter().flat_map(|q| planet.net.around(*q as usize)) {
                        let flow = skin.flow[*q as usize];
                        if skin.water[*q as usize] == Water::Dry && (flow, *q) > (river.1, river.0) { river = (*q, flow); }
                    }
                }
                let run_m = crate::net::arrow::far(planet.net.arrow(f), planet.net.arrow(down)) * radius * 1000.0;
                Now {
                    fine: f as u32,
                    land: skin.water[f] != Water::Sea,
                    salt_lake: matches!(skin.water[f], Water::Lake(l) if planet.lakes.get(l).is_some_and(|l| l.salt)),
                    year: Year::of(&skin.warmth[f].map(|c| c as f32), &skin.rain[f].map(|r| r as f32 * 4.0)),
                    rock: skin.rock[f],
                    wet: skin.wet[f],
                    cover_m: skin.cover_m[f],
                    river,
                    slope: if run_m > 1.0 { ((skin.height[f] - skin.height[down]) as f64 / run_m).max(0.0) as f32 } else { 0.0 },
                }
            })
            .collect();
        let where_is = |yes: &dyn Fn(usize) -> bool| -> Vec<u32> { (0..old.len()).filter(|p| yes(*p)).map(|p| p as u32).collect() };
        let sea = where_is(&|p| !now[p].land);
        let ranges = where_is(&|p| planet.past.fold.get(p).is_some_and(|f| *f > 0.3));
        let land_km2 = (0..old.len()).filter(|p| now[*p].land).map(|p| old.area_km2[p] as f64).sum();
        Ground {
            to_sea: nearness(old, radius, &sea, 60.0, |_, _| true),
            to_range: nearness(old, radius, &ranges, 75.0, |_, _| true),
            planet,
            all,
            rocks: Rocks::find(all),
            ages: planet.past.marks.len(),
            now,
            land_km2,
            spacing_km: old.spacing_km(radius),
            chance: Chance::new(planet.settings.seed).why("ore"),
        }
    }
}

/// Does an ordinary quarry sell the same as a mine of this ore? Then it is stone, sand or
/// clay, and no setting for ores speaks of it.
fn quarried(all: &Catalogue, ore: &Ore) -> bool { all.rocks.iter().any(|(_, r)| r.good == Some(ore.good)) }

/// What the player's settings say of a way of forming.
fn setting(s: &Settings, all: &Catalogue, ore: &Ore, origin: Origin) -> f64 {
    if ore.formed.iter().any(|f| f.origin == Origin::ShutInSeaMud) { return s.oil; }
    match origin {
        Origin::OrdinaryRock | Origin::SeaWater => 1.0,
        // Whatever lies with coal comes and goes with it: ironstone, fireclay.
        Origin::SwampCoal => s.coal,
        Origin::Bog if ore.formed.len() == 1 => s.coal,
        _ if quarried(all, ore) => 1.0,
        _ => s.ore,
    }
}

/// How common on this planet is what the ore is wanted for, beside Earth. The ore's own entry
/// names the element; one that names none is as common as on Earth, on every planet.
fn common(planet: &Planet, ore: &Ore) -> f64 {
    ore.wanted_for.as_ref().and_then(|sign| planet.here.common.get(sign)).copied().unwrap_or(1.0).max(0.0)
}

pub(crate) fn lay(planet: &Planet, all: &Catalogue) -> Table<BedId, Bed> {
    if planet.old_net.is_empty() || planet.net.is_empty() || planet.past.marks.is_empty() { return Table::new(); }
    let ground = Ground::of(planet, all);
    let ores: Vec<OreId> = all.ores.iter().filter(|(_, o)| !o.is_old()).map(|o| o.0).collect();
    let beds: Vec<Vec<Bed>> = ores.par_iter().map(|o| of_ore(&ground, *o)).collect();
    Table::from_vec(beds.into_iter().flatten().collect())
}

/// All beds of one ore. Gravels come last, since they hold what the others have lost.
fn of_ore(g: &Ground, id: OreId) -> Vec<Bed> {
    let ore = &g.all.ores[id];
    let mut beds = Vec::new();
    // Ground that already has this ore in reach.
    let mut taken = vec![false; g.now.len()];
    let mut sources: Vec<Spot> = Vec::new();
    let gravel = |f: &&Formed| f.origin == Origin::RiverGravel;
    for f in ore.formed.iter().filter(|f| !gravel(f)).chain(ore.formed.iter().filter(gravel)) {
        let luck = g.chance.who(ore.key).nth(f.origin as i64);
        let spots = if f.origin == Origin::RiverGravel && !quarried(g.all, ore) {
            places::below(g, &sources, f, luck)
        } else {
            places::suited(g, ore, f, luck)
        };
        choose(g, id, ore, f, &spots, luck, &mut taken, &mut beds);
        sources.extend(spots);
    }
    beds
}

/// Decides which of the suited spots hold a body, and makes it.
#[allow(clippy::too_many_arguments)]
fn choose(g: &Ground, id: OreId, ore: &Ore, f: &Formed, spots: &[Spot], luck: Chance, taken: &mut [bool], beds: &mut Vec<Bed>) {
    let net = &g.planet.old_net;
    let common = common(g.planet, ore);
    let set = setting(&g.planet.settings, g.all, ore, f.origin);
    let weight = |s: &Spot| s.weight * net.area_km2[s.p as usize] as f64;
    let sum: f64 = spots.iter().map(weight).sum();
    if sum <= 0.0 || set <= 0.0 || common <= 0.0 { return; }
    // One place can be suited by several of its ages and is still one place.
    let mut places: Vec<u32> = spots.iter().map(|s| s.p).collect();
    places.sort_unstable();
    places.dedup();
    let suited: f64 = places.iter().map(|p| net.area_km2[*p as usize] as f64).sum();

    let sea = f.origin == Origin::SeaWater;
    let (lo, hi) = (f.across_km2[0].max(0.005), f.across_km2[1].max(f.across_km2[0]).max(0.006));
    let mean = if hi > lo * 1.001 { (hi - lo) / maths::ln(hi / lo) } else { lo };
    let ordinary = quarried(g.all, ore) && matches!(f.origin, Origin::OrdinaryRock | Origin::RiverGravel);
    let gets = if ordinary {
        // As much as there is. The facts' share is what that comes to on a usual planet.
        suited * QUARRY_FOUND.value
    } else {
        let hoped = f.share * g.land_km2 * set * maths::pow(common, MORE_BEDS.value) * luck.why("how rich a planet").around(1.0, LUCK.value);
        hoped.min(suited * SUITED_HOLDS.value)
    };
    // Salt water is on every coast. A place to take it stands for some ten kilometres.
    // Beds that cover much of the land lie over one another by about a third.
    let count = if sea { places.len() as f64 * g.spacing_km / 10.0 } else { gets / mean * if ordinary { 1.4 } else { 1.0 } };
    // Where a common stone would make tens of thousands of quarries' worth of outlines,
    // one outline stands for several beside each other.
    let held = limit::hold("planet.beds_of_a_kind", count, 0.0, 5000.0);
    let larger = if held > 0.0 { count / held } else { 1.0 };

    // Every spot draws its turn, the better suited ones mostly an early one, and beds are
    // laid in that order until the land that has one within reach is as much as was asked.
    // Where a bed lies already no other of its kind begins, and ground under two counts once.
    let of = |s: &Spot| luck.nth(s.age as i64).nth(s.p as i64);
    let mut turns: Vec<(f64, u32)> = spots.par_iter().enumerate().with_min_len(1024).map(|(i, s)| (-maths::ln(of(s).why("is there").unit().max(1e-300)) / weight(s), i as u32)).collect();
    turns.par_sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut left = if sea { held } else { gets };
    for (_, i) in turns {
        let s = &spots[i as usize];
        if taken[s.p as usize] { continue; }
        let one = of(s);
        let across = lo * maths::pow(hi / lo, one.why("across").unit()) * if sea { 1.0 } else { larger };
        // The last one is as likely as what is left lets it be.
        let asks = if sea { 1.0 } else { across };
        if left < asks && !one.why("the last").happens(left / asks) { break; }
        let reach = maths::sqrt(across / maths::PI);
        taken[s.p as usize] = true;
        let (mut new, mut all) = (1.0, 1.0);
        if reach > g.spacing_km * 0.6 {
            for (q, _) in round_about(net, g.planet.settings.radius_km, s.p, reach) {
                if q == s.p as usize { continue; }
                all += 1.0;
                if !taken[q] && g.now[q].land { new += 1.0; }
                taken[q] = true;
            }
        }
        beds.push(shape::bed(g, id, ore, f, s, across, common, one));
        left -= asks * new / all;
        if left <= 0.0 { break; }
    }
}
