//! The years along the foot of the window, with a tick for each great event and each edit,
//! and the graph that grows out of them.
//!
//! Pulling it back shows an earlier year at once, and letting go returns to the present. A
//! click on an earlier year stays there; a click ahead of the present runs on to it.

use super::{Ctx, place};
use crate::act::Act;
use crate::area::SUMS;
use crate::doing::year_of;
use crate::figures::{self, Points};
use crate::inks::{self, Ink};
use crate::parts::*;
use base::*;
use board::{Thing, What};
use draw::Rect;
use record::{At, Figure, Scale};
use ui::{El, Graph, GraphLine, Place, Shade, TextLook, Tick};

pub(crate) fn foot(c: &Ctx, at: Rect) -> Place<Act> {
    let run = c.run;
    let present = run.standing.day;
    let first = c.record.first().unwrap_or(run.game.beginning.first_day()).min(run.game.beginning.first_day());
    // Nothing assumes a last day: a game that goes on after 2050 gets more line.
    let last = super::last_day().max(present + 10 * calendar::DAYS_IN_YEAR);
    let shown = run.pulled.unwrap_or_else(|| year_of(run.day()));
    let mut ticks: Vec<(f64, Ink)> = run.great.iter().map(|i| (year_of(i.day), tick_ink(i.what))).collect();
    ticks.extend(run.edits().iter().filter(|e| !e.off).map(|e| (year_of(e.day), inks::orange())));
    ticks.push((year_of(present), inks::navy()));
    if let Some(d) = run.choice.day { ticks.push((year_of(d), inks::gold())); }

    let (lo, hi) = (year_of(first), year_of(last));
    let mut line = vec![El::Slider { id: id("timeline"), lo, hi, at: shown, ticks, act: Act::Pull }];
    // Where a second history leaves the first, its own line runs on below.
    for (_, from, to) in run.forks() {
        let share = |d: Day| ((year_of(d) - lo) / (hi - lo)) as f32;
        line.push(El::Bar { parts: vec![(share(from), inks::NONE, None), ((share(to) - share(from)).max(0.002), inks::faint(inks::navy(), 0.5), Some(tip("timeline.fork"))), (1.0 - share(to), inks::NONE, None)], high: 3.0 });
    }

    let mut kids = vec![
        pictured(c.icon("graph"), "", run.graph_out, Act::Put("graph".to_string(), if run.graph_out { "in" } else { "out" }.to_string()), Some(tip("timeline.graph"))),
        faint(first.year().to_string()),
        fill(column(2.0, line)),
        faint((last.year() - 1).to_string()),
    ];
    if let Some(day) = run.standing.looking_at.filter(|_| run.over_and_over.is_none()) {
        kids.push(term(day.year().to_string(), TextLook::Heading, tip("timeline.looking")));
        kids.push(tipped(c.w("timeline.live_on"), Act::Sure(Box::new(Act::LiveOn), Said::new("timeline.live_on.sure").with(Arg::Year(day.year()))), tip("timeline.live_on")));
        kids.push(tipped(c.w("timeline.now"), Act::ChooseDay(None), tip("timeline.now")));
    } else if run.over_and_over.is_some() {
        kids.push(tipped(c.w("timeline.loop.stop"), Act::Loop(None), tip("timeline.loop")));
    } else if run.choice.day.is_some() {
        kids.push(tipped(c.w("timeline.loop"), Act::Put("loops".to_string(), "on".to_string()), tip("timeline.loop")));
    }
    place(at, El::Panel { pad: 8.0, kid: Box::new(row(10.0, kids)) })
}

fn tick_ink(what: What) -> Ink {
    match what {
        What::Hunger | What::Sickness | What::NoRoof | What::HarvestPoor | What::Flood | What::FirmFailed | What::BankFailed | What::TownGone | What::PeopleLeft | What::WorksIdle | What::TradeGone => inks::falls(),
        What::ByHand => inks::orange(),
        _ => inks::rises(),
    }
}

// ---------------------------------------------------------------- graphs

/// One line to be drawn: whose it is, what it shows, in which ink, and whether it only
/// stands behind the others.
pub(crate) struct Wanted { pub name: String, pub figure: Figure, pub ink: Ink, pub behind: bool }

/// Lines over time with all that every graph has: the ticks of edits and great events, the
/// year looked at, the other history dashed, and round it the shade of chance.
pub(crate) fn graph(c: &Ctx, wanted: Vec<Wanted>, years: Option<i32>, by_ratio: bool) -> Graph { graph_times(c, wanted, years, by_ratio, &|_| 1.0) }

