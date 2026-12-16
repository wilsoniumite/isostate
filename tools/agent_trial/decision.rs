//! Only compiled in the trial. A bid is one activity, not one person.
//! The actor owns the constraint. Two activities using its last shilling
//! must face the same opportunity cost, even if they are unrelated.

use crate::mat::Mat;
use isostate_globe::m;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Policy {
    #[default]
    Control,
    Shared,
    Matched,
    // Exploratory runs after the main trial.
    Surplus,
    Bridge,
    Replica,
    Consumption,
    Works,
    Trade,
}

impl Policy {
    pub fn consumption(self) -> bool {
        matches!(
            self,
            Self::Shared
                | Self::Matched
                | Self::Surplus
                | Self::Bridge
                | Self::Replica
                | Self::Consumption
        )
    }
    pub fn works(self) -> bool {
        matches!(
            self,
            Self::Shared | Self::Matched | Self::Surplus | Self::Bridge | Self::Works
        )
    }
    pub fn trade(self) -> bool {
        matches!(
            self,
            Self::Shared | Self::Matched | Self::Surplus | Self::Bridge | Self::Trade
        )
    }
}

/// Marginal benefit at quantity q is value / (offset + q / scale)^(1/e).
/// Cost is paid elsewhere. Each unit also takes 'units' of the owner's
/// scarce resource. Its opportunity price need not be a money price.
#[derive(Clone, Copy, Debug)]
pub struct Bid {
    pub value: f64,
    pub cost: f64,
    pub units: f64,
    pub scale: f64,
    pub offset: f64,
    pub elasticity: f64,
    pub limit: f64,
}

impl Bid {
    /// Quantity and derivative with respect to the log opportunity price.
    /// The latter lets the existing wage search keep its Newton shortcut.
    #[inline]
    pub fn at(self, price: f64) -> (f64, f64) {
        if self.value <= 0.0 || self.scale <= 0.0 {
            return (0.0, 0.0);
        }
        let cost = self.cost + self.units * price;
        if cost <= 0.0 {
            return (self.limit, 0.0);
        }
        let r = if self.elasticity == 1.0 {
            self.value / cost
        } else {
            self.scale_factor(cost)
        };
        let q = self.scale * (r - self.offset);
        if q <= 0.0 || q >= self.limit {
            (q.clamp(0.0, self.limit), 0.0)
        } else {
            (
                q,
                -self.scale * r * self.elasticity * self.units * price / cost,
            )
        }
    }

    #[inline]
    fn scale_factor(self, cost: f64) -> f64 {
        // Keep the land's existing factorisation and rounding.
        if self.value == 1.0 {
            m::powf(cost, -self.elasticity)
        } else {
            m::powf(self.value / cost, self.elasticity)
        }
    }
}

/// Smallest price at which all bids together fit the budget. The lower
/// endpoint can be infeasible, so always use the upper endpoint to settle.
pub fn clear(bids: &[Bid], budget: f64) -> f64 {
    let fits = |p| bids.iter().map(|b| b.units * b.at(p).0).sum::<f64>() <= budget;
    if fits(0.0) {
        return 0.0;
    }
    assert!(budget > 0.0);
    // Upper bound from giving each bid an equal part of the budget.
    // These local markets all have unit elasticity.
    let mut hi = 0.0_f64;
    for b in bids {
        assert_eq!(b.elasticity, 1.0);
        let q = budget / (bids.len() as f64 * b.units);
        hi = hi.max((b.value / (b.offset + q / b.scale) - b.cost) / b.units);
    }
    hi *= 1.0 + 1e-10;
    let mut lo = 0.0;
    for _ in 0..44 {
        let mid = 0.5 * (hi + lo);
        if fits(mid) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    assert!(fits(hi));
    hi
}

/// A prior claim on the purse for subsistence. Beyond it, maximise weighted
/// log *total* services, so what was already provided lowers marginal value.
pub enum Preference<'a> {
    Total,
    Surplus,
    Engel(&'a [f64], &'a crate::engel::EngelParams),
}

