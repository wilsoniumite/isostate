//! Cards: what there is to say about whatever was clicked. Each is joined from three
//! sources, in this order: what the board shows of it, what the record has kept, and what
//! the part it belongs to says for itself.
//!
//! This file lays out what a part says. `card_places` has the heads of the cards of
//! everything that stands somewhere, `card_things` those of everything else.

use super::{Ctx, card_places, card_things, good_card, pictured, tips};
use crate::act::{Act, Side};
use crate::inks;
use crate::naming::{arg_of, thing_of};
use crate::parts::*;
use base::*;
use board::{Block, Card, Fact, Thing, Value};
use ui::{El, LinkKind, TextLook};

pub(crate) fn thing(c: &Ctx, t: Thing) -> El<Act> {
    let el = match t {
        Thing::Good(g) => good_card::card(c, g),
        Thing::Recipe(r) => good_card::recipe(c, r),
        Thing::Idea(i) => super::ideas::card(c, i),
        Thing::Law(l) => super::government::law(c, l),
        Thing::Trade(_) | Thing::Want(_) | Thing::WayKind(_) | Thing::Plant(_) | Thing::Animal(_) => card_things::card(c, t),
        Thing::Firm(_) | Thing::Bank(_) | Thing::Group(_) => card_things::card(c, t),
        place => card_places::card(c, place),
    };
    // What can be changed about it stands at the foot of the panel, on one line until it is
    // opened: a long card would hide it, and an edit belongs to the card of its thing.
    let card = scroll(&format!("card {t:?}"), el);
    let tools = super::editing::tools(c, t);
    // While something is being put together, that has the larger part of the panel.
    if c.run.tool.as_ref().is_some_and(|x| x.thing == t) {
        let panel = c.st.room(c.run.graph_out).panel.h / c.st.settings.text.max(1.0);
        return column(6.0, vec![high((panel * 0.28).min(200.0), card), fill(tools)]);
    }
    column(6.0, vec![fill(card), tools])
}

/// The head of a card: its name, what kind of thing it is, and what can be done with it at
/// once: go there, pin it to the graph, read its story.
pub(crate) fn head(c: &Ctx, t: Thing, under: Vec<El<Act>>) -> El<Act> {
    let mut line = Vec::new();
    if let Some(icon) = pictured::of(c, t) { line.push(pictured::plain(icon, 36.0)); }
    line.push(fill(title(c.thing(t))));
    if c.run.place_of(t).is_some() { line.push(mark(c.icon("goto"), 18.0, Act::GoTo(t), tip("card.go"))); }
    if let Thing::Town(_) = t { line.push(mark(c.icon("pin"), 18.0, Act::Pin(t), tip("graph.pin"))); }
    let attorney = matches!(t, Thing::Bank(b) if c.board().banks.get(b).is_some_and(|b| b.door == board::Door::Notary));
    // A small market is no town, and nobody counts it as one.
    let post = matches!(t, Thing::Town(id) if c.sight.board.towns.get(id).is_some_and(|t| !t.is_town()));
    let mends = matches!(t, Thing::Project(id) if c.board().menders.binary_search(&id).is_ok());
    let kind = if mends { "kind.menders" } else if attorney { "kind.attorney" } else if post { "kind.post" } else { super::frame::kind_word(t) };
    let mut second = vec![term(c.w(kind), TextLook::Small, tip(kind))];
    second.extend(under);
    column(2.0, vec![row(8.0, line), row(8.0, second)])
}

/// What the head of a card has said already from the board. A fact is told in one place.
const TOLD: [&str; 18] = [
    "works.hands",
    "works.busy",
    "works.owners",
    "building.card.owner",
    "knowing.idea.state",
    "towns.card.town",
    "towns.card.by_kind",
    "towns.card.laid",
    "towns.card.landlords",
    "towns.card.founded",
    "towns.card.why",
    "towns.card.people",
    "fields.ground",
    "fields.harvest",
    "fields.market",
    "people.card.life",
    "banks.card.town",
    "banks.card.till",
];

/// What a part tells under one of these headings stands near the top of the card, by [`section`].
const ON_TOP: [&str; 1] = ["towns.card.who"];

