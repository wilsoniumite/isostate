//! New money issued on the island's true total
//! (`docs/rules/money.md`).
//!
//! Each month the port issues `money_growth / 12` times the money it counts,
//! and counts it at a moment when the households' whole income for the month
//! (their pay, their carting and both kinds of dividend, 11.5 to 14.7 per cent
//! of the money) is held in a local vector in `econ::step_month` and counted
//! nowhere. So the money grows 1.74 to 1.78 per cent a year where the setting
//! says 2, the shortfall wanders with what the merchants owe, and a month whose
//! incomes are larger than the money issues less than nothing
//! (`docs/probes/tr-money.md` at v0.6.0).
//!
//! Here the month's issue is `money.growth / 12` times the money as it stood
//! when the month began, which is the whole of it, since money only moves
//! between purses inside a month. `money.growth` is 0.0175, which issued
//! monthly is 1.764 per cent a year: the rate today's islands really had, so
//! that the island the other mechanisms were tuned on keeps the money it had,
//! now on every island alike and in every month (`docs/designs/rules-pass.md` at v0.6.0,
//! 4.3).

use serde::{Deserialize, Serialize};

use crate::content::Content;
use crate::params::Params;
use crate::state::State;

/// The issue of new money.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MoneyParams {
    /// New money a year as a share of the money, issued a twelfth each month.
    pub growth: f64,
}

impl crate::params::Rule for MoneyParams {}

impl Default for MoneyParams {
    /// The port's rate, 2 per cent a year.
    fn default() -> MoneyParams {
        MoneyParams { growth: 0.02 }
    }
}

impl MoneyParams {
    /// The game's issue: at the rate the island has had.
    pub fn game() -> MoneyParams {
        MoneyParams { growth: 0.0175 }
    }
}

/// The yearly rate the issue is reckoned at: `money.growth`.
pub fn rate(P: &Params) -> f64 {
    P.money.growth
}

/// The money the month's issue is reckoned on, taken as the month begins:
/// `econ::money_total` then, while nothing is between purses.
pub fn month_base(st: &State) -> f64 {
    crate::econ::money_total(st)
}

/// Who the month's `issue` reaches (docs/rules/money.md, "Who the new money
/// reaches"): each town's hands and owners, as far as each holds money now
/// (its purse above nothing), so that every holder's money grows at one rate
/// and the issue moves no group's share of the money. Returned by town, the
/// hands' parts and the owners'. Where nobody holds any, the hands have it by head.
pub fn shares(st: &State, issue: f64) -> (Vec<f64>, Vec<f64>) {
    let T = st.hh_cash.len();
    let (mut hh, mut lords) = (vec![0.0; T], vec![0.0; T]);
    let held = |t: usize| -> (f64, f64) {
        if st.town_active[t] { (st.hh_cash[t].max(0.0), st.lord_cash[t].max(0.0)) } else { (0.0, 0.0) }
    };
    let mut all = 0.0;
    for t in 0..T {
        let (h, l) = held(t);
        all += h + l;
    }
    if all > 0.0 {
        for t in 0..T {
            let (h, l) = held(t);
            hh[t] = issue * h / all;
            lords[t] = issue * l / all;
        }
    } else {
        let pop = crate::util::pairwise_sum(&st.pop).max(1.0);
        for t in 0..T {
            hh[t] = issue * st.pop[t] / pop;
        }
    }
    (hh, lords)
}

// ---------------------------------------------------------------- paying and borrowing
//
// docs/rules/money.md, "Nobody pays with money they lack": one function takes
// money out of a purse ([`pay`]). It takes what the purse holds and refuses the
// rest, unless the payer may borrow ([`lenders`]); then it borrows the rest of
// the town's landlords and households, as far as they hold it and as far as
// what the payer's stock is worth ([`limit`]), and books each loan against its
// lender ([`Debt`]). Until savings and interest are built (W4 in
// docs/designs/works.md) the loans bear no interest, and a debt is paid back
// first out of the borrower's next income ([`settle`]).

/// A purse that pays, lends or borrows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Holder {
    /// A town's households.
    Households(usize),
    /// A town's landlords.
    Landlords(usize),
    /// A town's merchants.
    Merchants(usize),
    /// A works, by its number.
    Works(usize),
}

/// What `borrower` owes `lender`: money lent, at no interest, to be paid back
/// first out of the borrower's next income.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Debt {
    pub borrower: Holder,
    pub lender: Holder,
    pub owed: f64,
}

fn purse(st: &mut State, h: Holder) -> &mut f64 {
    match h {
        Holder::Households(t) => &mut st.hh_cash[t],
        Holder::Landlords(t) => &mut st.lord_cash[t],
        Holder::Merchants(t) => &mut st.merch_cash[t],
        Holder::Works(f) => &mut st.f_cash[f],
    }
}

