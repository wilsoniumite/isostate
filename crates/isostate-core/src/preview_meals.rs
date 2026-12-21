//! The kitchens: each group of a town (`wants::GROUPS`) keeps a cupboard of
//! food, eats from it and keeps the rest. What it buys is the one rule's
//! (`wants.rs`); here is what it does with the food it got. All quantities are
//! monthly rations, one ration being `subsistence[0]` units of food: a load of
//! a food holds its food service over that.
//!
//! The eating and keeping curves come from the farm trial (tools/farm_trial,
//! in git before 17 December 2026). docs/rules/wants.md tells the rule.

use crate::wants::{ByGroup, GROUPS};
use crate::{content::Content, peopling::{PeopleParams, dearth_depth}};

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

#[derive(Default, Debug, Clone)]
pub struct Meals {
    /// Rations held by each group in each town. Absolute quantities
    /// survive changes in population and the turn of the year.
    pub pantry: Vec<ByGroup>,
    // When several goods supply food, keep their portions separate for
    // spoilage. Indexed by the food goods (`servers[0]`), town by town.
    by_food: Vec<ByGroup>,
    /// Worst month in each town since the last reckoning of people.
    peak_dearth: Vec<f64>,
    pub month: Reading,
}

/// One group that went short in a market area last month.
/// Food figures are monthly rations per person at the time of the meal.
#[derive(Debug, Clone)]
pub struct ShortMeal {
    pub town: usize,
    pub group: usize,
    pub people: f64,
    pub opening: f64,
    pub ordered: f64,
    pub delivered: f64,
    pub eaten: f64,
}

/// The staple (the cheapest food a ration there) at a market that ran short.
/// Loads for all buyers, including works. Trade follows the sale.
#[derive(Debug, Clone)]
pub struct StapleMarket {
    pub town: usize,
    pub good: usize,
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
    /// Of them, each group's.
    pub heads: ByGroup,
    pub opening: f64,
    pub ordered: f64,
    pub delivered: f64,
    pub eaten: ByGroup,
    /// People below the food line, counted before averaging across towns.
    pub hungry: f64,
    pub short: Vec<ShortMeal>,
    pub staple: Vec<StapleMarket>,
    /// Rations eaten from foods dearer a ration than the town's staple.
    pub dearer: ByGroup,
    pub lost: f64,
    pub closing: f64,
    /// Each town's workers' rations short of a full one (`dearth_from`, where a
    /// dearth begins), summed over their heads: what the parish's relief reads
    /// (docs/rules/relief.md).
    pub hands_short: Vec<f64>,
}

impl Reading {
    pub(crate) fn at_sale(&mut self, staple: &[Option<usize>], stock: &crate::mat::Mat, asked: &crate::mat::Mat) {
        // The kitchens appear in town order. Keep one account per market.
        for meal in &self.short {
            let t = meal.town;
            if self.staple.last().is_some_and(|m| m.town == t) {
                continue;
            }
            let Some(g) = staple.get(t).copied().flatten() else { continue };
            let (stock, asked) = (stock[(t, g)], asked[(t, g)]);
            if asked > stock {
                self.staple.push(StapleMarket { town: t, good: g, stock, asked, arrived: 0., sent: 0. });
            }
        }
    }

    pub(crate) fn after_trade(&mut self, imports: &crate::mat::Mat, exports: &crate::mat::Mat) {
        for market in &mut self.staple {
            market.arrived = imports[(market.town, market.good)];
            market.sent = exports[(market.town, market.good)];
        }
    }
}

/// What one town's groups bring home from the market.
pub(crate) struct Brought<'a> {
    pub heads: ByGroup,
    /// Food asked of the market, in rations, by group.
    pub ordered: ByGroup,
    /// Loads got of each food (`servers[0]`, in order), by group.
    pub got: [&'a [f64]; GROUPS],
    /// The town's staple among the foods (`servers[0]`), if any is sold.
    pub staple: Option<usize>,
}

