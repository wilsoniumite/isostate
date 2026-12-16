//! Single-staple specialization of tools/food_trial/choice.rs.
//! One grain unit feeds one person for a month. Prices are in grain units.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Policy {
    #[default]
    Game,
    Counted,
    Split,
    Meals,
    Pantry,
    Rich,
    Pooled,
}

#[derive(Default, Debug)]
pub struct Uses {
    pub eat: f64,
    pub extra: f64,
    pub keep: f64,
}

impl Uses {
    fn total(&self) -> f64 {
        self.eat + self.extra + self.keep
    }
}

impl Policy {
    pub fn groups(self) -> usize {
        match self {
            Self::Game | Self::Counted | Self::Pooled => 1,
            _ => 5,
        }
    }

    pub fn ladder(self) -> bool {
        !matches!(self, Self::Game | Self::Counted | Self::Split)
    }

    // All uses with marginal value above v. Invert the sum of the
    // nutrition and grain taste slopes on either side of 0.87 rations.
    fn demand(self, v: f64) -> Uses {
        let easy = 1.12 * (1. - v / 4.28);
        let eat = if easy >= 0.87 {
            easy
        } else {
            ((24. + 4.28 - v) / (24. / 0.87 + 4.28 / 1.12)).max(0.)
        };
        let keep = if matches!(self, Self::Pantry | Self::Rich | Self::Pooled) {
            0.65 * (1. - v / 1.35).max(0.)
        } else {
            0.
        };
        // One upgraded portion still supplies one portion's energy. Divert
        // the additional input to preparation, never to another meal.
        let extra = if matches!(self, Self::Rich | Self::Pooled) {
            2.8 * (0.27 * (1. - 2.8 * v / 2.30).max(0.)).min(eat)
        } else {
            0.
        };
        Uses { eat, keep, extra }
    }

    // Spending elsewhere has utility log(spending). Its marginal cost
    // increases as the order grows. Grain already at home cannot be sold.
    pub fn order(self, budget: f64, old: f64) -> f64 {
        let mut lo = 0.;
        let mut hi = budget.min((self.demand(0.).total() - old).max(0.));
        for _ in 0..40 {
            let buy = (lo + hi) / 2.;
            if self.demand(1. / (budget - buy)).total() > old + buy {
                lo = buy;
            } else {
                hi = buy;
            }
        }
        lo
    }

    // Allocate again using only actual receipts plus stock. An excess
    // from a town losing population stays in the cupboard and decays.
    pub fn use_grain(self, available: f64) -> Uses {
        if !self.ladder() || self == Self::Meals {
            return Uses {
                eat: available,
                ..Uses::default()
            };
        }
        let mut lo = 0.;
        let mut hi = 28.28;
        for _ in 0..44 {
            let mid = (lo + hi) / 2.;
            if self.demand(mid).total() > available {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let mut uses = self.demand(hi);
        uses.keep = (available - uses.eat - uses.extra).max(0.);
        uses
    }
}

#[cfg(test)]
mod tests {
    use super::Policy::*;

    #[test]
    fn orders_and_receipts() {
        for p in [Meals, Pantry, Rich] {
            for old in [0., 0.3, 0.61, 3.] {
                if p == Meals && old > 0. {
                    continue;
                }
                let mut last = 0.;
                for i in 0..501 {
                    let budget = i as f64 / 20.;
                    let buy = p.order(budget, old);
                    assert!(buy >= last && buy <= budget);
                    last = buy;
                    for fill in [0., 0.01, 0.5, 1.] {
                        let amount = old + buy * fill;
                        let u = p.use_grain(amount);
                        assert!((u.total() - amount).abs() < 1e-10);
                        assert!(u.eat <= 1.12 && u.extra <= u.eat * 2.8);
                        if amount < 0.7 {
                            assert!((u.eat - amount).abs() < 1e-10);
                        }
                        if fill == 1. && buy > 0. {
                            let desired = p.demand(1. / (budget - buy));
                            assert!((desired.total() - amount).abs() < 1e-8);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn higher_grade_costs_real_grain() {
        let u = Rich.use_grain(Rich.order(20., 0.));
        assert!(u.extra > 0.6 && u.keep > 0.5 && u.eat < 1.12);
        assert!(Rich.use_grain(0.8).extra == 0.);
        assert!(Rich.order(2., 0.4) < Rich.order(2., 0.));
        assert!(Rich.order(0., 0.4) == 0.);
    }
}
