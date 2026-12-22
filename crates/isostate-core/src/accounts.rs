//! Books that say who makes, moves, buys and earns what
//! (`docs/rules/accounts.md`).
//!
//! `econ::step_month` works out, every month, what each farm and works made,
//! what every buyer got, what went between the towns and who was paid for it,
//! and then keeps only a few totals. With `accounts.enabled` the rest is
//! gathered here: a year's books for every town and good, for every works, and
//! an income account for the island (what was paid for work, to the owners of
//! works, to merchants and to the owners of land, and who received it).
//!
//! It is an observer. Nothing in the economy reads `State::acct`, and a run
//! with the books on is the same run, number for number, as one with them off.
//! The books check themselves as they go: for every town and good, what was
//! made and what came in must equal what was bought, sent, spoiled and added
//! to stock; the incomes received must be the incomes paid; and the island's
//! income must be its spending. What is left over is kept in each year's
//! account (`IslandYear::balance_*`), so a leak in the economy shows as a
//! number, not as a silence.

use std::borrow::Cow;
use std::time::Instant;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::content::Content;
use crate::ledger::{Buyer, Ledger, Trade};
use crate::mat::Mat;
use crate::observer::Series;
use crate::params::Params;
use crate::state::State;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AccountsParams {
    /// Keep the books.
    pub enabled: bool,
    /// Keep every works' books too (the larger part of what a recorded run
    /// carries). Off, only the towns' books and the island's account are kept.
    pub works: bool,
}

/// The books open once, as the run begins: the whole rule is fixed then.
impl crate::params::Rule for AccountsParams {
    const SWITCH: Option<&'static str> = Some("enabled");
    const AT_START: crate::params::AtStart = crate::params::AtStart::Whole;
}

impl Default for AccountsParams {
    /// Off: the game without this rule.
    fn default() -> AccountsParams {
        AccountsParams { enabled: false, works: true }
    }
}

impl AccountsParams {
    /// The game's books.
    pub fn game() -> AccountsParams {
        AccountsParams { enabled: true, ..AccountsParams::default() }
    }
}

// ---------------------------------------------------------------- the tables' columns
//
// Each table is a flat array with one row of numbers per (town, good), (town,
// sector), (town, method), town or works. The names below are the columns, in
// order; they are written into the run file's header, and the viewer reads the
// tables by them.

/// Per town and good, `[(town * G + good) * KG + column]`. Quantities are the
/// year's totals in the good's units.
pub const GOODS_FIELDS: [&str; 21] = [
    "made",         // by the town's land and works, timber from clearing included
    "cleared",      // of that, timber from woodland cleared at the year's end
    "households",   // bought by households
    "landlords",    // bought by the town's landlords for themselves
    "works_inputs", // used up by works as materials
    "works_fuel",   // burnt by works
    "land",         // bought by farms, pits and mines (machinery, rails)
    "building",     // bought by works being built or enlarged
    "projects",     // bought by railways and canals under construction
    "sent",         // carried to other towns
    "received",     // arrived from other towns
    "spoiled",      // lost in store
    "moved",        // stock that came (+) or went (-) with districts that changed market
    "oversold",     // sold though it was not in store (see "What does not balance" in the page)
    "stock_open",   // in the merchants' hands as the year began
    "stock",        // and as it ended
    "asked",        // everything buyers asked for; less what was bought, the unmet requests
    "price",        // mean of the month-end prices of the months it had one; 0 in a year it had none
    "price_low",
    "price_high",
    "anchor",       // mean of the merchants' anchor (prices mechanism), 0 when it is off
];
pub const KG: usize = GOODS_FIELDS.len();
const G_MADE: usize = 0;
const G_CLEARED: usize = 1;
const G_HH: usize = 2;
const G_LORDS: usize = 3;
const G_INPUTS: usize = 4;
const G_FUEL: usize = 5;
const G_LAND: usize = 6;
const G_BUILD: usize = 7;
const G_PROJ: usize = 8;
const G_SENT: usize = 9;
const G_RECV: usize = 10;
const G_SPOILED: usize = 11;
const G_MOVED: usize = 12;
const G_OVERSOLD: usize = 13;
const G_OPEN: usize = 14;
const G_STOCK: usize = 15;
const G_ASKED: usize = 16;
const G_PRICE: usize = 17;
const G_LOW: usize = 18;
const G_HIGH: usize = 19;
const G_ANCHOR: usize = 20;

/// Per town and land sector, `[(town * NS + sector) * KL + column]`. The
/// merchants pay `value * (1 - merchant_spread)` for the produce, and that is
/// wages + carting + inputs + rent.
pub const LAND_FIELDS: [&str; 7] = [
    "out",     // quantity made
    "value",   // at the town's price
    "hands",   // mean over the year
    "wages",
    "carting", // paid to carry the produce to market
    "inputs",  // machinery and rails bought
    "rent",    // what is left, to the owner of the land
];
pub const KL: usize = LAND_FIELDS.len();
const L_OUT: usize = 0;
const L_VALUE: usize = 1;
const L_HANDS: usize = 2;
const L_WAGES: usize = 3;
const L_CART: usize = 4;
const L_INPUTS: usize = 5;
const L_RENT: usize = 6;

/// Per town and method, `[(town * M + method) * KM + column]`. The merchants
/// pay `value * (1 - merchant_spread)` for the output; of that `cart_out` goes
/// to the carters and the rest is the works' revenue, which is inputs + fuel +
/// cart_in + wages + rent + profit.
pub const METHOD_FIELDS: [&str; 13] = [
    "out",       // quantity made
    "value",     // at the town's price
    "works",     // works at work, mean over the year
    "capacity",  // their capacity a month, mean over the year
    "hands",     // mean over the year
    "wages",
    "inputs",    // materials, at the town's prices
    "fuel",      // fuel, at the town's prices
    "cart_in",   // carting of materials and fuel out to the works
    "cart_out",  // carting of the output in to the market
    "rent",      // for the works' sites
    "profit",
    "dividends", // paid out of it, to the works' holders
];
pub const KM: usize = METHOD_FIELDS.len();
const M_OUT: usize = 0;
const M_VALUE: usize = 1;
const M_WORKS: usize = 2;
const M_CAP: usize = 3;
const M_HANDS: usize = 4;
const M_WAGES: usize = 5;
const M_INPUTS: usize = 6;
const M_FUEL: usize = 7;
const M_CART_IN: usize = 8;
const M_CART_OUT: usize = 9;
const M_RENT: usize = 10;
const M_PROFIT: usize = 11;
const M_DIV: usize = 12;

/// Per town, `[town * KT + column]`. Money is the year's total.
pub const TOWN_FIELDS: [&str; 30] = [
    "pop",             // at the year's end
    "wage",            // mean of the twelve months
    "supply",          // hands for hire (carters, sinkers and canal navvies already taken out), mean
    "carters",         // hands carting, mean (0 unless carting takes labour)
    "navvies",         // hands digging canals, mean (0 unless canals take labour)
    "hands_land",      // mean, the sinkers of new workings among them (mines)
    "hands_works",     // mean
    // what the town's households received, by kind
    "pay_works",
    "pay_land",
    "pay_projects",    // navvies on the railways and canals
    "pay_hand",        // making at home for the market, less the goods the making took (line.rs)
    "cart_works",      // carting for works, in and out
    "cart_land",       // carting of the land's produce
    "cart_trade",      // carting of what the town sent to other towns
    "div_works",       // the households' part of the works' dividends
    "div_merchants",   // the merchants' dividend: the town's owners', not the households' (wants.md)
    "fund",            // the common fund's dividend (rents, under the commons regime)
    "issue",           // new money, the households' part (money.rs, `shares`)
    // what went to owners who are not the town's households
    "rent_land",       // rents of farms, woods, pits and mines in the town's district
    "rent_sites",      // rents of works' sites
    "rent_town",       // rents of town houses, paid by households
    // spending
    "spend_households", // on goods
    "spend_landlords",  // on goods, the landlords' own
    "invest",           // works' purchases of capital goods
    "projects",         // railways' and canals' outlay: materials and navvies
    // merchants and money
    "merchants_net",    // the merchants' takings less what they paid out, before their dividend
    "stock_value",      // their stock at the year's end, at that month's prices
    "cash_households",  // at the year's end
    "cash_landlords",
    "cash_merchants",
];
pub const KT: usize = TOWN_FIELDS.len();
const T_POP: usize = 0;
const T_WAGE: usize = 1;
const T_SUPPLY: usize = 2;
const T_CARTERS: usize = 3;
const T_NAVVIES: usize = 4;
const T_HANDS_LAND: usize = 5;
const T_HANDS_WORKS: usize = 6;
const T_PAY_WORKS: usize = 7;
const T_PAY_LAND: usize = 8;
const T_PAY_PROJ: usize = 9;
const T_PAY_HAND: usize = 10;
const T_CART_WORKS: usize = 11;
const T_CART_LAND: usize = 12;
const T_CART_TRADE: usize = 13;
const T_DIV_WORKS: usize = 14;
const T_DIV_MERCH: usize = 15;
const T_FUND: usize = 16;
const T_ISSUE: usize = 17;
const T_RENT_LAND: usize = 18;
const T_RENT_SITES: usize = 19;
const T_RENT_TOWN: usize = 20;
const T_SPEND_HH: usize = 21;
const T_SPEND_LORDS: usize = 22;
const T_INVEST: usize = 23;
const T_PROJECTS: usize = 24;
const T_MERCH_NET: usize = 25;
const T_STOCK_VALUE: usize = 26;
const T_CASH_HH: usize = 27;
const T_CASH_LORDS: usize = 28;
const T_CASH_MERCH: usize = 29;
/// The household kinds, `T_PAY_WORKS..=T_ISSUE`: less `div_merchants`, which
/// is the owners', they add up to what the town's households received.
const HH_KINDS: std::ops::RangeInclusive<usize> = T_PAY_WORKS..=T_ISSUE;

/// Per works and year, `[row * KW + column]`.
pub const WORKS_FIELDS: [&str; 19] = [
    "method",
    "town",
    "capacity",  // a month, at the year's end
    "out",       // quantity made
    "value",     // at the town's price
    "revenue",   // what the merchants paid the works: value less their spread and the carting in to market
    "inputs",    // materials, at the town's prices
    "fuel",      // fuel, at the town's prices
    "cart_in",   // carting of both out to the works
    "cart_out",  // carting of the output to market (paid by the merchants, out of the price)
    "hands",     // mean over the year
    "wages",
    "rent",
    "profit",    // revenue - inputs - fuel - cart_in - wages - rent
    "dividends",
    "invest",    // paid for capital goods
    "util",      // output over capacity, mean of the months it worked
    "cash",      // at the year's end
    "months",    // months it worked
];
pub const KW: usize = WORKS_FIELDS.len();
const W_METHOD: usize = 0;
const W_TOWN: usize = 1;
const W_CAP: usize = 2;
const W_OUT: usize = 3;
const W_VALUE: usize = 4;
const W_REVENUE: usize = 5;
const W_INPUTS: usize = 6;
const W_FUEL: usize = 7;
const W_CART_IN: usize = 8;
const W_CART_OUT: usize = 9;
const W_HANDS: usize = 10;
const W_WAGES: usize = 11;
const W_RENT: usize = 12;
const W_PROFIT: usize = 13;
const W_DIV: usize = 14;
const W_INVEST: usize = 15;
const W_UTIL: usize = 16;
const W_CASH: usize = 17;
const W_MONTHS: usize = 18;

/// Per month of the last complete year, town and good, `[((month * T + town) * G + good) * KMO + column]`.
pub const MONTH_FIELDS: [&str; 4] = ["price", "made", "bought", "stock"];
pub const KMO: usize = MONTH_FIELDS.len();

// ---------------------------------------------------------------- what is kept

fn is_nothing(v: &f64) -> bool {
    *v == 0.0
}

/// Who holds the money at the year's end (the purses `econ::money_total` counts).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Money {
    pub households: f64,
    pub landlords: f64,
    pub merchants: f64,
    pub works: f64,
    pub projects: f64,
    pub fund: f64,
    /// The treasury (docs/rules/state.md); left out of the run file while it is nothing.
    #[serde(skip_serializing_if = "is_nothing")]
    pub treasury: f64,
}

