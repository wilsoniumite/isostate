//! What people hear by what they have bought: letters, papers, a telephone, a set (design page 22).
//!
//! Nothing is decided here. Each week it is added up for each way of living how many hours of others' voices
//! somebody has had by each of these things, and that goes on the board (`LivingLine::news`). `knowing`
//! makes of it who hears whom.

use crate::group::Group;
use crate::kit::Kit;
use crate::town::{Ctx, Town};
use base::*;
use board::{LIVINGS, LivesOn};
use serde::{Deserialize, Serialize};

const LIVES: usize = LIVINGS.len();

/// Weeks over which it is added up: nobody buys a book every week.
const WEEKS: f64 = 12.0;

/// Of what is used up, letters and papers, hours that were bought in a town, by the place of the thing in
/// [`Kit::tells`] and by who bought them.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Told {
    this_week: Vec<[f32; LIVES]>,
    /// By the year, and for how many weeks it has been counted.
    a_year: Vec<[f32; LIVES]>,
    weeks: u16,
}

impl Told {
    pub fn bought(&mut self, kit: &Kit, h: usize, lives: LivesOn, much: f64) {
        if kit.goods[h].lasts > 0.0 { return; }
        let Some(n) = kit.tells.iter().position(|t| t.0 as usize == h) else { return };
        if self.this_week.len() < kit.tells.len() { self.this_week.resize(kit.tells.len(), [0.0; LIVES]); }
        self.this_week[n][lives as usize] += (much * kit.tells[n].1) as f32;
    }

    /// Closes a week, and says what everybody hears by now, an hour a head in a year. Of what lasts as much
    /// is heard as stands in the houses and has its current or its line.
    pub fn week(&mut self, ctx: &Ctx, groups: &[Group], heads: &[f32; LIVES]) -> Vec<(GoodId, [ByYear<f32>; LIVES])> {
        let kit = ctx.kit;
        self.this_week.resize(kit.tells.len(), [0.0; LIVES]);
        self.a_year.resize(kit.tells.len(), [0.0; LIVES]);
        self.weeks = self.weeks.saturating_add(1);
        let part = 1.0 / (self.weeks as f64).min(WEEKS);
        for (year, week) in self.a_year.iter_mut().zip(&mut self.this_week) {
            for (y, w) in year.iter_mut().zip(week) { *y += ((std::mem::take(w) as f64 * rate::WEEKS_IN_YEAR - *y as f64) * part) as f32; }
        }
        let mut hours = self.a_year.clone();
        for g in groups {
            let Some(store) = g.store else { continue };
            for (n, &(h, each)) in kit.tells.iter().enumerate() {
                let k = &kit.goods[h as usize];
                if k.lasts <= 0.0 { continue; }
                let has = ctx.look.books.has(store, k.good).to_f64();
                if has <= 0.0 { continue; }
                let runs = k.uses.iter().fold(1.0, |f, &(slot, _)| f64::min(f, g.sums.slots.get(slot as usize).map_or(0.0, |s| s.fed as f64)));
                hours[n][g.kind.lives as usize] += (has * each * runs) as f32;
            }
        }
        let by_head = |all: &[f32; LIVES]| std::array::from_fn(|l| ByYear::of(if heads[l] > 0.0 { all[l] / heads[l] } else { 0.0 }));
        let mut out: Vec<(GoodId, [ByYear<f32>; LIVES])> = kit.tells.iter().zip(&hours).filter(|(_, all)| all.iter().any(|x| *x > 0.0)).map(|(t, all)| (kit.goods[t.0 as usize].good, by_head(all))).collect();
        out.sort_by_key(|n| n.0);
        out
    }
}

/// Everybody of a town who lives in another, and everybody from there who lives here, the most first.
pub(crate) fn kin(town: &Town) -> Vec<(TownId, f32)> {
    let mut all: Vec<(TownId, f32)> = Vec::new();
    for (t, n) in town.kin.iter().chain(&town.roots) {
        match all.iter_mut().find(|a| a.0 == *t) {
            Some(a) => a.1 += *n as f32,
            None => all.push((*t, *n as f32)),
        }
    }
    all.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    all
}
