//! The country in figures: a place to look any line up. Shelves of lines on the left with a box to search them; on the right
//! one large graph with its title, what it counts in, whose books it stands in, what it says today and a year ago. A second
//! and a third line can be laid over it, one can be divided by another, and what is shown can be written into a sheet.
//!
//! What lines there are and how they are turned stands in `views::figures`. What is chosen here is kept in `State::puts`, by
//! names that begin with "figures.".

use super::Ctx;
use crate::act::Act;
use crate::figures::Points;
use crate::inks;
use crate::naming::snake;
use crate::parts::*;
use base::*;
use board::Thing;
use record::{Figure, Scale};
use ui::{El, GraphLine, RightScale, TextLook};
use views::figures::{self as shelf, SHELVES, Series, Turned};

/// So many lines lie on one graph at the most.
const LINES: usize = 3;
/// A panel narrower than this shows the shelves or the graph, and not both.
const BOTH: f32 = 600.0;
/// A graph lower than this says nothing.
const LEAST_HIGH: f32 = 170.0;
/// So many lines are found at once.
const FOUND: usize = 40;

/// A line this many times as high as another has a scale of its own, though both count in pounds.
const APART: f32 = 10.0;

/// What is chosen on the page.
struct Chosen { lines: Vec<Series>, by: Option<Series>, how: Turned, over_a_year: bool, town: Option<TownId> }

/// One line as it is drawn.
struct Shown { name: String, unit: Unit, points: Points, beside: Option<Points>, own_town: bool }

fn chosen(c: &Ctx) -> Chosen {
    let wares = c.facts().wares.len();
    let read = |text: &str| Series::read(text, wares);
    let mut lines: Vec<Series> = read(c.st.put("figures.first")).or_else(|| Series::of("output_steady")).into_iter().collect();
    for s in c.st.put("figures.over").split(',').filter_map(read) { if !lines.contains(&s) && lines.len() < LINES { lines.push(s); } }
    let town = c.st.put("figures.where").parse().ok().map(TownId).filter(|t| c.board().towns.get(*t).is_some());
    let how = match c.st.put("figures.how") {
        "change" => Turned::Change,
        "from" => Turned::From(year(c)),
        _ => Turned::AsItIs,
    };
    // In the first months of a country no twelve of them are over, and the page opens with what there is: a graph without a line says nothing to anybody.
    let has_a_year = |s: Series| shelf::over_a_year(&c.drawn(s.at(town).0, c.run.span), 12).iter().any(|p| p.1.is_some());
    let over_a_year = match c.st.put("figures.over_a_year") { "yes" => true, "no" => false, _ => lines.iter().any(|s| shelf::has_seasons(*s) && has_a_year(*s)) };
    Chosen { lines, over_a_year, by: read(c.st.put("figures.by")), how, town }
}

/// The year that has 100, as it was typed; the first one that is known where nothing sensible was.
fn year(c: &Ctx) -> i32 {
    let first = c.record.first().unwrap_or(Day::FIRST).year();
    c.st.typed("figures.year").trim().parse().ok().filter(|y| (first..=c.day().year()).contains(y)).unwrap_or(first)
}

fn name_of(c: &Ctx, s: Series) -> String {
    // Two lines that have one word on their maps are told apart here.
    let own = format!("figures.name.{}", s.about().key);
    let word = if c.st.words.has(&own) { c.w(&own) } else { c.w(&s.about().word().0) };
    match s.ware { Some(w) => format!("{} · {word}", c.arg(Arg::Ware(w))), None => word }
}

/// "a year" and "in a hundred": what the numbers of a line count in.
fn unit_in_words(c: &Ctx, s: Series, how: Turned, unit: Unit) -> String {
    match how {
        Turned::Change => return c.w("figures.unit.change"),
        Turned::From(y) => return c.say(&Said::new("figures.unit.from").with(Arg::Year(y))),
        Turned::AsItIs => {}
    }
    let own = format!("figures.unit.of.{}", s.about().key);
    let word = format!("figures.unit.{}", snake(&format!("{unit:?}")));
    if c.st.words.has(&own) { c.w(&own) } else if c.st.words.has(&word) { c.w(&word) } else { String::new() }
}