/// The same with each line taken so many times: an amount told by what one of it usually costs.
pub(crate) fn graph_times(c: &Ctx, wanted: Vec<Wanted>, years: Option<i32>, by_ratio: bool, times: &dyn Fn(Figure) -> f32) -> Graph {
    let to = c.record.last().unwrap_or(c.day());
    let from = years.map(|y| to - y * calendar::DAYS_IN_YEAR);
    let in_span = |points: &Points, by: f32| -> Points { points.iter().filter(|p| from.is_none_or(|f| p.0 >= f)).map(|p| (p.0, p.1.map(|v| v * by))).collect() };
    let mut lines = Vec::new();
    let mut shade = None;
    let first = wanted.iter().find(|w| !w.behind).map(|w| w.figure);
    for w in &wanted {
        let by = times(w.figure);
        lines.push(GraphLine { name: w.name.clone(), points: in_span(&c.drawn(w.figure, years), by), colour: if w.behind { inks::faint(inks::grey(), 0.6) } else { w.ink }, dashed: false, faint: w.behind, wide: if w.behind { 1.2 } else { 2.0 } });
        if w.behind { continue; }
        if let Some(other) = c.drawn_beside(w.figure, years) {
            lines.push(GraphLine { name: String::new(), points: in_span(&other, by), colour: w.ink, dashed: true, faint: false, wide: 1.5 });
        }
        // One shade is enough to read; it goes with the first line.
        if shade.is_none() && Some(w.figure) == first {
            let spread = c.shade(w.figure);
            if spread.len() > 1 { shade = Some(Shade { points: spread.into_iter().filter(|p| from.is_none_or(|f| p.0 >= f)).map(|p| (p.0, p.1 * by, p.2 * by)).collect(), colour: inks::faint(w.ink, 0.16) }); }
        }
    }
    let measure = first.map(|f| (f.measure.measure(), f.measure.unit_at(f.at, c.facts())));
    let mut ticks: Vec<Tick> = c.run.great.iter().filter(|i| i.what != What::ByHand).map(|i| Tick { day: i.day, what: c.say(&i.head), edit: false }).collect();
    ticks.extend(c.run.edits().iter().filter(|e| !e.off).map(|e| Tick { day: e.day, what: c.say(&super::edits::said(c.sight, &e.what)), edit: true }));
    ticks.retain(|t| from.is_none_or(|f| t.day >= f) && t.day <= to);
    Graph {
        lines,
        shade,
        from,
        to: Some(to),
        // The point on the line that tells of the day on show, and the same that stands on the cards.
        now: Some(c.earlier().and_then(|e| c.record.told_on(e.month)).unwrap_or(c.day())),
        ticks,
        by_ratio,
        // An amount begins at nought. What lies on both sides of a middle does not.
        from_nought: !by_ratio && measure.is_none_or(|m| m.0.scale != Scale::Sides),
        stacked: false,
        unit: measure.map(|m| m.1),
        ..Graph::default()
    }
}

/// The line in a tooltip.
pub(crate) fn small_graph(c: &Ctx, figure: Figure) -> Graph {
    let mut wanted = vec![Wanted { name: String::new(), figure, ink: inks::navy(), behind: false }];
    if let At::TownWare(_, w) = figure.at { wanted.push(Wanted { name: c.w("name.region"), figure: Figure { at: At::Ware(w), ..figure }, ink: inks::navy(), behind: true }); }
    // Sums over the whole region would press the line of one town flat.
    if wanted.len() > 1 && matches!(figure.measure.measure().places, record::Sum::Add) { wanted.truncate(1); }
    let mut g = graph(c, wanted, None, false);
    // What is made, wanted and left over stands on every page over twelve months, and so it is drawn.
    let key = figure.measure.measure().key;
    if [figures::MADE, figures::DEMAND, figures::BALANCE].iter().any(|m| m.contains(&key)) { for l in &mut g.lines { l.points = views::figures::over_a_year(&l.points, 1); } }
    g.small = true;
    g.ticks.retain(|t| t.edit);
    g
}

