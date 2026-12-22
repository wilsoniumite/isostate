//! What ice does to the ground: it digs under its thickest streams, widens valleys to a
//! flat floor, and drops all it carries where it melts.
//!
//! Ice digs most where it moves fastest, below the snow line and where two tongues meet,
//! and not at all at its end. So the floor of an ice valley sinks in its middle and rises
//! again to a sill, and after the thaw a lake lies behind the sill, or the sea if the
//! valley opens to it. On level hard ground it digs unevenly and leaves a land of small
//! lakes. What it dug comes to rest as stony clay where the ice thins, as a ridge where it
//! ended, and as gravel along the streams that ran from it.

use super::sheet::Sheet;
use crate::place;
use crate::sky::by_pole;
use crate::wear::flood::NONE;
use crate::work::{Marks, Work};
use base::maths;
use rayon::prelude::*;

base::givens! { pub(crate) GIVENS:
    /// Rock that moving ice takes off its bed for each metre it slides.
    BITES = 0.0001, "m a m", Unchecked, "Humphrey and Raymond 1994";
    /// Ice cannot dig a hollow deeper than this share of its own thickness: on the way up
    /// out of it the water at its bed freezes, and gravel stays and guards the rock.
    DIGS_SHARE = 0.35, "share", Unchecked, "Alley and others 2003; depth of fjords beside their ice";
    /// Stony clay left under melting ice, at the most.
    CLAY_M = 25.0, "m", Unchecked, "till plains of Europe and America";
    /// Height of the ridge at the end of the ice.
    RIDGE_M = 45.0, "m", Unchecked, "end moraines";
    /// Gravel that the melting water lays down just below the ice, and how far that goes.
    GRAVEL_M = 15.0, "m", Unchecked, "outwash plains";
    GRAVEL_KM = 30.0, "km", Unchecked, "outwash plains";
}

