//! Five equal groups per town. A meal uses real food at local prices.
//! All quantities below are monthly rations. One load supplies the
//! good's food service divided by the size of one ration.
//!
//! The appetite and cupboard come from the farm trial (tools/farm_trial,
//! in git before 17 December 2026). Its one good
//! stood in for a whole basket. Here an upgrade replaces part of the
//! staple with milk or meat, using the tastes of the food trial (tools/food_trial).
//! One ration counts once, whatever its price.
//! The rule is told in docs/rules/engel.md, with the needs it sits on.

use crate::{content::Content, mat::Mat, peopling::{PeopleParams, dearth_depth}};

const BUDGETS: [f64; 5] = [0.375, 0.525, 0.8, 1.25, 2.05];
pub type Groups = [f64; BUDGETS.len()];

/// At a cost v (in utility per ration), how much to eat and to keep.
/// The first 0.87 of a ration matters most.
fn demand(v: f64) -> (f64, f64) {
    let easy = 1.12 * (1. - v / 4.28);
    let eat = if easy >= 0.87 {
        easy
    } else {
        ((24. + 4.28 - v) / (24. / 0.87 + 4.28 / 1.12)).max(0.)
    };
    (eat, 0.65 * (1. - v / 1.35).max(0.))
}

fn eaten_from(available: f64) -> f64 {
    let mut lo = 0.;
    let mut hi = 28.28;
    for _ in 0..44 {
        let mid = (lo + hi) / 2.;
        let (eat, keep) = demand(mid);
        if eat + keep > available {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    demand(hi).0.min(available)
}

#[derive(Clone, Copy)]
struct Menu {
    /// Index among the food goods and the money cost of one ration.
    staple: usize,
    price: f64,
    /// Cheapest known meat and milk, with their premiums over the staple.
    variety: [Option<(usize, f64)>; 2],
}

#[derive(Default)]
struct Basket {
    buy: f64,
    swap: [f64; 2],
    cost: f64,
}

impl Menu {
    fn at(c: &Content, t: usize, price: &Mat, props: &Mat) -> Option<Self> {
        let mut staple = None;
        let mut variety = [None; 2];
        for (j, &(g, _)) in c.servers[0].iter().enumerate() {
            if props[(g, 0)] <= 0. {
                continue;
            }
            let p = price[(t, g)] * c.subsistence[0] / props[(g, 0)];
            if !p.is_finite() || p <= 0. {
                continue;
            }
            if staple.is_none_or(|(_, best)| p < best) {
                staple = Some((j, p));
            }
            let i = match c.good_name[g].as_str() {
                "meat" | "food_kept" => 0,
                "milk" => 1,
                _ => continue,
            };
            if variety[i].is_none_or(|(_, best)| p < best) {
                variety[i] = Some((j, p));
            }
        }
        let (staple, price) = staple?;
        let variety = variety.map(|item| item.and_then(|(j, p)| (j != staple).then_some((j, p / price - 1.))));
        Some(Self { staple, price, variety })
    }

    /// The family first values a ration, then the pleasure of replacing
    /// part with something dearer. The cost of the upgrade is the difference
    /// in price. Salted and fresh meat share one diminishing appetite.
    fn plan(&self, v: f64, old: f64) -> Basket {
        let (eat, keep) = demand(v);
        let buy = (eat + keep - old).max(0.);
        let mut swap = [0.; 2];
        for (i, (peak, end)) in [(2.30, 0.27), (1.05, 0.30)].into_iter().enumerate() {
            if let Some((_, premium)) = self.variety[i] {
                swap[i] = end * (1. - v * premium / peak).max(0.);
            }
        }
        // Never order more variety than can be eaten or bought. Yesterday's
        // cupboard cannot be sold back to the market.
        let limit = eat.min(buy);
        let wanted = swap[0] + swap[1];
        if wanted > limit {
            swap = swap.map(|q| q * (limit / wanted));
        }
        let mut cost = buy;
        for (q, item) in swap.iter().zip(self.variety) {
            if let Some((_, premium)) = item {
                cost += q * premium;
            }
        }
        Basket { buy, swap, cost }
    }

    /// The rest of the purse goes to other needs. As in the household
    /// trial, their marginal value is one over the money still available.
    fn order(&self, cash: f64, old: f64, orders: &mut [Groups], i: usize) -> f64 {
        let budget = cash / self.price;
        let mut lo = 0.;
        let mut hi = budget.min(self.plan(0., old).cost);
        let mut best = Basket::default();
        for _ in 0..40 {
            let spent = (lo + hi) / 2.;
            let b = self.plan(1. / (budget - spent).max(1e-20), old);
            if b.cost > spent {
                lo = spent;
            } else {
                hi = spent;
                best = b;
            }
        }
        let mut plain = best.buy;
        for (quantity, item) in best.swap.into_iter().zip(self.variety) {
            if let Some((j, _)) = item {
                orders[j][i] = quantity;
                plain -= quantity;
            }
        }
        orders[self.staple][i] = plain.max(0.);
        self.price * best.cost
    }
}

/// Orders in rations per person, by town, food and budget.
#[derive(Default)]
pub(crate) struct Orders {
    pub by_food: Vec<Groups>,
    /// Drink orders in service units. Only delivered home-brewing grain
    /// can replace missing food. Beer already brewed cannot.
    pub table: Vec<Groups>,
}

impl Orders {
    /// Put the actual mix into the ordinary service accounting. Retain the
    /// landlords' original shares for the accounts. Their purchases have
    /// already been placed. Only the food column changes.
    pub fn mix(&self, c: &Content, share: &mut Mat, unit: &mut Mat, price: &Mat) -> Vec<f64> {
        let foods = &c.servers[0];
        let mut original = Vec::with_capacity(self.by_food.len());
        for (t, orders) in self.by_food.chunks_exact(foods.len()).enumerate() {
            let total: f64 = orders.iter().flatten().sum();
            let mut paid = 0.;
            for (j, &(g, prop)) in foods.iter().enumerate() {
                let fraction = &mut share[(t, g * c.S)];
                original.push(*fraction);
                if total > 0. {
                    *fraction = orders[j].iter().sum::<f64>() / total;
                    paid += *fraction * price[(t, g)] / prop;
                }
            }
            if total > 0. {
                unit[(t, 0)] = paid;
            }
        }
        original
    }
}

#[derive(Default, Debug, Clone)]
pub struct Meals {
    /// Rations held by the five groups in each town. Absolute quantities
    /// survive changes in population and the turn of the year.
    pub pantry: Vec<Groups>,
    // When several goods supply food, keep their portions separate for
    // spoilage. Indexed by eligible food goods only, not every world good.
    by_food: Vec<Groups>,
    /// Worst month in each town since the last reckoning of people.
    peak_dearth: Vec<f64>,
    pub month: Reading,
}

/// One budget group that went short in a market area last month.
/// Food figures are monthly rations per person at the time of the meal.
#[derive(Debug, Clone)]
pub struct ShortMeal {
    pub town: usize,
    pub budget: usize,
    pub people: f64,
    pub opening: f64,
    pub ordered: f64,
    pub delivered: f64,
    pub from_brewing: f64,
    pub eaten: f64,
}

/// Grain at a market that ran short. Loads for all buyers, including
/// works and landlords. Trade follows the sale in the local shops.
#[derive(Debug, Clone)]
pub struct GrainMarket {
    pub town: usize,
    pub stock: f64,
    pub asked: f64,
    pub arrived: f64,
    pub sent: f64,
}

#[derive(Default, Debug, Clone)]
pub struct Reading {
    /// People represented when these rations were eaten, before any
    /// subsequent migration, population change or edit.
    pub people: f64,
    pub opening: f64,
    pub ordered: f64,
    pub delivered: f64,
    /// Included in delivered, paid by the same budget at this market.
    pub from_brewing: f64,
    pub eaten: Groups,
    /// People below the food line, counted before averaging across towns.
    pub hungry: f64,
    pub short: Vec<ShortMeal>,
    pub grain: Vec<GrainMarket>,
    pub meat: Groups,
    pub milk: Groups,
    pub lost: f64,
    pub closing: f64,
}

impl Reading {
    pub(crate) fn at_sale(&mut self, grain: usize, stock: &Mat, asked: &Mat) {
        // The kitchens appear in town order. Keep one account per
        // market even when every group there went short.
        for meal in &self.short {
            let t = meal.town;
            if self.grain.last().is_some_and(|m| m.town == t) {
                continue;
            }
            let (stock, asked) = (stock[(t, grain)], asked[(t, grain)]);
            if asked > stock {
                self.grain.push(GrainMarket { town: t, stock, asked, arrived: 0., sent: 0. });
            }
        }
    }

    pub(crate) fn after_trade(&mut self, grain: usize, imports: &Mat, exports: &Mat) {
        for market in &mut self.grain {
            market.arrived = imports[(market.town, grain)];
            market.sent = exports[(market.town, grain)];
        }
    }
}

/// Provisional monthly appetite per person. A load of beer requires
/// 0.92 or 1.2 loads of grain. Count it once, as for a load brewed at
/// home. The service credits express how much people prefer bought beer.
pub(crate) const DRINK_PER_HEAD: f64 = 1.0;

/// Give the other purchases the money left after the kitchen's order.
/// Keep their relative values, allowing the desire for drink to fall as
/// the family buys more of it. Reassign what it saves to the other needs.
fn spend_rest(row: &mut [f64], unit: &[f64], other: f64, left: f64, drink: Option<(usize, f64)>) {
    if other <= 0. {
        return;
    }
    if let Some((s, end)) = drink {
        let cost = row[s] * unit[s];
        if cost > 0. && other > cost && end.is_finite() && end > 0. {
            let b = cost / other;
            let mut spent = [0.; 2];
            crate::wants::spend(&[b, 1. - b], &[b / (end * unit[s]), 0.], left, &mut spent);
            for (j, x) in row.iter_mut().enumerate().skip(1) {
                if j == s {
                    *x = spent[0] / unit[s];
                } else {
                    *x *= spent[1] / (other - cost);
                }
            }
            return;
        }
    }
    for x in &mut row[1..] {
        *x *= left / other;
    }
}

impl Meals {
    pub(crate) fn peak_dearth(&self, t: usize) -> f64 {
        self.peak_dearth.get(t).copied().unwrap_or(0.)
    }

    pub(crate) fn new_year(&mut self) {
        self.peak_dearth.fill(0.);
    }

    /// A district changing markets keeps the food in its kitchens. Use
    /// the same shares as household cash, all from the opening stocks.
    /// Keep each food separate so it still spoils at its own rate.
    pub(crate) fn move_with_cells(&mut self, share: &Mat) {
        if self.by_food.is_empty() {
            return;
        }
        let towns = self.pantry.len();
        debug_assert_eq!((share.rows, share.cols), (towns, towns));
        let width = self.by_food.len() / towns;
        let before = self.by_food.clone();
        for from in 0..towns {
            for (to, &part) in share.row(from).iter().enumerate() {
                if part <= 0. {
                    continue;
                }
                for j in 0..width {
                    for (i, &old) in before[from * width + j].iter().enumerate() {
                        let amount = old * part;
                        self.by_food[from * width + j][i] -= amount;
                        self.by_food[to * width + j][i] += amount;
                    }
                }
            }
        }
        for (total, foods) in self.pantry.iter_mut().zip(self.by_food.chunks_exact(width)) {
            for (i, x) in total.iter_mut().enumerate() {
                *x = foods.iter().map(|r| r[i]).sum();
            }
        }
    }

    /// Start with each group's own mix of non-food purchases. Allow for
    /// brewing after the kitchen has ordered. Landlords have their own orders.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn orders(
        &self, c: &Content, pop: &[f64], money: &[f64], unit: &Mat, price: &Mat, props: &Mat,
        drink: Option<&crate::wants::DrinkEnd>,
        choose: impl Fn(&[f64]) -> (Mat, Vec<f64>),
    ) -> (Mat, Vec<f64>, Orders) {
        assert_eq!(self.pantry.len(), pop.len(), "each town needs a cupboard for every budget");
        let groups = BUDGETS.len() as f64;
        let width = c.servers[0].len();
        let menus: Vec<_> = (0..pop.len()).map(|t| Menu::at(c, t, price, props)).collect();
        let mut by_food = vec![Groups::default(); pop.len() * width];
        let mut table = vec![Groups::default(); pop.len()];
        let mut q = Mat::zeros(unit.rows, unit.cols);
        let mut sub = Vec::new();
        for (i, factor) in BUDGETS.iter().enumerate() {
            let cash: Vec<_> = money.iter().map(|&x| (x * factor).max(0.)).collect();
            let (mut plan, floors) = choose(&cash);
            sub = floors;
            for (t, &people) in pop.iter().enumerate() {
                if people <= 0. || cash[t] <= 0. {
                    continue;
                }
                let row = plan.row_mut(t);
                let other = cash[t] - row[0] * unit[(t, 0)];
                let old = self.pantry[t][i] * groups / people;
                let orders = &mut by_food[t * width..(t + 1) * width];
                let paid = menus[t].map_or(0., |menu| menu.order(cash[t], old, orders, i));
                row[0] = c.subsistence[0] * orders.iter().map(|a| a[i]).sum::<f64>();
                let end = drink.map(|d| (d.need, d.by_town[t]));
                spend_rest(row, unit.row(t), other, (cash[t] - paid).max(0.), end);
                if let Some(d) = drink {
                    table[t][i] = row[d.need];
                }
                for (avg, &x) in q.row_mut(t).iter_mut().zip(row.iter()) {
                    *avg += x / groups;
                }
            }
        }
        (q, sub, Orders { by_food, table })
    }

    /// Keep each group's own receipts. If an order came up short, the
    /// group can cook some of the grain it actually bought for brewing.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn receive(
        &mut self, c: &Content, pp: &PeopleParams, pop: &[f64], orders: &Orders, fill: &Mat, decay: &[f64],
        market: Option<(&Mat, &Mat)>,
    ) -> (Vec<f64>, Option<crate::wants::Meals>) {
        let home = market.and_then(|(shares, prices)| {
            let g = *c.good_index.get("grain")?;
            let j = c.servers[0].iter().position(|&(k, _)| k == g)?;
            let s = c.service_name.iter().position(|name| name == "table")?;
            let rations = c.props[(g, 0)] / c.subsistence[0];
            let brew = c.props[(g, s)];
            (rations > 0. && brew > 0.).then_some((j, g, s, rations, brew, shares, prices))
        });
        let mut account = home.map(|(_, _, table, ..)| crate::wants::Meals {
            eaten: vec![0.; pop.len()], table, moved_cost: vec![0.; pop.len()],
        });
        let mut month = Reading::default();
        let mut ratio = vec![0.; pop.len()];
        self.peak_dearth.resize(pop.len(), 0.);
        let foods = &c.servers[0];
        self.by_food.resize(pop.len() * foods.len(), Groups::default());
        for (t, &people) in pop.iter().enumerate() {
            let heads = people / BUDGETS.len() as f64;
            month.people += people;
            let mut eaten = 0.;
            let mut depth = 0.;
            for (i, stock) in self.pantry[t].iter_mut().enumerate() {
                month.opening += *stock;
                let (mut ordered, mut delivered) = (0., 0.);
                let mut available = 0.;
                for (j, &(g, _)) in foods.iter().enumerate() {
                    let k = t * foods.len() + j;
                    let asked = heads * orders.by_food[k][i];
                    let bought = asked * fill[(t, g)];
                    month.ordered += asked;
                    month.delivered += bought;
                    ordered += asked;
                    delivered += bought;
                    self.by_food[k][i] += bought;
                    available += self.by_food[k][i];
                }
                // Replace a missing purchase only up to the month's ration.
                // Keep the original order, ledger payment and stocks sold.
                let mut moved = 0.;
                if available < heads && delivered < ordered {
                    if let (Some((j, g, s, rations, brew, shares, prices)), Some(bill)) = (home, &mut account) {
                        let grain = heads * orders.table[t][i] * shares[(t, g * c.S + s)] / brew * fill[(t, g)];
                        moved = (grain * rations).min(ordered - delivered).min(heads - available);
                        self.by_food[t * foods.len() + j][i] += moved;
                        bill.moved_cost[t] += moved / rations * prices[(t, g)];
                        delivered += moved;
                        available += moved;
                        month.from_brewing += moved;
                        month.delivered += moved;
                    }
                }
                let mut keep = 1.;
                if heads > 0. {
                    let eat = eaten_from(available / heads);
                    month.eaten[i] += heads * eat;
                    if eat < crate::people::FAMINE_LINE {
                        month.hungry += heads;
                        month.short.push(ShortMeal {
                            town: t, budget: i, people: heads, opening: *stock / heads,
                            ordered: ordered / heads, delivered: delivered / heads, from_brewing: moved / heads, eaten: eat,
                        });
                    }
                    depth += dearth_depth(pp, eat);
                    eaten += heads * eat;
                    if available > 0. {
                        keep = (1. - heads * eat / available).max(0.);
                    }
                }
                *stock = 0.;
                for (j, &(g, _)) in foods.iter().enumerate() {
                    let held = &mut self.by_food[t * foods.len() + j][i];
                    match c.good_name[g].as_str() {
                        "meat" | "food_kept" => month.meat[i] += *held * (1. - keep),
                        "milk" => month.milk[i] += *held * (1. - keep),
                        _ => {}
                    }
                    *held *= keep;
                    month.lost += *held * decay[g];
                    *held *= 1. - decay[g];
                    *stock += *held;
                }
                month.closing += *stock;
            }
            ratio[t] = eaten / people.max(1.);
            if let Some(bill) = &mut account {
                bill.eaten[t] = eaten * c.subsistence[0];
            }
            // A bigger dinner in another household cannot feed a hungry
            // family. Compare whole months without adding different famines.
            self.peak_dearth[t] = self.peak_dearth[t].max(depth / BUDGETS.len() as f64);
        }
        self.month = month;
        (ratio, account)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_town_average_can_hide_a_hungry_fifth() {
        let mut c = crate::default_content();
        c.servers[0] = vec![(0, 1.)];
        let pp = PeopleParams::default();
        let mut m = Meals { pantry: vec![[0.; 5]], ..Meals::default() };
        let mut fill = Mat::zeros(1, c.G);
        fill[(0, 0)] = 1.;
        let decay = vec![0.; c.G];
        for short in [0, 1] {
            let mut plans = [5.; 5];
            plans[short] = 0.6;
            // Start the month with empty cupboards.
            m.pantry[0].fill(0.);
            m.by_food.clear();
            let ratio = m.receive(&c, &pp, &[50.], &Orders { by_food: vec![plans], ..Orders::default() }, &fill, &decay, None).0;
            assert!(ratio[0] > 1.);
            assert_eq!(m.month.hungry, 10.);
            assert_eq!(m.month.short.len(), 1);
            let meal = &m.month.short[0];
            assert_eq!((meal.town, meal.budget, meal.people), (0, short, 10.));
            assert_eq!((meal.opening, meal.ordered, meal.delivered), (0., 0.6, 0.6));
            assert!((m.peak_dearth(0) - 0.2).abs() < 1e-10);
        }
        let kept = m.pantry[0];
        m.new_year();
        assert_eq!(m.peak_dearth(0), 0.);
        assert_eq!(m.pantry[0], kept);
        m.pantry[0].fill(0.);
        m.by_food.clear();
        let ratio = m.receive(&c, &pp, &[50.], &Orders { by_food: vec![[0.8; 5]], ..Orders::default() }, &fill, &decay, None).0;
        assert!((m.peak_dearth(0) - dearth_depth(&pp, ratio[0])).abs() < 1e-10);
    }

    #[test]
    fn new_markets_keep_each_groups_food_without_passing_on_new_receipts() {
        let mut m = Meals {
            pantry: vec![[12., 0., 0., 0., 0.], [0., 0., 0., 0., 8.], [0.; 5]],
            by_food: vec![[8., 0., 0., 0., 0.], [4., 0., 0., 0., 0.], [0.; 5], [0., 0., 0., 0., 8.], [0.; 5], [0.; 5]],
            ..Default::default()
        };
        let mut shares = Mat::zeros(3, 3);
        shares[(0, 1)] = 0.25;
        shares[(0, 2)] = 0.5;
        shares[(1, 2)] = 0.5;
        m.move_with_cells(&shares);
        assert_eq!(m.pantry, [[3., 0., 0., 0., 0.], [3., 0., 0., 0., 4.], [6., 0., 0., 0., 4.]]);
        assert_eq!(m.by_food[4], [4., 0., 0., 0., 0.]);
        assert_eq!(m.by_food[5], [2., 0., 0., 0., 4.]);
    }

    #[test]
    fn only_a_groups_own_delivered_brewing_grain_can_cover_a_short_meal() {
        let c = crate::tree::content(&crate::default_params(), crate::default_content()).unwrap();
        let grain = c.gi("grain");
        let s = c.service_name.iter().position(|k| k == "table").unwrap();
        let j = c.servers[0].iter().position(|&(g, _)| g == grain).unwrap();
        let mut plan = Orders { by_food: vec![[0.; 5]; c.servers[0].len()], table: vec![[0.; 5]] };
        plan.by_food[j] = [1., 1., 1.8, 1., 0.];
        // Half of the drink order is bought beer. Of the home-brewing
        // grain only half arrives, exactly as with the food order.
        plan.table[0] = [1., 0., 1., 1., 1.].map(|v| v * c.props[(grain, s)]);
        let mut share = Mat::zeros(1, c.G * c.S);
        share[(0, grain * c.S + s)] = 0.5;
        let mut fill = Mat::zeros(1, c.G);
        fill[(0, grain)] = 0.5;
        let mut price = Mat::zeros(1, c.G);
        price[(0, grain)] = 2.;
        let mut m = Meals { pantry: vec![[0., 0., 0., 0.6, 0.]], ..Default::default() };
        m.by_food = vec![[0.; 5]; c.servers[0].len()];
        m.by_food[j][3] = 0.6;
        let (_, bills) = m.receive(&c, &PeopleParams::default(), &[5.], &plan, &fill, &vec![0.; c.G], Some((&share, &price)));
        let bill = bills.unwrap();
        // One quarter to the first group, one tenth to the third, none
        // where the cupboard was full or no food had been ordered.
        assert!((m.month.from_brewing - 0.35).abs() < 1e-10);
        assert!((bill.moved_cost[0] - 0.70).abs() < 1e-10);
        assert!((m.month.eaten[0] - 0.75).abs() < 1e-10);
        assert!((m.month.eaten[1] - 0.50).abs() < 1e-10);
        assert_eq!(m.month.eaten[4], 0.);
        assert!((m.month.opening + m.month.delivered - bill.eaten[0] - m.month.closing).abs() < 1e-10);
    }

    #[test]
    fn two_foods_keep_their_own_loss_in_the_cupboard() {
        let mut c = crate::default_content();
        c.servers[0] = vec![(0, 1.), (1, 0.5)];
        let mut m = Meals { pantry: vec![[0.; 5]], ..Meals::default() };
        let mut fill = Mat::zeros(1, c.G);
        fill[(0, 0)] = 1.;
        fill[(0, 1)] = 0.5;
        let mut decay = vec![0.; c.G];
        decay[1] = 1.;
        let ratio = m.receive(&c, &PeopleParams::default(), &[5.], &Orders { by_food: vec![[2.; 5]; 2], ..Orders::default() }, &fill, &decay, None).0;
        assert_eq!(m.month.people, 5.);
        assert_eq!(m.month.delivered, 15.);
        assert!(ratio[0] <= 1.12 && m.month.closing > 0.);
        assert!(m.month.lost > 0. && (2. * m.month.lost - m.month.closing).abs() < 1e-10);
        let old = m.month.closing;
        // A change in the current basket cannot spoil the nonperishable
        // remainder. The absent population carries no new food away.
        m.receive(&c, &PeopleParams::default(), &[0.], &Orders { by_food: vec![[0.; 5]; 2], ..Orders::default() }, &fill, &decay, None);
        assert_eq!(m.month.people, 0.);
        assert_eq!(m.month.closing, old);
        assert_eq!(m.month.lost, 0.);
    }

    #[test]
    fn the_money_left_over_from_brewing_goes_to_other_needs() {
        let prices = [1., 2., 4., 1.];
        for left in [0., 0.5, 1., 10., 1e5] {
            let mut q = [1.12, 3., 1., 2.];
            spend_rest(&mut q, &prices, 12., left, Some((2, 0.15)));
            assert_eq!(q[0], 1.12);
            assert!(q[2] >= 0. && q[2] < 0.15);
            assert!((q[1] - q[3] * 1.5).abs() <= 1e-12 * left);
            assert!((q[1] * 2. + q[2] * 4. + q[3] - left).abs() <= 1e-12 * left);
        }
    }

    #[test]
    fn five_budgets_exhaust_the_same_money_and_divide_receipts_by_their_orders() {
        let mut c = crate::default_content();
        c.servers[0] = vec![(0, 1.)];
        let mut m = Meals { pantry: vec![[0.; 5]], ..Meals::default() };
        let mut prices = Mat::zeros(1, 2);
        prices[(0, 0)] = 1.;
        prices[(0, 1)] = 3.;
        c.subsistence[0] = 1.;
        c.props[(0, 0)] = 1.;
        let (q, _, plans) = m.orders(&c, &[50.], &[4.], &prices, &prices, &c.props, None, |cash| {
            crate::econ::les(cash, &prices, &[1., 1.], &[0.5, 0.5])
        });
        assert!((q[(0, 0)] + 3. * q[(0, 1)] - 4.).abs() < 1e-12);
        assert!(plans.by_food[0].windows(2).all(|pair| pair[0] < pair[1]));
        let mut fill = Mat::zeros(1, c.G);
        fill[(0, 0)] = 0.25;
        m.receive(&c, &PeopleParams::default(), &[50.], &plans, &fill, &vec![0.; c.G], None);
        assert!((m.month.delivered - 50. * 0.25 * q[(0, 0)]).abs() < 1e-10);
        assert!(m.month.eaten[0] < m.month.eaten[4]);
    }

    #[test]
    fn one_appetite_for_meat_even_when_salted_and_fresh_are_both_known() {
        let mut c = crate::default_content();
        c.servers[0] = (0..4).map(|g| (g, 1.)).collect();
        c.subsistence[0] = 1.;
        let mut price = Mat::zeros(1, 4);
        for (g, (name, p)) in [("grain", 1.), ("meat", 4.), ("food_kept", 3.8), ("milk", 1.9)].into_iter().enumerate() {
            c.good_name[g] = name.into();
            c.props[(g, 0)] = 1.;
            price[(0, g)] = p;
        }
        let menu = Menu::at(&c, 0, &price, &c.props).unwrap();
        let mut orders = vec![[0.; 5]; 4];
        let poor = menu.order(1., 0., &mut orders, 0);
        let rich = menu.order(25., 0., &mut orders, 4);
        assert!(poor <= 1. && rich <= 25.);
        assert_eq!(orders[0][0], poor);
        assert!(orders[1][4] == 0. && orders[2][4] > 0. && orders[2][4] <= 0.27);
        assert!(orders[3][4] > 0. && orders[3][4] <= 0.30);
        let cost: f64 = (0..4).map(|g| price[(0, g)] * orders[g][4]).sum();
        assert!((cost - rich).abs() < 1e-12);
        // A cheap product that has not been discovered cannot win the order.
        c.props[(2, 0)] = 0.;
        let earlier = Menu::at(&c, 0, &price, &c.props).unwrap();
        earlier.order(25., 0., &mut orders, 3);
        assert!(orders[1][3] > 0. && orders[2][3] == 0.);
    }

    #[test]
    fn milk_delivered_to_one_group_cannot_fill_another_groups_grain_order() {
        let mut c = crate::default_content();
        c.servers[0] = vec![(0, 1.), (1, 0.25)];
        c.good_name[1] = "milk".into();
        let plans = Orders { by_food: vec![[0.7, 0., 0., 0., 0.], [0., 0., 0., 0., 0.5]], ..Orders::default() };
        let mut m = Meals { pantry: vec![[0.; 5]], ..Meals::default() };
        let mut fill = Mat::zeros(1, c.G);
        fill[(0, 1)] = 1.;
        m.receive(&c, &PeopleParams::default(), &[5.], &plans, &fill, &vec![0.; c.G], None);
        assert_eq!(m.month.delivered, 0.5);
        assert_eq!(m.month.eaten[0], 0.);
        assert!((m.month.milk[4] - 0.5).abs() < 1e-10);
    }
}

// kept in a saved game (state_file.rs)
crate::state_file::keep!(Meals { pantry, by_food, peak_dearth, month });
