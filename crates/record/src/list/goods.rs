//! Every ware in every town: what it costs, who makes it, who goes without.

use super::*;
use crate::{Over::*, Scale::*, Sum::*};
use board::{CostParts, WareLine, Who};
use books::Why;
use facts::Ware;

pub(super) const LIST: &[Measure] = &[
    // What one cost here: what was paid in the month, each market weighed by what was sold on it, and not what the last of them asked. One
    // market day stood for a whole month once, and a week in which fruit was scarce made it a fifth of all that the country produced.
    Measure::new("price", Unit::PoundsEach, TownWares, Ratio, Mean, WeighedBy("sold"), |s, put| {
        wares(s, |t, w, l| if let Some(p) = l.went_for() { put(At::TownWare(t, w), p.to_f64() as f32); });
    }),
    // What those paid for it who use it themselves, and no merchant who sells it again.
    Measure::new("use_price", Unit::PoundsEach, TownWares, Ratio, Mean, WeighedBy("used"), |s, put| {
        wares(s, |t, w, l| if let Some(p) = l.use_paid { put(At::TownWare(t, w), p.to_f64() as f32); });
    }),
    // What it would cost to make here by the cheapest way known here, whatever comes along with it bearing its part ([`board::Shown`]).
    Measure::new("cost", Unit::PoundsEach, TownWares, Ratio, Mean, WeighedBy("made"), |s, put| {
        costs(s, |t, w, l| if let Some(c) = l.cost { put(At::TownWare(t, w), c.to_f64() as f32); });
    }),
    Measure::passes("made", Unit::OfGood, TownWares, Ratio, Mean, Add, |s, put| amounts(s, put, |l| l.made)).nought(),
    Measure::passes("used", Unit::OfGood, TownWares, Ratio, Mean, Add, |s, put| {
        wares(s, |t, w, l| if let Some(v) = a_year(used(s, w, l)) { put(At::TownWare(t, w), v); });
    })
    .nought(),
    Measure::passes("sold", Unit::OfGood, TownWares, Ratio, Mean, Add, |s, put| amounts(s, put, |l| l.sold)).nought(),
    // Wanted and not to be had, by whomever: users, dealers who would carry it off or lay it by, and people who only fill a
    // store. For whoever makes it they are customers alike. What people went without is `unmet`.
    Measure::passes("short", Unit::OfGood, TownWares, Ratio, Mean, Add, |s, put| amounts(s, put, |l| l.all_lack())).nought(),
    // What those went without who would have used it here: neither merchants who would carry it off, whose customers are counted
    // in the other town, nor whoever only wants to fill a store and asks for the same again each week.
    Measure::passes("unmet", Unit::OfGood, TownWares, Ratio, Mean, Add, |s, put| amounts(s, put, |l| l.users_lack())).nought(),
    // And all the rest of what was wanted in vain: orders of dealers, and stores that somebody would fill.
    Measure::passes("dealers_short", Unit::OfGood, TownWares, Ratio, Mean, Add, |_, _| {}).two("short", "unmet", beyond).nought(),
    // All that was wanted here for use.
    Measure::passes("demand", Unit::OfGood, TownWares, Ratio, Mean, Add, |s, put| {
        wares(s, |t, w, l| if let Some(v) = a_year(used_up(s, w, l) + l.users_lack()) { put(At::TownWare(t, w), v); });
    })
    .nought(),
    // Brought from other towns and sent to them.
    Measure::passes("came", Unit::OfGood, TownWares, Ratio, Mean, Add, |s, put| amounts(s, put, |l| l.came)).nought(),
    Measure::passes("went", Unit::OfGood, TownWares, Ratio, Mean, Add, |s, put| amounts(s, put, |l| l.went)).nought(),
    Measure::new("stored", Unit::OfGood, TownWares, Ratio, Mean, Add, |s, put| {
        wares(s, |t, w, l| if l.stored.is_some() { put(At::TownWare(t, w), l.stored.to_f64() as f32); });
    })
    .nought(),
    // People by the trade they work in: the wares are hours of trades.
    Measure::new("workers", Unit::Count, TownWares, Ratio, Mean, Add, workers).nought(),
    // ------------------------------------------------------------ made of two others
    // How far the price lies above what making it costs.
    Measure::new("price_over_cost", Unit::Share, TownWares, Sides, Mean, Mean, |s, put| {
        costs(s, |t, w, l| {
            let price = s.board.wares[(t, w)].went_for().map(|p| p.to_f64() as f32);
            if let Some(v) = over(price, l.cost.map(|c| c.to_f64() as f32)) { put(At::TownWare(t, w), v); }
        });
    })
    .two("price", "cost", over),
    Measure::passes("surplus", Unit::OfGood, TownWares, Sides, Mean, Add, |s, put| {
        wares(s, |t, w, l| if let Some(v) = less(bare(l.made), bare(used(s, w, l))) { put(At::TownWare(t, w), ByYear::of(v)); });
    })
    .two("made", "used", less),
    Measure::passes("balance", Unit::OfGood, TownWares, Sides, Mean, Add, |_, _| {}).two("made", "demand", less),
    // Of all that was wanted for use, the share that was not to be had.
    Measure::new("want", Unit::Share, TownWares, Even, Mean, Mean, |s, put| {
        wares(s, |t, w, l| if let Some(v) = share(bare(l.users_lack()), bare(used_up(s, w, l))) { put(At::TownWare(t, w), v); });
    })
    .two("unmet", "demand", |unmet, all| share(unmet, less(all, unmet))),
    // How long the stores would last.
    Measure::new("stores", Unit::Weeks, TownWares, Ratio, Mean, Mean, |s, put| {
        wares(s, |t, w, l| if let Some(v) = weeks(Some(l.stored.to_f64() as f32), bare(l.used)) { put(At::TownWare(t, w), v); });
    })
    .two("stored", "used", weeks),
    // For each head of all who live in the town and round it.
    Measure::passes("use_a_head", Unit::OfGood, TownWares, Ratio, Mean, Mean, |s, put| {
        let mut all = vec![0.0f32; s.board.towns.len()];
        for (_, g) in s.board.groups_alive() { if let Some(n) = all.get_mut(g.town.index()) { *n += (g.women + g.men + g.children) as f32; } }
        wares(s, |t, w, l| if let Some(v) = a_head(bare(used(s, w, l)), Some(all[t.index()])) { put(At::TownWare(t, w), ByYear::of(v)); });
    })
    .two("used", "all_people", a_head),
    Measure::passes("made_value", Unit::Pounds, TownWares, Ratio, Mean, Add, |s, put| worth(s, put, |_, l| l.made)).two("made", "price", times).nought(),
    Measure::passes("used_value", Unit::Pounds, TownWares, Ratio, Mean, Add, |s, put| worth(s, put, |w, l| used(s, w, l))).two("used", "price", times).nought(),
    Measure::passes("sold_value", Unit::Pounds, TownWares, Ratio, Mean, Add, |s, put| worth(s, put, |_, l| l.sold)).two("sold", "price", times).nought(),
    // ------------------------------------------------------------ the whole region
    // In how many towns somebody makes it.
    Measure::new("towns_making", Unit::Count, Wares, Even, Last, Last, |s, put| {
        let mut many = vec![0u32; s.facts.wares.len()];
        wares(s, |_, w, l| if l.made.is_some() { many[w.index()] += 1; });
        for (w, n) in many.iter().enumerate().filter(|n| *n.1 > 0) { put(At::Ware(WareId::new(w)), *n as f32); }
    })
    .nought(),
    // What goes into it, in the mean of all towns that make it.
    Measure::new("cost_goods", Unit::PoundsEach, Wares, Ratio, Mean, Last, |s, put| part(s, put, |p| p.goods)),
    Measure::new("cost_fuel", Unit::PoundsEach, Wares, Ratio, Mean, Last, |s, put| part(s, put, |p| p.fuel)),
    Measure::new("cost_wages", Unit::PoundsEach, Wares, Ratio, Mean, Last, |s, put| part(s, put, |p| p.wages)),
    Measure::new("cost_ground", Unit::PoundsEach, Wares, Ratio, Mean, Last, |s, put| part(s, put, |p| p.ground)),
    Measure::new("cost_wear", Unit::PoundsEach, Wares, Ratio, Mean, Last, |s, put| part(s, put, |p| p.wear)),
    Measure::new("cost_waiting", Unit::PoundsEach, Wares, Ratio, Mean, Last, |s, put| part(s, put, |p| p.waiting)),
    Measure::new("cost_carriage", Unit::PoundsEach, Wares, Ratio, Mean, Last, |s, put| part(s, put, |p| p.carriage)),
    // Hours of common work in one, everything followed to the ground: what got cheaper,
    // glass or bread, whatever a pound was worth.
    Measure::new("hours_in", Unit::HoursOfWork, Wares, Ratio, Mean, Last, |s, put| mean_of_makers(s, put, |l| Some(l.hours as f64))),
    // Who uses it up: coin spent on it by the year, by who paid.
    Measure::passes("bought_by_people", Unit::Pounds, Wares, Ratio, Mean, Last, |s, put| bought(s, put, |w| matches!(w, Who::People(_)))).nought(),
    Measure::passes("bought_by_works", Unit::Pounds, Wares, Ratio, Mean, Last, |s, put| bought(s, put, |w| w == Who::Works)).nought(),
    Measure::passes("bought_by_builders", Unit::Pounds, Wares, Ratio, Mean, Last, |s, put| bought(s, put, |w| w == Who::Projects)).nought(),
    Measure::passes("bought_by_merchants", Unit::Pounds, Wares, Ratio, Mean, Last, |s, put| bought(s, put, |w| w == Who::Merchants)).nought(),
    Measure::passes("bought_by_public", Unit::Pounds, Wares, Ratio, Mean, Last, |s, put| bought(s, put, |w| matches!(w, Who::Councils | Who::State))).nought(),
];

