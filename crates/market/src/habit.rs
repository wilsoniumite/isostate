//! What people bring to market: a list instead of an order, a part of the shelf instead of
//! all of it, and a guess at the price that is their own.

use crate::{BY_COST, BY_LAST, BY_SEASON, BY_SLOW, HOLDS, Habit, MARGIN, RAW_BY_COST, RAW_BY_LAST, RAW_BY_SEASON, RAW_BY_SLOW, STEP, Seen, Weights};
use base::*;

pub(crate) fn pace(shelf: Amount, days_left: f64, every: f64) -> Amount {
    if shelf.0 <= 0 {
        return Amount::NONE;
    }
    // One market or less until more comes: all of it.
    if !(days_left > every) || every <= 0.0 {
        return shelf;
    }
    shelf.share(every / days_left).max(Amount(1))
}

/// How much is wanted at each of the four steps, all dearer steps counted in, beside what is
/// wanted at the price expected.
const WANTED: [f64; 4] = [0.45, 0.75, 1.0, 1.35];

/// Where on the falling curve each step ends. The curve goes through `amount` at `worth`; a
/// stair that is to lie along it changes from one step to the next at the amount half way
/// between them, by ratio. Above the first step nothing is wanted: the curve is there down
/// to about the half of that step.
const ENDS: [f64; 4] = [0.225, 0.581, 0.866, 1.162];

pub(crate) fn steps(worth: Price, amount: Amount, bends: f64) -> [(Price, Amount); 4] {
    let mut out = [(Price(0), Amount::NONE); 4];
    if worth.0 <= 0 || amount.0 <= 0 {
        return out;
    }
    // Something wanted at any price would have steps at endless prices. A hundredth is as
    // good as that: the first step then stands beyond any purse.
    let bends = if bends > 0.01 { bends } else { 0.01 };
    let mut before = Amount::NONE;
    for (i, step) in out.iter_mut().enumerate() {
        let price = worth.to_f64() * maths::pow(ENDS[i], -1.0 / bends);
        let upto = if WANTED[i] == 1.0 { amount } else { amount.times(WANTED[i]) };
        // Far more than any coin, and still a number that can be reckoned with.
        *step = (Price::from_f64(price.min(1e9)), upto - before);
        before = upto;
    }
    out
}

pub(crate) fn draw(givens: &Givens, luck: Chance, patience: f64, spread: f64) -> Habit {
    let around = |what: &str, middle: f64| luck.why(what).around(middle, spread);
    // A player can set a weight to nothing, and even all four of them.
    let weigh = |of: [&Given; 4]| {
        let [last, slow, season, cost] = [("by last", of[0]), ("by slow", of[1]), ("by season", of[2]), ("by cost", of[3])].map(|(what, given)| around(what, givens.get(given).max(0.0)));
        let sum = (last + slow + season + cost).max(f64::MIN_POSITIVE);
        Weights { last: last / sum, slow: slow / sum, season: season / sum, cost: cost / sum }
    };
    Habit {
        made: weigh([&BY_LAST, &BY_SLOW, &BY_SEASON, &BY_COST]),
        raw: weigh([&RAW_BY_LAST, &RAW_BY_SLOW, &RAW_BY_SEASON, &RAW_BY_COST]),
        patience: around("patience", patience),
        margin: around("margin", givens.get(&MARGIN)),
        step: around("step", givens.get(&STEP)),
        holds: around("holds", givens.get(&HOLDS)),
    }
}

/// The mean by ratio, so that a price ten times too high for a week pulls no harder than one
/// ten times too low. What cannot be seen is left out, and the rest carries its weight. Where
/// nothing at all is to be seen that one gives any weight to, one's own cost is all there is to go by.
pub(crate) fn expects(habit: &Habit, seen: &Seen, cost: Option<Price>) -> Option<Price> {
    let (mut sum, mut weight) = (0.0, 0.0);
    let by = if seen.raw { &habit.raw } else { &habit.made };
    for (price, w) in [(seen.last, by.last), (seen.slow, by.slow), (seen.year_ago, by.season), (cost, by.cost)] {
        if let Some(price) = price
            && price.0 > 0
            && w > 0.0
        {
            sum += w * maths::ln(price.to_f64());
            weight += w;
        }
    }
    if weight > 0.0 { Some(Price::from_f64(maths::exp(sum / weight)).max(Price(1))) } else { cost.filter(|c| c.0 > 0) }
}

/// A price answers the stock that is there (design page 10). The step is whole when the shelf
/// is empty or overfull, and fades to nothing as it comes to what is wanted, so an ask comes
/// to rest instead of hopping about.
pub(crate) fn next_ask(habit: &Habit, last: Price, floor: Price, weeks_in_stock: f64, weeks_wanted: f64) -> Price {
    let (has, wants) = (weeks_in_stock.max(0.0), weeks_wanted.max(0.0));
    let lacks = if has + wants > 0.0 { (wants - has) / (wants + has) } else { 0.0 };
    // The same step up and down by ratio: ten weeks up and ten down end where they began.
    last.times(maths::exp(habit.step * lacks)).max(floor)
}

/// How far a price of the day answers the heap: the root of how much too large or too small it is, as with the
/// farms' own barns. A tenth less corn made it three tenths dearer in England (Davenant 1699), which is a good
/// deal more; but whoever looks at his own heap does not know how large the others are.
pub(crate) fn of_the_day(worth: Price, floor: Price, has: f64, wants: f64) -> Price {
    let (has, wants) = (has.max(0.0), wants.max(0.0));
    let times = if has + wants > 0.0 && wants > 0.0 { maths::sqrt(2.0 * wants / (has + wants)) } else { 1.0 };
    worth.times(times).max(floor)
}

pub(crate) fn next_among(habit: &Habit, last: Price, floor: Price, has: f64, wants: f64, others: Option<Price>, vain: f64) -> Price {
    let would = next_ask(habit, last, floor, has, wants);
    if would <= last { return would; }
    let (Some(others), true) = (others, last.0 > 0) else { return would };
    let up = maths::ln(would.to_f64() / last.to_f64());
    let as_theirs = maths::ln(others.max(Price(1)).to_f64() / last.to_f64()).clamp(0.0, up);
    last.times(maths::exp(as_theirs + (up - as_theirs) * vain.clamp(0.0, 1.0))).max(floor)
}

pub(crate) fn tag(habit: &Habit, stands: Price, would: Price, floor: Price) -> Price {
    if stands.0 <= 0 || stands < floor { return would.max(floor); }
    // As far up as down, by ratio.
    let off = maths::ln(would.max(Price(1)).to_f64() / stands.to_f64()).abs();
    if off >= maths::ln(1.0 + habit.holds.max(0.0)) { would.max(floor) } else { stands }
}

pub(crate) fn passes_on(habit: &Habit, ask: Price, cost_was: f64, cost_is: f64) -> Price {
    if ask.0 <= 0 || cost_was <= 0.0 || cost_is <= 0.0 { return ask; }
    ask.times(maths::pow(cost_is / cost_was, habit.made.cost.clamp(0.0, 1.0)))
}
