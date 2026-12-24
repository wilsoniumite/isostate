//! The weather of a land and what it makes of the crops, year by year, without anybody living there.
//!
//! The months of a game follow from its number alone ([`crate::sky`]), so one can lay out a hundred
//! years of harvests in a second and hold them against what real ones did. That is a check of the
//! rule and says nothing of how people fare: how much is sown, how well it is fed and who reaps it
//! is left out, and every harvest stands beside the mean of all years, which is 1.

use crate::given::*;
use crate::lay::{Lay, thrives_here};
use crate::season;
use crate::soil::{self, SoilRules};
use crate::plot::{DAYS, Soil};
use base::*;
use board::Look;

/// Some years over a land. They are numbered as a calendar does.
pub struct Almanac { lay: Lay }

/// A harvest beside the mean of all years, and what did it most harm.
#[derive(Clone, Copy, Debug)]
pub struct Harvest { pub bears: f64, pub worst: Option<facts::Strays> }

impl Almanac {
    pub fn of(look: &Look, from: i32, to: i32) -> Almanac {
        let mut lay = Lay::default();
        let water: Vec<bool> = Vec::new();
        lay.wake(look, &water);
        let month = |year: i32| (year - calendar::FIRST_YEAR) as i64 * 12;
        lay.sky.reach(look.chance, look.givens, lay.skies.len(), &lay.lucks, month(from) - 12, month(to) + 24);
        Almanac { lay }
    }
    fn crop(&self, id: CropId) -> Option<usize> { self.lay.crops.iter().position(|c| c.id == id) }
    /// The middles of the districts, and the one that most of a tract's weather comes from.
    pub fn districts(&self) -> &[Spot] { &self.lay.skies }
    pub fn district(&self, tract: TractId) -> usize { self.lay.place[tract.index()].under[0] as usize }
    /// How well a crop does there: 0 not at all, 1 as well as anywhere.
    pub fn suits(&self, tract: TractId, crop: CropId) -> f64 { self.crop(crop).map_or(0.0, |c| thrives_here(&self.lay, tract.index(), c)) }
    /// What a crop bears there that is reaped in this year.
    pub fn bears(&self, tract: TractId, crop: CropId, year: i32) -> Harvest {
        let Some(c) = self.crop(crop) else { return Harvest { bears: 1.0, worst: None } };
        let (_, [_, reap]) = self.lay.crop_at(tract.index(), c);
        let reaped = (year - calendar::FIRST_YEAR) as i64 * 12 + Day(reap as i32).month().0 as i64;
        // As on the field: half of the month in which it ripens is still to come.
        let s = season::served(&self.lay, tract.index(), c, reaped, reaped as f64 + 0.5, 0.0);
        Harvest { bears: s.sky, worst: s.worst.map(|w| w.0) }
    }
    /// Rain beside the usual and degrees over the usual in a month, counted from the first of the game.
    pub fn month(&self, tract: TractId, month: i64) -> (f64, f64) {
        let p = &self.lay.place[tract.index()];
        (self.lay.sky.rain(p, month) as f64, (self.lay.sky.warmth(p, month) * p.strays[month.rem_euclid(12) as usize]) as f64)
    }
}

/// A hectare of one crop on middling ground that has all the phosphorus and potassium it wants, sown
/// every year: tonnes in each year, when it gets `dung` tonnes a hectare in the first `years` and none
/// for as many as follow. For holding the mould against a field at Rothamsted.
pub fn dunged(all: &facts::Catalogue, given: &Givens, crop: CropId, dung: f64, years: usize, after: usize) -> Vec<f64> {
    let rules = SoilRules::of(given);
    let c = &all.crops[crop];
    let at_best = c.yields_t_ha * rules.fed;
    let need = [c.takes_npk[0] * at_best, 0.0, 0.0];
    let mut soil = Soil { food: [0.0, 1.0e6, 1.0e6], ..Soil::default() };
    let mut out = Vec::new();
    let reaped = Day::of(calendar::FIRST_YEAR, c.reaped, 15).of_year();
    // A generation without dung first, so that the ground is what it is by itself.
    for year in 0..30 + years + after {
        if (30..30 + years).contains(&year) { soil::dungs(&rules, &mut soil, [dung * given.get(&DUNG_N), 0.0, 0.0]); }
        for day in 0..DAYS {
            soil::frees(&rules, &mut soil, 1.0 / DAYS as f64);
            soil.food[0] += ((rules.back[0] - soil.food[0] as f64 * rules.lost[0]) / DAYS as f64) as f32;
            if day != reaped { continue; }
            let tonnes = at_best * soil::feeds(&rules, soil.food.map(f64::from), need).0;
            soil.food[0] = (soil.food[0] as f64 - tonnes * c.takes_npk[0]).max(0.0) as f32;
            if year >= 29 { out.push(tonnes); }
        }
    }
    out
}
