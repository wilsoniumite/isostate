//! The monthly economy: wages, production, consumption, markets, trade, money.
//!
//! Every payment is a transfer between two accounts (households, landlords,
//! merchants, firms, the land fund, rail projects), so total money only changes
//! through explicit issuance. `money_total` checks that invariant.
//!
//! The month (`step_month`, which is `month_ledger`) goes in these phases, in
//! this order:
//!
//! 1. The books open; the month's issue of money and the freight are reckoned.
//! 2. What households and landlords want to buy: each a line of the month's
//!    ledger of buyers (ledger.rs).
//! 3. The land's units and the works reckon what a unit of their work earns at
//!    last month's prices (the land's machines and machines for tasks among it).
//! 4. The labour market: the hands for hire, less those the carters, sinkers,
//!    navvies, menders, teachers and the university take; one wage a town that
//!    clears it; a town short of hands rationed. The land's output follows.
//! 5. Every other buyer's asks, a line each: the works' inputs and fuel; the
//!    land's machinery and rails, its chemicals and its machines for tasks; the
//!    lorries; (the harvest felt); the works' orders for capacity and for their
//!    machines' plant; railways and canals; the university's rooms.
//! 6. The market: all that was asked of each town, the share its stock can give
//!    (the day's trade first under "plant waits"), and each line's got.
//! 7. The works make what their scarcest input allows; what they used is their
//!    line's got, and all that every line got is what the market sold.
//! 8. Money: the works, the land, the households and landlords, the lorries and
//!    the rents pay; plant, capacity, the ways' materials and the rooms are
//!    handed over and paid for.
//! 9. The stocks: sales out, decay, the month's making in; the forests felled;
//!    the trade between towns.
//! 10. The books take the month; prices respond.
//! 11. Dividends, the common fund, the new money, the state's purse and the
//!     hauliers' till; the purses credited.
//! 12. The year's sums and the observers' figures; the machines standing and
//!     the machines for tasks moved at the month's end.
//!
//! Before the ledger (27 November 2026) `step_month` was 1,403 lines, and each
//! kind of buyer was written out by hand at each of steps 6 to 10; with it
//! `month_ledger` is 1,272 lines, and what the buyers share is in ledger.rs.

use isostate_globe::m;
use crate::content::Content;
use crate::engel;
use crate::harvest;
use crate::ledger::{Buyer, Fold, Ledger, Line, Trade};
use crate::mat::Mat;
use crate::params::{Params, RentRegime};
use crate::prices;
use crate::state::{MonthStats, State};
use crate::works;
use crate::util::{bincount, pairwise_sum, pairwise_sum_by, pow_ln};

pub fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + m::exp(-x.clamp(-50.0, 50.0)))
}

/// Logit mix of goods for each household service.
///
/// Returns share (T, G * S), the fraction of a service bought from each good
/// (`share[(t, g * S + s)]`), and unit (T, S), the average price of one unit of service.
pub fn service_mix(price: &Mat, props: &Mat, theta: f64) -> (Mat, Mat) {
    service_mix_widths(price, props, &vec![theta; props.cols])
}

/// `service_mix` with a width of the logit for each need (tree: household goods
/// are less alike than fuels are). With one width for all it is `service_mix`.
pub fn service_mix_widths(price: &Mat, props: &Mat, widths: &[f64]) -> (Mat, Mat) {
    let (T, G, S) = (price.rows, price.cols, props.cols);
    let mut share = Mat::zeros(T, G * S);
    let mut unit = Mat::zeros(T, S);
    let mut sv = vec![0.0; G];
    let mut z = vec![0.0; G];
    for t in 0..T {
        for s in 0..S {
            let theta = widths[s];
            // price per unit of service; goods without the property cannot supply it
            let mut smin = f64::INFINITY;
            for g in 0..G {
                let v = if props[(g, s)] > 0.0 { price[(t, g)] / props[(g, s)] } else { f64::INFINITY };
                sv[g] = if v.is_finite() { v } else { f64::INFINITY };
                smin = smin.min(sv[g]);
            }
            let mut zsum = 0.0;
            for g in 0..G {
                z[g] = if sv[g].is_finite() { m::exp(-(sv[g] / smin - 1.0) / theta) } else { 0.0 };
                zsum += z[g];
            }
            let mut u = 0.0;
            for g in 0..G {
                let sh = z[g] / zsum;
                share[(t, g * S + s)] = sh;
                u += sh * if sv[g].is_finite() { sv[g] } else { 0.0 };
            }
            unit[(t, s)] = u;
        }
    }
    (share, unit)
}

/// Logit mix of fuels for one buyer: writes the shares, returns the price of one unit of heat.
/// Up to eight fuels are worked on the stack, more on the heap, by the same sums.
pub fn heat_mix(fuel_price: &[f64], heatval: &[f64], theta: f64, share: &mut [f64]) -> f64 {
    let n = fuel_price.len();
    let (mut s_few, mut z_few) = ([0.0f64; 8], [0.0f64; 8]);
    let (mut s_many, mut z_many) = (Vec::new(), Vec::new());
    let (s, z): (&mut [f64], &mut [f64]) = if n <= 8 {
        (&mut s_few, &mut z_few)
    } else {
        s_many.resize(n, 0.0);
        z_many.resize(n, 0.0);
        (&mut s_many, &mut z_many)
    };
    let mut smin = f64::INFINITY;
    for k in 0..n {
        s[k] = fuel_price[k] / heatval[k];
        smin = smin.min(s[k]);
    }
    // a fuel with no price (infinitely dear) has no share, and is left out of the sum
    for k in 0..n {
        z[k] = if s[k].is_finite() { m::exp(-(s[k] / smin - 1.0) / theta) } else { 0.0 };
    }
    let zsum = pairwise_sum(&z[..n]);
    for k in 0..n {
        share[k] = z[k] / zsum;
    }
    pairwise_sum_by(n, |k| if share[k] > 0.0 { share[k] * s[k] } else { 0.0 })
}

/// A burner's mix of fuels: `heat_mix`'s, with each fuel counted by `had`, the
/// share of what its town asked of that fuel that the town has lately got
/// (`line::fuels_had`). Nobody fires a furnace on a fuel that is quoted and not
/// to be had (docs/rules/prices.md, "A burner burns what is to be had"). Where
/// nothing was to be had of any fuel the prices alone say. Writes the shares,
/// returns the price of one unit of heat at them.
pub fn heat_mix_had(fuel_price: &[f64], heatval: &[f64], theta: f64, had: &[f64], share: &mut [f64]) -> f64 {
    let unit = heat_mix(fuel_price, heatval, theta, share);
    let n = fuel_price.len();
    let sum = pairwise_sum_by(n, |k| share[k] * had[k]);
    if !(sum > 0.0) {
        return unit;
    }
    for k in 0..n {
        share[k] = share[k] * had[k] / sum;
    }
    pairwise_sum_by(n, |k| if share[k] > 0.0 { share[k] * fuel_price[k] / heatval[k] } else { 0.0 })
}

/// Linear expenditure system over services with a subsistence floor.
/// Returns quantities (T, S) and the cost of the subsistence bundle per head.
pub fn les(budget_pc: &[f64], unit: &Mat, gamma: &[f64], beta: &[f64]) -> (Mat, Vec<f64>) {
    let (T, S) = (unit.rows, unit.cols);
    let mut q = Mat::zeros(T, S);
    let mut sub = vec![0.0; T];
    for t in 0..T {
        sub[t] = pairwise_sum_by(S, |s| gamma[s] * unit[(t, s)]);
        let extra = (budget_pc[t] - sub[t]).max(0.0);
        let scale = if budget_pc[t] < sub[t] { budget_pc[t] / sub[t].max(1e-12) } else { 1.0 };
        for s in 0..S {
            q[(t, s)] = gamma[s] * scale + beta[s] * extra / unit[(t, s)].max(1e-12);
        }
    }
    (q, sub)
}

/// Goods (T, G) needed to deliver service quantities q (T, S) with the given mix.
pub fn goods_from_services(q: &Mat, share: &Mat, props: &Mat) -> Mat {
    let (T, S) = (q.rows, q.cols);
    let G = props.rows;
    let mut d = Mat::zeros(T, G);
    for t in 0..T {
        for g in 0..G {
            let mut acc = 0.0;
            for s in 0..S {
                let p = props[(g, s)];
                let inv_prop = if p > 0.0 { 1.0 / p } else { 0.0 };
                acc += q[(t, s)] * share[(t, g * S + s)] * inv_prop;
            }
            d[(t, g)] = acc;
        }
    }
    d
}

thread_local! {
    /// The powers of works' productivity in `firm_coefficients` (`util::Kept`).
    static PROD_POWER: std::cell::RefCell<crate::util::Kept> = std::cell::RefCell::new(crate::util::Kept::default());
}

/// Per-unit inputs (n, G), heat and labor; small firms and new methods are worse.
pub fn firm_coefficients(C: &Content, method: &[usize], K: &[f64], prod: &[f64]) -> (Mat, Vec<f64>, Vec<f64>) {
    let n = method.len();
    let G = C.G;
    let mut a = Mat::zeros(n, G);
    let mut h = vec![0.0; n];
    let mut l = vec![0.0; n];
    // care (docs/rules/care.md): a nurse's hours a patient are
    // the recipe's in a ward of four beds or of four hundred, and in a village or
    // the first city, so its hands a unit do not fall with its works' size or its
    // productivity (None, and every works as the port has it, without care)
    let care = crate::care::method(C);
    // each method's inputs, the goods its recipe takes some of: the rest of a works'
    // row is nought times its factor, which is nought, as `Mat::zeros` left it (at 300
    // goods a recipe takes a handful, and the row was written whole for every works
    // every month)
    let mut inputs: Vec<Option<Vec<usize>>> = vec![None; C.M];
    for i in 0..n {
        let m = method[i];
        let (f, hi, li) = unit_factors(C, care, m, K[i], prod[i]);
        if f.is_finite() {
            let ins = inputs[m].get_or_insert_with(|| (0..G).filter(|&g| C.m_in[(m, g)] != 0.0).collect());
            for &g in ins.iter() {
                a[(i, g)] = C.m_in[(m, g)] * f;
            }
        } else {
            // (never in a run: kept whole, so that a factor that is not a number
            // spreads as it always did)
            for g in 0..G {
                a[(i, g)] = C.m_in[(m, g)] * f;
            }
        }
        h[i] = hi;
        l[i] = li;
    }
    (a, h, l)
}

/// One row of `firm_coefficients`: what multiplies method m's recipe inputs,
/// and its heat and its labour a unit, for a works of capacity K and
/// productivity `prod`. `care` is `care::method(C)`.
pub fn unit_factors(C: &Content, care: Option<usize>, m: usize, K: f64, prod: f64) -> (f64, f64, f64) {
    let K0 = C.m_K0[m];
    let r = (K0 / K.max(1e-9)).sqrt().min(10.0);
    crate::caps!(SmallShop, m, 1.0, (K0 / K.max(1e-9)).sqrt(), r);
    // (a works' productivity moves once a year: its power is kept by value)
    let f = if C.m_fixed_inputs[m] {
        1.0
    } else {
        (1.0 + 0.1 * r) / PROD_POWER.with_borrow_mut(|kept| kept.by_value(prod, 0.35, || m::powf(prod, 0.35)))
    };
    // numpy turns `prod ** 0.5` into sqrt
    let h = C.m_heat[m] * (1.0 + 0.2 * r) / prod.sqrt();
    let l = if care == Some(m) { C.m_labor[m] } else { C.m_labor[m] * (1.0 + 0.8 * r) / prod };
    (f, h, l)
}

/// Productivity multiplier and per-unit machine inputs for one land sector in one town.
///
/// Tools make every land worker better (households' implements), and the
/// land's machines and improvements of the ground lift the rest, each from its
/// line in the content (`machines::Improvement`): steam pumps and iron
/// wagonways in the mines, farm machinery late. Machine inputs are bought per
/// unit of output. Improved husbandry lifts nothing here: the rotation did not
/// raise the corn an arable acre gave, and no source gives permanent grass a
/// lift from it (docs/designs/husbandry.md, "The lift on the farm"); its gain
/// was fodder and the stock it fed, which waits for a farm that grows fodder.
///
/// Returns the multiplier and the bill: the machines' goods per unit
/// (`Content::land_goods`, machinery and rails in the game) and their cost.
pub fn sector_tfp(st: &State, C: &Content, P: &Params, sec: usize, town: usize, price: &Mat) -> (f64, crate::machines::Bill) {
    let mult = st.tools_mult[town];
    // machines (docs/rules/machines.md): bought where they pay, and better with the steel poured
    crate::machines::sector_tfp(st, C, P, sec, town, price, mult)
}

/// What a run of land sector `sec` fetches in `town` at these prices: its
/// revenue (`content::revenue`) at the town's price, the sum over its outputs
/// of each yield times the good's price. Every machine and improvement on the
/// land reads its gain through it (`machines::uses`). With one output it is
/// that good's price in the town, to the digit.
pub fn sector_revenue(C: &Content, sec: usize, town: usize, price: &Mat) -> f64 {
    crate::content::revenue(&C.sector_outputs[sec], |g| price[(town, g)])
}

/// Land rent goes to the landlords of a town, or to the common fund, or a part
/// to each (`Params::rent_part`, docs/rules/laws.md): the fund pays its part out
/// by head. The two ends are the landlords and the commons, to the bit. The
/// purse notes each town's rent, for the rate on rent and the poor rate it takes
/// after the month (`purse::rents`).
pub fn pay_rent(st: &mut State, P: &Params, amount: &[f64]) {
    let total = pairwise_sum(amount);
    let part = P.rent_part();
    if part >= 1.0 {
        st.fund_cash += total;
    } else if part <= 0.0 {
        for (li, a) in st.lord_income.iter_mut().zip(amount) {
            *li += a;
        }
    } else {
        // the fund's part of each town's rent, and the owners' the rest
        let mut fund = 0.0;
        for (li, a) in st.lord_income.iter_mut().zip(amount) {
            let by_head = part * a;
            fund += by_head;
            *li += a - by_head;
        }
        st.fund_cash += fund;
    }
    st.m_rent += total;
    // state (docs/rules/state.md, "The rate on rent"; docs/rules/relief.md): each
    // town's rent of the month, which the rate on rent and the poor rate are taken of
    crate::purse::note_rent(st, P, amount);
}

/// Midpoints this close to the root of excess demand are evaluated, not predicted.
/// The usual final bisection interval is about 1.3e-12 wide.
pub const ROOT_MARGIN: f64 = 1e-11;

