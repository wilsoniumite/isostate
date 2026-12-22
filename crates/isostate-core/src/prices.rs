//! The price rule of the goods the land gives, until the land's season
//! (docs/designs/supply.md, piece 4), and what every price shares: which goods
//! have a price where. `docs/rules/prices.md` has the account, the numbers and
//! what a sweep showed. A made good's price is the month's line's (line.rs).
//!
//! In the port a town's price of a good moved each month by how far the
//! merchants' stock was from two months of sales. The price was then the
//! running sum of past stock gaps, while the stock was the running sum of
//! past surpluses: two sums in a loop, which is a spring with almost no
//! friction. For the land's goods:
//!
//! - **The stock markup.** What the old rule moved becomes a slow *anchor*: the
//!   merchants' idea of what the good is worth, learnt from shortages and gluts
//!   that last. The price they ask stands above the anchor while their shelves
//!   are thin and below it while they are full, `anchor * exp(markup * gap)`,
//!   and moves toward that by at most 12 per cent a month. This is the friction
//!   the spring lacked ([`mark`]).
//! - **Merchants stop buying into a glut** of what the pits and quarries dig:
//!   all of it while their stock of the good is under `glut_months` of sales,
//!   less and less beyond that, and nothing more at `glut_stop_months`
//!   ([`take_at`], read by mines.rs, G). The works' own brake went with the
//!   line on 20 December 2026: a works runs as far as the line needs it.
//!
//! And a good that spoils carries no markup: its price is its anchor
//! ([`markup_for`]), and it is not stocked ([`unkept`]).
//!
//! Nothing here draws a random number.

use isostate_globe::m;
use serde::{Deserialize, Serialize};

use crate::content::Content;
use crate::params::Params;
use crate::state::State;

/// A price moves by at most this much (in logs) a month, as in the port's rule.
pub const MAX_STEP: f64 = 0.12;

/// Read through [`PriceSettings`], so that a setting that makes no sense on its
/// own is refused as it is read, by every road (a file, an override, the
/// sweep's `--set`, a params.json read back).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "PriceSettings")]
pub struct PriceParams {
    /// How far the price stands off its anchor: `anchor * exp(markup * gap)`,
    /// where the gap runs from 1 (no stock) through 0 (the target stock) to -1.
    /// 0 leaves the port's rule. It steadies prices between about 0.3 and 0.8;
    /// from 1 up the markup itself over-corrects (the hands that follow a price
    /// arrive half a year late), and at 2 the island swings harder than the port's.
    pub markup: f64,
    /// Merchants take all a works makes while the town's stock of its good is
    /// under this many months of sales and shipments. 0: they always take all.
    pub glut_months: f64,
    /// At this many months they take only `GLUT_FLOOR` of the works' capacity.
    /// It has to stand above [`brake_floor`], which two numbers of the port's
    /// set, and a setting that does not is refused where it is read ([`check`]).
    pub glut_stop_months: f64,
}

impl crate::params::Rule for PriceParams {}

impl Default for PriceParams {
    /// The game's merchants.
    fn default() -> PriceParams {
        PriceParams { markup: 0.5, glut_months: 4.0, glut_stop_months: 8.0 }
    }
}

/// The least share of a works' capacity merchants go on taking in the worst
/// glut: nothing. A setting, `glut_floor`, until stage 5 of the pass over the
/// rules: at 0.1, 0.25 and 0.5 it moved nothing beyond chance
/// (docs/probes/sens-prices.md at v0.6.0).
pub const GLUT_FLOOR: f64 = 0.0;

impl PriceParams {
    /// The game's merchants.
    pub fn game() -> PriceParams {
        PriceParams::default()
    }
}

/// [`PriceParams`] as written in a file, before it is checked. The same fields;
/// what is left out takes the default.
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PriceSettings {
    markup: f64,
    glut_months: f64,
    glut_stop_months: f64,
}

impl Default for PriceSettings {
    fn default() -> PriceSettings {
        let PriceParams { markup, glut_months, glut_stop_months } = PriceParams::default();
        PriceSettings { markup, glut_months, glut_stop_months }
    }
}

impl TryFrom<PriceSettings> for PriceParams {
    type Error = String;