fn shown(c: &Ctx, all: &Chosen) -> Vec<Shown> {
    let by = all.by.map(|s| (s, s.at(all.town).0));
    all.lines.iter().map(|s| {
        let (figure, own_town) = s.at(all.town);
        let unit = figure.measure.unit_at(figure.at, c.facts());
        // Only the first line is divided: what is laid over it stays what it is.
        let by = by.filter(|_| *s == all.lines[0]);
        let of = |line: &dyn Fn(Figure) -> Option<std::sync::Arc<Points>>| -> Option<Points> {
            let points = line(figure)?;
            let points = match by { Some((_, f)) => shelf::divided(&points, &*line(f)?), None => (*points).clone() };
            Some(shelf::turned(&if all.over_a_year { shelf::over_a_year(&points, 12) } else { points }, all.how))
        };
        let name = match by { Some((d, _)) => c.say(&Said::new("figures.beside").with(Arg::Name(name_of(c, *s))).with(Arg::Name(name_of(c, d)))), None => name_of(c, *s) };
        let unit = match (all.how, by) {
            (Turned::Change, _) => Unit::Share,
            (Turned::From(_), _) => Unit::OfGood,
            (_, Some((_, f))) => shelf::unit_of_divided(unit, f.measure.unit_at(f.at, c.facts())),
            _ => unit,
        };
        Shown { name, unit, points: of(&|f| Some(c.drawn(f, c.run.span))).unwrap_or_default(), beside: of(&|f| c.drawn_beside(f, c.run.span)), own_town }
    }).collect()
}

/// Three inks that are far apart also for eyes that see red and green alike.
fn ink(n: usize) -> inks::Ink { inks::part([0, 4, 2][n % 3]) }

pub(crate) fn page(c: &Ctx) -> El<Act> {
    let k = c.st.settings.text.max(1.0);
    let room = c.st.room(c.run.graph_out).panel;
    let (wide_pt, high_pt) = (room.w / k - 24.0, room.h / k - 24.0);
    let all = chosen(c);
    let both = wide_pt >= BOTH;
    let open = c.st.put("figures.shelves") == "open";
    if both {
        return row(14.0, vec![wide((wide_pt * 0.29).clamp(190.0, 270.0), shelves(c, &all)), fill(graph(c, &all, high_pt, None))]);
    }
    let turn = tipped(c.w(if open { "figures.to_graph" } else { "figures.to_shelves" }), Act::Put("figures.shelves".to_string(), if open { "" } else { "open" }.to_string()), tip("figures"));
    if open { column(8.0, vec![turn, fill(shelves(c, &all))]) } else { graph(c, &all, high_pt, Some(turn)) }
}

// ---------------------------------------------------------------- the shelves

fn shelves(c: &Ctx, all: &Chosen) -> El<Act> {
    let find = c.st.typed("figures.find").to_string();
    let words: Vec<String> = find.to_lowercase().split_whitespace().map(str::to_string).collect();
    let mut out = Vec::new();
    if words.is_empty() {
        out.push(front(c));
        for s in SHELVES {
            let lines = s.lines.iter().filter_map(|l| Series::of(l.0)).map(|x| entry(c, all, x)).collect();
            let here = all.lines.first().is_some_and(|f| s.lines.iter().any(|l| l.0 == f.about().key));
            out.push(fold(&format!("figures.shelf.{}", s.key), body(c.w(&format!("figures.shelf.{}", s.key))), here, column(3.0, lines)));
        }
    } else {
        let hits = |text: &str| { let text = text.to_lowercase(); words.iter().all(|w| text.contains(w)) };
        let mut found: Vec<Series> = SHELVES.iter().flat_map(|s| s.lines).filter_map(|l| Series::of(l.0)).filter(|s| {
            // By its own name, by what it is called elsewhere, or by the number of the series that is like it.
            let also = format!("figures.also.{}", s.about().key);
            hits(&name_of(c, *s)) || (c.st.words.has(&also) && hits(&c.w(&also))) || record::like::like(s.measure).is_some_and(|l| l.iter().any(|x| hits(x)))
        }).collect();
        for (g, _) in c.facts().goods.iter().filter(|(g, _)| hits(&c.thing(Thing::Good(*g)))) { found.extend(shelf::of_good(c.sight, g)); }
        let more = found.len() > FOUND;
        found.truncate(FOUND);
        if found.is_empty() { out.push(small(c.w("figures.not_found"))); }
        out.extend(found.into_iter().map(|s| entry(c, all, s)));
        if more { out.push(faint(c.w("figures.more_found"))); }
    }
    column(8.0, vec![
        El::Input { id: id("figures.find"), text: find, hint: c.w("figures.find"), act: |t| Act::Typed("figures.find".to_string(), t) },
        fill(scroll("figures.shelves", column(5.0, out))),
        faint(c.w("figures.disclaimer")),
    ])
}