// ---------------------------------------------------------------- two into one

fn over(price: Option<f32>, cost: Option<f32>) -> Option<f32> {
    both(price, cost).filter(|v| v.1 > 0.0).map(|(p, c)| p / c - 1.0)
}
/// Nothing at all of either is not a balance of nought: nobody there has to do with it.
fn less(a: Option<f32>, b: Option<f32>) -> Option<f32> {
    let (a, b) = (a.unwrap_or(0.0), b.unwrap_or(0.0));
    (a != 0.0 || b != 0.0).then_some(a - b)
}
fn share(short: Option<f32>, sold: Option<f32>) -> Option<f32> {
    let (short, sold) = (short.unwrap_or(0.0).max(0.0), sold.unwrap_or(0.0).max(0.0));
    (short + sold > 0.0).then(|| short / (short + sold))
}
/// What of a sum is not in one of its parts.
fn beyond(all: Option<f32>, part: Option<f32>) -> Option<f32> { all.map(|a| (a - part.unwrap_or(0.0)).max(0.0)) }
fn weeks(stored: Option<f32>, used: Option<f32>) -> Option<f32> {
    let used = used.filter(|u| *u > 0.0)?;
    Some(stored.unwrap_or(0.0) / used * (DAYS_IN_YEAR as f32 / 7.0))
}
fn a_head(used: Option<f32>, people: Option<f32>) -> Option<f32> {
    both(used, people).filter(|v| v.0 > 0.0 && v.1 > 0.0).map(|(u, p)| u / p)
}
fn times(amount: Option<f32>, price: Option<f32>) -> Option<f32> { both(amount, price).map(|(a, p)| a * p) }