    /// Refuse a setting that makes no sense whatever else is set, in one
    /// sentence that names it.
    fn try_from(s: PriceSettings) -> Result<PriceParams, String> {
        let PriceSettings { markup, glut_months, glut_stop_months } = s;
        for (name, x) in [("markup", markup), ("glut_months", glut_months), ("glut_stop_months", glut_stop_months)] {
            if !x.is_finite() {
                return Err(format!("prices.{name} is {x}, and it has to be an ordinary number"));
            }
        }
        if markup < 0.0 {
            return Err(format!("prices.markup is {markup}, and a negative markup asks more as the shelves fill, which wrecks the region's prices: give 0 (the port's rule) or more, 0.3 to 0.8 being where it steadies prices"));
        }
        if glut_months < 0.0 {
            return Err(format!("prices.glut_months is {glut_months}, and it has to be a number of months of stock, or 0 for merchants who always take all"));
        }
        if glut_months > 0.0 && glut_stop_months < glut_months {
            return Err(format!("prices.glut_stop_months is {glut_stop_months}, under glut_months ({glut_months}), and merchants cannot stop taking before they start to take less: give it glut_months or more (the same is a brake that drops from all to nothing at once)"));
        }
        Ok(PriceParams { markup, glut_months, glut_stop_months })
    }
}

/// The anchors start at the prices. Called wherever an anchor is about to be
/// read, so a state made by any road (a fresh island, a test's dump) has them
/// from its first month.
pub(crate) fn ensure_anchor(st: &mut State) {
    if st.price_anchor.rows != st.price.rows || st.price_anchor.cols != st.price.cols {
        st.price_anchor = st.price.clone();
    }
}

/// Next month's price of good `g` in town `t`, called from `econ::step_month`
/// in place of the port's rule.
///
/// `gap` is how far the stock is below its target (as a share of the larger of
/// the two) and `imbalance` this month's wanted against arriving goods, both as
/// the port's rule reads them; `lo_p` and `hi_p` are the floor and ceiling.
///
/// The anchor moves exactly as the port's price did. The price then goes toward
/// `anchor * exp(markup * gap)`. Read as a control loop, the port's rule is the
/// integral term alone and the markup adds the proportional one: with the stock
/// answering the price with elasticity e (supply and demand together), the
/// damping ratio is `markup / 2 * sqrt(e / (price_target_months * price_speed))`,
/// about 0.65 for iron and 1.7 for grain at a markup of 0.5, against 0.1 before.
///
/// `decay` is the share of the good's stock that spoils in a month (the content's
/// rate, as `tree::decay` gives it), which decides whether it carries a markup ([`markup_for`]).
#[allow(clippy::too_many_arguments)]
pub fn mark(st: &mut State, P: &Params, t: usize, g: usize, gap: f64, imbalance: f64, lo_p: f64, hi_p: f64, decay: f64) {
    ensure_anchor(st);
    let a0 = st.price_anchor[(t, g)];
    let a = (a0 * m::exp((P.price_speed * gap + P.price_flow * imbalance).clamp(-MAX_STEP, MAX_STEP))).clamp(lo_p, hi_p);
    st.price_anchor[(t, g)] = a;
    let p0 = st.price[(t, g)];
    let want = a * m::exp(markup_for(&P.prices, decay) * gap);
    let newp = p0 * m::exp(m::ln(want / p0).clamp(-MAX_STEP, MAX_STEP));
    st.price[(t, g)] = newp.clamp(lo_p, hi_p);
    #[cfg(feature = "caps-count")]
    {
        // (weighed by what the town asks for, at its price)
        let asked = if st.requests.rows > t && st.requests.cols > g { st.requests[(t, g)] * st.price[(t, g)] } else { 0.0 };
        let push = P.price_speed * gap + P.price_flow * imbalance;
        let raw = a0 * m::exp(push.clamp(-MAX_STEP, MAX_STEP));
        crate::caps!(AnchorStep, g, 1.0, m::exp(push.abs()), m::exp(push.abs().min(MAX_STEP)));
        crate::caps!(PriceStep, g, asked, m::exp(m::ln(want / p0).abs()), m::exp(m::ln(want / p0).abs().min(MAX_STEP)));
        crate::caps!(PriceTop, g, asked, raw.max(newp).max(st.price[(t, g)]), if raw.max(newp) > hi_p { hi_p } else { raw.max(newp).max(st.price[(t, g)]) });
        crate::caps!(PriceBottom, g, asked, raw.min(newp).min(st.price[(t, g)]), if raw.min(newp) < lo_p { lo_p } else { raw.min(newp).min(st.price[(t, g)]) });
        if raw > hi_p {
            crate::caps::push(t, g, m::ln(raw / hi_p));
        }
    }
}

/// A good spoils when more than this share of a stock of it is lost in a month.
/// Merchants who hold the two months of sales they aim at (`price_target_months`)
/// lose a fifth of it or more to spoiling, which is no longer a stock that can be
/// held. Under the game's content that is services alone (half a month); grain
/// loses 0.03 and every other good a hundredth or less. Under the production tree's
/// content (the tree's, then on its branch) town gas is the other (0.15, and not
/// traded between towns), and building work at exactly 0.1 is not one.
pub const SPOILS: f64 = 0.1;

