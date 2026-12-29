//! What boats find on the water today: the ice of this winter and the water of this month (design page
//! 4: "In a dry season barges carry half a load or wait", and "Boats lie still until the thaw").
//!
//! `ways` says how ice comes and goes ([`ways::Cold`]) and what a usual year is like. The winter that
//! really comes is this one's to tell, because it has the sky: the warmth of the month, and of the
//! week, since a mild January can have ten days of hard frost in it. Rivers carry what has run off the
//! land above them these last days ([`crate::rivers`]). Whoever sends goods reads what comes of it on the
//! ways; whoever has never seen a year here goes by the usual one.

use crate::Fields;
use crate::given::*;
use crate::lay::Lay;
use crate::sky;
use base::*;
use board::{Look, Tray};
use rayon::prelude::*;
use ways::{Cold, Link, WayAct, Water};

/// Where the frost of a lake, a canal or a lane at sea is told by the sky: the tract at its middle, and for
/// a lane from shore to shore the colder of its two ends, where it is shallow.
fn under(look: &Look, lay: &Lay, l: &Link) -> u32 {
    let line = &l.line.0;
    let over = |line: &[Spot]| tract_over(look, lay, line);
    let ends = [line.first(), line.last()].into_iter().flatten().filter_map(|s| over(&[*s]));
    let colder = |a: &u32, b: &u32| lay.place[*a as usize].coldest.total_cmp(&lay.place[*b as usize].coldest).then(a.cmp(b));
    ends.min_by(colder).or_else(|| over(line)).unwrap_or(u32::MAX)
}

fn tract_over(look: &Look, lay: &Lay, line: &[Spot]) -> Option<u32> { ways::sky_over(look.land, line).map(|t| t.0).filter(|t| (*t as usize) < lay.place.len()) }

/// How much warmer or colder than its month a week is over each district.
fn spells(look: &Look, districts: usize) -> Vec<f64> {
    let spread = look.given(&WEEKS_STRAY_C);
    let week = look.day.0.div_euclid(7) as i64;
    let sky = look.chance.why("sky").why("spell");
    (0..districts).map(|d| spread * sky.who(key_of("district").and(d as u64)).nth(week).bell()).collect()
}

/// After the rivers have run for the day.
pub fn day(f: &mut Fields, look: &Look, tray: &mut Tray) {
    let links = look.ways.links.rows();
    let reaches = look.land.reaches.rows();
    // The tract over a water may have been split. Its halves are what a game finds that is opened again, so it is
    // looked for anew. All others lie where they lay.
    let over = |lay: &Lay, r: &land::Reach| tract_over(look, lay, &r.line.0).unwrap_or(u32::MAX);
    if f.lay.skies_among != f.farms.len() {
        (f.lay.skies_among, f.lay.waters_to) = (f.farms.len(), 0);
        f.lay.boats_on.clear();
        if f.lay.place.len() < look.land.tracts.len() { f.lay.river_sky.clear(); }
        let split = |t: u32| look.land.tracts.get(TractId(t)).is_some_and(|t| !t.into.is_empty());
        let anew: Vec<(usize, u32)> = f.lay.river_sky.par_iter().zip(reaches).enumerate().filter(|(_, (t, _))| split(**t)).map(|(i, (_, r))| (i, over(&f.lay, r))).collect();
        for (i, t) in anew { f.lay.river_sky[i] = t; }
    }
    if f.lay.river_sky.len() != reaches.len() { f.lay.river_sky = reaches.par_iter().map(|r| over(&f.lay, r)).collect(); }
    for (i, l) in links.iter().enumerate().skip(f.lay.waters_to) {
        if l.water.is_some() { let at = under(look, &f.lay, l); f.lay.boats_on.push((i as u32, at)); }
    }
    f.lay.waters_to = links.len();
    f.frost.resize(links.len(), None);
    f.river_frost.resize(reaches.len(), None);
    let today = sky::Today::of(look.day);
    let spells = spells(look, f.lay.skies.len());
    let (lay, runs, drains) = (&f.lay, &f.runs, &f.lay.drains);
    let after = |tract: u32, was: Option<Cold>, deep_m: f64, salt: bool| -> Cold {
        let k = tract as usize;
        let Some(p) = lay.place.get(k) else { return Cold(1.0) };
        let spell = maths::lerp(spells[p.under[0] as usize], spells[p.under[1] as usize], p.mix as f64);
        let air = (today.of_month(&lay.warmth[k]) + today.over(&lay.sky, p).1) as f64 + spell;
        // Whoever comes to a water in the middle of a winter finds what the usual weeks before have left.
        was.unwrap_or_else(|| usual_until(look.day, &lay.warmth[k], deep_m, salt)).after(air, deep_m, salt)
    };
    let carries: Vec<f32> = reaches.par_iter().with_min_len(256).enumerate().map(|(i, r)| drains.flow(r, i, runs.get(i).copied().unwrap_or(1.0), &today) as f32).collect();
    // Every river, also where no boat goes: somebody looks at them.
    f.river_frost.par_iter_mut().with_min_len(256).enumerate().for_each(|(i, cold)| *cold = Some(after(lay.river_sky[i], *cold, reaches[i].deep_m as f64, reaches[i].salt)));
    let (river_frost, frost) = (&f.river_frost, &f.frost);
    let new: Vec<(u32, Cold, u8)> = lay
        .boats_on
        .par_iter()
        .with_min_len(256)
        .filter_map(|(i, tract)| {
            let l = &links[*i as usize];
            let w = l.water.as_ref().filter(|_| l.closed.is_none())?;
            let river = w.reach.and_then(|id| Some((reaches.get(id.index())?, id.index())));
            let cold = river.and_then(|r| river_frost[r.1]).unwrap_or_else(|| after(*tract, frost[*i as usize], w.deep_m as f64, w.salt));
            let loads = river.map_or(255, |(r, at)| Water::loads_at(r, carries[at] as f64));
            Some((*i, cold, if cold.stops() { 0 } else { loads.max(1) }))
        })
        .collect();
    f.carries = carries;
    let mut on = Vec::new();
    for (i, cold, today) in new {
        f.frost[i as usize] = Some(cold);
        let was = links[i as usize].water.map_or(0, |w| w.today);
        // Nobody tells of an inch of water more or less.
        let differs = (was == 0) != (today == 0) || was.abs_diff(today) as f64 > look.given(&TELLS_WATER) * 255.0;
        if differs { on.push((LinkId(i), today)); }
    }
    if !on.is_empty() { tray.way(Party::Nobody, 0, WayAct::Water { on }); }
}

/// How cold the water is on a day of a usual year.
fn usual_until(day: Day, warmth_c: &[f32; 12], deep_m: f64, salt: bool) -> Cold {
    const BEFORE: i32 = 240;
    let mut cold = Cold(warmth_c.iter().copied().fold(0.0, f32::max));
    for d in (1..=BEFORE).rev() { cold = cold.after(sky::Today::of(day - d).of_month(warmth_c) as f64, deep_m, salt); }
    cold
}
