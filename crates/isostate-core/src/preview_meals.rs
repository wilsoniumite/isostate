//! Household meals, from tools/farm_trial's Rich policy. Five equally numerous groups
//! plan from shares of the town's one budget. Their averaged orders go
//! into the ordinary market. Only food delivered to the food need can be
//! eaten, spent on preparation, or kept in the town's cupboards.
//!
//! The trial has a single staple. Here quantities are in units of service
//! zero (food), divided by the monthly ration. Another food can supply that
//! need through the same mixture as the rest of the economy.

use crate::{content::Content, mat::Mat, peopling::{PeopleParams, dearth_depth}};

const BUDGETS: [f64; 5] = [0.375, 0.525, 0.8, 1.25, 2.05];
pub type Groups = [f64; BUDGETS.len()];

#[derive(Default, Debug)]
struct Uses {
    eat: f64,
    extra: f64,
    keep: f64,
}

impl Uses {
    fn total(&self) -> f64 {
        self.eat + self.extra + self.keep
    }
}

// The Rich choice in tools/farm_trial/choice.rs. Preserve its order of
// operations and bisections. The extra grain improves the meal but does
// not feed another person.
fn demand(v: f64) -> Uses {
    let easy = 1.12 * (1. - v / 4.28);
    let eat = if easy >= 0.87 {
        easy
    } else {
        ((24. + 4.28 - v) / (24. / 0.87 + 4.28 / 1.12)).max(0.)
    };
    let keep = 0.65 * (1. - v / 1.35).max(0.);
    let extra = 2.8 * (0.27 * (1. - 2.8 * v / 2.30).max(0.)).min(eat);
    Uses { eat, keep, extra }
}

fn order(budget: f64, old: f64) -> f64 {
    let mut lo = 0.;
    let mut hi = budget.min((demand(0.).total() - old).max(0.));
    for _ in 0..40 {
        let buy = (lo + hi) / 2.;
        if demand(1. / (budget - buy)).total() > old + buy {
            lo = buy;
        } else {
            hi = buy;
        }
    }
    lo
}

