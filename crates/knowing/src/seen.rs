//! What can be noticed about a town by whoever goes through it once a month: what is made
//! and used there, what it buys, and how many of its people study.

use crate::{given::*, row};
use base::*;
use board::{CostLine, LivesOn, Look, WareLine};
use serde::{Deserialize, Serialize};

/// Days in which everything is looked at once. Bookkeeping, not a rule: nobody acts on it
/// on one day.
pub(crate) const ROUND: i32 = 30;
/// The page itself speaks of a university (design page 13).
const UNIVERSITY: &str = "university";

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
struct Heads { learned: f32, free: f32 }

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Seen {
    /// Pounds' worth of a good made or used in a town in a month.
    making: Cross<TownId, GoodId, f32>,
    all: Table<GoodId, f64>,
    /// When it was last more than a little.
    last: Table<GoodId, Option<Day>>,
    turnover: Table<TownId, ByMonth<f32>>,
    /// People whose trade is study, and people who need no trade. Counted in rounds.
    heads: Table<TownId, Heads>,
    counting: Table<TownId, Heads>,
    study: Table<TownId, f32>,
}

impl Seen {
    fn grow(&mut self, look: &Look, towns: usize) {
        let goods = look.facts.goods.len();
        if self.making.columns() != goods { self.making = Cross::new(towns, goods); }
        self.making.grow_to(towns);
        self.all.grow_to(goods, 0.0);
        self.last.grow_to(goods, None);
        self.turnover.grow_to(towns, ByMonth::NONE);
        self.study.grow_to(towns, 0.0);
    }

    /// One town's month.
    pub fn town(&mut self, look: &Look, t: TownId) {
        self.grow(look, look.board.towns.len());
        let wares = row(&look.board.wares, t);
        if !wares.is_empty() {
            let costs = row(&look.board.costs, t);
            let little = cost::of_today(look, look.given(&A_LITTLE));
            let mut turnover = ByMonth::NONE;
            for g in look.facts.goods.ids() {
                let Some(w) = wares.get(look.facts.find.good_ware[g].index()) else { continue };
                let price = costs_here(w, costs.get(g.index()));
                turnover += w.sold.to_f64() * price.unwrap_or(0.0);
                // Where it has neither price nor cost somebody makes it all the same: that
                // counts as a little.
                let much = w.made.max(w.used).to_f64();
                let worth = if much.is_some() { price.map_or(little, |p| much.0 * p) as f32 } else { 0.0 };
                let old = std::mem::replace(&mut self.making[(t, g)], worth);
                self.all[g] = (self.all[g] + worth as f64 - old as f64).max(0.0);
                if self.all[g] >= little { self.last[g] = Some(look.day); }
            }
            self.turnover[t] = turnover.kept();
        }
        self.study[t] = self.who_studies(look, t).iter().sum::<f64>() as f32;
    }

    /// How many are paid to study in a town or live from what they own and study for pleasure, how many
    /// scholars its university has, and what the spare hours of everybody else come to.
    pub fn who_studies(&self, look: &Look, t: TownId) -> [f64; 4] {
        let heads = self.heads.get(t).copied().unwrap_or_default();
        [heads.learned as f64, heads.free as f64 * look.given(&GENTLEMEN), scholars(look, t), spare_time(look, t)]
    }

    /// A thirtieth of all groups each day. After thirty days the new count stands.
    pub fn count(&mut self, look: &Look) {
        let at = look.day.0.rem_euclid(ROUND);
        if at == 0 { self.heads = std::mem::take(&mut self.counting); }
        self.counting.grow_to(look.board.towns.len(), Heads::default());
        let years = look.given(&LEARNED_YEARS);
        for g in look.board.groups.rows().iter().skip(at as usize).step_by(ROUND as usize) {
            if g.gone.is_some() { continue; }
            let Some(h) = self.counting.get_mut(g.town) else { continue };
            if g.trade.and_then(|t| look.facts.trades.get(t)).is_some_and(|t| t.school_years >= years) {
                h.learned += g.at_work as f32;
            }
            if g.lives_on == LivesOn::Property { h.free += (g.women + g.men) as f32; }
        }
    }