/// Python's labour-market bisection for one town: 40 halvings of [lo, hi] in log
/// wage, moving up whenever demand at the midpoint exceeds supply; the result is
/// the midpoint of the last interval.
///
/// Each halving needs only the sign of excess demand at its midpoint, and excess
/// demand falls as the wage rises. Predict the sign at midpoints far from
/// Newton's estimate of the root. Check the final bracket in case a change
/// of slope at an order cap made the last Newton step misleadingly small.
/// With `root` None every midpoint is evaluated.
pub fn bisect_log_wage(mut lo: f64, mut hi: f64, too_much: &dyn Fn(f64) -> bool, root: Option<f64>) -> f64 {
    let start = (lo, hi);
    for _ in 0..40 {
        let mid = 0.5 * (lo + hi);
        let up = match root {
            Some(r) if mid < r - ROOT_MARGIN => true,
            Some(r) if mid > r + ROOT_MARGIN => false,
            _ => too_much(mid),
        };
        if up {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    // Every earlier lower endpoint was below lo and every earlier upper
    // endpoint above hi. Their signs follow from these two. Usually both
    // were evaluated inside the margin already. An infinite estimate
    // comes from an actual comparison at the end of the original interval.
    if let Some(r) = root.filter(|r| r.is_finite()) {
        if (lo < r - ROOT_MARGIN && !too_much(lo)) || (hi > r + ROOT_MARGIN && too_much(hi)) {
            return bisect_log_wage(start.0, start.1, too_much, None);
        }
    }
    0.5 * (lo + hi)
}

/// Where excess demand changes sign in (lo, hi): -inf if it never exceeds supply
/// above lo, +inf if it still does at hi, otherwise the root found by Newton steps
/// on `f` (excess demand and its slope), kept inside the bracket by bisection.
/// None if the steps do not settle (the bisection then evaluates every midpoint).
pub fn excess_demand_root(lo: f64, hi: f64, too_much: &dyn Fn(f64) -> bool, f: impl Fn(f64) -> (f64, f64)) -> Option<f64> {
    if !too_much(lo) {
        return Some(f64::NEG_INFINITY);
    }
    if too_much(hi) {
        return Some(f64::INFINITY);
    }
    let (mut a, mut b) = (lo, hi);
    let mut x = 0.5 * (lo + hi);
    for _step in 0..100 {
        crate::caps!(WageRoot, 0, 1.0, if _step == 99 { 2.0 } else { 1.0 }, 1.0);
        let (fx, dfx) = f(x);
        if !fx.is_finite() || !dfx.is_finite() {
            return None;
        }
        if fx > 0.0 {
            a = x;
        } else {
            b = x;
        }
        let mut xn = x - fx / dfx;
        if !(dfx < 0.0 && xn > a && xn < b) {
            xn = 0.5 * (a + b);
        }
        if (xn - x).abs() <= 1e-15 * (1.0 + x.abs()) || b - a <= 1e-15 * (1.0 + a.abs()) {
            return Some(xn);
        }
        x = xn;
    }
    None
}

pub fn money_total(st: &State) -> f64 {
    let firm_cash: Vec<f64> =
        (0..st.f_cash.len()).filter(|&f| st.f_alive[f] || st.f_cash[f] != 0.0).map(|f| st.f_cash[f]).collect();
    let mut projects = 0.0;
    for pr in &st.projects {
        projects += pr.cash;
    }
    let total = pairwise_sum(&st.hh_cash)
        + pairwise_sum(&st.lord_cash)
        + pairwise_sum(&st.merch_cash)
        + pairwise_sum(&firm_cash)
        + st.fund_cash
        + projects
        + pairwise_sum(&st.hh_income)
        + pairwise_sum(&st.lord_income);
    // state (docs/rules/state.md): the treasury, nothing while the purse is off
    let total = if st.purse.treasury != 0.0 { total + st.purse.treasury } else { total };
    // the lorry (docs/rules/tasks.md, "The lorry"): the hauliers' tills
    if st.tasks.cart_till.is_empty() { total } else { total + pairwise_sum(&st.tasks.cart_till) }
}

/// Rents paid cell by cell (by firms, or by land units), to each town's
/// landlords as `pay_rent` does.
fn pay_cell_rents(st: &mut State, P: &Params, town: &[usize], rent: &[f64], T: usize) {
    pay_rent(st, P, &bincount(town, rent, T));
}

/// One month of the economy: demand, the labour market, requests to each town's
/// market, production, money, stocks, trade, prices, dividends and the issue of
/// money, then the month's bookkeeping.
///
/// The order of what follows is part of the result, and nothing but the order
/// says so. A read moved across a write below makes a different island without
/// failing any rule's own test; the game's golden test (`tests/golden_game.rs`)
/// is what sees it, and the port's (`tests/golden.rs`) only where the port is
/// touched.
///
/// Last month's numbers. These are read before this month writes them, and are
/// meant to be last month's:
/// - `st.wage`, until it is replaced near the end. The labour market's bracket
///   for each town's wage is half to twice it (kept within 0.02 and 500, which `longrun` moves with its anchor), and
///   the carters, the navvies and the menders are last month's money divided
///   by it, each only where it is above nothing (`carting::take_carters`,
///   `canals::take_navvies`, `crossings::take_menders`).
/// - `st.fill`, until it is replaced beside the wage. The lift of the land's
///   output (`sector_tfp`) is the machines standing, `st.machine_stock`, which
///   `machines::end_month` moved at the end of last month on that month's
///   fill. The lift also reads `st.tools_mult`, written in the bookkeeping at the month's end.
/// - `st.hh_income_prev` and `st.lord_income_prev`, which set this month's
///   budgets and are written only once this month's incomes are paid.
/// - `st.f_fill` (`phi_prev`), each works' smoothed fill, read before execution
///   writes this month's into it.
/// - `st.ex_Lprev` and `st.f_labor`, the hands each of the land's units and each
///   works had last month, from which this month's demand for hands moves only
///   part of the way (`labor_adjust_ex`, `labor_adjust_firm`).
/// - `st.pexp`, the prices expected, at which the land's units reckon what their
///   crop and their machines are worth; it follows this month's prices only in
///   "prices respond".
/// - `st.cart_bill`, read and emptied by `take_carters` at the start of the
///   labour market and filled again after it by the works', the land's and the
///   trade's carting; and each project's `navvy_pay`, set when the project pays
///   this month and read by the navvies and menders next month.
///
/// The labour market. The four takers of hands come in this order before the
/// wage is sought: carters, sinkers (`mines::take_crews`), navvies, menders.
/// The order is part of the result, since each of the last three caps itself
/// on the hands the ones before it left. The merchants' take
/// (`prices::merchants_take`) is fixed before the wage is sought and does not
/// depend on it. Once the wage is found, and before the hands are counted at
/// it, a town short of hands even at the top of its bracket is held there
/// (`hands::short_towns`, reading the bracket and the supply the four takers
/// left); after the hands are counted its employers are cut to the hands it has
/// (`hands::ration`), and only then is `st.ex_Lprev` written.
///
/// Within the month:
/// - Prices are read all month and move only in "prices respond", after trade
///   and after the books have taken the month: everything bought is paid at the
///   prices the month began with, and `st.pexp` follows the new price.
/// - The fill is the stock at the start of the month against all that was
///   asked of it, so `st.requests` is copied only once every request is in
///   (households, landlords, works, the land's machines and rails, orders for
///   capacity, projects). Production joins the stocks after the sales leave
///   and decay is taken, and trade moves the stocks after that.
/// - The harvest is half foreseen before the hands are hired
///   (`harvest::foreseen`) and felt after the machines and rails are asked for
///   on an average year's yield (`harvest::brought_in`); from there on `Y` is
///   the crop brought in.
/// - The sinkers are paid before the royalty is worked out (`mines::pay_crews`)
///   and counted as hands after `st.ex_labor` is written (`mines::add_crews`).
/// - The issue of new money is a share of `money_total` counted after the
///   works', the merchants' and the common fund's dividends have left their
///   purses and before the households' income is credited (see the money check
///   in `sim::run_month`).
/// - A works' dividend is reckoned after the month's deliveries of plant and
///   after prices move, so what it keeps back for its order
///   (`works::kept_for_order`) is what is still to come, at the new prices.
/// - `machines::end_month`
///   comes last because it reads this month's `st.fill` and `st.pexp`.
/// - The books only watch. `accounts::open_month` opens them before anything
///   moves, and every other call into `accounts` comes before what it reads is
///   changed: the trade inside the trade, the month before prices move, the
///   dividends before the owners' part is taken out of the list, the incomes
///   before the purses are credited.
///
/// Chance. The month draws no random number and is handed no stream. What
/// chance it feels was drawn in the year (`sim::yearly`), from the streams of
/// `rng.rs`: the harvest's weather is drawn by `harvest::yearly` from its own
/// stream and read here from `st.harvest_mult`. A rule that wants chance in
/// the month draws it there and keeps it in the state, as the harvest does; a
/// draw made here, or moved within the year, would change every draw after it
/// on that stream.
pub fn step_month(st: &mut State, C: &Content, P: &Params) {
    month_ledger(st, C, P);
}

/// One row per works with an order, but only a column for a good still
/// owed to some works. Keep both in their original order. Look at what
/// remains, even a trace of a missing part, before applying the pace.
fn capacity_orders(st: &State, C: &Content, P: &Params) -> Line {
    let who: Vec<usize> = (0..st.F_count).filter(|&i| st.f_alive[i] && st.f_order_K[i] > 0.0).collect();
    let town = who.iter().map(|&i| st.f_town[i]).collect();
    let mut due = vec![false; C.G];
    for &i in &who {
        for (used, &x) in due.iter_mut().zip(st.f_order.row(i)) {
            *used |= x != 0.0;
        }
    }
    let goods: Vec<usize> = (0..C.G).filter(|&g| due[g]).collect();
    let mut ask = Mat::zeros(who.len(), goods.len());
    // pace (docs/rules/pace.md): a quarter of what is to come, or a builder's year's part of it
    let share = crate::pace::share(st, P);
    for (r, &i) in who.iter().enumerate() {
        let order = st.f_order.row(i);
        let m = st.method(i);
        if crate::works::minimum(C, P, m) > 0.0 && st.f_K[i] == 0.0 {
            let bill = C.m_cap.row(m);
            for (x, &g) in ask.row_mut(r).iter_mut().zip(&goods) {
                *x = crate::works::first_instalment(st.f_order_K[i], share, bill[g], order[g]);
            }
            continue;
        }
        for (x, &g) in ask.row_mut(r).iter_mut().zip(&goods) {
            *x = order[g] * share;
        }
    }
    Line::of_goods(goods, town, who, Fold::ByTown, ask)
}

/// One active town's wage search in a diagnostic build. Read the
/// inputs actually used, before and after the shortcut and rationing.
#[cfg(feature = "wage-trace")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WageTrace {
    pub town: usize,
    pub fields: [u64; 12],
    pub land: [u64; 7],
}

#[cfg(feature = "wage-trace")]
impl WageTrace {
    pub const NAMES: [&'static str; 12] = [
        "supply", "lower", "upper", "land coefficients", "land carried", "land capped",
        "works", "midpoint demand", "root", "log wage", "before shortage", "after shortage",
    ];
    pub const LAND: [&'static str; 7] = [
        "plot inputs", "plot coefficients", "wage powers", "base hires",
        "task costs", "task hires", "rationed hires",
    ];

    fn fingerprint(xs: impl IntoIterator<Item = f64>) -> u64 {
        xs.into_iter().fold(0xcbf2_9ce4_8422_2325, |h, x| (h ^ x.to_bits()).wrapping_mul(0x0000_0100_0000_01b3))
    }
}

/// The works' delivered prices of the month (`month_ledger`'s `pin`): each
/// works' price for a good at its own cell, the town's price and the carriage
/// from where the good is made (`State::delta`), and never under a quarter of
/// the town's. Kept for each works' own goods alone (`goods_of`: those its
/// coefficients take some of, its machines' run goods and the fuels), which are
/// the only ones anything reads; any other good is priced when asked, from the
/// month's prices as they stood, so that every price is the one a row of every
/// good gave to the bit. (Until 20 December 2026 a row of all 300 goods was
/// priced for every works every month: speed-2x.)
pub struct Pin<'a> {
    goods: &'a [Vec<usize>],
    /// Where each works' prices begin in `at`, and the prices, in the order of its goods.
    first: Vec<usize>,
    at: Vec<f64>,
    price: Mat,
    ft: &'a [usize],
    fc: &'a [usize],
}

