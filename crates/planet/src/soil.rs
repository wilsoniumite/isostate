//! The ground that plants stand in: how deep the loose stuff over the rock is, how near
//! the water in it stands, and how good it is before anybody has ploughed it (design
//! pages 4 and 5).
//!
//! What matters most is how a place lies to its river. A point is followed down to the
//! first water, and the metres it stands above that water tell whether it is flooded,
//! moist or dry (Rennó and others 2008). A flood plain gets silt from every flood and is
//! the best soil there is. Loess is nearly as good. Clay left by ice is middling, a steep
//! side has only the little that has not yet slid off it, and in a hot wet country rain
//! has washed the goodness out long ago.

use crate::Water;
use crate::ice::dust::loess;
use crate::place::far_km;
use crate::rivers::thirst;
use crate::work::Work;
use base::*;
use facts::Catalogue;
use rayon::prelude::*;

base::givens! { pub(crate) GIVENS:
    /// Loose ground that a gentle slope makes of its own rock in an ordinary climate.
    ROTS_M = 1.5, "m", Unchecked, "soil depths of temperate hills";
    /// The slope at which half of that has gone.
    SLIDES_AT = 0.12, "rise over run", Unchecked, "soil depth and slope, Heimsath 1997";
    /// From this flow on, a stream has a flood plain that can be seen on the map.
    STREAM_M3_S = 0.5, "m³ a second", Chosen, "a stream some four metres wide";
    /// Height above its river that a flood still wets.
    FLOODS_M = 3.0, "m", Unchecked, "banks of lowland rivers";
    /// Width of a flood plain beside the root of the river's flow.
    PLAIN_KM = 0.35, "km", Unchecked, "flood plains of the Rhine, Po and Mississippi";
    /// How good a soil the loose ground makes that the facts say nothing about.
    ORDINARY = 0.5, "0 to 1", Chosen, "";
}

pub(crate) struct Soils {
    pub cover_m: Vec<f32>,
    pub soil: Vec<f32>,
    pub wet: Vec<f32>,
    /// What lies open: silt, loess, till, gravel, sand, clay, peat or laterite where the
    /// loose ground is deep enough to be dug by itself, and the rock elsewhere.
    pub top: Vec<RockId>,
}

/// The kinds of loose ground, as the facts know them.
#[derive(Clone, Copy)]
struct Kinds {
    silt: Option<RockId>,
    loess: Option<RockId>,
    till: Option<RockId>,
    gravel: Option<RockId>,
    sand: Option<RockId>,
    clay: Option<RockId>,
    peat: Option<RockId>,
    laterite: Option<RockId>,
}

impl Kinds {
    fn of(all: &Catalogue) -> Kinds {
        let find = |name: &str| all.rocks.iter().find(|(_, r)| r.key == key_of(name)).map(|(id, _)| id);
        Kinds {
            silt: find("silt"),
            loess: find("loess"),
            till: find("till"),
            gravel: find("gravel"),
            sand: find("sand"),
            clay: find("clay"),
            peat: find("peat"),
            laterite: find("laterite"),
        }
    }
}

/// How a place lies to the water it drains to.
#[derive(Clone, Copy)]
struct Lies {
    /// Metres above it, kilometres from it, and its size as the root of its flow.
    up_m: f32,
    far_km: f32,
    root: f32,
    /// Does its water end in a lake that never runs over?
    salt: bool,
}

/// The last step of the making.
pub(crate) fn finish(work: &Work, all: &Catalogue) -> Soils {
    let n = work.net.len();
    let ready = n > 0 && work.height.len() == n && work.warmth.len() == n && work.rain.len() == n && work.down.len() == n && work.flow.len() == n;
    if !ready {
        let rock = if work.rock.len() == n { work.rock.clone() } else { vec![RockId(0); n] };
        return Soils { cover_m: vec![0.0; n], soil: vec![0.0; n], wet: vec![0.0; n], top: rock };
    }
    let kinds = Kinds::of(all);
    let lies = lie_to_water(work);
    let dust = loess(work);
    let made: Vec<(f32, f32, f32, RockId)> = (0..n).into_par_iter().map(|p| ground(work, all, &kinds, lies[p], dust[p] as f64, p)).collect();
    Soils {
        cover_m: made.iter().map(|m| m.0).collect(),
        soil: made.iter().map(|m| m.1).collect(),
        wet: made.iter().map(|m| m.2).collect(),
        top: made.iter().map(|m| m.3).collect(),
    }
}

