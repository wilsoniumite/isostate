//! What a finished planet is made of, counted: rock by kind, soft rock and ore within
//! reach, heights, level ground and steep. For looking at by whoever works on the making.
//! No rule reads any of it, and no planet is made to come out by it.

use crate::net::LOT;
use crate::net::spread::round_about;
use crate::place::{far_km, lies_under};
use crate::region::card::PITS_REACH_M;
use crate::strata::Rocks;
use crate::work::Marks;
use crate::{Bed, Counted, CountedAge, Laid, Planet, Water};
use base::*;
use facts::{Catalogue, Origin};
use rayon::prelude::*;

/// Sides of the heights that are told apart, in metres.
pub(crate) const HEIGHTS_M: [f64; 6] = [100.0, 200.0, 500.0, 1000.0, 2000.0, 3000.0];
/// Depths at which soft rock is looked for: a quarry, a shallow pit, a deep one.
pub(crate) const DEPTHS_M: [f64; 3] = [30.0, 100.0, 500.0];

fn laid(rocks: &Rocks, rock: RockId) -> Laid {
    let r = rocks;
    if [r.granite, r.gneiss].contains(&rock) {
        Laid::Old
    } else if [r.schist, r.slate, r.quartzite, r.marble].contains(&rock) {
        Laid::Baked
    } else if [r.basalt, r.ophiolite].contains(&rock) {
        Laid::Lava
    } else if [r.limestone, r.chalk].contains(&rock) {
        Laid::Lime
    } else if [r.sandstone, r.red_sandstone, r.shale, r.salt].contains(&rock) {
        Laid::Mud
    } else {
        Laid::Loose
    }
}

pub(crate) fn count(planet: &Planet, all: &Catalogue) -> Counted {
    let mut c = Counted::default();
    let (net, old, skin) = (&planet.net, &planet.old_net, &planet.skin);
    if net.is_empty() || old.is_empty() || planet.layers.len() != old.len() { return c; }
    let rocks = Rocks::find(all);
    let radius = planet.settings.radius_km;
    let dry = |p: usize| !matches!(skin.water[p], Water::Sea | Water::Lake(_));

    // The finished ground.
    let mut open: Table<RockId, f64> = Table::filled(all.rocks.len(), 0.0);
    let mut lies: Vec<(f64, f64)> = Vec::new();
    let leans: Vec<f64> = (0..net.len())
        .into_par_iter()
        .with_min_len(LOT)
        .map(|p| {
            let rise = |q: usize| (skin.height[q].max(0.0) - skin.height[p].max(0.0)).abs() as f64 / (far_km(net, radius, p, q) * 1000.0);
            net.around(p).iter().map(|q| rise(*q as usize)).fold(0.0, f64::max)
        })
        .collect();
    let high_plain = |p: usize| skin.height[p] > 300.0 && leans[p] < 0.02;
    for p in (0..net.len()).filter(|p| dry(*p)) {
        let km2 = net.area_km2[p] as f64;
        c.land_km2 += km2;
        if let Some(sum) = open.get_mut(skin.rock[p]) { *sum += km2; }
        c.open[laid(&rocks, skin.rock[p]) as usize] += km2;
        if leans[p] < 0.01 { c.level += km2; }
        if leans[p] > 0.10 { c.steep += km2; }
        if high_plain(p) { c.high_plain += km2; }
        lies.push((skin.height[p] as f64, km2));
    }
    let land = c.land_km2.max(1e-9);
    c.lakes = (0..net.len()).filter(|p| matches!(skin.water[*p], Water::Lake(_))).map(|p| net.area_km2[p] as f64).sum::<f64>() / land;
    c.largest_river = skin.flow.iter().copied().fold(0.0, f32::max) as f64;
    let spacing_km = net.spacing_km(radius);
    let mut gorges: Vec<(usize, f64)> = (0..net.len())
        .into_par_iter()
        .with_min_len(LOT)
        .filter(|p| dry(*p) && skin.flow[*p] > 5.0)
        .filter_map(|p| {
            let near = round_about(net, radius, p as u32, 3.0);
            // A rim may lean more than the plain behind it.
            let rims: Vec<f64> = near.iter().map(|(q, _)| *q as usize).filter(|q| skin.height[*q] > skin.height[p] + 200.0 && leans[*q] < 0.05).map(|q| (skin.height[q] - skin.height[p]) as f64).collect();
            (rims.len() * 5 > near.len()).then(|| (p, rims.iter().sum::<f64>() / rims.len() as f64))
        })
        .collect();
    c.canyon_km = gorges.len() as f64 * spacing_km;
    // The one with the most of its own round it is the middle of the longest, and so on.
    while c.canyons.len() < 5 && !gorges.is_empty() {
        const WITHIN_KM: f64 = 10.0;
        let round = |p: usize| gorges.iter().filter(|(q, _)| far_km(net, radius, p, *q) < WITHIN_KM).count();
        let Some(middle) = gorges.iter().map(|g| g.0).max_by_key(|p| (round(*p), std::cmp::Reverse(*p))) else { break };
        let (own, rest): (Vec<_>, Vec<_>) = gorges.iter().copied().partition(|(q, _)| far_km(net, radius, middle, *q) < WITHIN_KM);
        c.canyons.push((net.points[middle].lat_lon(), own.len() as f64 * spacing_km, own.iter().map(|g| g.1).sum::<f64>() / own.len() as f64));
        gorges = rest;
    }
    lies.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut below = 0.0;
    for (h, km2) in &lies {
        below += km2;
        if below * 2.0 >= land && c.middle_m == 0.0 { c.middle_m = *h; }
        for (i, to) in HEIGHTS_M.iter().enumerate() {
            if h < to { c.under[i] += km2 / land; }
        }
    }
    c.highest_m = lies.last().map_or(0.0, |l| l.0);
    c.rocks = open.iter().filter(|(_, km2)| **km2 > 0.0).map(|(r, km2)| (r, km2 / land)).collect();
    c.rocks.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    for x in c.open.iter_mut().chain([&mut c.level, &mut c.steep, &mut c.high_plain]) { *x /= land; }

    // What lies below it, on the net of the ages.
    let on_land: Vec<bool> = old.points.par_iter().with_min_len(LOT).map(|w| dry(net.nearest(*w))).collect();
    let mut thick: Vec<(f64, f64)> = Vec::new();
    let mut whole = 0.0;
    for p in (0..old.len()).filter(|p| on_land[*p]) {
        let (km2, column) = (old.area_km2[p] as f64, &planet.layers[p]);
        whole += km2;
        if let Some(l) = column.first() { c.solid[laid(&rocks, l.rock) as usize] += km2; }
        let soft = |l: &&crate::Layer| matches!(laid(&rocks, l.rock), Laid::Lime | Laid::Mud);
        let lime = column.iter().find(|l| laid(&rocks, l.rock) == Laid::Lime || l.rock == rocks.marble);
        for (i, to) in DEPTHS_M.iter().enumerate() {
            if lime.is_some_and(|l| (l.from_m as f64) < *to) { c.lime[i] += km2; }
        }
        // An empty sum is a nought with a minus before it.
        thick.push((column.iter().filter(soft).map(|l| (l.to_m - l.from_m) as f64).sum::<f64>().max(0.0), km2));
    }
    let whole = whole.max(1e-9);
    for x in c.solid.iter_mut().chain(c.lime.iter_mut()) { *x /= whole; }
    c.soft_m = thick.iter().map(|(m, km2)| m * km2).sum::<f64>() / whole;
    thick.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut below = 0.0;
    c.soft_middle_m = thick.iter().find(|(_, km2)| { below += km2; below * 2.0 >= whole }).map_or(0.0, |t| t.0);

    let ores: Vec<OreId> = all.ores.ids().collect();
    c.ores = ores
        .par_iter()
        .map(|ore| {
            let beds: Vec<&Bed> = planet.beds.iter().map(|(_, b)| b).filter(|b| b.ore == *ore).collect();
            (*ore, beds.len(), in_reach(planet, &beds, &on_land) / whole)
        })
        .collect();

    // What each age was like, on the ground that is land today.
    c.ages = (0..planet.past.marks.len())
        .map(|a| {
            let share = |mark: u32| (0..old.len()).filter(|p| on_land[*p] && planet.past.was(a, *p, mark)).map(|p| old.area_km2[p] as f64).sum::<f64>() / whole;
            let left = |is: &dyn Fn(Laid) -> bool| {
                let of = |p: usize| planet.layers[p].iter().filter(|l| l.age as usize == a && is(laid(&rocks, l.rock))).map(|l| (l.to_m - l.from_m) as f64).sum::<f64>().max(0.0);
                (0..old.len()).filter(|p| on_land[*p]).map(|p| of(p) * old.area_km2[p] as f64).sum::<f64>() / whole
            };
            CountedAge {
                sea: share(Marks::SHALLOW_SEA),
                swamp: share(Marks::SWAMP),
                desert: share(Marks::DESERT),
                range: share(Marks::ARC | Marks::COLLISION),
                cut_m: (0..old.len()).filter(|p| on_land[*p]).map(|p| planet.past.cut.get(a).map_or(0.0, |c| c[p] as f64) * old.area_km2[p] as f64).sum::<f64>() / whole,
                lime_left_m: left(&|l| l == Laid::Lime),
                mud_left_m: left(&|l| l == Laid::Mud),
            }
        })
        .collect();
    c
}

