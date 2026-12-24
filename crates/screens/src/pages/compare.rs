//! Did my change do that? The played history beside the region left alone: a row each for
//! people, what a wage buys, rent, output and the price of grain, with their difference and
//! how far the coin histories spread. A difference smaller than that spread is printed
//! faint, for then nobody can tell.

use super::timeline::{Wanted, graph};
use super::{Ctx, tips};
use crate::act::Act;
use crate::figures::{self, Points};
use crate::inks;
use crate::parts::*;
use base::*;
use game::{HistoryWhat, Order};
use record::{At, Figure};
use ui::{El, TextLook};

/// The last that is known of a figure up to a day.
fn known(line: &Points, day: Day) -> Option<f64> { line.iter().rev().filter(|p| p.0 <= day).find_map(|p| p.1).map(f64::from) }
/// The day of the last figure there is.
fn end(line: &Points) -> Option<Day> { line.iter().rev().find(|p| p.1.is_some()).map(|p| p.0) }

/// The grain that is most sold in the region: the first food that is a crop.
fn grain(c: &Ctx) -> Option<GoodId> {
    let f = c.facts();
    let sold = |g: GoodId| c.ago(c.good_figure(&["sold_value"], g, None), 0).unwrap_or(0.0);
    let mut crops: Vec<GoodId> = f.crops.rows().iter().filter_map(|x| x.gives.first()).map(|g| g.0).filter(|g| f.goods[*g].family == "food").collect();
    crops.sort_unstable();
    crops.dedup();
    crops.into_iter().max_by(|a, b| sold(*a).total_cmp(&sold(*b)))
}

