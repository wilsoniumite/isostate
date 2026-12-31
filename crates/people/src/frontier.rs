//! Free land (design pages 9 and 14).
//!
//! While there is ground that nobody uses, hired hands can leave a poor wage for a farm of
//! their own. So nobody hires out for much less than that farm would bring them (`least` in
//! `working`), people move to where it lies (`moving`), and more children are born there
//! (`life`).
//!
//! What such a farm would bring is read from the fields beside it. The board says for each
//! tract what a hectare sells for, what the road and everything bought take of it, and how
//! much work is in it. What is left after the first two belongs to whoever does the work and
//! owns the ground, and here that is the same family. From the hours a year goes a part for
//! felling and breaking the ground, by what people ask for waiting: much in a wood, little on
//! open grass.
//!
//! Tracts that nobody farms at all say nothing of themselves. They lie further out than those
//! where fields and wild ground lie side by side, and come next.

use crate::given::*;
use crate::kit::Kit;
use crate::town::Town;
use base::*;
use board::Look;
use land::Use;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

const HECTARE_M2: f64 = 10_000.0;

/// Free ground whose crops would sell in one town.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Free {
    pub hectares: f64,
    /// Pounds that an hour of one's own work brings there, clearing counted in.
    pub hour: f64,
    /// Hours that a hectare of it asks for in a year.
    pub hours: f64,
}

/// A seventh of the tracts is looked at on each day of the week.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Survey {
    /// By town, as last week's look found it.
    pub found: Vec<Free>,
    so_far: Vec<Free>,
}

impl Survey {
    pub fn day(&mut self, look: &Look, kit: &Kit, towns: &[Town]) {
        let Some(field) = kit.field else { return };
        let weekday = look.day.of_week() as usize;
        let lines = look.board.tracts.rows();
        let clears = |thick: f64| {
            let stumps = look.given(&cost::given::CLEAR_STUMPS) * maths::discount(look.given(&cost::WAITING), look.given(&cost::given::STUMPS_ROT));
            maths::lerp(look.given(&cost::given::CLEAR_GRASS), look.given(&cost::given::CLEAR_FOREST) + stumps, thick) * look.given(&cost::WAITING)
        };
        let bears = look.given(&LEFT_OVER);
        let seen: Vec<(usize, Free)> = (0..lines.len().div_ceil(7))
            .into_par_iter()
            .filter_map(|n| {
                let at = n * 7 + weekday;
                let line = lines.get(at)?;
                let town = line.market?.index();
                // What is spent stands below nought.
                let [sales, work, road, bought] = line.rent_parts.map(|p| p.to_f64().0);
                if sales <= 0.0 || work >= 0.0 {
                    return None;
                }
                let tract = look.land.tracts.get(TractId::new(at)).filter(|t| t.into.is_empty())?;
                let free: i64 = tract.held.iter().filter(|h| h.holder == Party::Nobody && matches!(h.what, Use::Wild | Use::Idle)).map(|h| h.m2).sum();
                let hectares = free as f64 / HECTARE_M2;
                let wage = towns.get(town)?.trades.get(field.index())?.hour;
                if hectares < 1.0 || wage <= 0.0 {
                    return None;
                }
                let hours = -work / wage;
                let clearing = clears((line.timber_m3 as f64 / hectares / look.given(&THICK_WOOD)).min(1.0));
                let hour = ((sales + road) * bears + bought) / (hours + clearing);
                (hour > 0.0).then_some((town, Free { hectares, hour, hours }))
            })
            .collect();
        self.so_far.resize(towns.len(), Free::default());
        for (town, free) in seen {
            let sum = &mut self.so_far[town];
            sum.hectares += free.hectares;
            sum.hour += free.hectares * free.hour;
            sum.hours += free.hectares * free.hours;
        }
        if weekday == 6 {
            self.found = std::mem::take(&mut self.so_far);
            for f in self.found.iter_mut().filter(|f| f.hectares > 0.0) {
                f.hour /= f.hectares;
                f.hours /= f.hectares;
            }
        }
    }
}
