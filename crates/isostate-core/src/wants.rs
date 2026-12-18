//! The one rule for every need, and a town's markets cleared with it within one
//! budget. docs/rules/wants.md tells the rule.
//!
//! A household spends its next shilling where it does most good across its
//! needs. Of each need the first units matter most and are got the cheapest
//! way; above its floor a need is served by the goods that serve it in a mix
//! that likes some variety, and some needs have an end. The same rule serves
//! every group of a town (`GROUPS`): what differs is the money each holds.
//!
//! A town's market is cleared together with that choice (`clear_town`): every
//! group chooses at the month's prices within its budget, the stock is shared,
//! and what a group could not get leaves money in its hand, which it spends
//! again, a few rounds, on what is still to be had. No good is named here.

use isostate_globe::m;

/// The groups of a town, by what they live on: the hands live on wages (and on
/// the households' part of the dividends, pensions and the month's new money),
/// the owners on the rent of land, its royalties and their part of the works'
/// dividends (docs/rules/wants.md, "The groups").
pub const GROUPS: usize = 2;
pub const HANDS: usize = 0;
pub const OWNERS: usize = 1;
pub type ByGroup = [f64; GROUPS];

/// The most rounds of a town's clearing in a month. A count for the search,
/// not a number of the economy: each round spends only what the round before
/// left in hand, and a round that moves almost nothing ends it.
pub const ROUNDS: usize = 4;

/// A need's terms, a head a month, in units of the need.
#[derive(Clone, Copy, Debug)]
pub struct Need {
    /// The bare living of it: bought first, the cheapest way.
    pub floor: f64,
    /// Past this a further unit does no good (infinite: no end).
    pub end: f64,
    /// The logit's width over the goods that serve it, above the floor: how
    /// much the household likes variety in it.
    pub width: f64,
}

/// What a town's shops offer for each need at the prices a household faces.
#[derive(Clone, Debug, Default)]
pub struct Shop {
    /// The cost of a unit at the cheapest good that serves it (infinite: none).
    pub least: Vec<f64>,
    /// That good, and how many of it make a unit of the need.
    pub cheap: Vec<(usize, f64)>,
    /// The cost of a unit in the mix.
    pub unit: Vec<f64>,
    /// The mix: each good's quantity in a unit of the need.
    pub mix: Vec<Vec<(usize, f64)>>,
}

impl Shop {
    /// `servers[s]` are the goods that serve need `s` and how much a unit of
    /// each serves (matter's measures: calories, heat, hours of light);
    /// `price` is infinite for a good not to be had.
    pub fn at(price: &[f64], servers: &[Vec<(usize, f64)>], needs: &[Need]) -> Shop {
        let S = servers.len();
        let mut shop = Shop {
            least: vec![f64::INFINITY; S],
            cheap: vec![(usize::MAX, 0.0); S],
            unit: vec![f64::INFINITY; S],
            mix: vec![Vec::new(); S],
        };
        for s in 0..S {
            let mut smin = f64::INFINITY;
            for &(g, prop) in &servers[s] {
                let v = price[g] / prop;
                if prop > 0.0 && v.is_finite() && v < smin {
                    smin = v;
                    shop.cheap[s] = (g, 1.0 / prop);
                }
            }
            if !smin.is_finite() {
                continue;
            }
            shop.least[s] = smin;
            if !(smin > 0.0) {
                // a good for nothing: the mix is that good alone
                shop.unit[s] = smin;
                shop.mix[s].push(shop.cheap[s]);
                continue;
            }
            let theta = needs[s].width;
            let mut zsum = 0.0;
            let mut row: Vec<(usize, f64, f64)> = Vec::new();
            for &(g, prop) in &servers[s] {
                let v = price[g] / prop;
                if prop > 0.0 && v.is_finite() {
                    let z = m::exp(-(v / smin - 1.0) / theta);
                    zsum += z;
                    row.push((g, prop, z));
                }
            }
            let mut u = 0.0;
            for &(g, prop, z) in &row {
                let sh = z / zsum;
                if sh > 0.0 {
                    u += sh * price[g] / prop;
                    shop.mix[s].push((g, sh / prop));
                }
            }
            shop.unit[s] = u;
        }
        shop
    }
}

