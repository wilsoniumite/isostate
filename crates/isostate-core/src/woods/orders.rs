//! A town places one order with its woodcutters before they seek hands.
//! The ceiling applies to desired work. Hands carried from last month
//! can still cut more than ordered, and every load cut is paid for.

use isostate_globe::m;

use crate::{content::Content, far::Hiring, params::Params, state::State, tasks::LandMonth};

/// When the wage search has to visit the units one at a time, apply
/// exactly the same bound as on the town's sum. Where it binds, desired
/// hours are constant as the wage moves.
pub(crate) fn limited(z: f64, x_pow: f64, hands: f64, want: f64, slope: f64) -> (f64, f64) {
    if z.is_finite() {
        let cap = x_pow * hands * z;
        if cap < want {
            return (cap, 0.0);
        }
    }
    (want, slope)
}

/// For the units still responding to the wage, let z = cost^(-1/alpha).
/// Each plot wants x_pow * z hours before the journey. Its yield therefore
/// scales as z^(1-alpha), with the same exponent and z across the town.
/// At the order, limit z once for the sector. No wage or payment changes
/// here. A plot at its physical yield ceiling already asks for fixed work.
#[derive(Default)]
struct Market {
    responsive: f64,
    fixed: f64,
}

impl Market {
    /// Give fixed claims their share first. When even those exceed the
    /// order, they work short time together. Both limits are in work.
    fn limits(&self, order: f64, alpha: f64) -> (f64, f64) {
        let exponent = 1.0 / (1.0 - alpha);
        let z = if self.responsive > 0.0 { m::powf((order - self.fixed).max(0.0) / self.responsive, exponent) } else { f64::INFINITY };
        let fixed_share = if self.fixed > order { m::powf(order / self.fixed, exponent) } else { 1.0 };
        (z, fixed_share)
    }
}

