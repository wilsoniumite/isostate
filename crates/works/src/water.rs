//! Mills that share a river (design page 6: water turns wheels; page 14: "Falling water: Mills").
//!
//! A stretch of river falls so far and carries so much, and that is all the power there is in
//! it, however many stand beside it. A mill leads some hundreds of metres of it to its wheels,
//! so a long stretch has several places for one. Whoever came first has his water first, as
//! the law on millstreams mostly had it; the next has what is left, and buys oats for the rest.
//! What farmers lead on to their fields above is gone for all mills below.
//!
//! It is shared out afresh every morning and posted (`board::MillLine`), so that whoever looks
//! for a place for a mill sees what is taken.

use crate::Works;
use crate::given::*;
use crate::memory::*;
use base::*;
use board::{Look, MillLine, Power, WorksState};
use facts::{BuildKind, Measure};
use land::Reach;

/// Cubic metres a second for the wheels in a dry month, when the ditches have had theirs.
/// Mills stood still in the driest months; they were built for the fourth driest.
fn flow(look: &Look, id: ReachId, r: &Reach) -> f64 {
    let mut flow = r.flow;
    flow.sort_by(f32::total_cmp);
    (flow[3] as f64 - look.board.ditches.get(id.index()).copied().unwrap_or(0.0) as f64).max(0.0)
}

/// Kilowatts that a wheel makes of so much water falling so far.
fn turned(look: &Look, m3_s: f64, fall_m: f64) -> f64 { 9.81 * look.facts.gravity * m3_s * fall_m * look.given(&WHEEL) }

/// The power in a whole stretch, and how much of it one mill can lead to its wheels.
fn in_a_stretch(look: &Look, id: ReachId) -> Option<(f64, f64)> {
    let r = look.land.reaches.get(id)?;
    let all = turned(look, flow(look, id, r), r.fall_m.max(0.0) as f64);
    Some((all, all * (look.given(&LEAT) / r.line.length_m().max(1.0)).min(1.0)))
}

/// The nearest river, and the kilowatts that one more works beside it could lead to its wheels
/// in the dry months, with those that are there already.
pub fn river(look: &Look, at: Spot, within_m: f64) -> Option<(ReachId, f32)> {
    let (reach, far) = look.land.river_from(at)?;
    if far > within_m { return None; }
    let (all, one) = in_a_stretch(look, reach)?;
    let taken = look.board.mills.get(reach).map_or(0.0, |m| m.taken_kw as f64);
    let kw = one.min(all - taken);
    (kw > 0.5).then_some((reach, kw as f32))
}

/// Kilowatts that its plants would turn with if they had them, at full work.
fn wants(w: &Workplace, look: &Look) -> f64 {
    let hours = look.given(&YEAR_HOURS);
    w.lines
        .iter()
        .filter(|l| l.cold.is_none())
        .map(|l| {
            let r = &look.facts.recipes[l.recipe];
            let runs = r.runs_a_year * l.size;
            if look.facts.builds[l.build].kind == BuildKind::Water && look.facts.goods[r.main()].measure == Measure::Mwh {
                // A dam runs day and night.
                runs * r.makes[0].1 * 1000.0 / (calendar::DAYS_IN_YEAR as f64 * 24.0)
            } else if matches!(l.sum.power, Power::Water) || l.sum.gross <= 0.0 {
                runs * r.power_kwh / hours
            } else {
                0.0
            }
        })
        .sum()
}

impl Works {
    /// Every morning: each mill has what its river has left for it, the oldest first.
    pub(crate) fn share_rivers(&mut self, look: &Look) {
        let mut by: Vec<(ReachId, Day, WorksId)> = self.works.iter().filter(|(_, w)| w.state != WorksState::Gone).filter_map(|(id, w)| Some((w.river?.0, w.founded, id))).collect();
        by.sort_unstable();
        self.mills.clear();
        let mut n = 0;
        while n < by.len() {
            let reach = by[n].0;
            let (all, one) = in_a_stretch(look, reach).unwrap_or((0.0, 0.0));
            let mut left = all;
            while let Some((_, _, id)) = by.get(n).filter(|b| b.0 == reach) {
                let w = &mut self.works[*id];
                // The small mills of a town stand each at a place of its own.
                let places: u32 = if w.small { w.lines.iter().filter(|l| l.cold.is_none()).map(|l| l.count).sum::<u32>().max(1) } else { 1 };
                let has = (one * places as f64).min(left);
                w.river = Some((reach, has as f32));
                left -= wants(w, look).min(has);
                n += 1;
            }
            self.mills.push((reach, MillLine { kw: all as f32, taken_kw: (all - left) as f32 }));
        }
    }
}