impl Meals {
    pub(crate) fn peak_dearth(&self, t: usize) -> f64 {
        self.peak_dearth.get(t).copied().unwrap_or(0.)
    }

    pub(crate) fn new_year(&mut self) {
        self.peak_dearth.fill(0.);
    }

    /// What a head of group `k` in town `t` holds of food, in units of food.
    pub(crate) fn held(&self, c: &Content, t: usize, k: usize, heads: f64) -> f64 {
        match self.pantry.get(t) {
            Some(p) if heads > 0. => p[k] / heads * c.subsistence[0],
            _ => 0.,
        }
    }

    /// A district changing markets keeps the food in its kitchens. Use
    /// the same shares as household cash, all from the opening stocks.
    /// Keep each food separate so it still spoils at its own rate.
    pub(crate) fn move_with_cells(&mut self, share: &crate::mat::Mat) {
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

    /// Each group's food got goes into its own cupboard; it eats by the
    /// kitchen's curves and keeps the rest, and each food spoils at its own
    /// rate. Returns each town's rations eaten a head.
    pub(crate) fn receive(&mut self, c: &Content, pp: &PeopleParams, towns: &[Brought], decay: &[f64]) -> Vec<f64> {
        let T = towns.len();
        assert_eq!(self.pantry.len(), T, "each town needs a cupboard for every group");
        let mut month = Reading { hands_short: vec![0.; T], ..Reading::default() };
        let mut ratio = vec![0.; T];
        self.peak_dearth.resize(T, 0.);
        let foods = &c.servers[0];
        self.by_food.resize(T * foods.len(), ByGroup::default());
        let ration = c.subsistence[0];
        for (t, b) in towns.iter().enumerate() {
            let people: f64 = b.heads.iter().sum();
            month.people += people;
            let mut eaten = 0.;
            let mut depth = 0.;
            for (i, stock) in self.pantry[t].iter_mut().enumerate() {
                let heads = b.heads[i];
                month.heads[i] += heads;
                month.opening += *stock;
                let ordered = b.ordered[i];
                let mut delivered = 0.;
                let mut available = 0.;
                for (j, &(_, prop)) in foods.iter().enumerate() {
                    let k = t * foods.len() + j;
                    let bought = b.got[i].get(j).copied().unwrap_or(0.) * prop / ration;
                    delivered += bought;
                    self.by_food[k][i] += bought;
                    available += self.by_food[k][i];
                }
                month.ordered += ordered;
                month.delivered += delivered;
                let mut keep = 1.;
                if heads > 0. {
                    let eat = eaten_from(available / heads);
                    month.eaten[i] += heads * eat;
                    if eat < crate::people::FAMINE_LINE {
                        month.hungry += heads;
                        month.short.push(ShortMeal {
                            town: t, group: i, people: heads, opening: *stock / heads,
                            ordered: ordered / heads, delivered: delivered / heads, eaten: eat,
                        });
                    }
                    depth += heads * dearth_depth(pp, eat);
                    if i == crate::wants::HANDS {
                        month.hands_short[t] += heads * (pp.dearth_from - eat).max(0.);
                    }
                    eaten += heads * eat;
                    if available > 0. {
                        keep = (1. - heads * eat / available).max(0.);
                    }
                }
                *stock = 0.;
                for (j, &(g, _)) in foods.iter().enumerate() {
                    let held = &mut self.by_food[t * foods.len() + j][i];
                    if b.staple.is_some_and(|s| s != j) {
                        month.dearer[i] += *held * (1. - keep);
                    }
                    *held *= keep;
                    month.lost += *held * decay[g];
                    *held *= 1. - decay[g];
                    *stock += *held;
                }
                month.closing += *stock;
            }
            ratio[t] = eaten / people.max(1.);
            // A bigger dinner in another household cannot feed a hungry
            // family. Compare whole months without adding different famines.
            if people > 0. {
                self.peak_dearth[t] = self.peak_dearth[t].max(depth / people);
            }
        }
        self.month = month;
        ratio
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brought(heads: ByGroup, got: [&[f64]; GROUPS]) -> Brought<'_> {
        Brought { heads, ordered: [0.; GROUPS], got, staple: Some(0) }
    }

    #[test]
    fn a_full_town_average_can_hide_a_hungry_group() {
        let mut c = crate::default_content();
        c.servers[0] = vec![(0, 1.)];
        c.subsistence[0] = 1.;
        let pp = PeopleParams::default();
        let mut m = Meals { pantry: vec![[0.; GROUPS]], ..Meals::default() };
        let decay = vec![0.; c.G];
        // forty hands short, ten owners with plenty
        let ratio = m.receive(&c, &pp, &[brought([40., 10.], [&[24.], &[50.]])], &decay);
        assert!(ratio[0] > 0.7);
        assert_eq!(m.month.hungry, 40.);
        assert_eq!(m.month.short.len(), 1);
        let meal = &m.month.short[0];
        assert_eq!((meal.town, meal.group, meal.people), (0, 0, 40.));
        assert!(m.peak_dearth(0) > 0.);
        let kept = m.pantry[0];
        m.new_year();
        assert_eq!(m.peak_dearth(0), 0.);
        assert_eq!(m.pantry[0], kept);
    }

    #[test]
    fn new_markets_keep_each_groups_food_without_passing_on_new_receipts() {
        let mut m = Meals {
            pantry: vec![[12., 0.], [0., 8.], [0.; 2]],
            by_food: vec![[8., 0.], [4., 0.], [0.; 2], [0., 8.], [0.; 2], [0.; 2]],
            ..Default::default()
        };
        let mut shares = crate::mat::Mat::zeros(3, 3);
        shares[(0, 1)] = 0.25;
        shares[(0, 2)] = 0.5;
        shares[(1, 2)] = 0.5;
        m.move_with_cells(&shares);
        assert_eq!(m.pantry, [[3., 0.], [3., 4.], [6., 4.]]);
        assert_eq!(m.by_food[4], [4., 0.]);
        assert_eq!(m.by_food[5], [2., 4.]);
    }

    #[test]
    fn two_foods_keep_their_own_loss_in_the_cupboard() {
        let mut c = crate::default_content();
        c.servers[0] = vec![(0, 1.), (1, 0.5)];
        c.subsistence[0] = 1.;
        let mut m = Meals { pantry: vec![[0.; GROUPS]], ..Meals::default() };
        let mut decay = vec![0.; c.G];
        decay[1] = 1.;
        let ratio = m.receive(&c, &PeopleParams::default(), &[brought([5., 0.], [&[10., 10.], &[]])], &decay);
        assert_eq!(m.month.people, 5.);
        assert_eq!(m.month.delivered, 15.);
        assert!(ratio[0] <= 1.12 && m.month.closing > 0.);
        assert!(m.month.lost > 0. && (2. * m.month.lost - m.month.closing).abs() < 1e-10);
        assert!(m.month.dearer[0] > 0.);
        let old = m.month.closing;
        // An absent population carries no new food away.
        m.receive(&c, &PeopleParams::default(), &[brought([0., 0.], [&[], &[]])], &decay);
        assert_eq!(m.month.people, 0.);
        assert_eq!(m.month.closing, old);
        assert_eq!(m.month.lost, 0.);
    }

    #[test]
    fn opening_and_delivered_are_eaten_lost_or_kept() {
        let mut c = crate::default_content();
        c.servers[0] = vec![(0, 1.)];
        c.subsistence[0] = 1.;
        let mut m = Meals { pantry: vec![[0.; GROUPS]], ..Meals::default() };
        let decay = vec![0.1; c.G];
        for _ in 0..3 {
            m.receive(&c, &PeopleParams::default(), &[brought([10., 1.], [&[13.], &[2.]])], &decay);
            let r = &m.month;
            let eaten: f64 = r.eaten.iter().sum();
            assert!((r.opening + r.delivered - eaten - r.lost - r.closing).abs() < 1e-10);
        }
    }
}

// kept in a saved game (state_file.rs)
crate::state_file::keep!(Meals { pantry, by_food, peak_dearth, month });