/// Square kilometres of land that have one of these beds under them within reach of a pit,
/// or of a well for what flows. A bed smaller than what one point stands for counts with
/// its own size.
fn in_reach(planet: &Planet, beds: &[&Bed], on_land: &[bool]) -> f64 {
    let (old, radius) = (&planet.old_net, planet.settings.radius_km);
    let held: Vec<Vec<(u32, f64)>> = beds
        .par_iter()
        .map(|bed| {
            if bed.top_m as f64 > PITS_REACH_M.value && bed.origin != Origin::ShutInSeaMud { return Vec::new(); }
            let from = old.nearest(bed.middle);
            let off = |w: &crate::Way| {
                let (a, b) = (w.0, bed.middle.0);
                maths::sqrt((0..3).map(|i| ((a[i] - b[i]) as f64) * ((a[i] - b[i]) as f64)).sum::<f64>()) * radius
            };
            let far: Vec<f64> = bed.edge.iter().map(off).collect();
            let reach = far.iter().copied().fold(0.0, f64::max);
            // A wheel of triangles round the middle, for its size.
            let corners = far.len().max(3) as f64;
            let size = far.iter().map(|r| r * r).sum::<f64>() / corners * maths::PI;
            let under: Vec<(u32, f64)> = round_about(old, radius, from as u32, reach + old.spacing_km(radius))
                .into_iter()
                .filter(|(p, _)| on_land[*p] && lies_under(bed, old.points[*p]))
                .map(|(p, _)| (p as u32, 1.0))
                .collect();
            if !under.is_empty() || !on_land[from] { return under; }
            vec![(from as u32, (size / old.area_km2[from].max(1e-6) as f64).min(1.0))]
        })
        .collect();
    let mut free = vec![1.0f64; old.len()];
    for (p, share) in held.into_iter().flatten() { free[p as usize] *= 1.0 - share; }
    free.iter().enumerate().map(|(p, f)| (1.0 - f) * old.area_km2[p] as f64).sum()
}