/// The cash in `h`'s purse.
pub fn cash(st: &State, h: Holder) -> f64 {
    match h {
        Holder::Households(t) => st.hh_cash[t],
        Holder::Landlords(t) => st.lord_cash[t],
        Holder::Merchants(t) => st.merch_cash[t],
        Holder::Works(f) => st.f_cash[f],
    }
}

/// Whom `h` may borrow of: a town's merchants and its works borrow of the
/// town's landlords and households; nobody else borrows.
pub fn lenders(st: &State, h: Holder) -> Option<[Holder; 2]> {
    let t = match h {
        Holder::Merchants(t) => t,
        Holder::Works(f) => st.f_town[f],
        _ => return None,
    };
    Some([Holder::Landlords(t), Holder::Households(t)])
}

/// The most of a stock a lender counts, in months of what it sells: past it
/// the stock is a glut, and the merchants' own brake on one stops taking more
/// there (`prices.glut_stop_months`, 8). Picked by hand, until a lender judges.
pub const SELLABLE_MONTHS: f64 = 8.0;

/// The most `h` may owe: what its stock is worth at the town's prices. The
/// merchants' stock is the goods on their shelves, as much of each as
/// [`SELLABLE_MONTHS`] of its sales and shipments (`st.outflow`): a stock nobody
/// buys is worth nothing to a lender. A works' stock is its plant, each unit of
/// capacity at what its goods cost in the town today.
pub fn limit(st: &State, C: &Content, h: Holder) -> f64 {
    match h {
        Holder::Merchants(t) => C.sum_goods(|g| st.inv[(t, g)].max(0.0).min(SELLABLE_MONTHS * st.outflow[(t, g)].max(0.0)) * st.price[(t, g)]),
        Holder::Works(f) => {
            let (t, m) = (st.f_town[f], st.method(f));
            st.f_K[f].max(0.0) * C.sum_goods(|g| C.m_cap[(m, g)] * st.price[(t, g)])
        }
        _ => 0.0,
    }
}

/// What a lender would spend of its purse next month, by the households' and
/// the landlords' own rule of spending (`econ::step_month`): its cash, or a
/// share of its last month's income and of its cash, whichever is less.
pub fn spends(st: &State, P: &Params, h: Holder) -> f64 {
    let c = cash(st, h).max(0.0);
    match h {
        Holder::Households(t) => c.min(P.cons_income * st.hh_income_prev[t].max(0.0) + P.cons_wealth * c),
        Holder::Landlords(t) => c.min(P.lord_cons_income * st.lord_income_prev[t].max(0.0) + P.lord_cons_wealth * c),
        _ => c,
    }
}

/// What a lender may lend: what it holds past what it would spend next month,
/// and past a loss of this month's not yet taken from its purse (a landlord's
/// share of a farm that fetched less than it cost).
pub fn spare(st: &State, P: &Params, h: Holder) -> f64 {
    let pending = match h {
        Holder::Households(t) => st.hh_income[t].min(0.0),
        Holder::Landlords(t) => st.lord_income[t].min(0.0),
        _ => 0.0,
    };
    (cash(st, h).max(0.0) - spends(st, P, h) + pending).max(0.0)
}

/// The debts of `h`, as a range of `st.debts` (kept in order of borrower, then lender).
fn range(st: &State, h: Holder) -> std::ops::Range<usize> {
    let a = st.debts.partition_point(|d| d.borrower < h);
    let b = a + st.debts[a..].partition_point(|d| d.borrower == h);
    a..b
}

/// What `h` owes, to every lender.
pub fn owed(st: &State, h: Holder) -> f64 {
    st.debts[range(st, h)].iter().map(|d| d.owed).sum()
}

/// What `h` holds less what it owes.
pub fn net(st: &State, h: Holder) -> f64 {
    cash(st, h) - owed(st, h)
}

/// The most `h` could pay now: its cash, and what it may still borrow.
pub fn means(st: &State, C: &Content, P: &Params, h: Holder) -> f64 {
    cash(st, h).max(0.0) + room(st, C, P, h)
}

/// What `h` may still borrow: what its lenders hold, as far as its limit allows.
pub fn room(st: &State, C: &Content, P: &Params, h: Holder) -> f64 {
    let Some(ls) = lenders(st, h) else { return 0.0 };
    let held: f64 = ls.iter().map(|&l| spare(st, P, l)).sum();
    held.min((limit(st, C, h) - owed(st, h)).max(0.0))
}