impl<'a> Pin<'a> {
    fn new(goods: &'a [Vec<usize>], p: &Mat, delta: &Mat, ft: &'a [usize], fc: &'a [usize]) -> Pin<'a> {
        let mut first = Vec::with_capacity(goods.len() + 1);
        let mut at = Vec::new();
        for (i, gs) in goods.iter().enumerate() {
            first.push(at.len());
            at.extend(gs.iter().map(|&g| Pin::one(p, delta, ft[i], fc[i], g)));
            #[cfg(feature = "caps-count")]
            for &g in gs {
                crate::caps!(PinFloor, g, 1.0, p[(ft[i], g)] + delta[(g, fc[i])], Pin::one(p, delta, ft[i], fc[i], g));
            }
        }
        first.push(at.len());
        Pin { goods, first, at, price: p.clone(), ft, fc }
    }

    fn one(price: &Mat, delta: &Mat, t: usize, c: usize, g: usize) -> f64 {
        (price[(t, g)] + delta[(g, c)]).max(0.25 * price[(t, g)])
    }

    /// Works `i`'s delivered prices of its own goods, in their order.
    pub fn row(&self, i: usize) -> &[f64] {
        &self.at[self.first[i]..self.first[i + 1]]
    }

    /// Works `i`'s delivered price of good `g`; `delta` is the year's delivered
    /// prices (`State::delta`), which no month changes.
    pub fn at(&self, i: usize, g: usize, delta: &Mat) -> f64 {
        match self.goods[i].binary_search(&g) {
            Ok(k) => self.at[self.first[i] + k],
            Err(_) => Pin::one(&self.price, delta, self.ft[i], self.fc[i], g),
        }
    }
}

/// `step_month`, giving back the month's ledger of buyers (ledger.rs): what
/// each line asked and got, and what each market was asked and sold. For a
/// test that the ledger agrees with the books (`tests/ledger.rs`).
pub fn month_ledger(st: &mut State, C: &Content, P: &Params) -> Ledger {
    crate::market_news::exchange(st, C, &P.market_news);
    // the turn timed (`turn_times`, off unless asked): each section of the month on its own
    use crate::turn_times::{lap, Step};
    let mut laps = crate::turn_times::laps();
    let T = st.T_max;
    let G = C.G;
    // the goods the land's machines buy, a column each (machinery and rails)
    let land_goods = C.land_goods.clone();
    let NL = land_goods.len();
    let fuels = C.fuel_goods.clone();
    let NF = fuels.len();
    let heat_f: Vec<f64> = fuels.iter().map(|&g| C.heat[g]).collect();
    st.m_rent = 0.0;
    // accounts (docs/rules/accounts.md): the books open on the month's stocks
    crate::accounts::open_month(st);
    // money (docs/rules/money.md): the month's issue is reckoned on the money
    // there is now, before any of it is between purses
    let money_base = crate::money::month_base(st);
    // prices (docs/rules/prices.md, "No price without a maker"): which goods have a
    // price where this month, and those that have one for the first time open at
    // what their maker would ask
    let was = std::mem::take(&mut st.priced);
    st.priced = prices::priced(st, C);
    prices::open_new(st, C, P, &was);
    prices::hold_unpriced(st, C, P);
    // longrun (docs/rules/longrun.md): the freight, and below the bounds on the
    // wage and on prices, ride on the year's anchor (the constants while it is
    // off); the freight is read where it is used, as `carriage::freight_at`,
    // which is the town's own under carriage in hands (docs/rules/carting.md)

    // ---------------- households: each group's budget (wants.rs, the one rule)
    // The groups choose with the market itself, below ("the town's market,
    // cleared with its households"); here is what each holds to spend.
    // (a good with no price in the town is no choice of theirs)
    let offered = prices::offered(st);
    let servers = C.household_servers(&st.tech_year).into_owned();
    let needs = crate::wants::needs(C, P);
    let shops: Vec<crate::wants::Shop> = (0..T).map(|t| crate::wants::Shop::at(offered.row(t), &servers, &needs)).collect();
    // the cost of each need's floor the cheapest way (none where nothing serves it)
    let least = crate::wants::least_costs(&shops, C.S);
    let mut urban_pay = vec![0.0; T];
    let mut pc = vec![0.0; T];
    let budgets: Vec<f64> = (0..T)
        .map(|t| {
            let hh_cash = st.hh_cash[t].max(0.0);
            hh_cash.min(P.cons_income * st.hh_income_prev[t].max(0.0) + P.cons_wealth * hh_cash)
        })
        .collect();
    // the groups' heads: the owners of land and shares among the town's people,
    // and the hands the rest
    let lord_pop: Vec<f64> = st.pop.iter().map(|&p| P.lord_share * p).collect();
    let hand_pop: Vec<f64> = (0..T).map(|t| st.pop[t] - lord_pop[t]).collect();
    // ground (docs/rules/ground.md): from 1901, house rent that clears the room there is
    let cleared = crate::ground::month(st, C, P, &budgets, &least);
    for t in 0..T {
        let budget = budgets[t];
        urban_pay[t] = match &cleared {
            Some(pay) => pay[t],
            None => st.urban_rent[t].min(0.5 * budget),
        };
        let goods_budget = budget - urban_pay[t];
        pc[t] = if hand_pop[t] > 0.0 { goods_budget / hand_pop[t].max(1.0) } else { 0.0 };
    }
    let mut lord_budget = vec![0.0; T];
    for t in 0..T {
        let lord_cash = st.lord_cash[t].max(0.0);
        lord_budget[t] = lord_cash.min(P.lord_cons_income * st.lord_income_prev[t].max(0.0) + P.lord_cons_wealth * lord_cash);
    }
    // care (docs/rules/care.md): each town's weights give care room by its want,
    // once the town knows of care (None, and the content's weights, before)
    let weights = crate::care::town_rich(st, C, P, &C.weights);
    // the month's line (docs/rules/prices.md): every made good's price is the cost
    // of the last way needed, found from what is before anybody buys, with the
    // households as they will meet the market below
    let food_held: Vec<crate::wants::ByGroup> =
        (0..T).map(|t| [st.engel.meals.held(C, t, crate::wants::HANDS, hand_pop[t]), st.engel.meals.held(C, t, crate::wants::OWNERS, lord_pop[t])]).collect();
    {
        let towns: Vec<crate::line::Town> = (0..T)
            .map(|t| {
                let mut held = [vec![0.0; C.S], vec![0.0; C.S]];
                held[0][0] = food_held[t][0];
                held[1][0] = food_held[t][1];
                crate::line::Town {
                    heads: [hand_pop[t], lord_pop[t]],
                    money: [(budgets[t] - urban_pay[t]).max(0.0), lord_budget[t]],
                    held,
                    weights: match &weights {
                        Some(rows) => rows.row(t).to_vec(),
                        None => C.weights.clone(),
                    },
                }
            })
            .collect();
        let hh = crate::line::Households { towns, needs: needs.clone(), servers: servers.clone() };
        crate::turn_times::time(Step::MonthLine, || crate::line::month(st, C, P, hh));
    }
    // the households' shops at the line's prices
    let offered = prices::offered(st);
    let shops: Vec<crate::wants::Shop> = (0..T).map(|t| crate::wants::Shop::at(offered.row(t), &servers, &needs)).collect();
    let least = crate::wants::least_costs(&shops, C.S);
    // what the month's households pay: the town's price, but where the shelf of a
    // good the land grows is short, the price at which they take only what it
    // holds (docs/rules/prices.md, "What the land grows", item 5). It is theirs
    // alone: the works, the land, a load between towns and the books read the
    // town's price, which is a cost. What they pay over it stays with the
    // merchants who held the shelf.
    let kitchen = crate::line::kitchen(st, &offered);
    // the cost of the bare living a head, the cheapest way
    let subcost: Vec<f64> = (0..T).map(|t| pairwise_sum_by(C.S, |s| C.subsistence[s] * least[(t, s)])).collect();
    // the ledger (ledger.rs): every buyer's asks of the month, a line each; the
    // households' and the owners' are asked with the market, below
    let mut ledger = Ledger::new(T, G);
    let towns: Vec<usize> = (0..T).collect();

    lap(&mut laps, Step::MonthHouseholds);
    // ---------------- land-based production: cell enterprises hire at the town wage
    let ex = st.ex_cell.clone();
    let sec = st.ex_sector.clone();
    let et = st.ex_town.clone();
    let NE = ex.len();
    let NS = C.NS;
    let pe = st.pexp.clone();
    // sector_tfp depends only on (sector, town): evaluate it once per pair
    let mut tfp = vec![(0.0, crate::machines::Bill::default()); T * NS];
    let mut tfp_done = vec![false; T * NS];
    // machines (docs/rules/machines.md, "Nitrogen and breeding"): what the land
    // buys a unit beside machinery and rails, by town and sector; empty without
    // the content after 1900
    let mut more_unit: Vec<Vec<(usize, f64)>> = vec![Vec::new(); T * NS];
    let mut g_s = vec![0usize; NE];
    let mut alpha = vec![0.0; NE];
    let mut f = vec![0.0; NE];
    let mut A = vec![0.0; NE];
    let mut bill_unit = Mat::zeros(NE, NL);
    let mut Cc = vec![0.0; NE];
    // joint (docs/rules/joint.md): the merchants' take of each good made
    // together, and each unit's carriage of what they take (`ex_tau` itself
    // while the rule does not act)
    crate::joint::land_takes(st, P);
    let ex_tau = crate::joint::land_tau(st, C, P, &ex, &sec).unwrap_or_else(|| st.ex_tau.clone());
    for u in 0..NE {
        let (s, t) = (sec[u], et[u]);
        g_s[u] = C.sector_good[s];
        alpha[u] = C.sector_alpha[s];
        f[u] = if s == st.forestry_sector { st.cover[ex[u]] } else { st.ex_field[u] };
        if !tfp_done[t * NS + s] {
            tfp[t * NS + s] = sector_tfp(st, C, P, s, t, &pe);
            tfp_done[t * NS + s] = true;
            more_unit[t * NS + s] = crate::machines::bought_more(st, C, P, s, t, &pe);
        }
        let (mult, bill) = &tfp[t * NS + s];
        let (mult, in_unit) = (*mult, bill.cost);
        for c in 0..NL {
            bill_unit[(u, c)] = bill.units[c];
        }
        A[u] = C.sector_A[s] * mult;
        // a run's revenue at the town's price less the merchant's spread, which the
        // merchants keep of what they pay the land (below), less its carriage to market
        // (`ex_tau`); under joint, of what the merchants take. (Until 21 December 2026
        // the hands were hired at the whole price, so a sector whose land's share is
        // under the spread paid its hands more than its make fetched and its rent was
        // always below nothing: docs/designs/coal.md.)
        let npr = (1.0 - P.merchant_spread) * crate::joint::sector_revenue(st, C, s, t, &pe) - ex_tau[u] - in_unit;
        Cc[u] = if npr > 0.0 && f[u] > 0.0 { (1.0 - alpha[u]) * A[u] * f[u] * npr } else { 0.0 };
    }
    // harvest: what can be seen of the year's weather when the hands are hired
    // (half of it in the game, nothing at `harvest.foreseen` 0)
    harvest::foreseen(st, P, &mut Cc);
    let lam = st.ex_lam.clone();
    // tasks (docs/rules/tasks.md, "On the land"):
    // where machines hold part of a land sector's work, its units pay their
    // share for work to a mixture of hands and machine units, at the cost of
    // an hour's work `cL` in place of the wage. None, and the month as it
    // was, while no machine acts
    let lt = crate::tasks::land_month(st, C, P, &pe, &ex, &sec, &et);
    // the far cost (docs/rules/far-cost.md): a hand on a square far from its town
    // does 1/(1 + c) of a hand's work. Each unit's hands wanted at a wage are
    // multiplied by `far.hands[u]` and its work is its hands over `far.far[u]`
    // (None, and the month as it was, while the rule is off)
    let far = crate::far::hiring(st, P, &ex, &et, &sec, &alpha, lt.as_ref(), NS);
    let far_of = |u: usize| far.as_ref().map_or(1.0, |h| h.far[u]);
    let hands_of = |u: usize| far.as_ref().map_or(1.0, |h| h.hands[u]);
    // mines (docs/rules/mines.md, "How it works", G): a working
    // raises only the share s of its make at full time that the merchants will
    // take, and wants the hands for that: s^(1/(1 - alpha)) of them, which is
    // its Cc times s^(alpha/(1 - alpha))
    let make: Vec<f64> = (0..NE)
        .map(|u| {
            let (t, w) = (et[u], st.wage[et[u]]);
            if crate::mines::row(st, sec[u]).is_none() || !(Cc[u] > 0.0 && lam[u] > 0.0 && w > 0.0) {
                return 0.0;
            }
            let work = match &lt {
                Some(l) => lam[u] * m::powf(Cc[u] / l.mix_of(t, sec[u], NS).map_or(w, |m| m.cost_of_work(w)), 1.0 / alpha[u]) * hands_of(u) / far_of(u),
                None => lam[u] * m::powf(Cc[u] / w, 1.0 / alpha[u]) * hands_of(u) / far_of(u),
            };
            A[u] * f[u] * lam[u] * m::powf(work / lam[u], 1.0 - alpha[u])
        })
        .collect();
    if let Some(share) = crate::mines::merchants_take(st, C, P, &et, &sec, &make) {
        for u in 0..NE {
            if share[u] < 1.0 {
                Cc[u] *= m::powf(share[u], alpha[u] / (1.0 - alpha[u]));
            }
        }
    }

    lap(&mut laps, Step::MonthLand);
    // ---------------- firms: unit economics at their own location
    let fi: Vec<usize> = (0..st.F_count).filter(|&i| st.f_alive[i] && st.f_K[i] > 1e-9).collect();
    let NFI = fi.len();
    let ft: Vec<usize> = fi.iter().map(|&i| st.f_town[i]).collect();
    let fm: Vec<usize> = fi.iter().map(|&i| st.method(i)).collect();
    let fc: Vec<usize> = fi.iter().map(|&i| st.f_cell[i]).collect();
    let K: Vec<f64> = fi.iter().map(|&i| st.f_K[i]).collect();
    let fprod: Vec<f64> = fi.iter().map(|&i| st.f_prod[i]).collect();
    // works (L): a counted works' running costs are its shops', each of its size
    let shop_K: Vec<f64> = fi.iter().map(|&i| st.shop_K(i)).collect();
    let (mut a, h, mut l) = firm_coefficients(C, &fm, &shop_K, &fprod);
    works::walk_to_work(st, P, &fc, &mut l); // works: hands walk out from the town
    // tasks (docs/rules/tasks.md): where a works' machines hold part of a class,
    // fewer hands a unit, the machines' run goods among its inputs, and its
    // order for their plant (nothing while no works holds any); and what its
    // machines ask of the month, for the soft run below (empty while none do)
    let running = crate::tasks::works_month(st, C, P, &fi, &K, &mut a, &mut l);
    // each works' goods, in order: those its coefficients take some of (its recipe's,
    // and its machines' run goods), and the fuels. Every other good's term in the
    // works' sums below is nought, which leaves a sum taken in order as it was
    // (`util::sum_in_order`), and every other good's entry in its rows is nought, as
    // `Mat::zeros` leaves it: at 300 goods a works takes a handful, and its sums and
    // rows were each read across all 300, several times a month
    let goods_of: Vec<Vec<usize>> = (0..NFI)
        .map(|i| {
            let row = a.row(i);
            let mut v: Vec<usize> = (0..G).filter(|&g| row[g] != 0.0).collect();
            v.extend(fuels.iter().copied());
            if let Some(r) = running.get(i) {
                v.extend(r.run.iter().map(|&(g, _)| g));
            }
            v.sort_unstable();
            v.dedup();
            v
        })
        .collect();
    let sum_of = |i: usize, f: &dyn Fn(usize) -> f64| -> f64 {
        let mut s = 0.0;
        for &g in &goods_of[i] {
            s += f(g);
        }
        s
    };
    // the named output, for the probe's split of the merchants' month by good
    let out: Vec<usize> = fm.iter().map(|&m| C.method_out[m]).collect();
    let p = &st.price;
    // the delivered prices are read by cell, a good at a time: `delta` is (G, N), and
    // read a works at a time every good was a cell of memory of its own, 300 of them for
    // each of thousands of works every month at 300 goods
    let pin = Pin::new(&goods_of, p, &st.delta, &ft, &fc);
    // a works' sum over its own goods of a term in the good and its delivered price,
    // taken in order as `sum_of` takes it
    let sum_priced = |i: usize, f: &dyn Fn(usize, f64) -> f64| -> f64 {
        let mut s = 0.0;
        for (&g, &pg) in goods_of[i].iter().zip(pin.row(i)) {
            s += f(g, pg);
        }
        s
    };
    let mut hshare = Mat::zeros(NFI, NF);
    let mut hunit = vec![0.0; NFI];
    let mut fuel_price = vec![0.0; NF];
    // (each fuel counted by what the town has lately got of it: `heat_mix_had`)
    let fuels_had: Vec<Vec<f64>> = (0..T).map(|t| crate::line::fuels_had(st, C, t)).collect();
    for i in 0..NFI {
        for (k, &g) in fuels.iter().enumerate() {
            // (a fuel with no price in the town is none of the works')
            fuel_price[k] = if prices::has_price(st, ft[i], g) { pin.at(i, g, &st.delta) } else { f64::INFINITY };
        }
        hunit[i] = heat_mix_had(&fuel_price, &heat_f, P.heat_theta, &fuels_had[ft[i]], hshare.row_mut(i));
    }
    // a run's revenue at the works: each output's price less its carriage to market
    let mut pout: Vec<f64> = (0..NFI)
        .map(|i| crate::content::revenue(&C.method_outputs[fm[i]], |g| p[(ft[i], g)] - crate::carriage::freight_at(st, P, ft[i]) * C.weight[g] * st.dcatch[fc[i]]))
        .collect();
    // joint (docs/rules/joint.md): a works with several outputs is valued at the
    // prices of what the merchants take of each (empty while the rule does not act)
    let wt = crate::joint::works_takes(st, C, P, &ft, &fm, &K);
    for (i, tk) in wt.iter().enumerate().filter(|(_, tk)| !tk.is_empty()) {
        pout[i] = crate::joint::works_revenue(&C.method_outputs[fm[i]], tk, |g| p[(ft[i], g)] - crate::carriage::freight_at(st, P, ft[i]) * C.weight[g] * st.dcatch[fc[i]]);
    }
    #[cfg(feature = "wage-trace")]
    let nonlabor: Vec<f64> =
        (0..NFI).map(|i| sum_priced(i, &|g, pg| a[(i, g)] * pg) + h[i] * hunit[i]).collect();
    // (the fill each works expects: of the goods the land gives it, what its town got of them
    // last month; of the made goods, all it asks, which the month's line asked of their makers)
    let phi_prev: Vec<f64> = fi.iter().map(|&i| crate::line::give_share(st, i).1).collect();
    let give: Vec<f64> = fi.iter().map(|&i| crate::line::give_share(st, i).0).collect();

    lap(&mut laps, Step::MonthFirms);
    // ---------------- labour market: one wage per town clears supply and demand
    // who works (docs/rules/hands.md): the people in work counted by age from the
    // first month, or with the game's people off an old country's share of the people
    let mut supply: Vec<f64> = crate::who_works::supply(st, P);
    // carting (docs/rules/carting.md): the hands that carted last month's goods are not for hire
    crate::carting::take_carters(st, C, P, &mut supply);
    // mines (docs/rules/mines.md): nor are the hands sinking new workings
    crate::mines::take_crews(st, P, &mut supply);
    // canals (docs/rules/canals.md): nor are the navvies digging a canal. They come
    // last of the three: each caps itself on the hands still left, the carters and
    // the sinkers are at work the town already lives by, and a canal can wait
    crate::canals::take_navvies(st, P, &mut supply);
    // crossings (docs/rules/crossings.md): nor are the men making roads and bridges
    crate::crossings::take_menders(st, P, &mut supply);
    // state (docs/rules/state.md): nor are the teachers the treasury hires
    crate::purse::take_teachers(st, P, &mut supply);
    // nor are the university's students and staff (docs/rules/state.md, "The university")
    crate::university::take_hands(st, P, &mut supply);
    // the line (docs/rules/prices.md): what the month's line asked of the hands
    // making at home, in the hours the market and the house leave the households
    // (docs/rules/hands.md, "The hours at home"): nobody is taken from the supply
    let home = crate::line::take_hands(st, C, P);
    let supply = supply;
    // Short-run labour demand moves only part of the way to the long-run optimum,
    // so a price blip does not empty the fields in a month.
    let prev_w = st.wage.clone();
    let mut lo = vec![0.0; T];
    let mut hi = vec![0.0; T];
    let (w_lo, w_hi) = crate::longrun::wage_bounds(st, P);
    for t in 0..T {
        let has = prev_w[t] > 0.0;
        let safe_w = if has { prev_w[t] } else { 1.0 };
        lo[t] = if has { m::ln((safe_w / 2.0).max(w_lo)) } else { m::ln(w_lo) };
        hi[t] = if has { m::ln((safe_w * 2.0).min(w_hi)) } else { m::ln(w_hi) };
    }
    let inv_alpha: Vec<f64> = alpha.iter().map(|&x| 1.0 / x).collect();
    let (kx, kf) = (P.labor_adjust_ex, P.labor_adjust_firm);
    let Lprev_ex = st.ex_Lprev.clone();
    let Lprev_f: Vec<f64> = fi.iter().map(|&i| st.f_labor[i]).collect();

    // the line (docs/rules/prices.md): each works runs at the share of its
    // capacity the month's line asked of it, set before the wage is sought; its
    // hands come to it at the hiring's pace. The line asked its inputs of their
    // own lines, so it hires for a full fill: what the market gives it below
    let run: Vec<f64> = fi.iter().map(|&f| crate::line::run_share(st, f)).collect();
    // The hands' line: a works asks for the hands of its run while the wage leaves the run
    // paying at the month's prices, and for none past the wage at which it just pays
    // (`Line::bid`): the hands go to the employers who can pay most, and the last of them
    // served, whose run just pays, takes what is left.
    let bid: Vec<f64> = fi.iter().map(|&f| crate::line::bid_wage(st, f)).collect();
    const BID_WIDTH: f64 = 1e-6;
    let firm_demand = |w: f64, i: usize| -> (f64, f64, f64) {
        let (th, dth) = if bid[i].is_finite() && bid[i] > 0.0 {
            let x = (bid[i] * (1.0 + BID_WIDTH) - w) / (bid[i] * BID_WIDTH);
            (x.clamp(0.0, 1.0), if x > 0.0 && x < 1.0 { -w / (bid[i] * BID_WIDTH) } else { 0.0 })
        } else {
            (1.0, 0.0)
        };
        let u = run[i] * th;
        let Lf = Lprev_f[i] + kf * (K[i] * u * l[i] * phi_prev[i] - Lprev_f[i]);
        (Lf.max(0.0), u, run[i] * dth)
    };

    // The bisection asks 40 times per town whether demand exceeds supply. The land part,
    //   Lx = Lprev + kx * (lam * (Cc / w)^(1/alpha) - Lprev),
    // is linear in w^(-1/alpha) once lam * Cc^(1/alpha) is known, so it is summed
    // per (town, sector) once and each step costs NS powers instead of one per
    // unit. Python clamps Lx at zero, which never binds for 0 <= kx <= 1 (Lprev,
    // lam and Cc are not negative); otherwise the units are summed one by one.
    let aggregate = (0.0..=1.0).contains(&kx);
    let mut x_pow = vec![0.0; NE]; // lam * Cc^(1/alpha)
    let mut sum_x = vec![0.0; T * NS];
    let mut sum_l = vec![0.0; T];
    let sector_inv_alpha: Vec<f64> = C.sector_alpha.iter().map(|&x| 1.0 / x).collect();
    let mut town_units: Vec<Vec<usize>> = vec![Vec::new(); T];
    for u in 0..NE {
        x_pow[u] = lam[u] * pow_ln(Cc[u], inv_alpha[u]);
        if let Some(h) = &far {
            x_pow[u] *= h.hands[u];
        }
    }
    for u in 0..NE {
        sum_x[et[u] * NS + sec[u]] += x_pow[u];
        sum_l[et[u]] += Lprev_ex[u];
        if !aggregate || cfg!(feature = "wage-trace") {
            town_units[et[u]].push(u);
        }
    }
    // each town's firms, in the order the bisection sums them
    let mut town_firms: Vec<Vec<usize>> = vec![Vec::new(); T];
    for i in 0..NFI {
        town_firms[ft[i]].push(i);
    }
    // tasks: the hands unit u wants at wage w where machines or the ceiling act,
    // and the derivative of that in log w (less its sign). Work wanted is
    // `lam * (Cc / cL)^(1/alpha)` at `cL = hands * w + cost`, and hands are
    // that times `hands`
    let land_want = |l: &crate::tasks::LandMonth, u: usize, w: f64| -> (f64, f64) {
        match l.mix_of(et[u], sec[u], NS) {
            Some(m) => {
                let cl = m.cost_of_work(w);
                let v = m.hands * lam[u] * m::powf(Cc[u] / cl, inv_alpha[u]) * hands_of(u);
                (v, inv_alpha[u] * v * m.hands * w / cl)
            }
            None => {
                let v = lam[u] * m::powf(Cc[u] / w, inv_alpha[u]) * hands_of(u);
                (v, inv_alpha[u] * v)
            }
        }
    };
    // Labour demand of town t at log wage x, summed as one bisection step sums it,
    // and (with `slope`) its derivative in x for the Newton steps.
    let town_demand = |t: usize, x: f64, slope: bool| -> (f64, f64) {
        let wt = m::exp(x);
        let (mut d, mut dd) = (0.0, 0.0);
        if aggregate {
            let mut s_tw = 0.0;
            for s in 0..NS {
                let sx = sum_x[t * NS + s];
                if sx != 0.0 {
                    // tasks: at the cost of an hour's work, and hands an hour of it
                    if let Some(m) = lt.as_ref().and_then(|l| l.mix_of(t, s, NS)) {
                        let cl = m.cost_of_work(wt);
                        let wp = m::powf(cl, -sector_inv_alpha[s]);
                        s_tw += sx * m.hands * wp;
                        dd -= kx * sector_inv_alpha[s] * sx * m.hands * wp * m.hands * wt / cl;
                    } else {
                        let wp = m::powf(wt, -sector_inv_alpha[s]);
                        s_tw += sx * wp;
                        dd -= kx * sector_inv_alpha[s] * sx * wp;
                    }
                }
            }
            d = sum_l[t] + kx * (s_tw - sum_l[t]);
        } else {
            for &u in &town_units[t] {
                if let Some(l) = &lt {
                    let (want, dw) = land_want(l, u, wt);
                    let Lx = Lprev_ex[u] + kx * (want - Lprev_ex[u]);
                    d += Lx.max(0.0);
                    if Lx > 0.0 {
                        dd -= kx * dw;
                    }
                    continue;
                }
                let want = lam[u] * m::powf(Cc[u] / wt, inv_alpha[u]) * hands_of(u);
                let (want, dw) = (want, kx * inv_alpha[u] * lam[u] * m::powf(Cc[u] / wt, inv_alpha[u]) * hands_of(u));
                let Lx = Lprev_ex[u] + kx * (want - Lprev_ex[u]);
                d += Lx.max(0.0);
                if Lx > 0.0 {
                    dd -= dw;
                }
            }
        }
        let mut df = 0.0;
        for &i in &town_firms[t] {
            let (lf, u, du) = firm_demand(wt, i);
            df += lf;
            if slope && lf > 0.0 && u > 0.0 {
                dd += kf * K[i] * l[i] * phi_prev[i] * du;
            }
        }
        (d + df, dd)
    };
    let mut w = vec![0.0; T];
    #[cfg(feature = "wage-trace")]
    let mut trace = Vec::new();
    for t in 0..T {
        let too_much = |x: f64| town_demand(t, x, false).0 > supply[t];
        // prices: a test may ask for the plain bisection, to check the shortcut against it
        let root = if st.plain_bisection {
            None
        } else {
            excess_demand_root(lo[t], hi[t], &too_much, |x| {
                let (d, dd) = town_demand(t, x, true);
                (d - supply[t], dd)
            })
        };
        let log_wage = bisect_log_wage(lo[t], hi[t], &too_much, root);
        w[t] = m::exp(log_wage);
        #[cfg(feature = "wage-trace")]
        if st.town_active[t] {
            let works = town_firms[t].iter().flat_map(|&i| [pout[i], nonlabor[i], l[i], run[i], K[i], phi_prev[i], Lprev_f[i]]);
            trace.push(WageTrace {
                town: t,
                land: [0; 7],
                fields: [
                    supply[t].to_bits(), lo[t].to_bits(), hi[t].to_bits(),
                    WageTrace::fingerprint(sum_x[t * NS..(t + 1) * NS].iter().copied()), sum_l[t].to_bits(), 0f64.to_bits(),
                    WageTrace::fingerprint(works), town_demand(t, 0.5 * (lo[t] + hi[t]), false).0.to_bits(),
                    root.map_or(f64::NAN.to_bits(), f64::to_bits), log_wage.to_bits(), w[t].to_bits(), 0,
                ],
            });
        }
        if !st.town_active[t] {
            w[t] = 0.0;
        }
    }
    // hands (docs/rules/hands.md): a town still short of hands at the month's
    // highest wage is held at that wage, and below its employers are cut to the
    // hands it has (no town is short, and nothing is asked, while the rule is off)
    let short = crate::hands::short_towns(st, P, &hi, &supply, &|t, x| town_demand(t, x, false).0, &mut w);
    #[cfg(feature = "caps-count")]
    for t in (0..T).filter(|&t| st.town_active[t]) {
        let (most, least) = (town_demand(t, hi[t], false).0, town_demand(t, lo[t], false).0);
        crate::caps!(WageTop, t, supply[t], most.max(supply[t]), supply[t]);
        crate::caps!(WageBottom, t, supply[t], supply[t].max(least), least);
        crate::caps!(WageBounds, t, supply[t], (w[t] / w_hi).max(w_lo / w[t]).max(1.0 - 1e-6), if w[t] >= w_hi * (1.0 - 1e-6) || w[t] <= w_lo * (1.0 + 1e-6) { 0.5 } else { (w[t] / w_hi).max(w_lo / w[t]).max(1.0 - 1e-6) });
    }
    #[cfg(feature = "wage-trace")]
    {
        for line in &mut trace {
            line.fields[11] = w[line.town].to_bits();
        }
        st.wage_trace = trace;
    }
    // final demand at the clearing wage, unit by unit. Python evaluates
    // lam * (Cc / w)^(1/alpha); lam * Cc^(1/alpha) * w^(-1/alpha) is the same number
    // (to an ulp or two) and reuses the power already taken for the bisection.
    let wq: Vec<f64> = w.iter().map(|&x| x.max(1e-9)).collect();
    let mut wpow = vec![0.0; T * NS];
    for t in 0..T {
        for s in 0..NS {
            wpow[t * NS + s] = m::powf(wq[t], -sector_inv_alpha[s]);
        }
    }
    let mut Lex: Vec<f64> = (0..NE)
        .map(|u| (Lprev_ex[u] + kx * (x_pow[u] * wpow[et[u] * NS + sec[u]] - Lprev_ex[u])).max(0.0))
        .collect();
    // The wage search works with sector totals. Two plots can differ
    // without moving the rounded total. Keep the order of the plots.
    #[cfg(feature = "wage-trace")]
    for line in &mut st.wage_trace {
        let t = line.town;
        let units = &town_units[t];
        line.land[0] = WageTrace::fingerprint(units.iter().flat_map(|&u| [
            u as f64, sec[u] as f64, lam[u], Cc[u], inv_alpha[u], hands_of(u), Lprev_ex[u],
        ]));
        line.land[1] = WageTrace::fingerprint(units.iter().map(|&u| x_pow[u]));
        line.land[2] = WageTrace::fingerprint(wpow[t * NS..(t + 1) * NS].iter().copied());
        line.land[3] = WageTrace::fingerprint(units.iter().map(|&u| Lex[u]));
        if let Some(l) = &lt {
            line.land[4] = WageTrace::fingerprint((0..NS).flat_map(|s| {
                l.mix_of(t, s, NS).map_or([0.0; 3], |m| [1.0, m.hands, m.cost_of_work(wq[t])])
            }));
        }
    }
    // tasks: where machines or the ceiling act, the hands at the cost of an hour's work
    if let Some(l) = &lt {
        // All plots of a sector in a town share its machine mix, wage and
        // exponent. Reuse the table for the cost of work. Keep the two
        // multiplications below in order, and pow_ln for the machine mix.
        for t in 0..T {
            for s in 0..NS {
                if let Some(m) = l.mix_of(t, s, NS) {
                    wpow[t * NS + s] = pow_ln(m.cost_of_work(wq[t]), -sector_inv_alpha[s]);
                }
            }
        }
        for u in 0..NE {
            let want = if let Some(m) = l.mix_of(et[u], sec[u], NS) {
                x_pow[u] * m.hands * wpow[et[u] * NS + sec[u]]
            } else {
                continue;
            };
            Lex[u] = (Lprev_ex[u] + kx * (want - Lprev_ex[u])).max(0.0);
        }
    }
    #[cfg(feature = "wage-trace")]
    for line in &mut st.wage_trace {
        line.land[5] = WageTrace::fingerprint(town_units[line.town].iter().map(|&u| Lex[u]));
    }
    let mut Lf = vec![0.0; NFI];
    let mut ufirm = vec![0.0; NFI];
    for i in 0..NFI {
        let (x, u, _) = firm_demand(wq[ft[i]], i);
        Lf[i] = x;
        ufirm[i] = u;
    }
    // hands: every employer of a short town gets the same share of what it asked
    // for, and carries into next month what it got
    #[cfg(feature = "caps-count")]
    {
        // (what each wants is read back from the part of the way it went)
        for u in (0..NE).filter(|&u| kx > 0.0 && Lex[u] > 1e-6) {
            crate::caps!(HireLand, sec[u], Lex[u], Lprev_ex[u] + (Lex[u] - Lprev_ex[u]) / kx, Lex[u]);
        }
        for i in (0..NFI).filter(|&i| kf > 0.0 && Lf[i] > 1e-6) {
            crate::caps!(HireWorks, fm[i], Lf[i], Lprev_f[i] + (Lf[i] - Lprev_f[i]) / kf, Lf[i]);
        }
    }
    crate::hands::ration(&short, &supply, &et, &ft, &mut Lex, &mut Lf);
    #[cfg(feature = "wage-trace")]
    for line in &mut st.wage_trace {
        line.land[6] = WageTrace::fingerprint(town_units[line.town].iter().map(|&u| Lex[u]));
    }
    st.ex_Lprev = Lex.clone();
    // Python: A * f * lam**alpha * Lex**(1 - alpha). lam > 0 on every unit, so
    // lam * (Lex / lam)**(1 - alpha) is the same number with one power instead of two.
    // (tasks: of the hands, the work is the hands over hands an hour of work)
    let Y: Vec<f64> = (0..NE)
        .map(|u| {
            let L = match &lt {
                Some(l) => Lex[u] / l.hands[u],
                None => Lex[u],
            };
            // the far cost: a hand there does 1/(1 + c) of a hand's work
            let L = if far.is_some() { L / far_of(u) } else { L };
            A[u] * f[u] * (lam[u] * pow_ln(L / lam[u], 1.0 - alpha[u]))
        })
        .collect();
    // what each works runs at most: what the hands it hired can work up at the fill it
    // expects, and no more than the line asked of it (a works shedding hands keeps them
    // idle until they go)
    let q_des: Vec<f64> = (0..NFI)
        .map(|i| {
            let q = if l[i] > 0.0 { Lf[i] / (l[i] * phi_prev[i].max(0.05)).max(1e-12) } else { 0.0 };
            q.min(K[i]).min(give[i] * K[i])
        })
        .collect();

    lap(&mut laps, Step::MonthLabour);
    // ---------------- the asks of every buyer, line by line (ledger.rs)
    let mut req_f = Mat::zeros(NFI, G);
    for i in 0..NFI {
        for &g in &goods_of[i] {
            // works (docs/rules/works.md, M): its inputs for what its hands can work up, as
            // the month's line asked them of their own lines (`q_des`)
            req_f[(i, g)] = q_des[i] * a[(i, g)];
        }
        let heat_need = q_des[i] * h[i];
        for (k, &g) in fuels.iter().enumerate() {
            req_f[(i, g)] += heat_need * hshare[(i, k)] / heat_f[k];
        }
    }
    // the works use what they get as their scarcest input allows (below, "execute")
    ledger.ask((Buyer::Works, Trade::Day), Line::new(ft.clone(), fi.clone(), Fold::ByTown, req_f).by_rule());
    // the land's machines' goods (machinery and rails), a column each, unit by unit
    let mut mine = Mat::zeros(NE, NL);
    for u in 0..NE {
        for c in 0..NL {
            mine[(u, c)] = Y[u] * bill_unit[(u, c)];
        }
    }
    ledger.ask((Buyer::LandMachinery, Trade::Day), Line::of_goods(land_goods.clone(), et.clone(), (0..NE).collect(), Fold::ByTown, mine));
    // machines: the land's other goods (the chemicals of nitrogen and breeding),
    // asked for with the machinery, by town and sector; and each unit's output
    // they were asked on, for what it pays
    let mut y_asked = None;
    if more_unit.iter().any(|m| !m.is_empty()) {
        let mut q = Mat::zeros(T * NS, G);
        for u in 0..NE {
            let r = et[u] * NS + sec[u];
            for &(g, x) in &more_unit[r] {
                q[(r, g)] += Y[u] * x;
            }
        }
        ledger.ask((Buyer::LandChemicals, Trade::Day), Line::new((0..T * NS).map(|r| r / NS).collect(), (0..T * NS).collect(), Fold::EachRow, q));
        y_asked = Some(Y.clone());
    }
    // tasks: the land's machines ask for their run goods with the day's trade,
    // and for their plant beside the works' orders, by town and sector
    // (the far cost: the machines run for the work done, the hands over 1 + c)
    let lwork: Vec<f64> = match &far {
        Some(h) => (0..NE).map(|u| Lex[u] / h.far[u]).collect(),
        None => Vec::new(),
    };
    let mut lbuy = lt.as_ref().and_then(|l| crate::tasks::land_orders(st, C, l, &et, &sec, if far.is_some() { &lwork } else { &Lex }));
    if let Some(b) = &mut lbuy {
        let rows = || ((0..T * NS).map(|r| r / NS).collect::<Vec<_>>(), (0..T * NS).collect::<Vec<_>>());
        let (town, who) = rows();
        ledger.ask((Buyer::LandTasks, Trade::Day), Line::new(town, who, Fold::EachRow, std::mem::take(&mut b.run)));
        let (town, who) = rows();
        ledger.ask((Buyer::LandTasks, Trade::Plant), Line::new(town, who, Fold::EachRow, std::mem::take(&mut b.plant)));
    }
    // the lorry (docs/rules/tasks.md, "The lorry"): the carters' lorries ask for their oil with
    // the day's trade, and for their plant beside the works' orders, by town
    let mut cbuy = crate::tasks::cart_orders(st, C, P, &budgets);
    if let Some(b) = &mut cbuy {
        ledger.ask((Buyer::Lorries, Trade::Day), Line::new(towns.clone(), towns.clone(), Fold::EachRow, std::mem::take(&mut b.run)));
        ledger.ask((Buyer::Lorries, Trade::Plant), Line::new(towns.clone(), towns.clone(), Fold::EachRow, std::mem::take(&mut b.plant)));
    }
    // the line: the hands at home ask for the goods and the fuel their making takes
    let at_home = home.hours.iter().any(|&h| h > 0.0);
    if at_home {
        ledger.ask((Buyer::Hands, Trade::Day), Line::new(towns.clone(), towns.clone(), Fold::EachRow, home.asks.clone()));
    }
    // harvest: the year's weather is felt here, after the hands are hired and the
    // machines asked for on an average year's yield. From here on Y is the crop
    // actually brought in.
    let mut Y = harvest::brought_in(st, C, P, Y);
    ledger.ask((Buyer::WorksOrders, Trade::Plant), capacity_orders(st, C, P));
    // tasks: the works' orders for their machines' plant, a quarter of each a
    // month, beside the orders for capacity (and like them, waiting under the tree)
    if let Some(line) = crate::tasks::orders(st, C, P) {
        ledger.ask((Buyer::WorksTasks, Trade::Plant), line);
    }
    // railways and canals (docs/rules/railways.md, "Where a line buys"): each line
    // buys each material in the town along its way that serves it cheapest
    crate::ways::choose_sellers(st, C, P);
    let (mut proj_town, mut proj_who, mut proj_rows): (Vec<usize>, Vec<usize>, Vec<Vec<f64>>) = (Vec::new(), Vec::new(), Vec::new());
    for (k, pr) in st.projects.iter().enumerate() {
        // the game's lines say how long they take, and order no more than the cash
        // in hand will pay for
        let months = if pr.months > 0.0 { pr.months } else { 10.0 };
        let mut rq: Vec<f64> = (0..G).map(|g| pr.order[g].min(pr.need[g] / months)).collect();
        crate::ways::within_means(pr, &mut rq, &pr.prices(&st.price));
        // a row for each town it buys in, the first its own
        let sellers: Vec<Vec<(usize, f64)>> = (0..G).map(|g| pr.sellers(g)).collect();
        let mut towns = vec![pr.town];
        for g in 0..G {
            for &(t, _) in &sellers[g] {
                if rq[g] > 0.0 && !towns.contains(&t) {
                    towns.push(t);
                }
            }
        }
        for t in towns {
            proj_town.push(t);
            proj_who.push(k);
            proj_rows.push((0..G).map(|g| sellers[g].iter().filter(|s| s.0 == t).map(|s| s.1 * rq[g]).sum()).collect());
        }
    }
    let mut proj_req = Mat::zeros(proj_rows.len(), G);
    for (r, row) in proj_rows.iter().enumerate() {
        proj_req.row_mut(r).copy_from_slice(row);
    }
    ledger.ask((Buyer::Ways, Trade::Plant), Line::new(proj_town, proj_who, Fold::EachRow, proj_req));
    // state (docs/rules/state.md, "The university"): the university's rooms,
    // ordered of its town's builders as a railway orders its materials
    if let Some(line) = crate::university::rooms_order(st, C, P) {
        ledger.ask((Buyer::University, Trade::Plant), line);
    }

    lap(&mut laps, Step::MonthAsks);
    // ---------------- what each market was asked, and the share it could give
    // tree (docs/rules/tree.md): what the day's trade asked
    // (households, the works at work, the land), apart from the orders for
    // plant and for railways and canals. Only with the tree laid: without it
    // nothing that plant is built of is a works' daily input, and the rule
    // measured as no gain (a switch, `tree.plant_waits`, until 17 December 2026)
    // every buyer's asks but the households' and the owners': the day's trade
    // apart from the orders for plant and for railways and canals
    let day = ledger.add_asks(true).unwrap_or_else(|| ledger.asked.clone());
    // ---------------- the town's market, cleared with its households (wants.rs)
    // Each group chooses at the month's prices within its budget, each good's
    // stock is shared at one share over all who asked of it, and what a group
    // could not get leaves its money in the purse. Prices do not move here:
    // this changes who asks, not how prices move.
    // tree: plant waits. Where the market is short, the day's trade is served
    // first (households, the works' own inputs and fuel, the land's machines)
    // and the orders for plant and for the materials of railways and canals
    // share what is left. A works half built can wait a season for its bricks;
    // a bricklayer with a house half up cannot. Without the tree, plant is
    // served with the day's trade at the port's one share.
    let plant_waits = C.stage > 0;
    let foods = &C.servers[0];
    let mut fill = Mat::zeros(T, G);
    let mut fill_plant = Mat::zeros(T, G);
    let mut hh_ask = Mat::zeros(T, G);
    let mut hh_take = Mat::zeros(T, G);
    let mut lord_ask = Mat::zeros(T, G);
    let mut lord_take = Mat::zeros(T, G);
    // money by need, and each group's food got by kind (`servers[0]`), for the kitchens
    let mut hh_need = Mat::zeros(T, C.S);
    let mut lord_need = Mat::zeros(T, C.S);
    let mut food_got: Vec<[Vec<f64>; crate::wants::GROUPS]> = Vec::with_capacity(T);
    let mut food_asked: Vec<crate::wants::ByGroup> = Vec::with_capacity(T);
    let mut staple: Vec<Option<usize>> = vec![None; T];
    {
        let plant_ask: Vec<f64> = (0..T * G).map(|k| ledger.asked.data[k] - day.data[k]).collect();
        for t in 0..T {
            let w_t: Vec<f64> = match &weights {
                Some(rows) => rows.row(t).to_vec(),
                None => C.weights.clone(),
            };
            let mut held = [vec![0.0; C.S], vec![0.0; C.S]];
            held[0][0] = food_held[t][0];
            held[1][0] = food_held[t][1];
            let buyers = [
                crate::wants::Buyer { heads: hand_pop[t], money: (budgets[t] - urban_pay[t]).max(0.0), held: &held[0], weights: &w_t },
                crate::wants::Buyer { heads: lord_pop[t], money: lord_budget[t], held: &held[1], weights: &w_t },
            ];
            let mk = crate::wants::Market {
                price: kitchen.as_ref().unwrap_or(&offered).row(t),
                stock: st.inv.row(t),
                others: day.row(t),
                plant: &plant_ask[t * G..(t + 1) * G],
                plant_waits,
            };
            let c = if st.town_active[t] || st.pop[t] > 0.0 {
                crate::wants::clear_town(&mk, &buyers, &needs, &servers)
            } else {
                crate::wants::Cleared::none(G, C.S)
            };
            for g in 0..G {
                fill[(t, g)] = c.fill[g];
                fill_plant[(t, g)] = c.fill_plant[g];
                hh_ask[(t, g)] = c.ask[0][g];
                hh_take[(t, g)] = c.got[0][g];
                lord_ask[(t, g)] = c.ask[1][g];
                lord_take[(t, g)] = c.got[1][g];
            }
            for s in 0..C.S {
                hh_need[(t, s)] = c.spend[0][s];
                lord_need[(t, s)] = c.spend[1][s];
            }
            let per_food = |k: usize, of: &Vec<Vec<f64>>| foods.iter().map(|&(g, _)| of[k][g]).collect::<Vec<f64>>();
            food_got.push([per_food(0, &c.got), per_food(1, &c.got)]);
            let rations = |k: usize| foods.iter().map(|&(g, prop)| c.ask[k][g] * prop).sum::<f64>() / C.subsistence[0];
            food_asked.push([rations(0), rations(1)]);
            // the staple: the food the town's shops sell cheapest a ration
            let (g0, _) = shops[t].cheap[0];
            staple[t] = foods.iter().position(|&(g, _)| g == g0);
        }
    }
    // the households' and the owners' lines: what they asked, and what they got
    ledger.ask((Buyer::Households, Trade::Day), Line::new(towns.clone(), towns.clone(), Fold::EachRow, hh_ask.clone()).by_rule());
    ledger.ask((Buyer::Landlords, Trade::Day), Line::new(towns.clone(), towns.clone(), Fold::EachRow, lord_ask.clone()).by_rule());
    for k in 0..T * G {
        ledger.asked.data[k] += hh_ask.data[k] + lord_ask.data[k];
    }
    // (next month's line asks the households along their choice, and the works and the
    // hands at home for what it asks them to make; the rest it reads as they asked)
    let mut fixed = ledger.asked.data.clone();
    for (k, v) in fixed.iter_mut().enumerate() {
        *v -= hh_ask.data[k] + lord_ask.data[k];
    }
    for kind in [(Buyer::Works, Trade::Day), (Buyer::Hands, Trade::Day)] {
        if let Some(l) = ledger.line(kind) {
            for (r, &t) in l.town.iter().enumerate() {
                for j in 0..l.ask.cols {
                    fixed[t * G + l.good(j)] -= l.ask[(r, j)];
                }
            }
        }
    }
    for v in fixed.iter_mut() {
        *v = v.max(0.0);
    }
    st.line_was.fixed = fixed;
    // every other line's got, at its trade's fill
    ledger.fill(fill, fill_plant);
    ledger.set_got((Buyer::Households, Trade::Day), hh_take);
    ledger.set_got((Buyer::Landlords, Trade::Day), lord_take);
    // the far cost (docs/rules/far-cost.md): the month's spending by need, each town's (nothing while off)
    crate::far::note_month(st, P, &hh_need);
    // Keep the final requests for district moves, mines and woods.
    st.requests = ledger.asked.clone();
    let fill = &ledger.fill;
    // tasks: where the land's machines' run goods were short, the machines stood
    // idle for that part of their work, and the crop is the smaller for it
    // (docs/rules/tasks.md, "A machine short of its run good"): the hands do the
    // idle machines' part at the labour it took before them, so the work done is
    // all that was hired where the fill is no worse than the one the hands were
    // hired for, and what those hands can do where it is worse; and the fill is
    // kept for next month's hiring
    if let (Some(l), Some(_)) = (&lt, &lbuy) {
        let mut run_fill: Vec<(usize, usize, f64)> = Vec::new();
        for t in 0..T {
            for s in 0..NS {
                if let Some(m) = l.mix_of(t, s, NS) {
                    run_fill.push((t, s, m.run.iter().map(|&(g, _)| fill[(t, g)]).fold(1.0, f64::min)));
                }
            }
        }
        for u in 0..NE {
            if let Some(m) = l.mix_of(et[u], sec[u], NS) {
                let fr = m.run.iter().map(|&(g, _)| fill[(et[u], g)]).fold(1.0, f64::min);
                let done = m.done(fr);
                if done < 1.0 {
                    Y[u] *= m::powf(done, 1.0 - alpha[u]);
                }
            }
        }
        for row in st.tasks.land_run_fill.iter_mut() {
            row.iter_mut().for_each(|v| *v = 1.0);
        }
        for (t, s, fr) in run_fill {
            st.tasks.land_run_fill[t][s] = fr;
        }
    }

    lap(&mut laps, Step::MonthClearing);
    // ---------------- execute: firms produce what their scarcest input allows
    let mut q = vec![0.0; NFI];
    let mut use_f = Mat::zeros(NFI, G);
    // The recipe is last read here. Reuse each row for the quantities
    // bought before adding heat, so the books need no second copy.
    let mut materials = a;
    let mut labor_f = vec![0.0; NFI];
    for i in 0..NFI {
        let t = ft[i];
        let mut fill_in = f64::INFINITY;
        // tasks (docs/rules/tasks.md, "A machine short of its run good"): the
        // recipe is held to its own inputs; where the machines' run goods are
        // short, the machines stand idle in that measure, and nothing else does
        let run = running.get(i).filter(|r| !r.run.is_empty());
        let mut fr = 1.0f64;
        // (a good not among the works' own counts 1.0, as one whose coefficient is not
        // above nought does: so 1.0 where any good is not taken, and the least of the
        // fills of those taken)
        match run {
            None => {
                let mut taken = 0;
                for &g in &goods_of[i] {
                    if materials[(i, g)] > 0.0 {
                        fill_in = fill_in.min(fill[(t, g)]);
                        taken += 1;
                    }
                }
                if taken < G {
                    fill_in = fill_in.min(1.0);
                }
            }
            Some(r) => {
                let mut taken = 0;
                for &g in &goods_of[i] {
                    if materials[(i, g)] - r.of(g) > 0.0 {
                        fill_in = fill_in.min(fill[(t, g)]);
                        taken += 1;
                    }
                }
                if taken < G {
                    fill_in = fill_in.min(1.0);
                }
                // tasks (docs/rules/tasks.md, "A machine short of its run good"): a works whose
                // machines run on the good it makes runs them on its own making, so
                // the market's shortage of that good does not stand them idle
                fr = r.run.iter().filter(|&&(g, _)| !C.method_makes(fm[i], g)).map(|&(g, _)| fill[(t, g)]).fold(1.0, f64::min);
            }
        }
        let fill_heat = if h[i] > 0.0 { pairwise_sum_by(NF, |k| hshare[(i, k)] * fill[(t, fuels[k])]) } else { 1.0 };
        // The output limit already counts only heat the works can get. Make
        // both its purchases and the heat series use that same mix.
        if h[i] > 0.0 {
            crate::fuel::delivered(hshare.row_mut(i), &fuels, fill.row(t), fill_heat);
        }
        let phi = fill_in.min(fill_heat) * run.map_or(1.0, |r| r.output(fr));
        q[i] = q_des[i] * phi;
        for &g in &goods_of[i] {
            let amount = q[i] * materials[(i, g)];
            use_f[(i, g)] = amount;
            materials[(i, g)] = amount;
        }
        // the run goods are charged for what the machines used
        if let Some(r) = run {
            for &(g, v) in &r.run {
                // tasks: of its own good it buys no more than the market's
                // fill; the rest its machines take from what it makes
                let f = if C.method_makes(fm[i], g) { fill[(t, g)].min(fr) } else { fr };
                use_f[(i, g)] -= q[i] * v * (1.0 - f);
                // A drive can get less current than the recipe allowed.
                // Count only what it bought as input, or the difference
                // appears in the books as a negative purchase of fuel.
                materials[(i, g)] = use_f[(i, g)];
            }
        }
        if !running.is_empty() {
            st.tasks.f_run_fill[fi[i]] = fr;
        }
        for (k, &g) in fuels.iter().enumerate() {
            use_f[(i, g)] += q[i] * h[i] * hshare[(i, k)] / heat_f[k];
        }
        let lf = Lf[i] * if phi_prev[i] > 0.0 { (phi / phi_prev[i].max(0.05)).min(1.0) } else { 0.0 };
        labor_f[i] = lf.min(q[i] * l[i] * 1.5 + 1e-9);
        crate::caps!(PaidHands, fm[i], lf, lf, labor_f[i]);
        crate::caps!(FillFloor, fm[i], Lf[i], phi_prev[i], phi_prev[i].max(0.05));
        let fid = fi[i];
        st.f_fill[fid] = 0.7 * phi_prev[i] + 0.3 * phi;
        st.f_u[fid] = 0.9 * st.f_u[fid] + 0.1 * ufirm[i] * phi;
    }
    // the works' got is what they used; then every line's got into what each market sold
    ledger.set_got((Buyer::Works, Trade::Day), use_f);
    // the line: the hands at home make as their scarcest good allows, and buy what they use
    let (hand_used, hand_fuel, hand_made) = crate::line::made_at_home(C, &home, &ledger.fill);
    if at_home {
        ledger.set_got((Buyer::Hands, Trade::Day), hand_used);
    }
    ledger.sell();
    let fill = &ledger.fill;
    let use_f = ledger.got((Buyer::Works, Trade::Day)).unwrap();
    let hh_got = ledger.got((Buyer::Households, Trade::Day)).unwrap();
    let mach_got = ledger.got((Buyer::LandMachinery, Trade::Day)).unwrap();
    // the two buyers of two lines each, whose gots are added into one
    const LAND_TASKS: [(Buyer, Trade); 2] = [(Buyer::LandTasks, Trade::Day), (Buyer::LandTasks, Trade::Plant)];
    const LORRIES: [(Buyer, Trade); 2] = [(Buyer::Lorries, Trade::Day), (Buyer::Lorries, Trade::Plant)];

    lap(&mut laps, Step::MonthExecute);
    // ---------------- money flows
    let mut merch = vec![0.0; T];
    let mut hh_inc = vec![0.0; T];
    let mut sales_value = vec![0.0; T];

    // land-based enterprises: what their make is worth, and what they pay the merchants for
    let p = &st.price;
    // (joint: of what the merchants take)
    let value: Vec<f64> = (0..NE).map(|u| crate::joint::sector_revenue(st, C, sec[u], et[u], p) * Y[u]).collect();
    let mut in_paid: Vec<f64> = (0..NE)
        .map(|u| {
            let mut paid = 0.0;
            for (c, &g) in land_goods.iter().enumerate() {
                paid += mach_got[(u, c)] * p[(et[u], g)];
            }
            paid
        })
        .collect();
    // machines: each unit pays for the other goods it asked for, as it got them
    if let Some(y_asked) = &y_asked {
        for u in 0..NE {
            let t = et[u];
            for &(g, x) in &more_unit[t * NS + sec[u]] {
                in_paid[u] += y_asked[u] * x * fill[(t, g)] * p[(t, g)];
            }
        }
    }
    // tasks: each unit pays for its sector's machines' goods by its part of the
    // work; the return on their plant stays in the rent
    if let Some(b) = &lbuy {
        let paid = ledger.paid(C, p, &LAND_TASKS);
        for u in 0..NE {
            let r = et[u] * NS + sec[u];
            if b.work[r] > 0.0 && paid[r] != 0.0 {
                in_paid[u] += paid[r] * (b.unit_work[u] / b.work[r]);
            }
        }
    }
    // firms
    let p = &st.price;
    let pay_in: Vec<f64> = (0..NFI).map(|i| sum_priced(i, &|g, pg| use_f[(i, g)] * pg)).collect();
    let cart_in: Vec<f64> = (0..NFI).map(|i| sum_priced(i, &|g, pg| use_f[(i, g)] * (pg - p[(ft[i], g)]).max(0.0))).collect();
    let spread = P.merchant_spread;
    // the line: what the hands at home made fetches less the spread, and what they paid for their goods
    let hand_rev: Vec<f64> = (0..T).map(|t| (0..G).map(|g| hand_made[t * G + g] * p[(t, g)]).sum::<f64>() * (1.0 - spread)).collect();
    let hand_in: Vec<f64> = if at_home { ledger.paid(C, p, &[(Buyer::Hands, Trade::Day)]) } else { vec![0.0; T] };
    // a run's revenue at the town's price, of which the merchant keeps the spread
    let mut at_price: Vec<f64> = (0..NFI).map(|i| crate::content::revenue(&C.method_outputs[fm[i]], |g| p[(ft[i], g)])).collect();
    // joint: the merchants pay for what they take, and carry only that
    for (i, tk) in wt.iter().enumerate().filter(|(_, tk)| !tk.is_empty()) {
        at_price[i] = crate::joint::works_revenue(&C.method_outputs[fm[i]], tk, |g| p[(ft[i], g)]);
    }
    let mut rev: Vec<f64> = (0..NFI).map(|i| q[i] * (pout[i] - spread * at_price[i])).collect();
    let mut cart_out: Vec<f64> = (0..NFI).map(|i| q[i] * (at_price[i] - pout[i])).collect();
    // money (docs/rules/money.md, "Nobody pays with money they lack"): the merchants
    // pay for the month's make of their town's land and works no more than they
    // hold, take in from the town's buyers this month and may borrow; past it every
    // works in the town is paid that share of what its make fetches, and the land
    // that share but never less than its costs (below)
    let paid_share: Vec<f64> = {
        let buyers = ledger.paid(C, p, &[(Buyer::Households, Trade::Day), (Buyer::Landlords, Trade::Day)]);
        let lorries = ledger.paid(C, p, &LORRIES);
        let mut can: Vec<f64> = (0..T).map(|t| st.merch_cash[t] + buyers.get(t).copied().unwrap_or(0.0) + lorries.get(t).copied().unwrap_or(0.0) + crate::money::room(st, C, P, crate::money::Holder::Merchants(t))).collect();
        let mut owe = vec![0.0; T];
        for k in 0..NFI {
            can[ft[k]] += pay_in[k] - cart_in[k];
            owe[ft[k]] += rev[k] + cart_out[k];
        }
        // (the line: the hands at home pay for their goods, and are paid for what they made)
        for t in 0..T {
            can[t] += hand_in[t];
            owe[t] += hand_rev[t];
        }
        for u in 0..NE {
            can[et[u]] += in_paid[u];
            owe[et[u]] += value[u] * (1.0 - spread);
        }
        // (a hair under, so that rounding never leaves them a farthing short)
        (0..T).map(|t| if owe[t] > can[t] && owe[t] > 0.0 { can[t].max(0.0) / owe[t] * (1.0 - 1e-12) } else { 1.0 }).collect()
    };
    if paid_share.iter().any(|&x| x < 1.0) {
        for k in 0..NFI {
            rev[k] *= paid_share[ft[k]];
            cart_out[k] *= paid_share[ft[k]];
        }
    }
    #[cfg(feature = "caps-count")]
    for t in (0..T).filter(|&t| st.town_active[t]) {
        crate::caps!(PaidShare, t, st.pop[t], 1.0, if paid_share[t] < 1.0 - 1e-9 { paid_share[t] } else { 1.0 });
    }
    let wages_f: Vec<f64> = (0..NFI).map(|i| labor_f[i] * w[ft[i]]).collect();
    let rent_f: Vec<f64> = fi.iter().map(|&i| st.f_rent[i]).collect();
    let margin_v: Vec<f64> = (0..NFI).map(|i| q[i] * spread * at_price[i]).collect();
    let merch_f: Vec<f64> = (0..NFI).map(|i| pay_in[i] - cart_in[i] - rev[i] - cart_out[i]).collect();
    let hh_f: Vec<f64> = (0..NFI).map(|i| cart_in[i] + cart_out[i] + wages_f[i]).collect();
    for (k, &i) in fi.iter().enumerate() {
        let profit = rev[k] - pay_in[k] - wages_f[k] - rent_f[k];
        st.f_cash[i] += profit;
        st.f_profit_acc[i] += profit;
        st.f_out_acc[i] += q[k];
        st.f_cost_m[i] = pay_in[k] + wages_f[k] + rent_f[k];
    }
    add_to(&mut merch, &bincount(&ft, &merch_f, T));
    st.m_merch_margin = pairwise_sum(&margin_v);
    add_to(&mut sales_value, &bincount(&ft, &pay_in, T));
    add_to(&mut hh_inc, &bincount(&ft, &hh_f, T));
    // the line: the hands at home are paid what their making fetched, less what its goods cost them
    let hand_pay: Vec<f64> = (0..T).map(|t| hand_rev[t] * paid_share[t] - hand_in[t]).collect();
    for t in 0..T {
        merch[t] -= hand_pay[t];
        hh_inc[t] += hand_pay[t];
        sales_value[t] += hand_in[t];
    }
    // carting (docs/rules/carting.md): the works' carting, in and out, goes on the town's bill
    crate::carting::add_bill(st, P, &ft, (0..NFI).map(|i| cart_in[i] + cart_out[i]));
    pay_cell_rents(st, P, &ft, &rent_f, T);

    // land-based enterprises (what they make and what they pay for, above)
    let mut wage_ex: Vec<f64> = (0..NE).map(|u| w[et[u]] * Lex[u]).collect();
    crate::mines::pay_crews(st, &w, &mut wage_ex); // mines: the sinkers are paid before the royalty
    let mut cart_ex: Vec<f64> = (0..NE).map(|u| ex_tau[u] * Y[u]).collect();
    // money (docs/rules/money.md): what the merchants pay for the land's produce, the
    // share of what it fetches they can pay, as every works in the town is paid
    let produce: Vec<f64> = (0..NE).map(|u| value[u] * (1.0 - spread) * paid_share[et[u]]).collect();
    // (and by town and land use, the share of what it fetched that was paid, for the books)
    let land_paid: Vec<f64> = if paid_share.iter().any(|&x| x < 1.0) { (0..T * NS).map(|k| paid_share[k / NS]).collect() } else { Vec::new() };
    // money (docs/rules/money.md): the rent is what is left, and goes unpaid first; a
    // loss below it falls on the town's landlords, as far as they hold what they will
    // not spend this month; past that the land's hands and carters are paid short,
    // all alike, for the land has nothing more to pay them with
    let hands_paid: Vec<f64> = {
        let mut out = vec![1.0; T];
        if matches!(P.rent_regime, RentRegime::Landlords) {
            let (mut rent_t, mut hands_t) = (vec![0.0; T], vec![0.0; T]);
            for u in 0..NE {
                rent_t[et[u]] += produce[u] - cart_ex[u] - wage_ex[u] - in_paid[u];
                hands_t[et[u]] += cart_ex[u] + wage_ex[u];
            }
            for t in 0..T {
                let lords = crate::money::Holder::Landlords(t);
                let bear = (st.lord_cash[t].max(0.0) - crate::money::spends(st, P, lords) + st.lord_income[t]).max(0.0);
                let short = -rent_t[t] - bear;
                if short > 0.0 && hands_t[t] > 0.0 {
                    out[t] = (1.0 - short / hands_t[t]).max(0.0);
                }
            }
            for u in (0..NE).filter(|&u| out[et[u]] < 1.0) {
                wage_ex[u] *= out[et[u]];
                cart_ex[u] *= out[et[u]];
            }
        }
        out
    };
    let rent_ex: Vec<f64> = (0..NE).map(|u| produce[u] - cart_ex[u] - wage_ex[u] - in_paid[u]).collect();
    #[cfg(feature = "caps-count")]
    for t in (0..T).filter(|&t| st.town_active[t]) {
        crate::caps!(HandsPaid, t, st.pop[t], 1.0, hands_paid[t]);
    }
    let merch_ex: Vec<f64> = (0..NE).map(|u| in_paid[u] - produce[u]).collect();
    let hh_ex: Vec<f64> = (0..NE).map(|u| wage_ex[u] + cart_ex[u]).collect();
    add_to(&mut merch, &bincount(&et, &merch_ex, T));
    add_to(&mut sales_value, &bincount(&et, &in_paid, T));
    add_to(&mut hh_inc, &bincount(&et, &hh_ex, T));
    // carting: so does the land's produce on its way to market
    crate::carting::add_bill(st, P, &et, cart_ex.iter().copied());
    // mines: a working's royalty goes to the cells whose deposit it works
    // (accounts: the lists are kept until the books have read them)
    let royalties = crate::mines::royalty_cells(st, &et, &ex, &rent_ex);
    match &royalties {
        Some((towns, _, parts)) => pay_cell_rents(st, P, towns, parts, T),
        None => pay_cell_rents(st, P, &et, &rent_ex, T),
    }
    crate::mines::note_month(st, &Y, &Lex, &rent_ex, &w); // mines: each working's books for the year

    // the kitchens (preview_meals.rs): each group's food goes into its own
    // cupboard, and is eaten and kept by the kitchen's curves
    let decay = crate::tree::decay(C);
    let rations = {
        let brought: Vec<crate::preview_meals::Brought> = (0..T)
            .map(|t| crate::preview_meals::Brought {
                heads: [hand_pop[t], lord_pop[t]],
                ordered: food_asked[t],
                got: [&food_got[t][0], &food_got[t][1]],
                staple: staple[t],
            })
            .collect();
        st.engel.meals.receive(C, &P.people, &brought, &decay)
    };
    // Keep the market's position when the kitchens actually bought.
    // Trade below brings supplies for the following month.
    let short_meals = !st.engel.meals.month.short.is_empty();
    if short_meals {
        let staple_good: Vec<Option<usize>> = staple.iter().map(|j| j.map(|j| foods[j].0)).collect();
        st.engel.meals.month.at_sale(&staple_good, &st.inv, &ledger.asked);
    }
    // engel: what households spent on each need, noted for the observer before prices move
    engel::note_month(st, &hh_need, &pc, &subcost, &hand_pop);

    // households and landlords buy goods; households pay urban rent
    // (at the kitchens' prices where a shelf was short: `line::kitchen`)
    let kitchen_paid = crate::line::kitchen(st, &st.price);
    let p = kitchen_paid.as_ref().unwrap_or(&st.price);
    let hh_spend = ledger.paid(C, p, &[(Buyer::Households, Trade::Day)]);
    let lord_spend = ledger.paid(C, p, &[(Buyer::Landlords, Trade::Day)]);
    for t in 0..T {
        st.hh_cash[t] -= hh_spend[t] + urban_pay[t];
        st.lord_cash[t] -= lord_spend[t];
        merch[t] += hh_spend[t] + lord_spend[t];
        sales_value[t] += hh_spend[t] + lord_spend[t];
    }
    // the lorry (docs/rules/tasks.md, "The lorry"): the hauliers own their lorries and pay for
    // their oil and plant out of the hauliers' till their carting is paid into,
    // and what the till lacks out of the households' purse
    let cart_pay = ledger.paid(C, p, &LORRIES);
    for (t, &v) in cart_pay.iter().enumerate() {
        merch[t] += v;
        sales_value[t] += v;
    }
    if let (Some(b), Some((_, got))) = (&cbuy, ledger.together(&LORRIES)) {
        crate::tasks::cart_pay(st, b, &cart_pay);
        crate::tasks::note_cart_paid(st, &got, ledger.got(LORRIES[1]).unwrap());
    }
    pay_rent(st, P, &urban_pay);

    // Investment deliveries: pay for everything received, even where one
    // missing part keeps the plant from working yet.
    let plant = ledger.line((Buyer::WorksOrders, Trade::Plant)).unwrap();
    if !plant.who.is_empty() {
        let p = &st.price;
        let inv_pay = ledger.paid(C, p, &[(Buyer::WorksOrders, Trade::Plant)]);
        let parts = P.works.plant_parts;
        let remaining_value: Vec<f64> = if parts {
            Vec::new()
        } else {
            plant.who.iter().zip(&plant.town).map(|(&i, &t)| C.sum_goods(|g| st.f_order[(i, g)] * p[(t, g)])).collect()
        };
        // A standing works gives up the part of a month's instalment that did not come
        // (docs/rules/works.md, "An order lapses"), so that its order runs down at the pace
        // it was asked at whether or not the builders could meet it. A works whose first
        // plant is still coming (under its least size, or nothing built) waits for all of
        // it, as long as the review lets it stand. Where plant is built by the worth of
        // what came, each good's part still to come lapses; where every part is needed
        // (`plant_parts`, `whole_plant`), the capacity on order lapses and no part is owed
        // for capacity no longer on order, so that a part given up never counts as come.
        let kept = 1.0 - crate::pace::share(st, P);
        for (r, &i) in plant.who.iter().enumerate() {
            let m = st.method(i);
            let order_was = st.f_order_K[i];
            let lapse = st.f_K[i] > 1e-9 && st.f_K[i] >= crate::works::least_K(C, m) * st.shops(i);
            let min = crate::works::minimum(C, P, m);
            let by_worth = !(parts || min > 0.0);
            let left = st.f_order.row_mut(i);
            for (j, &got) in plant.got.row(r).iter().enumerate() {
                let g = plant.good(j);
                let was = left[g];
                left[g] = (was - got).max(0.0);
                if lapse && by_worth {
                    left[g] = left[g].min(was * kept);
                }
            }
            let addK = if min > 0.0 && st.f_K[i] == 0.0 {
                crate::works::first_ready(min, st.f_order_K[i], C.m_cap.row(m), left)
            } else if parts || min > 0.0 {
                crate::works::plant_ready(st.f_order_K[i], C.m_cap.row(m), left)
            } else {
                let frac = if remaining_value[r] > 1e-12 { inv_pay[r] / remaining_value[r].max(1e-12) } else { 1.0 };
                st.f_order_K[i] * frac.clamp(0.0, 1.0)
            };
            let before = st.f_order_K[i];
            st.f_K[i] += addK;
            st.f_order_K[i] -= addK;
            if lapse && st.f_order_K[i] > order_was * kept {
                st.f_order_K[i] = order_was * kept;
                if !by_worth {
                    for (due, &part) in left.iter_mut().zip(C.m_cap.row(m)) {
                        *due = due.min(st.f_order_K[i] * part);
                    }
                }
            }
            // A very small quantity can still hold up a whole works.
            let done = if parts || min > 0.0 { st.f_order_K[i] <= 1e-9 } else { C.sum_goods_of(left) < 1e-6 || st.f_order_K[i] < 1e-9 };
            if done {
                st.f_order_K[i] = 0.0;
                left.fill(0.0);
            }
            crate::works::built(st, i, before); // works (L): the joined shops' part of it
            st.f_cash[i] -= inv_pay[r];
        }
        let by_town = bincount(&plant.town, &inv_pay, T);
        add_to(&mut merch, &by_town);
        add_to(&mut sales_value, &by_town);
        st.m_invest = pairwise_sum(&inv_pay);
    } else {
        st.m_invest = 0.0;
    }
    // tasks: the works pay for the plant of their machines as it arrives
    if let Some(mo) = ledger.line((Buyer::WorksTasks, Trade::Plant)) {
        let pay = crate::tasks::deliver(st, C, mo);
        let by_town = bincount(&mo.town, &pay, T);
        add_to(&mut merch, &by_town);
        add_to(&mut sales_value, &by_town);
        st.m_invest += pairwise_sum(&pay);
    }
    // tasks: the land's plant goes into place as it arrives (paid above, in the rent)
    if let Some(plant) = ledger.line(LAND_TASKS[1]) {
        crate::tasks::land_deliver(st, C, plant);
    }
    // the lorry: its plant goes into place as it arrives (paid above, by the households)
    if let (Some(run), Some(plant)) = (ledger.line(LORRIES[0]), ledger.line(LORRIES[1])) {
        crate::tasks::cart_deliver(st, C, run, plant, fill);
    }

    let proj_pay = ledger.paid(C, &st.price, &[(Buyer::Ways, Trade::Plant)]);
    let proj_line = ledger.line((Buyer::Ways, Trade::Plant)).unwrap();
    let mut proj_spend = 0.0;
    // each row's materials are paid for in the town they were bought in
    let mut pays = vec![0.0; st.projects.len()];
    let mut got = Mat::zeros(st.projects.len(), G);
    for (r, (&k, &t)) in proj_line.who.iter().zip(&proj_line.town).enumerate() {
        pays[k] += proj_pay[r];
        merch[t] += proj_pay[r];
        sales_value[t] += proj_pay[r];
        for g in 0..G {
            got[(k, g)] += proj_line.got[(r, g)];
        }
    }
    for (k, pr) in st.projects.iter_mut().enumerate() {
        let pay = pays[k];
        // canals (docs/rules/canals.md): a way says what its navvies are paid on each
        // shilling of materials; the port's and the railways' three tenths otherwise
        let wages = crate::ways::navvy_share(pr) * pay;
        pr.navvy_pay = wages;
        pr.cash -= pay + wages;
        for g in 0..G {
            pr.order[g] = (pr.order[g] - got[(k, g)]).max(0.0);
        }
        hh_inc[pr.town] += wages;
        proj_spend += pay + wages;
    }
    st.m_invest += proj_spend;
    // state: the university's rooms paid for out of the treasury
    if let Some(rooms) = ledger.line((Buyer::University, Trade::Plant)) {
        crate::university::rooms_got(st, P, rooms, &mut merch, &mut sales_value);
    }

    lap(&mut laps, Step::MonthMoney);
    // ---------------- inventories: sales out, production in
    // Python adds one bincount per sector good, then one per method output
    let mut prod_TG = Mat::zeros(T, G);
    // joint (docs/rules/joint.md): of a card with several outputs, what the
    // merchants refuse is thrown away where it was made, and `prod_TG` is what
    // they kept (an empty table while the rule does not act)
    let joint = crate::joint::on(st);
    let mut thrown_TG = Mat::zeros(if joint { T } else { 0 }, G);
    if joint {
        crate::joint::split_make(st, C, &et, &sec, &Y, &ft, &fm, &q, &wt, &mut prod_TG, &mut thrown_TG);
        crate::joint::note_month(st, &prod_TG, &thrown_TG);
    } else {
        for u in 0..NE {
            for (g, x) in crate::content::made(&C.sector_outputs[sec[u]], Y[u]) {
                prod_TG[(et[u], g)] += x;
            }
        }
        let mut prod_firms = Mat::zeros(T, G);
        for i in 0..NFI {
            for (g, x) in crate::content::made(&C.method_outputs[fm[i]], q[i]) {
                prod_firms[(ft[i], g)] += x;
            }
        }
        for (x, y) in prod_TG.data.iter_mut().zip(&prod_firms.data) {
            *x += y;
        }
    }
    // the line: and what the hands made at home
    for (x, y) in prod_TG.data.iter_mut().zip(&hand_made) {
        *x += y;
    }
    // tree: and all that is left of a good that does not keep (electricity)
    let loss = crate::tree::month_loss(C, P);
    // a probe may ask for the merchants' month (`merchants_month`): the stock before sales
    let inv0 = st.watch_merchants.then(|| st.inv.clone());
    for t in 0..T {
        for g in 0..G {
            let v = &mut st.inv[(t, g)];
            *v -= ledger.sold[(t, g)];
            *v *= 1.0 - loss[g];
            *v += prod_TG[(t, g)];
            *v = v.max(0.0);
        }
    }

    // forests are depleted by harvesting
    for u in 0..NE {
        if sec[u] == st.forestry_sector {
            let c = ex[u];
            st.cover[c] = (st.cover[c] - Y[u] / (P.forest_capacity * lam[u].max(0.05))).max(0.0);
            crate::caps!(WoodShare, et[u], 1.0, lam[u], lam[u].max(0.05));
        }
    }

    lap(&mut laps, Step::MonthStocks);
    // ---------------- trade between towns
    let mut exports = Mat::zeros(T, G);
    let mut imports = Mat::zeros(T, G);
    // a probe's merchants' month: what they took before the trade, and each town's
    // trade as they paid for it (sent at its price, brought at the sender's, carriage)
    let merch_pre = if st.watch_merchants { merch.clone() } else { Vec::new() };
    let mut trade_m: Vec<[f64; 3]> = if st.watch_merchants { vec![[0.0; 3]; T] } else { Vec::new() };
    // and good by good, over the island: what was brought at the senders' prices, and its carriage
    let mut trade_g: Vec<[f64; 2]> = if st.watch_merchants { vec![[0.0; 2]; G] } else { Vec::new() };
    let A_idx: Vec<usize> = (0..T).filter(|&t| st.town_active[t]).collect();
    let na = A_idx.len();
    if na > 1 {
        // tau, want and qt are (na, na, G), indexed [(i * na + j) * G + g]
        let mut tau = vec![0.0; na * na * G];
        let mut want = vec![0.0; na * na * G];
        // tree: a good made where it is used (building work, town gas) is not
        // carried: nothing is wanted of it and it is left out of the sums. Under
        // the port every good is carried and `tg` is all of them in their order
        let tg = crate::tree::traded_goods(C);
        let p = &st.price;
        // Both sorts of merchant see the same post. A missing edition
        // gives neither merchant the current price in the other town.
        let destination = |src: usize, dst: usize, g: usize| match &st.market_news {
            Some(news) if src != dst => news.quote(src, dst, g),
            _ => Some(p[(dst, g)]),
        };
        for (i, &ti) in A_idx.iter().enumerate() {
            for (j, &tj) in A_idx.iter().enumerate() {
                let c0 = st.town_cost[(ti, tj)];
                let c = if c0.is_finite() { c0 } else { 1e9 };
                for &g in &tg {
                    let k = (i * na + j) * G + g;
                    tau[k] = crate::carriage::freight_at(st, P, ti) * C.weight[g] * c + P.handling * p[(ti, g)];
                }
            }
        }
        // the line (docs/rules/prices.md): the goods it prices go where it carried them;
        // the land's go as the merchants send them, until the land's season
        let made = &st.line.made;
        let line_on = st.line.on && made.len() == G;
        let tg_land: Vec<usize> = tg.iter().copied().filter(|&g| !(line_on && made[g])).collect();
        crate::agents::shipments(P, &A_idx, &tg_land, p, &st.inv, &tau, &mut want, destination);
        let p = &st.price;
        let mut scale = vec![0.0; na * G];
        for i in 0..na {
            for &g in &tg_land {
                let mut tot = 0.0;
                for j in 0..na {
                    tot += want[(i * na + j) * G + g];
                }
                let cap = P.trade_cap * st.inv[(A_idx[i], g)];
                scale[i * G + g] = if tot > cap { cap / tot.max(1e-12) } else { 1.0 };
            }
        }
        let mut qt = want;
        for i in 0..na {
            for j in 0..na {
                for &g in &tg_land {
                    qt[(i * na + j) * G + g] *= scale[i * G + g];
                }
            }
        }
        crate::agents::accept_imports(P, C, &A_idx, &tg_land, &st.inv, &ledger.asked, &st.outflow, &mut qt);
        if line_on {
            let mut at = vec![usize::MAX; T];
            for (i, &t) in A_idx.iter().enumerate() {
                at[t] = i;
            }
            let mut sent = vec![0.0; na * G];
            // (a good of the land's: what the land did not bring in of what the line
            // reckoned is short for all who were to have it alike, the town itself
            // and the towns it sends to)
            // (what went from the shelf's surplus goes whole)
            let (reck, shelf_sent, all_sent) = (&st.line.land_reck, &st.line.shelf_sent, &st.line.sent);
            for &(s, t, g, q) in &st.line.flows {
                let (i, j) = (at[s], at[t]);
                if i != usize::MAX && j != usize::MAX && i != j && q > 0.0 {
                    let k = s * G + g;
                    let q = match (reck.get(k), all_sent.get(k)) {
                        (Some(&r), Some(&all)) if r > 0.0 && all > 0.0 => {
                            let came = (prod_TG[(s, g)] / r).clamp(0.0, 1.0);
                            let shelf = shelf_sent.get(k).copied().unwrap_or(0.0).clamp(0.0, all);
                            q * (shelf + (all - shelf) * came) / all
                        }
                        _ => q,
                    };
                    qt[(i * na + j) * G + g] += q;
                    sent[i * G + g] += q;
                }
            }
            // (no more than the sender holds once the month's make is in)
            for i in 0..na {
                for g in (0..G).filter(|&g| sent[i * G + g] > 0.0) {
                    let have = st.inv[(A_idx[i], g)].max(0.0);
                    if sent[i * G + g] > have {
                        let f = have / sent[i * G + g];
                        for j in 0..na {
                            qt[(i * na + j) * G + g] *= f;
                        }
                    }
                }
            }
        }
        // money (docs/rules/money.md, "Nobody pays with money they lack"): a town's
        // merchants bring in no more than they can pay for, goods and carriage, out
        // of what they hold after the month's takings and what they may borrow
        for (j, &tj) in A_idx.iter().enumerate() {
            let mut cost = 0.0;
            for (i, &ti) in A_idx.iter().enumerate() {
                let base = (i * na + j) * G;
                cost += C.sum_goods(|g| qt[base + g] * (p[(ti, g)] + tau[base + g]));
            }
            if !(cost > 0.0) {
                continue;
            }
            let merchants = crate::money::Holder::Merchants(tj);
            let can = (st.merch_cash[tj] + merch[tj] + crate::money::room(st, C, P, merchants)).max(0.0);
            crate::caps!(ImportPurse, tj, st.pop[tj], cost, cost.min(can));
            if cost > can {
                // a hair under, so that rounding never leaves them a farthing short
                let scale = can / cost * (1.0 - 1e-12);
                for i in 0..na {
                    let base = (i * na + j) * G;
                    for &g in &tg {
                        qt[base + g] *= scale;
                    }
                }
            }
        }
        let mut ex_q = Mat::zeros(na, G);
        let mut im_q = Mat::zeros(na, G);
        for i in 0..na {
            for j in 0..na {
                for &g in &tg {
                    let v = qt[(i * na + j) * G + g];
                    ex_q[(i, g)] += v;
                    im_q[(j, g)] += v;
                }
            }
        }
        for (i, &ti) in A_idx.iter().enumerate() {
            for g in 0..G {
                st.inv[(ti, g)] += im_q[(i, g)] - ex_q[(i, g)];
                exports[(ti, g)] = ex_q[(i, g)];
                imports[(ti, g)] = im_q[(i, g)];
            }
        }
        let mut pay = Mat::zeros(na, na);
        let mut tcost = Mat::zeros(na, na);
        for (i, &ti) in A_idx.iter().enumerate() {
            for (j, &tj) in A_idx.iter().enumerate() {
                let base = (i * na + j) * G;
                pay[(i, j)] = C.sum_goods(|g| qt[base + g] * p[(ti, g)]);
                tcost[(i, j)] = C.sum_goods(|g| qt[base + g] * tau[base + g]);
                let wflow = C.sum_goods(|g| qt[base + g] * C.weight[g]);
                st.trade_F[(ti, tj)] += wflow;
                for (g, r) in trade_g.iter_mut().enumerate() {
                    r[0] += qt[base + g] * p[(ti, g)];
                    r[1] += qt[base + g] * tau[base + g];
                }
            }
        }
        for (i, &ti) in A_idx.iter().enumerate() {
            let pay_out = pairwise_sum(pay.row(i));
            let tc_out = pairwise_sum(tcost.row(i));
            let mut pay_in_ = 0.0;
            let mut tc_in = 0.0;
            for j in 0..na {
                pay_in_ += pay[(j, i)];
                tc_in += tcost[(j, i)];
            }
            merch[ti] += pay_out - pay_in_ - tc_in;
            if let Some(r) = trade_m.get_mut(ti) {
                *r = [pay_out, pay_in_, tc_in];
            }
            hh_inc[ti] += tc_out;
            // carting: and the trade the town sends out
            crate::carting::add_bill_town(st, P, ti, tc_out);
        }
        // canals (docs/rules/canals.md): what the month's trade put on the water, good by good
        crate::canals::note_trade(st, C, P, &A_idx, &qt);
        st.m_trade_value = pairwise_sum(&pay.data);
        // accounts: what went from each town to each other, and the carting paid on it
        crate::accounts::note_trade(&mut st.acct, &A_idx, &qt, &tau, &st.price);
    } else {
        st.m_trade_value = 0.0;
    }
    for v in st.inv.data.iter_mut() {
        *v = v.max(0.0);
    }
    if let Some(inv0) = inv0 {
        // what the merchants paid the makers: the works their output less the spread
        // (the carting out to market included), the land its produce less the spread
        let mut bought = bincount(&ft, &(0..NFI).map(|i| rev[i] + cart_out[i]).collect::<Vec<f64>>(), T);
        add_to(&mut bought, &bincount(&et, &produce, T));
        // and by the good bought
        let mut bought_g = bincount(&out, &(0..NFI).map(|i| rev[i] + cart_out[i]).collect::<Vec<f64>>(), G);
        add_to(&mut bought_g, &bincount(&g_s, &produce, G));
        let m = MerchantsMonth {
            net: &merch, before_trade: &merch_pre, bought: &bought, trade: &trade_m, bought_g: &bought_g, trade_g: &trade_g,
            inv0: &inv0, sold: &ledger.sold, made: &prod_TG, imports: &imports, loss: &loss,
        };
        merchants_month(st, C, &m);
    }

    if short_meals {
        st.engel.meals.month.after_trade(&imports, &exports);
    }
    // accounts: the month's goods and payments go into the books before prices
    // move. Everything handed over is a local of this function, and what was
    // bought, got and sold they read from the ledger; nothing comes back.
    if st.acct.on {
        #[rustfmt::skip]
        crate::accounts::note_month(st, C, P, &crate::accounts::Month {
            et: &et, sec: &sec, Y: &Y, Lex: &Lex, cart_ex: &cart_ex,
            land_rents: match &royalties {
                Some((towns, cells, parts)) => (&towns[..], &cells[..], &parts[..]),
                None => (&et[..], &ex[..], &rent_ex[..]),
            },
            fi: &fi, ft: &ft, fm: &fm, fc: &fc, out: &out, K: &K, q: &q, labor_f: &labor_f, wages_f: &wages_f,
            rent_f: &rent_f, pay_in: &pay_in, cart_in: &cart_in, cart_out: &cart_out, rev: &rev, at_price: &at_price,
            materials: &materials, pin: &pin,
            lord_budget: &lord_budget,
            hh_spend: &hh_spend, lord_spend: &lord_spend, urban_pay: &urban_pay,
            hh_need: &hh_need, lord_need: &lord_need,
            ledger: &ledger,
            prod_TG: &prod_TG, exports: &exports, imports: &imports, w: &w, supply: &supply,
            paid: &land_paid,
            hands_paid: &hands_paid,
            hand_pay: &hand_pay,
            hand_fuel: &hand_fuel,
        });
    }

    // money (docs/rules/money.md): the month's takings and payments reach the
    // merchants' purses before prices move; a purse below nothing borrows what it
    // lacks of the town's landlords and households, and one in debt pays back first
    add_to(&mut st.merch_cash, &merch);
    for t in 0..T {
        crate::money::settle(st, C, P, crate::money::Holder::Merchants(t));
    }

    lap(&mut laps, Step::MonthTrade);
    // ---------------- prices respond to inventories (level) and to this month's
    // imbalance between wanted and arriving goods (flow), which damps cycles
    let (sold, R) = (&ledger.sold, &ledger.asked);
    let line_made: Vec<bool> = if st.line.on && st.line.made.len() == G { st.line.made.clone() } else { vec![false; G] };
    for t in 0..T {
        for g in 0..G {
            let outflow = sold[(t, g)] + exports[(t, g)];
            let of = 0.8 * st.outflow[(t, g)] + 0.2 * outflow;
            st.outflow[(t, g)] = of;
            let r = R[(t, g)];
            // tree: the stock's gap from the months of sales held, or, for a good
            // that does not keep, the month's asking against its making
            let gap = crate::tree::price_gap(C, P, g, st.inv[(t, g)], of, r, prod_TG[(t, g)]);
            let mut arriving = prod_TG[(t, g)] + imports[(t, g)];
            // joint: for a good made together, all that was offered, the thrown too
            if joint && crate::joint::made_together(st, g) {
                arriving = prod_TG[(t, g)] + thrown_TG[(t, g)] + imports[(t, g)];
            }
            // prices (docs/rules/prices.md): a crumb asked against a crumb brought
            // (`prices::UNIT_CRUMB`) is no shortage and no glut
            let crumb = crate::prices::UNIT_CRUMB;
            let imbalance = if r.max(arriving) >= crumb { (r - arriving) / (r + arriving) } else { 0.0 };
            // and a shortage the glut brake made by turning the makers away is
            // none (`prices::read_imbalance`, docs/rules/prices.md, "The brake is no shortage")
            let imbalance = prices::read_imbalance(&P.prices, imbalance, st.inv[(t, g)], of);
            // and a good with no price here has none to move, and a crumb asked, sold
            // or brought moves nothing
            let quiet = r.max(outflow).max(arriving) < crumb;
            // the line (docs/rules/prices.md): a good it prices stands where the
            // month's line set it, and its makers expect that price; the land's
            // goods keep this rule until the land's season
            if line_made[g] {
                if st.town_active[t] && prices::has_price(st, t, g) {
                    st.pexp[(t, g)] = st.price[(t, g)] * paid_share[t];
                }
                continue;
            }
            if st.town_active[t] && prices::has_price(st, t, g) && !quiet {
                let lo_p = crate::longrun::floor(st, P, C, g);
                let hi_p = crate::longrun::ceiling_at(st, P, C, t, g);
                // prices: the rule moves a slow anchor, and the price stands
                // above or below it with the merchants' stock (none on a good
                // that spoils)
                prices::mark(st, P, t, g, gap, imbalance, lo_p, hi_p, decay[g]);
                #[cfg(feature = "caps-count")]
                if st.price[(t, g)] >= hi_p * (1.0 - 1e-9) {
                    crate::caps!(ShortAtTop, g, r * st.price[(t, g)], r.max(sold[(t, g)]), sold[(t, g)]);
                }
            }
            crate::caps!(Crumb, g, 1.0, if quiet && r > 0.0 { 2.0 } else { 1.0 }, 1.0);
            // (money.md: what the town's makers expect is what the merchants paid them,
            // which is less than the price where the merchants could not pay all)
            let got = st.price[(t, g)] * paid_share[t];
            st.pexp[(t, g)] = (1.0 - P.expect_rate) * st.pexp[(t, g)] + P.expect_rate * got;
            crate::caps!(ExpectPace, g, r * st.price[(t, g)], got, st.pexp[(t, g)]);
        }
    }

    // prices: a probe may ask for the month's requests and sales to be kept
    if st.watch_markets {
        st.month_requests = R.clone();
        st.month_sold = sold.clone();
    }

    lap(&mut laps, Step::MonthPrices);
    // ---------------- dividends, common fund, issuance
    let mut fdiv = vec![0.0; T];
    // money (docs/rules/money.md): a works below nothing borrows what it lacks of
    // its town's landlords and households, as far as its plant is worth, and a works
    // in debt pays back out of its cash before its owners see any of it
    for i in 0..st.F_count {
        if st.f_alive[i] && st.f_cash[i] != 0.0 {
            crate::money::settle(st, C, P, crate::money::Holder::Works(i));
        }
    }
    // owners (docs/rules/owners.md): the landlords' part of the works' dividends, by town
    let mut lord_div = Vec::new();
    if NFI > 0 {
        let mut div = vec![0.0; NFI];
        for (k, &i) in fi.iter().enumerate() {
            // works: the plant still on order is paid for before the owners are (part H)
            let excess = st.f_cash[i] - P.firm_buffer_months * st.f_cost_m[i] - crate::works::kept_for_order(st, C, i);
            div[k] = P.firm_div_rate * excess.max(0.0);
            st.f_cash[i] -= div[k];
        }
        // accounts: every works' dividend, before the owners' part is taken out of the list
        crate::accounts::note_dividends(&mut st.acct, &div);
        // owners: a works pays its landlords their part, and what is left in
        // `div` is the households'
        lord_div = crate::owners::dividends(st, P, &fi, &mut div);
        fdiv = bincount(&ft, &div, T);
    }
    let mut mdiv = vec![0.0; T];
    for t in 0..T {
        let mexcess = st.merch_cash[t] - P.merch_buffer_months * sales_value[t];
        mdiv[t] = if st.town_active[t] { P.merch_div_rate * mexcess.max(0.0) } else { 0.0 };
        st.merch_cash[t] -= mdiv[t];
    }
    let pop_total = pairwise_sum(&st.pop).max(1.0);
    // commons: a common fund in debt pays no dividend, and asks nobody for one
    let fund_div = 0.9 * crate::commons::fund_to_share(st, P);
    st.fund_cash -= fund_div;
    let m_tot = money_base;
    let issue = crate::money::rate(P) / 12.0 * m_tot;
    st.issued += issue;
    // state (docs/rules/state.md): the month's pay as it was banked, before the
    // dividends, the fund and the new money join it; the rate on pay is taken on it
    let pay_banked = if P.state.enabled { hh_inc.clone() } else { Vec::new() };
    // wants (docs/rules/wants.md, "The groups"): each purse is paid what its group
    // earned or owns. The hands' part of the works' dividends (nothing, where the
    // owners put up the works) and the common fund's dividend by head are theirs;
    // the merchants' dividends are the owners', who keep the shops; and the new
    // money goes to each group's purse as far as it holds money now (money.rs, `shares`)
    let (issue_hh, issue_lords) = crate::money::shares(st, issue);
    for t in 0..T {
        let popshare = st.pop[t] / pop_total;
        hh_inc[t] += fdiv[t] + fund_div * popshare + issue_hh[t];
    }
    // owners: the landlords' dividends of the works and the shops, and their part of
    // the new money, go into their income beside the month's rents (after the
    // port's count of the money, which they would otherwise enter)
    let mut to_lords = vec![0.0; T];
    for t in 0..T {
        to_lords[t] = lord_div.get(t).copied().unwrap_or(0.0) + mdiv[t] + issue_lords[t];
    }
    crate::owners::credit(st, &to_lords);
    // accounts: the month's incomes, before the purses are credited
    crate::accounts::close_month(st, &fi, &ft, &fm, &merch, &hh_inc, &fdiv, &mdiv, &lord_div, fund_div, &issue_hh, &issue_lords, pop_total);
    // state (docs/rules/state.md): the teachers paid, the rate on pay taken and
    // the pensions paid, between the treasury and the households' income
    crate::purse::month(st, P, &w, &pay_banked, &mut hh_inc);
    // the lorry (docs/rules/tasks.md, "The lorry's bill"): the lorries' part of the
    // month's carting pay goes into the hauliers' till, and what it need not keep
    // comes back out to the households
    crate::tasks::cart_till_close(st, P, cbuy.as_ref(), &mut hh_inc);

    for t in 0..T {
        st.hh_income[t] += hh_inc[t];
        st.hh_cash[t] += st.hh_income[t];
        st.lord_cash[t] += st.lord_income[t];
    }
    st.hh_income_prev = st.hh_income.clone();
    st.lord_income_prev = st.lord_income.clone();
    st.hh_income.iter_mut().for_each(|v| *v = 0.0);
    st.lord_income.iter_mut().for_each(|v| *v = 0.0);
    // money (docs/rules/money.md): what the merchants and the works still lack
    // they borrow of their towns' landlords and households, who now hold the
    // month's income
    for t in 0..T {
        if st.merch_cash[t] < 0.0 {
            crate::money::settle(st, C, P, crate::money::Holder::Merchants(t));
        }
    }
    for i in 0..st.F_count {
        if st.f_alive[i] && st.f_cash[i] < 0.0 {
            crate::money::settle(st, C, P, crate::money::Holder::Works(i));
        }
    }

    lap(&mut laps, Step::MonthDividends);
    // ---------------- bookkeeping for the year and for observers
    let S = C.S;
    let mut serv_deliv = Mat::zeros(T, S);
    for t in 0..T {
        let popd = st.pop[t].max(1.0);
        for s in 0..S {
            let mut acc = 0.0;
            for g in 0..G {
                acc += hh_got[(t, g)] * C.props[(g, s)];
            }
            serv_deliv[(t, s)] = acc / popd;
        }
    }
    // service 4 is implements, service 0 is food (as hard-coded in Python)
    st.food_ratio = rations;
    for t in 0..T {
        st.imp_pc[t] = 0.9 * st.imp_pc[t] + 0.1 * serv_deliv[(t, 4)];
        st.tools_mult[t] = 1.0 + P.tools_boost * (1.0 - m::exp(-st.imp_pc[t] / P.tools_scale));
        st.y_acc[t] += if subcost[t] > 0.0 { pc[t] / subcost[t].max(1e-12) } else { 0.0 };
        let fr = if st.town_active[t] { st.food_ratio[t] } else { 9.0 };
        st.food_min_acc[t] = st.food_min_acc[t].min(fr);
        st.wage_acc[t] += w[t];
        for g in 0..G {
            st.price_acc[(t, g)] += st.price[(t, g)];
            st.town_prod[(t, g)] += prod_TG[(t, g)];
        }
    }
    // births' watcher of house rent by town (docs/rules/births.md): the month's rent a
    // head in baskets added to the year's sum, read by nothing
    crate::ages::rent_month(st, P, &subcost, &urban_pay);
    st.fill = fill.clone();
    st.wage = w;
    st.subcost = subcost;
    let mut prod_g = vec![0.0; G];
    for t in 0..T {
        for g in 0..G {
            prod_g[g] += prod_TG[(t, g)];
        }
    }
    for g in 0..G {
        st.cumprod[g] += prod_g[g];
    }
    let mo = bincount(&fm, &q, C.M);
    for m in 0..C.M {
        st.method_Q[m] += mo[m];
    }
    st.ex_labor = Lex.clone();
    crate::mines::add_crews(st); // mines: the sinkers are hands at their workings
    // tasks: the land's work this month, and who stood at the ceiling
    if lbuy.is_some() || st.tasks.land_work.iter().any(|&v| v != 0.0) {
        crate::tasks::land_note(st, lbuy.as_ref().map(|b| &b.work[..]));
    }
    st.ex_out = Y.clone();
    st.f_labor.iter_mut().for_each(|v| *v = 0.0);
    for (k, &i) in fi.iter().enumerate() {
        st.f_labor[i] = labor_f[k];
    }
    let mut flow = vec![0.0; st.N];
    for u in 0..NE {
        // (joint: what is thrown away is not carried)
        flow[ex[u]] += Y[u] * crate::joint::revenue(st, &C.sector_outputs[sec[u]], et[u], |g| C.weight[g]);
    }
    for i in 0..NFI {
        let carried = match wt.get(i).filter(|tk| !tk.is_empty()) {
            Some(tk) => crate::joint::works_revenue(&C.method_outputs[fm[i]], tk, |g| C.weight[g]),
            None => crate::content::weight_of_run(C, &C.method_outputs[fm[i]]),
        };
        flow[fc[i]] += sum_of(i, &|g| use_f[(i, g)] * C.weight[g]) + q[i] * carried;
    }
    for c in 0..st.N {
        st.cell_flow[c] += flow[c];
    }

    let ex_labor_by_town = bincount(&et, &st.ex_labor, T);
    let firm_labor_by_town = bincount(&ft, &labor_f, T);
    let mut employment = ex_labor_by_town.clone();
    add_to(&mut employment, &firm_labor_by_town);
    // carting: carters are at work too
    crate::carting::count_carters(st, P, &mut employment);
    // canals: and so are the navvies
    crate::canals::count_navvies(st, P, &mut employment);
    // crossings: and so are the menders
    crate::crossings::count_menders(st, P, &mut employment);
    // state: and so are the teachers
    crate::purse::count_teachers(st, P, &mut employment);
    let mut heat_use = vec![0.0; NF];
    for i in 0..NFI {
        for k in 0..NF {
            heat_use[k] += q[i] * h[i] * hshare[(i, k)];
        }
    }
    st.month_stats = MonthStats {
        prod: prod_g,
        method_out: mo,
        hh_got: hh_got.clone(),
        lord_got: ledger.got((Buyer::Landlords, Trade::Day)).unwrap().clone(),
        hh_spend: pairwise_sum(&hh_spend),
        lord_spend: pairwise_sum(&lord_spend),
        urban_rent: pairwise_sum(&urban_pay),
        employment,
        ex_labor_by_town,
        firm_labor_by_town,
        ex_labor_by_sector: bincount(&sec, &st.ex_labor, NS),
        firm_labor_by_method: bincount(&fm, &labor_f, C.M),
        heat_use,
        supply,
    };
    // machines (docs/rules/machines.md): the machines standing move towards what was bought
    crate::machines::end_month(st, C, P);
    // tasks (docs/rules/tasks.md): each town's target at the month's wage and
    // prices, and each works' machines moved toward it and worn
    crate::tasks::end_month(st, C, P);
    lap(&mut laps, Step::MonthBookkeeping);
    ledger
}

/// The columns of `State::month_merchants`, which a probe asks for by setting
/// `State::watch_merchants` (examples/century_probe.rs). Each is a town's month,
/// in money, at the prices the month was traded at:
///
/// - `net`: the merchants' takings less what they paid out, as the books count
///   their income (`accounts`, `merchants_net`);
/// - `sales`: what the town's buyers paid them, of every kind; `at_price`: what
///   the buyers got, at the town's prices (the two differ where a works bought its
///   inputs below the town's price);
/// - `bought`: what they paid the town's land and works for their produce;
///   `made`: that produce at the town's prices (the gap is the merchants' spread);
/// - `sent`: what they carried out, at the town's prices; `brought_cost`: what
///   they paid for what they brought in, at the prices of the towns it came from;
///   `brought_value`: what they brought in, at this town's prices; `carriage`:
///   the carting and handling they paid on it;
/// - `spoiled`: what was lost of the stock left after the month's sales;
/// - `stock_open` and `stock_close`: the stock before the month's sales and after
///   its trade.
///
/// So that `net = spread * made + (brought_value - brought_cost - carriage)
/// - spoiled + (stock_open - stock_close) + (sales - at_price)`, less only what the
/// stock's floor at nothing makes up.
pub const MERCHANT_TERMS: [&str; 12] =
    ["net", "sales", "at_price", "bought", "made", "sent", "brought_cost", "brought_value", "carriage", "spoiled", "stock_open", "stock_close"];

/// What `merchants_month` is handed: the month's locals of `step_month`.
struct MerchantsMonth<'a> {
    net: &'a [f64],
    before_trade: &'a [f64],
    bought: &'a [f64],
    trade: &'a [[f64; 3]],
    bought_g: &'a [f64],
    trade_g: &'a [[f64; 2]],
    inv0: &'a Mat,
    sold: &'a Mat,
    made: &'a Mat,
    imports: &'a Mat,
    loss: &'a [f64],
}