/// What a century is asked for, before anything else: the land taken in, what is known put to use, what is built, and people drawn from the fields. Each as it
/// is, and in the first year; a click shows its line.
const FRONT: [(&str, Option<&str>); 7] = [
    ("land_farmed_share", None), ("ideas_used", Some("ideas_anywhere")), ("investment_share", None), ("land_people_share", None), ("land_hours_share", None), ("feeds", None), ("works_share", None),
];

fn front(c: &Ctx) -> El<Act> {
    let begun = c.record.first();
    // As wide as four figures and a sign want it, and wider in the one row that says "93 of 148": then its short name gives way and no other.
    let end = |text: String, look: TextLook| right(c.st.ruler.wide(&text, look).ceil().max(44.0), El::Text { text, look });
    let mut out = vec![row(6.0, vec![
        fill(term(c.w("figures.front"), TextLook::Heading, tip("figures.front"))),
        end(begun.map_or_else(String::new, |d| d.year().to_string()), TextLook::Faint),
        end(c.day().year().to_string(), TextLook::Faint),
    ])];
    let all = c.run.worked.front.get(c.number, 0, || {
        let so_far = c.so_far();
        FRONT.iter().filter_map(|(key, of)| {
            let figure = Series::of(key)?.at(None).0;
            Some((so_far.beside(figure), of.and_then(record::MeasureId::of).map(|measure| so_far.beside(Figure { measure, at: figure.at }))))
        }).collect()
    });
    for ((s, of), (figure, out_of)) in FRONT.iter().filter_map(|(key, of)| Some((Series::of(key)?, of))).zip(all.iter()) {
        let unit = figure.measure.unit_at(figure.at, c.facts());
        let count = |v: f32| Arg::Number(f64::from(v).round(), Unit::Count);
        let shown = |v: Option<f32>, all: Option<f32>| match (v, of) {
            (None, _) => "–".to_string(),
            // Of how many that are known.
            (Some(v), Some(_)) => c.say(&Said::new("figures.front.of").with(count(v)).with(count(all.unwrap_or(0.0)))),
            (Some(v), None) => c.st.words.short(f64::from(v), unit),
        };
        let about = tip(s.about().word()).title(Arg::Name(name_of(c, s))).figure(Some(figure.figure()));
        // Headed by the number beside it, which is of a year, and not by the month.
        let about = match figure.last { Some(v) => about.number(if of.is_some() { f64::from(v).round() } else { f64::from(v) }, unit), None => about };
        out.push(row(6.0, vec![
            fill(El::Term { text: name_of(c, s), look: TextLook::Small, tip: about, act: Some(Act::Put("figures.first".to_string(), s.write())) }),
            end(shown(figure.first, out_of.and_then(|o| o.first)), TextLook::Small),
            end(shown(figure.last, out_of.and_then(|o| o.last)), TextLook::Number),
        ]));
    }
    out.push(El::Rule);
    column(3.0, out)
}