/// Maximum z by town. The first experiment covers one stored product of
/// one land sector. Joint products keep their own merchants' rule.
#[allow(clippy::too_many_arguments)]
pub(crate) fn limits(st: &State, c: &Content, p: &Params, town: &[usize], sector: &[usize], area: &[f64], a: &[f64], cover: &[f64], x_pow: &[f64], far: Option<&Hiring>, land: Option<&mut LandMonth>) -> Vec<f64> {
    let pp = &p.prices;
    if !(p.woods.orders && pp.enabled && pp.glut_months > 0.0) {
        return Vec::new();
    }
    let s = st.forestry_sector;
    let Some(&[(good, units)]) = c.sector_outputs.get(s).map(Vec::as_slice) else { return Vec::new() };
    if crate::tree::stock_target(c, p, good, 1.0).is_none() {
        return Vec::new();
    }
    let alpha = c.sector_alpha[s];
    let mut markets: Vec<_> = (0..st.T_max).map(|_| Market::default()).collect();
    for (u, &k) in sector.iter().enumerate() {
        if k != s {
            continue;
        }
        let y = |work: f64| units * a[u] * cover[u] * area[u] * m::powf(work / area[u], 1.0 - alpha);
        let market = &mut markets[town[u]];
        if let Some(l) = land.as_ref().filter(|l| l.capped[u]) {
            market.fixed += y(l.cap_work[u]);
        } else {
            market.responsive += y(x_pow[u] / far.map_or(1.0, |h| h.far[u]));
        }
    }
    let (z, fixed): (Vec<_>, Vec<_>) = markets.iter().enumerate().map(|(t, market)| market.limits(crate::mines::order(st, pp, t, good), alpha)).unzip();
    if let Some(l) = land.filter(|_| fixed.iter().any(|&v| v < 1.0)) {
        for (u, &k) in sector.iter().enumerate() {
            if k == s && l.capped[u] {
                l.cap_work[u] *= fixed[town[u]];
            }
        }
    }
    z
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{mat::Mat, params::default_params};

    fn setup() -> (State, Content, Params) {
        let mut p = default_params();
        p.woods.orders = true;
        let mut c = crate::content::default_content();
        let s = c.sector_name.iter().position(|v| v == "forestry").unwrap();
        c.sector_alpha[s] = 0.5;
        let st = State {
            T_max: 2,
            forestry_sector: s,
            inv: Mat::zeros(2, c.G),
            requests: Mat::zeros(2, c.G),
            outflow: Mat::zeros(2, c.G),
            ..State::default()
        };
        (st, c, p)
    }

    #[test]
    fn wood_orders_count_new_buyers_even_without_a_sale_and_keep_export_customers() {
        let (mut st, c, p) = setup();
        let s = st.forestry_sector;
        let g = c.sector_good[s];
        assert_eq!(crate::mines::order(&st, &p.prices, 0, g), 0.0);
        st.requests[(0, g)] = 2.0;
        // Two orders and room for four months of them on the shelves.
        assert_eq!(crate::mines::order(&st, &p.prices, 0, g), 10.0);
        st.outflow[(0, g)] = 3.0;
        assert_eq!(crate::mines::order(&st, &p.prices, 0, g), 15.0);
        st.inv[(0, g)] = 24.0;
        assert_eq!(crate::mines::order(&st, &p.prices, 0, g), 0.0);
    }

    #[test]
    fn wood_orders_share_a_single_order_across_distant_plots_and_machines() {
        let (mut st, c, p) = setup();
        let s = st.forestry_sector;
        let g = c.sector_good[s];
        st.requests[(0, g)] = 2.0;
        let one = limits(&st, &c, &p, &[0], &[s], &[1.0], &[5.0], &[1.0], &[1.0], None, None);
        // Same field in two, each hour away costing two hands. The third
        // belongs to a town without orders. No claim is counted twice.
        let far = Hiring { far: vec![2.0; 3], hands: vec![0.5; 3] };
        let split = limits(&st, &c, &p, &[0, 0, 1], &[s; 3], &[0.5; 3], &[5.0; 3], &[1.0; 3], &[1.0; 3], Some(&far), None);
        assert_eq!(one[0], split[0]);
        assert!(one[1].is_infinite()); // no plot in the second town yet
        assert_eq!(split, [4.0, 0.0]);
        for hands in [1.0, 0.5, 0.0] {
            let work = split[0] / far.far[0];
            assert_eq!(2.0 * 5.0 * 0.5 * m::powf(work / 0.5, 0.5), 10.0);
            assert_eq!(limited(split[0], 1.0, hands, 8.0, 3.0), (work * far.far[0] * hands, 0.0));
        }
        assert_eq!(limited(split[0], 1.0, 1.0, 1.0, 2.0), (1.0, 2.0));
    }

    #[test]
    fn wood_orders_allow_fixed_claims_once_and_leave_unstored_and_joint_output_alone() {
        let (mut st, mut c, mut p) = setup();
        let s = st.forestry_sector;
        let g = c.sector_good[s];
        st.requests[(0, g)] = 2.0;
        let mut l = LandMonth {
            mix: vec![], aim: vec![], hands: vec![1.0; 2], ceiling: vec![20.0, f64::INFINITY],
            capped: vec![true, false], cap_work: vec![16.0, 0.0],
        };
        let cut = |c: &Content, p: &Params, l: &mut LandMonth| limits(&st, c, p, &[0; 2], &[s; 2], &[1.0; 2], &[5.0; 2], &[1.0; 2], &[1.0; 2], None, Some(l));
        p.woods.orders = false;
        assert!(cut(&c, &p, &mut l).is_empty());
        assert_eq!(l.cap_work[0], 16.0);
        p.woods.orders = true;
        assert_eq!(cut(&c, &p, &mut l)[0], 0.0);
        assert_eq!(l.cap_work[0], 4.0);
        l.cap_work[0] = 1.0;
        assert_eq!(cut(&c, &p, &mut l)[0], 1.0);
        c.stock_months = vec![None; c.G];
        c.stock_months[g] = Some(0.0);
        assert!(cut(&c, &p, &mut l).is_empty());
        c.stock_months[g] = None;
        c.sector_outputs[s].push(((g + 1) % c.G, 1.0));
        assert!(cut(&c, &p, &mut l).is_empty());
    }
}