/// The island's income account for one year. Money is the year's total.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct IslandYear {
    pub year: i64,
    // ---- paid for work
    pub pay_works: f64,
    pub pay_land: f64,
    /// Navvies on the railways and canals.
    pub pay_projects: f64,
    /// What the households earned making at home for the market, less the
    /// goods their making took (line.rs). Left out of the run file while it is nothing.
    #[serde(skip_serializing_if = "is_nothing")]
    pub pay_hand: f64,
    /// Carters' pay: produce to market, works' materials and output, trade between towns.
    pub carting: f64,
    // ---- to the owners of works
    /// The households' part of the works' dividends (`owners`).
    pub div_households: f64,
    /// Under `owners` (docs/rules/owners.md), the landlords' part of the
    /// works' dividends: income from works, not rent. Left
    /// out of the run file while it is nothing.
    #[serde(skip_serializing_if = "is_nothing")]
    pub div_landlords: f64,
    /// Profit the works kept (negative in a year of losses).
    pub works_kept: f64,
    // ---- to merchants
    /// The merchants' dividend, which goes to their town's owners (the landlords' purse).
    pub merchants_div: f64,
    /// What the merchants took in less what they paid out and their dividend:
    /// cash, so a year of stock-building shows as a loss.
    pub merchants_kept: f64,
    // ---- to the owners of land
    /// Farms, pastures and woods.
    pub rent_farm: f64,
    /// Quarries, pits and mines.
    pub rent_pits: f64,
    /// Works' sites.
    pub rent_sites: f64,
    /// Town houses.
    pub rent_town: f64,
    /// Every land sector's rent, in the content's order.
    pub rent_by_sector: Vec<f64>,
    // ---- transfers
    /// New money, to the hands and the owners as far as each holds money (`money::shares`).
    pub issue: f64,
    /// The common fund's dividend to households (rents, under the commons regime).
    pub fund_div: f64,
    // ---- the state (docs/rules/state.md), each left out of the run file while it is nothing
    /// The teachers' pay, which the treasury pays: pay for work, among the
    /// wage bill, and the state's buying, among spending.
    #[serde(skip_serializing_if = "is_nothing")]
    pub pay_state: f64,
    /// Pensions paid to households.
    #[serde(skip_serializing_if = "is_nothing")]
    pub pensions: f64,
    /// The rate on pay, taken from households.
    #[serde(skip_serializing_if = "is_nothing")]
    pub tax_pay: f64,
    /// The rate on rent, taken from the landlords and the fund (docs/rules/state.md).
    #[serde(skip_serializing_if = "is_nothing")]
    pub tax_rent: f64,
    /// The parish's relief, from the landlords and the fund to the households
    /// (docs/rules/relief.md).
    #[serde(skip_serializing_if = "is_nothing")]
    pub relief: f64,
    // ---- who received it
    /// Pay, dividends, the fund's dividend and new money.
    pub to_households: f64,
    pub to_landlords: f64,
    pub to_fund: f64,
    // ---- spending
    pub spend_households: f64,
    pub spend_landlords: f64,
    /// Spending by need. The spending totals above are goods only.
    pub need_households: Vec<f64>,
    /// Landlords' spending on each need.
    pub need_landlords: Vec<f64>,
    /// Works' purchases of capital goods.
    pub invest: f64,
    /// Railways' and canals' outlay: materials and navvies.
    pub projects: f64,
    // ---- the headlines
    /// Everything earned: pay, profits (works' and merchants') and rents.
    pub income: f64,
    /// Everything spent on final goods, house rent and building. It equals `income`.
    pub spending: f64,
    /// The four shares of `income`; they add up to 1.
    pub share_work: f64,
    pub share_works: f64,
    pub share_merchants: f64,
    pub share_land: f64,
    /// The share of what households received that was pay for work.
    pub pay_share: f64,
    /// Pay for work in the year: wages and carters.
    pub wage_bill: f64,
    // ---- who owns what, at the year's end
    /// All works at depreciated capital cost (`owners::works_value`).
    pub works_value: f64,
    /// All land at `years_purchase` times the year's rents.
    pub land_value: f64,
    pub money: Money,
    /// Works and land in years of the wage bill.
    pub works_years: f64,
    pub land_years: f64,
    pub ownership_years: f64,
    // ---- the books' own checks
    /// The worst town and good: |made + received + moved + oversold - bought -
    /// sent - spoiled - added to stock| over what passed through (opening
    /// stock, made and received).
    pub balance_goods: f64,
    /// Where: (town, good).
    pub balance_goods_at: (usize, usize),
    /// The same, in the good's units.
    pub balance_goods_units: f64,
    /// The worst month: incomes paid against incomes received, as a share.
    pub balance_income: f64,
    /// |income - spending| / spending.
    pub balance_spending: f64,
    /// Goods sold though they were not in store, at the year's mean prices, as
    /// a share of everything bought: the one place the economy itself leaks.
    pub oversold_share: f64,
}

/// One flow between two towns in a year.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Flow {
    pub from: u16,
    pub to: u16,
    pub good: u16,
    pub qty: f32,
    /// At the sending town's price.
    pub value: f32,
    /// The carting paid on it, to the sending town's carters.
    pub carting: f32,
}

/// What one method in one town used of one good in a year.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Use {
    pub town: u16,
    pub method: u16,
    pub good: u16,
    /// Used as material.
    pub used: f32,
    /// Burnt as fuel.
    pub burnt: f32,
    /// What both cost delivered to the works (the town's price and the carting out).
    pub cost: f32,
}

/// One complete year's books, as they are kept (single precision). The two
/// large tables are the last year's own, or an earlier year's laid out again
/// from what the books keep of it (`Sparse`), the same to the bit.
#[derive(Clone, Debug)]
pub struct YearRec<'a> {
    /// `[T][G][KG]`
    pub goods: Cow<'a, [f32]>,
    /// `[T][NS][KL]`
    pub land: &'a [f32],
    /// `[T][M][KM]`
    pub methods: Cow<'a, [f32]>,
    /// `[T][KT]`
    pub towns: &'a [f32],
    /// `[T][S][2]`: households', then landlords', spending on each need.
    pub needs: &'a [f32],
    /// Every flow between towns, by (from, to, good).
    pub trade: &'a [Flow],
    /// What each method in each town used of each good, by (town, method, good).
    pub uses: &'a [Use],
    /// The works that worked, built or stood this year, by firm id, and their rows `[n][KW]`.
    pub works_id: &'a [u32],
    pub works: &'a [f32],
}

/// One of the books' two large tables (by town and good, by town and method),
/// every complete year of it, keeping only what differs from the books' first
/// year: that year laid out whole (`base`), and of each later year the rows
/// with a number in them that is not the first year's, in the order of the
/// year's table, and of each row those numbers, a bit for each column saying
/// which. Nine numbers in ten of these tables are nought, and most of the rest
/// are the prices of the town slots not yet in use, which stand where they
/// stood (docs/designs/memory.md, "The books"). Numbers are compared by their
/// bits, so a year laid out again (`year_into`) is the year put away to the
/// bit, a negative nought too.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sparse {
    /// The numbers in a row (`KG` or `KM`, at most 32), and in a year's table laid out whole.
    pub width: usize,
    pub len: usize,
    /// The first year put away, laid out whole.
    pub base: Vec<f32>,
    /// Year k's rows are `rows[row_off[k]..row_off[k + 1]]`, and its numbers
    /// begin at `vals[val_off[k]]`.
    pub row_off: Vec<u32>,
    pub val_off: Vec<u64>,
    /// Each row kept: its place among the year's rows, and which of its numbers are kept.
    pub rows: Vec<u32>,
    pub bits: Vec<u32>,
    pub vals: Vec<f32>,
}

/// Room for `more` after what `v` holds, in steps of an eighth of it at the
/// least: the books grow a few MB a year, and a doubling would take as much
/// again from the system as is kept, for years before it is filled
/// (docs/designs/memory.md, "The books").
fn room<T>(v: &mut Vec<T>, more: usize) {
    if v.capacity() - v.len() < more {
        v.reserve_exact(more.max(v.len() / 8));
    }
}

impl Sparse {
    pub fn new(width: usize) -> Sparse {
        assert!(width <= 32, "a row of at most 32 numbers");
        Sparse { width, row_off: vec![0], val_off: vec![0], ..Sparse::default() }
    }

    /// Complete years kept.
    pub fn years(&self) -> usize {
        self.row_off.len().saturating_sub(1)
    }

    /// Put a year away: `year` is its table laid out whole, the same length every year.
    pub fn push(&mut self, year: &[f32]) {
        let w = self.width;
        if self.years() == 0 {
            self.len = year.len();
            self.base = year.to_vec();
            (self.row_off, self.val_off) = (vec![0], vec![0]);
        }
        assert!(w > 0 && year.len() == self.len && year.len() % w == 0, "a year of the books' table as long as the others");
        let differs = |a: &f32, b: &f32| a.to_bits() != b.to_bits();
        let (mut rows, mut vals) = (0, 0);
        for (row, base) in year.chunks_exact(w).zip(self.base.chunks_exact(w)) {
            let k = row.iter().zip(base).filter(|(a, b)| differs(a, b)).count();
            rows += (k > 0) as usize;
            vals += k;
        }
        room(&mut self.rows, rows);
        room(&mut self.bits, rows);
        room(&mut self.vals, vals);
        for (r, (row, base)) in year.chunks_exact(w).zip(self.base.chunks_exact(w)).enumerate() {
            let mut bits = 0u32;
            for (c, (v, b)) in row.iter().zip(base).enumerate() {
                if differs(v, b) {
                    bits |= 1 << c;
                    self.vals.push(*v);
                }
            }
            if bits != 0 {
                self.rows.push(r as u32);
                self.bits.push(bits);
            }
        }
        self.row_off.push(self.rows.len() as u32);
        self.val_off.push(self.vals.len() as u64);
    }

    /// Year `k` laid out whole into `out` (None if it is not kept).
    pub fn year_into(&self, k: usize, out: &mut Vec<f32>) -> Option<()> {
        if k >= self.years() {
            return None;
        }
        out.clear();
        out.extend_from_slice(&self.base);
        let (a, b) = (self.row_off[k] as usize, self.row_off[k + 1] as usize);
        let mut at = self.val_off[k] as usize;
        for (&r, &bits) in self.rows[a..b].iter().zip(&self.bits[a..b]) {
            let row = &mut out[r as usize * self.width..][..self.width];
            let mut left = bits;
            while left != 0 {
                let c = left.trailing_zeros() as usize;
                row[c] = self.vals[at];
                at += 1;
                left &= left - 1;
            }
        }
        Some(())
    }

    /// Year `k` laid out whole.
    pub fn year(&self, k: usize) -> Option<Vec<f32>> {
        let mut out = Vec::new();
        self.year_into(k, &mut out)?;
        Some(out)
    }

    /// The bytes it holds, and those it has taken from the system.
    pub fn bytes(&self) -> (usize, usize) {
        let held = 4 * (self.base.len() + self.row_off.len() + self.rows.len() + self.bits.len() + self.vals.len()) + 8 * self.val_off.len();
        let taken = 4 * (self.base.capacity() + self.row_off.capacity() + self.rows.capacity() + self.bits.capacity() + self.vals.capacity()) + 8 * self.val_off.capacity();
        (held, taken)
    }

    /// The table of every year laid out whole, one year after another, and
    /// of each year the first `rows` rows only (the run file, `tables`).
    pub fn dense(&self, rows: usize) -> Vec<f32> {
        let mut out = Vec::with_capacity(self.years() * rows * self.width);
        let mut year = Vec::new();
        for k in 0..self.years() {
            self.year_into(k, &mut year);
            out.extend_from_slice(&year[..rows * self.width]);
        }
        out
    }
}

/// Every complete year's books: one flat table of each kind with the years
/// one after another, and for the lists the row each year starts at. The two
/// large tables are kept sparse (`Sparse`), and the last complete year's of
/// them laid out whole beside, which every rule that reads last year's books
/// reads. Everything grows as the years are put away, in steps (`room`), and
/// nothing is reserved ahead for years not yet played (docs/designs/memory.md).
#[derive(Clone, Debug, Default)]
pub struct Hist {
    /// Complete years kept.
    pub n: usize,
    /// `[T][G][KG]` and `[T][M][KM]` of every year.
    pub goods: Sparse,
    pub methods: Sparse,
    /// The last complete year's two large tables, laid out whole (not kept in
    /// a save: they are laid out again from `goods` and `methods` when it is opened).
    pub last_goods: Vec<f32>,
    pub last_methods: Vec<f32>,
    pub land: Vec<f32>,
    pub towns: Vec<f32>,
    pub needs: Vec<f32>,
    /// Year k's flows are `trade[trade_off[k]..trade_off[k + 1]]`; the same for `uses`, and for the
    /// works, whose rows are the last complete year's only: an earlier year's are none.
    pub trade_off: Vec<u32>,
    pub trade: Vec<Flow>,
    pub use_off: Vec<u32>,
    pub uses: Vec<Use>,
    pub works_off: Vec<u32>,
    pub works_id: Vec<u32>,
    pub works: Vec<f32>,
}

impl Hist {
    /// Year k's table by town and good, `[T][G][KG]`: the last year's own, an
    /// earlier one's laid out again.
    pub fn goods_of(&self, k: usize) -> Option<Cow<'_, [f32]>> {
        Self::of(&self.goods, &self.last_goods, self.n, k)
    }

    /// Year k's table by town and method, `[T][M][KM]`.
    pub fn methods_of(&self, k: usize) -> Option<Cow<'_, [f32]>> {
        Self::of(&self.methods, &self.last_methods, self.n, k)
    }

    fn of<'a>(table: &'a Sparse, last: &'a [f32], n: usize, k: usize) -> Option<Cow<'a, [f32]>> {
        if k >= n {
            None
        } else if k + 1 == n && last.len() == table.len {
            Some(Cow::Borrowed(last))
        } else {
            table.year(k).map(Cow::Owned)
        }
    }

    /// The town slots a year's tables hold (none before a year is put away).
    pub fn slots(&self, G: usize) -> usize {
        if G == 0 { 0 } else { self.goods.len / (G * KG) }
    }

    /// Bytes held by the books' history, and taken from the system for it.
    pub fn bytes(&self) -> (usize, usize) {
        let (g, m) = (self.goods.bytes(), self.methods.bytes());
        fn v<T>(x: &Vec<T>) -> (usize, usize) {
            (std::mem::size_of_val(x.as_slice()), x.capacity() * std::mem::size_of::<T>())
        }
        let rest = [v(&self.last_goods), v(&self.last_methods), v(&self.land), v(&self.towns), v(&self.needs), v(&self.trade_off), v(&self.trade), v(&self.use_off), v(&self.uses), v(&self.works_off), v(&self.works_id), v(&self.works)];
        rest.iter().fold((g.0 + m.0, g.1 + m.1), |s, x| (s.0 + x.0, s.1 + x.1))
    }

    /// The last year's two large tables laid out whole again from what is
    /// kept (a game opened from a save).
    fn lay_out_last(&mut self) {
        if let Some(k) = self.n.checked_sub(1) {
            let (mut g, mut m) = (Vec::new(), Vec::new());
            if self.goods.year_into(k, &mut g).is_some() && self.methods.year_into(k, &mut m).is_some() {
                (self.last_goods, self.last_methods) = (g, m);
            }
        }
    }
}