/// A line of the shelf: its name shows it alone, the plus lays it over what is shown, and the last divides by it.
fn entry(c: &Ctx, all: &Chosen, s: Series) -> El<Act> {
    let first = all.lines.first() == Some(&s);
    let laid = all.lines.contains(&s) && !first;
    let (figure, _) = s.at(all.town);
    let about = tip(s.about().word()).title(Arg::Name(name_of(c, s))).figure(Some(figure));
    let mut over: Vec<Series> = all.lines[1.min(all.lines.len())..].to_vec();
    if laid { over.retain(|x| *x != s); } else { over.push(s); }
    let over = over.iter().map(Series::write).collect::<Vec<_>>().join(",");
    let small_act = |text: &str, on: bool, act: Act, word: &'static str| El::Term { text: text.to_string(), look: if on { TextLook::Body } else { TextLook::Faint }, tip: tip(word), act: Some(act) };
    let divides = all.by == Some(s);
    row(6.0, vec![
        fill(El::Term { text: name_of(c, s), look: if first { TextLook::Heading } else { TextLook::Small }, tip: about, act: Some(Act::Put("figures.first".to_string(), s.write())) }),
        // Only three lie on one graph, and none on itself.
        if first || (!laid && all.lines.len() >= LINES) { wide(12.0, El::Nothing) } else { wide(12.0, small_act(if laid { "−" } else { "+" }, laid, Act::Put("figures.over".to_string(), over), if laid { "figures.take_off" } else { "figures.lay_over" })) },
        if first { wide(12.0, El::Nothing) } else { wide(12.0, small_act("÷", divides, Act::Put("figures.by".to_string(), if divides { String::new() } else { s.write() }), if divides { "figures.not_by" } else { "figures.by" })) },
    ])
}

// ---------------------------------------------------------------- the graph

