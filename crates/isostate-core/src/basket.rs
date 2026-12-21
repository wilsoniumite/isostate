//! Allen's baskets at the game's prices: a ruler, read by the report and
//! `examples/living.rs`, that moves nothing (docs/rules/engel.md, "Allen's
//! reading").
//!
//! The welfare ratio of Allen (2001) and Allen, Bassino, Ma, Moll-Murata and van
//! Zanden (2011) is a labourer's pay for a year of full-time work over the cost of
//! three baskets of an adult man and 5% on them for rent, the family of a man, a
//! woman and two young children. Here the year is a hand's twelve months (a hand is
//! a man's year of work, docs/rules/hands.md), and each item of a basket is the
//! game's good that stands nearest it, priced in each town as its households find
//! it. The game's own reading, `real_income`, is a head's budget over the floors a
//! head; the two answer different questions and are printed side by side.
#![allow(non_snake_case)]

use crate::content::Content;
use crate::params::Params;
use crate::state::State;

/// One item of a basket, a head a month: the game's goods that stand nearest
/// it, the first with a price in the town taken, and how many units of it;
/// `None` for a good is the need of warmth bought the cheapest way.
pub struct Item {
    pub what: &'static str,
    pub ways: &'static [(Option<&'static str>, f64)],
}

/// Allen's bare-bones basket for northern Europe, a man's a year (Allen, Bassino,
/// Ma, Moll-Murata and van Zanden 2011, Table 4; read), as a month of the game's
/// goods. Food goes by calories: a ration of grain puts 49.232 Mcal on the table
/// (matter's `ration_mcal`, choices.toml), a load of milk 11.765 and a load of meat
/// is 18.1 kg (45.25 Mcal).
pub const BARE: [Item; 8] = [
    // 155 kg, 1,657 kcal a day: 604.8 Mcal a year over 49.232, a twelfth
    Item { what: "oats", ways: &[(Some("grain"), 1.0237)] },
    // 20 kg, 187 kcal a day; the game has no pulse, so grain by calories
    Item { what: "beans", ways: &[(Some("grain"), 0.11553)] },
    // 5 kg a year over a load of 18.1 kg
    Item { what: "meat", ways: &[(Some("meat"), 5.0 / 18.1 / 12.0)] },
    // 3 kg, 60 kcal a day (Allen 2001's 7,286 kcal a kg); the game has no butter, so milk by calories
    Item { what: "butter", ways: &[(Some("milk"), 21.9 / 11.765 / 12.0)] },
    // 1.3 kg: laundry soap's load is 16.3 kg; before the soap works, tallow by weight
    Item { what: "soap", ways: &[(Some("hard_soap"), 1.3 / 16.3 / 12.0), (Some("tallow"), 1.3 / 18.1 / 12.0)] },
    // 3 m of linen at 0.25 kg a metre (estimated: coarse linen of about 250 g a square metre a metre
    // wide; 0.15 to 0.4), as the game's cloth, a load of 5.43 kg
    Item { what: "linen", ways: &[(Some("cloth"), 3.0 * 0.25 / 5.43 / 12.0)] },
    // 1.3 kg of candles and 1.3 litres of lamp oil (about 1.2 kg); the game's light in 1750 is tallow
    Item { what: "light", ways: &[(Some("tallow"), 2.5 / 18.1 / 12.0)] },
    // 3 million BTU, 3,165 MJ, over a unit of warmth, the heat of a load of timber, 29 kg of air-dry
    // wood at 15 MJ a kg (estimated, 14 to 16): 7.28 a year
    Item { what: "fuel", ways: &[(None, 3165.0 / (29.0 * 15.0) / 12.0)] },
];

/// Allen's respectable basket, a man's a year (Allen 2001, Table 3; read), the same way.
pub const RESPECTABLE: [Item; 8] = [
    // bread 182 kg (1,223 kcal a day) and beans 52 litres (160): grain by calories
    Item { what: "bread, beans", ways: &[(Some("grain"), 1383.0 * 0.36525 / 49.232 / 12.0)] },
    // 26 kg, and 52 eggs (11 kcal a day) as meat by calories
    Item { what: "meat, eggs", ways: &[(Some("meat"), 26.0 / 18.1 / 12.0 + 11.0 * 0.36525 / 45.25 / 12.0)] },
    // butter 5.2 kg (104 kcal a day) and cheese 5.2 kg (53): milk by calories
    Item { what: "butter, cheese", ways: &[(Some("milk"), 157.0 * 0.36525 / 11.765 / 12.0)] },
    // 182 litres over a load of 36.2 kg; before the brewhouse, grain brewed at home, a load of it
    // serving 0.15 of what a load of beer does (data/content.toml)
    Item { what: "beer", ways: &[(Some("beer"), 182.0 / 36.2 / 12.0), (Some("grain"), 182.0 / 36.2 / 0.15 / 12.0)] },
    Item { what: "soap", ways: &[(Some("hard_soap"), 2.6 / 16.3 / 12.0), (Some("tallow"), 2.6 / 18.1 / 12.0)] },
    Item { what: "linen", ways: &[(Some("cloth"), 5.0 * 0.25 / 5.43 / 12.0)] },
    Item { what: "light", ways: &[(Some("tallow"), 5.0 / 18.1 / 12.0)] },
    Item { what: "fuel", ways: &[(None, 5275.0 / (29.0 * 15.0) / 12.0)] },
];

