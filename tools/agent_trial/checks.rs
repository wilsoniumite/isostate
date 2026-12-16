mod tests {
    use isostate_core::{decision::*, mat::Mat};
    use isostate_globe::m;
    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-8, "{a} vs {b}");
    }
    #[test]
    fn competing_activities_share_one_purse() {
        let a = Bid {
            value: 2.,
            cost: 0.,
            units: 2.,
            scale: 1.,
            offset: 0.,
            elasticity: 1.,
            limit: 100.,
        };
        let b = Bid {
            units: 1.,
            value: 1.,
            ..a
        };
        let price = clear(&[a, b], 12.);
        near(price, clear(&[b, a], 12.));
        near(a.at(price).0, 4.);
        near(b.at(price).0, 4.);
        let capped = Bid { limit: 1., ..a };
        near(b.at(clear(&[b, capped], 12.)).0, 10.);
    }
    #[test]
    fn prior_claim_survives_and_discretionary_spending_balances() {
        let mut unit = Mat::zeros(2, 2);
        unit.data.fill(1.);
        let (q, _) = basket(
            &[0.5, 4.],
            &unit,
            &[1., 0.],
            &[0.1, 0.9],
            None,
            Preference::Total,
        );
        near(q[(0, 0)], 0.5);
        near(q[(0, 1)], 0.);
        near(q[(1, 0)], 1.);
        near(q[(1, 1)], 3.);
    }
    #[test]
    fn retaining_preferences_reproduces_the_original_orders() {
        let mut unit = Mat::zeros(4, 2);
        unit.data = vec![3., 1., 0.3, 5., 1., 0.2, 0.04, 0.2];
        let cash = [0.2, 0.4, 6., 100.];
        let floor = [1., 0.1];
        let base = [0.6, 0.4];
        let rich = [0.1, 0.9];
        let e = isostate_core::engel::EngelParams::game();
        assert_eq!(
            basket(
                &cash,
                &unit,
                &floor,
                &rich,
                None,
                Preference::Engel(&base, &e)
            ),
            isostate_core::engel::les(&cash, &unit, &floor, &base, &rich, &e)
        );
    }
    #[test]
    fn wage_derivative_and_bounds() {
        for policy in [Policy::Shared, Policy::Matched] {
            let b = plant(policy, 1., 0.37, 0.6, 0.03, 0.04);
            let (q, d) = b.at(1.);
            near(q, 0.5);
            near(d, (b.at(1.000001).0 - b.at(0.999999).0) / 2e-6);
            near(b.at(100.).0, 0.);
            near(b.at(0.01).0, 1.);
        }
    }
    #[test]
    fn nonpaying_routes_and_a_stock_limit() {
        let mut prices = Mat::zeros(4, 1);
        prices.data = vec![1., 1.1, 3., 4.];
        let mut stock = Mat::zeros(4, 1);
        stock[(0, 0)] = 100.;
        let mut want = vec![0.; 16];
        shipments(
            &[0, 1, 2, 3],
            &[0],
            &prices,
            &stock,
            &[0.2; 16],
            0.6,
            0.3,
            &mut want,
        );
        near(want[1], 0.);
        near(want[2] + want[3], 30.);
        assert!(want[3] > want[2] && want[2] > 0.);
    }
    #[test]
    fn farm_is_the_same_to_the_bit() {
        for w in [0.01, 0.5, 1.0, 10.0, 500.0] {
            for a in [0.4032, 0.28, 0.5] {
                assert_eq!(land(1. / a, w).to_bits(), m::powf(w, -(1. / a)).to_bits());
            }
        }
    }

    // Hold-out activity. The same marginal rule allocates *divisible*
    // credit lines without a bank-specific decision branch. A line with
    // negative expected spread receives no money.
    #[test]
    fn a_lender_can_clear_credit_lines_but_split_funding_cannot_build_a_plant() {
        let line = |value| Bid {
            value,
            cost: 1.0,
            units: 1.0,
            scale: 100.0,
            offset: 1.0,
            elasticity: 1.0,
            limit: 6.0,
        };
        let bids = [line(1.12), line(1.10), line(0.98)];
        let lendable = 8.0;
        let price = clear(&bids, lendable);
        let loans = bids.map(|bid| bid.at(price).0);
        near(loans.iter().sum(), lendable);
        near(loans[2], 0.0);
        assert!(loans[0] > loans[1] && loans[1] > 0.0);
        // Each project actually needs six up front. The continuous solution
        // starts none. Enumerate all permitted portfolios as an oracle.
        let mut best = (0.0, 0);
        for mask in 0..8 {
            let mut used = 0.;
            let mut gain = 0.;
            for (i, bid) in bids.iter().enumerate() {
                if mask & (1 << i) != 0 {
                    used += bid.limit;
                    gain += bid.value * bid.scale * m::ln(1.0 + bid.limit / bid.scale)
                        - bid.cost * bid.limit;
                }
            }
            if used <= lendable && gain > best.0 {
                best = (gain, mask);
            }
        }
        assert_eq!(best.1, 1);
        assert!(loans.iter().all(|q| *q < 6.0));
    }
}