/// What the part says of it under one heading.
pub(crate) fn section(c: &Ctx, t: Thing, heading: &str) -> Option<El<Act>> {
    let mut card = (*c.run.player.card(t)?).clone();
    let from = card.blocks.iter().position(|b| matches!(b, Block::Heading(w) if w.0 == heading))?;
    let to = card.blocks[from + 1..].iter().position(|b| matches!(b, Block::Heading(_))).map_or(card.blocks.len(), |n| from + 1 + n);
    card.blocks = card.blocks[from..to].to_vec();
    Some(blocks(c, &card))
}

/// What the part says of it, or a line that says it has been asked.
pub(crate) fn from_its_part(c: &Ctx, t: Thing) -> El<Act> {
    match c.run.player.card(t) {
        Some(card) => {
            let mut card = (*card).clone();
            let mut on_top = false;
            card.blocks.retain(|b| {
                if let Block::Heading(w) = b { on_top = ON_TOP.contains(&&*w.0); }
                !on_top
            });
            card.blocks.retain(|b| !matches!(b, Block::Fact(Fact { term: w, .. }) | Block::Shares { term: w, .. } | Block::Links { term: w, .. } if TOLD.contains(&&*w.0)));
            // A heading with nothing left under it goes as well.
            let empty: Vec<bool> = card.blocks.iter().enumerate().map(|(n, b)| matches!(b, Block::Heading(_)) && card.blocks.get(n + 1).is_none_or(|next| matches!(next, Block::Heading(_)))).collect();
            let mut empty = empty.into_iter();
            card.blocks.retain(|_| !empty.next().unwrap_or(false));
            blocks(c, &card)
        }
        None => faint(c.w("card.asked")),
    }
}

pub(crate) fn blocks(c: &Ctx, card: &Card) -> El<Act> {
    let mut out = Vec::new();
    for (n, b) in card.blocks.iter().enumerate() {
        out.push(match b {
            Block::Heading(w) => column(4.0, vec![El::Rule, heading(name(c, w))]),
            Block::Fact(f) => fact(c, card.of, f),
            Block::Shares { term: w, parts } => shares(c, w, parts, n),
            Block::Sum { term: w, lines, beside, unit } => sum(c, w, lines, beside.as_ref(), *unit),
            Block::Links { term: w, to } => links(c, w, to),
            Block::Story => story(c, card.of, 10),
            Block::Bars { term: w, parts } => bars(c, w, parts),
        });
    }
    column(5.0, out)
}

/// A term may be the key of a good, an idea or an answer of a law as well.
fn name(c: &Ctx, w: &Word) -> String {
    if c.st.words.has(&w.0) { return c.w(&w.0); }
    match w.0.split_once('.') { Some((family, rest)) => c.names.key(family, rest), None => crate::naming::plain(&w.0) }
}

fn fact(c: &Ctx, of: Thing, f: &Fact) -> El<Act> {
    // Its line is in the record under the name of its measure.
    let at = record_at(of);
    let figure = f.measure.as_ref().zip(at).and_then(|(m, at)| c.figure(&[&*m.0], at));
    let mut about = tip(f.term.clone()).figure(figure);
    let unit = if let Value::Number(_, u) = f.value { u } else { Unit::OfGood };
    for (w, n) in &f.parts { about = about.part(w.clone(), *n, unit); }
    let value = match &f.value {
        Value::Number(n, u) => El::Text { text: number(c, of, *n, *u), look: TextLook::Number },
        Value::Said(s) => said(c, s),
        Value::Thing(t) => thing_link(c, *t),
        Value::Unknown => term(c.w("card.unknown"), TextLook::Faint, tip("card.unknown")),
    };
    // A long sentence goes on a line of its own.
    let long = matches!(&f.value, Value::Said(s) if c.say(s).chars().count() > 34);
    let label = term(name(c, &f.term), TextLook::Body, about);
    if long { column(1.0, vec![label, value]) } else { pair(label, value) }
}

fn record_at(of: Thing) -> Option<record::At> {
    Some(match of {
        Thing::Town(t) => record::At::Town(t),
        Thing::Tract(t) => record::At::Tract(t),
        Thing::Link(l) => record::At::Link(l),
        Thing::Works(w) => record::At::Works(w),
        Thing::Group(g) => record::At::Group(g),
        Thing::Bank(b) => record::At::Bank(b),
        Thing::Bed(b) => record::At::Bed(b),
        Thing::Idea(i) => record::At::Idea(i),
        Thing::Region => record::At::Region,
        _ => return None,
    })
}

