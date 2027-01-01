//! How did it come to this? The past of a town on one page: a line of its people, the
//! points at which it turned, and at each of them what had changed. Stella wrote the first
//! of these about a town called Garing, on 6 December 2026, and the game tells them from its
//! own record. It names a cause only where the record shows one.
//!
//! The region's own story is its chronicle, which opens by itself when 2050 is over.

use super::timeline::graph;
use super::{Ctx, cards};
use crate::act::{Act, Side};
use crate::inks;
use crate::parts::*;
use base::*;
use board::Thing;
use record::Story;
use std::sync::Arc;
use ui::{El, GraphLine, LinkKind, TextLook, Tick};

fn told(c: &Ctx, of: Thing) -> Arc<Story> {
    // The name of a thing in the debugger's words is as good a mark as any.
    let mark = key_of(&format!("{of:?}")).0;
    c.run.worked.story.get(c.number, mark, || c.so_far().story(c.sight, of))
}

pub(crate) fn of(c: &Ctx, of: Thing) -> El<Act> {
    let story = told(c, of);
    let mut out = vec![cards::head(c, of, vec![button(c.w("card.back_to"), Act::Choose(of))])];
    if story.line.iter().filter(|p| p.1.is_some()).count() > 1 {
        let mut g = graph(c, Vec::new(), None, false);
        g.from_nought = true;
        g.unit = Some(line_unit(of));
        // Its own turning points are the ticks here.
        g.ticks = story.turns.iter().map(|t| Tick { day: t.day, what: c.say(&t.said), edit: false }).collect();
        g.lines = vec![GraphLine { name: c.thing(of), points: story.line.clone(), colour: inks::navy(), dashed: false, faint: false, wide: 2.4 }];
        out.push(El::Graph { graph: g, high: 170.0, pick: Some(|d| Act::ChooseDay(Some(d))) });
    }
    if story.turns.is_empty() { out.push(small(c.w("story.none"))); }
    out.extend(turns(c, &story));
    column(10.0, out)
}

/// What the record draws as the line of each kind of thing is counted in this.
fn line_unit(of: Thing) -> Unit {
    match of {
        Thing::Good(_) => Unit::OfGoodAYear,
        Thing::Firm(_) | Thing::Group(_) => Unit::PoundsAYear,
        Thing::Bank(_) => Unit::Pounds,
        Thing::Link(_) | Thing::Bed(_) => Unit::Tonnes,
        Thing::Tract(_) | Thing::Site(_) => Unit::PoundsAHectare,
        _ => Unit::Count,
    }
}

fn turns(c: &Ctx, story: &Story) -> Vec<El<Act>> {
    story
        .turns
        .iter()
        .map(|t| {
            let mut kids = vec![body(c.say(&t.said))];
            if t.because.is_empty() {
                // It says that it does not know, and does not guess.
                kids.push(term(c.w("story.not_known"), TextLook::Faint, tip("story.not_known")));
            } else {
                kids.extend(t.because.iter().map(|b| reason(c, b)));
            }
            row(10.0, vec![
                wide(40.0, El::Link { text: t.day.year().to_string(), kind: LinkKind::Term, act: Act::ChooseDay(Some(t.day)), tip: Some(tip("card.to_year")) }),
                fill(column(2.0, kids)),
            ])
        })
        .collect()
}

/// A reason, and beside it whatever it names, to go on from there.
fn reason(c: &Ctx, b: &Said) -> El<Act> {
    let mut kids = vec![fill(small(c.say(b)))];
    if let Some(t) = b.args.iter().filter_map(crate::naming::thing_of).next() { kids.push(cards::thing_link(c, t)); }
    row(8.0, kids)
}

// ---------------------------------------------------------------- the chronicle

