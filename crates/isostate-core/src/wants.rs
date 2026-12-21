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
//! and what a group could not get leaves its money in the purse. No good is
//! named here.

use isostate_globe::m;

/// The groups of a town, by what they live on: the hands live on wages (and on
/// the households' part of the dividends, pensions and the month's new money),
/// the owners on the rent of land, its royalties and their part of the works'
/// dividends (docs/rules/wants.md, "The groups").
pub const GROUPS: usize = 2;
pub const HANDS: usize = 0;
pub const OWNERS: usize = 1;
pub type ByGroup = [f64; GROUPS];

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

/// FOR ROUND FIVE'S TRIALS: `ISOSTATE_FLOOR_MIX=1` has a need's floor bought
/// of the goods that cost nearly the same a unit of it (`FLOOR_WIDTH`), where
/// the rule gave all of it to the one cheapest by a hair: at the price where
/// two foods cost the same a ration a whole town's floor went from one to the
/// other, and no line could price either steadily (the state page, round four).
pub fn floor_mix() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("ISOSTATE_FLOOR_MIX").is_ok_and(|v| v.trim() == "1"))
}

/// The logit's width over the goods that serve a need at its floor: two goods
/// a tenth apart in what a unit of the need costs are bought about three to
/// one, and one half as dear again hardly at all. Picked by hand.
pub const FLOOR_WIDTH: f64 = 0.1;
/// A good with less than this weight beside the cheapest is left out of the floor.
const FLOOR_LEAST: f64 = 1e-3;

/// Good by good, each one's weight in a need's floor where a unit of the need
/// costs `v` of it and `smin` of the cheapest (nothing past `FLOOR_LEAST`).
fn floor_weight(v: f64, smin: f64) -> f64 {
    let z = m::exp(-(v / smin - 1.0) / FLOOR_WIDTH);
    if z >= FLOOR_LEAST { z } else { 0.0 }
}

/// What a town's shops offer for each need at the prices a household faces.
#[derive(Clone, Debug, Default)]
pub struct Shop {
    /// The cost of a unit of the floor: at the cheapest good that serves it
    /// (infinite: none), or under `floor_mix` in the floor's mix.
    pub least: Vec<f64>,
    /// The cheapest good, and how many of it make a unit of the need.
    pub cheap: Vec<(usize, f64)>,
    /// The floor's mix: each good's quantity in a unit of the need at its floor
    /// (the cheapest alone, unless `floor_mix`).
    pub floor: Vec<Vec<(usize, f64)>>,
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
            floor: vec![Vec::new(); S],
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
                shop.floor[s].push(shop.cheap[s]);
                continue;
            }
            if floor_mix() {
                let (mut zsum, mut u) = (0.0, 0.0);
                for &(g, prop) in &servers[s] {
                    let v = price[g] / prop;
                    if prop > 0.0 && v.is_finite() {
                        zsum += floor_weight(v, smin);
                    }
                }
                for &(g, prop) in &servers[s] {
                    let v = price[g] / prop;
                    if prop > 0.0 && v.is_finite() {
                        let sh = floor_weight(v, smin) / zsum;
                        if sh > 0.0 {
                            u += sh * v;
                            shop.floor[s].push((g, sh / prop));
                        }
                    }
                }
                shop.least[s] = u;
            } else {
                shop.floor[s].push(shop.cheap[s]);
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
    choose_lam(x, needs, weights, shop, held, low, more);
}

/// What `choose` found besides the units: the worth of a shilling past the
/// floors (`lam`; none where the money did not reach past them), and the share
/// of the floors bought (`below`: 1 where the money reached them).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chose {
    pub lam: f64,
    pub below: f64,
}

impl Chose {
    /// A household with no money: it buys nothing.
    pub const NONE: Chose = Chose { lam: f64::NAN, below: 0.0 };
}

