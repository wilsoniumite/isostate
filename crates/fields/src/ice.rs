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

/// Where the frost of a stretch of water is told by the sky: the tract at its middle, and for a lane
/// from shore to shore the colder of its two ends, where it is shallow.
fn under(look: &Look, lay: &Lay, l: &Link, w: &Water) -> u32 {
    let line = &l.line.0;
    let over = |line: &[Spot]| ways::sky_over(look.land, line).map(|t| t.0).filter(|t| (*t as usize) < lay.place.len());
    let ends = [line.first(), line.last()].into_iter().flatten().filter_map(|s| over(&[*s]));
    let colder = |a: &u32, b: &u32| lay.place[*a as usize].coldest.total_cmp(&lay.place[*b as usize].coldest).then(a.cmp(b));
    let ends = if w.reach.is_some() { None } else { ends.min_by(colder) };
    ends.or_else(|| over(line)).unwrap_or(u32::MAX)
}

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
    for (i, l) in links.iter().enumerate().skip(f.lay.waters_to) {
        if let Some(w) = &l.water { let at = under(look, &f.lay, l, w); f.lay.boats_on.push((i as u32, at)); }
    }
    f.lay.waters_to = links.len();
    f.frost.resize(links.len(), None);
    let today = sky::Today::of(look.day);
    let spells = spells(look, f.lay.skies.len());
    let (lay, runs, frost, drains) = (&f.lay, &f.runs, &f.frost, &f.lay.drains);
    let new: Vec<(u32, Cold, u8)> = lay
        .boats_on
        .par_iter()
        .with_min_len(256)
        .filter_map(|(i, tract)| {
            let l = &links[*i as usize];
            let w = l.water.as_ref().filter(|_| l.closed.is_none())?;
            let k = *tract as usize;
            if *tract == u32::MAX { return None; }
            let p = &lay.place[k];
            let spell = maths::lerp(spells[p.under[0] as usize], spells[p.under[1] as usize], p.mix as f64);
            let air = (today.of_month(&lay.warmth[k]) + today.over(&lay.sky, p).1) as f64 + spell;
            // Whoever comes to a water in the middle of a winter finds what the usual weeks before have left.
            let was = frost[*i as usize].unwrap_or_else(|| usual_until(look.day, &lay.warmth[k], w));
            let cold = was.after(air, w.deep_m as f64, w.salt);
            let river = w.reach.and_then(|id| Some((look.land.reaches.get(id)?, id.index(), *runs.get(id.index())?)));
            let loads = river.map_or(255, |(r, at, runs)| Water::loads_at(r, drains.flow(r, at, runs, &today)));
            Some((*i, cold, if cold.stops() { 0 } else { loads.max(1) }))
        })
        .collect();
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
fn usual_until(day: Day, warmth_c: &[f32; 12], w: &Water) -> Cold {
    const BEFORE: i32 = 240;
    let mut cold = Cold(warmth_c.iter().copied().fold(0.0, f32::max));
    for d in (1..=BEFORE).rev() { cold = cold.after(sky::Today::of(day - d).of_month(warmth_c) as f64, w.deep_m as f64, w.salt); }
    cold
}