/// The merchants' month by town into `st.month_merchants` ([`MERCHANT_TERMS`]),
/// for a probe; called only while `st.watch_merchants` is set. Reads, changes
/// nothing of the run.
fn merchants_month(st: &mut State, C: &Content, m: &MerchantsMonth) {
    let (T, G) = (st.price.rows, C.G);
    let mut out = Mat::zeros(T, MERCHANT_TERMS.len());
    for t in 0..T {
        let p = st.price.row(t);
        let mut v = [0.0; 12];
        v[0] = m.net[t];
        v[1] = m.before_trade[t] + m.bought[t];
        v[3] = m.bought[t];
        if let Some(&[sent, brought_cost, carriage]) = m.trade.get(t) {
            (v[5], v[6], v[8]) = (sent, brought_cost, carriage);
        }
        for g in 0..G {
            v[2] += p[g] * m.sold[(t, g)];
            v[4] += p[g] * m.made[(t, g)];
            v[7] += p[g] * m.imports[(t, g)];
            v[9] += p[g] * m.loss[g] * (m.inv0[(t, g)] - m.sold[(t, g)]);
            v[10] += p[g] * m.inv0[(t, g)];
            v[11] += p[g] * st.inv[(t, g)];
        }
        for (k, x) in v.into_iter().enumerate() {
            out[(t, k)] = x;
        }
    }
    st.month_merchants = out;
    // good by good over the island, where a good has no takings of its own: its
    // `net` and `sales` are what it sold at the towns' prices, less what was bought
    // and paid on its trade
    let mut by_good = Mat::zeros(G, MERCHANT_TERMS.len());
    for g in 0..G {
        let mut v = [0.0; 12];
        v[3] = m.bought_g[g];
        if let Some(&[brought_cost, carriage]) = m.trade_g.get(g) {
            (v[6], v[8]) = (brought_cost, carriage);
        }
        for t in 0..T {
            let p = st.price[(t, g)];
            v[2] += p * m.sold[(t, g)];
            v[4] += p * m.made[(t, g)];
                v[7] += p * m.imports[(t, g)];
            v[9] += p * m.loss[g] * (m.inv0[(t, g)] - m.sold[(t, g)]);
            v[10] += p * m.inv0[(t, g)];
            v[11] += p * st.inv[(t, g)];
        }
        // what was sent is what was brought, at the senders' prices
        v[5] = v[6];
        v[1] = v[2];
        v[0] = v[1] - v[3] + v[5] - v[6] - v[8];
        for (k, x) in v.into_iter().enumerate() {
            by_good[(g, k)] = x;
        }
    }
    st.month_merchants_goods = by_good;
}

fn add_to(a: &mut [f64], b: &[f64]) {
    for (x, y) in a.iter_mut().zip(b) {
        *x += y;
    }
}