/// The markup a good's price stands off its anchor by: the merchants' `markup`,
/// or none for a good that spoils ([`SPOILS`]).
///
/// The stock markup reads the shelves, and on a good that halves every month the
/// shelves swing from empty to glut every three months: thin shelves mark the
/// price up, the trade rule ships on the price of the moment and sends seven
/// months of the good at once, and what is not sold rots at the merchants' cost.
/// Towns that make no services of their own and bring them in lost that way for
/// a century, and the island's merchants came to owe half its money by 1900
/// (docs/probes/tr-loose-a.md at v0.6.0, section 1). With no markup the price is the
/// anchor, which still learns from shortages and gluts that last.
pub fn markup_for(pp: &PriceParams, decay: f64) -> f64 {
    if decay > SPOILS { 0.0 } else { pp.markup }
}

/// A good that spoils ([`SPOILS`]: services, town gas) is held as a good that
/// does not keep (`tree::month_loss`, `tree::price_gap`): its price moves on the
/// month's asking against its making, and what is not sold in the month is lost
/// at its end, as electricity's is (docs/rules/prices.md). A service cannot be
/// stored, and shelves of what halves each month are shelves of rot.
pub fn unkept(decay: f64) -> bool {
    decay > SPOILS
}

/// A new town takes its mother town's anchors along with her prices
/// (`people::found_towns`); without them it would start from a stale idea of
/// what things are worth.
///
/// And its people go on expecting what they have been getting (`pexp`, the
/// prices farms and pits hire on): the mother town's expected price less the
/// carriage from the new town's site to her, which is what a load from here
/// fetched the day before. So nobody's net price moves on the day the town is
/// founded; from then on its own market finds its own prices and what people
/// expect follows them.
///
/// The port leaves a town that is not yet founded expecting the prices of
/// 1750. That does little harm to a town founded in 1753. A town founded in
/// 1888, on an island where the machines have made grain three times cheaper,
/// expected 1750's grain price, asked for thirty-five times the hands it had
/// and paid them out of the landlords' purse: the wage doubled month after
/// month and the island's prices quadrupled in five years (seed 6, found
/// when the machines were merged; docs/rules/prices.md, "A new town's
/// prices").
pub fn found_town(st: &mut State, C: &Content, P: &Params, n: usize, donor: usize, site: usize) {
    ensure_anchor(st);
    let far = if st.dcatch[site].is_finite() { st.dcatch[site] } else { 0.0 };
    for g in 0..st.price.cols {
        st.price_anchor[(n, g)] = st.price_anchor[(donor, g)];
        let carriage = crate::carriage::freight_at(st, P, donor) * C.weight[g] * far;
        st.pexp[(n, g)] = (st.pexp[(donor, g)] - carriage).max(crate::longrun::floor(st, P, C, g));
    }
}

/// A price that something other than the market's own rule has just set takes
/// its anchor with it. `people` does this once a year: a district that changes
/// market brings the prices it was used to (`peopling::move_with_cells`), and
/// town `t`'s price of good `g`, which was `was`, becomes an average of its own
/// and the newcomers'. The anchor moves in the same proportion, so the price
/// stands as far above or below it as it did. That distance is the merchants'
/// stock speaking, and the stock is what it was (a new town's is its share of
/// its mother town's, as many months of sales as hers).
///
/// Without this the new price would be walked back toward the old anchor at 12
/// per cent a month: for a new town, toward what the mother town thought the
/// good was worth, which is the mistake the average was made to avoid.
pub fn anchor_follows(st: &mut State, C: &Content, P: &Params, t: usize, g: usize, was: f64) {
    if !(was > 0.0) {
        return;
    }
    ensure_anchor(st);
    let (lo, hi) = (crate::longrun::floor(st, P, C, g), crate::longrun::ceiling_at(st, P, C, t, g));
    st.price_anchor[(t, g)] = (st.price_anchor[(t, g)] * st.price[(t, g)] / was).clamp(lo, hi);
}

/// The stock, in months of sales and shipments, at or under which the brake on
/// a glut must not yet be fully on. It leans on two numbers the brake does not
/// own. Merchants mean to hold `price_target_months` of a good (2), so a brake
/// that is full on by then falls on every trade: from 0.5 to 0.6 months every
/// works is on short time for ever (docs/rules/prices.md). And a town may ship
/// at most `trade_cap` of its stock a month (0.3), so a town that only ships a
/// good never holds less than `1 / trade_cap` months of it (3.3), and a brake
/// full on by then falls on every exporter. The brake may start below the floor,
/// as long as it is still easing off there: from 0.5 to 40 months, and from 2
/// to 8, measure as well as the game's 4 to 8 (docs/rules/prices.md,
/// docs/probes/sens-prices.md at v0.6.0). Whoever moves either number moves this floor
/// with it, and [`check`] refuses a `glut_stop_months` left at or under it.
pub fn brake_floor(P: &Params) -> f64 {
    let ships = if P.trade_cap > 0.0 { 1.0 / P.trade_cap } else { 0.0 };
    P.price_target_months.max(ships)
}