/// Kept in a saved game (state_file.rs), the two large tables as they are kept
/// in memory, sparse (since layout 31), and the last year laid out whole again
/// when the save is opened.
impl crate::state_file::Keep for Hist {
    fn put(&self, w: &mut crate::state_file::Writer) {
        let Hist { n, goods, methods, last_goods: _, last_methods: _, land, towns, needs, trade_off, trade, use_off, uses, works_off, works_id, works } = self;
        n.put(w);
        goods.put(w);
        methods.put(w);
        land.put(w);
        towns.put(w);
        needs.put(w);
        trade_off.put(w);
        trade.put(w);
        use_off.put(w);
        uses.put(w);
        works_off.put(w);
        works_id.put(w);
        works.put(w);
        w.spill();
    }
    fn get(r: &mut crate::state_file::Reader) -> Result<Self, String> {
        use crate::state_file::Keep;
        let at = |f: &'static str| move |e: String| format!("Hist.{f}: {e}");
        let n: usize = Keep::get(r).map_err(at("n"))?;
        let goods: Sparse = Keep::get(r).map_err(at("goods"))?;
        let methods: Sparse = Keep::get(r).map_err(at("methods"))?;
        let (land, towns, needs) = (Keep::get(r).map_err(at("land"))?, Keep::get(r).map_err(at("towns"))?, Keep::get(r).map_err(at("needs"))?);
        let mut h = Hist {
            n,
            goods,
            methods,
            land,
            towns,
            needs,
            trade_off: Keep::get(r).map_err(at("trade_off"))?,
            trade: Keep::get(r).map_err(at("trade"))?,
            use_off: Keep::get(r).map_err(at("use_off"))?,
            uses: Keep::get(r).map_err(at("uses"))?,
            works_off: Keep::get(r).map_err(at("works_off"))?,
            works_id: Keep::get(r).map_err(at("works_id"))?,
            works: Keep::get(r).map_err(at("works"))?,
            ..Hist::default()
        };
        if n > 0 && (h.goods.years() != n || h.methods.years() != n) {
            return Err(format!("Hist: {n} years, and {} and {} of the large tables", h.goods.years(), h.methods.years()));
        }
        h.lay_out_last();
        Ok(h)
    }
    fn shape(s: &mut crate::state_file::Shape) {
        if s.new_kind("Hist") {
            use crate::state_file::Shape;
            let fields = vec![
                ("n", Shape::field(s, |x: &Hist| &x.n)),
                ("goods", Shape::field(s, |x: &Hist| &x.goods)),
                ("methods", Shape::field(s, |x: &Hist| &x.methods)),
                ("land", Shape::field(s, |x: &Hist| &x.land)),
                ("towns", Shape::field(s, |x: &Hist| &x.towns)),
                ("needs", Shape::field(s, |x: &Hist| &x.needs)),
                ("trade_off", Shape::field(s, |x: &Hist| &x.trade_off)),
                ("trade", Shape::field(s, |x: &Hist| &x.trade)),
                ("use_off", Shape::field(s, |x: &Hist| &x.use_off)),
                ("uses", Shape::field(s, |x: &Hist| &x.uses)),
                ("works_off", Shape::field(s, |x: &Hist| &x.works_off)),
                ("works_id", Shape::field(s, |x: &Hist| &x.works_id)),
                ("works", Shape::field(s, |x: &Hist| &x.works)),
            ];
            s.kind("Hist", &fields);
        }
    }
    fn parts(&self) -> Vec<(&'static str, Vec<u8>)> {
        use crate::state_file::bytes_of;
        vec![
            ("n", bytes_of(&self.n)),
            ("goods", bytes_of(&self.goods)),
            ("methods", bytes_of(&self.methods)),
            ("land", bytes_of(&self.land)),
            ("towns", bytes_of(&self.towns)),
            ("needs", bytes_of(&self.needs)),
            ("trade_off", bytes_of(&self.trade_off)),
            ("trade", bytes_of(&self.trade)),
            ("use_off", bytes_of(&self.use_off)),
            ("uses", bytes_of(&self.uses)),
            ("works_off", bytes_of(&self.works_off)),
            ("works_id", bytes_of(&self.works_id)),
            ("works", bytes_of(&self.works)),
        ]
    }
}

crate::state_file::keep!(Sparse { width, len, base, row_off, val_off, rows, bits, vals });

/// A flow between towns, or what a method used, kept field by field; a list
/// of them (the books' `trade` and `uses`, a million rows by 1900) is kept a
/// column at a time since layout 31, each column one number after another,
/// which packs to about half of what the rows did (docs/designs/memory.md,
/// "The save").
macro_rules! keep_by_columns {
    ($t:ident { $($f:ident: $ft:ty),* }) => {
        impl crate::state_file::Keep for $t {
            fn put(&self, w: &mut crate::state_file::Writer) {
                $( crate::state_file::Keep::put(&self.$f, w); )*
            }
            fn get(r: &mut crate::state_file::Reader) -> Result<Self, String> {
                Ok($t { $( $f: crate::state_file::Keep::get(r).map_err(|e| format!("{}.{}: {e}", stringify!($t), stringify!($f)))?, )* })
            }
            fn shape(s: &mut crate::state_file::Shape) {
                if s.new_kind(stringify!($t)) {
                    let fields = vec![ $( (stringify!($f), crate::state_file::Shape::field(s, |x: &$t| &x.$f)), )* ];
                    s.kind(stringify!($t), &fields);
                }
            }
            fn put_many(xs: &[Self], w: &mut crate::state_file::Writer) {
                $( <$ft as crate::state_file::Keep>::put_many(&xs.iter().map(|x| x.$f).collect::<Vec<$ft>>(), w); )*
            }
            fn get_many(r: &mut crate::state_file::Reader, n: usize) -> Result<Vec<Self>, String> {
                $( let $f: Vec<$ft> = <$ft as crate::state_file::Keep>::get_many(r, n).map_err(|e| format!("{}.{}: {e}", stringify!($t), stringify!($f)))?; )*
                Ok((0..n).map(|i| $t { $( $f: $f[i], )* }).collect())
            }
        }
    };
}
keep_by_columns!(Flow { from: u16, to: u16, good: u16, qty: f32, value: f32, carting: f32 });
keep_by_columns!(Use { town: u16, method: u16, good: u16, used: f32, burnt: f32, cost: f32 });

/// Only goods that moved. Good order is also the order of the year's
/// published rows. Each entry holds three sums, rounded only at year end.
type GoodsRow<T> = Vec<(usize, [T; 3])>;

fn record(row: &mut GoodsRow<f64>, g: usize, amounts: [f64; 3]) {
    let j = row.binary_search_by_key(&g, |e| e.0).unwrap_or_else(|j| {
        row.insert(j, (g, [0.0; 3]));
        j
    });
    for (total, x) in row[j].1.iter_mut().zip(amounts) {
        *total += x;
    }
}

/// The year now running, in double precision.
#[derive(Clone, Debug, Default)]
struct Acc {
    goods: Vec<f64>,
    land: Vec<f64>,
    methods: Vec<f64>,
    towns: Vec<f64>,
    needs: Vec<f64>,
    /// `[from * T + to]` by good: quantity, value, carting.
    trade: Vec<GoodsRow<f64>>,
    /// `[town * M + method]` by good: used as material, burnt, cost at the works.
    uses: Vec<GoodsRow<f64>>,
    /// Whether every works' books are kept (`accounts.works`).
    keep_works: bool,
    /// `[firm][KW]`, a row for every works there is (`State::F_count`), not for
    /// every one there is room for: `fit_works`.
    works: Vec<f64>,
    /// Per firm, only the goods actually used this year, in good order.
    /// Each has its materials, fuel and cost at the works. Firm numbers
    /// outlive the firms, so a full table would mostly hold zeroes.
    works_in: Vec<GoodsRow<f64>>,
    /// `[month][T][G][KMO]`
    months: Vec<f64>,
    /// `[month][T]`: each town's wage as the month ended (0 for a slot with no town)
    wages: Vec<f64>,
    month: usize,
    rent_sector: Vec<f64>,
    fund_in: f64,
    lords_in: f64,
    /// Works' dividends paid to landlords (owners, docs/rules/owners.md).
    lords_div: f64,
    hh_in: f64,
    fund_div: f64,
    issue: f64,
    /// The state's flows (docs/rules/state.md): the teachers' pay, the
    /// pensions and the rate on pay, paid after the month's check of incomes.
    state_pay: f64,
    state_pensions: f64,
    state_tax: f64,
    /// The rate on rent (docs/rules/state.md) and the parish's relief
    /// (docs/rules/relief.md), each as the landlords' part and the fund's: the
    /// tax leaves them for the treasury, the relief reaches the households.
    rent_tax: [f64; 2],
    relief: [f64; 2],
    /// The worst month's income check.
    income_err: f64,
}

/// `State::acct`: empty while the mechanism is off.
#[derive(Clone, Debug, Default)]
pub struct Books {
    /// Set by `init` when `accounts.enabled`; every hook returns at once without it.
    pub on: bool,
    pub start_year: i64,
    dims: (usize, usize, usize, usize, usize),
    cur: Acc,
    /// The towns' stocks as the books last saw them.
    stock: Mat,
    /// The month's scratch: households' income by kind `[T][11]`, the works'
    /// dividends before the owners' part was taken out, the fund as the month began.
    mk: Vec<f64>,
    /// The month's land table `[T][NS][5]`: out, hands, carting, machinery and rails got.
    ml: Vec<f64>,
    /// The goods each method can use: its materials, and every fuel if it needs heat.
    mgoods: Vec<Vec<usize>>,
    /// The land sectors that dig: quarries, clay pits, iron mines and collieries.
    digs: Vec<bool>,
    div: Vec<f64>,
    fund_open: f64,
    /// The month's rents.
    m_rents: f64,
    /// The island's account of every complete year.
    pub years: Vec<IslandYear>,
    /// Every complete year's books (`Books::year` gives one year's). Shared
    /// between copies of the island: a game tries an order given in the
    /// middle of a year on a copy (`save::Game::give`), and this is 33 MB by
    /// 1900 that the copy has no use for. Only `close_year` writes to it, and
    /// a copy that goes on to close a year while another still stands takes
    /// its own then (without the room reserved for the rest of the run).
    pub hist: std::sync::Arc<Hist>,
    /// The last complete year only: its months `[12][T][G][KMO]`, and each
    /// works' materials, fuel and cost by good in that year's works_id order.
    pub last_months: Vec<f32>,
    pub last_works_in: Vec<GoodsRow<f32>>,
    /// The last complete year only: each town's wage as each month ended
    /// `[12][T]` (`month_end`).
    pub last_wages: Vec<f32>,
    /// Seconds spent keeping the books (wall time; nothing reads it but the report).
    pub seconds: f64,
}

/// What `econ::step_month` hands over once the month's goods have moved and
/// been paid for, before prices respond. Every field is a local of that
/// function, named as it is there; what every buyer asked, got and was sold
/// is in its ledger (ledger.rs).
pub struct Month<'a> {
    // land units
    pub et: &'a [usize],
    pub sec: &'a [usize],
    pub Y: &'a [f64],
    pub Lex: &'a [f64],
    pub cart_ex: &'a [f64],
    /// The land's rents as `econ::pay_cell_rents` was handed them: the town each
    /// was paid in, the cell it was paid to, the amount. Unit by unit (`et`,
    /// `ex`, `rent_ex`), or under `mines` with each working's royalty split
    /// among the cells of its lease.
    pub land_rents: (&'a [usize], &'a [usize], &'a [f64]),
    // works
    pub fi: &'a [usize],
    pub ft: &'a [usize],
    pub fm: &'a [usize],
    pub fc: &'a [usize],
    pub out: &'a [usize],
    pub K: &'a [f64],
    pub q: &'a [f64],
    pub labor_f: &'a [f64],
    pub wages_f: &'a [f64],
    pub rent_f: &'a [f64],
    pub pay_in: &'a [f64],
    pub cart_in: &'a [f64],
    pub cart_out: &'a [f64],
    pub rev: &'a [f64],
    /// What a run of each works fetched at the town's price: the sum over its
    /// outputs of the yield times the price (joint, docs/rules/joint.md: times
    /// the merchants' take, of a works with several outputs).
    pub at_price: &'a [f64],
    /// Material quantities for this month's output, before furnace fuel.
    /// This includes only the drive inputs bought.
    pub materials: &'a Mat,
    pub pin: &'a crate::econ::Pin<'a>,
    // buyers
    pub lord_budget: &'a [f64],
    pub hh_spend: &'a [f64],
    pub lord_spend: &'a [f64],
    pub urban_pay: &'a [f64],
    /// Towns by needs: what the hands and the owners paid for each need.
    pub hh_need: &'a Mat,
    pub lord_need: &'a Mat,
    /// The month's ledger of buyers: what each line got, and what each market
    /// was asked and sold, and at what fill.
    pub ledger: &'a Ledger,
    /// The line (line.rs): by town, what the hands at home were paid for their
    /// making less what its goods cost them; and (T by G) the fuel they burnt.
    pub hand_pay: &'a [f64],
    pub hand_fuel: &'a Mat,
    // markets
    pub prod_TG: &'a Mat,
    pub exports: &'a Mat,
    pub imports: &'a Mat,
    pub w: &'a [f64],
    pub supply: &'a [f64],
    /// By town and land use (`t * NS + s`), the share of what the land's produce
    /// fetched, less the merchants' spread, that they paid (money.md); empty where
    /// they paid all of it everywhere.
    pub paid: &'a [f64],
    /// By town, the share of their wage and carting the land's hands and carters
    /// were paid (money.md: where the land fetched less than it cost and its
    /// landlords could not bear the loss); all ones elsewhere.
    pub hands_paid: &'a [f64],
}