fn graph(c: &Ctx, all: &Chosen, high_pt: f32, turn: Option<El<Act>>) -> El<Act> {
    let Some(first) = all.lines.first().copied() else { return El::Nothing };
    let lines = shown(c, all);
    let put = |what: &str, to: String| Act::Put(what.to_string(), to);

    // The title, and of what country or town.
    let mut towns: Vec<(TownId, u32)> = c.board().towns_alive().map(|(t, l)| (t, l.people)).collect();
    towns.sort_by_key(|t| std::cmp::Reverse(t.1));
    let mut places = vec![(c.w("name.region"), put("figures.where", String::new()), all.town.is_none())];
    places.extend(towns.into_iter().map(|(t, _)| (c.thing(Thing::Town(t)), put("figures.where", t.0.to_string()), all.town == Some(t))));
    let about = tip(first.about().word()).figure(Some(first.at(all.town).0));
    // In a narrow panel the title has a row of its own.
    let narrow = turn.is_some();
    let places = hanging("figures.where", places);
    let mut head = match turn {
        Some(turn) => vec![row(8.0, vec![places, spring(), turn]), term(lines[0].name.clone(), TextLook::Heading, about)],
        None => vec![row(8.0, vec![fill(term(lines[0].name.clone(), TextLook::Title, about)), places])],
    };
    let whose = c.w(&format!("figures.from.{}", first.from()));
    let unit = unit_in_words(c, first, all.how, lines[0].unit);
    let said = [unit, whose].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" · ");
    let said = match all.town { Some(_) if !lines[0].own_town => format!("{said} · {}", c.w("figures.whole_only")), _ => said };
    // The number of the series that is like it, as a word; how ours differs stands in the tooltip of the title.
    let like = record::like::like(first.measure).filter(|_| all.by.is_none()).map(|l| c.say(&Said::new("like.short").with(Arg::Name(l.join(", ")))));
    head.push(faint([Some(said), like].into_iter().flatten().collect::<Vec<_>>().join(" · ")));

    // What each says last, and beside a year before.
    // Of the whole month that is on show, as every card and tooltip has it.
    let month = Day::of_month_count(c.day().month_count() + 1) - 1;
    let last = |s: &Shown| shelf::last(&s.points, month);
    let by_years = c.record.drawn_by_years(c.run.span.zip(c.record.last()).map(|(y, to)| to - y * calendar::DAYS_IN_YEAR));
    let mut used = 78.0;
    for (n, s) in lines.iter().enumerate() {
        // A long line ends with the mean of twelve months, and not with its last one.
        let of_year = by_years && all.lines[n].about().months != record::Sum::Last;
        // And that of the last one that is over.
        let month = |day: Day| c.month(if day.is_month_end() || !(of_year || all.over_a_year) { day } else { Day::of_month_count(day.month_count()) - 1 });
        let (value, when, change) = match last(s) {
            Some((day, v, change)) => (c.num(f64::from(v), s.unit), if of_year { c.say(&Said::new("figures.twelve_months").with(Arg::Name(month(day)))) } else { month(day) }, change),
            None => ("–".to_string(), String::new(), None),
        };
        let change = change.filter(|_| all.how != Turned::Change).map(|by| c.say(&Said::new("figures.on_a_year").with(Arg::Name(c.st.words.change(f64::from(by), Unit::Share)))));
        let mut kids = vec![wide(14.0, El::Bar { parts: vec![(1.0, ink(n), None)], high: 4.0 })];
        if n > 0 { kids.push(term(s.name.clone(), TextLook::Small, tip(all.lines[n].about().word()).title(Arg::Name(s.name.clone())).figure(Some(all.lines[n].at(all.town).0)))); }
        kids.push(El::Text { text: value, look: if n == 0 { TextLook::Number } else { TextLook::Body } });
        kids.push(faint([when, change.unwrap_or_default()].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" · ")));
        if n > 0 {
            kids.push(spring());
            let rest = all.lines[1..].iter().filter(|x| **x != all.lines[n]).map(Series::write).collect::<Vec<_>>().join(",");
            kids.push(mark(c.icon("close"), 12.0, put("figures.over", rest), tip("figures.take_off")));
        } else if all.by.is_some() {
            kids.push(spring());
            kids.push(mark(c.icon("close"), 12.0, put("figures.by", String::new()), tip("figures.not_by")));
        }
        used += if n == 0 { 26.0 } else { 20.0 };
        head.push(row(8.0, kids));
    }

    // How much of it, and how it is shown.
    let spans = [(None, "span.all"), (Some(50), "span.50"), (Some(10), "span.10")];
    head.push(row(8.0, vec![
        choices("figures.span", spans.iter().map(|s| (c.w(s.1), Act::Span(s.0), c.run.span == s.0)).collect()),
        spring(),
        toggle(c.w("graph.by_ratio"), c.run.by_ratio, Act::ByRatio(!c.run.by_ratio), Some(tip("graph.by_ratio"))),
    ]));
    let hows = [("", "figures.as_it_is", all.how == Turned::AsItIs), ("change", "figures.change", all.how == Turned::Change), ("from", "figures.from_a_year", matches!(all.how, Turned::From(_)))];
    let mut turns = vec![choices("figures.how", hows.iter().map(|h| (c.w(h.1), put("figures.how", h.0.to_string()), h.2)).collect())];
    if let Turned::From(y) = all.how { turns.push(wide(58.0, El::Input { id: id("figures.year"), text: c.st.typed("figures.year").to_string(), hint: y.to_string(), act: |t| Act::Typed("figures.year".to_string(), t) })); }
    turns.push(spring());
    turns.push(toggle(c.w("figures.over_a_year"), all.over_a_year, put("figures.over_a_year", if all.over_a_year { "no" } else { "yes" }.to_string()), Some(tip("figures.over_a_year"))));
    head.push(row(8.0, turns));
    used += 64.0;

    // Lines that count in the same share a scale, where one can be seen beside the other; the rest have scales of their own at the right.
    let mut g = super::timeline::graph(c, Vec::new(), c.run.span, c.run.by_ratio);
    let mut scales: Vec<(Unit, f32)> = Vec::new();
    let sides = |n: usize| all.how == Turned::Change || (all.how == Turned::AsItIs && all.lines[n].about().scale == Scale::Sides);
    for (n, s) in lines.iter().enumerate() {
        // Pounds of a head beside pounds of the whole country would lie flat on the floor.
        let most = s.points.iter().filter_map(|p| p.1).fold(0.0f32, |m, v| m.max(v.abs()));
        let scale = scales.iter().position(|(u, m)| *u == s.unit && most.max(*m) < APART * most.min(*m)).unwrap_or_else(|| { scales.push((s.unit, most)); scales.len() - 1 });
        let from_nought = !g.by_ratio && !sides(n) && !matches!(all.how, Turned::From(_));
        if scale == 0 { g.unit = Some(s.unit); if n == 0 { g.from_nought = from_nought; } } else if scale > g.right.len() { g.right.push(RightScale { unit: s.unit, from_nought }); }
        g.lines.push(GraphLine { name: s.name.clone(), points: s.points.clone(), colour: ink(n), dashed: false, faint: false, wide: if n == 0 { 2.2 } else { 1.8 } });
        g.stands_on.push(scale);
        if let Some(other) = &s.beside {
            g.lines.push(GraphLine { name: String::new(), points: other.clone(), colour: ink(n), dashed: true, faint: false, wide: 1.4 });
            g.stands_on.push(scale);
        }
    }
    g.bands = c.run.worked.hard.get(c.number, 0, || shelf::hard_times(c.record)).to_vec();
    // The names stand above, and the graph has the room.
    if g.right.is_empty() { for l in &mut g.lines { l.name = String::new(); } }

    let said = c.st.put("figures.said");
    used += if said.is_empty() { 34.0 } else { 52.0 };
    let mut out = head;
    // Where large letters leave no room for it the page scrolls.
    let left = high_pt - 30.0 - used;
    let scrolls = narrow || left < LEAST_HIGH;
    let drawn = El::Graph { graph: g, high: left.max(LEAST_HIGH), pick: Some(|d| Act::ChooseDay(Some(d))) };
    out.push(if scrolls { drawn } else { fill(drawn) });
    out.push(row(8.0, vec![
        wide(14.0, El::Bar { parts: vec![(1.0, inks::faint(inks::grey(), 0.35), None)], high: 10.0 }),
        term(c.w("figures.hard_times"), TextLook::Faint, tip("figures.hard_times")),
        spring(),
        tipped(c.w("figures.write"), Act::WriteFigures, tip("figures.write")),
    ]));
    if !said.is_empty() { out.push(faint(said.to_string())); }
    if scrolls { scroll("figures.page", column(6.0, out)) } else { column(6.0, out) }
}