/// The good's own measure is known from the card it stands on.
fn number(c: &Ctx, of: Thing, n: f64, u: Unit) -> String {
    match (u, of) {
        (Unit::OfGood | Unit::OfGoodAYear, Thing::Good(g)) => c.names.amount(g, n),
        _ => c.num(n, u),
    }
}

/// A phrase, and a link if all it says is the name of something.
fn said(c: &Ctx, s: &Said) -> El<Act> {
    let text = c.say(s);
    match s.args.as_slice() {
        [one] if thing_of(one).is_some_and(|t| c.thing(t) == text) => thing_link(c, thing_of(one).unwrap_or(Thing::Region)),
        _ => body(text),
    }
}

/// A name that can be clicked: a place is gone to, a term opens its card.
pub(crate) fn thing_link(c: &Ctx, t: Thing) -> El<Act> {
    let about = match t {
        Thing::Good(g) => tips::good(c, g),
        Thing::Idea(i) => tips::idea(c, i),
        Thing::Town(x) => tips::town(c, x),
        Thing::Trade(x) => tip(format!("trade.{}", c.facts().trades[x].name)),
        Thing::Want(x) => tip(format!("want.{}", c.facts().wants[x].name)),
        Thing::Law(x) => tip(format!("law.{}", c.facts().laws[x].name)),
        other => match arg_of(other) { Some(a) => tip(super::frame::kind_word(other)).title(a), None => tip(super::frame::kind_word(other)) },
    };
    let place = c.run.place_of(t).is_some();
    pictured::before(c, t, 17.0, El::Link { text: c.thing(t), kind: if place { LinkKind::Place } else { LinkKind::Term }, act: Act::Choose(t), tip: Some(about) })
}

fn shares(c: &Ctx, w: &Word, parts: &[(Said, f64)], n: usize) -> El<Act> {
    let whole: f64 = parts.iter().map(|p| p.1.max(0.0)).sum();
    if whole <= 0.0 { return El::Nothing; }
    let row_of = |i: usize, p: &(Said, f64)| {
        pair(row(6.0, vec![wide(10.0, El::Bar { parts: vec![(1.0, inks::part(i), None)], high: 10.0 }), said(c, &p.0)]), small(c.num(p.1 / whole, Unit::Share)))
    };
    let mut out = vec![
        term(name(c, w), TextLook::Body, tip(w.clone())),
        bar(parts.iter().enumerate().map(|(i, p)| (p.1, inks::part(i), Some(tip("share").title(Arg::Name(c.say(&p.0))).number(p.1 / whole, Unit::Share)))).collect(), 10.0),
    ];
    out.extend(parts.iter().enumerate().take(5).map(|(i, p)| row_of(i, p)));
    if parts.len() > 5 {
        let rest = parts.iter().enumerate().skip(5).map(|(i, p)| row_of(i, p)).collect();
        out.push(fold(&format!("shares {} {n}", w.0), faint(c.say(&Said::new("and_more").with(Arg::Number((parts.len() - 5) as f64, Unit::Count)))), false, column(2.0, rest)));
    }
    column(3.0, out)
}

/// A bar for each figure, full where it is 1. What is more than that fills no more than its bar.
fn bars(c: &Ctx, w: &Word, parts: &[(Said, f64)]) -> El<Act> {
    let mut out = vec![term(name(c, w), TextLook::Body, tip(w.clone()))];
    out.extend(parts.iter().map(|(s, n)| {
        let low = *n < 0.5;
        row(8.0, vec![
            wide(130.0, said(c, s)),
            fill(gauge(*n, if low { inks::falls() } else { inks::part(2) }, 8.0)),
            wide(54.0, row(0.0, vec![spring(), El::Text { text: c.num(*n, Unit::Share), look: if low { TextLook::Bad } else { TextLook::Number } }])),
        ])
    }));
    column(3.0, out)
}