impl Books {
    /// About how many bytes a copy of the island copies of the books: the year
    /// in progress, the last year's months and works' inputs, the month's
    /// scratch and the island's accounts, everything but the years put away
    /// (`hist`, which copies share). For measuring (`examples/books_by_month.rs`).
    pub fn copied_bytes(&self) -> usize {
        let a = &self.cur;
        let f64s = [&a.goods, &a.land, &a.methods, &a.towns, &a.needs, &a.works, &a.months, &a.wages, &a.rent_sector, &self.mk, &self.ml, &self.div];
        let years: usize = self.years.iter().map(|y| std::mem::size_of::<IslandYear>() + 8 * (y.rent_by_sector.len() + y.need_households.len() + y.need_landlords.len())).sum();
        fn table_bytes<T>(rows: &[Vec<T>]) -> usize {
            std::mem::size_of_val(rows) + rows.iter().map(|r| std::mem::size_of_val(r.as_slice())).sum::<usize>()
        }
        let rows = table_bytes(&a.works_in) + table_bytes(&self.last_works_in) + table_bytes(&a.uses) + table_bytes(&a.trade) + table_bytes(&self.mgoods);
        8 * (f64s.iter().map(|v| v.len()).sum::<usize>() + self.stock.data.len()) + 4 * (self.last_months.len() + self.last_wages.len()) + years + rows
    }

    /// The year in progress so far, in double precision: its goods `[T][G][KG]`
    /// and its towns `[T][KT]` (`GOODS_FIELDS`, `TOWN_FIELDS`). For the test
    /// that the month's ledger agrees with the books (`tests/ledger.rs`).
    pub fn year_so_far(&self) -> (&[f64], &[f64]) {
        (&self.cur.goods, &self.cur.towns)
    }

    /// The books of the k-th year of the run (None until it is complete).
    pub fn year(&self, k: usize) -> Option<YearRec<'_>> {
        let h = &self.hist;
        if k >= h.n {
            return None;
        }
        let (T, _, NS, _, S) = self.dims;
        let rows = |off: &[u32]| off[k] as usize..off[k + 1] as usize;
        Some(YearRec {
            goods: h.goods_of(k)?,
            land: &h.land[k * T * NS * KL..][..T * NS * KL],
            methods: h.methods_of(k)?,
            towns: &h.towns[k * T * KT..][..T * KT],
            needs: &h.needs[k * T * S * 2..][..T * S * 2],
            trade: &h.trade[rows(&h.trade_off)],
            uses: &h.uses[rows(&h.use_off)],
            works_id: &h.works_id[rows(&h.works_off)],
            works: &h.works[h.works_off[k] as usize * KW..h.works_off[k + 1] as usize * KW],
        })
    }
}

// ---------------------------------------------------------------- the hooks

fn new_acc(dims: (usize, usize, usize, usize, usize), F: usize, works: bool) -> Acc {
    let (T, G, NS, M, S) = dims;
    let mut goods = vec![0.0; T * G * KG];
    for k in 0..T * G {
        goods[k * KG + G_LOW] = f64::INFINITY;
        goods[k * KG + G_HIGH] = f64::NEG_INFINITY;
    }
    Acc {
        goods,
        land: vec![0.0; T * NS * KL],
        methods: vec![0.0; T * M * KM],
        towns: vec![0.0; T * KT],
        needs: vec![0.0; T * S * 2],
        trade: vec![Vec::new(); T * T],
        uses: vec![Vec::new(); T * M],
        keep_works: works,
        works: if works { vec![0.0; F * KW] } else { Vec::new() },
        works_in: if works { vec![Vec::new(); F] } else { Vec::new() },
        months: vec![0.0; 12 * T * G * KMO],
        wages: vec![0.0; 12 * T],
        month: 0,
        rent_sector: vec![0.0; NS],
        ..Acc::default()
    }
}

/// Open the books on the warmed-up economy (`sim::start_from`). Does nothing
/// unless `accounts.enabled`.
pub fn init(st: &mut State, C: &Content, P: &Params) {
    if !P.accounts.enabled {
        return;
    }
    let dims = (st.T_max, C.G, C.NS, C.M, C.S);
    let mut cur = new_acc(dims, st.F_count, P.accounts.works);
    open_stock(&mut cur, &st.inv);
    // nothing reserved for the years to come: each is put away as it closes (`room`)
    let (T, G) = (dims.0, dims.1);
    let hist = Hist { n: 0, goods: Sparse::new(KG), methods: Sparse::new(KM), ..Hist::default() };
    st.acct = Books {
        on: true,
        start_year: C.start_year,
        dims,
        cur,
        hist: std::sync::Arc::new(hist),
        last_months: vec![0.0; 12 * T * G * KMO],
        last_wages: vec![0.0; 12 * T],
        stock: st.inv.clone(),
        mk: vec![0.0; st.T_max * HH_KINDS.clone().count()],
        ml: vec![0.0; st.T_max * C.NS * (3 + C.land_goods.len())],
        // (tasks, docs/rules/tasks.md: and what the machines for tasks run on,
        // which a works holding them takes among its inputs)
        mgoods: (0..C.M)
            .map(|m| (0..C.G).filter(|&g| C.m_in[(m, g)] > 0.0 || (C.m_heat[m] > 0.0 && C.fuel_goods.contains(&g)) || C.tasks.uses.iter().any(|u| u.run.iter().any(|r| r.0 == g))).collect())
            .collect(),
        // (the content's `digs`, not its `mine` flag, which marks the two that take machinery and rails)
        digs: C.sector_digs.clone(),
        ..Books::default()
    };
}

/// Wipe the year's tables for the next one. Works are only ever added, so the
/// first `F` rows of the works' tables are all that can have been written.
fn reset(a: &mut Acc, dims: (usize, usize, usize, usize, usize), F: usize) {
    let (T, G, ..) = dims;
    for v in [&mut a.goods, &mut a.land, &mut a.methods, &mut a.towns, &mut a.needs, &mut a.months, &mut a.wages, &mut a.rent_sector] {
        v.fill(0.0);
    }
    for k in 0..T * G {
        a.goods[k * KG + G_LOW] = f64::INFINITY;
        a.goods[k * KG + G_HIGH] = f64::NEG_INFINITY;
    }
    let rows = F.min(a.works.len() / KW);
    a.works[..rows * KW].fill(0.0);
    a.works_in[..rows].fill_with(Vec::new);
    for row in a.trade.iter_mut().chain(&mut a.uses) {
        row.clear();
    }
    a.month = 0;
    (a.fund_in, a.lords_in, a.hh_in, a.fund_div, a.issue, a.income_err) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    a.lords_div = 0.0;
    (a.state_pay, a.state_pensions, a.state_tax) = (0.0, 0.0, 0.0);
    (a.rent_tax, a.relief) = ([0.0; 2], [0.0; 2]);
}

/// Make room for newly founded works, leaving each input list empty
/// until the works first buys something.
fn fit_works(a: &mut Acc, F: usize) {
    if a.keep_works && a.works.len() < F * KW {
        a.works.resize(F * KW, 0.0);
        a.works_in.resize_with(F, Vec::new);
    }
}

fn open_stock(a: &mut Acc, inv: &Mat) {
    for (k, &v) in inv.data.iter().enumerate() {
        a.goods[k * KG + G_OPEN] = v;
    }
}

/// Whatever the towns' stocks did since the books last saw them came or went
/// with districts that changed market (`people::resettle_new_towns`,
/// `peopling::move_with_cells`): between two months nothing else touches them
/// but clearing, which `note_cleared` has already counted.
fn sync_stock(b: &mut Books, inv: &Mat) {
    for (k, (&now, was)) in inv.data.iter().zip(b.stock.data.iter_mut()).enumerate() {
        if now != *was {
            b.cur.goods[k * KG + G_MOVED] += now - *was;
            *was = now;
        }
    }
}

/// The first thing in a month.
pub fn open_month(st: &mut State) {
    if !st.acct.on {
        return;
    }
    let t0 = Instant::now();
    let mut b = std::mem::take(&mut st.acct);
    sync_stock(&mut b, &st.inv);
    b.mk.iter_mut().for_each(|v| *v = 0.0);
    b.div.clear();
    b.fund_open = st.fund_cash;
    b.m_rents = 0.0;
    b.seconds += t0.elapsed().as_secs_f64();
    st.acct = b;
}

/// Timber from woodland cleared at the year's end (`land::update_land_use`),
/// which goes straight into a town's stock.
pub fn note_cleared(st: &mut State, t: usize, g: usize, qty: f64) {
    if !st.acct.on {
        return;
    }
    let G = st.acct.dims.1;
    let k = (t * G + g) * KG;
    st.acct.cur.goods[k + G_MADE] += qty;
    st.acct.cur.goods[k + G_CLEARED] += qty;
    st.acct.stock[(t, g)] += qty;
}

/// The month's trade between towns, from inside the trade block: `qt` and `tau`
/// are `[(i * na + j) * G + g]` over the active towns `A_idx`, `p` the prices
/// the goods changed hands at.
pub fn note_trade(b: &mut Books, A_idx: &[usize], qt: &[f64], tau: &[f64], p: &Mat) {
    if !b.on {
        return;
    }
    let t0 = Instant::now();
    let (T, G, ..) = b.dims;
    let na = A_idx.len();
    let kinds = HH_KINDS.clone().count();
    for (i, &ti) in A_idx.iter().enumerate() {
        for (j, &tj) in A_idx.iter().enumerate() {
            let base = (i * na + j) * G;
            for g in 0..G {
                let v = qt[base + g];
                if v > 0.0 {
                    let cart = v * tau[base + g];
                    record(&mut b.cur.trade[ti * T + tj], g, [v, v * p[(ti, g)], cart]);
                    b.mk[ti * kinds + (T_CART_TRADE - T_PAY_WORKS)] += cart;
                }
            }
        }
    }
    b.seconds += t0.elapsed().as_secs_f64();
}