/// The one rule for one household. `x` is its money a head; `weights` how much
/// each need's good counts; `held` what it has at hand of each need before
/// buying. Writes for each need the units to buy the cheapest way (`low`, the
/// floor's lack) and in the mix (`more`).
///
/// Below the cost of the floors the money is shared over them in proportion to
/// what each lacks. Above them a need holding `a` units past its floor is worth
/// `weight * (ln a - a / (end - floor))` (no second term without an end): the
/// first units count most, and past the end a unit counts for nothing. The
/// money is spent where the next shilling does most good,
///
/// ```text
/// e_s = weight_s / (lambda + c_s) - unit_s * h_s,  c_s = weight_s / (unit_s (end_s - floor_s))
/// ```
///
/// never under nothing, with `h_s` what is at hand past the floor and `lambda`
/// the worth of a shilling, found by a fixed count of halvings so the result is
/// the same to the bit everywhere. What rounding leaves goes to the needs with
/// no end that took money, by their weights.
pub fn choose(x: f64, needs: &[Need], weights: &[f64], shop: &Shop, held: &[f64], low: &mut [f64], more: &mut [f64]) {
    let S = needs.len();
    low.iter_mut().for_each(|v| *v = 0.0);
    more.iter_mut().for_each(|v| *v = 0.0);
    if !(x > 0.0) {
        return;
    }
    let mut floors = 0.0;
    for s in 0..S {
        if shop.least[s].is_finite() {
            low[s] = (needs[s].floor - held[s]).max(0.0);
            floors += low[s] * shop.least[s];
        }
    }
    if x <= floors {
        let f = x / floors;
        low.iter_mut().for_each(|v| *v *= f);
        return;
    }
    let left = x - floors;
    let (mut b, mut c, mut o) = (vec![0.0; S], vec![0.0; S], vec![0.0; S]);
    let (mut b_all, mut b_open, mut o_open) = (0.0, 0.0, 0.0);
    for s in 0..S {
        let u = shop.unit[s];
        if !(u.is_finite() && u > 0.0 && weights[s] > 0.0) {
            continue;
        }
        b[s] = weights[s];
        o[s] = u * (held[s] - needs[s].floor).max(0.0);
        let room = needs[s].end - needs[s].floor;
        if room.is_finite() {
            c[s] = b[s] / (u * room);
        } else {
            b_open += b[s];
            o_open += o[s];
        }
        b_all += b[s];
    }
    if !(b_all > 0.0) {
        return;
    }
    let e = |lam: f64, s: usize| if b[s] > 0.0 { (b[s] / (lam + c[s]) - o[s]).max(0.0) } else { 0.0 };
    let total = |lam: f64| (0..S).map(|s| e(lam, s)).sum::<f64>();
    let hi0 = m::ln(b_all / left);
    let mut hi = hi0;
    let mut lo = if b_open > 0.0 { m::ln(b_open / (left + o_open)) } else { hi0 - 80.0 };
    for _ in 0..64 {
        let mid = 0.5 * (lo + hi);
        if total(m::exp(mid)) > left {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let lam = m::exp(hi);
    let mut spent = 0.0;
    let mut ev = vec![0.0; S];
    for s in 0..S {
        ev[s] = e(lam, s);
        spent += ev[s];
    }
    // what the halvings leave, to the open needs that took money
    let rest = left - spent;
    let open: Vec<usize> = (0..S).filter(|&s| c[s] == 0.0 && ev[s] > 0.0).collect();
    let w_open: f64 = open.iter().map(|&s| b[s]).sum();
    if w_open > 0.0 && rest > 0.0 {
        for &s in &open {
            ev[s] += rest * b[s] / w_open;
        }
    }
    for s in 0..S {
        if ev[s] > 0.0 {
            more[s] = ev[s] / shop.unit[s];
        }
    }
}

/// The goods of a choice, need by need: `(need, good, quantity, units of the
/// need a unit of the good serves)`, a head.
pub fn goods_of(shop: &Shop, low: &[f64], more: &[f64], out: &mut Vec<(usize, usize, f64, f64)>) {
    out.clear();
    for s in 0..low.len() {
        if low[s] > 0.0 {
            let (g, per) = shop.cheap[s];
            out.push((s, g, low[s] * per, 1.0 / per));
        }
        if more[s] > 0.0 {
            for &(g, per) in &shop.mix[s] {
                out.push((s, g, more[s] * per, 1.0 / per));
            }
        }
    }
}

/// Each need's terms from the content: its floor, its end, and the logit's
/// width over the goods that serve it (tree: one for each need where the
/// content gives one, else the rules' one).
pub fn needs(C: &crate::content::Content, P: &crate::params::Params) -> Vec<Need> {
    let widths = crate::tree::widths(C, P);
    (0..C.S).map(|s| Need { floor: C.subsistence[s], end: C.ends[s], width: widths[s] }).collect()
}

/// Towns by needs: the cost of a unit the cheapest way, nought where nothing
/// to be had serves the need (its floor cannot be bought, and costs nothing).
pub fn least_costs(shops: &[Shop], S: usize) -> crate::mat::Mat {
    let mut least = crate::mat::Mat::zeros(shops.len(), S);
    for (t, shop) in shops.iter().enumerate() {
        for s in 0..S {
            if shop.least[s].is_finite() {
                least[(t, s)] = shop.least[s];
            }
        }
    }
    least
}

/// One group of a town at the market.
pub struct Buyer<'a> {
    pub heads: f64,
    /// The group's whole budget for the month's goods.
    pub money: f64,
    /// What a head has at hand of each need before buying.
    pub held: &'a [f64],
    pub weights: &'a [f64],
}

/// One town's market as its households find it.
pub struct Market<'a> {
    /// The month's prices, infinite for a good with no price here.
    pub price: &'a [f64],
    pub stock: &'a [f64],
    /// What every other buyer of the day's trade asked.
    pub others: &'a [f64],
    /// What the orders for plant asked.
    pub plant: &'a [f64],
    /// Whether the day's trade is served before plant (tree: "plant waits").
    pub plant_waits: bool,
}

