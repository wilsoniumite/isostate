//! What each layer of the planet screen paints: the ground as one would see it from far
//! above in a month, or one thing about it in plain steps.

use super::BallLayer;
use super::shape::Spread;
use super::state::{State, step_between};
use crate::GroundInk;
use crate::ground::grain::unit;
use base::*;
use planet::{Bed, Climate, Net, Planet, Water, Way};
use rayon::prelude::*;

type Rgb = [f32; 3];

const fn hex(n: u32) -> Rgb { [((n >> 16) & 255) as f32 / 255.0, ((n >> 8) & 255) as f32 / 255.0, (n & 255) as f32 / 255.0] }
fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
/// 0 at `from`, 1 at `to`, smooth between.
fn ease(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

const SHALLOW: Rgb = hex(0x9fcbe6);
const SHELF: Rgb = hex(0x5b97cf);
const DEEP: Rgb = hex(0x1c3a7c);
const LAKE: Rgb = hex(0x6fa9d8);
const SNOW: Rgb = hex(0xf6f8f9);
const ICE: Rgb = hex(0xe4eff4);
const BARE: Rgb = hex(0xa99a86);
/// Land that only carries what is laid over it.
const PALE: Rgb = hex(0xe9e2d2);
const PALE_SEA: Rgb = hex(0xc9d8e2);

fn ground_of(c: Climate) -> (Rgb, GroundInk) {
    match c {
        Climate::Rainforest => (hex(0x2c8a45), GroundInk::ForestFloor),
        Climate::Monsoon => (hex(0x4f9f49), GroundInk::ForestFloor),
        Climate::Savanna => (hex(0xc4b75f), GroundInk::DryGrass),
        Climate::HotDesert => (hex(0xefcb97), GroundInk::Sand),
        Climate::ColdDesert => (hex(0xdccdb1), GroundInk::Sand),
        Climate::Steppe => (hex(0xccca86), GroundInk::DryGrass),
        Climate::DrySummer => (hex(0x9fb35c), GroundInk::DryGrass),
        Climate::Temperate => (hex(0x69ac56), GroundInk::Grass),
        Climate::NorthernForest => (hex(0x3f7560), GroundInk::ForestFloor),
        Climate::Tundra => (hex(0x9aa58f), GroundInk::Tundra),
        Climate::Ice => (SNOW, GroundInk::Ice),
    }
}

/// Twelve soft tints that no two neighbours are likely to share, for things with a number
/// and no order: plates, rocks.
fn tint(n: usize) -> Rgb {
    const TINTS: [u32; 14] = [
        0xd98f7a, 0x8fb7c9, 0xc9c06d, 0x9a8fc0, 0x86b58a, 0xd9ad6c, 0xb87f9b, 0x7fa3a0, 0xcfa9a0, 0xa7b86c, 0x8a93b0, 0xd6c5a0, 0x9c8468, 0xb7a0c9,
    ];
    let base = hex(TINTS[n % TINTS.len()]);
    // The second round of numbers is a shade darker than the first.
    mix(base, [0.25, 0.22, 0.2], (n / TINTS.len()).min(3) as f32 * 0.18)
}

pub(super) fn paint(state: &State, net: &Spread, layer: BallLayer, month: f32) -> (Vec<Rgb>, Vec<GroundInk>) {
    let more = More::of(state, net, layer);
    net.near.par_iter().enumerate().map(|(i, p)| one(state, &more, layer, month, i, *p as usize)).unzip()
}

/// What a layer needs that does not lie on the net that is drawn.
struct More {
    /// The point of the net of the ages under each drawn point.
    old: Vec<u32>,
    /// How much of an ore lies at each point of the drawn state's net, 0 to 255.
    ore: Vec<u8>,
}

impl More {
    fn of(state: &State, net: &Spread, layer: BallLayer) -> More {
        let mut more = More { old: Vec::new(), ore: Vec::new() };
        let Some((planet, ages)) = state.old else { return more };
        match layer {
            BallLayer::Ore(ore) => more.ore = ore_marks(state.net, planet, ore, ages),
            BallLayer::Plates | BallLayer::Swamps | BallLayer::CrustAge if !planet.old_net.is_empty() => {
                more.old = net.near.par_iter().map(|p| planet.old_net.nearest(state.net.points[*p as usize]) as u32).collect();
            }
            _ => {}
        }
        more
    }
}

fn one(state: &State, more: &More, layer: BallLayer, month: f32, i: usize, p: usize) -> (Rgb, GroundInk) {
    let water = state.water(p);
    let wet = matches!(water, Water::Sea | Water::Lake(_));
    let (seen, ink) = ground(state, p, water, month);
    // Under everything but the ground itself land and sea only say where they are.
    let pale = if wet { mix(PALE_SEA, seen, 0.25) } else { mix(PALE, seen, 0.12) };
    let colour = match layer {
        BallLayer::Ground => seen,
        BallLayer::Rivers => pale,
        BallLayer::Height => height(state.height[p] - state.sea_m, water),
        BallLayer::Climate => if wet { mix(seen, DEEP, 0.1) } else { ground_of(state.climate(p)).0 },
        BallLayer::Rock => match state.rock.get(p) {
            Some(r) if wet => mix(tint(r.index()), DEEP, 0.55),
            Some(r) => tint(r.index()),
            None => pale,
        },
        BallLayer::Ore(_) => {
            let much = std::iter::once(p).chain(state.net.around(p).iter().map(|q| *q as usize)).filter_map(|q| more.ore.get(q)).max().copied().unwrap_or(0);
            if much == 0 { pale } else { mix(hex(0xe7a35a), hex(0x9c1f2b), much as f32 / 255.0) }
        }
        BallLayer::Plates => plates(state, more, i, p, wet),
        BallLayer::Ice => ice(state, p, water, pale),
        BallLayer::Swamps => {
            let swamp = match state.today {
                Some(t) => !wet && t.skin.wet.get(p).is_some_and(|w| *w > 0.75),
                None => state.swamp.get(p) == Some(&true),
            };
            if swamp { hex(0x3c6b3a) } else { pale }
        }
        BallLayer::CrustAge => match (state.old, more.old.get(i)) {
            (Some((planet, ages)), Some(q)) => match crust_age(planet, *q as usize, ages) {
                Some(old) if wet => mix(age_ink(old), DEEP, 0.45),
                Some(old) => age_ink(old),
                None => pale,
            },
            _ => pale,
        },
    };
    (colour, ink)
}

// ---------------------------------------------------------------- the ground as it looks

fn between(months: &[f32; 12], month: f32) -> f32 {
    // A month's mean belongs to its middle.
    let at = (month - 0.5).rem_euclid(12.0);
    let i = at as usize % 12;
    months[i] + (months[(i + 1) % 12] - months[i]) * at.fract()
}

/// Warmth at a time of the year, from the mean of the year and its one swing. The planet keeps each month in whole
/// degrees, and with those of one month every degree was a ring of its own round the frozen sea. Of all twelve together
/// most of that is gone.
fn warm_at(months: &[f32; 12], month: f32) -> f32 {
    let weigh = |m: usize| 1.0 + 2.0 * ((m as f32 + 0.5 - month) / 12.0 * std::f32::consts::TAU).cos();
    months.iter().enumerate().map(|(m, c)| c * weigh(m)).sum::<f32>() / 12.0
}

fn ground(state: &State, p: usize, water: Water, month: f32) -> (Rgb, GroundInk) {
    let (warmth, rain) = state.sky(p);
    let now = warm_at(&warmth, month);
    match water {
        Water::Ice => return (mix(ICE, SNOW, ease(4.0, -8.0, now)), GroundInk::Ice),
        Water::Sea => {
            let deep = (state.sea_m - state.height[p]).max(0.0);
            let open = sea(deep);
            // The sea freezes later than a pond, and first where it is shallow.
            // Where the whole year was rounded alike, far out by the ice, a step of a degree is left: it lies there in floes.
            let floes = unit(key_of("floes"), p as u64) as f32 - 0.5;
            let frozen = ease(-4.0, -12.0, now + floes + ease(0.0, 400.0, deep) * 3.0);
            let ink = if frozen > 0.5 { GroundInk::Ice } else if deep < 200.0 { GroundInk::Shallow } else { GroundInk::Deep };
            return (mix(open, ICE, frozen * 0.92), ink);
        }
        Water::Lake(_) => {
            let frozen = ease(-1.0, -7.0, now);
            return (mix(LAKE, ICE, frozen * 0.9), if frozen > 0.5 { GroundInk::Ice } else { GroundInk::Lake });
        }
        Water::Dry => {}
    }
    let climate = Climate::of(&warmth, &rain);
    let (mut colour, mut ink) = ground_of(climate);
    // Green after rain and bleached without it; brown while the leaves are off.
    let fallen = between(&rain, month - 0.7);
    let thirsts = 20.0 + now.max(0.0) * 4.0;
    let lush = ease(0.2, 1.1, fallen / thirsts);
    match climate {
        Climate::Savanna | Climate::Steppe | Climate::DrySummer | Climate::Monsoon => {
            colour = mix(mix(colour, hex(0xd8c480), 0.35), mix(colour, hex(0x7fb255), 0.45), lush);
        }
        Climate::Temperate | Climate::NorthernForest => colour = mix(colour, hex(0x9d8f62), ease(7.0, -1.0, now) * 0.45),
        Climate::Tundra => colour = mix(colour, hex(0x8fae78), ease(3.0, 9.0, now) * 0.5),
        _ => {}
    }
    // Bare rock where it is steep or too high for anything to grow.
    let steep = slope(state, p);
    let high = (state.height[p] - state.sea_m).max(0.0);
    let bare = (ease(0.10, 0.42, steep) * 0.6).max(ease(2200.0, 3600.0, high) * 0.7);
    if bare > 0.35 { ink = GroundInk::Scree; }
    colour = mix(colour, BARE, bare);
    // Snow needs cold and something that falls; it slides off what is steep.
    let falls = ease(2.0, 18.0, rain.iter().sum::<f32>() / 12.0);
    let snow = ease(1.0, -6.0, now) * (0.25 + 0.75 * falls) * (1.0 - ease(0.35, 0.9, steep) * 0.5);
    if snow > 0.6 { ink = GroundInk::Ice; }
    (mix(colour, SNOW, snow), ink)
}

/// Pale over the shallows and deep blue beyond.
fn sea(deep_m: f32) -> Rgb { if deep_m < 200.0 { mix(SHALLOW, SHELF, (deep_m / 200.0).sqrt()) } else { mix(SHELF, DEEP, 1.0 - (-(deep_m - 200.0) / 1300.0).exp()) } }

/// Rise over run between a point and its neighbours, the steepest of them.
fn slope(state: &State, p: usize) -> f32 {
    let net = state.net;
    let a = net.points[p].0;
    let mut most = 0f32;
    for q in net.around(p) {
        let b = net.points[*q as usize].0;
        let far = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt() * state.radius_km as f32 * 1000.0;
        most = most.max((state.height[p] - state.height[*q as usize]).abs() / far.max(1.0));
    }
    // Over a wider stretch the same hill looks gentler.
    let wide_km = (net.area_km2.get(p).copied().unwrap_or(0.4)).sqrt();
    most * wide_km.max(0.6).sqrt()
}

// ---------------------------------------------------------------- plain steps

fn height(above_m: f32, water: Water) -> Rgb {
    const STEPS: [(f32, u32); 9] = [
        (-4000.0, 0x17306c), (-1000.0, 0x4a84bd), (-1.0, 0x9accdf), (0.0, 0x4c8c45), (300.0, 0x7da658), (800.0, 0xbcb26c), (1600.0, 0xa9784a), (2800.0, 0x7b6257), (4000.0, 0xc4bfbd),
    ];
    if let Water::Lake(_) = water { return LAKE; }
    // Low land that no sea reaches is green and not blue.
    let x = if matches!(water, Water::Sea) { above_m.min(-1.0) } else { above_m.max(0.0) };
    let i = STEPS.partition_point(|s| s.0 <= x);
    if i == 0 { return hex(STEPS[0].1); }
    if i == STEPS.len() { return mix(hex(STEPS[i - 1].1), SNOW, (x - 4000.0) / 3000.0); }
    let (a, b) = (STEPS[i - 1], STEPS[i]);
    mix(hex(a.1), hex(b.1), (x - a.0) / (b.0 - a.0))
}

fn plates(state: &State, more: &More, i: usize, p: usize, wet: bool) -> Rgb {
    let shade = |c: Rgb, edge: bool| {
        let c = if wet { mix(c, DEEP, 0.35) } else { c };
        if edge { mix(c, [0.35, 0.12, 0.1], 0.65) } else { c }
    };
    if let Some(mine) = state.plate.get(p) {
        let edge = state.net.around(p).iter().any(|q| state.plate.get(*q as usize) != Some(mine));
        return shade(tint(*mine as usize), edge);
    }
    let (Some((planet, _)), Some(q)) = (state.old, more.old.get(i)) else { return PALE };
    let Some(last) = planet.ages.last() else { return PALE };
    let Some(mine) = last.plate.get(*q as usize) else { return PALE };
    let edge = planet.old_net.around(*q as usize).iter().any(|r| last.plate.get(*r as usize) != Some(mine));
    shade(tint(*mine as usize), edge)
}

/// Where ice lies, and in a paler blue where it once lay and what it left can still be seen.
fn ice(state: &State, p: usize, water: Water, pale: Rgb) -> Rgb {
    if matches!(water, Water::Ice) || state.ice.get(p) == Some(&true) { return SNOW; }
    let was = state.today.and_then(|t| t.skin.iced.get(p)).copied().unwrap_or(0.0);
    mix(pale, hex(0x6fb3d6), was * 0.8)
}

/// The age in which the lowest layer that still lies there was laid down.
fn crust_age(planet: &Planet, q: usize, ages: usize) -> Option<f32> {
    let first = planet.layers.get(q)?.iter().map(|l| l.age as usize).filter(|a| *a < ages.max(1)).min()?;
    Some(1.0 - first as f32 / (planet.ages.len().max(2) - 1) as f32)
}
/// Young crust is pale and old crust is red.
fn age_ink(old: f32) -> Rgb { if old < 0.5 { mix(hex(0xf6ecc0), hex(0xe59a5b), old * 2.0) } else { mix(hex(0xe59a5b), hex(0x7a2233), old * 2.0 - 1.0) } }

// ---------------------------------------------------------------- ore

/// Marks the points over each bed of an ore that had been laid down by then. The deeper it
/// lies the paler the mark, because what lies deep is little use for a long time.
fn ore_marks(net: &Net, planet: &Planet, ore: OreId, ages: usize) -> Vec<u8> {
    let mut marks = vec![0u8; net.len()];
    let mut seen = vec![u32::MAX; net.len()];
    let mut queue: Vec<u32> = Vec::new();
    for (id, bed) in planet.beds.iter().filter(|(_, b)| b.ore == ore && (b.age as usize) < ages.max(1)) {
        let much = step_between(&[(0.0, 255.0), (150.0, 200.0), (600.0, 120.0), (2000.0, 40.0)], bed.top_m) as u8;
        let edge = Flat::of(bed);
        let first = net.nearest(bed.middle) as u32;
        // Even a bed smaller than a piece of the net is worth a mark.
        marks[first as usize] = marks[first as usize].max(much);
        seen[first as usize] = id.0;
        queue.clear();
        queue.push(first);
        while let Some(p) = queue.pop() {
            for q in net.around(p as usize) {
                let q = *q as usize;
                if seen[q] == id.0 { continue; }
                seen[q] = id.0;
                if !edge.holds(net.points[q]) { continue; }
                marks[q] = marks[q].max(much);
                queue.push(q as u32);
            }
        }
    }
    marks
}

/// The outline of a bed looked at from straight above its middle, where the ball seems flat.
struct Flat { middle: glam::Vec3, east: glam::Vec3, north: glam::Vec3, edge: Vec<[f32; 2]> }

impl Flat {
    fn of(bed: &Bed) -> Flat {
        let middle = glam::Vec3::from_array(bed.middle.0).normalize_or_zero();
        let hint = if middle.z.abs() < 0.9 { glam::Vec3::Z } else { glam::Vec3::X };
        let east = hint.cross(middle).normalize_or_zero();
        let mut f = Flat { middle, east, north: middle.cross(east), edge: Vec::new() };
        f.edge = bed.edge.iter().filter_map(|w| f.at(*w)).collect();
        f
    }
    fn at(&self, w: Way) -> Option<[f32; 2]> {
        let w = glam::Vec3::from_array(w.0);
        let up = w.dot(self.middle);
        (up > 0.1).then(|| [w.dot(self.east) / up, w.dot(self.north) / up])
    }
    fn holds(&self, w: Way) -> bool {
        let Some([x, y]) = self.at(w) else { return false };
        let e = &self.edge;
        let mut inside = false;
        for i in 0..e.len() {
            let (a, b) = (e[i], e[(i + 1) % e.len()]);
            if (a[1] > y) != (b[1] > y) && x < a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) { inside = !inside; }
        }
        inside
    }
}
