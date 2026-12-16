use crate::choice::*;
use std::array::from_fn;

pub const GROUPS: usize = 5;
pub type Groups = [f64; GROUPS];
pub const INCOMES: Groups = [1.50, 2.10, 3.20, 5.00, 8.20];
pub const WARM: usize = 36;
pub const MONTHS: usize = 36;
const PEOPLE: f64 = GROUPS as f64;
const TARGET: Goods = [0.24, 0.12, 0.045, 0.052, 0.14];
pub const DECAY: Goods = [0.03, 0.12, 0.38, 0.52, 0.06];
pub const INPUT: [f64; 2] = [3., 1.2];
const OUTPUT: [usize; 2] = [MEAT, BEER];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shock {
    Normal,
    Harvest25,
    Harvest50,
    Blockade,
    Pay,
    Transfer,
    Boom,
    GrainOnly,
}
pub const SHOCKS: [Shock; 8] = [
    Shock::Normal,
    Shock::Harvest25,
    Shock::Harvest50,
    Shock::Blockade,
    Shock::Pay,
    Shock::Transfer,
    Shock::Boom,
    Shock::GrainOnly,
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Rule {
    Flexible,
    Memory,
    NoPantry,
    FixedOrders,
    FixedMenu,
    Pooled,
    FixedFeed,
    FixedBrew,
}
pub const RULES: [Rule; 8] = [
    Rule::Flexible,
    Rule::Memory,
    Rule::NoPantry,
    Rule::FixedOrders,
    Rule::FixedMenu,
    Rule::Pooled,
    Rule::FixedFeed,
    Rule::FixedBrew,
];

#[derive(Debug, Clone, Copy)]
pub struct Place {
    pub id: usize,
    pub crops: f64,
    pub speed: f64,
    pub weather: usize,
}

pub fn places() -> Vec<Place> {
    let mut list = Vec::new();
    for crops in [0.93, 1.07] {
        for speed in [0.16, 0.30] {
            for weather in 0..3 {
                list.push(Place {
                    id: list.len(),
                    crops,
                    speed,
                    weather,
                });
            }
        }
    }
    list
}

pub fn incomes(shock: Shock, pooled: bool) -> Groups {
    let mut w = INCOMES;
    if matches!(shock, Shock::Pay | Shock::Transfer) {
        for i in 0..2 {
            w[i] *= 0.5;
            if shock == Shock::Transfer {
                w[4] += w[i];
            }
        }
    }
    if pooled {
        let mean = w.iter().sum::<f64>() / PEOPLE;
        w.fill(mean);
    }
    w
}

impl Place {
    // A repeatable weather tape shared across all economies in a pair.
    pub fn deliveries(self, t: usize, shock: Shock) -> Goods {
        let phase = t as f64 * std::f64::consts::TAU / 12.;
        let mut state = 12345 + 987654321 * self.weather as u64 + t as u64 * 54739;
        let mut noise = || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            0.94 + 0.12 * ((state >> 32) as f64 / u32::MAX as f64)
        };
        let harvest = self.crops
            * match shock {
                Shock::Harvest25 => 0.75,
                Shock::Harvest50 => 0.50,
                Shock::Boom => 1.50,
                _ => 1.,
            };
        let cereals = if shock == Shock::GrainOnly {
            0.75 * harvest
        } else {
            harvest
        };
        let imports = if shock == Shock::Blockade { 0. } else { 0.19 };
        [
            imports + 0.76 * cereals * noise() * (1. + 0.08 * phase.cos()),
            0.22 * harvest * noise() * (1. - 0.12 * phase.cos()),
            0.045 * noise(),
            0.14 * noise(),
            0.,
        ]
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    pub homes: [Household; GROUPS],
    pub stock: Goods,
    pub price: Goods,
    // Today's grain becomes meat or beer on next month's shelves.
    pub pipeline: [f64; 2],
}

impl State {
    pub fn start() -> Self {
        Self {
            stock: TARGET,
            price: QUOTES,
            pipeline: [0.05, 0.055],
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Month {
    pub budget: Groups,
    pub basket: [Basket; GROUPS],
    pub price: Goods,
    pub opening: Goods,
    pub spoiled: Goods,
    pub home_loss: Groups,
    pub orders: [f64; 2],
    pub input: [f64; 2],
    pub asked: Goods,
    pub supply: Goods,
    pub inventory: Goods,
    pub home_stock: Groups,
    pub cash_error: f64,
    pub stock_error: f64,
    pub start_stock: f64,
    pub meat_from_feed: f64,
}

fn processors(price: Goods) -> [f64; 2] {
    // A finite number of feed lots and brewing vats. Less productive
    // capacity earns less per extra run. The same marginal curve is used
    // for both. Outside expenses are in currency per unit of output.
    from_fn(|i| {
        let capacity = [0.10, 0.13][i];
        let expenses = [0.32, 0.32][i];
        let value = price[OUTPUT[i]];
        let cost = price[0] * INPUT[i] + expenses;
        // Marginal revenue declines from 1.15 to 0.65 times the going price.
        Want::new(1.15 * value, 2.30 * capacity)
            .at(cost)
            .min(capacity)
            * INPUT[i]
    })
}

pub type Menus = [[f64; 4]; GROUPS];

pub fn menu(history: &[Month]) -> Menus {
    from_fn(|h| {
        let quantities: [f64; 4] = from_fn(|g| history.iter().map(|m| m.basket[h].eat[g]).sum());
        let total: f64 = quantities.iter().sum();
        assert!(total > 0.);
        quantities.map(|q| q / total)
    })
}

fn demand(baskets: &[Basket; GROUPS], inputs: [f64; 2]) -> Goods {
    let mut q: Goods = from_fn(|g| baskets.iter().map(|b| b.buy[g]).sum::<f64>() / PEOPLE);
    q[0] += inputs.iter().sum::<f64>();
    q
}

fn valid(a: f64) {
    assert!(a.is_finite() && a >= -1e-8, "invalid flow {a}");
}

pub struct Run {
    pub place: Place,
    pub rule: Rule,
    pub slices: usize,
}

impl Run {
    pub fn month(
        &self,
        s: &mut State,
        t: usize,
        shock: Shock,
        menus: Option<Menus>,
        fixed: Option<[f64; 2]>,
    ) -> Month {
        let p = s.price;
        let budget = incomes(shock, self.rule == Rule::Pooled);
        let supply = self.place.deliveries(t, shock);
        let mut opening: Goods = from_fn(|i| s.stock[i] + supply[i]);
        for i in 0..2 {
            opening[OUTPUT[i]] += s.pipeline[i];
        }
        let mut orders = processors(p);
        if let Some(normal) = fixed {
            match self.rule {
                Rule::FixedOrders => orders = normal,
                Rule::FixedFeed => orders[0] = normal[0],
                Rule::FixedBrew => orders[1] = normal[1],
                _ => {}
            }
        }
        let mut input = orders;
        let mut limits = [UNLIMITED; GROUPS];
        let choose = |limits: &[Goods; GROUPS]| {
            from_fn(|h| {
                Choice {
                    home: s.homes[h],
                    cash: budget[h],
                    price: p,
                    memory: self.rule == Rule::Memory,
                    storage: self.rule != Rule::NoPantry,
                    menu: menus.map(|m| m[h]),
                    slices: self.slices,
                }
                .choose(limits[h])
            })
        };
        let mut basket = choose(&limits);
        let asked = demand(&basket, input);
        // Ration every over-subscribed good pro rata on the same book,
        // including industrial buyers. Re-shop for substitutes within
        // assigned quantities. Unsold portions of quotas stay at the shop.
        let mut capped = [false; N];
        loop {
            let wanted = demand(&basket, input);
            let mut changed = false;
            for g in 0..N {
                if wanted[g] <= opening[g] + 1e-9 {
                    continue;
                }
                assert!(!capped[g]);
                capped[g] = true;
                changed = true;
                let fill = opening[g] / wanted[g];
                for h in 0..GROUPS {
                    limits[h][g] = basket[h].buy[g] * fill;
                }
                if g == 0 {
                    for q in &mut input {
                        *q *= fill;
                    }
                }
            }
            if !changed {
                break;
            }
            basket = choose(&limits);
        }
        let sales = demand(&basket, input);
        let mut stock_error = 0_f64;
        let mut cash_error = 0_f64;
        let mut spoiled = [0.; N];
        let mut home_loss = [0.; GROUPS];
        let old = *s;
        for (h, b) in basket.iter().enumerate() {
            for g in 0..N {
                valid(b.buy[g]);
                valid(limits[h][g] - b.buy[g]);
            }
            valid(b.other);
            valid(b.store);
            valid(CAP - b.eat.iter().sum::<f64>());
            cash_error = cash_error.max((budget[h] - bill(&b.buy, &p) - b.other).abs());
            home_loss[h] = b.store * DECAY[0];
            s.homes[h].pantry = b.store - home_loss[h];
            s.homes[h].remember(b);
            let left = old.homes[h].pantry + b.buy[0] - b.eat[0] - home_loss[h];
            stock_error = stock_error.max((left - s.homes[h].pantry).abs());
        }
        for g in 0..N {
            let unsold = opening[g] - sales[g];
            valid(unsold);
            spoiled[g] = unsold.max(0.) * DECAY[g];
            s.stock[g] = unsold.max(0.) - spoiled[g];
            // Quotes move next month. Shortages and empty shelves
            // raise them, excess inventories lower them.
            let pressure = (TARGET[g] - s.stock[g]) / (TARGET[g] + s.stock[g])
                + (asked[g] - opening[g]).max(0.) / asked[g].max(1e-9);
            s.price[g] = (p[g] * (self.place.speed * pressure).exp()).max(0.45 * QUOTES[g]);
            valid(s.price[g]);
            valid(s.stock[g]);
        }
        s.pipeline = from_fn(|i| input[i] / INPUT[i]);
        // Independently reconcile final uses, inventories and processing
        // with opening stocks, new deliveries and last month's production.
        for g in 0..N {
            let mut balance = old.stock[g] + supply[g] - spoiled[g] - s.stock[g];
            for i in 0..2 {
                if g == OUTPUT[i] {
                    balance += old.pipeline[i];
                }
                if g == 0 {
                    balance -= s.pipeline[i] * INPUT[i];
                }
            }
            for h in 0..GROUPS {
                if g == 0 {
                    balance += (old.homes[h].pantry - s.homes[h].pantry - home_loss[h]) / PEOPLE;
                }
                balance -= if g == BEER {
                    basket[h].buy[g]
                } else {
                    basket[h].eat[g]
                } / PEOPLE;
            }
            assert!(balance.is_finite());
            stock_error = stock_error.max(balance.abs());
        }
        assert!(stock_error < 1e-8 && cash_error < 1e-8);
        Month {
            budget,
            basket,
            price: p,
            opening,
            spoiled,
            home_loss,
            orders,
            input,
            asked,
            supply,
            inventory: s.stock,
            home_stock: s.homes.map(|h| h.pantry),
            cash_error,
            stock_error,
            start_stock: old.stock[..4].iter().sum::<f64>()
                + old.homes.iter().map(|h| h.pantry).sum::<f64>() / PEOPLE,
            meat_from_feed: old.pipeline[0],
        }
    }
}