/// The first year beside the last, one graph, the great events, and the player's edits
/// among them. What belongs on it the record decides.
pub(crate) fn chronicle(c: &Ctx) -> El<Act> {
    let told_of = c.run.worked.chronicle.get(c.number, 0, || c.so_far().chronicle());
    let Some(all) = &*told_of else { return column(8.0, vec![heading(c.w("chronicle")), small(c.w("chronicle.not_yet"))]) };
    // The first years are told by their months.
    let name = |d: Day| if all.to - all.from < 2 * calendar::DAYS_IN_YEAR { c.month(d) } else { d.year().to_string() };
    let years = Said::new("chronicle.years").with(Arg::Name(name(all.from))).with(Arg::Name(name(all.to)));
    let mut out = vec![
        title(c.run.game.name.clone()),
        row(8.0, vec![fill(small(c.say(&years))), tipped(c.w("maps.picture"), Act::PicturePage, tip("chronicle.picture")), tipped(c.w("chronicle.sheet"), Act::PictureSheet, tip("chronicle.sheet"))]),
    ];

    // Then and now, side by side.
    let col = 84.0;
    let right = |el: El<Act>| wide(col, row(0.0, vec![spring(), el]));
    out.push(row(6.0, vec![fill(El::Nothing), right(faint(name(all.from))), right(faint(name(all.to)))]));
    for b in &all.beside {
        let unit = b.measure.unit_at(b.at, c.facts());
        // Beside one another these want fuller names than each has on a page of its own.
        let word = match (b.measure.measure().key, b.at) {
            ("people", _) => Word::new("term.people_in_towns"),
            ("all_people", _) => Word::new("term.all_people"),
            ("group_share", record::At::Living(..)) => Word::new("chronicle.off_the_land"),
            _ => b.measure.measure().word(),
        };
        // The mean of a year of something that is counted one by one.
        let whole = |v: f32| if unit == Unit::Count { f64::from(v).round() } else { f64::from(v) };
        let show = |v: Option<f32>| v.map_or_else(|| "–".to_string(), |v| c.st.words.short(whole(v), unit));
        let about = tip(word.clone()).figure(Some(b.figure()));
        let about = match b.last { Some(v) => about.number(whole(v), unit), None => about };
        out.push(row(6.0, vec![fill(term(c.w(&word.0), TextLook::Body, about)), right(small(show(b.first))), right(El::Text { text: show(b.last), look: TextLook::Number })]));
    }

    let mut g = graph(c, Vec::new(), None, false);
    g.unit = Some(Unit::Count);
    g.lines = vec![GraphLine { name: c.w("measure.all_people"), points: all.line.clone(), colour: inks::navy(), dashed: false, faint: false, wide: 2.4 }];
    out.push(El::Graph { graph: g, high: 150.0, pick: Some(|d| Act::ChooseDay(Some(d))) });
    out.push(row(6.0, vec![tipped(c.w("making"), Act::Show(Side::Making(None)), tip("making")), tipped(c.w("graphs"), Act::Show(Side::Graphs), tip("graphs")), tipped(c.w("figures"), Act::Show(Side::Figures), tip("figures")), button(c.w("page.news"), Act::Open(crate::Page::News))]));

    out.push(El::Rule);
    let mut decade = i32::MIN;
    for i in &all.items {
        let d = i.day.year().div_euclid(10) * 10;
        if d != decade { decade = d; out.push(faint(c.say(&Said::new("chronicle.decade").with(Arg::Year(d))))); }
        // What the player did stands in its own ink among the rest.
        let by_hand = i.what == board::What::ByHand;
        let about = tip(format!("news.kind.{}", super::news::kind(i.what))).says(i.earned.clone());
        let what = El::Term { text: c.say(&i.head), look: if by_hand { TextLook::Good } else { TextLook::Body }, tip: about, act: i.to.map(Act::GoTo) };
        out.push(row(10.0, vec![wide(40.0, El::Link { text: i.day.year().to_string(), kind: LinkKind::Term, act: Act::ChooseDay(Some(i.day)), tip: Some(tip("card.to_year")) }), fill(what)]));
    }
    // The region's own turning points, with what the record shows behind them.
    let story = told(c, Thing::Region);
    if !story.turns.is_empty() {
        out.push(El::Rule);
        out.push(heading(c.w("chronicle.turns")));
        out.extend(turns(c, &story));
    }
    column(7.0, out)
}
