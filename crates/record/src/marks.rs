//! What no single part of the economy could notice, because it takes a memory: that a price
//! has run far from its usual level, that nobody makes a thing any more, that a town has
//! passed ten thousand, that coal gives more heat than wood.
//!
//! Looked for once, at the end of each month, and written down like any other happening. So
//! a mark is found again on the card of the good or the town it is about, and the news of
//! 1890 reads the same in 1900 and in 2050, when the months of 1890 are long gone.

use crate::causes;
use crate::scale;
use crate::told::mark;
use crate::turns::{Bend, Step, Way};
use crate::{At, Figure, MeasureId, Page, Record, Sight, WHOLE, ask};
use base::calendar::DAYS_IN_YEAR;
use base::*;
use board::{Happening, LivesOn, Thing, What};
use facts::Ware;

/// How far a price has to be from the usual one of three years to be news.
const FAR: f32 = 1.6;
/// Months that make the usual level, and the latest of them, which are left out: they are
/// the run itself, and it is told when it has held for so long.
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
    fallen(r, s, &mut new);
    died(r, s, &mut new);
    heat(r, s, &mut new);
    wage(r, s, &mut new);
    of_the_year(r, s, &mut new);
    r.told.add(new);
}

/// What the country had when the game began, noticed on the first page: ways of every kind that lay
/// there, public buildings, ores that were dug, goods that its old towns have always known how to make.
/// What comes to be on new land is the first of its kind there, and is told as such.
pub(crate) fn of_old(r: &mut Record, s: &Sight) {
    let mut had: Vec<(What, u64)> = Vec::new();
    // The first page may be that of the first evening, or of the end of the first month.
    let first = Day::of_month_count(s.day.month_count());
    had.extend(s.ways.links.iter().filter(|(_, l)| l.opened <= first).map(|(_, l)| (What::WayOpened, l.kind.0 as u64)));
    for (_, c) in s.board.councils.iter() { had.extend(c.public.iter().filter(|p| i32::from(p.2) < first.year()).map(|p| (What::PublicOpened, p.0.0 as u64))); }
    // Its `since` is only that of how it stands now, so its age is that of what was sunk.
    for w in s.board.works.rows().iter().filter(|w| w.lode.is_some() && w.parts.iter().any(|p| i32::from(p.1) < first.year())) {
        had.extend(w.makes.iter().filter_map(|o| s.facts.recipes.get(o.recipe)).map(|x| (What::MineSunk, x.main().0 as u64)));
    }
    // A thing is of old if one of the towns that stood long before knew all that a way of making it takes,
    // though nobody may have made any on that day.
    let old: Vec<TownId> = s.board.towns.iter().filter(|(t, l)| l.founded < first - DAYS_IN_YEAR && t.index() < s.board.known.rows()).map(|t| t.0).collect();
    let could = |t: TownId, r: &facts::Recipe| r.knows.iter().all(|i| { let k = &s.board.known[(t, *i)]; k.skill > 0.0 && k.since < first });
    let of_old = |g: GoodId| s.facts.find.made_by.get(g).is_some_and(|all| all.iter().filter_map(|r| s.facts.recipes.get(*r)).any(|r| old.iter().any(|t| could(*t, r))));
    had.extend(s.facts.goods.ids().filter(|g| of_old(*g)).map(|g| (What::GoodFirst, g.0 as u64)));
    had.sort_unstable();
    had.dedup();
    r.told.of_old(had);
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

/// The middle one of each ware's figures on some pages, where at least so many of them have it. One month in which
/// somebody asked a thousand pounds for a cabbage makes that nobody's usual price, as it would by the mean.
fn middle(rows: &[Vec<f32>], many: usize, least: usize) -> Vec<f32> {
    (0..many)
        .map(|w| {
            let mut all: Vec<f32> = rows.iter().map(|r| r[w]).filter(|v| !v.is_nan()).collect();
            all.sort_by(f32::total_cmp);
            if all.len() >= least.max(1) { all[all.len() / 2] } else { f32::NAN }
        })
        .collect()
}

fn once(r: &Record, what: What, said: &Said) -> bool { mark(said).is_some_and(|m| !r.told.has((what, m))) }

fn tell(s: &Sight, what: What, of: Vec<Thing>, at: Option<Spot>, said: Said, because: Option<Said>, weight: f32) -> Happening {
    Happening { day: s.day, what, of, at, said, because, weight }
}

/// How much it matters that a price has run, for whoever tells of it: how many buy there, and what the run
/// takes from what they live on, or adds to it. That is the share of what they spend that goes to the good, times the logarithm
/// of how far it ran: whoever finds plums twenty times as dear eats apples. Bread at twice its price takes a
/// quarter, vegetables at a twelfth give seven in a hundred, and a telescope is nobody's loss. Gives how many people it touches, each as hard as hunger.
fn price_matters(times: f32, share: f32, people: f64) -> f64 {
    /// Where so much of a living is gone it is as hard as hunger. A tenth of that is no tenth as hard but a hundredth: whoever pays a fiftieth of what
    /// he has for hides at twice their price grumbles, and nobody of fifty goes hungry for it.
    const AS_HUNGER: f64 = 0.5;
    let part = (share.max(0.0) as f64 * maths::ln((times as f64).max(1e-9)).abs() / AS_HUNGER).min(1.0);
    people * part * part
}

/// The world tells of a price that has run away in one town by how far it ran, and somebody who asked
/// eighty thousand pounds for a horse that nobody bought would be the news of the decade. So it is
/// weighed by what is spent on the good in that town in a usual month, out of all that is spent there.
pub(crate) fn price_of_a_town(r: &mut Record, s: &Sight) {
    let Some(before) = r.months.len().checked_sub(2).map(|n| r.months[n].day) else { return };
    let told = r.told.between(before, s.day).iter().any(|h| h.what == What::PriceRan && matches!(h.of.first(), Some(Thing::Good(_))));
    if !told { return; }
    let (Some(sold), Some(price)) = (MeasureId::of("sold"), MeasureId::of("price")) else { return };
    let page = &r.months[r.months.len() - 1];
    let spent = |t: TownId, good: GoodId, usual: f32| -> f32 {
        let ware = s.facts.find.good_ware[good];
        let prices: std::collections::BTreeMap<At, f32> = ask::every(r, page, price, At::Town(t)).into_iter().collect();
        // Of everything else, and of this at its price and at the usual one.
        let (mut others, mut mine) = (0.0f32, [0.0f32; 2]);
        for (at, much) in ask::every(r, page, sold, At::Town(t)) {
            let At::TownWare(_, w) = at else { continue };
            let now = much * prices.get(&at).copied().unwrap_or(0.0);
            if w == ware { mine = [now, much * usual]; } else { others += now; }
        }
        let of_all = |v: f32| if v > 0.0 { v / (others + v) } else { 0.0 };
        of_all(mine[0]).min(of_all(mine[1]))
    };
    let weights: Vec<(Day, GoodId, TownId, f32)> = r
        .told
        .between(before, s.day)
        .iter()
        .filter(|h| h.what == What::PriceRan)
        .filter_map(|h| {
            let good = h.of.iter().find_map(|t| if let Thing::Good(g) = t { Some(*g) } else { None })?;
            let town = h.of.iter().find_map(|t| if let Thing::Town(t) = t { Some(*t) } else { None })?;
            let mut told = h.said.args.iter().filter_map(|a| if let Arg::Price(p) = a { Some(p.to_f64() as f32) } else { None });
            let (now, usual) = (told.next()?, told.next().filter(|u| *u > 0.0)?);
            let people = s.board.towns.get(town).map_or(0.0, |t| t.everybody() as f64);
            Some((h.day, good, town, scale::thousands(price_matters(now / usual, spent(town, good, usual), people))))
        })
        .collect();
    r.told.weigh(before, |h| weights.iter().find(|w| h.what == What::PriceRan && w.0 == h.day && h.of.contains(&Thing::Good(w.1)) && h.of.contains(&Thing::Town(w.2))).map(|w| w.3));
}

/// What share of all that is sold each ware is, by value, at its price of that month or at another.
fn shares(r: &Record, page: &Page, many: usize, usual: Option<&[f32]>) -> Vec<f32> {
    let (sold, mut price) = (row(r, page, "sold", many), row(r, page, "price", many));
    for (p, u) in price.iter_mut().zip(usual.unwrap_or(&[])) { if !u.is_nan() { *p = *u; } }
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
    let late: Vec<Vec<f32>> = r.months[n - TOO_LATE..].iter().map(|p| row(r, p, "price", many)).collect();
    let (price, usual) = (middle(&late, many, TOO_LATE), middle(&rows, many, USUAL / 3));
    // The smaller of what it is at its usual price and at today's. One that has gone mad would else be all that anybody
    // buys; and of one that has come down from a mad price so much is sold that at the old one it would be.
    let share: Vec<f32> = shares(r, now, many, Some(&usual)).into_iter().zip(shares(r, now, many, None)).map(|(a, b)| a.min(b)).collect();
    let people: f64 = s.board.towns_alive().map(|(_, t)| t.everybody() as f64).sum();
    for (w, ware) in s.facts.wares.iter() {
        let Ware::Good(good) = *ware else { continue };
        let (p, u) = (price[w.index()], usual[w.index()]);
        if p.is_nan() || u.is_nan() || u <= 0.0 || p <= 0.0 { continue; }
        // Each of the last months, and not the middle of them alone: two dear ones after a usual one are no run yet.
        if !late.iter().all(|m| if p > u { m[w.index()] / u >= FAR } else { u / m[w.index()] >= FAR }) { continue; }
        let touched = price_matters(p / u, share[w.index()], people);
        if scale::by_people(touched, people) < 0.5 { continue; }
        let word = if p > u { "record.price_up" } else { "record.price_down" };
        // That it ran away in one town the world has told, week by week. Here it is the whole
        // region's price, and that is told once, whichever way it went. What swings up and down with every
        // summer has been told of, and so has the way back; it is told again when it has first held for three years, or
        // when nobody remembers.
        let told = r.told.about(Thing::Good(good)).iter().rev().find(|h| h.said.word.0.starts_with("record.price_")).map(|h| s.day - h.day);
        let held = || rows.iter().map(|m| m[w.index()]).filter(|v| *v > 0.0).all(|v| v / u < FAR && u / v < FAR);
        if told.is_some_and(|days| days < 3 * DAYS_IN_YEAR || days < 10 * DAYS_IN_YEAR && !held()) { continue; }
        let said = Said::new(word)
            .with(Arg::Good(good))
            .with(Arg::Number((p / u) as f64, Unit::Ratio))
            .with(Arg::Price(Price::from_f64(u as f64)))
            .with(Arg::Price(Price::from_f64(p as f64)));
        let because = why_price(r, before, now, w, good, many, p - u);
        new.push(tell(s, What::PriceRan, vec![Thing::Good(good)], None, said, because, scale::thousands(touched)));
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
    let share = shares(r, &r.months[n - 13], many, None);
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
    // Two marks that a region passes once, if it ever does. Year against year, since some hundred servants who find a
    // place in April turn no country of farmers into another.
    if !s.day.is_year_end() { return; }
    let [.., before, now] = &r.years[..] else { return };
    let (Some(was), Some(is)) = (of(before, "all_people", At::Region), of(now, "all_people", At::Region)) else { return };
    if was <= 0.0 || is <= 0.0 { return; }
    let mut half = |word: &'static str, was: Option<f64>, is: Option<f64>| {
        let (Some(was), Some(is)) = (was, is) else { return };
        let said = Said::new(word);
        if was <= 0.5 && is > 0.5 && once(r, What::TownOvertook, &said) { new.push(tell(s, What::TownOvertook, vec![Thing::Region], None, said, None, 4.0)); }
    };
    half("record.once.more_in_towns", of(before, "people", At::Region).map(|v| v / was), of(now, "people", At::Region).map(|v| v / is));
    let farmers = At::Living(WHOLE, LivesOn::Land as u8);
    half("record.once.more_off_the_land", of(before, "living_people", farmers).map(|v| 1.0 - v / was), of(now, "living_people", farmers).map(|v| 1.0 - v / is));
}

/// The mark that a count has sunk below: the smallest of one, two or five and noughts that lies
/// between the two.
fn sunk_below(before: f64, now: f64, from: f64) -> Option<f64> {
    let mut mark = from;
    while mark <= before {
        for times in [1.0, 2.0, 5.0] { if now < mark * times && mark * times <= before { return Some(mark * times); } }
        mark *= 10.0;
    }
    None
}

/// What was passed going up is told again going down, and a town that has lost half or three
/// quarters of the most it ever had is news however small it is.
fn fallen(r: &Record, s: &Sight, new: &mut Vec<Happening>) {
    /// Below this many at its height nobody would have called it a town.
    const EVER: f32 = 400.0;
    let [.., before, now] = &r.months[..] else { return };
    let of = |page: &Page, key: &str, at: At| Figure::of(key, at).map(|f| ask::on_page(r, f, page)).filter(|v| !v.is_nan());
    for (t, line) in s.board.towns_alive() {
        let (Some(was), Some(is)) = (of(before, "people", At::Town(t)), of(now, "people", At::Town(t))) else { continue };
        if is >= was { continue; }
        let tell_of = |said: Said, weight: f32, because: Option<Said>, new: &mut Vec<Happening>| {
            if once(r, What::TownOvertook, &said) { new.push(tell(s, What::TownOvertook, vec![Thing::Town(t)], Some(line.middle), said, because, weight)); }
        };
        if let Some(mark) = sunk_below(was as f64, is as f64, TOWN_FROM) {
            tell_of(Said::new("record.once.town_falls").with(Arg::Town(t)).with(Arg::Number(mark, Unit::Count)), maths::log10(mark / 1000.0) as f32, why_fewer(r, s, t), new);
        }
        let Some(figure) = Figure::of("people", At::Town(t)) else { continue };
        let most = r.line(figure).into_iter().filter_map(|(d, v)| Some((v?, d.year()))).max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
        let Some((most, year)) = most.filter(|m| m.0 >= EVER) else { continue };
        for (share, word) in [(0.25, "record.once.town_fourth"), (0.5, "record.once.town_half")] {
            // A town that sinks by itself is told of once; the lower mark says more.
            if was > most * share && is <= most * share {
                let word = if line.seat { if share < 0.4 { "record.once.seat_fourth" } else { "record.once.seat_half" } } else { word };
                let said = Said::new(word).with(Arg::Town(t)).with(Arg::Number(most as f64, Unit::Count)).with(Arg::Year(year)).with(Arg::Number(is as f64, Unit::Count));
                // The numbers in it differ from time to time, so it is looked for by its words.
                let told = r.told.about(Thing::Town(t)).iter().any(|h| h.said.word.0 == word);
                if !told { new.push(tell(s, What::TownOvertook, vec![Thing::Town(t)], Some(line.middle), said, why_fewer(r, s, t), 0.8 + maths::log10(most as f64 / 400.0) as f32)); }
                break;
            }
        }
    }
    let (Some(was), Some(is)) = (of(before, "all_people", At::Region), of(now, "all_people", At::Region)) else { return };
    if let Some(mark) = sunk_below(was as f64, is as f64, REGION_FROM) {
        let said = Said::new("record.once.region_falls").with(Arg::Number(mark, Unit::Count));
        if once(r, What::TownOvertook, &said) { new.push(tell(s, What::TownOvertook, vec![Thing::Region], None, said, None, 2.5)); }
    }
}

/// Hunger or fever, if either was told of in the town in the three years before; or else whatever
/// changed most in the last year, as its story would tell it.
fn why_fewer(r: &Record, s: &Sight, t: TownId) -> Option<Said> {
    let about = r.told.about(Thing::Town(t));
    let last = about.iter().rev().find(|h| matches!(h.what, What::Hunger | What::Sickness) && s.day - h.day < 3 * DAYS_IN_YEAR);
    let Some(last) = last else {
        let half = s.day - DAYS_IN_YEAR / 2;
        let bend = Bend { day: half, value: 0.0, way: Way::Falls, up: false, since: s.day - DAYS_IN_YEAR, until: s.day, by: Step::Month };
        return causes::town(r, s, t, &bend).into_iter().next();
    };
    Some(Said::new("story.why.told_then").with(Arg::Year(last.day.year())).with(Arg::Phrase(Word::new(if last.what == What::Hunger { "story.word.hunger" } else { "story.word.fever" }))))
}

/// Those who died of a hunger or a fever within twelve months. The towns say when hunger begins, and
/// count what each of their dead died of (`board::DIES_OF`); only somebody with a memory can say when
/// it is over. It is told then, and while it lasts each time that it has taken a larger share of the
/// people.
fn died(r: &Record, s: &Sight, new: &mut Vec<Happening>) {
    /// It is over when a month's deaths are down to this many times the usual.
    const OVER: f32 = 1.25;
    const YEAR: usize = 12;
    /// The least that is told, as a share of the people, for hunger and for fevers, and as a number; and the
    /// shares at which it is told although it goes on. Fevers that are always about take one or two in a thousand.
    const SHARE: [f32; 2] = [0.01, 0.005];
    const LEAST: f32 = 25.0;
    const MARKS: [f32; 5] = [0.05, 0.1, 0.2, 0.4, 0.7];
    /// No more than so many of the people die in what anybody calls a usual year: in England it
    /// was 26 in a thousand in the 1750s (Wrigley and Schofield, 1981). A region that starves from
    /// its first day has no better year to be compared with.
    const USUAL_AT_MOST: f32 = 0.035;
    let n = r.months.len();
    if n < 4 { return; }
    let (earlier, late) = r.months.split_at(n.saturating_sub(YEAR));
    let earlier = &earlier[earlier.len().saturating_sub(USUAL)..];
    // Is it over? By all who died within the last month or so, beside a usual one. `month` is their
    // number: what a page keeps is the count of a whole year.
    let over = |at: At, month: f32| -> Option<bool> {
        let of = |p: &Page, key: &str| Figure::of(key, at).map(|f| ask::on_page(r, f, p)).filter(|v| !v.is_nan());
        let people = of(late.first()?, "all_people").filter(|v| *v > 0.0)?;
        // The middle one, so that a bad year before this one is not taken for the usual.
        let mut before: Vec<f32> = earlier.iter().filter_map(|p| of(p, "deaths")).collect();
        before.sort_by(f32::total_cmp);
        let usual = before.get(before.len() / 2).filter(|_| before.len() >= 6).copied().unwrap_or(f32::INFINITY).min(people * USUAL_AT_MOST).max(1.0);
        Some(month * rate::MONTHS_IN_YEAR as f32 <= usual * OVER)
    };
    // How many hunger took in the last twelve months, and how many the fevers that went about, of so
    // many people.
    let took = |l: &board::LivingLine| {
        let of = |cause: &str| board::DIES_OF.iter().position(|d| *d == cause).map_or(0.0, |n| l.dead_of[n].0);
        [of("hunger"), of("fever"), l.ages.iter().flatten().map(|n| *n as f32).sum(), l.died.0]
    };
    // Each of the two by itself: a hungry year is a year of fevers as well, and a history that names only the worse of them
    // leaves out half of its dead.
    let each = |[hunger, fever, people, _]: [f32; 4]| [(What::Hunger, hunger, hunger / people.max(1.0)), (What::Sickness, fever, fever / people.max(1.0))];
    // What share of the people was told of it last, if that was not long ago. The toll of a year tells a share of all deaths.
    let told = |thing: Thing, what: What| {
        let of_the_people = |h: &Happening| h.said.word.0.starts_with("record.died") && !h.said.word.0.starts_with(scale::OF_A_YEAR);
        r.told.about(thing).iter().rev().take_while(|h| s.day - h.day < 2 * DAYS_IN_YEAR).find(|h| h.what == what && of_the_people(h)).map(|h| {
            h.said.args.iter().find_map(|a| if let Arg::Number(v, Unit::Share) = a { Some(*v as f32) } else { None }).unwrap_or(0.0)
        })
    };
    let worth = |what: What, (more, share, over): (f32, f32, bool), told: Option<f32>| {
        if more < LEAST || share < SHARE[(what == What::Sickness) as usize] { return false; }
        match told {
            None => over || share >= MARKS[0],
            Some(t) => MARKS.iter().any(|m| t < *m && share >= *m),
        }
    };
    // Why hunger came, as the town said when it began; and of the fevers which of them went about, for the dead of
    // each are not counted apart.
    let because = |t: TownId, what: What| {
        let about = r.told.about(Thing::Town(t));
        let begun = about.iter().rev().take_while(|h| s.day - h.day < 2 * DAYS_IN_YEAR).filter(|h| h.what == what && !h.said.word.0.starts_with("record.died"));
        // Who feeds the hungry, and why nobody does, is told by `state` and is not what they went hungry of.
        if what == What::Hunger { return begun.filter(|h| !h.said.word.0.starts_with("state.")).max_by(|a, b| a.weight.total_cmp(&b.weight)).and_then(|h| h.because.clone()); }
        let mut names: Vec<(&Arg, f32)> = Vec::new();
        for h in begun.filter(|h| s.day - h.day < DAYS_IN_YEAR + 60) {
            let Some(name) = h.said.args.iter().find(|a| matches!(a, Arg::Phrase(_))) else { continue };
            match names.iter_mut().find(|n| n.0 == name) { Some(n) => n.1 = n.1.max(h.weight), None => names.push((name, h.weight)) }
        }
        names.sort_by(|a, b| b.1.total_cmp(&a.1));
        (!names.is_empty()).then(|| names.iter().take(3).fold(Said::new("record.why.went_about"), |said, n| said.with(n.0.clone())))
    };
    let number = |more: f32| Arg::Number(more.round() as f64, Unit::Count);
    // A game that has only begun has no twelve months to tell of yet.
    let months = Arg::Number(late.len() as f64, Unit::Count);
    let mut all = [0.0f32; 4];
    // Where the country is one town, the notice of the region says it all.
    let one_town = s.board.towns_alive().nth(1).is_none();
    // Of each of the two the town that lost most by it.
    let mut worst: [(f32, Option<TownId>); 2] = [(0.0, None); 2];
    for (t, line) in s.board.towns_alive() {
        let Some(took) = s.board.living.get(t).map(took) else { continue };
        for (a, n) in all.iter_mut().zip(took) { *a += n; }
        for (w, n) in worst.iter_mut().zip(took) { if n > w.0 { *w = (n, Some(t)); } }
        let Some(over) = over(At::Town(t), took[3]).filter(|_| !one_town) else { continue };
        for (what, more, share) in each(took) {
            if !worth(what, (more, share, over), told(Thing::Town(t), what)) { continue; }
            let word = if what == What::Hunger { "record.died.hunger" } else { "record.died.fever" };
            let said = Said::new(word).with(Arg::Town(t)).with(number(more)).with(Arg::Number(share as f64, Unit::Share)).with(months.clone());
            new.push(tell(s, what, vec![Thing::Town(t)], Some(line.middle), said, because(t, what), (more / 60.0).max(0.7)));
        }
    }
    // The whole region together.
    let Some(over) = over(At::Region, all[3]) else { return };
    for (what, more, share) in each(all) {
        if !worth(what, (more, share, over), told(Thing::Region, what)) { continue; }
        let because = worst[(what == What::Sickness) as usize].1.and_then(|t| because(t, what));
        let word = if what == What::Hunger { "record.died.region.hunger" } else { "record.died.region.fever" };
        let said = Said::new(word).with(number(more)).with(Arg::Number(share as f64, Unit::Share)).with(months.clone());
        new.push(tell(s, what, vec![Thing::Region], None, said, because, (more / 100.0).max(2.0)));
    }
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
    // Year against year: a wage goes up and down with every harvest, and one good month is not a better
    // life.
    if !s.day.is_year_end() { return; }
    let [year, .., before, now] = &r.years[..] else { return };
    let Some(f) = Figure::of("real_wage", At::Region) else { return };
    let (began, was, is) = (ask::on_page(r, f, year), ask::on_page(r, f, before), ask::on_page(r, f, now));
    if began.is_nan() || began <= 0.0 || was.is_nan() || is.is_nan() { return; }
    let mut times = 2.0;
    while times * began <= is {
        let said = Said::new("record.once.wage_times").with(Arg::Number(times as f64, Unit::Ratio)).with(Arg::Year(year.day.year()));
        if was < times * began && once(r, What::PriceRan, &said) { new.push(tell(s, What::PriceRan, vec![Thing::Region], None, said, None, 4.0)); }
        times *= 2.0;
    }
}

// ---------------------------------------------------------------- at the end of a year

/// What nobody else tells of, because it is no event of any day: how many hunger took in all, that people go away, that works stand idle, that a trade is dying.
fn of_the_year(r: &Record, s: &Sight, new: &mut Vec<Happening>) {
    if !s.day.is_year_end() || r.years.len() < 2 { return; }
    died_hungry(r, s, new);
    left(s, new);
    idle(r, s, new);
    trades(r, s, new);
}

fn count(n: f64) -> Arg { Arg::Number(n.round(), Unit::Count) }
fn part(n: f64) -> Arg { Arg::Number(n, Unit::Share) }

/// The toll of a hunger that never ends: the towns tell when it begins, and the notice of the dead waits until it is over. Each year has its own.
fn died_hungry(r: &Record, s: &Sight, new: &mut Vec<Happening>) {
    /// Fewer than one in two thousand people is what a poor country loses in the best of years.
    const LEAST: f64 = 0.0005;
    let of = |key: &str| Figure::of(key, At::Region).and_then(|f| ask::value(r, f, s.day)).map(f64::from);
    let (Some(hungry), Some(deaths), Some(people)) = (of("died_hungry"), of("deaths"), of("all_people")) else { return };
    if hungry < LEAST * people || deaths <= 0.0 { return; }
    // Where the end of it was told in the same twelve months, that says it all.
    let tells = |h: &Happening| h.said.word.0 == "record.died.region.hunger";
    if new.iter().any(tells) || r.told.about(Thing::Region).into_iter().rev().take_while(|h| s.day - h.day < DAYS_IN_YEAR).any(tells) { return; }
    let said = Said::new(scale::OF_A_YEAR).with(count(hungry)).with(part(hungry / deaths)).with(Arg::Year(s.day.year()));
    new.push(tell(s, What::Hunger, vec![Thing::Region], None, said, None, scale::thousands(hungry)));
}

/// Of those who live in a place, that so many more went away in a year than came.
fn left(s: &Sight, new: &mut Vec<Happening>) {
    /// One in ten of a town is a street that stands empty; and one in five hundred of a country a shipload each week.
    const OF_A_TOWN: f64 = 0.1;
    const OF_ALL: f64 = 0.002;
    /// Who leaves has somewhere to go to: it is not as hard as hunger.
    const HARD: f64 = 0.6;
    let (mut all, mut by_ship) = (0.0, 0.0);
    for (t, line) in s.board.towns_alive() {
        let Some(l) = s.board.living.get(t) else { continue };
        let [_, _, came, went, from_sea, ship, ..] = l.in_a_year.map(|n| n.to_f64().0);
        let people = f64::from(line.everybody());
        (all, by_ship) = (all + people, by_ship + ship);
        let gone = went - came - from_sea;
        // Beside those who were there before they went.
        if gone < OF_A_TOWN * (people + gone.max(0.0)) || gone < 1.0 { continue; }
        let said = Said::new("record.left.town").with(Arg::Town(t)).with(count(gone)).with(part(gone / (people + gone)));
        let because = l.moved_to.first().map(|m| Said::new("record.left.to").with(Arg::Town(m.0)));
        new.push(tell(s, What::PeopleLeft, vec![Thing::Town(t)], Some(line.middle), said, because, scale::thousands(gone * HARD)));
    }
    if by_ship < OF_ALL * all || by_ship < 1.0 { return; }
    new.push(tell(s, What::PeopleLeft, vec![Thing::Region], None, Said::new("record.left.region").with(count(by_ship)).with(part(by_ship / (all + by_ship))), None, scale::thousands(by_ship * HARD)));
}

/// That most of what the works could make is not made. Told when it is so for the first time, and again when it has become much worse or nobody remembers.
fn idle(r: &Record, s: &Sight, new: &mut Vec<Happening>) {
    const MOST: f64 = 0.5;
    /// Whoever would have worked there does something else, and earns less by it.
    const HARD: f64 = 0.2;
    const FEEDS: f64 = 4.0;
    let [does, ready, shut] = crate::list::hands_of_plants(s);
    let (could, stands_still) = (ready + shut, ready - does + shut);
    if could <= 0.0 || stands_still < MOST * could { return; }
    let share = stands_still / could;
    let told = r.told.about(Thing::Region).into_iter().rev().find(|h| h.what == What::WorksIdle);
    let before = told.and_then(|h| h.said.args.iter().find_map(|a| if let Arg::Number(n, Unit::Share) = a { Some((s.day - h.day, *n)) } else { None }));
    // Twice as little is made as when it was told last.
    if before.is_some_and(|(days, was)| days < 20 * DAYS_IN_YEAR && 1.0 - share > (1.0 - was) / 2.0) { return; }
    let said = Said::new("record.idle").with(part(share)).with(count(stands_still));
    // Below a hundredth it would be told as none at all.
    let closed = (shut >= 0.01 * could).then(|| Said::new("record.idle.closed").with(part(shut / could)));
    new.push(tell(s, What::WorksIdle, vec![Thing::Region], None, said, closed, scale::thousands(stands_still * FEEDS * HARD)));
}

/// That a trade by which many lived has hardly anybody left in it.
fn trades(r: &Record, s: &Sight, new: &mut Vec<Happening>) {
    /// A trade was one that everybody knew if it fed so many of the people; and it is gone when so many of its hands are left.
    const KNOWN: f32 = 0.002;
    const LEFT: f32 = 0.2;
    const HARD: f64 = 0.4;
    const FEEDS: f64 = 4.0;
    let line = |f: Figure| r.years.iter().map(move |p| (p.day.year(), ask::on_page(r, f, p))).map(|(y, v)| (y, if v.is_finite() { v } else { 0.0 }));
    let Some(people) = Figure::of("all_people", At::Region) else { return };
    let all: Vec<f32> = line(people).map(|p| p.1).collect();
    for (trade, _) in s.facts.trades.iter() {
        let Some(f) = Figure::of("workers", At::Ware(s.facts.ware(Ware::Hours(trade)))) else { continue };
        let hands: Vec<(i32, f32)> = line(f).collect();
        let [.., (_, was), (_, now)] = hands[..] else { continue };
        let Some((at, (year, most))) = hands.iter().copied().enumerate().max_by(|a, b| a.1.1.total_cmp(&b.1.1).then(b.0.cmp(&a.0))) else { continue };
        // Told in the year in which it has held for two: one bad year is no end of a trade.
        let before = hands.len().checked_sub(3).map_or(most, |n| hands[n].1);
        if most < KNOWN * all[at] || now > LEFT * most || was > LEFT * most || before <= LEFT * most { continue; }
        if r.told.about(Thing::Trade(trade)).iter().any(|h| h.what == What::TradeGone && s.day - h.day < 30 * DAYS_IN_YEAR) { continue; }
        let said = Said::new("record.trade_gone").with(Arg::Trade(trade)).with(count(f64::from(now))).with(count(f64::from(most))).with(Arg::Year(year));
        new.push(tell(s, What::TradeGone, vec![Thing::Trade(trade), Thing::Region], None, said, None, scale::thousands(f64::from(most - now) * FEEDS * HARD)));
    }
}