pub fn basket(
    budget: &[f64],
    unit: &Mat,
    floor: &[f64],
    taste: &[f64],
    local: Option<&Mat>,
    pref: Preference,
) -> (Mat, Vec<f64>) {
    let mut q = Mat::zeros(unit.rows, unit.cols);
    let mut bills = Vec::with_capacity(unit.rows);
    let mut bids = Vec::with_capacity(unit.cols);
    for (t, &cash) in budget.iter().enumerate() {
        let bill = crate::util::pairwise_sum_by(unit.cols, |s| floor[s] * unit[(t, s)]);
        bills.push(bill);
        let ratio = if cash < bill { cash / bill } else { 1.0 };
        let extra = (cash - bill).max(0.0);
        let moved = match pref {
            Preference::Engel(_, e) if bill > 0.0 => {
                (bill * crate::engel::richer_part(cash / bill, e)).min(extra)
            }
            _ => 0.0,
        };
        bids.clear();
        for s in 0..unit.cols {
            q[(t, s)] = ratio * floor[s];
            let weight = local.map_or(taste[s], |rows| rows[(t, s)]);
            let value = match pref {
                Preference::Total => weight,
                Preference::Surplus => weight * extra,
                Preference::Engel(beta, _) => beta[s] * extra + (weight - beta[s]) * moved,
            };
            bids.push(Bid {
                value,
                cost: 0.0,
                units: unit[(t, s)].max(1e-12),
                offset: if matches!(pref, Preference::Total) {
                    floor[s]
                } else {
                    0.0
                },
                scale: 1.0,
                limit: f64::INFINITY,
                elasticity: 1.0,
            });
        }
        if cash > bill {
            // With zero offsets the log weights already sum to extra,
            // so the shadow price is exactly one in these units.
            let price = if matches!(pref, Preference::Total) {
                clear(&bids, extra)
            } else {
                assert!(
                    (bids.iter().map(|b| b.value).sum::<f64>() - extra).abs()
                        <= 1e-8 * extra.max(1.0)
                );
                1.0
            };
            for (s, bid) in bids.iter().enumerate() {
                q[(t, s)] += bid.at(price).0;
            }
        }
    }
    (q, bills)
}

/// The land's existing sum over cells of area times Cc^(1/alpha)
/// factors out. Bid for the remaining wage multiplier once per sector.
pub fn land(inv_alpha: f64, cost: f64) -> f64 {
    Bid {
        value: 1.0,
        cost: 0.0,
        units: 1.0,
        scale: 1.0,
        offset: 0.0,
        elasticity: inv_alpha,
        limit: f64::INFINITY,
    }
    .at(cost)
    .0
}

/// A marginal unit earns normal return at half utilisation. The matched
/// variant also keeps the slope there, with respect to cost / revenue.
pub fn plant(
    policy: Policy,
    revenue: f64,
    materials: f64,
    labour: f64,
    target: f64,
    band: f64,
) -> Bid {
    Bid {
        value: revenue * (1.0 - target),
        cost: materials,
        units: labour,
        scale: 1.0,
        offset: 0.5,
        elasticity: if matches!(policy, Policy::Matched | Policy::Surplus | Policy::Bridge) {
            (1.0 - target) / (4.0 * band)
        } else {
            1.0
        },
        limit: 1.0,
    }
}

/// An owner has one stock of each good. A bid takes a fraction of that
/// stock and sells it at the destination, paying source price and carriage.
/// Zero-quantity routes are omitted since an opportunity cost can only rise.
pub fn shipments(
    active: &[usize],
    goods: &[usize],
    prices: &Mat,
    stock: &Mat,
    tau: &[f64],
    response: f64,
    cap: f64,
    want: &mut [f64],
) {
    if cap <= 0.0 || response <= 0.0 {
        return;
    }
    let mut bids = Vec::with_capacity(active.len());
    let mut lanes = Vec::with_capacity(active.len());
    for (i, &src) in active.iter().enumerate() {
        for &g in goods {
            let available = stock[(src, g)];
            if available <= 0.0 {
                continue;
            }
            bids.clear();
            lanes.clear();
            for (j, &dst) in active.iter().enumerate() {
                let k = (i * active.len() + j) * prices.cols + g;
                let cost = prices[(src, g)] + tau[k];
                let value = prices[(dst, g)];
                if i != j && value > cost {
                    lanes.push(k);
                    bids.push(Bid {
                        value,
                        cost,
                        units: 1.0,
                        scale: response,
                        offset: 1.0,
                        elasticity: 1.0,
                        limit: cap,
                    });
                }
            }
            if bids.is_empty() {
                continue;
            }
            let price = clear(&bids, cap);
            for (&k, b) in lanes.iter().zip(&bids) {
                want[k] = available * b.at(price).0;
            }
        }
    }
}
