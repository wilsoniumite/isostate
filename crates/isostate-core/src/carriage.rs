//! Carriage in hands: a load takes hands, and they are paid a wage
//! (`docs/rules/carting.md`).
//!
//! A load over a unit of the path's cost (a cell of open lowland with no road,
//! 2 km) takes `carriage.hands` hands for a month for each unit of its weight
//! (a unit of weight is 18.1 kg, grain's), and the bill is those hands at a
//! wage. Better ways lower the hands as they always lowered the bill: the road,
//! the canal, the train, the sea and the lorry's cheaper squares are in the
//! path's cost (`transport.rs`), and so in the number of units a load is carried
//! over. No sum of money and no year is read: carting costs what hands cost.
//! Until 21 December 2026 it cost 0.015 coins, fixed until 1900 on the settled
//! starts, and a region whose prices fell carted at the coins of 1750 (the
//! money trace, devlog of that day). Whose wage is the one setting,
//! `carriage.wage`:
//!
//! - `town`: a reckoning made for one town's carting (a works' or a farm's gate
//!   price, the land's bids and its delivered prices, the trade a town sends,
//!   the founding test of a district, the prices a district takes along) reads
//!   that town's wage of the month (`freight_at`). The town's carters are then
//!   its bill over its wage (`carting::take_carters`), which is the hands the
//!   loads took, to the bit, until the lorry is found.
//! - `island`: every reckoning reads the island's mean wage, weighted by people,
//!   of the last year (`longrun`'s own sum).
//!
//! Reckonings made over the island, not for one town, read the island's wage
//! under either setting (`longrun::freight`): the promoters of roads, canals,
//! railways, bridges and trunk roads, the port's own railway planner, and the
//! year's book of fares.

use serde::{Deserialize, Serialize};

use crate::params::Params;
use crate::state::State;
use crate::util::pairwise_sum_by;

/// Pence a ton-mile by wagon on a low road with no slope, England about 1680:
/// 11.2 (Bogart, Satchell, Alvarez-Palau, Shaw-Taylor and others, the
/// multi-modal model of 1680 and 1830, Table 1, from Gerhold 2005 and MacNeil's
/// draught formula; read 21 December 2026). The horses, the wagon and the
/// carter are all in it, and the game pays all of a carting bill as carters'
/// wages (`carting.labor` 1).
pub const PENCE_A_TON_MILE: f64 = 11.2;
/// Pence a day, an English farm labourer's winter wage, 1670 to 1730: 10.3
/// (Clark, "Farm wages and living standards in the Industrial Revolution:
/// England, 1670-1850", p. 13; read 21 December 2026).
pub const PENCE_A_DAY: f64 = 10.3;
/// Days worked in a month: 300 a year, picked by hand.
pub const DAYS_A_MONTH: f64 = 25.0;
/// Tonnes in a long ton, kilometres in a mile.
const TONNE_A_TON: f64 = 1.016_047;
const KM_A_MILE: f64 = 1.609_344;
/// A unit of weight (grain's, 18.1 kg: `unit_t` in data/content.toml) over a
/// unit of path (a cell, 2 km), in tonne-kilometres.
pub const UNIT_TKM: f64 = 0.0181 * 2.0;

/// What the sources give: a day's wage a ton-mile (11.2 pence over 10.3),
/// made hand-months a tonne-kilometre and then a unit of weight over a cell.
/// About 0.00096, a third of `HANDS`. Not yet the game's number: at it seven of
/// the core's tests moved (bridges built, the rent's fall with distance, the
/// harvest's real wage, merchants' stocks, the chronicle's decades), and it
/// waits for its own piece (docs/rules/carting.md, "What is wrong").
pub const SOURCED: f64 = PENCE_A_TON_MILE / PENCE_A_DAY / (TONNE_A_TON * KM_A_MILE) / DAYS_A_MONTH * UNIT_TKM;

/// The hands a unit of weight takes for a month over a unit of the path's
/// cost: 0.015 / 4.49, the old coin freight over the settled island's mean
/// wage of 1750, so that carting cost in 1750 what it cost before 21 December
/// 2026. Picked by hand; `SOURCED` is what the sources give.
pub const HANDS: f64 = 0.015 / 4.49;

/// Whose wage a load's hands are paid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Wage {
    /// The carting town's own wage of the month, where the reckoning is for one town.
    Town,
    /// The island's mean wage of the last year, weighted by people.
    Island,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CarriageParams {
    /// Hands for a month to carry a unit of weight over a unit of the path's cost.
    pub hands: f64,
    /// Whose wage they are paid.
    pub wage: Wage,
}

impl crate::params::Rule for CarriageParams {}

impl Default for CarriageParams {
    fn default() -> CarriageParams {
        CarriageParams { hands: HANDS, wage: Wage::Town }
    }
}

/// The island's mean wage, weighted by people: the last closed year's, as
/// `longrun` sums it, while that mechanism keeps one (1750's first year reads
/// the warm-up's last month); otherwise this month's.
pub fn island_wage(st: &State) -> f64 {
    let lr = &st.longrun;
    if let Some(&w) = lr.wages.last() {
        if lr.wage0 > 0.0 && w > 0.0 {
            return w * lr.wage0;
        }
    }
    let T = st.T_max.min(st.wage.len()).min(st.pop.len());
    let pop = |i: usize| if st.town_active[i] { st.pop[i] } else { 0.0 };
    let people = pairwise_sum_by(T, pop);
    pairwise_sum_by(T, |i| st.wage[i] * pop(i)) / people.max(1.0)
}

/// The island's carriage, a unit of weight over a unit of path: the hands at
/// the island's wage (`longrun::freight`).
pub fn island(st: &State, P: &Params) -> f64 {
    P.carriage.hands * island_wage(st)
}

/// What it costs town `t` to cart a unit of weight over a unit of path: with
/// the town's wage, its hands at `t`'s wage of the month (the island's where
/// `t` has none); with the island's, `island`.
pub fn freight_at(st: &State, P: &Params, t: usize) -> f64 {
    if P.carriage.wage == Wage::Town {
        if let Some(&w) = st.wage.get(t) {
            if w > 0.0 && w.is_finite() && st.town_active.get(t).copied().unwrap_or(false) {
                return P.carriage.hands * w;
            }
        }
    }
    island(st, P)
}