/// What a town's clearing gave.
#[derive(Clone, Debug, Default)]
pub struct Cleared {
    /// What each group asked over all the rounds, by good.
    pub ask: Vec<Vec<f64>>,
    /// What it got.
    pub got: Vec<Vec<f64>>,
    /// What it paid for each need.
    pub spend: Vec<Vec<f64>>,
    /// What a head of it has of each need after buying (with what it held).
    pub had: Vec<Vec<f64>>,
    /// What it asked in the first round, at the month's prices with its whole budget.
    pub first: Vec<Vec<f64>>,
    /// The share of their asks the other buyers of the day's trade get.
    pub fill: Vec<f64>,
    /// The share the orders for plant get.
    pub fill_plant: Vec<f64>,
    pub rounds: usize,
}

impl Cleared {
    /// A town with nobody in it: its other buyers served as they ask.
    pub fn none(G: usize, S: usize) -> Cleared {
        Cleared {
            ask: vec![vec![0.0; G]; GROUPS],
            got: vec![vec![0.0; G]; GROUPS],
            spend: vec![vec![0.0; S]; GROUPS],
            had: vec![vec![0.0; S]; GROUPS],
            first: vec![vec![0.0; G]; GROUPS],
            fill: vec![1.0; G],
            fill_plant: vec![1.0; G],
            rounds: 0,
        }
    }
}