// ---------------------------------------------------------------- from elsewhere

/// By what name a figure of a tooltip is looked up here, with its town behind it: "price:12@3". None for a works, a field or a family, which are no lines of the country.
pub(crate) fn series_of(c: &Ctx, f: Figure) -> Option<String> {
    use record::At;
    let ware = match f.at { At::Ware(w) | At::TownWare(_, w) => Some(w), At::Region | At::Town(_) => None, _ => return None };
    let s = Series { measure: f.measure, ware };
    let on_a_shelf = SHELVES.iter().flat_map(|x| x.lines).any(|l| l.0 == s.about().key) || (ware.is_some() && shelf::OF_GOODS.contains(&s.about().key));
    let town = match f.at { At::Town(t) | At::TownWare(t, _) => format!("@{}", t.0), _ => String::new() };
    (on_a_shelf && Series::read(&s.write(), c.facts().wares.len()).is_some() && c.run.side != Some(crate::act::Side::Figures)).then(|| s.write() + &town)
}

/// What is on the graph as a sheet, and what to call it.
pub(crate) fn sheet(c: &Ctx) -> (String, String) {
    let all = chosen(c);
    let from = c.run.span.map(|y| c.record.last().unwrap_or(c.day()) - y * calendar::DAYS_IN_YEAR);
    let lines = shown(c, &all);
    let place = all.town.map_or_else(|| c.w("name.region"), |t| c.thing(Thing::Town(t)));
    let names: Vec<String> = lines.iter().zip(&all.lines).map(|(s, x)| {
        let unit = unit_in_words(c, *x, all.how, s.unit);
        let place = if s.own_town || all.town.is_none() { place.clone() } else { c.w("name.region") };
        if unit.is_empty() { format!("{} ({place})", s.name) } else { format!("{} ({place}; {unit})", s.name) }
    }).collect();
    let points: Vec<Points> = lines.iter().map(|s| s.points.iter().filter(|p| from.is_none_or(|f| p.0 >= f)).copied().collect()).collect();
    let title = lines.iter().map(|s| s.name.clone()).collect::<Vec<_>>().join(", ");
    (format!("{} {} {title} {place}", c.run.game.name, c.day().year()), shelf::sheet(&names, &points))
}