/// How high a point stands, or the water over it: the bed of a lake and the floor of the sea lie deeper.
fn surface_m(work: &Work, p: usize) -> f64 {
    match work.water.get(p).copied().unwrap_or_default() {
        Water::Sea => work.sea_m,
        Water::Lake(id) => work.lakes.get(id).map_or(work.height[p], |l| work.sea_m + l.level_m as f64),
        _ => work.height[p],
    }
}

/// Follows every point down to the first water worth the name. The order of the rivers
/// puts each point after the one it flows into, so once through it is enough.
fn lie_to_water(work: &Work) -> Vec<Lies> {
    let radius_km = work.settings.radius_km;
    let mut lies = vec![Lies { up_m: 0.0, far_km: 0.0, root: 0.0, salt: false }; work.net.len()];
    for p in &work.order {
        let p = *p as usize;
        let down = work.down[p] as usize;
        let root = maths::sqrt(work.flow[p].max(0.0)) as f32;
        let below = lies[down];
        lies[p] = match work.water.get(p).copied().unwrap_or_default() {
            Water::Sea => Lies { up_m: 0.0, far_km: 0.0, root: 1.0, salt: false },
            Water::Lake(id) => Lies { up_m: 0.0, far_km: 0.0, root: root.max(1.0), salt: work.lakes.get(id).is_some_and(|l| l.salt) },
            _ if down == p => Lies { up_m: 0.0, far_km: 0.0, root, salt: true },
            _ if work.flow[p] >= STREAM_M3_S.value => Lies { up_m: 0.0, far_km: 0.0, root, salt: below.salt },
            _ => Lies {
                up_m: below.up_m + (work.height[p] - surface_m(work, down)).max(0.0) as f32,
                far_km: below.far_km + far_km(&work.net, radius_km, p, down) as f32,
                ..below
            },
        };
    }
    lies
}