/// `choose`, saying also what it found (`Chose`): the line reads one good's
/// demand from it with the worth of a shilling held (`one_good`).
pub fn choose_lam(x: f64, needs: &[Need], weights: &[f64], shop: &Shop, held: &[f64], low: &mut [f64], more: &mut [f64]) -> Chose {
    let S = needs.len();
    low.iter_mut().for_each(|v| *v = 0.0);
    more.iter_mut().for_each(|v| *v = 0.0);
    if !(x > 0.0) {
        return Chose::NONE;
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
        return Chose { lam: f64::NAN, below: f };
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
        return Chose { lam: f64::NAN, below: 1.0 };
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
    Chose { lam, below: 1.0 }
}

/// What a household that chose as `ch` says (money `x` a head, as `choose`
/// had it) buys a head of good `g` were it to stand at `pg`, every other good
/// at `price`, with the worth of a shilling held where it was: one good's
/// demand, read along its own price. Only the needs `g` serves are read again
/// (`of_g`, from `serving`). At `pg` equal to `price[g]` it is what `choose`
/// bought, but for the rounding `choose` hands to the open needs.
#[allow(clippy::too_many_arguments)]
pub fn one_good(ch: Chose, x: f64, needs: &[Need], weights: &[f64], held: &[f64], servers: &[Vec<(usize, f64)>], of_g: &[usize], price: &[f64], g: usize, pg: f64) -> f64 {
    if !(x > 0.0) || !(ch.below > 0.0) {
        return 0.0;
    }
    let at = |k: usize| if k == g { pg } else { price[k] };
    let mut q = 0.0;
    for &s in of_g {
        // the need's row of the shop at these prices
        let mut smin = f64::INFINITY;
        let mut cheap = (usize::MAX, 0.0);
        for &(k, prop) in &servers[s] {
            let v = at(k) / prop;
            if prop > 0.0 && v.is_finite() && v < smin {
                smin = v;
                cheap = (k, 1.0 / prop);
            }
        }
        if !smin.is_finite() {
            continue;
        }
        let low = (needs[s].floor - held[s]).max(0.0);
        if floor_mix() && smin > 0.0 {
            let (mut zsum, mut zg, mut prop_g) = (0.0, 0.0, 0.0);
            for &(k, prop) in &servers[s] {
                let v = at(k) / prop;
                if prop > 0.0 && v.is_finite() {
                    let z = floor_weight(v, smin);
                    zsum += z;
                    if k == g {
                        zg = z;
                        prop_g = prop;
                    }
                }
            }
            if prop_g > 0.0 && zsum > 0.0 {
                q += low * ch.below * zg / zsum / prop_g;
            }
        } else if cheap.0 == g {
            q += low * ch.below * cheap.1;
        }
        if ch.below < 1.0 || !ch.lam.is_finite() || !(weights[s] > 0.0) {
            continue;
        }
        // the mix above the floor, and the need's cost a unit in it
        let (unit, share_g) = if !(smin > 0.0) {
            (smin, if cheap.0 == g { cheap.1 } else { 0.0 })
        } else {
            let theta = needs[s].width;
            let (mut zsum, mut u, mut zg, mut prop_g) = (0.0, 0.0, 0.0, 0.0);
            for &(k, prop) in &servers[s] {
                let v = at(k) / prop;
                if prop > 0.0 && v.is_finite() {
                    let z = m::exp(-(v / smin - 1.0) / theta);
                    zsum += z;
                    u += z * at(k) / prop;
                    if k == g {
                        zg = z;
                        prop_g = prop;
                    }
                }
            }
            (u / zsum, if prop_g > 0.0 { zg / zsum / prop_g } else { 0.0 })
        };
        if !(unit.is_finite() && unit > 0.0) || share_g == 0.0 {
            continue;
        }
        let b = weights[s];
        let room = needs[s].end - needs[s].floor;
        let c = if room.is_finite() { b / (unit * room) } else { 0.0 };
        let o = unit * (held[s] - needs[s].floor).max(0.0);
        let e = (b / (ch.lam + c) - o).max(0.0);
        q += e / unit * share_g;
    }
    q
}

/// The needs each good serves, by good: what `one_good` reads again.
pub fn serving(servers: &[Vec<(usize, f64)>], G: usize) -> Vec<Vec<usize>> {
    let mut out = vec![Vec::new(); G];
    for (s, list) in servers.iter().enumerate() {
        for &(g, prop) in list {
            if g < G && prop > 0.0 && !out[g].contains(&s) {
                out[g].push(s);
            }
        }
    }
    out
}

/// The goods of a choice, need by need: `(need, good, quantity, units of the
/// need a unit of the good serves)`, a head.
pub fn goods_of(shop: &Shop, low: &[f64], more: &[f64], out: &mut Vec<(usize, usize, f64, f64)>) {
    out.clear();
    for s in 0..low.len() {
        if low[s] > 0.0 {
            for &(g, per) in &shop.floor[s] {
                out.push((s, g, low[s] * per, 1.0 / per));
            }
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
    /// What each group asked, by good.
    pub ask: Vec<Vec<f64>>,
    /// What it got.
    pub got: Vec<Vec<f64>>,
    /// What it paid for each need.
    pub spend: Vec<Vec<f64>>,
    /// The share of their asks the other buyers of the day's trade get.
    pub fill: Vec<f64>,
    /// The share the orders for plant get.
    pub fill_plant: Vec<f64>,
}

impl Cleared {
    /// A town with nobody in it: its other buyers served as they ask.
    pub fn none(G: usize, S: usize) -> Cleared {
        Cleared {
            ask: vec![vec![0.0; G]; GROUPS],
            got: vec![vec![0.0; G]; GROUPS],
            spend: vec![vec![0.0; S]; GROUPS],
            fill: vec![1.0; G],
            fill_plant: vec![1.0; G],
        }
    }
}

/// A town's market cleared together with its households' choice, within one
/// budget each. Every group chooses at the month's prices with its whole
/// budget, and each good's stock is shared at one share over all who asked of
/// it, the other buyers of the day's trade with them, as the market always
/// shared it. What a group could not get of a good it seeks of the other goods
/// that serve the same need and are still on the shelf, cheapest a unit of the
/// need first, as far as the money it meant for the short good goes and no
/// further than the need it left unmet: a ration not had of milk is sought of
/// bread (round four of the supply turn, 20 December 2026: a town's whole
/// floor of food goes to the one food cheapest a ration, and where that one ran
/// short the town went hungry beside shelves of the others). What it still
/// could not get leaves its money in the purse: it is not spent again this
/// month. A second round spending everything a short good left on whatever is
/// still there doubled the households' spending in a new colony, where most
/// shelves are bare, and with it the money wage, so that no working of ore paid
/// (planet 7's landfall, 1751 to 1785); it waits for the rate, when money held
/// has a worth of its own (docs/designs/market.md). Plant is served from what
/// the day's trade leaves when it waits, else with the day's trade. Prices do
/// not move here.
pub fn clear_town(mk: &Market, buyers: &[Buyer], needs: &[Need], servers: &[Vec<(usize, f64)>]) -> Cleared {
    let G = mk.price.len();
    let S = needs.len();
    let K = buyers.len();
    let mut out = Cleared {
        ask: vec![vec![0.0; G]; K],
        got: vec![vec![0.0; G]; K],
        spend: vec![vec![0.0; S]; K],
        fill: vec![1.0; G],
        fill_plant: vec![1.0; G],
    };
    let shop = Shop::at(mk.price, servers, needs);
    let (mut low, mut more) = (vec![0.0; S], vec![0.0; S]);
    let mut parts: Vec<Vec<(usize, usize, f64, f64)>> = vec![Vec::new(); K];
    let mut each = Vec::new();
    let mut asked = vec![0.0; G];
    for (k, b) in buyers.iter().enumerate() {
        let cash = b.money.max(0.0);
        if !(b.heads > 0.0 && cash > 0.0) {
            continue;
        }
        choose(cash / b.heads, needs, b.weights, &shop, b.held, &mut low, &mut more);
        goods_of(&shop, &low, &more, &mut each);
        for &(s, g, q, prop) in &each {
            let a = q * b.heads;
            if a > 0.0 {
                asked[g] += a;
                parts[k].push((s, g, a, prop));
            }
        }
    }
    // the stock shared at one share over all who asked of it
    let mut left = vec![0.0; G];
    for g in 0..G {
        let mut want = asked[g] + mk.others[g];
        if !mk.plant_waits {
            want += mk.plant[g];
        }
        let stock = mk.stock[g].max(0.0);
        out.fill[g] = if want > 1e-12 { (stock / want).min(1.0) } else { 1.0 };
        left[g] = (stock - out.fill[g] * want).max(0.0);
    }
    // what each group did not get of each need, in units of the need, and the money it meant for it
    let mut unmet = vec![vec![0.0; S]; K];
    let mut meant = vec![vec![0.0; S]; K];
    for k in 0..K {
        for &(s, g, a, prop) in &parts[k] {
            let got = a * out.fill[g];
            out.ask[k][g] += a;
            out.got[k][g] += got;
            out.spend[k][s] += got * mk.price[g];
            if got < a {
                unmet[k][s] += (a - got) * prop;
                meant[k][s] += (a - got) * mk.price[g];
            }
        }
    }
    // sought of the other goods of the need still on the shelf, cheapest a unit of the need
    // first, shared over the groups as they seek it
    for s in 0..S {
        if !(0..K).any(|k| unmet[k][s] > 0.0 && meant[k][s] > 0.0) {
            continue;
        }
        let mut by: Vec<(f64, usize, f64)> = servers[s]
            .iter()
            .filter(|&&(g, prop)| g < G && prop > 0.0 && left[g] > 0.0 && mk.price[g].is_finite() && mk.price[g] >= 0.0)
            .map(|&(g, prop)| (mk.price[g] / prop, g, prop))
            .collect();
        by.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        for &(_, g, prop) in &by {
            let price = mk.price[g];
            let seek: Vec<f64> = (0..K)
                .map(|k| {
                    let by_need = unmet[k][s] / prop;
                    let by_money = if price > 0.0 { meant[k][s] / price } else { f64::INFINITY };
                    by_need.min(by_money).max(0.0)
                })
                .collect();
            let all: f64 = seek.iter().sum();
            if !(all > 0.0) {
                continue;
            }
            let share = (left[g] / all).min(1.0);
            for k in 0..K {
                let got = seek[k] * share;
                if got > 0.0 {
                    out.ask[k][g] += got;
                    out.got[k][g] += got;
                    out.spend[k][s] += got * price;
                    unmet[k][s] = (unmet[k][s] - got * prop).max(0.0);
                    meant[k][s] = (meant[k][s] - got * price).max(0.0);
                }
            }
            left[g] = (left[g] - all * share).max(0.0);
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
