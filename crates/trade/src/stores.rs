//! How many weeks of sales a merchant has on a shelf against surprises, and how much coin he keeps.
//!
//! By the sum that everybody goes by ([`judging::keeps`]). What a week without it costs him is what he would have
//! sold it for. In usual times that is little more than it cost him, and nobody lies awake for a tenth. But
//! a sack that lies there when nobody else has one fetches the price of those weeks. So a merchant has most of what
//! runs short often in his town and grows dear then; and where word and carts come quickly nothing is short for
//! long, and he keeps less.
//!
//! This is about surprises. What he sells until the next cart is here, what he lays in before the ice, and
//! what lies there from one harvest to the next stands in [`crate::sack`].

use crate::common::{Common, WEEKS_IN_YEAR};
use crate::house::{House, Shelf};
use crate::sack::keeping;
use base::*;
use board::{Look, WareLine};
use judging::{Ahead, Costs, Lacks, Need, Of, REMEMBERS, Short, divides, keeps_at};
use market::Habit;

/// How he thinks of a good that he sells for `fetches` and that costs him `costs`.
struct Stands { lacks: Lacks, hurt: f64, costs: Costs, by_plan: f64 }

impl Stands {
    fn of(look: &Look, common: &Common, habit: &Habit, town: TownId, good: GoodId, lacks: Lacks, [fetches, costs]: [f64; 2]) -> Option<Stands> {
        if fetches <= 0.0 || costs <= 0.0 { return None; }
        let waits = habit.patience.max(0.0);
        let wastes = (keeping(look, common, habit, town, good, fetches) * WEEKS_IN_YEAR - waits).max(0.0);
        Some(Stands { lacks, hurt: (lacks.dear * fetches / costs).max(1.0), costs: Costs { waits, wastes }, by_plan: common.store_weeks.get(town).copied().unwrap_or(1.0) as f64 })
    }
    /// Weeks of sales against surprises, at a price so many times the usual.
    fn weeks(&self, price: f64) -> f64 { keeps_at(&self.lacks, self.hurt, self.costs, price) * self.by_plan }
}

/// Of what anybody of this mind would sell in a town who has only heard of what may happen to it, for whoever adds up a gap in prices.
pub(crate) fn usual(look: &Look, common: &Common, habit: &Habit, town: TownId, good: GoodId, fetches: f64, costs: f64) -> f64 {
    let lacks = look.board.reckons_in_trade(look.givens, town, Of::Good(good), &Short::default());
    Stands::of(look, common, habit, town, good, lacks, [fetches, costs]).map_or(0.0, |how| how.weeks(1.0))
}

impl House {
    /// Of what he begins to sell somewhere, and has only heard of what may happen to it.
    pub(crate) fn safe_new(&self, look: &Look, common: &Common, town: TownId, good: GoodId, fetches: f64, costs: f64) -> f64 {
        usual(look, common, &self.habit, town, good, fetches, costs)
    }
    /// Of what stands on one of his shelves: how he thinks of it, what it usually costs there, and what it costs today beside that.
    fn on_shelf(&self, look: &Look, common: &Common, town: TownId, s: &Shelf, line: &WareLine) -> (Option<Stands>, f64, f64) {
        // What he reckons it will cost in a year, and not what it has cost of late: after a cheap harvest or two it is cheap for whoever
        // remembers the others, and he lays some in.
        let usual = Ahead::of(&self.habit, &line.seen(), None).map_or(s.worth as f64, |a| a.in_years(look.givens, 1.0));
        let price = line.price.map_or(1.0, |p| p.to_f64() / usual.max(1e-12));
        let paid = if s.paid > 0.0 { s.paid as f64 } else { usual };
        let lacks = look.board.reckons_in_trade(look.givens, town, Of::Good(s.good), &s.short);
        (Stands::of(look, common, &self.habit, town, s.good, lacks, [usual, paid.min(usual)]), usual, price)
    }
    pub(crate) fn safe_on(&self, look: &Look, common: &Common, town: TownId, s: &Shelf, line: &WareLine) -> f64 {
        let (how, _, price) = self.on_shelf(look, common, town, s, line);
        how.map_or(0.0, |how| how.weeks(price))
    }
    /// What he keeps against surprises, for `iso-run stores` ([`Lacks::told`]). `lies` is what is there and on its way.
    pub(crate) fn told(&self, look: &Look, common: &Common, town: TownId, s: &Shelf, lies: f64) -> Vec<(String, f64)> {
        let sells = s.sells as f64;
        let line = crate::common::line(look, town, look.facts.ware(facts::Ware::Good(s.good)));
        let (Some(how), usual, price) = self.on_shelf(look, common, town, s, &line) else { return Vec::new() };
        if sells <= 0.0 { return Vec::new(); }
        how.lacks.told(&format!("keeps.merchants.{}", look.facts.goods[s.good].name), sells * usual, lies / sells, how.weeks(price), how.hurt, how.costs)
    }
}

/// On its market day: did the town have enough of it this week?
pub(crate) fn lived(look: &Look, s: &mut Shelf, line: &WareLine) {
    let (had, dear) = cost::runs_short(line, line.long.or(line.slow).map_or(s.worth as f64, Price::to_f64));
    s.short.week(look.givens, look.day, look.given(&REMEMBERS), had, dear);
}

/// Weeks of outlay that stay in the purse: those of the week that comes, and what he has learnt to keep for a week in
/// which nothing comes in. A week without coin costs him what a pound laid out `brings` him.
pub(crate) fn coin(look: &Look, town: TownId, broke: &Short, patience: f64, brings: f64) -> f64 {
    let lacks = Lacks { dear: 1.0, ..look.board.reckons_in_trade(look.givens, town, Of::Coin, broke) };
    let need = Need { lacks, hurt: 1.0 + brings.max(0.0), wastes: 0.0, a_week: 1.0 };
    1.0 + divides(look.givens, &[need], patience.max(0.0), f64::INFINITY, 0.0).1
}

/// Once a week: was there coin for what he laid out?
pub(crate) fn paid_for(look: &Look, broke: &mut Short, coin: f64, a_week: f64) {
    if a_week > 0.0 { broke.week(look.givens, look.day, look.given(&REMEMBERS), coin / a_week, 1.0); }
}