/// Digs and drops for so many years under a sheet that belongs to a planet so much colder.
pub(crate) fn scour(work: &mut Work, sheet: &Sheet, colder_c: f64, years: f64, sea_m: f64) {
    let Some(drains) = &sheet.drains else { return };
    let net = std::sync::Arc::clone(&work.net);
    let n = net.len();
    let wide_m = net.spacing_km(work.settings.radius_km) * 1000.0;
    let luck = work.chance.why("how unevenly ice digs").nth(work.age as i64);

    let digs: Vec<f64> = drains
        .order
        .par_iter()
        .enumerate()
        .map(|(i, p)| {
            let p = *p as usize;
            let thick = sheet.ice_m[p] as f64;
            let through = sheet.passes[i] + sheet.melts[i] * 0.5;
            if thick < 15.0 || through <= 0.0 {
                return 0.0;
            }
            // A stream of ice is some times as wide as it is thick.
            let speed = through / ((wide_m + 6.0 * thick) * thick);
            // Ice frozen to its bed does not slide. The deeper the bed, the warmer.
            let year = work.warmth[p].iter().map(|c| *c as f64).sum::<f64>() / 12.0 - colder_c * by_pole(place::lat_lon(net.points[p]).lat);
            let slides = maths::ease(-14.0, -2.0, year + 0.02 * thick);
            let soft = if work.loose_m[p] > 5.0 { 1.5 } else { maths::pow(work.wears[p].max(0.01), 0.3) };
            let uneven = 0.4 + 1.2 * luck.nth(p as i64).unit();
            let deepest = DIGS_SHARE.value * thick;
            deepest * (1.0 - maths::exp(-BITES.value * speed * years * slides * soft * uneven / deepest))
        })
        .collect();
    // The great tongues take the sides of their valleys with them.
    let digs: Vec<f64> = (0..digs.len())
        .into_par_iter()
        .map(|i| {
            let p = drains.order[i] as usize;
            if sheet.ice_m[p] < 15.0 {
                return digs[i];
            }
            net.around(p)
                .iter()
                .map(|o| drains.at[*o as usize])
                .filter(|j| *j != NONE && sheet.passes[*j as usize] > 4.0 * sheet.passes[i])
                .fold(digs[i], |most, j| most.max(0.6 * digs[j as usize]))
        })
        .collect();

    // Down with the ice, dropping as it melts.
    let mut taken = vec![0f64; n];
    let mut dropped = vec![0f64; n];
    let mut load = vec![0f64; digs.len()];
    let mut washed: Vec<(usize, f64)> = Vec::new();
    for i in (0..digs.len()).rev() {
        let p = drains.order[i] as usize;
        let km2 = (net.area_km2[p] as f64).max(1e-6);
        let mut has = load[i] + digs[i] * km2;
        if has <= 0.0 {
            continue;
        }
        taken[p] = digs[i];
        let gone = sheet.melts[i] / (sheet.melts[i] + sheet.passes[i]).max(1e-9);
        let ends = gone >= 1.0;
        let room = (if ends { CLAY_M.value + RIDGE_M.value } else { CLAY_M.value }) * km2;
        let drops = (has * gone).min(room);
        dropped[p] = drops / km2;
        has -= drops;
        let down = drains.down[p] as usize;
        let to = drains.at[down];
        if to != NONE && !ends {
            load[to as usize] += has;
        } else if has > 0.0 {
            washed.push((down, has));
        }
    }
    let crust = work.crust_km.len() == n;
    for p in 0..n {
        if taken[p] > 0.0 || dropped[p] > 0.0 {
            // First the loose ground goes, then rock; what is dropped lies on what is left.
            let up = dropped[p] - taken[p];
            work.height[p] += up;
            work.loose_m[p] = (work.loose_m[p] - taken[p]).max(0.0) + dropped[p];
            if crust {
                work.crust_km[p] += up / 1000.0;
            }
        }
    }
    wash(work, &washed, sea_m);

    if work.iced.len() != n {
        work.iced.resize(n, 0.0);
    }
    for (i, p) in drains.order.iter().enumerate() {
        let p = *p as usize;
        if sheet.lies(p) {
            let mark = 0.3 * maths::ease(0.0, 200.0, sheet.ice_m[p] as f64) + 0.7 * maths::ease(0.0, 60.0, digs[i]);
            work.iced[p] = work.iced[p].max(mark as f32);
            if work.marks.len() == n && sheet.ice_m[p] > 30.0 {
                work.marks[p].set(Marks::ICE);
            }
        }
    }
}

/// The water that runs from the ice carries what is left down the rivers and builds level
/// plains of gravel along them. The rest goes on to the sea.
fn wash(work: &mut Work, washed: &[(usize, f64)], sea_m: f64) {
    let net = std::sync::Arc::clone(&work.net);
    if work.down.len() != net.len() {
        return;
    }
    let radius_km = work.settings.radius_km;
    let mut laid = vec![0f64; net.len()];
    for (from, load) in washed {
        let (mut p, mut left, mut far) = (*from, *load, 0.0);
        while left > 0.0 && far < GRAVEL_KM.value * 3.0 && work.height[p] > sea_m {
            let room = GRAVEL_M.value * maths::exp(-far / GRAVEL_KM.value) - laid[p];
            laid[p] += lay(work, p, room, &mut left);
            let next = work.down[p] as usize;
            // The low ground on both sides is brought level with the stream.
            for o in net.around(p) {
                let q = *o as usize;
                let lacks = work.height[p] - work.height[q];
                if q != next && lacks < GRAVEL_M.value && work.height[q] > sea_m {
                    laid[q] += lay(work, q, lacks, &mut left);
                }
            }
            if next == p {
                break;
            }
            far += place::far_km(&net, radius_km, p, next);
            p = next;
        }
    }
}

/// Lays so many metres on a point, as far as there is anything left to lay.
fn lay(work: &mut Work, p: usize, metres: f64, left: &mut f64) -> f64 {
    let km2 = (work.net.area_km2[p] as f64).max(1e-6);
    let up = metres.min(*left / km2).max(0.0);
    work.height[p] += up;
    work.loose_m[p] += up;
    *left -= up * km2;
    up
}