/// The month's goods and what was paid for them (`econ::step_month`, after the
/// trade between towns and before prices respond).
pub fn note_month(st: &mut State, C: &Content, P: &Params, m: &Month) {
    if !st.acct.on {
        return;
    }
    let t0 = Instant::now();
    let mut b = std::mem::take(&mut st.acct);
    let (T, G, NS, M, S) = b.dims;
    fit_works(&mut b.cur, st.F_count);
    let kinds = HH_KINDS.clone().count();
    let hk = |k: usize| k - T_PAY_WORKS;
    let p = &st.price;
    // the goods the land's machines buy (machinery and rails), a column each
    let land_goods = &C.land_goods;
    let a = &mut b.cur;
    let mk = &mut b.mk;
    let mut rents = 0.0;
    // what the buyers got, from the month's ledger
    let lg = m.ledger;
    let mach_got = lg.got((Buyer::LandMachinery, Trade::Day)).expect("the land's machinery is always asked");
    // machines: the books count the land's other goods (nitrogen's and
    // breeding's chemicals) as they count what its machines for tasks got
    // (run goods and plant, added into one), bought out of its revenue
    let land_tasks = match (lg.got((Buyer::LandChemicals, Trade::Day)), lg.together(&[(Buyer::LandTasks, Trade::Day), (Buyer::LandTasks, Trade::Plant)])) {
        (Some(c), Some((_, l))) => {
            let mut x = c.clone();
            for (v, y) in x.data.iter_mut().zip(&l.data) {
                *v += *y;
            }
            Some(Cow::Owned(x))
        }
        (Some(c), None) => Some(Cow::Borrowed(c)),
        (None, Some((_, l))) => Some(l),
        (None, None) => None,
    };
    let use_f = lg.got((Buyer::Works, Trade::Day)).expect("the works are always asked");

    // ---- the land. There are tens of thousands of units and each of the month's
    // arrays over them is a quarter of a megabyte, so as few as will do are read:
    // what each unit made, its hands, its carting and the machines it got, added
    // up by town and sector. A sector's produce sells at one price in a town and
    // its hands are paid one wage, so the rest follows from the sums exactly as
    // econ::step_month works it out unit by unit: value = price * out, wages =
    // wage * hands, inputs at the town's prices, and rent is what is left of
    // value * (1 - spread). (The month's income check holds this to what the
    // landlords were in fact paid.)
    let ML = 3 + land_goods.len();
    let ml = &mut b.ml;
    ml.fill(0.0);
    for u in 0..m.et.len() {
        let r = &mut ml[(m.et[u] * NS + m.sec[u]) * ML..][..ML];
        r[0] += m.Y[u];
        r[1] += m.Lex[u];
        r[2] += m.cart_ex[u];
        for c in 0..land_goods.len() {
            r[3 + c] += mach_got[(u, c)];
        }
    }
    // mines: the sinkers of a working being opened are hands at it too, paid the
    // town's wage out of its royalty (`mines::pay_crews`)
    if !st.mine_crew_each.is_empty() {
        for u in (0..m.et.len()).filter(|&u| b.digs[m.sec[u]]) {
            ml[(m.et[u] * NS + m.sec[u]) * ML + 1] += crate::mines::crew(st, u);
        }
    }
    let spread = P.merchant_spread;
    for t in (0..T).filter(|&t| st.town_active[t]) {
        for s in 0..NS {
            let r = &ml[(t * NS + s) * ML..][..ML];
            let (out, hands, cart) = (r[0], r[1], r[2]);
            // (joint, docs/rules/joint.md: of what the merchants took)
            let value = crate::joint::sector_revenue(st, C, s, t, p) * out;
            // (money.md: what the merchants paid for it, where they could not pay all)
            let paid = value * m.paid.get(t * NS + s).copied().unwrap_or(1.0);
            let wages = m.w[t] * hands * m.hands_paid.get(t).copied().unwrap_or(1.0);
            let mut inputs = 0.0;
            for (c, &g) in land_goods.iter().enumerate() {
                inputs += r[3 + c] * p[(t, g)];
            }
            // tasks (docs/rules/tasks.md, "On the land"): what the sector's machines
            // for tasks got, run goods and plant alike, bought out of its revenue
            if let Some(got) = &land_tasks {
                for g in 0..G {
                    let x = got[(t * NS + s, g)];
                    if x != 0.0 {
                        inputs += x * p[(t, g)];
                        a.goods[(t * G + g) * KG + G_LAND] += x;
                    }
                }
            }
            let rent = paid * (1.0 - spread) - cart - wages - inputs;
            let l = &mut a.land[(t * NS + s) * KL..][..KL];
            l[L_OUT] += out;
            l[L_VALUE] += value;
            l[L_HANDS] += hands;
            l[L_WAGES] += wages;
            l[L_CART] += cart;
            l[L_INPUTS] += inputs;
            l[L_RENT] += rent;
            a.rent_sector[s] += rent;
            for (c, &g) in land_goods.iter().enumerate() {
                a.goods[(t * G + g) * KG + G_LAND] += r[3 + c];
            }
            a.towns[t * KT + T_HANDS_LAND] += hands;
            a.towns[t * KT + T_RENT_LAND] += rent;
            rents += rent;
            mk[t * kinds + hk(T_PAY_LAND)] += wages;
            mk[t * kinds + hk(T_CART_LAND)] += cart;
        }
    }

    // ---- the works
    let keep_works = a.keep_works;
    for i in 0..m.fi.len() {
        let (f, t, me) = (m.fi[i], m.ft[i], m.fm[i]);
        let gross = m.rev[i] - m.pay_in[i] - m.wages_f[i] - m.rent_f[i];
        // materials and fuel at what the merchants were paid for them; the rest of
        // what the works paid is the carting out to it
        let (mut mat_cost, mut all_cost) = (0.0, 0.0);
        for &g in &b.mgoods[me] {
            let used = use_f[(i, g)];
            if used > 0.0 {
                let mat = m.materials[(i, g)];
                let at_town = m.pin.at(i, g, &st.delta).min(p[(t, g)]);
                mat_cost += mat * at_town;
                all_cost += used * at_town;
                let k = (t * G + g) * KG;
                a.goods[k + G_INPUTS] += mat;
                a.goods[k + G_FUEL] += used - mat;
                let amounts = [mat, used - mat, used * m.pin.at(i, g, &st.delta)];
                record(&mut a.uses[t * M + me], g, amounts);
                if keep_works {
                    record(&mut a.works_in[f], g, amounts);
                }
            }
        }
        // the runs' revenue at the town's price (as the month reckoned it)
        let value = m.q[i] * m.at_price[i];
        let k = (t * M + me) * KM;
        a.methods[k + M_OUT] += m.q[i];
        a.methods[k + M_VALUE] += value;
        a.methods[k + M_WORKS] += 1.0;
        a.methods[k + M_CAP] += m.K[i];
        a.methods[k + M_HANDS] += m.labor_f[i];
        a.methods[k + M_WAGES] += m.wages_f[i];
        a.methods[k + M_INPUTS] += mat_cost;
        a.methods[k + M_FUEL] += all_cost - mat_cost;
        a.methods[k + M_CART_IN] += m.cart_in[i];
        a.methods[k + M_CART_OUT] += m.cart_out[i];
        a.methods[k + M_RENT] += m.rent_f[i];
        a.methods[k + M_PROFIT] += gross;
        a.towns[t * KT + T_HANDS_WORKS] += m.labor_f[i];
        a.towns[t * KT + T_RENT_SITES] += m.rent_f[i];
        rents += m.rent_f[i];
        mk[t * kinds + hk(T_PAY_WORKS)] += m.wages_f[i];
        mk[t * kinds + hk(T_CART_WORKS)] += m.cart_in[i] + m.cart_out[i];
        if keep_works {
            let w = &mut a.works[f * KW..(f + 1) * KW];
            w[W_OUT] += m.q[i];
            w[W_VALUE] += value;
            w[W_REVENUE] += m.rev[i];
            w[W_INPUTS] += mat_cost;
            w[W_FUEL] += all_cost - mat_cost;
            w[W_CART_IN] += m.cart_in[i];
            w[W_CART_OUT] += m.cart_out[i];
            w[W_HANDS] += m.labor_f[i];
            w[W_WAGES] += m.wages_f[i];
            w[W_RENT] += m.rent_f[i];
            w[W_PROFIT] += gross;
            w[W_UTIL] += m.q[i] / m.K[i].max(1e-12);
            w[W_MONTHS] += 1.0;
        }
    }

    // ---- the hands at home (line.rs): the goods their making took, and their pay
    if let Some(got) = lg.got((Buyer::Hands, Trade::Day)) {
        for t in 0..T {
            for g in 0..G {
                let x = got[(t, g)];
                if x != 0.0 {
                    let fuel = if m.hand_fuel.rows > t && m.hand_fuel.cols == G { m.hand_fuel[(t, g)].min(x) } else { 0.0 };
                    let k = (t * G + g) * KG;
                    a.goods[k + G_INPUTS] += x - fuel;
                    a.goods[k + G_FUEL] += fuel;
                }
            }
        }
    }
    for t in 0..T.min(m.hand_pay.len()) {
        mk[t * kinds + hk(T_PAY_HAND)] += m.hand_pay[t];
    }

    // ---- works being built: their orders for capacity, and then (tasks) the
    // plant of their machines, which is building as a works' capacity is
    for l in [(Buyer::WorksOrders, Trade::Plant), (Buyer::WorksTasks, Trade::Plant)].into_iter().filter_map(|k| lg.line(k)) {
        for (r, (&f, &t)) in l.who.iter().zip(&l.town).enumerate() {
            let mut pay = 0.0;
            for (j, &got) in l.got.row(r).iter().enumerate() {
                if got != 0.0 {
                    let g = l.good(j);
                    a.goods[(t * G + g) * KG + G_BUILD] += got;
                    pay += got * p[(t, g)];
                }
            }
            a.towns[t * KT + T_INVEST] += pay;
            if keep_works {
                a.works[f * KW + W_INVEST] += pay;
            }
        }
    }

    // ---- railways and canals
    // (a line buys each material where it can be had along its way: a row for each town it bought in)
    let proj = lg.line((Buyer::Ways, Trade::Plant)).expect("the railways and canals are always asked");
    for (r, &t) in proj.town.iter().enumerate() {
        let got = proj.got.row(r);
        let mut pay = 0.0;
        for g in 0..G {
            if got[g] != 0.0 {
                a.goods[(t * G + g) * KG + G_PROJ] += got[g];
                pay += got[g] * p[(t, g)];
            }
        }
        a.towns[t * KT + T_PROJECTS] += pay;
    }
    for pr in &st.projects {
        // the navvies' wages on those materials, as econ::step_month has just
        // paid them, in the town whose hands dig the line: three tenths for a
        // railway, a canal says its own
        let (t, wages) = (pr.town, pr.navvy_pay);
        a.towns[t * KT + T_PROJECTS] += wages;
        mk[t * kinds + hk(T_PAY_PROJ)] += wages;
    }
    // ---- the university's rooms, bought by the treasury as a project's materials
    if let Some(l) = lg.line((Buyer::University, Trade::Plant)) {
        let g = l.good(0);
        for (r, &t) in l.town.iter().enumerate() {
            let got = l.got[(r, 0)];
            if got != 0.0 {
                a.goods[(t * G + g) * KG + G_PROJ] += got;
                a.towns[t * KT + T_PROJECTS] += got * p[(t, g)];
            }
        }
    }
    // ---- households and landlords; the markets
    // (each good's decay as econ::step_month takes it: the content's, and all that is left of a good that does
    // not keep, which is then spoiled)
    let decay = crate::tree::month_loss(C, P);
    let hh_got = lg.got((Buyer::Households, Trade::Day)).expect("the households are always asked");
    let lord_got = lg.got((Buyer::Landlords, Trade::Day)).expect("the landlords are always asked");
    let cart_tasks = lg.together(&[(Buyer::Lorries, Trade::Day), (Buyer::Lorries, Trade::Plant)]);
    for t in (0..T).filter(|&t| st.town_active[t]) {
        let kt = t * KT;
        a.towns[kt + T_SPEND_HH] += m.hh_spend[t];
        a.towns[kt + T_SPEND_LORDS] += m.lord_spend[t];
        a.towns[kt + T_RENT_TOWN] += m.urban_pay[t];
        rents += m.urban_pay[t];
        a.towns[kt + T_WAGE] += m.w[t];
        // (the wage the month ends at: `econ::step_month` makes this the town's wage)
        a.wages[a.month.min(11) * T + t] = m.w[t];
        a.towns[kt + T_SUPPLY] += m.supply[t];
        if st.carters.len() == T {
            a.towns[kt + T_CARTERS] += st.carters[t];
        }
        if st.cn.navvies.len() == T {
            a.towns[kt + T_NAVVIES] += st.cn.navvies[t];
        }
        // the lorry: the households' purchase of their lorries' oil and plant
        if let Some((_, got)) = &cart_tasks {
            for g in 0..G {
                let x = got[(t, g)];
                if x != 0.0 {
                    a.goods[(t * G + g) * KG + G_HH] += x;
                    a.towns[kt + T_SPEND_HH] += x * p[(t, g)];
                }
            }
        }
        for g in 0..G {
            let k = (t * G + g) * KG;
            let lord = lord_got[(t, g)];
            a.goods[k + G_HH] += hh_got[(t, g)];
            a.goods[k + G_LORDS] += lord;
            a.goods[k + G_MADE] += m.prod_TG[(t, g)];
            a.goods[k + G_SENT] += m.exports[(t, g)];
            a.goods[k + G_RECV] += m.imports[(t, g)];
            a.goods[k + G_ASKED] += lg.asked[(t, g)];
            // the stock, step by step as econ::step_month moves it: sales out, what
            // is left decays, the month's make in, never below nothing; then the
            // trade, and never below nothing again. Where more was sold than was
            // in store the floor makes up the difference: that is `oversold`.
            let sold = lg.sold[(t, g)];
            let left = b.stock[(t, g)] - sold;
            let v1 = left * (1.0 - decay[g]) + m.prod_TG[(t, g)];
            let v2 = v1.max(0.0) + m.imports[(t, g)] - m.exports[(t, g)];
            a.goods[k + G_SPOILED] += left.max(0.0) * decay[g];
            a.goods[k + G_OVERSOLD] += (-left).max(0.0) * decay[g] + (-v1).max(0.0) + (-v2).max(0.0);
            let km = ((a.month.min(11) * T + t) * G + g) * KMO;
            a.months[km + 1] = m.prod_TG[(t, g)];
            a.months[km + 2] = sold;
            a.months[km + 3] = st.inv[(t, g)];
        }
        // what each need cost: the goods bought for it, at the month's prices
        for s in 0..S {
            a.needs[(t * S + s) * 2] += m.hh_need[(t, s)];
            a.needs[(t * S + s) * 2 + 1] += m.lord_need[(t, s)];
        }
    }
    b.m_rents = rents;
    b.stock.data.copy_from_slice(&st.inv.data);
    b.seconds += t0.elapsed().as_secs_f64();
    st.acct = b;
}

/// The worse of two balances, where a value that is not a finite number is the
/// worst of all. `f64::max` passes over a NaN, so a check kept with it would read
/// a NaN as balanced; here it counts as infinite, and stays so.
fn worse(a: f64, b: f64) -> f64 {
    if !(a.is_finite() && b.is_finite()) { f64::INFINITY } else { a.max(b) }
}

/// Every works' dividend, before the owners' part is taken out of the list.
pub fn note_dividends(b: &mut Books, div: &[f64]) {
    if b.on {
        // (into the same buffer every month: see `Hist`)
        b.div.clear();
        b.div.extend_from_slice(div);
    }
}

/// The state's flows of the month (docs/rules/state.md), paid after the
/// month's incomes were checked: the teachers' pay, the pensions and the rate
/// on pay. They go into the island's account, not the towns' kinds.
pub fn note_state(st: &mut State, pay: f64, pensions: f64, tax: f64) {
    if st.acct.on {
        let a = &mut st.acct.cur;
        a.state_pay += pay;
        a.state_pensions += pensions;
        a.state_tax += tax;
    }
}

/// The rate on rent and the parish's relief of the month (docs/rules/state.md,
/// docs/rules/relief.md), each as the landlords' part and the fund's, taken out
/// of the rents after the month's incomes were checked.
pub fn note_rent_flows(st: &mut State, tax: [f64; 2], relief: [f64; 2]) {
    if st.acct.on {
        let a = &mut st.acct.cur;
        for k in 0..2 {
            a.rent_tax[k] += tax[k];
            a.relief[k] += relief[k];
        }
    }
}