/// Settings of the merchants' prices that cannot be run with the rest of the
/// parameters, refused in one sentence that names the setting. Called by
/// `Params::check` wherever parameters are read from a file or an override; a
/// `Params` built in code is not checked, so a test may still try a brake that
/// bites where the game's never would.
pub fn check(P: &Params) -> Result<(), String> {
    let pp = &P.prices;
    if pp.glut_months == 0.0 {
        return Ok(());
    }
    let floor = brake_floor(P);
    if !(pp.glut_stop_months > floor) {
        return Err(format!(
            "prices.glut_stop_months is {}, and the brake on a glut must still be easing off above {} months of stock, the larger of price_target_months ({}) and the stock a town that only ships holds at a trade_cap of {} (1 / trade_cap): raise glut_stop_months with them",
            pp.glut_stop_months,
            short(floor),
            P.price_target_months,
            P.trade_cap
        ));
    }
    Ok(())
}

/// A number worked out, as a person would write it: at most two decimals, none
/// trailing. (Settings are written as they were given.)
fn short(x: f64) -> String {
    let s = format!("{x:.2}");
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}

/// The share of capacity merchants will take at a stock of `stock` against
/// smoothed monthly sales and shipments of `outflow`: 1 up to `glut_months` of
/// sales, falling in a straight line to `GLUT_FLOOR` at `glut_stop_months`.
/// A stock nobody is buying from at all counts as the worst glut; no stock is
/// no glut.
pub fn take_at(pp: &PriceParams, stock: f64, outflow: f64) -> f64 {
    if stock <= 0.0 {
        return 1.0;
    }
    let months = stock / outflow.max(1e-12);
    let width = (pp.glut_stop_months - pp.glut_months).max(1e-9);
    (1.0 - (months - pp.glut_months) / width).clamp(GLUT_FLOOR, 1.0)
}