fn allocate(available: f64) -> Uses {
    let mut lo = 0.;
    let mut hi = 28.28;
    for _ in 0..44 {
        let mid = (lo + hi) / 2.;
        if demand(mid).total() > available {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let mut uses = demand(hi);
    uses.keep = (available - uses.eat - uses.extra).max(0.);
    uses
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

#[derive(Default, Debug, Clone)]
pub struct Reading {
    /// People represented when these rations were eaten, before any
    /// subsequent migration, population change or edit.
    pub people: f64,
    pub opening: f64,
    pub ordered: f64,
    pub delivered: f64,
    pub eaten: Groups,
    /// People below the food line, counted before averaging across towns.
    pub hungry: f64,
    pub prepared: f64,
    pub lost: f64,
    pub closing: f64,
}

impl Meals {
    pub(crate) fn peak_dearth(&self, t: usize) -> f64 {
        self.peak_dearth.get(t).copied().unwrap_or(0.)
    }

    pub(crate) fn new_year(&mut self) {
        self.peak_dearth.fill(0.);
    }

    /// Preserve the mix of non-food purchases from each group's ordinary
    /// choice. Landlords keep their own orders. Rent, if any, has been paid.
    pub(crate) fn orders(
        &self, pop: &[f64], money: &[f64], unit: &Mat, ration: f64,
        choose: impl Fn(&[f64]) -> (Mat, Vec<f64>),
    ) -> (Mat, Vec<f64>, Vec<Groups>) {
        assert_eq!(self.pantry.len(), pop.len(), "each town needs a cupboard for every budget");
        let groups = BUDGETS.len() as f64;
        let mut orders = vec![Groups::default(); pop.len()];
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
                let price = unit[(t, 0)];
                let other = cash[t] - row[0] * price;
                if other > 0. && price > 0. {
                    let old = self.pantry[t][i] * groups / people;
                    row[0] = ration * order(cash[t] / (price * ration), old);
                    let scale = (cash[t] - row[0] * price).max(0.) / other;
                    for x in &mut row[1..] {
                        *x *= scale;
                    }
                }
                orders[t][i] = row[0] / ration;
                for (avg, &x) in q.row_mut(t).iter_mut().zip(row.iter()) {
                    *avg += x / groups;
                }
            }
        }
        (q, sub, orders)
    }

    /// The market fills a fraction of each food order. Do not count
    /// grain for home brewing a second time. The groups use each food in
    /// proportion to what's available in the cupboard and this delivery.
    pub(crate) fn receive(
        &mut self, c: &Content, pp: &PeopleParams, pop: &[f64], orders: &[Groups], share: &Mat, fill: &Mat, decay: &[f64],
    ) -> Vec<f64> {
        let mut month = Reading::default();
        let mut ratio = vec![0.; pop.len()];
        self.peak_dearth.resize(pop.len(), 0.);
        let foods = &c.servers[0];
        if foods.len() > 1 {
            self.by_food.resize(pop.len() * foods.len(), Groups::default());
        }
        for (t, &people) in pop.iter().enumerate() {
            let heads = people / BUDGETS.len() as f64;
            month.people += people;
            let delivered = crate::wants::delivered_share(c, t, 0, share, fill);
            let mut eaten = 0.;
            let mut depth = 0.;
            for (i, stock) in self.pantry[t].iter_mut().enumerate() {
                month.opening += *stock;
                let mut available = *stock;
                if heads > 0. {
                    let bought = orders[t][i] * delivered;
                    available += heads * bought;
                    let uses = allocate(*stock / heads + bought);
                    month.ordered += heads * orders[t][i];
                    month.delivered += heads * bought;
                    month.prepared += heads * uses.extra;
                    month.eaten[i] += heads * uses.eat;
                    if uses.eat < crate::facts::FAMINE_LINE {
                        month.hungry += heads;
                    }
                    depth += dearth_depth(pp, uses.eat);
                    eaten += heads * uses.eat;
                    *stock = heads * uses.keep;
                }
                if let &[(g, _)] = foods.as_slice() {
                    month.lost += *stock * decay[g];
                    *stock *= 1. - decay[g];
                } else {
                    let keep = if available > 0. { *stock / available } else { 0. };
                    *stock = 0.;
                    for (j, &(g, _)) in foods.iter().enumerate() {
                        let held = &mut self.by_food[t * foods.len() + j][i];
                        *held += heads * orders[t][i] * share[(t, g * c.S)] * fill[(t, g)];
                        *held *= keep;
                        month.lost += *held * decay[g];
                        *held *= 1. - decay[g];
                        *stock += *held;
                    }
                }
                month.closing += *stock;
            }
            ratio[t] = eaten / people.max(1.);
            // A bigger dinner in another household cannot feed a hungry
            // family. Compare whole months, so hunger in different months
            // never adds up to a single, fictitious famine.
            self.peak_dearth[t] = self.peak_dearth[t].max(depth / BUDGETS.len() as f64);
        }
        self.month = month;
        ratio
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
        let mut share = Mat::zeros(1, c.G * c.S);
        let mut fill = Mat::zeros(1, c.G);
        share[(0, 0)] = 1.;
        fill[(0, 0)] = 1.;
        let decay = vec![0.; c.G];
        for short in [0, 1] {
            let mut plans = [5.; 5];
            plans[short] = 0.6;
            // Start the month with empty cupboards.
            m.pantry[0].fill(0.);
            let ratio = m.receive(&c, &pp, &[50.], &[plans], &share, &fill, &decay);
            assert!(ratio[0] > 1.);
            assert_eq!(m.month.hungry, 10.);
            assert!((m.peak_dearth(0) - 0.2).abs() < 1e-10);
        }
        let kept = m.pantry[0];
        m.new_year();
        assert_eq!(m.peak_dearth(0), 0.);
        assert_eq!(m.pantry[0], kept);
        m.pantry[0].fill(0.);
        let ratio = m.receive(&c, &pp, &[50.], &[[0.8; 5]], &share, &fill, &decay);
        assert!((m.peak_dearth(0) - dearth_depth(&pp, ratio[0])).abs() < 1e-10);
    }

    #[test]
    fn two_foods_keep_their_own_loss_in_the_cupboard() {
        let mut c = crate::default_content();
        c.servers[0] = vec![(0, 1.), (1, 0.5)];
        let mut m = Meals { pantry: vec![[0.; 5]], ..Meals::default() };
        let mut share = Mat::zeros(1, c.G * c.S);
        share[(0, 0)] = 0.5;
        share[(0, c.S)] = 0.5;
        let mut fill = Mat::zeros(1, c.G);
        fill[(0, 0)] = 1.;
        fill[(0, 1)] = 0.5;
        let mut decay = vec![0.; c.G];
        decay[1] = 1.;
        let ratio = m.receive(&c, &PeopleParams::default(), &[5.], &[[4.; 5]], &share, &fill, &decay);
        assert_eq!(m.month.people, 5.);
        assert_eq!(m.month.delivered, 15.);
        assert!(ratio[0] <= 1.12 && m.month.prepared > 0.);
        assert!(m.month.lost > 0. && (2. * m.month.lost - m.month.closing).abs() < 1e-10);
        let old = m.month.closing;
        // A change in the current basket cannot spoil the nonperishable
        // remainder. The absent population carries no new food away.
        share[(0, 0)] = 0.;
        share[(0, c.S)] = 1.;
        m.receive(&c, &PeopleParams::default(), &[0.], &[[0.; 5]], &share, &fill, &decay);
        assert_eq!(m.month.people, 0.);
        assert_eq!(m.month.closing, old);
        assert_eq!(m.month.lost, 0.);
    }

    #[test]
    fn five_budgets_exhaust_the_same_money_and_divide_receipts_by_their_orders() {
        let mut c = crate::default_content();
        c.servers[0] = vec![(0, 1.)];
        let mut m = Meals { pantry: vec![[0.; 5]], ..Meals::default() };
        let mut prices = Mat::zeros(1, 2);
        prices[(0, 0)] = 1.;
        prices[(0, 1)] = 3.;
        let (q, _, plans) = m.orders(&[50.], &[4.], &prices, 1., |cash| {
            crate::econ::les(cash, &prices, &[1., 1.], &[0.5, 0.5])
        });
        assert!((q[(0, 0)] + 3. * q[(0, 1)] - 4.).abs() < 1e-12);
        assert!(plans[0].windows(2).all(|pair| pair[0] < pair[1]));
        let mut fill = Mat::zeros(1, c.G);
        fill[(0, 0)] = 0.25;
        let mut share = Mat::zeros(1, c.G * c.S);
        share[(0, 0)] = 1.;
        m.receive(&c, &PeopleParams::default(), &[50.], &plans, &share, &fill, &vec![0.; c.G]);
        assert!((m.month.delivered - 50. * 0.25 * q[(0, 0)]).abs() < 1e-10);
        assert_eq!(m.month.prepared, 0.);
        assert!(m.month.eaten[0] < m.month.eaten[4]);
    }
}