/// What can be drawn for what is chosen. The first is shown until another is picked.
fn measures(c: &Ctx) -> Vec<(&'static str, &'static [&'static str])> {
    if c.run.choice.good.is_some() {
        vec![("term.price", figures::PRICE), ("term.supply", figures::MADE), ("term.demand", figures::DEMAND), ("term.balance", figures::BALANCE), ("term.cost", figures::COST), ("term.want", figures::WANT), ("term.stores", figures::STORES)]
    } else {
        vec![("term.people", figures::PEOPLE), ("term.real_wage", figures::REAL_WAGE), ("term.wage", figures::WAGE), ("term.income", figures::INCOME), ("term.lives_to", figures::LIVES_TO), ("term.schooled", figures::SCHOOLED), ("term.hungry", figures::HUNGRY)]
    }
}

/// The graph over the timeline: the chosen place, those pinned beside it, whatever lies
/// under the pointer, and the region faint behind them.
pub(crate) fn grown(c: &Ctx, at: Rect) -> Place<Act> {
    let run = c.run;
    // While a piece of country that was drawn on the map is looked at, it is the place.
    if run.side == Some(crate::act::Side::Area) && let Some(area) = &run.area {
        let which = super::area::which(c);
        let mut g = graph(c, Vec::new(), run.span, run.by_ratio);
        g.unit = Some(SUMS[which].1);
        if let Some(lines) = run.worked.area_lines.get(c, area) { g.lines = vec![GraphLine { name: c.w("area"), points: lines[which].clone(), colour: inks::navy(), dashed: false, faint: false, wide: 2.4 }]; }
        let list = SUMS.iter().enumerate().map(|(n, s)| (c.w(s.0), Act::Put("area.sum".to_string(), s.0.to_string()), n == which)).collect();
        return big(c, at, c.w(SUMS[which].0), SUMS[which].0, list, g);
    }
    let all = measures(c);
    let put = c.st.put("graph.measure");
    let (word, names) = all.iter().find(|m| m.0 == put).copied().unwrap_or(all[0]);
    let good = run.choice.good;
    let of_town = |t: TownId| -> Option<Figure> { match good { Some(g) => figures::figure(names, c.good_at(g, Some(t))), None => figures::figure(names, At::Town(t)) } };
    let of_region = match good { Some(g) => figures::figure(names, c.good_at(g, None)), None => figures::figure(names, At::Region) };

    let mut wanted: Vec<Wanted> = Vec::new();
    let mut add = |name: String, figure: Option<Figure>, ink: Ink, behind: bool| {
        if let Some(figure) = figure && !wanted.iter().any(|w| w.figure == figure) { wanted.push(Wanted { name, figure, ink, behind }); }
    };
    let chosen = c.town();
    if let Some(t) = chosen { add(c.thing(Thing::Town(t)), of_town(t), town_ink(c, t), false); }
    for p in &run.pins {
        match *p {
            Thing::Town(t) => add(c.thing(*p), of_town(t), town_ink(c, t), false),
            Thing::Good(g) => add(c.thing(*p), figures::figure(names, c.good_at(g, chosen)), inks::of_key(c.facts().goods[g].key), false),
            _ => {}
        }
    }
    if let Some((name, figure)) = super::maps::past_under_pointer(c) { add(name, Some(figure), inks::gold(), false); }
    let alone = chosen.is_none() && run.pins.is_empty();
    // Beside a town the sum of the region says nothing; its mean does.
    let adds = of_region.is_some_and(|f| matches!(f.measure.measure().places, record::Sum::Add));
    if alone || !adds { add(c.w("name.region"), of_region, inks::navy(), !alone); }

    // Towns and goods keep their own colours, as far as they can be told apart here.
    let mut used: Vec<Ink> = Vec::new();
    for w in wanted.iter_mut().filter(|w| !w.behind) {
        if used.contains(&w.ink) && let Some(free) = (0..8).map(inks::part).find(|i| !used.contains(i)) { w.ink = free; }
        used.push(w.ink);
    }

    let head = match good { Some(g) => format!("{} · {}", c.thing(Thing::Good(g)), c.w(word)), None => c.w(word) };
    let list = all.iter().map(|m| (c.w(m.0), Act::Put("graph.measure".to_string(), m.0.to_string()), m.0 == word)).collect();
    big(c, at, head, word, list, graph(c, wanted, run.span, run.by_ratio))
}

/// What is drawn and all that could be, how many years of it, and the graph under them.
fn big(c: &Ctx, at: Rect, head: String, word: &'static str, list: Vec<(String, Act, bool)>, g: Graph) -> Place<Act> {
    let run = c.run;
    let spans = [(None, "span.all"), (Some(50), "span.50"), (Some(10), "span.10")];
    let el = column(4.0, vec![
        row(10.0, vec![
            term(head, TextLook::Heading, tip(word)),
            hanging("graph.measures", list),
            spring(),
            choices("graph.span", spans.iter().map(|s| (c.w(s.1), Act::Span(s.0), run.span == s.0)).collect()),
            toggle(c.w("graph.by_ratio"), run.by_ratio, Act::ByRatio(!run.by_ratio), Some(tip("graph.by_ratio"))),
            tipped(c.w("graphs.more"), Act::Show(crate::act::Side::Graphs), tip("graphs")),
            tipped(c.w("figures"), Act::Show(crate::act::Side::Figures), tip("figures")),
        ]),
        fill(El::Graph { graph: g, high: (at.h / c.st.settings.text.max(1.0) - 62.0).max(40.0), pick: Some(|d| Act::ChooseDay(Some(d))) }),
    ]);
    place(at, El::Panel { pad: 10.0, kid: Box::new(el) })
}

/// A town keeps its colour from graph to graph.
pub(crate) fn town_ink(c: &Ctx, t: TownId) -> Ink { c.board().towns.get(t).map_or(inks::navy(), |t| inks::of_key(t.key)) }

/// The same on a card, where nothing stands if nothing is known: only a column needs a dash.
pub(crate) fn since(c: &Ctx, now: Option<f64>, was: Option<f64>) -> El<Act> { if was.is_some_and(|w| w.abs() > 1e-12) { change(c, now, was) } else { El::Nothing } }

/// What moved, and by how much: an arrow, and a share of what it was.
pub(crate) fn change(c: &Ctx, now: Option<f64>, was: Option<f64>) -> El<Act> {
    match (now, was) {
        (Some(n), Some(w)) if w.abs() > 1e-12 => {
            let by = n / w - 1.0;
            let look = if by.abs() < 0.03 { TextLook::Faint } else if by > 0.0 { TextLook::Good } else { TextLook::Bad };
            El::Text { text: c.st.words.change(by, Unit::Share), look }
        }
        _ => faint("–"),
    }
}
