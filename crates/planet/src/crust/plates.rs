//! The plates themselves: where they lie, how they turn, which joins which, which breaks.
//!
//! A plate is a cap of crust that turns round the middle of the ball as one piece. During
//! an age nothing on it is moved from point to point. The net stays as it was when the
//! age began, each plate remembers how far it has turned since, and a place on the ball
//! asks every plate that could reach it: turned back, which of your points am I? So rock
//! is laid over from one net to the next once in an age and never blurs.

use super::Floats;
use crate::net::LOT;
use crate::net::arrow::*;
use crate::net::grain::Grain;
use crate::Net;
use base::*;
use rayon::prelude::*;

/// No point: new floor that no plate brought, or nobody underneath.
pub(crate) const NONE: u32 = u32::MAX;
pub(crate) const NOBODY: u8 = u8::MAX;

#[derive(Clone, Debug)]
pub(crate) struct Plate {
    pub key: Key,
    /// Radians in a million years, round this arrow; and what the plate strives for.
    pub spin: Arrow,
    pub drive: Arrow,
    /// How far it has turned since the age began.
    pub turned: Turn,
    // Measured when an age begins.
    pub middle: Arrow,
    pub least_cos: f64,
    pub area_km2: f64,
    pub land_km2: f64,
    pub land_middle: Arrow,
    pub floor_age: f64,
}

impl Plate {
    fn new(key: Key) -> Plate {
        Plate {
            key,
            spin: [0.0; 3],
            drive: [0.0; 3],
            turned: Turn::NONE,
            middle: [0.0, 0.0, 1.0],
            least_cos: -1.0,
            area_km2: 0.0,
            land_km2: 0.0,
            land_middle: [0.0, 0.0, 1.0],
            floor_age: 0.0,
        }
    }
    pub fn alive(&self) -> bool { self.area_km2 > 0.0 }
    /// Kilometres in a million years at a place, and which way.
    pub fn moves(&self, at: Arrow, radius_km: f64) -> Arrow { times(cross(self.spin, at), radius_km) }
}

/// The first plates: middles strewn well apart, and borders that wander.
pub(super) fn first(net: &Net, count: usize, chance: Chance) -> (Vec<Plate>, Vec<u8>) {
    let any = |luck: Chance| {
        let z = luck.nth(1).between(-1.0, 1.0);
        let lon = luck.nth(2).between(0.0, maths::TAU);
        let c = (1.0 - z * z).sqrt();
        [c * maths::cos(lon), c * maths::sin(lon), z]
    };
    let mut middles: Vec<(Arrow, f64)> = Vec::with_capacity(count);
    for i in 0..count {
        // Of some tries the one furthest from all others, so that no plate is a splinter.
        let mut best = (any(chance.nth(i as i64)), -1.0);
        for t in 0..8 {
            let c = any(chance.nth(i as i64).nth(100 + t));
            let d = middles.iter().map(|(m, _)| far(*m, c)).fold(f64::INFINITY, f64::min);
            if d > best.1 { best = (c, d); }
        }
        // Some plates are large and some small.
        let size = chance.nth(i as i64).why("size").between(-0.25, 0.25) / (count as f64).sqrt();
        middles.push((best.0, size));
    }
    let rag = Grain::new(chance.why("ragged"));
    let plate: Vec<u8> = (0..net.len())
        .into_par_iter()
        .with_min_len(LOT)
        .map(|p| {
            let at = net.arrow(p);
            let at = unit(add(at, times(rag.shove(times(at, 2.5), 5, 0.55), 0.10)));
            let mut best = (0, f64::INFINITY);
            for (i, (m, size)) in middles.iter().enumerate() {
                let d = far(at, *m) - size;
                if d < best.1 { best = (i, d); }
            }
            best.0 as u8
        })
        .collect();
    ((0..count).map(|i| Plate::new(key_of("plate").and(i as u64))).collect(), plate)
}