/// A sum shown as a sum, and beside it the same sum for the next best.
fn sum(c: &Ctx, w: &Word, lines: &[(Word, f64)], beside: Option<&(Said, Vec<f64>)>, unit: Unit) -> El<Act> {
    // One column alone has room for the unit as well.
    let col = if beside.is_some() { 86.0 } else { 160.0 };
    let cell = |n: f64, last: bool| wide(col, row(0.0, vec![spring(), El::Text { text: c.num(n, unit), look: if last { if n >= 0.0 { TextLook::Good } else { TextLook::Bad } } else { TextLook::Number } }]));
    let mut heads = vec![fill(term(name(c, w), TextLook::Body, tip(w.clone())))];
    if let Some((said, _)) = beside {
        heads.push(wide(col, row(0.0, vec![spring(), faint(c.w("card.here"))])));
        heads.push(wide(col, row(0.0, vec![spring(), faint(c.say(said))])));
    }
    let mut out = vec![row(4.0, heads)];
    for (i, (word, n)) in lines.iter().enumerate() {
        let last = i + 1 == lines.len() && lines.len() > 2;
        if last { out.push(El::Rule); }
        let mut kids = vec![fill(term(name(c, word), TextLook::Small, tip(word.clone()))), cell(*n, last)];
        if let Some((_, other)) = beside { kids.push(other.get(i).map_or(El::Nothing, |n| cell(*n, last))); }
        out.push(row(4.0, kids));
    }
    column(2.0, out)
}

fn links(c: &Ctx, w: &Word, to: &[(Thing, Option<Said>)]) -> El<Act> {
    if to.is_empty() { return El::Nothing; }
    let one = |(t, said): &(Thing, Option<Said>)| match said {
        Some(s) => pair(thing_link(c, *t), small(c.say(s))),
        None => thing_link(c, *t),
    };
    let mut out = vec![term(name(c, w), TextLook::Body, tip(w.clone()))];
    out.extend(to.iter().take(8).map(one));
    if to.len() > 8 { out.push(fold(&format!("links {}", w.0), faint(c.say(&Said::new("and_more").with(Arg::Number((to.len() - 8) as f64, Unit::Count)))), false, column(2.0, to.iter().skip(8).map(one).collect()))); }
    column(2.0, out)
}

/// The happenings that name it, newest first, each with its reason where one was told.
pub(crate) fn story(c: &Ctx, of: Thing, many: usize) -> El<Act> {
    let all = c.record.about(of);
    // On an earlier day only that is told which had happened by then. What came afterwards is a
    // click away, for whoever wants to know how it went on.
    let (all, later): (Vec<_>, Vec<_>) = all.into_iter().partition(|h| c.earlier().is_none() || h.day <= c.day());
    if all.is_empty() && later.is_empty() { return El::Nothing; }
    let line = |h: &board::Happening| {
        let mut kids = vec![row(8.0, vec![El::Link { text: h.day.year().to_string(), kind: LinkKind::Term, act: Act::ChooseDay(Some(h.day)), tip: Some(tip("card.to_year").said(Said::new("a.name").with(Arg::Day(h.day)))) }, fill(small(c.say(&h.said)))])];
        if let Some(b) = &h.because { kids.push(row(8.0, vec![wide(34.0, El::Nothing), fill(faint(c.say(b)))])); }
        column(1.0, kids)
    };
    let mut out = vec![El::Rule, row(8.0, vec![fill(term(c.w("card.story"), TextLook::Heading, tip("card.story"))), tipped(c.w("story.read"), Act::Show(Side::Story(of)), tip("story.read"))])];
    // A seaman who buys a hundred square metres of a field is written down as well, and forty such in a row hid
    // the flood of the same spring. They stand with the older ones, folded away.
    const TRIFLE: f32 = 0.1;
    let on_top: Vec<usize> = (0..all.len()).rev().filter(|n| all[*n].weight >= TRIFLE || all[*n].what == board::What::ByHand).take(many).collect();
    out.extend(on_top.iter().map(|n| line(all[*n])));
    if all.len() > on_top.len() {
        let rest = (0..all.len()).rev().filter(|n| !on_top.contains(n)).take(80).map(|n| line(all[n])).collect();
        out.push(fold(&format!("story {of:?}"), faint(c.say(&Said::new("and_more").with(Arg::Number((all.len() - on_top.len()) as f64, Unit::Count)))), false, column(3.0, rest)));
    }
    if !later.is_empty() {
        let rest = later.iter().take(80).map(|h| line(h)).collect();
        out.push(fold(&format!("later {of:?}"), faint(c.say(&Said::new("card.story.later").with(Arg::Number(later.len() as f64, Unit::Count)))), false, column(3.0, rest)));
    }
    column(4.0, out)
}
