//! What no single part of the economy could notice, because it takes a memory: that a price
//! has run far from its usual level, that nobody makes a thing any more, that a town has
//! passed ten thousand, that coal gives more heat than wood.
//!
//! Looked for once, at the end of each month, and written down like any other happening. So
//! a mark is found again on the card of the good or the town it is about, and the news of
//! 1890 reads the same in 1900 and in 2050, when the months of 1890 are long gone.

use crate::told::mark;
use crate::{At, Figure, MeasureId, Page, Record, Sight, WHOLE, ask};
use base::calendar::DAYS_IN_YEAR;
use base::*;
use board::{Happening, LivesOn, Thing, What};
use facts::Ware;

/// How far a price has to be from the mean of three years to be news.
const FAR: f32 = 1.6;
/// Months that make the usual level, and the latest of them, which are left out: they are
/// part of the run.
const USUAL: usize = 36;
const TOO_LATE: usize = 3;
/// Where people begin to count a town, and a region.
const TOWN_FROM: f64 = 10_000.0;
const REGION_FROM: f64 = 100_000.0;

pub(crate) fn look(r: &mut Record, s: &Sight) {
    let mut new = Vec::new();
    prices(r, s, &mut new);
    gone(r, s, &mut new);
    people(r, s, &mut new);
    heat(r, s, &mut new);
    wage(r, s, &mut new);
    r.told.add(new);
}

/// A figure of every ware for the whole region, by their numbers.
fn row(r: &Record, page: &Page, key: &str, many: usize) -> Vec<f32> {
    let mut out = vec![f32::NAN; many];
    let Some(id) = MeasureId::of(key) else { return out };
    for (at, v) in ask::every(r, page, id, At::Region) {
        if let At::Ware(w) = at && let Some(to) = out.get_mut(w.index()) { *to = v; }
    }
    out
}

/// The mean of each ware over some pages, where at least so many of them have it.
fn mean(rows: &[Vec<f32>], many: usize, least: usize) -> Vec<f32> {
    (0..many)
        .map(|w| {
            let (sum, n) = rows.iter().map(|r| r[w]).filter(|v| !v.is_nan()).fold((0.0, 0), |(s, n), v| (s + v, n + 1));
            if n >= least.max(1) { sum / n as f32 } else { f32::NAN }
        })
        .collect()
}

fn once(r: &Record, what: What, said: &Said) -> bool { mark(said).is_some_and(|m| !r.told.has((what, m))) }

fn tell(s: &Sight, what: What, of: Vec<Thing>, at: Option<Spot>, said: Said, because: Option<Said>, weight: f32) -> Happening {
    Happening { day: s.day, what, of, at, said, because, weight }
}

/// What share of all that is sold each ware is, by value.
fn shares(r: &Record, page: &Page, many: usize) -> Vec<f32> {
    let (sold, price) = (row(r, page, "sold", many), row(r, page, "price", many));
    let value: Vec<f32> = sold.iter().zip(&price).map(|(a, p)| if (a * p).is_nan() { 0.0 } else { a * p }).collect();
    let all: f32 = value.iter().sum::<f32>().max(1.0);
    value.into_iter().map(|v| v / all).collect()
}

fn prices(r: &Record, s: &Sight, new: &mut Vec<Happening>) {
    let n = r.months.len();
    if n < USUAL / 2 + TOO_LATE + 1 { return; }
    let many = s.facts.wares.len();
    let (now, before) = (&r.months[n - 1], &r.months[(n - 1).saturating_sub(USUAL)..n - 1 - TOO_LATE]);
    let rows: Vec<Vec<f32>> = before.iter().map(|p| row(r, p, "price", many)).collect();
    let (price, usual) = (row(r, now, "price", many), mean(&rows, many, USUAL / 3));
    let share = shares(r, now, many);
    for (w, ware) in s.facts.wares.iter() {
        let Ware::Good(good) = *ware else { continue };
        let (p, u) = (price[w.index()], usual[w.index()]);
        if p.is_nan() || u.is_nan() || u <= 0.0 || p <= 0.0 || (p / u < FAR && u / p < FAR) { continue; }
        // Bread that costs twice as much is news. A telescope that does is not.
        let far = (maths::ln((p / u) as f64).abs() / maths::ln(FAR as f64)) as f32;
        let weight = far * (share[w.index()] * 100.0).sqrt();
        if weight < 0.5 { continue; }
        let word = if p > u { "record.price_up" } else { "record.price_down" };
        // That it ran away in one town the world has told, week by week. Here it is the whole
        // region's price, and that is told once in three years for each way it goes.
        let told = r.told.about(Thing::Good(good)).iter().rev().any(|h| h.said.word.0 == word && s.day - h.day < 3 * DAYS_IN_YEAR);
        if told { continue; }
        let said = Said::new(word)
            .with(Arg::Good(good))
            .with(Arg::Number((p / u) as f64, Unit::Ratio))
            .with(Arg::Price(Price::from_f64(u as f64)))
            .with(Arg::Price(Price::from_f64(p as f64)));
        let because = why_price(r, before, now, w, good, many, p - u);
        new.push(tell(s, What::PriceRan, vec![Thing::Good(good)], None, said, because, weight));
    }
}