/// Borrow up to `amount` for `h`, of its lenders in proportion to what each
/// holds, and book each loan. Returns what was lent.
fn borrow(st: &mut State, C: &Content, P: &Params, h: Holder, amount: f64) -> f64 {
    let Some(ls) = lenders(st, h) else { return 0.0 };
    #[cfg(feature = "caps-count")]
    {
        // (by who borrows, 0 the merchants and 1 the works, and 2 more where the stock's worth is the tighter)
        let held: f64 = ls.iter().map(|&l| spare(st, P, l)).sum();
        let tag = matches!(h, Holder::Works(_)) as usize + 2 * ((limit(st, C, h) - owed(st, h)).max(0.0) < held) as usize;
        crate::caps!(Borrow, tag, amount, amount, amount.min(room(st, C, P, h)));
    }
    let amount = amount.min(room(st, C, P, h));
    if !(amount > 0.0) {
        return 0.0;
    }
    let held: Vec<f64> = ls.iter().map(|&l| spare(st, P, l)).collect();
    let all: f64 = held.iter().sum();
    // the purse as it should stand: nothing, to the last digit, for one that lacked
    let target = cash(st, h) + amount;
    let mut lent = 0.0;
    for (k, &l) in ls.iter().enumerate() {
        // the last lender gives what the first did not, so that rounding lends no more than was asked
        let part = if k + 1 == ls.len() { (target - cash(st, h)).min(held[k]) } else { amount * held[k] / all };
        if part > 0.0 {
            *purse(st, l) -= part;
            *purse(st, h) += part;
            lent += part;
            book(st, h, l, part);
        }
    }
    lent
}

fn book(st: &mut State, borrower: Holder, lender: Holder, amount: f64) {
    let r = range(st, borrower);
    let at = r.start + st.debts[r.clone()].partition_point(|d| d.lender < lender);
    match st.debts.get_mut(at) {
        Some(d) if d.borrower == borrower && d.lender == lender => d.owed += amount,
        _ => st.debts.insert(at, Debt { borrower, lender, owed: amount }),
    }
}

/// Take `amount` out of `h`'s purse: what it holds, and the rest borrowed if
/// it may borrow. Returns what was paid, which is all of `amount` or less; the
/// caller credits the payee with that and no more.
pub fn pay(st: &mut State, C: &Content, P: &Params, h: Holder, amount: f64) -> f64 {
    if !(amount > 0.0) {
        return 0.0;
    }
    let have = cash(st, h).max(0.0);
    if have < amount {
        borrow(st, C, P, h, amount - have);
    }
    take(st, h, amount)
}

/// Take `amount` out of `h`'s purse as far as it holds it, and no further:
/// [`pay`] for a purse that may not borrow. Returns what was taken.
pub fn take(st: &mut State, h: Holder, amount: f64) -> f64 {
    if !(amount > 0.0) {
        return 0.0;
    }
    let paid = amount.min(cash(st, h).max(0.0));
    *purse(st, h) -= paid;
    paid
}

/// After a month's takings and payments have reached `h`'s purse: a purse
/// below nothing borrows what it lacks (as far as it may), and a purse in
/// debt pays back what it can, to each lender in proportion to what it is
/// owed. Returns what it still lacks: nothing unless its lenders refused.
pub fn settle(st: &mut State, C: &Content, P: &Params, h: Holder) -> f64 {
    let c = cash(st, h);
    if c < 0.0 {
        borrow(st, C, P, h, -c);
        return (-cash(st, h)).max(0.0);
    }
    let r = range(st, h);
    if c > 0.0 && !r.is_empty() {
        let owe: f64 = st.debts[r.clone()].iter().map(|d| d.owed).sum();
        if c >= owe {
            // all of it, so that no crumb of a debt is left
            for k in r.clone() {
                let (l, x) = (st.debts[k].lender, st.debts[k].owed);
                *purse(st, l) += x;
                *purse(st, h) -= x;
            }
            st.debts.drain(r);
        } else {
            // all the cash, each lender by what it is owed, the last what is left of
            // it, so that the purse stands at nothing to the last digit
            let share = c / owe;
            for k in r.clone() {
                let x = if k + 1 == r.end { cash(st, h) } else { st.debts[k].owed * share };
                let l = st.debts[k].lender;
                st.debts[k].owed -= x;
                *purse(st, l) += x;
                *purse(st, h) -= x;
            }
            let k = r.end - 1;
            if st.debts[k].owed <= 0.0 {
                st.debts.remove(k);
            }
        }
    }
    0.0
}

/// The debts of `h` struck out: a works that closes owes what it cannot pay,
/// and its lenders lose it. No money moves; what was lent was spent long ago.
pub fn write_off(st: &mut State, h: Holder) -> f64 {
    let r = range(st, h);
    let lost = st.debts[r.clone()].iter().map(|d| d.owed).sum();
    st.debts.drain(r);
    lost
}

/// What every town's merchants owe, by town.
pub fn merchants_owe(st: &State) -> Vec<f64> {
    let mut out = vec![0.0; st.merch_cash.len()];
    for d in &st.debts {
        if let Holder::Merchants(t) = d.borrower {
            out[t] += d.owed;
        }
    }
    out
}

crate::state_file::keep!(Debt { borrower, lender, owed });
crate::state_file::keep_variants!(Holder { Households(t), Landlords(t), Merchants(t), Works(f) });