/// A family's baskets: three of a man's, and 5% on them for rent (Allen 2001, pp. 426-7; read).
pub const FAMILY: f64 = 3.0 * 1.05;

/// The cost of each item of a basket at a town's prices, a head a month.
pub fn price_items(C: &Content, items: &[Item], price: &[f64], warmth: f64, out: &mut [f64]) {
    for (k, it) in items.iter().enumerate() {
        out[k] = 0.0;
        for &(g, q) in it.ways {
            let p = match g {
                None => warmth,
                Some(name) => C.good_index.get(name).map_or(f64::INFINITY, |&g| price[g]),
            };
            if p.is_finite() {
                out[k] = p * q;
                break;
            }
        }
    }
}

/// A respectable living for everybody this month: each town's people times a
/// head's share of a family's respectable baskets (a man, a woman and two
/// young children, `FAMILY` over four) at the town's prices, summed over the
/// towns. Coverage's denominator, the nearest the game comes to the support
/// line a head of *Pinning the Wage to Scarcity and Technology*
/// (docs/rules/gauges.md, "Coverage").
pub fn respectable_living(st: &State, C: &Content, P: &Params) -> f64 {
    let Some(warmth) = C.service_name.iter().position(|n| n == "warmth") else { return 0.0 };
    let offered = crate::prices::offered(st);
    let servers = C.household_servers(&st.tech_year).into_owned();
    let needs = crate::wants::needs(C, P);
    let mut r = vec![0.0; RESPECTABLE.len()];
    let mut all = 0.0;
    for t in 0..st.pop.len().min(st.town_active.len()) {
        let n = st.pop[t];
        if !(n > 0.0) || !st.town_active[t] {
            continue;
        }
        let row = offered.row(t);
        let shop = crate::wants::Shop::at(row, &servers, &needs);
        price_items(C, &RESPECTABLE, row, shop.least[warmth], &mut r);
        all += n * FAMILY / 4.0 * r.iter().filter(|x| x.is_finite()).sum::<f64>();
    }
    all
}

/// A month's sums over the island's towns, each weighted by its people: the
/// wage, grain's price, the floors by need, and the two baskets by item.
#[derive(Clone, Debug, Default)]
pub struct Sums {
    pub people: f64,
    pub wage: f64,
    pub grain: f64,
    pub floors: Vec<f64>,
    pub bare: Vec<f64>,
    pub respectable: Vec<f64>,
}

impl Sums {
    /// The month just played, at the prices the households will find next.
    pub fn add_month(&mut self, st: &State, C: &Content, P: &Params) {
        let Some(&grain) = C.good_index.get("grain") else { return };
        let Some(warmth) = C.service_name.iter().position(|n| n == "warmth") else { return };
        if self.floors.len() != C.S {
            *self = Sums { floors: vec![0.0; C.S], bare: vec![0.0; BARE.len()], respectable: vec![0.0; RESPECTABLE.len()], ..Sums::default() };
        }
        let offered = crate::prices::offered(st);
        let servers = C.household_servers(&st.tech_year).into_owned();
        let needs = crate::wants::needs(C, P);
        let (mut b, mut r) = (vec![0.0; BARE.len()], vec![0.0; RESPECTABLE.len()]);
        for t in 0..st.pop.len().min(st.wage.len()) {
            let n = st.pop[t];
            if !(n > 0.0) || !st.town_active.get(t).copied().unwrap_or(true) {
                continue;
            }
            let row = offered.row(t);
            if !row[grain].is_finite() {
                continue;
            }
            let shop = crate::wants::Shop::at(row, &servers, &needs);
            for s in 0..C.S {
                if shop.least[s].is_finite() {
                    self.floors[s] += n * C.subsistence[s] * shop.least[s];
                }
            }
            price_items(C, &BARE, row, shop.least[warmth], &mut b);
            price_items(C, &RESPECTABLE, row, shop.least[warmth], &mut r);
            for k in 0..b.len() {
                self.bare[k] += n * b[k];
            }
            for k in 0..r.len() {
                self.respectable[k] += n * r[k];
            }
            self.people += n;
            self.grain += n * row[grain];
            self.wage += n * st.wage[t];
        }
    }

    /// Allen's welfare ratio on the bare-bones basket: a hand's year over a family's baskets.
    pub fn bare_ratio(&self) -> f64 {
        self.wage / (FAMILY * self.bare.iter().sum::<f64>())
    }

    /// The same on the respectable basket.
    pub fn respectable_ratio(&self) -> f64 {
        self.wage / (FAMILY * self.respectable.iter().sum::<f64>())
    }

    /// A sum as rations of grain a head a month.
    pub fn rations(&self, v: f64) -> f64 {
        v / self.grain
    }
}