/// The seven parts of a cost, and what each is called.
pub(crate) const PARTS: [&str; 7] = ["cost_goods", "cost_fuel", "cost_wages", "cost_ground", "cost_wear", "cost_waiting", "cost_carriage"];

/// The part of the cost that moved with the price, if one makes up a good part of the move;
/// else, when a price rose, whether there was enough of it.
fn why_price(r: &Record, before: &[Page], now: &Page, w: WareId, good: GoodId, many: usize, by: f32) -> Option<Said> {
    let part = |page: &Page, key: &str| Figure::of(key, At::Ware(w)).map(|f| ask::on_page(r, f, page)).filter(|v| !v.is_nan());
    let mut most: Option<(f32, &str, f32, f32)> = None;
    for key in PARTS {
        let some: Vec<f32> = before.iter().step_by(6).filter_map(|p| part(p, key)).collect();
        let (Some(to), false) = (part(now, key), some.is_empty()) else { continue };
        let from = some.iter().sum::<f32>() / some.len() as f32;
        let share = (to - from) / by;
        if share > 0.4 && most.is_none_or(|m| share > m.0) { most = Some((share, key, from, to)); }
    }
    if let Some((_, key, from, to)) = most {
        let price = |v: f32| Arg::Price(Price::from_f64(v as f64));
        return Some(Said::new(Word::from(format!("record.why.{key}"))).with(Arg::Good(good)).with(price(from)).with(price(to)));
    }
    let want = row(r, now, "want", many)[w.index()];
    (by > 0.0 && want > 0.1).then(|| Said::new("record.why.short").with(Arg::Good(good)).with(Arg::Number(want as f64, Unit::Share)))
}

/// Made for years, and for twelve months by nobody.
fn gone(r: &Record, s: &Sight, new: &mut Vec<Happening>) {
    let n = r.months.len();
    if n < USUAL { return; }
    let many = s.facts.wares.len();
    let made: Vec<Vec<f32>> = r.months[n - USUAL..].iter().map(|p| row(r, p, "made", many)).collect();
    let (old, year) = made.split_at(USUAL - 12);
    let share = shares(r, &r.months[n - 13], many);
    for (w, ware) in s.facts.wares.iter() {
        let Ware::Good(good) = *ware else { continue };
        let i = w.index();
        // The month that makes it twelve is the one in which it is told.
        let since = old[old.len() - 1][i] > 0.0 && old.iter().filter(|m| m[i] > 0.0).count() >= 12;
        if !since || year.iter().any(|m| m[i] > 0.0) { continue; }
        let weight = 0.3 + (share[i] * 100.0).sqrt();
        new.push(tell(s, What::GoodGone, vec![Thing::Good(good)], None, Said::new("record.gone").with(Arg::Good(good)), None, weight));
    }
}

/// The largest round number of one, two or five and noughts that lies between two counts.
fn passed(before: f64, now: f64, from: f64) -> Option<f64> {
    let (mut mark, mut found) = (from, None);
    while mark <= now && mark < 1.0e12 {
        for times in [1.0, 2.0, 5.0] {
            if before < mark * times && mark * times <= now { found = Some(mark * times); }
        }
        mark *= 10.0;
    }
    found
}

