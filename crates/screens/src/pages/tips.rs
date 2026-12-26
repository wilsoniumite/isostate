//! What is in a tooltip. Always in one order: the term; its value here and now; its line
//! over the years; the parts it is made of; one to three short sentences; links.
//!
//! Together they are a small encyclopedia of the game, the region and economics: a word in
//! one opens the next.

use super::{Ctx, State};
use crate::act::Act;
use crate::figures;
use crate::inks;
use crate::naming::Names;
use crate::parts::*;
use base::*;
use record::At;
use ui::{El, LinkKind, TextLook, Tip};

pub(crate) fn tell(st: &State, tip: &Tip) -> El<Act> {
    let ctx = st.game_ctx();
    let names = ctx.map_or_else(|| st.names(), |c| c.names);
    let say = |said: &Said| st.words.say(said, &names);
    let entries = |kind: &'static str| tip.about.iter().filter(move |(w, _)| w.0 == kind).map(|(_, said)| said);

    // The term, and beside it its value.
    let term_name = match entries(TITLE).next() {
        Some(said) => say(said),
        None => name_of(st, &names, &tip.term.0),
    };
    let figure = tip.figure.and_then(figures::unpack);
    let value = match (&tip.value, figure, &ctx) {
        (Some(said), _, _) => Some(say(said)),
        (None, Some(f), Some(c)) => c.value(f).map(|v| c.num(v, f.measure.unit_at(f.at, c.facts()))),
        _ => None,
    };
    // The thing itself before its name, if it is one that has a picture: a good, a trade, a law.
    let icon = Some(st.icons.find(&tip.term.0)).filter(|i| tip.term.0.contains('.') && st.icons.is_picture(*i));
    let name = match icon { Some(icon) => row(6.0, vec![El::Icon { icon, size: 24.0, tip: None, act: None }, fill(heading(term_name))]), None => heading(term_name) };
    let mut out = vec![match value {
        Some(v) => row(10.0, vec![fill(name), El::Text { text: v, look: TextLook::Number }]),
        None => name,
    }];

    // Its line, with the same thing in the whole region faint behind it.
    if let (Some(f), Some(c)) = (figure, &ctx) {
        let graph = super::timeline::small_graph(c, f);
        if graph.lines.iter().any(|l| l.points.iter().filter(|p| p.1.is_some()).count() > 1) { out.push(El::Graph { graph, high: 74.0, pick: None }); }
    }

    if !tip.parts.is_empty() {
        let whole = tip.parts.iter().all(|p| p.1 >= 0.0) && tip.parts.len() > 1 && tip.parts.iter().all(|p| p.2 == tip.parts[0].2);
        if whole { out.push(bar(tip.parts.iter().enumerate().map(|(i, p)| (p.1, inks::part(i), None)).collect(), 7.0)); }
        // Lines of a sum, with what they come to as the last: that stands under a rule.
        let adds_up = tip.parts.len() > 2 && {
            let (last, before) = (tip.parts[tip.parts.len() - 1].1, tip.parts[..tip.parts.len() - 1].iter().map(|p| p.1).sum::<f64>());
            tip.parts.iter().any(|p| p.1 < 0.0) && (last - before).abs() <= 0.005 * tip.parts.iter().map(|p| p.1.abs()).fold(0.0, f64::max)
        };
        for (i, (word, n, unit)) in tip.parts.iter().enumerate() {
            let total = adds_up && i + 1 == tip.parts.len();
            if total { out.push(El::Rule); }
            let name = name_of(st, &names, &word.0);
            let label = if st.words.has(&format!("tip.{}", word.0)) { term(name, TextLook::Small, parts_tip(word)) } else { small(name) };
            out.push(pair(label, if total { El::Text { text: st.words.alone(*n, *unit), look: if *n < 0.0 { TextLook::Bad } else { TextLook::Number } } } else { small(st.words.alone(*n, *unit)) }));
        }
    }

    // Of which day the figure is, where that is not today.
    if let Some(c) = ctx.as_ref().filter(|_| tip.value.is_some() || figure.is_some())
        && let Some(e) = c.earlier()
    {
        let of_year = figure.is_some() && e.by_year;
        out.push(faint(if of_year { e.month.year().to_string() } else { c.month(if figure.is_some() { e.month } else { e.state }) }));
    }

    let own = format!("tip.{}", tip.term.0);
    let mut sentences: Vec<String> = Vec::new();
    if st.words.has(&own) { sentences.push(st.w(&own)); }
    sentences.extend(entries(SAYS).map(&say));
    for s in sentences { out.push(body(s)); }
    // The series of our own time that shows the same, where there is one.
    // Of a country or a town, and not of one bank or one works.
    let measure = figure.filter(|f| matches!(f.at, At::Region | At::Town(_))).map(|f| f.measure).or_else(|| tip.term.0.strip_prefix("measure.").and_then(record::MeasureId::of));
    if let Some(like) = measure.and_then(|m| fred(st, m)) { out.push(small(like)); }

    // Links: other terms, places in the region, a page of Wikipedia, and the same number
    // everywhere, on the map.
    let mut links: Vec<El<Act>> = Vec::new();
    for said in entries(TERM) {
        links.push(El::Link { text: name_of(st, &names, &said.word.0), kind: LinkKind::Term, act: Act::Nothing, tip: Some(parts_tip(&said.word)) });
    }
    for said in entries(PLACE) {
        if let Some(thing) = said.args.first().and_then(crate::naming::thing_of) { links.push(link(say(said), LinkKind::Place, Act::GoTo(thing))); }
    }
    if let (Some(f), Some(c)) = (figure, &ctx)
        && let Some(chosen) = on_the_map(c, f)
    {
        links.push(pictured(st.icons.find("map"), st.w("tip.on_the_map"), false, Act::View(chosen), None));
    }
    if let (Some(f), Some(c)) = (figure, &ctx) && let Some(series) = super::lookup::series_of(c, f) {
        links.push(pictured(st.icons.find("graph"), st.w("figures.look_up"), false, Act::LookUp(series), None));
    }
    for said in entries(WEB) {
        if let Some(Arg::Name(page)) = said.args.first() { links.push(link(st.w("tip.wikipedia"), LinkKind::Web, Act::Web(wikipedia(page)))); }
    }
    if !links.is_empty() { out.push(row(10.0, links)); }
    column(6.0, out)
}