/// Middle, reach, size and floor of every plate, as an age begins.
pub(super) fn measure(plates: &mut [Plate], net: &Net, plate: &[u8], land: &[bool], age: &[f32]) {
    let mut sums = vec![([0.0; 3], 0.0f64, [0.0; 3], 0.0f64, 0.0f64); plates.len()];
    for p in 0..net.len() {
        let s = &mut sums[plate[p] as usize];
        let (at, a) = (net.arrow(p), net.area_km2[p] as f64);
        s.0 = add(s.0, times(at, a));
        s.1 += a;
        if land[p] {
            s.2 = add(s.2, times(at, a));
            s.3 += a;
        } else {
            s.4 += a * age[p] as f64;
        }
    }
    for (k, s) in plates.iter_mut().zip(&sums) {
        k.middle = unit(s.0);
        k.area_km2 = s.1;
        k.land_middle = if s.3 > 0.0 { unit(s.2) } else { k.middle };
        k.land_km2 = s.3;
        k.floor_age = s.4 / (s.1 - s.3).max(1.0);
        k.turned = Turn::NONE;
        k.least_cos = 1.0;
    }
    for p in 0..net.len() {
        let k = &mut plates[plate[p] as usize];
        k.least_cos = k.least_cos.min(dot(k.middle, net.arrow(p)));
    }
}

/// Two plates that have met and stopped are one from now on.
pub(super) fn join(plates: &mut [Plate], plate: &mut [u8], small: usize, large: usize) {
    for p in plate.iter_mut() {
        if *p as usize == small { *p = large as u8; }
    }
    plates[small].area_km2 = 0.0;
    plates[small].land_km2 = 0.0;
}

/// Breaks a plate in two along a wandering line through the middle of its land, and sends
/// the halves apart. Gives the number of the new one, or nothing if the plate would not
/// part into two pieces worth the name.
pub(super) fn part(plates: &mut Vec<Plate>, net: &Net, plate: &mut [u8], land: &[bool], k: usize, speed: f64, chance: Chance) -> Option<usize> {
    if plates.len() >= NOBODY as usize { return None; }
    let luck = chance.who(plates[k].key).why("part");
    let middle = plates[k].land_middle;
    let (e, f) = ground(middle);
    let rag = Grain::new(luck.why("ragged"));
    let mine: Vec<usize> = (0..net.len()).filter(|p| plate[*p] as usize == k).collect();
    let shoved: Vec<Arrow> = mine
        .par_iter()
        .with_min_len(LOT)
        .map(|p| {
            let at = net.arrow(*p);
            unit(add(at, times(rag.shove(times(at, 1.7), 6, 0.6), 0.20)))
        })
        .collect();
    // Of six lines the one that shares the land most evenly: a plate breaks across its
    // broad back and not off a corner.
    let mut best: Option<(Arrow, f64)> = None;
    for t in 0..6 {
        let angle = luck.nth(t).between(0.0, maths::PI);
        let across = add(times(e, maths::cos(angle)), times(f, maths::sin(angle)));
        let (mut there, mut all) = (0.0, 0.0);
        for (p, s) in mine.iter().zip(&shoved) {
            let weight = net.area_km2[*p] as f64 * if land[*p] { 1.0 } else { 0.1 };
            all += weight;
            if dot(*s, across) > 0.0 { there += weight; }
        }
        let uneven = (there / f64::max(all, 1e-9) - 0.5).abs();
        if best.is_none_or(|b| uneven < b.1) { best = Some((across, uneven)); }
    }
    let (across, uneven) = best?;
    if uneven > 0.42 { return None; }
    let new = plates.len();
    for (p, s) in mine.iter().zip(&shoved) {
        if dot(*s, across) > 0.0 { plate[*p] = new as u8; }
    }
    let mut child = Plate::new(plates[k].key.and(new as u64));
    // Turning round this arrow carries the middle of the plate straight across the line.
    let apart = times(unit(cross(middle, across)), speed);
    child.spin = add(plates[k].spin, apart);
    child.drive = child.spin;
    plates[k].spin = sub(plates[k].spin, apart);
    plates[k].drive = plates[k].spin;
    plates.push(child);
    Some(new)
}