fn people(r: &Record, s: &Sight, new: &mut Vec<Happening>) {
    let [.., before, now] = &r.months[..] else { return };
    let of = |page: &Page, key: &str, at: At| Figure::of(key, at).map(|f| ask::on_page(r, f, page)).filter(|v| !v.is_nan()).map(f64::from);
    for (t, line) in s.board.towns_alive().filter(|(_, l)| l.people as f64 >= TOWN_FROM) {
        let (Some(was), Some(is)) = (of(before, "people", At::Town(t)), of(now, "people", At::Town(t))) else { continue };
        let Some(mark) = passed(was, is, TOWN_FROM) else { continue };
        let said = Said::new("record.once.town_passes").with(Arg::Town(t)).with(Arg::Number(mark, Unit::Count));
        if once(r, What::TownOvertook, &said) {
            new.push(tell(s, What::TownOvertook, vec![Thing::Town(t)], Some(line.middle), said, None, maths::log10(mark / 1000.0) as f32));
        }
    }
    let (Some(was), Some(is)) = (of(before, "all_people", At::Region), of(now, "all_people", At::Region)) else { return };
    if let Some(mark) = passed(was, is, REGION_FROM) {
        let said = Said::new("record.once.region_passes").with(Arg::Number(mark, Unit::Count));
        if once(r, What::TownOvertook, &said) { new.push(tell(s, What::TownOvertook, vec![Thing::Region], None, said, None, 2.5)); }
    }
    if was <= 0.0 || is <= 0.0 { return; }
    // Two marks that a region passes once, if it ever does.
    let mut half = |word: &'static str, was: Option<f64>, is: Option<f64>| {
        let (Some(was), Some(is)) = (was, is) else { return };
        let said = Said::new(word);
        if was <= 0.5 && is > 0.5 && once(r, What::TownOvertook, &said) { new.push(tell(s, What::TownOvertook, vec![Thing::Region], None, said, None, 4.0)); }
    };
    half("record.once.more_in_towns", of(before, "people", At::Region).map(|v| v / was), of(now, "people", At::Region).map(|v| v / is));
    let farmers = At::Living(WHOLE, LivesOn::Land as u8);
    half("record.once.more_off_the_land", of(before, "living_people", farmers).map(|v| 1.0 - v / was), of(now, "living_people", farmers).map(|v| 1.0 - v / is));
}

/// Which fuel gives the region most of its heat.
fn heat(r: &Record, s: &Sight, new: &mut Vec<Happening>) {
    let n = r.months.len();
    if n < 14 { return; }
    let many = s.facts.wares.len();
    let first = |page: &Page| {
        let used = row(r, page, "used", many);
        let heat = |good: GoodId| s.facts.goods[good].burns.map_or(0.0, |b| b.mj) * used[s.facts.find.good_ware[good].index()].max(0.0) as f64;
        s.facts.goods.ids().map(|g| (heat(g), g)).filter(|h| h.0 > 0.0).max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1))).map(|h| h.1)
    };
    let (Some(is), Some(was)) = (first(&r.months[n - 1]), first(&r.months[n - 13])) else { return };
    if is == was { return; }
    // Told once for each fuel, whichever it overtook.
    let said = Said::new("record.main_fuel").with(Arg::Good(is)).with(Arg::Good(was));
    let told = r.told.about(Thing::Good(is)).iter().any(|h| h.said.word == said.word && h.of.first() == Some(&Thing::Good(is)));
    if !told { new.push(tell(s, What::PriceRan, vec![Thing::Good(is), Thing::Good(was)], None, said, None, 4.0)); }
}

/// What a day's work buys, beside the first year.
fn wage(r: &Record, s: &Sight, new: &mut Vec<Happening>) {
    let [.., before, now] = &r.months[..] else { return };
    let (Some(f), Some(year)) = (Figure::of("real_wage", At::Region), r.years.first()) else { return };
    let (began, was, is) = (ask::on_page(r, f, year), ask::on_page(r, f, before), ask::on_page(r, f, now));
    if began.is_nan() || began <= 0.0 || was.is_nan() || is.is_nan() { return; }
    let mut times = 2.0;
    while times * began <= is {
        let said = Said::new("record.once.wage_times").with(Arg::Number(times as f64, Unit::Ratio)).with(Arg::Year(year.day.year()));
        if was < times * began && once(r, What::PriceRan, &said) { new.push(tell(s, What::PriceRan, vec![Thing::Region], None, said, None, 4.0)); }
        times *= 2.0;
    }
}