/// A town's market cleared together with its households' choice, within one
/// budget each. In the first round every group chooses at the month's prices
/// with its whole budget, and each good's stock is shared over all who asked
/// of it at one share, as the market always shared it. A group then holds what
/// it got, and the money it set aside for a need and could not spend buys that
/// need's goods still on the shelves; so a short loaf sends its shilling to the
/// next food. Money set aside for a need whose goods are all gone stays in the
/// purse and does not go to the next need: spent on other needs, it doubled
/// the households' spending in a new colony, where most shelves are bare, and
/// with it the money wage (planet 7's landfall, 1751 to 1785). The rounds end when one moves almost no money, or after `ROUNDS`. Plant is
/// served from what the day's trade leaves when it waits, else with the first
/// round. Prices do not move here.
pub fn clear_town(mk: &Market, buyers: &[Buyer], needs: &[Need], servers: &[Vec<(usize, f64)>]) -> Cleared {
    let G = mk.price.len();
    let S = needs.len();
    let K = buyers.len();
    let mut out = Cleared {
        ask: vec![vec![0.0; G]; K],
        got: vec![vec![0.0; G]; K],
        spend: vec![vec![0.0; S]; K],
        had: buyers.iter().map(|b| b.held.to_vec()).collect(),
        first: vec![vec![0.0; G]; K],
        fill: vec![1.0; G],
        fill_plant: vec![1.0; G],
        rounds: 0,
    };
    let cash: Vec<f64> = buyers.iter().map(|b| b.money.max(0.0)).collect();
    let all_money: f64 = cash.iter().sum();
    // each group's money set aside for each need and not yet spent
    let mut aside = vec![vec![0.0; S]; K];
    let mut left: Vec<f64> = mk.stock.iter().map(|&v| v.max(0.0)).collect();
    let mut price = mk.price.to_vec();
    let (mut low, mut more) = (vec![0.0; S], vec![0.0; S]);
    let mut parts: Vec<Vec<(usize, usize, f64, f64)>> = vec![Vec::new(); K];
    let mut each = Vec::new();
    for round in 0..ROUNDS {
        // the shop as each group finds it this round
        let shop = Shop::at(&price, servers, needs);
        let mut asked = vec![0.0; G];
        for (k, b) in buyers.iter().enumerate() {
            parts[k].clear();
            if !(b.heads > 0.0 && cash[k] > 0.0) {
                continue;
            }
            if round == 0 {
                choose(cash[k] / b.heads, needs, b.weights, &shop, &out.had[k], &mut low, &mut more);
            } else {
                // a need's own money, on its goods still there, in the need's mix
                for s in 0..S {
                    low[s] = 0.0;
                    let u = shop.unit[s];
                    more[s] = if aside[k][s] > 0.0 && u.is_finite() && u > 0.0 { aside[k][s] / b.heads / u } else { 0.0 };
                }
            }
            goods_of(&shop, &low, &more, &mut each);
            for &(s, g, q, per) in &each {
                let a = q * b.heads;
                if a > 0.0 {
                    asked[g] += a;
                    parts[k].push((s, g, a, per));
                    if round == 0 {
                        aside[k][s] += a * price[g];
                    }
                }
            }
        }
        // the stock shared at one share over all who asked of it
        let mut fill = vec![1.0; G];
        for g in 0..G {
            let mut want = asked[g];
            if round == 0 {
                want += mk.others[g];
                if !mk.plant_waits {
                    want += mk.plant[g];
                }
            }
            fill[g] = if want > 1e-12 { (left[g] / want).min(1.0) } else { 1.0 };
            left[g] = (left[g] - fill[g] * want).max(0.0);
        }
        if round == 0 {
            out.fill = fill.clone();
            for k in 0..K {
                for &(_, g, a, _) in &parts[k] {
                    out.first[k][g] += a;
                }
            }
        }
        let mut moved = 0.0;
        for (k, b) in buyers.iter().enumerate() {
            let mut paid = 0.0;
            for &(s, g, a, per) in &parts[k] {
                let got = a * fill[g];
                out.ask[k][g] += a;
                out.got[k][g] += got;
                let cost = got * price[g];
                out.spend[k][s] += cost;
                aside[k][s] = (aside[k][s] - cost).max(0.0);
                paid += cost;
                out.had[k][s] += got * per / b.heads;
            }
            moved += paid;
        }
        out.rounds = round + 1;
        if !(moved > 1e-9 * all_money) {
            break;
        }
        // what is no longer on the shelves cannot be had in the next round
        for g in 0..G {
            if !(left[g] > 1e-9) {
                price[g] = f64::INFINITY;
            }
        }
    }
    if mk.plant_waits {
        for g in 0..G {
            out.fill_plant[g] = if mk.plant[g] > 1e-12 { (left[g] / mk.plant[g]).min(1.0) } else { 1.0 };
        }
    } else {
        out.fill_plant = out.fill.clone();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn needs2() -> Vec<Need> {
        vec![Need { floor: 1.0, end: 1.7, width: 0.25 }, Need { floor: 0.0, end: f64::INFINITY, width: 0.25 }]
    }

    #[test]
    fn the_money_is_spent_exactly_and_the_end_holds() {
        let needs = needs2();
        let servers = vec![vec![(0, 1.0)], vec![(1, 1.0)]];
        let shop = Shop::at(&[1.0, 2.0], &servers, &needs);
        let (mut low, mut more) = (vec![0.0; 2], vec![0.0; 2]);
        for x in [0.3, 1.0, 1.5, 3.0, 10.0, 1e4] {
            choose(x, &needs, &[0.5, 0.5], &shop, &[0.0, 0.0], &mut low, &mut more);
            let spent = (low[0] + more[0]) * 1.0 + (low[1] + more[1]) * 2.0;
            assert!((spent - x).abs() < 1e-9 * x, "{x}: {spent}");
            assert!(low[0] + more[0] <= 1.7 + 1e-9);
        }
    }

    #[test]
    fn what_is_held_is_not_bought_again() {
        let needs = needs2();
        let servers = vec![vec![(0, 1.0)], vec![(1, 1.0)]];
        let shop = Shop::at(&[1.0, 2.0], &servers, &needs);
        let (mut low, mut more) = (vec![0.0; 2], vec![0.0; 2]);
        choose(3.0, &needs, &[0.5, 0.5], &shop, &[0.0, 0.0], &mut low, &mut more);
        let food = low[0] + more[0];
        choose(3.0, &needs, &[0.5, 0.5], &shop, &[1.2, 0.0], &mut low, &mut more);
        assert!(low[0] == 0.0 && low[0] + more[0] < food - 1.0 + 1e-9);
    }
}