    /// A town that is no more makes nothing.
    pub fn town_ends(&mut self, t: TownId) {
        if t.index() >= self.making.rows() { return; }
        for g in self.all.ids() {
            let old = std::mem::take(&mut self.making[(t, g)]);
            self.all[g] = (self.all[g] - old as f64).max(0.0);
        }
        self.turnover[t] = ByMonth::NONE;
        self.study[t] = 0.0;
    }

    pub fn in_use(&self, look: &Look, g: GoodId) -> bool {
        let days = look.given(&STILL_AT_HAND) * rate::YEAR;
        self.last.get(g).copied().flatten().is_some_and(|d| ((look.day - d) as f64) < days)
    }
    pub fn makes(&self, t: TownId, g: GoodId) -> f64 {
        if t.index() < self.making.rows() && g.index() < self.making.columns() { self.making[(t, g)] as f64 } else { 0.0 }
    }
    /// How much of what the region has of a good is made or used in this town.
    pub fn share(&self, t: TownId, g: GoodId) -> f64 {
        let all = self.all.get(g).copied().unwrap_or(0.0);
        if all > 0.0 { (self.makes(t, g) / all).min(1.0) } else { 0.0 }
    }
    /// Pounds' worth sold in a town.
    pub fn turnover(&self, t: TownId) -> ByMonth<f64> { self.turnover.get(t).copied().unwrap_or_default().to_f64() }
    pub fn study(&self, t: TownId) -> f64 { self.study.get(t).copied().unwrap_or(0.0) as f64 }
    pub fn study_in_all(&self) -> f64 { self.study.rows().iter().map(|s| *s as f64).sum() }
}

/// Pounds for a measure in a town over the last month, whoever sold it; or what it has cost there, or costs to make.
fn costs_here(w: &WareLine, made: Option<&CostLine>) -> Option<f64> { w.went_for().or(w.slow).or_else(|| made.and_then(|c| c.cost)).map(Price::to_f64) }

/// Pounds for a measure in the country: what was paid for all of it that was sold in the last month. Of what nobody has sold, the mean of what it costs in each town.
pub(crate) fn price(look: &Look, g: GoodId) -> Option<f64> {
    let ware = look.facts.find.good_ware[g].index();
    let (mut sold, mut each) = ([0.0; 2], [0.0; 2]);
    for (t, _) in look.board.towns_alive() {
        let Some(w) = row(&look.board.wares, t).get(ware) else { continue };
        let Some(p) = costs_here(w, row(&look.board.costs, t).get(g.index())) else { continue };
        let much = w.sold.to_f64().0;
        sold = [sold[0] + much, sold[1] + much * p];
        each = [each[0] + 1.0, each[1] + p];
    }
    [sold, each].into_iter().find(|s| s[0] > 0.0).map(|s| s[1] / s[0])
}

/// What those who can read do in the hours in which they do not work, in scholars who do nothing else. A
/// country that works 1,600 hours a year has more than twice the evenings of one that works 3,000, and
/// everybody in it reads.
fn spare_time(look: &Look, t: TownId) -> f64 {
    let Some(l) = look.board.living.get(t) else { return 0.0 };
    // From about fifteen years on.
    let grown: f64 = l.ages.iter().skip(3).flatten().map(|n| *n as f64).sum();
    let free = (look.given(&AWAKE) - cost::year_hours(look, t).0).max(0.0);
    grown * l.schooled as f64 * free * look.given(&SPARE_STUDY) / look.given(&SCHOLARS_YEAR)
}

/// Scholars at the universities of a town: their size is read from the ground they take.
pub(crate) fn scholars(look: &Look, t: TownId) -> f64 {
    let Some(id) = look.facts.build(UNIVERSITY) else { return 0.0 };
    let Some(council) = look.board.councils.get(t) else { return 0.0 };
    let build = &look.facts.builds[id];
    let one = (build.floor_m2 + build.yard_m2).max(1.0);
    let students: f64 = council
        .public
        .iter()
        .filter(|p| p.0 == id)
        .filter_map(|p| look.land.sites.get(p.1))
        .filter(|s| s.gone.is_none())
        .map(|s| s.edge.area_m2() / one * build.rooms)
        .sum();
    students / look.given(&TO_A_SCHOLAR)
}