pub(crate) fn card(c: &Ctx) -> El<Act> {
    let run = c.run;
    let Some(since) = run.standing.compared_since else {
        // Nothing is compared yet: from which edit on?
        let first = run.edits().iter().filter(|e| !e.off).map(|e| e.day).min();
        return column(8.0, vec![
            heading(c.w("page.compare")),
            small(c.w("compare.none")),
            match first { Some(d) => tipped(c.w("compare.begin"), Act::Compare(d), tip("compare.begin")), None => off(c.w("compare.begin"), tip("compare.begin").says(Said::new("edits.none"))) },
        ]);
    };
    let years = ((run.day() - since) / calendar::DAYS_IN_YEAR).max(0);
    let months = (run.day().month_count() - since.month_count()).max(0);
    let how_long = if years >= 2 { c.num(f64::from(years), Unit::Years) } else { c.say(&Said::new("amount.months").with(Arg::Number(f64::from(months), Unit::Count))) };
    let d = since.date();
    let head = Said::new("compare.since").with(Arg::Year(d.year)).with(Arg::Phrase(Word::from(format!("month.{}", super::frame::MONTHS[d.month.0 as usize % 12])))).with(Arg::Name(how_long));
    let mut out = vec![heading(c.say(&head))];

    // Which one is on show; the other can be watched as well.
    let histories = run.standing.histories.iter().filter(|h| h.1 != HistoryWhat::Coin);
    let shows = histories.map(|h| {
        let name = if h.0 == run.standing.played { c.w("compare.played") } else if h.1 == HistoryWhat::Without { c.w("compare.without") } else { c.say(&Said::new("compare.earlier").with(Arg::Number(f64::from(h.0.0) + 1.0, Unit::Count))) };
        (name, Act::Order(Order::Follow(h.0)), h.0 == run.standing.shown)
    });
    out.push(row(6.0, vec![term(c.w("compare.shown"), TextLook::Faint, tip("compare.shown")), fill(choices("compare.shown", shows.collect()))]));
    let coins = run.standing.histories.iter().filter(|h| h.1 == HistoryWhat::Coin);
    let (mut n, mut lived) = (0, i32::MAX);
    for h in coins { n += 1; lived = lived.min(h.2.year()); }
    out.push(faint(if n > 0 { c.say(&Said::new("compare.coins").with(Arg::Number(f64::from(n), Unit::Count)).with(Arg::Year(lived))) } else { c.w("compare.no_coins") }));
    if c.other().is_none() {
        out.push(small(c.w("compare.coming")));
        out.push(button(c.w("compare.stop"), Act::Order(Order::StopComparing)));
        return column(8.0, out);
    }

    let col = 74.0;
    let right = |el: El<Act>| wide(col, row(0.0, vec![spring(), el]));
    out.push(row(4.0, vec![
        fill(El::Nothing),
        right(term(c.w("compare.with"), TextLook::Faint, tip("compare.with"))),
        right(term(c.w("compare.without.short"), TextLook::Faint, tip("compare.without"))),
        right(term(c.w("compare.difference"), TextLook::Faint, tip("compare.difference"))),
        right(term(c.w("compare.spread"), TextLook::Faint, tip("compare.spread"))),
    ]));
    let town = c.town();
    let at = town.map_or(At::Region, At::Town);
    let mut rows: Vec<(String, ui::Tip, Option<Figure>)> = [("term.people", figures::PEOPLE), ("term.real_wage", figures::REAL_WAGE), ("term.rent", figures::TOWN_RENT), ("term.output", figures::OUTPUT), ("term.lives_to", figures::LIVES_TO)]
        .into_iter()
        .map(|(w, names)| (c.w(w), tip(w), c.figure(names, at)))
        .collect();
    if let Some(g) = c.run.choice.good.or_else(|| grain(c)) { rows.push((c.say(&Said::new("compare.price_of").with(Arg::Good(g))), tips::good(c, g), c.good_figure(figures::PRICE, g, town))); }
    // The played one stands first, whichever is on show.
    let turned = run.standing.shown != run.standing.played;
    // The other history and those of the coins are lived behind this one, often years behind.
    // So a row tells of the last day that all of them have come to: what this one did in the
    // years after it is not what the change did.
    let mut told: Option<Day> = None;
    let mut body = Vec::new();
    let mut first = None;
    for (name, about, figure) in rows {
        let Some(f) = figure else { continue };
        let Some(beside) = c.line_beside(f) else { continue };
        let line = c.line(f);
        let (Some(a), Some(b)) = (end(&line), end(&beside)) else { continue };
        let both = a.min(b).min(c.day());
        // Chance is judged on the same day. If the coin histories are less than a year behind
        // they are waited for, and otherwise nothing is said of it yet.
        let shade = c.shade(f);
        let judged = shade.last().map(|s| s.0.min(both)).filter(|d| both - *d <= calendar::DAYS_IN_YEAR);
        let day = judged.unwrap_or(both);
        let (Some(mine), Some(other)) = (known(&line, day), known(&beside, day)) else { continue };
        let (played, without) = if turned { (other, mine) } else { (mine, other) };
        told = Some(told.map_or(day, |t| t.min(day)));
        first = first.or_else(|| Some((name.clone(), f)));
        let unit = f.measure.unit_at(f.at, c.facts());
        let share = |a: f64| if without.abs() > 1e-12 { a / without } else { 0.0 };
        let difference = share(played - without);
        let spread = judged.and_then(|d| shade.iter().rev().find(|s| s.0 <= d)).map(|(_, lo, hi)| [share(f64::from(*lo) - without), share(f64::from(*hi) - without)]);
        // Inside the spread of chance nobody can tell, and neither before it is known.
        let clear = spread.is_some_and(|[lo, hi]| difference > hi || difference < lo);
        let look = if !clear { TextLook::Faint } else if difference >= 0.0 { TextLook::Good } else { TextLook::Bad };
        let chance = spread.map_or_else(|| "…".to_string(), |[lo, hi]| format!("±{}", c.num(lo.abs().max(hi.abs()), Unit::Share)));
        body.push(row(4.0, vec![
            fill(term(name, TextLook::Body, about.figure(Some(f)))),
            right(small(c.st.words.short(played, unit))),
            right(small(c.st.words.short(without, unit))),
            right(El::Text { text: c.st.words.change(difference, Unit::Share), look }),
            right(faint(chance)),
        ]));
    }
    if let Some(day) = told.filter(|d| c.day() - *d > 31) { out.push(term(c.say(&Said::new("compare.as_of").with(Arg::Year(day.year()))), TextLook::Faint, tip("compare.behind"))); }
    out.extend(body);
    if let Some((name, figure)) = first { out.push(El::Graph { graph: graph(c, vec![Wanted { name, figure, ink: inks::navy(), behind: false }], None, false), high: 150.0, pick: Some(|d| Act::ChooseDay(Some(d))) }); }
    out.push(faint(c.w("compare.how_to_read")));
    let on_map = views::find("other").map(|v| tipped(c.w("compare.on_map"), Act::View(c.run.plain(v)), tip("compare.on_map")));
    out.push(row(6.0, vec![on_map.unwrap_or(El::Nothing), tipped(c.w("maps.beside.history"), Act::BesideHistory, tip("maps.beside")), button(c.w("compare.stop"), Act::Order(Order::StopComparing))]));
    column(8.0, out)
}
