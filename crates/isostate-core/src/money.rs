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
