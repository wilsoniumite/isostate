// Quantities are per person. One unit of any food supplies a month's
// reference energy. Beer is a separate discretionary service.
pub const N: usize = 5;
pub const GRAIN: usize = 0;
pub const MEAT: usize = 2;
pub const BEER: usize = 4;
pub type Goods = [f64; N];
pub const QUOTES: Goods = [1.0, 0.90, 3.80, 1.90, 1.80];
pub const UNLIMITED: Goods = [10.0; N];
pub const CAP: f64 = 1.12;
const RESERVE: usize = 5;

// Value of the next unit declines to zero at a finite quantity.
// The part below a learned reference can be harder to give up.
#[derive(Clone, Copy, Debug)]
pub struct Want {
    peak: f64,
    end: f64,
    reference: f64,
    loss: f64,
}

impl Want {
    pub const fn new(peak: f64, end: f64) -> Self {
        Self {
            peak,
            end,
            reference: 0.,
            loss: 1.,
        }
    }

    fn marginal(self, q: f64) -> f64 {
        let v = self.peak * (1. - q / self.end).max(0.);
        if q < self.reference { v * self.loss } else { v }
    }

    // Quantity where marginal value first falls to the quoted cost,
    // allowing for the jump at the reference.
    pub fn at(self, cost: f64) -> f64 {
        let plain = self.end * (1. - cost / self.peak).clamp(0., 1.);
        if plain >= self.reference {
            return plain;
        }
        let learned = self.end * (1. - cost / (self.peak * self.loss)).max(0.);
        learned.min(self.reference)
    }
}

const TASTES: [Want; 6] = [
    Want::new(0.28, 1.12),
    Want::new(0.25, 0.60),
    Want::new(2.30, 0.27),
    Want::new(1.05, 0.30),
    Want::new(1.40, 0.18),
    Want::new(1.35, 0.65),
];

#[derive(Default, Debug, Clone, Copy)]
pub struct Household {
    pub pantry: f64,
    pub accustomed: [f64; 6],
}

#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub struct Basket {
    pub buy: Goods,
    pub eat: [f64; 4],
    pub store: f64,
    pub other: f64,
}

pub fn bill(quantities: &[f64], prices: &Goods) -> f64 {
    quantities.iter().zip(prices).map(|(q, p)| q * p).sum()
}

impl Household {
    pub fn remember(&mut self, b: &Basket) {
        let experienced = [b.eat[0], b.eat[1], b.eat[2], b.eat[3], b.buy[BEER], b.store];
        let adjustment = 1. - 0.5_f64.powf(1. / 6.);
        for (reference, actual) in self.accustomed.iter_mut().zip(experienced) {
            *reference += adjustment * (actual - *reference);
        }
    }
}

pub struct Choice {
    pub home: Household,
    pub cash: f64,
    pub price: Goods,
    pub memory: bool,
    pub storage: bool,
    pub menu: Option<[f64; 4]>,
    pub slices: usize,
}

impl Choice {
    // At a given value of money, allocate grain between today's meals and
    // storage. Old grain cannot be sold. New grain is limited by the market.
    fn plan(&self, value: f64, limit: Goods, wants: &[Want; 6]) -> Basket {
        let old = self.home.pantry;
        let grain_cost = value * self.price[GRAIN];
        let reserve_goal = if self.storage {
            wants[RESERVE].at(grain_cost)
        } else {
            0.
        };
        let mut b = Basket::default();
        let step = 1. / self.slices as f64;
        let mut eaten = 0.;
        let mut available = limit;
        available[0] += old;
        // Marginal cost of eating grain is either its shop price or the
        // value of a unit that would otherwise stay in the cupboard.
        let grain_value = |q: f64| {
            if old - q > reserve_goal {
                wants[RESERVE].marginal(old - q)
            } else if available[0] - q < reserve_goal {
                wants[RESERVE].marginal((available[0] - q).max(0.))
            } else {
                grain_cost
            }
        };
        while eaten + step <= CAP + 1e-10 {
            let nutrition = Want::new(24., 0.87).marginal(eaten + step / 2.)
                + Want::new(4., CAP).marginal(eaten + step / 2.);
            let gain = |i: usize, delta: f64| {
                let mid = b.eat[i] + delta / 2.;
                let cost = if i == 0 {
                    grain_value(mid)
                } else {
                    value * self.price[i]
                };
                wants[i].marginal(mid) - cost
            };
            if let Some(menu) = self.menu {
                if (0..4).any(|i| b.eat[i] + menu[i] * step > available[i] + 1e-10) {
                    break;
                }
                let taste: f64 = (0..4).map(|i| menu[i] * gain(i, menu[i] * step)).sum();
                if nutrition + taste <= 0. {
                    break;
                }
                for (q, share) in b.eat.iter_mut().zip(menu) {
                    *q += step * share;
                }
            } else {
                let mut best = None;
                let mut best_gain = -nutrition;
                for i in 0..4 {
                    if b.eat[i] + step > available[i] + 1e-10 {
                        continue;
                    }
                    let v = gain(i, step);
                    if v > best_gain {
                        best_gain = v;
                        best = Some(i);
                    }
                }
                let Some(i) = best else {
                    break;
                };
                b.eat[i] += step;
            }
            eaten += step;
        }
        let low = (old - b.eat[0]).max(0.);
        let high = (available[0] - b.eat[0]).max(low);
        b.store = reserve_goal.clamp(low, high);
        b.buy[..4].copy_from_slice(&b.eat);
        b.buy[0] = (b.eat[0] + b.store - old).max(0.);
        b.buy[BEER] = wants[BEER].at(value * self.price[BEER]).min(limit[BEER]);
        b
    }

    // The remaining budget buys other goods with utility log(spending).
    // For marginal utility of money v, that category asks for 1/v.
    // Bisect on v and give any rounding remainder to other goods.
    pub fn choose(&self, limit: Goods) -> Basket {
        let mut wants = TASTES;
        if self.memory {
            for (w, r) in wants.iter_mut().zip(self.home.accustomed) {
                w.reference = r.min(w.end);
                w.loss = 1.65;
            }
        }
        let mut lo = 1. / self.cash;
        let mut hi = lo * 2.;
        let mut best = self.plan(hi, limit, &wants);
        while bill(&best.buy, &self.price) + 1. / hi > self.cash {
            hi *= 2.;
            assert!(hi < 1e10);
            best = self.plan(hi, limit, &wants);
        }
        for _ in 0..16 {
            let mid = 0.5 * (lo + hi);
            let b = self.plan(mid, limit, &wants);
            if bill(&b.buy, &self.price) + 1. / mid <= self.cash {
                best = b;
                hi = mid;
            } else {
                lo = mid;
            }
        }
        best.other = self.cash - bill(&best.buy, &self.price);
        best
    }
}