/// The month's incomes, once dividends are declared and new money issued and
/// before the purses are credited: `merch` is each town's merchants' takings
/// less what they paid out, `hh_inc` everything its households are about to
/// receive.
///
/// `lord_div` is the landlords' part of the works' dividends by town, under
/// `owners` (empty without it); `mdiv`, the merchants' dividends, and
/// `issue_lords`, the owners' part of the new money, are theirs too. All three
/// are in the landlords' income already, and none is counted as rent.
/// `issue_hh` is the hands' part of the new money (`money::shares`).
#[allow(clippy::too_many_arguments)]
pub fn close_month(st: &mut State, fi: &[usize], ft: &[usize], fm: &[usize], merch: &[f64], hh_inc: &[f64], fdiv: &[f64], mdiv: &[f64], lord_div: &[f64], fund_div: f64, issue_hh: &[f64], issue_lords: &[f64], pop_total: f64) {
    if !st.acct.on {
        return;
    }
    let t0 = Instant::now();
    let mut b = std::mem::take(&mut st.acct);
    let (T, G, _, M, _) = b.dims;
    let kinds = HH_KINDS.clone().count();
    let hk = |k: usize| k - T_PAY_WORKS;
    let a = &mut b.cur;
    fit_works(a, st.F_count);

    // dividends: each works' and method's, as paid out to its holders
    for (k, &f) in fi.iter().enumerate() {
        let d = b.div.get(k).copied().unwrap_or(0.0);
        if d == 0.0 {
            continue;
        }
        a.methods[(ft[k] * M + fm[k]) * KM + M_DIV] += d;
        if a.keep_works {
            a.works[f * KW + W_DIV] += d;
        }
    }
    let mut err: f64 = 0.0;
    for t in 0..T {
        let popshare = st.pop[t] / pop_total;
        let row = &mut b.mk[t * kinds..(t + 1) * kinds];
        row[hk(T_DIV_WORKS)] = fdiv[t];
        row[hk(T_DIV_MERCH)] = mdiv[t];
        row[hk(T_FUND)] = fund_div * popshare;
        row[hk(T_ISSUE)] = issue_hh[t];
        let mut sum = 0.0;
        for (j, &v) in row.iter().enumerate() {
            a.towns[t * KT + T_PAY_WORKS + j] += v;
            sum += v;
        }
        // the kinds must add up to what the households are about to be paid; the
        // merchants' dividend stands among them in the table but is the owners'
        // (docs/rules/wants.md, "The groups")
        err = worse(err, (sum - mdiv[t] - hh_inc[t]).abs() / hh_inc[t].abs().max(1.0));
        a.hh_in += hh_inc[t];
        a.towns[t * KT + T_MERCH_NET] += merch[t];
        // the month's closing price, of every slot: one with no town yet stands at
        // the price it will open at, and that is what the month's message says too;
        // a good with no price in the town has none (prices.md, "No price without a maker")
        for g in 0..G {
            let p = if crate::prices::has_price(st, t, g) { st.price[(t, g)] } else { f64::NAN };
            a.months[((a.month.min(11) * T + t) * G + g) * KMO] = p;
        }
        if !st.town_active[t] {
            continue;
        }
        for g in 0..G {
            // (a good with no price in the town that month adds nothing to the
            // year's price, its low, its high or its anchor: prices.md)
            if !crate::prices::has_price(st, t, g) {
                continue;
            }
            let k = (t * G + g) * KG;
            let pr = st.price[(t, g)];
            a.goods[k + G_PRICE] += pr;
            a.goods[k + G_LOW] = a.goods[k + G_LOW].min(pr);
            a.goods[k + G_HIGH] = a.goods[k + G_HIGH].max(pr);
            if st.price_anchor.rows == T {
                a.goods[k + G_ANCHOR] += st.price_anchor[(t, g)];
            }
        }
    }
    a.fund_div += fund_div;
    let (issue_h, issue_l) = (crate::util::pairwise_sum(issue_hh), crate::util::pairwise_sum(issue_lords));
    a.issue += issue_h + issue_l;

    // rents: what tenants paid against what landlords and the fund received
    let m_rents = b.m_rents;
    let lords: f64 = st.lord_income.iter().sum();
    let fund_in = st.fund_cash - b.fund_open + fund_div;
    a.lords_in += lords;
    a.fund_in += fund_in;
    // owners: what the landlords had of the works' and the shops' dividends and
    // of the new money is not rent
    let lords_rent = lords - crate::util::pairwise_sum(mdiv) - issue_l
        - if lord_div.is_empty() {
            0.0
        } else {
            let d: f64 = lord_div.iter().sum();
            a.lords_div += d;
            d
        };
    err = worse(err, (m_rents - lords_rent - fund_in).abs() / m_rents.abs().max(1.0));
    a.income_err = worse(a.income_err, err);
    a.month += 1;
    b.seconds += t0.elapsed().as_secs_f64();
    st.acct = b;
}

// ---------------------------------------------------------------- the year's end

/// Close the year's books (`sim::run_year`, after the yearly step): finish the
/// means, value what is owned, check the balances, and put the year away.
pub fn close_year(st: &mut State, C: &Content, P: &Params, year: i64) {
    if !st.acct.on {
        return;
    }
    let t0 = Instant::now();
    let mut b = std::mem::take(&mut st.acct);
    let dims = b.dims;
    let (T, G, NS, M, S) = dims;
    // stock that went with a district at the year's end belongs to this year
    sync_stock(&mut b, &st.inv);
    let mut a = std::mem::take(&mut b.cur);
    let n = a.month.max(1) as f64;

    // ---- the goods: means, closing stock, and the balance
    let (mut worst, mut worst_at, mut worst_units) = (0.0f64, (0, 0), 0.0f64);
    let (mut oversold, mut all_bought) = (0.0, 0.0);
    for t in 0..T {
        for g in 0..G {
            let r = &mut a.goods[(t * G + g) * KG..(t * G + g + 1) * KG];
            r[G_STOCK] = st.inv[(t, g)];
            // the year's price is the mean of the months it had one (prices.md, "No
            // price without a maker"), and none for a year it had none
            let priced = (0..a.month.min(12)).filter(|&mo| a.months[((mo * T + t) * G + g) * KMO].is_finite()).count();
            let n = if st.town_active[t] { priced.max(1) as f64 } else { n };
            r[G_PRICE] /= n;
            r[G_ANCHOR] /= n;
            if !r[G_LOW].is_finite() {
                if st.town_active[t] && priced == 0 && a.month > 0 {
                    // none: nought, as an anchor that is off is (the books keep only numbers)
                    (r[G_PRICE], r[G_LOW], r[G_HIGH], r[G_ANCHOR]) = (0.0, 0.0, 0.0, 0.0);
                } else {
                    // a town not yet founded has no months: its price is the one it stands at
                    (r[G_PRICE], r[G_LOW], r[G_HIGH]) = (st.price[(t, g)], st.price[(t, g)], st.price[(t, g)]);
                }
            }
            let bought = r[G_HH] + r[G_LORDS] + r[G_INPUTS] + r[G_FUEL] + r[G_LAND] + r[G_BUILD] + r[G_PROJ];
            let left = r[G_MADE] + r[G_RECV] + r[G_MOVED] + r[G_OVERSOLD] - bought - r[G_SENT] - r[G_SPOILED] - (r[G_STOCK] - r[G_OPEN]);
            oversold += r[G_OVERSOLD] * r[G_PRICE];
            all_bought += bought * r[G_PRICE];
            let through = r[G_OPEN] + r[G_MADE] + r[G_RECV];
            if !(left.is_finite() && through.is_finite()) {
                // not a number, or infinite: the worst there can be, and the first
                // such place is the one kept (see `worse`)
                if worst.is_finite() {
                    (worst, worst_at, worst_units) = (f64::INFINITY, (t, g), left);
                }
            } else if through > 1e-6 && left.abs() / through > worst {
                (worst, worst_at, worst_units) = (left.abs() / through, (t, g), left);
            }
        }
    }
    for v in a.land.chunks_mut(KL) {
        v[L_HANDS] /= n;
    }
    for v in a.methods.chunks_mut(KM) {
        v[M_WORKS] /= n;
        v[M_CAP] /= n;
        v[M_HANDS] /= n;
    }

    // ---- the towns, and the island's sums
    let mut y = IslandYear { year, rent_by_sector: a.rent_sector.clone(), ..IslandYear::default() };
    for t in 0..T {
        let r = &mut a.towns[t * KT..(t + 1) * KT];
        for k in [T_WAGE, T_SUPPLY, T_CARTERS, T_NAVVIES, T_HANDS_LAND, T_HANDS_WORKS] {
            r[k] /= n;
        }
        r[T_POP] = if st.town_active[t] { st.pop[t] } else { 0.0 };
        r[T_STOCK_VALUE] = (0..G).map(|g| st.inv[(t, g)] * st.price[(t, g)]).sum();
        r[T_CASH_HH] = st.hh_cash[t];
        r[T_CASH_LORDS] = st.lord_cash[t];
        r[T_CASH_MERCH] = st.merch_cash[t];
        y.pay_works += r[T_PAY_WORKS];
        y.pay_land += r[T_PAY_LAND];
        y.pay_projects += r[T_PAY_PROJ];
        y.pay_hand += r[T_PAY_HAND];
        y.carting += r[T_CART_WORKS] + r[T_CART_LAND] + r[T_CART_TRADE];
        y.div_households += r[T_DIV_WORKS];
        y.merchants_div += r[T_DIV_MERCH];
        y.merchants_kept += r[T_MERCH_NET] - r[T_DIV_MERCH];
        y.rent_sites += r[T_RENT_SITES];
        y.rent_town += r[T_RENT_TOWN];
        y.spend_households += r[T_SPEND_HH];
        y.spend_landlords += r[T_SPEND_LORDS];
        y.invest += r[T_INVEST];
        y.projects += r[T_PROJECTS];
    }
    let profit: f64 = (0..T * M).map(|k| a.methods[k * KM + M_PROFIT]).sum();
    y.div_landlords = a.lords_div;
    y.works_kept = profit - y.div_households - y.div_landlords;
    for s in 0..NS {
        if b.digs[s] {
            y.rent_pits += a.rent_sector[s];
        } else {
            y.rent_farm += a.rent_sector[s];
        }
    }
    y.need_households = (0..S).map(|s| (0..T).map(|t| a.needs[(t * S + s) * 2]).sum()).collect();
    y.need_landlords = (0..S).map(|s| (0..T).map(|t| a.needs[(t * S + s) * 2 + 1]).sum()).collect();
    y.issue = a.issue;
    y.fund_div = a.fund_div;
    y.to_households = a.hh_in;
    y.to_landlords = a.lords_in;
    y.to_fund = a.fund_in;
    // state (docs/rules/state.md): the teachers' pay and the pensions reach the
    // households, the tax leaves them; nothing of it while the purse pays nothing
    (y.pay_state, y.pensions, y.tax_pay) = (a.state_pay, a.state_pensions, a.state_tax);
    if y.pay_state != 0.0 || y.pensions != 0.0 || y.tax_pay != 0.0 {
        y.to_households += y.pay_state + y.pensions - y.tax_pay;
    }
    // the rate on rent leaves the landlords and the fund for the treasury, and the
    // parish's relief goes from them to the households; nothing while neither acts
    y.tax_rent = a.rent_tax[0] + a.rent_tax[1];
    y.relief = a.relief[0] + a.relief[1];
    if y.tax_rent != 0.0 || y.relief != 0.0 {
        y.to_landlords -= a.rent_tax[0] + a.relief[0];
        y.to_fund -= a.rent_tax[1] + a.relief[1];
        y.to_households += y.relief;
    }

    // ---- the headlines
    let rents = y.rent_farm + y.rent_pits + y.rent_sites + y.rent_town;
    let merchants = y.merchants_div + y.merchants_kept;
    y.wage_bill = y.pay_works + y.pay_land + y.pay_projects + y.pay_hand + y.carting;
    y.spending = y.spend_households + y.spend_landlords + y.rent_town + y.invest + y.projects;
    // state: the teachers are paid for work, and the treasury bought their work
    if y.pay_state != 0.0 {
        y.wage_bill += y.pay_state;
        y.spending += y.pay_state;
    }
    y.income = y.wage_bill + profit + merchants + rents;
    let inc = if y.income.abs() > 1e-9 { y.income } else { f64::NAN };
    y.share_work = y.wage_bill / inc;
    y.share_works = profit / inc;
    y.share_merchants = merchants / inc;
    y.share_land = rents / inc;
    y.pay_share = y.wage_bill / if y.to_households.abs() > 1e-9 { y.to_households } else { f64::NAN };

    // ---- who owns what: works at their book (`owners::works_value`), land at
    // `years_purchase` times the rent it paid this year
    for f in 0..st.F_count {
        if st.f_alive[f] {
            y.works_value += crate::owners::works_value(st, C, f);
        }
    }
    y.land_value = P.years_purchase * rents;
    y.money = Money {
        // (the lorry, docs/rules/tasks.md, "The lorry": with the hauliers' tills, which are theirs)
        households: st.hh_cash.iter().sum::<f64>() + st.tasks.cart_till.iter().sum::<f64>(),
        landlords: st.lord_cash.iter().sum(),
        merchants: st.merch_cash.iter().sum(),
        works: (0..st.f_cash.len()).map(|f| st.f_cash[f]).sum(),
        projects: st.projects.iter().map(|pr| pr.cash).sum(),
        fund: st.fund_cash,
        treasury: st.purse.treasury,
    };
    let bill = if y.wage_bill > 1e-9 { y.wage_bill } else { f64::NAN };
    y.works_years = y.works_value / bill;
    y.land_years = y.land_value / bill;
    y.ownership_years = y.works_years + y.land_years;
    y.balance_goods = worst;
    y.balance_goods_at = worst_at;
    y.balance_goods_units = worst_units;
    y.balance_income = a.income_err;
    y.balance_spending = worse(0.0, (y.income - y.spending).abs() / y.spending.abs().max(1.0));
    y.oversold_share = oversold / if all_bought > 0.0 { all_bought } else { f64::NAN };

    // ---- the headline series: the year's figure in each of its twelve months
    let k0 = ((year - b.start_year).max(0) as usize) * 12;
    for (name, v) in headline(&y) {
        if let Some(&s) = st.series.index.get(name) {
            for d in st.series.data[s].iter_mut().skip(k0).take(12) {
                *d = v;
            }
        }
    }

    // ---- put the year away (in the run's own history, which no copy of the
    // island holds while the run is stepped: `make_mut` copies nothing then)
    let h = std::sync::Arc::make_mut(&mut b.hist);
    // the two large tables kept sparse, and laid out whole for the last year beside
    for (last, all, year) in [(&mut h.last_goods, &mut h.goods, &a.goods), (&mut h.last_methods, &mut h.methods, &a.methods)] {
        last.clear();
        last.extend(year.iter().map(|&v| v as f32));
        all.push(last);
    }
    for (all, year) in [(&mut h.land, &a.land), (&mut h.towns, &a.towns), (&mut h.needs, &a.needs)] {
        room(all, year.len());
        all.extend(year.iter().map(|&v| v as f32));
    }
    if h.n == 0 {
        (h.trade_off, h.use_off, h.works_off) = (vec![0], vec![0], vec![0]);
    }
    room(&mut h.trade, a.trade.iter().map(Vec::len).sum());
    room(&mut h.uses, a.uses.iter().map(Vec::len).sum());
    for from in 0..T {
        for to in 0..T {
            for &(g, [qty, value, carting]) in &a.trade[from * T + to] {
                h.trade.push(Flow { from: from as u16, to: to as u16, good: g as u16, qty: qty as f32, value: value as f32, carting: carting as f32 });
            }
        }
    }
    for t in 0..T {
        for me in 0..M {
            for &(g, [used, burnt, cost]) in &a.uses[t * M + me] {
                if used > 0.0 || burnt > 0.0 {
                    h.uses.push(Use { town: t as u16, method: me as u16, good: g as u16, used: used as f32, burnt: burnt as f32, cost: cost as f32 });
                }
            }
        }
    }
    // (works founded at the year's end have a row too, with the year's end's capacity and cash in it)
    fit_works(&mut a, st.F_count);
    if a.keep_works {
        // A works' row is kept for the last complete year only, the one its card shows. The
        // colony has a hundred thousand works, and a row for each in every year was half of
        // all the books held, with nobody to read it.
        h.works_id.clear();
        h.works.clear();
        h.works_off.fill(0);
        b.last_works_in.clear();
        for f in 0..st.F_count.min(a.works.len() / KW) {
            let w = &mut a.works[f * KW..(f + 1) * KW];
            if !(st.f_alive[f] || w[W_MONTHS] > 0.0 || w[W_INVEST] != 0.0) {
                continue;
            }
            w[W_METHOD] = st.method(f) as f64;
            w[W_TOWN] = st.f_town[f] as f64;
            w[W_CAP] = st.f_K[f];
            w[W_HANDS] /= n;
            w[W_UTIL] /= w[W_MONTHS].max(1.0);
            w[W_CASH] = st.f_cash[f];
            h.works_id.push(f as u32);
            h.works.extend(w.iter().map(|&v| v as f32));
            // The works' card shows goods whose quantities survive rounding.
            let inputs = a.works_in[f].iter().map(|&(g, r)| (g, r.map(|v| v as f32)));
            b.last_works_in.push(inputs.filter(|(_, r)| r[0] > 0.0 || r[1] > 0.0).collect());
        }
    }
    h.trade_off.push(h.trade.len() as u32);
    h.use_off.push(h.uses.len() as u32);
    h.works_off.push(h.works_id.len() as u32);
    h.n += 1;
    for (d, &v) in b.last_months.iter_mut().zip(&a.months) {
        *d = v as f32;
    }
    for (d, &v) in b.last_wages.iter_mut().zip(&a.wages) {
        *d = v as f32;
    }
    b.years.push(y);
    // the same tables, wiped, for the year to come
    reset(&mut a, dims, st.F_count);
    open_stock(&mut a, &st.inv);
    b.cur = a;
    b.seconds += t0.elapsed().as_secs_f64();
    st.acct = b;
}