/// What each plate strives for in an age: some of what it did before, some wandering, and
/// the slow breath of the whole, in which land is driven from its middle and gathers
/// again half a round later (`breath` above and below nought).
pub(super) fn drive(plates: &mut [Plate], breath: f64, speed: f64, age: usize, chance: Chance) {
    let mut middle = [0.0; 3];
    for k in plates.iter().filter(|k| k.alive()) { middle = add(middle, times(k.land_middle, k.land_km2)); }
    let middle = unit(middle);
    for k in plates.iter_mut().filter(|k| k.alive()) {
        let luck = chance.who(k.key).nth(age as i64);
        let (e, f) = ground(k.middle);
        let angle = luck.why("heading").between(0.0, maths::TAU);
        let heading = add(times(e, maths::cos(angle)), times(f, maths::sin(angle)));
        let wander = cross(k.middle, heading);
        let away = cross(middle, k.land_middle);
        // Right over the middle there is no way that leads away from it.
        let away = if long(away) > 0.05 { unit(away) } else { [0.0; 3] };
        let laden = k.land_km2 / k.area_km2;
        let before = if long(k.drive) > 0.0 { unit(k.drive) } else { [0.0; 3] };
        let want = add(add(times(wander, 0.55), times(away, 0.9 * breath * laden.sqrt())), times(before, 0.5));
        // Land has deep roots that drag. Plates that are all floor run fastest.
        let fast = speed * luck.why("speed").between(0.6, 1.4) * (1.25 - 0.5 * laden);
        k.drive = times(unit(want), fast);
    }
}

/// Who lies on top at a place, which of its points that is, and which point of another
/// plate lies beneath.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Claim {
    pub top: u8,
    pub from: u32,
    pub below_from: u32,
}

/// Asks at every place on the ball which plates have crust there. `rank` says which of
/// two plates rides up when both bring floor, or both land; land always rides over floor,
/// and whole land over the thin crust of a torn rim.
pub(super) fn claims(net: &Net, plates: &[Plate], plate: &[u8], floats: &[Floats], rank: &[[f64; 2]]) -> Vec<Claim> {
    let caps: Vec<(usize, Arrow, f64)> = plates
        .iter()
        .enumerate()
        .filter(|(_, k)| k.alive())
        // A little beyond the outermost point, for places that are nearest to it.
        .map(|(i, k)| (i, k.turned.on(k.middle), maths::cos((maths::acos(k.least_cos) + 0.05).min(maths::PI))))
        .collect();
    (0..net.len().div_ceil(LOT))
        .into_par_iter()
        .flat_map_iter(|lot| {
            // Where the last place asked fell on each plate. The next one lies beside it.
            let mut last = vec![usize::MAX; plates.len()];
            let caps = &caps;
            (lot * LOT..((lot + 1) * LOT).min(net.len())).map(move |x| {
                let at = net.arrow(x);
                let mut claim = Claim { top: NOBODY, from: NONE, below_from: NONE };
                let (mut high, mut second) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
                for (k, middle, least) in caps {
                    if dot(at, *middle) < *least { continue; }
                    let there = plates[*k].turned.off(at);
                    let q = if last[*k] == usize::MAX { net.nearest_to(there) } else { net.nearest_from(there, last[*k]) };
                    last[*k] = q;
                    if plate[q] as usize != *k { continue; }
                    let height = rank[*k][(floats[q] != Floats::Floor) as usize] + 1e6 * floats[q] as u8 as f64;
                    if height > high {
                        (claim.below_from, second) = (claim.from, high);
                        (claim.top, claim.from, high) = (*k as u8, q as u32, height);
                    } else if height > second {
                        (claim.below_from, second) = (q as u32, height);
                    }
                }
                claim
            })
        })
        .collect()
}

/// Which plate rides over which: by land, the one with more of it; by floor, the one
/// whose floor is younger and warmer and floats better.
pub(super) fn ranks(plates: &[Plate]) -> Vec<[f64; 2]> {
    let place = |by: &dyn Fn(&Plate) -> f64| {
        let mut order: Vec<usize> = (0..plates.len()).collect();
        order.sort_by(|a, b| by(&plates[*a]).total_cmp(&by(&plates[*b])).then(a.cmp(b)));
        let mut rank = vec![0.0; plates.len()];
        for (i, k) in order.iter().enumerate() { rank[*k] = i as f64; }
        rank
    };
    let (floor, land) = (place(&|k: &Plate| -k.floor_age), place(&|k: &Plate| k.land_km2));
    floor.into_iter().zip(land).map(|(f, l)| [f, l]).collect()
}
