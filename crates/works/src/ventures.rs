//! What came of those who founded something, each works beside the sum of its founder: for `iso-run ventures`, and for
//! nobody who decides.

use crate::Works;
use crate::came::Promised;
use crate::market_day::{owed, unpaid};
use crate::memory::{Origin, Workplace};
use crate::sums::brings_now;
use base::*;
use board::{Look, WorksState};
use books::Terms;

/// A works as it stands today and as its founder thought that it would.
#[derive(Clone, Debug, serde::Serialize)]
pub struct Venture {
    pub works: WorksId,
    pub firm: FirmId,
    pub good: GoodId,
    pub town: TownId,
    pub small: bool,
    pub shops: u32,
    pub state: WorksState,
    /// None for what stood on the first day.
    pub origin: Option<Origin>,
    /// What was promised of what somebody founded there, and what it has kept.
    pub promised: Option<Promised>,
    pub mine: bool,
    /// The founder's: price, what a run costs, what it should earn of a pound in a year.
    pub told: Option<[f64; 3]>,
    /// Today's: what a run brings and costs, for a measure of what it makes; what it asks for waiting and fears to lose.
    pub brings: f64,
    pub each: f64,
    pub waits: f64,
    pub fears: f64,
    pub busy: f64,
    pub lacks: Option<GoodId>,
    pub able: f64,
    pub fed: f64,
    /// Whether it wants to make at least a tenth of what it could.
    pub wants: bool,
    pub coin: f64,
    pub keeps: f64,
    pub stock: f64,
    pub standing: f64,
    /// Pounds that it laid out for its plants in all.
    pub paid: f64,
    /// Pounds a year left over, and sales.
    pub earns: f64,
    pub sales: f64,
    /// Loans, goods had on trust, wages and rent that were never paid; and what is behind of the loans.
    pub owes: [f64; 3],
    pub behind: f64,
    pub rising: bool,
    /// What it was founded to make can be made there: not only a step of it stands.
    pub whole: bool,
    /// Every way of making that stands in it or is being built, but for its own.
    pub beside: Vec<RecipeId>,
}

impl Works {
    /// Every works that ever was.
    pub fn ventures(&self, look: &Look) -> Vec<Venture> { self.works.iter().map(|(id, w)| self.venture(id, w, look)).collect() }

    fn venture(&self, id: WorksId, w: &Workplace, look: &Look) -> Venture {
        let f = &self.firms[w.firm];
        let main = w.lines.iter().filter(|l| l.main(look.facts) == w.good).max_by(|a, b| a.size.total_cmp(&b.size));
        let who = Party::Works(id);
        let loans = |of: Party| -> (f64, f64) {
            let deals = look.books.owes(of).into_iter().map(|d| (d, look.books.deal(d))).filter(|(_, d)| matches!(d.terms, Terms::Loan { .. }) && d.ended.is_none());
            deals.fold((0.0, 0.0), |s, (id, d)| (s.0 + owed(look, id), s.1 + d.behind.to_f64()))
        };
        let (of_works, behind) = if w.state == WorksState::Gone { (0.0, 0.0) } else { loans(who) };
        // What the firm owes itself falls on each of its works alike.
        let (of_firm, late) = if f.gone.is_none() { loans(Party::Firm(w.firm)) } else { (0.0, 0.0) };
        let many = f.works.len().max(1) as f64;
        Venture {
            works: id,
            firm: w.firm,
            good: w.good,
            town: w.town,
            small: w.small,
            shops: w.lines.iter().filter(|l| l.cold.is_none()).map(|l| l.count).sum(),
            state: w.state,
            origin: w.origin,
            promised: w.promised.clone(),
            mine: w.lode.is_some(),
            told: w.told.as_ref().map(|t| [t.price_left, t.price_left - t.lines.last().copied().unwrap_or(0.0), t.back]),
            brings: main.map_or(0.0, |l| brings_now(l, w, look) / l.out(look.facts).max(1e-12)),
            each: main.map_or(0.0, |l| l.sum.gross / l.out(look.facts).max(1e-12)),
            waits: f.temper.patience(),
            fears: f.fears(look),
            busy: w.busy(look.facts),
            lacks: w.lacks,
            able: main.map_or(0.0, |l| l.able),
            fed: main.map_or(0.0, |l| l.fed),
            wants: main.is_some_and(|l| l.wished > 0.1 * l.most(look.facts)),
            coin: w.free(look),
            keeps: w.keeps(look),
            stock: w.tab.stock,
            standing: w.standing(),
            paid: w.lines.iter().map(|l| l.paid).sum(),
            earns: w.accounts.earns(),
            sales: w.accounts.year.sales,
            owes: [of_works + of_firm / many, w.tab.owes, if w.state == WorksState::Gone { 0.0 } else { unpaid(look, who) }],
            behind: behind + late / many,
            rising: w.is_half_done(),
            whole: w.lines.iter().any(|l| l.cold.is_none() && l.main(look.facts) == w.good),
            beside: w.lines.iter().map(|l| l.recipe).chain(w.coming.iter().map(|c| c.recipe)).chain(w.later.iter().map(|l| l.step.recipe)).filter(|r| look.facts.recipes[*r].main() != w.good).collect(),
        }
    }
}