// ---------------------------------------------------------------- reading the board

fn a_year(much: ByMonth<Amount>) -> Option<ByYear<f32>> { much.is_some().then(|| much.a_year().kept()) }
/// The same for whoever makes one figure of two, as they are made of two that are kept ([`Measure::two`]).
fn bare(much: ByMonth<Amount>) -> Option<f32> { a_year(much).map(|x| x.0) }

/// What was used here of a ware. A song, a haircut and electricity are used as they are sold, and nobody writes that down a second time: of these it is
/// all that was sold and did not go to another town.
fn used(s: &Sight, w: WareId, l: &WareLine) -> ByMonth<Amount> {
    match s.facts.wares[w] { Ware::Good(g) if s.facts.goods[g].spoils_a_day > 0.99 => l.used.max(l.sold - l.went), _ => l.used }
}
/// The same with hours, rooms and loans. Nobody writes down what these are used for: they are used by whoever has bought them.
fn used_up(s: &Sight, w: WareId, l: &WareLine) -> ByMonth<Amount> {
    match s.facts.wares[w] { Ware::Good(_) => used(s, w, l), _ => l.used.max(l.sold) }
}

/// Every ware of every town that stands.
fn wares(s: &Sight, mut each: impl FnMut(TownId, WareId, &WareLine)) {
    let rows = s.board.wares.rows();
    for (t, _) in s.board.towns_alive().filter(|(t, _)| t.index() < rows) {
        for (w, line) in s.board.wares.row(t).iter().enumerate() { each(t, WareId::new(w), line); }
    }
}