/// The headline series and their values for a year.
fn headline(y: &IslandYear) -> [(&'static str, f64); 8] {
    [
        ("acct_share_work", y.share_work),
        ("acct_share_works", y.share_works),
        ("acct_share_merchants", y.share_merchants),
        ("acct_share_land", y.share_land),
        ("acct_pay_share", y.pay_share),
        ("acct_works_years", y.works_years),
        ("acct_land_years", y.land_years),
        ("acct_ownership_years", y.ownership_years),
    ]
}

/// The headline series' figures for `year`, each with its place in the series
/// registry: what `close_year` wrote into all twelve of the year's months.
/// Empty while the books are off or the year is still open.
///
/// Every other series has a month's figure when the month has been played.
/// These have none until the year's books close (a month of a year in
/// progress holds NaN, however the game got there), and then all twelve at
/// once. So whoever copies the months out as they are played (`live::live_month`)
/// has to be told the twelve again with the year, and `live::live_year` hands
/// them this (`LiveYear::year_series`).
pub fn year_series(st: &State, year: i64) -> Vec<(usize, f64)> {
    let b = &st.acct;
    let Some(y) = usize::try_from(year - b.start_year).ok().and_then(|k| b.years.get(k)) else { return Vec::new() };
    headline(y).iter().filter_map(|&(name, v)| st.series.index.get(name).map(|&s| (s, v))).collect()
}

/// Whether a series is one of the books' own (`add_series`). They are worked
/// out from the run and add nothing to it, so what fingerprints a run
/// (`save::check`) leaves them out: a game saved before there were books, or
/// with them off, is the same game.
pub fn own_series(name: &str) -> bool {
    // (the gauges', read off the books, are theirs too: docs/rules/gauges.md; and the
    // reckonings of pay by class and of the people's ages, which only watch:
    // docs/rules/pay.md, docs/rules/people.md; and births' watcher, docs/rules/births.md;
    // and coverage, the purse's year figure: docs/rules/gauges.md, "Coverage")
    name.starts_with("acct_") || name.starts_with("gauge_") || name.starts_with("pay_") || name.starts_with("ages_") || name == "births_y_raised" || name == "state_coverage" || name == "state_rent_over_floors"
}

/// The headline series, added after everyone else's so those keep their places
/// (`observer::init`, only when the mechanism is on). Each holds the year's
/// figure in all twelve of its months, written when the year's books close;
/// until then a month of the year holds no figure (NaN).
pub fn add_series(reg: &mut Series, n_months: usize) {
    reg.add("acct_share_work", "Work's share of income", "distribution", "share", n_months);
    reg.add("acct_share_works", "Works' owners' share of income", "distribution", "share", n_months);
    reg.add("acct_share_merchants", "Merchants' share of income", "distribution", "share", n_months);
    reg.add("acct_share_land", "Land's owners' share of income", "distribution", "share", n_months);
    reg.add("acct_pay_share", "Share of household income that is pay", "distribution", "share", n_months);
    reg.add("acct_works_years", "All works, in years of the wage bill", "distribution", "years", n_months);
    reg.add("acct_land_years", "All land, in years of the wage bill", "distribution", "years", n_months);
    reg.add("acct_ownership_years", "Works and land, in years of the wage bill", "distribution", "years", n_months);
}

// ---------------------------------------------------------------- what the viewer asks for

/// One good in one town's books for a year. Quantities are the year's totals.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GoodBooks {
    pub good: usize,
    pub name: String,
    pub made: f64,
    /// Of `made`, timber from woodland cleared.
    pub cleared: f64,
    pub households: f64,
    pub landlords: f64,
    pub works_inputs: f64,
    pub works_fuel: f64,
    pub land: f64,
    pub building: f64,
    pub projects: f64,
    /// All eight buyers together.
    pub bought: f64,
    pub sent: f64,
    pub received: f64,
    pub spoiled: f64,
    pub moved: f64,
    /// Sold though it was not in store.
    pub oversold: f64,
    pub stock_open: f64,
    pub stock: f64,
    pub asked: f64,
    /// Asked for and not had.
    pub unmet: f64,
    pub price: f64,
    pub price_low: f64,
    pub price_high: f64,
    /// The merchants' anchor (None unless the prices mechanism is on).
    pub anchor: Option<f64>,
    /// made + received + moved + oversold - bought - sent - spoiled - (stock - stock_open):
    /// what the books cannot place (rounding; these tables are kept in single precision).
    pub unplaced: f64,
}

/// One land sector in one town's books for a year.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct LandBooks {
    pub sector: usize,
    pub name: String,
    /// The good it makes.
    pub good: usize,
    pub out: f64,
    pub value: f64,
    pub hands: f64,
    pub wages: f64,
    pub carting: f64,
    pub inputs: f64,
    pub rent: f64,
}

/// One good a method (or a works) used in a year.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct WorksInput {
    pub good: usize,
    pub name: String,
    /// Used as material.
    pub used: f64,
    /// Burnt as fuel.
    pub burnt: f64,
    /// What both cost delivered to the works.
    pub cost: f64,
}

/// One method in one town's books for a year.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct MethodBooks {
    pub method: usize,
    pub name: String,
    /// The good it makes.
    pub good: usize,
    pub out: f64,
    pub value: f64,
    pub works: f64,
    pub capacity: f64,
    pub hands: f64,
    pub wages: f64,
    pub inputs: f64,
    pub fuel: f64,
    pub cart_in: f64,
    pub cart_out: f64,
    pub rent: f64,
    pub profit: f64,
    pub dividends: f64,
    /// What its works used, good by good.
    pub uses: Vec<WorksInput>,
}

/// A flow between this town and another.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct TownFlow {
    /// The other town.
    pub town: usize,
    pub good: usize,
    pub qty: f64,
    /// At the sending town's price.
    pub value: f64,
    /// Carting paid on it (to the sending town's carters, by the receiving town's merchants).
    pub carting: f64,
}

/// Spending on one need in a town.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct NeedBooks {
    pub need: usize,
    pub name: String,
    pub households: f64,
    pub landlords: f64,
}

/// One town's books for one year.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct TownBooks {
    pub year: i64,
    pub town: usize,
    pub name: String,
    /// One per good, in the content's order.
    pub goods: Vec<GoodBooks>,
    /// One per land sector, in the content's order.
    pub land: Vec<LandBooks>,
    /// The methods that worked here this year.
    pub methods: Vec<MethodBooks>,
    /// The town's own figures by name (`TOWN_FIELDS`): people, the wage, hands,
    /// what its households received by kind, rents, spending, merchants, cash.
    pub figures: Vec<(String, f64)>,
    pub needs: Vec<NeedBooks>,
    /// What the town sent, and what it received, by town and good.
    pub sent: Vec<TownFlow>,
    pub received: Vec<TownFlow>,
    /// For the last complete year only: each month's price, make, sales and
    /// closing stock of every good, `[month][good]` in `MONTH_FIELDS` order.
    pub months: Option<Vec<Vec<[f64; KMO]>>>,
}

/// The region's hands in `year`, the year's means summed over the towns, as shares of all at
/// work on the land, in the works and carting (`TOWN_FIELDS`' `hands_land`, `hands_works` and
/// `carters`; the navvies counted in the whole). None when the books are off, the year is not
/// complete, or nobody worked.
pub fn hands_split(st: &State, year: i64) -> Option<[f64; 3]> {
    let b = &st.acct;
    let rec = b.year(usize::try_from(year - b.start_year).ok()?)?;
    let T = b.dims.0;
    let col = |c: usize| (0..T).map(|t| rec.towns[t * KT + c] as f64).sum::<f64>();
    let (land, works, carts, navvies) = (col(T_HANDS_LAND), col(T_HANDS_WORKS), col(T_CARTERS), col(T_NAVVIES));
    let all = land + works + carts + navvies;
    (all > 0.0).then(|| [land / all, works / all, carts / all])
}