/// Depth, goodness, wetness and kind of the ground at one point.
fn ground(work: &Work, all: &Catalogue, kinds: &Kinds, lies: Lies, dust: f64, p: usize) -> (f32, f32, f32, RockId) {
    let rock = work.rock.get(p).copied().unwrap_or(RockId(0));
    let up = work.height[p] - work.sea_m;
    let loose = work.loose_m.get(p).copied().unwrap_or(0.0);
    let water = work.water.get(p).copied().unwrap_or_default();
    if water == Water::Sea {
        return (loose as f32, 0.0, 1.0, kinds.sand.filter(|_| loose > 1.0).unwrap_or(rock));
    }
    let slope = steepness(work, p);
    let warm = work.warmth[p].iter().map(|c| *c as f64).sum::<f64>() / 12.0;
    let rain = work.rain[p].iter().map(|r| *r as f64).sum::<f64>();
    let sun = work.warmth[p].iter().map(|c| thirst(*c as f64)).sum::<f64>().max(100.0);
    // Above 1 more rain falls than the sun could take.
    let moist = rain / sun;
    let iced = work.iced.get(p).copied().unwrap_or(0.0) as f64;

    // Rock rots fastest where it is hot and wet, down to tens of metres on old level land.
    let rots = 0.4 + maths::ease(0.0, 12.0, warm) * maths::ease(0.2, 1.0, moist) + 9.0 * maths::ease(18.0, 25.0, warm) * maths::ease(1.0, 1.8, moist);
    let own = ROTS_M.value * rots * (1.0 - 0.85 * iced) / (1.0 + (slope / SLIDES_AT.value) * (slope / SLIDES_AT.value));
    let cover = loose.max(own);

    let flat = 1.0 / (1.0 + slope / 0.01);
    let humid = maths::ease(0.5, 1.5, moist);
    let plain_km = PLAIN_KM.value * (lies.root as f64).max(0.7);
    let flooded = maths::exp(-(lies.up_m as f64) / FLOODS_M.value - lies.far_km as f64 / plain_km);
    let leaks = all.rocks.get(rock).map_or(0.3, |r| r.leaks);
    // Rock that lets water through dries what lies above the floods.
    let held = 1.0 - 0.4 * leaks * (1.0 - flooded);
    let wet = ((0.15 + 0.35 * flat) * humid * held + flooded * (0.3 + 0.5 * flat) * (0.45 + 0.55 * humid)).clamp(0.0, 1.0);
    if matches!(water, Water::Lake(_)) {
        return (cover as f32, 0.0, 1.0, kinds.silt.filter(|_| loose > 1.0).unwrap_or(rock));
    }
    if water == Water::Ice {
        return (0.0, 0.0, 0.0, rock);
    }

    let kind = if wet > 0.8 && warm < 11.0 && moist > 1.0 {
        kinds.peat
    } else if flooded > 0.35 && loose > 0.5 {
        kinds.silt
    } else if dust > 1.0 && slope < 0.15 {
        kinds.loess
    } else if loose > 1.0 && iced > 0.1 {
        kinds.till
    } else if loose > 1.0 && moist < 0.2 {
        kinds.sand
    } else if loose > 1.0 && slope > 0.02 {
        kinds.gravel
    } else if loose > 1.0 {
        // Still water far from the bed drops only the finest.
        kinds.clay
    } else if own > 6.0 && warm > 20.0 && up > 5.0 {
        kinds.laterite
    } else {
        None
    };
    let stuff = kind.unwrap_or(rock);
    let mut good = all.rocks.get(stuff).map_or(ORDINARY.value, |r| r.soil);
    // Too thin to plough, too steep to hold.
    good *= maths::ease(0.0, 0.7, cover);
    good /= 1.0 + (slope / 0.2) * (slope / 0.2);
    // Under grass, where the rain is just used up and winters are cool, black earth forms.
    let grass = maths::ease(0.3, 0.6, moist) * (1.0 - maths::ease(0.9, 1.4, moist)) * maths::ease(0.0, 5.0, warm) * (1.0 - maths::ease(13.0, 18.0, warm));
    good += (1.0 - good) * 0.3 * grass;
    // Rain washes the goodness out: quickly where it is hot, and under needles in the cold.
    good *= 1.0 - 0.45 * maths::ease(19.0, 25.0, warm) * maths::ease(1.0, 1.7, moist) * (1.0 - flooded);
    good *= 1.0 - 0.35 * (1.0 - maths::ease(-3.0, 6.0, warm));
    // A desert has no roots to leave anything behind.
    good *= maths::lerp(0.45, 1.0, maths::ease(0.05, 0.35, moist).max(flooded));
    // Standing water keeps the air out, and a floor that never drains gathers salt.
    good *= 1.0 - 0.6 * maths::ease(0.75, 1.0, wet);
    if lies.salt && moist < 0.6 {
        good *= 1.0 - 0.7 * maths::exp(-(lies.up_m as f64) / 4.0 - lies.far_km as f64 / 6.0);
    }
    let top = if cover > 2.0 { stuff } else { rock };
    (cover as f32, good.clamp(0.0, 1.0) as f32, wet as f32, top)
}

/// Rise over run, the steepest there is to any neighbour, or to the water that it lies under.
fn steepness(work: &Work, p: usize) -> f64 {
    let here = surface_m(work, p);
    work.net
        .around(p)
        .iter()
        .map(|o| {
            let q = *o as usize;
            let rise = (surface_m(work, q) - here).abs();
            rise / (far_km(&work.net, work.settings.radius_km, p, q) * 1000.0)
        })
        .fold(0.0, f64::max)
}