/// Every good that somebody could make, in every town that stands.
fn costs(s: &Sight, mut each: impl FnMut(TownId, WareId, &board::Shown)) {
    let rows = s.board.costs.rows().min(s.board.wares.rows());
    for (t, _) in s.board.towns_alive().filter(|(t, _)| t.index() < rows) {
        for (g, line) in s.board.costs.row(t).iter().enumerate() {
            if line.shown.cost.is_none() { continue; }
            if let Some(w) = s.facts.find.good_ware.get(GoodId::new(g)) { each(t, *w, &line.shown); }
        }
    }
}

fn amounts(s: &Sight, put: Put<ByYear<f32>>, of: impl Fn(&WareLine) -> ByMonth<Amount>) {
    wares(s, |t, w, l| if let Some(v) = a_year(of(l)) { put(At::TownWare(t, w), v); });
}

fn worth(s: &Sight, put: Put<ByYear<f32>>, of: impl Fn(WareId, &WareLine) -> ByMonth<Amount>) {
    wares(s, |t, w, l| if let Some((v, price)) = a_year(of(w, l)).zip(l.went_for()) { put(At::TownWare(t, w), v * price.to_f64() as f32); });
}

fn workers(s: &Sight, put: Put) {
    let trades = s.facts.trades.len();
    let mut many = vec![0u32; s.board.towns.len() * trades];
    for (_, g) in s.board.groups_alive() {
        let Some(trade) = g.trade else { continue };
        if let Some(n) = many.get_mut(g.town.index() * trades + trade.index()) { *n += g.at_work; }
    }
    for (i, n) in many.iter().enumerate().filter(|n| *n.1 > 0) {
        put(At::TownWare(TownId::new(i / trades), s.facts.ware(Ware::Hours(TradeId::new(i % trades)))), *n as f32);
    }
}

/// The mean over the towns that make a good, by how much each makes. Where nobody makes it
/// yet, the mean of what it would cost in all towns that could.
fn mean_of_makers(s: &Sight, put: Put, of: impl Fn(&board::Shown) -> Option<f64>) {
    // Sum and weight over the makers, then over all.
    let mut sums = vec![[0.0f64; 4]; s.facts.wares.len()];
    costs(s, |t, w, l| {
        let Some(v) = of(l) else { return };
        let made = s.board.wares[(t, w)].made.to_f64().0.max(0.0);
        let sum = &mut sums[w.index()];
        sum[0] += v * made;
        sum[1] += made;
        sum[2] += v;
        sum[3] += 1.0;
    });
    for (w, [v, made, all, towns]) in sums.into_iter().enumerate() {
        let at = At::Ware(WareId::new(w));
        if made > 0.0 { put(at, (v / made) as f32); } else if towns > 0.0 { put(at, (all / towns) as f32); }
    }
}

fn part(s: &Sight, put: Put, of: impl Fn(&CostParts) -> f32) { mean_of_makers(s, put, |l| Some(of(&l.parts) as f64)); }

fn bought(s: &Sight, put: Put<ByYear<f32>>, by: impl Fn(Who) -> bool) {
    let mut sums = vec![ByMonth::<Coin>::NONE; s.facts.wares.len()];
    for line in s.board.paid.iter().filter(|l| by(l.from)) {
        if let Why::Bought(w) = line.why && let Some(sum) = sums.get_mut(w.index()) { *sum += line.coin; }
    }
    for (w, coin) in sums.iter().enumerate().filter(|c| c.1.is_some()) { put(At::Ware(WareId::new(w)), coin.a_year().kept()); }
}
