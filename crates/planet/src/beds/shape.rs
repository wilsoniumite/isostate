//! The body itself: its outline seen from above, how it dips, how thick and rich it is,
//! and whether anybody who walks there could see it.

use super::places::{Lie, Spot};
use super::{Ground, RICHER_BEDS, THICKER_BEDS};
use crate::Bed;
use crate::net::arrow::*;
use crate::place::east_north;
use crate::strata::column::of_age;
use crate::{Water, Way};
use base::*;
use facts::{Formed, Ore};

/// A sheet of ore that begins no deeper than this is laid bare by every ditch and every furrow.
pub const SHOWS_TO_M: f64 = 3.0;

base::givens! { pub(crate) GIVENS:
    /// Share of an outline and its thickness that is filled with ore: bodies thin out towards their edge.
    FILLED = 0.7, "share", Chosen, "a lens fills two thirds of its box";
    /// Loose ground deeper than this hides what lies below it from anybody who passes.
    HIDES = 5.0, "m", Chosen, "streams cut through less than that in many places";
    /// Beds in layers seldom lie steeper than this where they can still be followed as one.
    STEEPEST_LAYER = 700.0, "m a km", Unchecked, "35 degrees";
}

/// How something rises over the ages' net at a point: so much for each kilometre east and
/// north. Points that have no value are left out.
fn rises(g: &Ground, p: usize, value: impl Fn(usize) -> Option<f64>) -> (f64, f64) {
    let net = &g.planet.old_net;
    let at = net.arrow(p);
    let (east, north) = east_north(at);
    let Some(here) = value(p) else { return (0.0, 0.0) };
    let (mut xx, mut xy, mut yy, mut xv, mut yv) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for q in net.around(p) {
        let Some(v) = value(*q as usize) else { continue };
        let d = times(sub(net.arrow(*q as usize), at), g.planet.settings.radius_km);
        let (x, y, v) = (dot(d, east), dot(d, north), v - here);
        xx += x * x;
        xy += x * y;
        yy += y * y;
        xv += x * v;
        yv += y * v;
    }
    let det = xx * yy - xy * xy;
    if det < 1e-9 * (xx + yy) * (xx + yy) { return (0.0, 0.0); }
    ((yy * xv - xy * yv) / det, (xx * yv - xy * xv) / det)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn bed(g: &Ground, id: OreId, ore: &Ore, f: &Formed, s: &Spot, across_km2: f64, common: f64, luck: Chance) -> Bed {
    let (net, skin, radius) = (&g.planet.net, &g.planet.skin, g.planet.settings.radius_km);
    let old_p = s.p as usize;
    let quarter = maths::PI / 2.0;

    // The middle lies anywhere round the point that spoke for it, but on dry land.
    let mut middle = net.arrow(s.fine as usize);
    let mut under = s.fine as usize;
    if !matches!(s.lie, Lie::River | Lie::Coast) {
        let (e, n) = east_north(middle);
        let angle = luck.why("which side").between(0.0, maths::TAU);
        let off = luck.why("how far off").between(0.0, 0.45) * g.spacing_km / radius;
        let there = step(middle, add(times(e, maths::cos(angle)), times(n, maths::sin(angle))), off);
        let q = net.nearest_from(there, under);
        if skin.water[q] == Water::Dry { (middle, under) = (there, q); }
    }
    let (east, north) = east_north(middle);

    // How it lies: angles count from the east, turning towards the north.
    let any = luck.why("lies").between(0.0, maths::TAU);
    let ratio = |lo: f64, hi: f64| luck.why("how long").between(lo, hi);
    let (along, dips_to, dips, long) = match s.lie {
        Lie::Layer => {
            // The layer is higher here and lower there: that is its dip.
            let level = |q: usize| of_age(&g.planet.layers[q], s.age).map(|l| skin.height[g.now[q].fine as usize] as f64 - l.0 as f64);
            let (x, y) = rises(g, old_p, level);
            let steep = maths::hypot(x, y).min(STEEPEST_LAYER.value);
            let to = if steep > 0.5 { maths::atan2(-y, -x) } else { any };
            (to + quarter, to, steep, ratio(1.2, 2.6))
        }
        Lie::Crack => {
            // Cracks run with the range and stand steep.
            let (x, y) = rises(g, old_p, |q| g.planet.past.fold.get(q).map(|f| *f as f64));
            let run = if maths::hypot(x, y) > 0.004 { maths::atan2(y, x) + quarter + luck.why("askew").between(-0.4, 0.4) } else { any };
            let side = if luck.why("which way down").happens(0.5) { quarter } else { -quarter };
            (run, run + side, luck.why("steep").between(1200.0, 6000.0), ratio(5.0, 14.0))
        }
        Lie::Lump => (any, luck.why("dips to").between(0.0, maths::TAU), luck.why("steep").between(0.0, 300.0), ratio(1.0, 1.7)),
        Lie::Skin => (any, any, 0.0, ratio(1.0, 2.5)),
        Lie::River => {
            // Along the water, as it goes over the next stretch.
            let (mut a, mut b) = (under, under);
            for _ in 0..4 { b = skin.down[b] as usize; }
            if b == a { a = net.around(under).first().map_or(under, |q| *q as usize); }
            let d = sub(net.arrow(b), net.arrow(a));
            (maths::atan2(dot(d, north), dot(d, east)), any, 0.0, ratio(4.0, 9.0))
        }
        Lie::Coast => {
            let (x, y) = rises(g, old_p, |q| g.to_sea[q].is_some().then_some(g.to_sea[q].km as f64));
            (maths::atan2(y, x) + quarter, maths::atan2(-y, -x), 0.0, ratio(5.0, 10.0))
        }
    };

    // An oval with an uneven edge, turning left.
    let (a, b) = (maths::sqrt(across_km2 * long / maths::PI), maths::sqrt(across_km2 / long / maths::PI));
    let corners = 9 + (maths::sqrt(across_km2) as usize).min(15);
    let wave = |k: &str| luck.why(k).between(0.0, maths::TAU);
    let (w2, w3, w5) = (wave("bay two"), wave("bay three"), wave("bay five"));
    let (ca, sa) = (maths::cos(along), maths::sin(along));
    let offs: Vec<(f64, f64)> = (0..corners)
        .map(|i| {
            let t = maths::TAU * i as f64 / corners as f64;
            let k = 1.0 + 0.16 * maths::sin(2.0 * t + w2) + 0.13 * maths::sin(3.0 * t + w3) + 0.08 * maths::sin(5.0 * t + w5);
            let (x, y) = (a * k * maths::cos(t), b * k * maths::sin(t));
            (x * ca - y * sa, x * sa + y * ca)
        })
        .collect();
    let there = |x: f64, y: f64| unit(add(middle, times(add(times(east, x), times(north, y)), 1.0 / radius)));
    let edge: Vec<Way> = offs.iter().map(|(x, y)| way(there(*x, *y))).collect();

    let (lo, hi) = (f.thick_m[0].max(0.05), f.thick_m[1].max(f.thick_m[0]).max(0.05));
    let thick = lo * maths::pow(hi / lo, luck.why("thick").unit()) * maths::pow(common, THICKER_BEDS.value);
    // A common metal is found nearer the surface too, where it does not hang on a layer.
    let top = if matches!(s.lie, Lie::Crack | Lie::Lump) { s.deep_m as f64 * maths::pow(common, -0.15) } else { s.deep_m as f64 };
    let top = top.clamp(f.depth_m[0], f.depth_m[1].max(f.depth_m[0]));

    let rich = maths::pow(common, RICHER_BEDS.value) * luck.why("rich").around(1.0, 0.2);
    let grade = f.grade.map(|x| (x * rich).clamp(0.0, 0.99));
    let split_sum: f64 = f.split.iter().sum::<f64>().max(1e-9);
    let weighs = if ore.density > 0.0 { ore.density } else { 2.6 };
    let rock_t = across_km2 * 1.0e6 * thick * FILLED.value * weighs;
    let tonnes = std::array::from_fn(|i| rock_t * f.split[i] / split_sum * grade[i]);

    // It shows where the ground is cut down to it: a valley, or the side to which it
    // rises. Looked for at the middle, half way out and at the edge.
    let level = skin.height[under] as f64 - top;
    let (cd, sd) = (maths::cos(dips_to), maths::sin(dips_to));
    let seen = |x: f64, y: f64| {
        let q = net.nearest_from(there(x, y), under);
        let bed = level - dips * (x * cd + y * sd);
        // On the ground a sheet of soil goes up and down with it.
        let on_top = matches!(s.lie, Lie::Skin | Lie::River | Lie::Coast) && top < SHOWS_TO_M;
        (on_top || bed > skin.height[q] as f64 - 2.0) && (on_top || (skin.cover_m[q] as f64) < HIDES.value) && skin.water[q] == Water::Dry
    };
    let shows = ore.shows && (seen(0.0, 0.0) || offs.iter().any(|(x, y)| seen(x * 0.5, y * 0.5) || seen(x * 0.95, y * 0.95)));

    Bed {
        key: key_of("bed").and(ore.key.0).and(f.origin as u64).and(s.age as u64).and(s.p as u64),
        ore: id,
        origin: f.origin,
        age: s.age,
        middle: way(middle),
        edge,
        top_m: top as f32,
        dips_m_km: dips as f32,
        dips_to: dips_to.rem_euclid(maths::TAU) as f32,
        thick_m: thick as f32,
        grade: grade.map(|x| x as f32),
        tonnes,
        shows,
    }
}