/// "Like GDP at FRED", and how ours differs. The one table of that is in `record::like`.
pub(crate) fn fred(st: &State, measure: record::MeasureId) -> Option<String> {
    let series = record::like::like(measure)?;
    let names = match series { [one] => one.to_string(), [a, b] => st.say(&Said::new("like.and").with(Arg::Name(a.to_string())).with(Arg::Name(b.to_string()))), more => more.join(", ") };
    let but = format!("like.{}", measure.measure().key);
    let said = if st.words.has(&but) { Said::new("like.but").with(Arg::Name(names)).with(Arg::Phrase(Word::from(but))) } else { Said::new("like").with(Arg::Name(names)) };
    Some(st.say(&said))
}

fn parts_tip(word: &Word) -> Tip { tip(word.clone()) }

/// The view that lays a number over the whole land, turned to what the number is about.
pub(crate) fn on_the_map(c: &Ctx, f: record::Figure) -> Option<views::Chosen> {
    let mut chosen = c.run.plain(views::view_of(f.measure)?);
    match f.at {
        At::Ware(w) | At::TownWare(_, w) | At::Between(_, _, w) => chosen.ware = Some(w),
        At::Idea(i) | At::TownIdea(_, i) => chosen.idea = Some(i),
        At::Region => return None,
        _ => {}
    }
    Some(chosen)
}

/// Terms stand in the words files, and so do the names of goods, ideas and laws.
fn name_of(st: &State, names: &Names, key: &str) -> String {
    if st.words.has(key) { return st.w(key); }
    match key.split_once('.') {
        Some((family, name)) => names.key(family, name),
        None => crate::naming::plain(key),
    }
}

/// What a thing of the catalogue is, with its page of Wikipedia.
pub(crate) fn good(c: &Ctx, id: GoodId) -> Tip {
    let g = &c.facts().goods[id];
    let figure = c.good_figure(figures::PRICE, id, c.town());
    tip(format!("good.{}", g.name)).figure(figure).web(&g.wikipedia)
}
pub(crate) fn idea(c: &Ctx, id: IdeaId) -> Tip {
    let i = &c.facts().ideas[id];
    tip(format!("idea.{}", i.name)).figure(c.figure(figures::TOWNS_THAT_KNOW, At::Idea(id))).web(&i.wikipedia)
}
pub(crate) fn town(c: &Ctx, id: TownId) -> Tip {
    let Some(t) = c.board().towns.get(id) else { return tip("name.unknown") };
    tip("term.people").title(Arg::Town(id)).number(f64::from(t.people), Unit::Count).figure(c.figure(figures::PEOPLE, At::Town(id))).says(t.why_here.clone())
}