/// One town's books for `year` (None: the last complete year). None when the
/// books are off, the year is not yet complete, or there is no such town.
pub fn town_books(st: &State, C: &Content, town: usize, year: Option<i64>) -> Option<TownBooks> {
    let b = &st.acct;
    let (T, G, NS, M, S) = b.dims;
    let k = match year {
        Some(y) => usize::try_from(y - b.start_year).ok()?,
        None => b.hist.n.checked_sub(1)?,
    };
    let rec = b.year(k)?;
    if town >= T || town >= st.town_name.len() {
        return None;
    }
    let f = |v: f32| v as f64;
    let goods = (0..G)
        .map(|g| {
            let r = &rec.goods[(town * G + g) * KG..(town * G + g + 1) * KG];
            let bought: f64 = [G_HH, G_LORDS, G_INPUTS, G_FUEL, G_LAND, G_BUILD, G_PROJ].iter().map(|&c| f(r[c])).sum();
            GoodBooks {
                good: g,
                name: C.good_name[g].clone(),
                made: f(r[G_MADE]),
                cleared: f(r[G_CLEARED]),
                households: f(r[G_HH]),
                landlords: f(r[G_LORDS]),
                works_inputs: f(r[G_INPUTS]),
                works_fuel: f(r[G_FUEL]),
                land: f(r[G_LAND]),
                building: f(r[G_BUILD]),
                projects: f(r[G_PROJ]),
                bought,
                sent: f(r[G_SENT]),
                received: f(r[G_RECV]),
                spoiled: f(r[G_SPOILED]),
                moved: f(r[G_MOVED]),
                oversold: f(r[G_OVERSOLD]),
                stock_open: f(r[G_OPEN]),
                stock: f(r[G_STOCK]),
                asked: f(r[G_ASKED]),
                unmet: (f(r[G_ASKED]) - bought).max(0.0),
                price: f(r[G_PRICE]),
                price_low: f(r[G_LOW]),
                price_high: f(r[G_HIGH]),
                anchor: (r[G_ANCHOR] > 0.0).then(|| f(r[G_ANCHOR])),
                unplaced: f(r[G_MADE]) + f(r[G_RECV]) + f(r[G_MOVED]) + f(r[G_OVERSOLD]) - bought - f(r[G_SENT]) - f(r[G_SPOILED]) - (f(r[G_STOCK]) - f(r[G_OPEN])),
            }
        })
        .collect();
    let land = (0..NS)
        .map(|s| {
            let r = &rec.land[(town * NS + s) * KL..(town * NS + s + 1) * KL];
            LandBooks {
                sector: s,
                name: C.sector_name[s].clone(),
                good: C.sector_good[s],
                out: f(r[L_OUT]),
                value: f(r[L_VALUE]),
                hands: f(r[L_HANDS]),
                wages: f(r[L_WAGES]),
                carting: f(r[L_CART]),
                inputs: f(r[L_INPUTS]),
                rent: f(r[L_RENT]),
            }
        })
        .collect();
    let methods = (0..M)
        .filter_map(|m| {
            let r = &rec.methods[(town * M + m) * KM..(town * M + m + 1) * KM];
            (r[M_WORKS] > 0.0).then(|| MethodBooks {
                method: m,
                name: C.method_name[m].clone(),
                good: C.method_out[m],
                out: f(r[M_OUT]),
                value: f(r[M_VALUE]),
                works: f(r[M_WORKS]),
                capacity: f(r[M_CAP]),
                hands: f(r[M_HANDS]),
                wages: f(r[M_WAGES]),
                inputs: f(r[M_INPUTS]),
                fuel: f(r[M_FUEL]),
                cart_in: f(r[M_CART_IN]),
                cart_out: f(r[M_CART_OUT]),
                rent: f(r[M_RENT]),
                profit: f(r[M_PROFIT]),
                dividends: f(r[M_DIV]),
                uses: rec
                    .uses
                    .iter()
                    .filter(|u| u.town as usize == town && u.method as usize == m)
                    .map(|u| WorksInput { good: u.good as usize, name: C.good_name[u.good as usize].clone(), used: f(u.used), burnt: f(u.burnt), cost: f(u.cost) })
                    .collect(),
            })
        })
        .collect();
    let flow = |fl: &Flow, other: u16| TownFlow { town: other as usize, good: fl.good as usize, qty: f(fl.qty), value: f(fl.value), carting: f(fl.carting) };
    let months = (k + 1 == b.hist.n && b.last_months.len() == 12 * T * G * KMO).then(|| {
        (0..12)
            .map(|mo| (0..G).map(|g| std::array::from_fn(|c| f(b.last_months[((mo * T + town) * G + g) * KMO + c]))).collect())
            .collect()
    });
    Some(TownBooks {
        year: b.start_year + k as i64,
        town,
        name: st.town_name[town].clone(),
        goods,
        land,
        methods,
        figures: TOWN_FIELDS.iter().enumerate().map(|(c, n)| (n.to_string(), f(rec.towns[town * KT + c]))).collect(),
        needs: (0..S)
            .map(|s| NeedBooks { need: s, name: C.service_name[s].clone(), households: f(rec.needs[(town * S + s) * 2]), landlords: f(rec.needs[(town * S + s) * 2 + 1]) })
            .collect(),
        sent: rec.trade.iter().filter(|fl| fl.from as usize == town).map(|fl| flow(fl, fl.to)).collect(),
        received: rec.trade.iter().filter(|fl| fl.to as usize == town).map(|fl| flow(fl, fl.from)).collect(),
        months,
    })
}

/// One works' books for one year.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct WorksYear {
    pub year: i64,
    pub town: usize,
    pub capacity: f64,
    pub out: f64,
    pub value: f64,
    pub revenue: f64,
    pub inputs: f64,
    pub fuel: f64,
    pub cart_in: f64,
    pub cart_out: f64,
    pub hands: f64,
    pub wages: f64,
    pub rent: f64,
    pub profit: f64,
    pub dividends: f64,
    pub invest: f64,
    pub util: f64,
    pub cash: f64,
    pub months: f64,
}

/// One works' books: every complete year of its life, and what it used in the last.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct WorksBooks {
    pub firm: usize,
    pub name: String,
    pub method: usize,
    pub years: Vec<WorksYear>,
    /// The last complete year's materials and fuel by good (empty if it did not work).
    pub inputs: Vec<WorksInput>,
}

/// What each works in the last complete year's books made of its good: (works, output). Empty with
/// the books, or the works' part of them, off.
pub fn works_made(st: &State) -> Vec<(usize, f64)> {
    let b = &st.acct;
    let Some(rec) = b.hist.n.checked_sub(1).filter(|_| b.on).and_then(|k| b.year(k)) else { return Vec::new() };
    rec.works_id.iter().zip(rec.works.chunks_exact(KW)).map(|(&f, r)| (f as usize, r[W_OUT] as f64)).collect()
}

/// One works' books: the last complete year's. None when the books are off or there is no such works;
/// with the works' part of them off (`accounts.works`), its years are empty.
pub fn works_books(st: &State, C: &Content, firm: usize) -> Option<WorksBooks> {
    let b = &st.acct;
    if !b.on || firm >= st.F_count {
        return None;
    }
    let f = |v: f32| v as f64;
    let mut years = Vec::new();
    let mut inputs = Vec::new();
    let h = &b.hist;
    for k in 0..h.n {
        // (only the works' rows: the year's large tables are not laid out for them)
        let (works_id, works) = (&h.works_id[h.works_off[k] as usize..h.works_off[k + 1] as usize], &h.works[h.works_off[k] as usize * KW..h.works_off[k + 1] as usize * KW]);
        let Ok(j) = works_id.binary_search(&(firm as u32)) else { continue };
        let r = &works[j * KW..(j + 1) * KW];
        years.push(WorksYear {
            year: b.start_year + k as i64,
            town: r[W_TOWN] as usize,
            capacity: f(r[W_CAP]),
            out: f(r[W_OUT]),
            value: f(r[W_VALUE]),
            revenue: f(r[W_REVENUE]),
            inputs: f(r[W_INPUTS]),
            fuel: f(r[W_FUEL]),
            cart_in: f(r[W_CART_IN]),
            cart_out: f(r[W_CART_OUT]),
            hands: f(r[W_HANDS]),
            wages: f(r[W_WAGES]),
            rent: f(r[W_RENT]),
            profit: f(r[W_PROFIT]),
            dividends: f(r[W_DIV]),
            invest: f(r[W_INVEST]),
            util: f(r[W_UTIL]),
            cash: f(r[W_CASH]),
            months: f(r[W_MONTHS]),
        });
        if k + 1 == b.hist.n {
            for &(g, r) in &b.last_works_in[j] {
                inputs.push(WorksInput { good: g, name: C.good_name[g].clone(), used: f(r[0]), burnt: f(r[1]), cost: f(r[2]) });
            }
        }
    }
    Some(WorksBooks { firm, name: st.f_name[firm].clone(), method: st.method(firm), years, inputs })
}

/// The island's account of the last complete year (None while the books are off or empty).
pub fn island_year(st: &State) -> Option<IslandYear> {
    st.acct.years.last().cloned()
}

/// How a month ended, as the books kept it: what the month's message
/// (`live::LiveMonth`) carries of the towns, in its layout and its
/// precision. `wage` by town slot (0 for a slot with no town), `price`
/// `[town * G + good]` for every slot.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MonthEnd {
    pub wage: Vec<f32>,
    pub price: Vec<f32>,
}

/// The months whose ends the books hold, as places in the run (0 for the first
/// January): the last complete year's twelve and the months of the year in
/// progress played so far. Empty with the books off. They hold them however
/// the game got there, so a game gone on with from a save has them as the game
/// that was played had them (`live::months_kept`).
pub fn month_ends(st: &State) -> std::ops::Range<usize> {
    let b = &st.acct;
    if !b.on {
        return 0..0;
    }
    let open = b.hist.n * 12;
    open.saturating_sub(12)..open + b.cur.month
}

/// How month `t` ended (None for a month the books do not hold: `month_ends`).
pub fn month_end(st: &State, t: usize) -> Option<MonthEnd> {
    if !month_ends(st).contains(&t) {
        return None;
    }
    let b = &st.acct;
    let (T, G, ..) = b.dims;
    let mo = t % 12;
    let price = |c: usize| (mo * T * G + c) * KMO;
    Some(if t >= b.hist.n * 12 {
        let a = &b.cur;
        MonthEnd {
            wage: a.wages[mo * T..(mo + 1) * T].iter().map(|&w| w as f32).collect(),
            price: (0..T * G).map(|c| a.months[price(c)] as f32).collect(),
        }
    } else {
        MonthEnd {
            wage: b.last_wages[mo * T..(mo + 1) * T].to_vec(),
            price: (0..T * G).map(|c| b.last_months[price(c)]).collect(),
        }
    })
}

// ---------------------------------------------------------------- the run file

/// A table for `run.bin`: name, shape, and its numbers as single floats or as integers.
pub enum Table {
    F32(String, Vec<usize>, Vec<f32>),
    I32(String, Vec<usize>, Vec<i32>),
}

/// The books' arrays for the run file (`record::pack`): empty unless the run
/// kept books. `lite` leaves the works out. The tables by town hold the towns
/// there are as the run ends, not every slot there is room for.
pub fn tables(st: &State, lite: bool) -> Vec<Table> {
    let b = &st.acct;
    let mut out = Vec::new();
    let h = &b.hist;
    if !b.on || h.n == 0 {
        return out;
    }
    let (T, G, NS, M, S) = b.dims;
    let n = h.n;
    let ints = |v: &[u32]| v.iter().map(|&x| x as i32).collect::<Vec<i32>>();
    // only the town slots in use go into the file: they are filled in order, and
    // the rest of the T_max would be nothing but zeros (a fifth of a game's whole file)
    let towns = st.town_name.len().min(T);
    let used = |table: &[f32], row: usize| table.chunks(T * row).flat_map(|year| &year[..towns * row]).copied().collect::<Vec<f32>>();
    out.push(Table::F32("acct_goods".into(), vec![n, towns, G, KG], h.goods.dense(towns * G)));
    out.push(Table::F32("acct_land".into(), vec![n, towns, NS, KL], used(&h.land, NS * KL)));
    out.push(Table::F32("acct_methods".into(), vec![n, towns, M, KM], h.methods.dense(towns * M)));
    out.push(Table::F32("acct_towns".into(), vec![n, towns, KT], used(&h.towns, KT)));
    out.push(Table::F32("acct_needs".into(), vec![n, towns, S, 2], used(&h.needs, S * 2)));
    // the flows of each year are rows off[year]..off[year + 1]
    out.push(Table::I32("acct_trade_off".into(), vec![n + 1], ints(&h.trade_off)));
    out.push(Table::I32("acct_trade_key".into(), vec![h.trade.len(), 3], h.trade.iter().flat_map(|f| [f.from as i32, f.to as i32, f.good as i32]).collect()));
    out.push(Table::F32("acct_trade_val".into(), vec![h.trade.len(), 3], h.trade.iter().flat_map(|f| [f.qty, f.value, f.carting]).collect()));
    out.push(Table::I32("acct_use_off".into(), vec![n + 1], ints(&h.use_off)));
    out.push(Table::I32("acct_use_key".into(), vec![h.uses.len(), 3], h.uses.iter().flat_map(|u| [u.town as i32, u.method as i32, u.good as i32]).collect()));
    out.push(Table::F32("acct_use_val".into(), vec![h.uses.len(), 3], h.uses.iter().flat_map(|u| [u.used, u.burnt, u.cost]).collect()));
    if !lite && !h.works_id.is_empty() {
        out.push(Table::I32("acct_works_off".into(), vec![n + 1], ints(&h.works_off)));
        out.push(Table::I32("acct_works_id".into(), vec![h.works_id.len()], ints(&h.works_id)));
        out.push(Table::F32("acct_works".into(), vec![h.works_id.len(), KW], h.works.clone()));
    }
    out
}

/// The books' part of the run file's header: the columns of every table and
/// the island's account of every year. None unless the run kept books.
pub fn header(st: &State) -> Option<Value> {
    let b = &st.acct;
    if !b.on || b.hist.n == 0 {
        return None;
    }
    Some(json!({
        "start_year": b.start_year,
        // the town slots the dense tables hold (`tables`)
        "towns": st.town_name.len().min(b.dims.0),
        "goods_fields": GOODS_FIELDS,
        "land_fields": LAND_FIELDS,
        "method_fields": METHOD_FIELDS,
        // (as a slice: an array of more than 32 has no serialised form)
        "town_fields": &TOWN_FIELDS[..],
        "need_fields": ["households", "landlords"],
        "trade_key": ["from", "to", "good"],
        "trade_val": ["qty", "value", "carting"],
        "use_key": ["town", "method", "good"],
        "use_val": ["used", "burnt", "cost"],
        "works_fields": WORKS_FIELDS,
        "island": serde_json::to_value(&b.years).expect("the island's account serialises"),
    }))
}

// kept in a saved game (state_file.rs)
crate::state_file::keep!(Books { on, start_year, dims, cur, stock, mk, ml, mgoods, digs, div, fund_open, m_rents, years, hist, last_months, last_works_in, last_wages, seconds });

// kept in a saved game (state_file.rs)
crate::state_file::keep!(Acc { goods, land, methods, towns, needs, trade, uses, keep_works, works, works_in, months, wages, month, rent_sector, fund_in, lords_in, lords_div, hh_in, fund_div, issue, state_pay, state_pensions, state_tax, rent_tax, relief, income_err });