/// The month's imbalance as the price rule reads it (`econ::step_month`,
/// "prices respond"): a glut whole, and a shortage only as far as the town's
/// merchants are taking what the makers bring ([`take_at`] at this stock and
/// these sales and shipments).
///
/// The imbalance is the month's asking against what arrived. Past
/// `glut_months` of stock the merchants turn the makers away, and what they
/// turn away does not arrive: read whole, a glut locks. On a shelf of two
/// years' sales the brake takes nothing, nothing arrives, every ask is sold off
/// the shelf, and the imbalance reads a shortage as great as there can be (1).
/// `price_flow` (0.08) then outweighs `price_speed` on the deepest glut (0.03),
/// and the anchor climbs about five per cent a month to the ceiling. Tool steel
/// on planet 1 stood so at 350 to 900 times its reckoned cost for up to a
/// century (docs/rules/prices.md, "The brake is no shortage"). A shortage
/// the merchants made by refusing the makers is none, so it is read only in
/// the share they take: all of it under `glut_months`, none from
/// `glut_stop_months`, and in a line between, as the brake itself goes. A
/// crumb of stock (`UNIT_CRUMB`) is no glut, and a town with no brake turns
/// nobody away.
pub fn read_imbalance(pp: &PriceParams, imbalance: f64, stock: f64, outflow: f64) -> f64 {
    if !(imbalance > 0.0) || !(pp.glut_months > 0.0) || stock < UNIT_CRUMB {
        return imbalance;
    }
    imbalance * take_at(pp, stock, outflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merchants_take_all_until_the_stock_is_long() {
        let pp = PriceParams::game();
        assert_eq!(take_at(&pp, 0.0, 0.0), 1.0, "no stock is no glut, even where nothing sells yet");
        assert_eq!(take_at(&pp, 300.0, 100.0), 1.0);
        assert_eq!(take_at(&pp, 400.0, 100.0), 1.0);
        assert!((take_at(&pp, 600.0, 100.0) - 0.5).abs() < 1e-12);
        assert_eq!(take_at(&pp, 800.0, 100.0), GLUT_FLOOR);
        assert_eq!(take_at(&pp, 5000.0, 100.0), GLUT_FLOOR);
        assert_eq!(take_at(&pp, 5.0, 0.0), GLUT_FLOOR, "a stock nobody buys from is the worst glut");
        // never rising with the stock
        let mut last = 1.0;
        for k in 0..200 {
            let v = take_at(&pp, k as f64 * 10.0, 100.0);
            assert!(v <= last && (0.0..=1.0).contains(&v));
            last = v;
        }
    }

    /// The frozen town's numbers (island 8, town 10, 1962, before the crumb):
    /// two hundredths of a unit of building work on the shelves, sales of
    /// 1.5e-8 a month, against a builder that makes a hundred a month. A crumb,
    /// and no glut; a stock of a month's make that nobody buys is still one.
    /// Wilport's tool steel in 1860 (planet 1, settled): 5.1 on the shelf
    /// against 0.2 of sales a month, its works braked to nothing, 0.15 asked
    /// and all of it sold off the shelf: against what arrived, a full
    /// shortage, which the brake made.
    #[test]
    fn the_brake_is_no_shortage() {
        let pp = PriceParams::game();
        assert_eq!(read_imbalance(&pp, 1.0, 5.12, 0.204), 0.0, "past glut_stop_months the shortage is the brake's");
        assert!((read_imbalance(&pp, 1.0, 6.0, 1.0) - 0.5).abs() < 1e-12, "halfway along the brake, half of it");
        assert_eq!(read_imbalance(&pp, 0.4, 3.0, 1.0), 0.4, "under glut_months it is read whole");
        assert_eq!(read_imbalance(&pp, -0.7, 50.0, 1.0), -0.7, "a glut is read whole");
        assert_eq!(read_imbalance(&pp, 1.0, 0.005, 0.0), 1.0, "a crumb of stock is no glut");
        let none = PriceParams { glut_months: 0.0, ..PriceParams::game() };
        assert_eq!(read_imbalance(&none, 1.0, 50.0, 0.2), 1.0, "with no brake nobody is turned away");
    }

    #[test]
    fn an_anchor_follows_a_price_set_from_outside() {
        let C = crate::default_content();
        let P = crate::default_params();
        let base = C.base_price[0];
        let mut st = State { price: crate::mat::Mat::filled(2, C.G, base), price_anchor: crate::mat::Mat::filled(2, C.G, 1.25 * base), ..State::default() };
        // town 1's price of good 0 is set a fifth lower by a district that came over
        st.price[(1, 0)] = 0.8 * base;
        anchor_follows(&mut st, &C, &P, 1, 0, base);
        assert!((st.price_anchor[(1, 0)] - base).abs() < 1e-12, "the anchor went a fifth lower with it");
        assert!((st.price[(1, 0)] / st.price_anchor[(1, 0)] - 0.8).abs() < 1e-12, "and the price stands off it as it did");
        assert_eq!(st.price_anchor[(0, 0)], 1.25 * base, "no other town's moved");
        assert_eq!(st.price_anchor[(1, 1)], 1.25 * base, "nor any other good's");
        // never past the floor and ceiling prices keep to
        st.price[(1, 0)] = P.price_ceiling * base;
        anchor_follows(&mut st, &C, &P, 1, 0, 0.8 * base);
        assert_eq!(st.price_anchor[(1, 0)], P.price_ceiling * base);
    }

    /// Nonsense settings are refused as they are read, each in one sentence
    /// naming it; sense, the edges included, is read as written.
    #[test]
    fn nonsense_settings_are_refused_where_they_are_read() {
        let read = |text: &str| crate::default_params().with_toml_overrides(text);
        for (text, name) in [
            ("prices = { markup = -0.5 }", "prices.markup is -0.5"),
            ("prices = { glut_months = -1.0 }", "prices.glut_months is -1"),
            ("prices = { glut_stop_months = 3.0 }", "prices.glut_stop_months is 3"),
        ] {
            let err = read(text).expect_err(text);
            assert!(err.contains(name), "{text}: {err}");
            assert_eq!(err.matches(". ").count(), 0, "{text}: more than one sentence: {err}");
        }
        // a number that is
        // not one (TOML can write it; it reaches the struct only when TOML is read
        // straight into the parameters, as here: a --params file goes by way of
        // JSON, which has no such numbers, and is refused there as "invalid type: null")
        assert!(crate::default_params().with_json_overrides(r#"{"prices": {"markup": -1}}"#).is_err());
        let err = crate::Params::from_toml_str("[prices]\nmarkup = nan\n").expect_err("a markup that is not a number");
        assert!(err.contains("prices.markup is NaN, and it has to be an ordinary number"), "{err}");
        let err = crate::Params::from_toml_str("[prices]\nglut_stop_months = inf\n").expect_err("a brake that never stops");
        assert!(err.contains("prices.glut_stop_months is inf, and it has to be an ordinary number"), "{err}");
        // the sweep's own reader meets the same refusal
        let err = crate::params::set_field(&crate::default_params(), "prices.markup", &serde_json::json!(-1.0)).expect_err("a negative markup by --set");
        assert!(err.contains("prices.markup is -1"), "{err}");
        // the edges are sense: no markup, a brake that is off, a cliff at the start
        for text in ["prices = { markup = 0.0 }", "prices = { glut_months = 0.0, glut_stop_months = 0.0 }", "prices = { glut_stop_months = 4.0 }"] {
            read(text).unwrap_or_else(|e| panic!("{text}: {e}"));
        }
        // and what is written is what is read, with the rest the game's
        let p = read("prices = { markup = 0.8 }").unwrap().prices;
        assert_eq!(p, PriceParams { markup: 0.8, ..PriceParams::game() });
        // the numbers go out and come back unchanged
        let mut Pd = crate::default_params();
        Pd.prices = PriceParams::default();
        for P in [Pd, crate::default_params()] {
            let back: crate::Params = serde_json::from_value(serde_json::to_value(&P).unwrap()).unwrap();
            assert_eq!(back.prices, P.prices);
        }
    }

    #[test]
    fn a_good_that_spoils_carries_no_markup() {
        let on = PriceParams::game();
        assert_eq!(markup_for(&on, 0.5), 0.0, "services");
        assert_eq!(markup_for(&on, 0.15), 0.0);
        assert_eq!(markup_for(&on, SPOILS), on.markup, "at a tenth a month a good still keeps");
        assert_eq!(markup_for(&on, 0.03), on.markup, "grain");
        assert_eq!(markup_for(&on, 0.002), on.markup);
        assert!(unkept(0.5) && !unkept(SPOILS) && !unkept(0.03));
    }
}

// ---------------------------------------------------------------- no price without a maker
//
// docs/rules/prices.md, "No price without a maker": a good that no method a town
// knows can make, that the land does not give (a mine's ore where the region
// holds none of its ground) and that nobody holds has no
// price there. It is not in the households' choice nor among a works' fuels, no
// works is proposed that would need it, its price does not move, and no screen
// shows one. A good carried between towns has a price in every town if it has
// one in any, since the merchants could bring it.
//
// A maker is one that can get what it needs. A method a town knows makes its
// goods there only where every good of its run and its plant has a price in the
// town, and a fuel if it burns any (`can_source`, the test entry already made
// of a plan); a hand, where the goods it buys have. Until 21 December 2026 a
// method known was a maker whatever it needed: zinc had a price wherever its
// works on zinc ore were known, on a planet with no such ore, so brass had one,
// and works of slide rules, water frames and phonographs were founded to wait
// for brass that nobody could make (1,098 slide-rule works without a hand on
// planet 7's half start in 1900, docs/DEVLOG.md of that day).

/// Whether a maker that needs the goods `needs`, and burns fuel if `burns`,
/// can get them where the goods of `row` have a price.
fn can_get(C: &Content, row: &[bool], needs: &[usize], burns: bool) -> bool {
    needs.iter().all(|&g| row[g]) && (!burns || C.fuel_goods.iter().any(|&g| row[g]))
}

/// Whether each good has a price in each town, by town and then good (`t * G + g`).
pub fn priced(st: &State, C: &Content) -> Vec<bool> {
    let (T, G) = (st.price.rows, C.G);
    // what the land gives, it gives in every town; a mine gives only where the
    // region holds its ground (goods.md, piece 4): an ore of a ground the planet
    // laid none of here has no maker, nor a crop no square's year fits, nor
    // fish where no water holds any (piece 5)
    let mut land = vec![false; G];
    for (s, outs) in C.sector_outputs.iter().enumerate() {
        let field = &C.sector_field[s];
        let any = |f: Option<&[f64]>| f.is_some_and(|f| f.iter().any(|&v| v > 0.0));
        if (crate::world::is_ground(field) && !any(st.world.ore_field(field))) || ((crate::world::is_crop(field) || field == crate::world::FISH) && !any(st.world.field(field))) {
            continue;
        }
        for &(g, _) in outs {
            land[g] = true;
        }
    }
    // what each method needs to run and to be built, and each hand to work
    let needs: Vec<Vec<usize>> = (0..C.M).map(|m| (0..G).filter(|&g| C.m_in[(m, g)] > 0.0 || C.m_cap[(m, g)] > 0.0).collect()).collect();
    // a good a hand can make at home has a maker in every town (docs/designs/supply.md)
    let year = crate::line::year_of(st, C);
    let hands: Vec<(usize, Vec<usize>, bool)> = (0..G)
        .filter(|&g| crate::line::hand_can(C, st, g, year))
        .map(|g| {
            let h = crate::line::hand_of(C, g).expect("a hand that can has a way");
            (g, h.inputs.iter().map(|x| x.0).collect(), h.heat > 0.0)
        })
        .collect();
    let known: Vec<Vec<usize>> = (0..T).map(|t| (0..C.M).filter(|&m| st.know[(t, m)] > crate::prices::KNOWN).collect()).collect();
    let traded: Vec<usize> = (0..G).filter(|&g| C.traded.get(g).copied().unwrap_or(true)).collect();
    // every method known and every hand begins as a maker; those that cannot get
    // what they need are taken away, and the goods only they made with them, until
    // none goes. (Taken away, not added from nothing: makers that need each
    // other's goods, the furnace whose plant is of iron, keep each other.)
    let mut makes: Vec<Vec<bool>> = known.iter().map(|ms| vec![true; ms.len()]).collect();
    let mut works: Vec<Vec<bool>> = (0..T).map(|_| vec![true; hands.len()]).collect();
    loop {
        let mut out = vec![false; T * G];
        for t in 0..T {
            let row = &mut out[t * G..(t + 1) * G];
            for g in 0..G {
                row[g] = land[g] || st.inv[(t, g)] > 0.0;
            }
            for (i, &m) in known[t].iter().enumerate() {
                if makes[t][i] {
                    for &(g, _) in &C.method_outputs[m] {
                        row[g] = true;
                    }
                }
            }
            for (i, h) in hands.iter().enumerate() {
                if works[t][i] {
                    row[h.0] = true;
                }
            }
        }
        for &g in &traded {
            let anywhere = (0..T).any(|t| st.town_active[t] && out[t * G + g]);
            for t in 0..T {
                out[t * G + g] = anywhere;
            }
        }
        let mut gone = false;
        for t in 0..T {
            let row = &out[t * G..(t + 1) * G];
            for (i, &m) in known[t].iter().enumerate() {
                if makes[t][i] && !can_get(C, row, &needs[m], C.m_heat[m] > 0.0) {
                    makes[t][i] = false;
                    gone = true;
                }
            }
            for (i, h) in hands.iter().enumerate() {
                if works[t][i] && !can_get(C, row, &h.1, h.2) {
                    works[t][i] = false;
                    gone = true;
                }
            }
        }
        if !gone {
            return out;
        }
    }
}

/// A quantity of a good smaller than this, in its own units, is a crumb, and
/// the price rule reads it as nothing (docs/rules/prices.md, "A crumb is no
/// shortage"): asked, sold, brought, held or aimed at. Under the logit of the
/// households' choice every good with a price is asked for, and a good that
/// stands dear is asked for in millionths of a unit; read as a share, a
/// millionth asked against nothing brought is a full shortage, and the price
/// climbed a step a month to its ceiling on it. Picked by hand: a hundredth of
/// a unit, as the glut brake's crumb is a hundredth of a works' month.
pub const UNIT_CRUMB: f64 = 0.01;

/// How much of a method a town must know before it counts as known there: the
/// same as entry asks before it proposes a works of it.
pub const KNOWN: f64 = 0.02;

/// Whether good `g` has a price in town `t` (`State::priced`; every good has
/// one in a state that has not yet been through a month).
pub fn has_price(st: &State, t: usize, g: usize) -> bool {
    st.priced.get(t * st.price.cols + g).copied().unwrap_or(true)
}

/// The prices as a buyer sees them: the town's price, or none (infinitely dear)
/// for a good that has none there. The households' choice and the works' fuels
/// read these, and a good that is infinitely dear is left out of both.
pub fn offered(st: &State) -> crate::mat::Mat {
    let mut p = st.price.clone();
    if st.priced.len() == p.data.len() {
        for (x, &ok) in p.data.iter_mut().zip(&st.priced) {
            if !ok {
                *x = f64::INFINITY;
            }
        }
    }
    p
}

/// Whether a works of method `m` could be built and run in town `t`: every
/// good of its plant and its inputs has a price there, and so has a fuel if
/// it burns any.
pub fn can_source(st: &State, C: &Content, t: usize, m: usize) -> bool {
    if st.priced.is_empty() {
        return true;
    }
    for g in 0..C.G {
        if (C.m_in[(m, g)] > 0.0 || C.m_cap[(m, g)] > 0.0) && !has_price(st, t, g) {
            return false;
        }
    }
    C.m_heat[m] <= 0.0 || C.fuel_goods.iter().any(|&g| has_price(st, t, g))
}

/// A good with no price in a town is held, inside the core, at its ceiling
/// (`longrun::ceiling`), with its anchor and the price people expect: the parts
/// of the core that choose by `st.price` and do not read `State::priced` (the
/// machines for tasks, the land's machines, the lorries, a works' plant) then
/// pass it by as they passed by the goods that opened dear. Nobody pays it,
/// since nobody holds the good, and no screen shows it.
pub fn hold_unpriced(st: &mut State, C: &Content, P: &Params) {
    let G = C.G;
    if st.priced.len() != st.price.data.len() {
        return;
    }
    crate::prices::ensure_anchor(st);
    for g in 0..G {
        let hi = crate::longrun::ceiling(st, P, C, g);
        for t in 0..st.price.rows {
            if !st.priced[t * G + g] {
                #[cfg(feature = "caps-count")]
                if st.town_active[t] {
                    crate::caps!(HeldUnpriced, g, 1.0, 1.0, if st.requests.rows > t && st.requests[(t, g)] > UNIT_CRUMB { 0.5 } else { 1.0 });
                }
                st.price[(t, g)] = hi;
                st.price_anchor[(t, g)] = hi;
                st.pexp[(t, g)] = hi;
            }
        }
    }
}

/// The goods that have a price in town `t` this month and had none the month
/// before open at what their cheapest known maker there would ask: a run's
/// inputs, heat and hands at the town's prices and wage, over what the run
/// makes of the good, less what it makes of others. A good that is only held
/// (brought in, or left over), or whose maker wants a good with no price, opens
/// at its base price.
pub fn open_new(st: &mut State, C: &Content, P: &Params, was: &[bool]) {
    let G = C.G;
    if was.len() != st.priced.len() || st.priced.len() != st.price.data.len() {
        return;
    }
    let fuels = &C.fuel_goods;
    let made = crate::line::made_goods(C);
    for t in 0..st.price.rows {
        for g in 0..G {
            let k = t * G + g;
            if was[k] || !st.priced[k] {
                continue;
            }
            let mut best = f64::INFINITY;
            for m in (0..C.M).filter(|&m| st.know[(t, m)] > KNOWN) {
                let Some(&(_, y)) = C.method_outputs[m].iter().find(|o| o.0 == g) else { continue };
                if !(y > 0.0) {
                    continue;
                }
                let k_m = st.know[(t, m)];
                let prod = st.method_A[m] * (0.5 + 0.5 * k_m);
                let (a, h, l) = crate::econ::firm_coefficients(C, &[m], &[C.m_K0[m]], &[prod]);
                let ok = |x: usize| st.priced[t * G + x];
                let mut cost = 0.0;
                for x in (0..G).filter(|&x| a[(0, x)] > 0.0) {
                    if !ok(x) {
                        cost = f64::INFINITY;
                    }
                    cost += a[(0, x)] * st.price[(t, x)];
                }
                if h[0] > 0.0 {
                    let heat = fuels.iter().filter(|&&f| ok(f) && C.heat[f] > 0.0).map(|&f| st.price[(t, f)] / C.heat[f]).fold(f64::INFINITY, f64::min);
                    cost += h[0] * heat;
                }
                cost += l[0] * st.wage[t];
                let others: f64 = C.method_outputs[m].iter().filter(|o| o.0 != g && ok(o.0)).map(|&(x, yx)| yx * st.price[(t, x)]).sum();
                let unit = (cost - others) / y;
                if unit.is_finite() && unit > 0.0 && unit < best {
                    best = unit;
                }
            }
            // a good only held, or whose maker here wants what has no price, opens at
            // its base price: never at the ceiling it was held at while it had none
            let best = if best.is_finite() { best } else { C.base_price[g] };
            {
                // (within the long run's bounds, which every price keeps)
                let hi = crate::longrun::ceiling(st, P, C, g);
                #[cfg(feature = "caps-count")]
                let asked = best;
                let best = best.clamp(crate::longrun::floor(st, P, C, g), hi);
                crate::caps!(OpenAt, g, 1.0, asked, best);
                // the months of the year so far it had none stood at the ceiling in
                // the year's sum of prices (`price_acc`, the year's mean `pbar`): they
                // are counted at the price it opens at, so that the year's mean is no
                // ceiling's either
                if st.price_acc.data.len() == st.price.data.len() && hi > 0.0 {
                    st.price_acc[(t, g)] *= best / hi;
                }
                st.price[(t, g)] = best;
                if st.price_anchor.data.len() == st.price.data.len() {
                    st.price_anchor[(t, g)] = best;
                }
                st.pexp[(t, g)] = best;
            }
            // a made fuel that has a price here for the first time is not yet to be had: a
            // burner counts on none of it until the town is seen to get some (`line::fuels_had`,
            // learned from what the town's buyers ask and get, or from the merchants' shelf)
            if C.heat[g] > 0.0 && made[g] && st.line_was.land_expect.len() == st.price.data.len() {
                st.line_was.land_expect[k] = 0.0;
            }
        }
    }
}
