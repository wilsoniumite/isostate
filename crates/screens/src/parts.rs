//! The small pieces that every page is laid out with. A page says what is on it, and these
//! say how it is put.

use crate::act::Act;
use crate::figures;
use crate::inks::{self, Ink};
use base::*;
use board::Thing;
use record::Figure;
use ui::{El, ElId, Icon, LinkKind, Look, TextLook, Tip};

pub(crate) type E = El<Act>;

pub(crate) fn id(name: &str) -> ElId { key_of(name).0 }

pub(crate) fn column(gap: f32, kids: Vec<E>) -> E { El::Column { gap, kids } }
pub(crate) fn row(gap: f32, kids: Vec<E>) -> E { El::Row { gap, kids } }
pub(crate) fn fill(kid: E) -> E { El::Fill(Box::new(kid)) }
pub(crate) fn wide(wide: f32, kid: E) -> E { El::Sized { wide: Some(wide), high: None, kid: Box::new(kid) } }
pub(crate) fn high(high: f32, kid: E) -> E { El::Sized { wide: None, high: Some(high), kid: Box::new(kid) } }
pub(crate) fn panel(kid: E) -> E { El::Panel { pad: 12.0, kid: Box::new(kid) } }
pub(crate) fn scroll(name: &str, kid: E) -> E { El::Scroll { id: id(name), kid: Box::new(kid) } }
/// Pushes whatever stands beside it to the other side.
pub(crate) fn spring() -> E { fill(El::Nothing) }

pub(crate) fn text(text: impl Into<String>, look: TextLook) -> E { El::Text { text: text.into(), look } }
pub(crate) fn title(t: impl Into<String>) -> E { text(t, TextLook::Title) }
pub(crate) fn heading(t: impl Into<String>) -> E { text(t, TextLook::Heading) }
pub(crate) fn body(t: impl Into<String>) -> E { text(t, TextLook::Body) }
pub(crate) fn small(t: impl Into<String>) -> E { text(t, TextLook::Small) }
pub(crate) fn faint(t: impl Into<String>) -> E { text(t, TextLook::Faint) }

pub(crate) fn term(t: impl Into<String>, look: TextLook, tip: Tip) -> E { El::Term { text: t.into(), look, tip, act: None } }
/// A phrase with a number or a name in it. Its tooltip is headed by what stands there: the phrase alone has a gap.
pub(crate) fn spoken(t: impl Into<String>, look: TextLook, tip: Tip) -> E { let t = t.into(); term(t.clone(), look, tip.title(Arg::Name(t))) }
pub(crate) fn link(t: impl Into<String>, kind: LinkKind, act: Act) -> E { El::Link { text: t.into(), kind, act, tip: None } }
pub(crate) fn button(t: impl Into<String>, act: Act) -> E { El::Button { text: t.into(), icon: None, on: false, off: false, act, tip: None } }
pub(crate) fn tipped(t: impl Into<String>, act: Act, tip: Tip) -> E {
    El::Button { text: t.into(), icon: None, on: false, off: false, act, tip: Some(tip) }
}
/// A button that is pressed in while its thing is on.
pub(crate) fn toggle(t: impl Into<String>, on: bool, act: Act, tip: Option<Tip>) -> E {
    El::Button { text: t.into(), icon: None, on, off: false, act, tip }
}
/// One that cannot be pressed now; its tooltip says why.
pub(crate) fn off(t: impl Into<String>, tip: Tip) -> E {
    El::Button { text: t.into(), icon: None, on: false, off: true, act: Act::Nothing, tip: Some(tip) }
}
pub(crate) fn pictured(icon: Icon, t: impl Into<String>, on: bool, act: Act, tip: Option<Tip>) -> E {
    El::Button { text: t.into(), icon: Some(icon), on, off: false, act, tip }
}
pub(crate) fn mark(icon: Icon, size: f32, act: Act, tip: Tip) -> E { El::Icon { icon, size, tip: Some(tip), act: Some(act) } }

/// Something at the left and its number at the right, as on a bill.
pub(crate) fn pair(left: E, right: E) -> E { row(8.0, vec![fill(left), right]) }

/// Rows under one another on paper that is darker behind every other one.
pub(crate) fn striped(rows: Vec<E>) -> E {
    let rows = rows.into_iter().filter(|r| !matches!(r, El::Nothing)).enumerate();
    column(0.0, rows.map(|(n, kid)| El::Shade { pad: [6.0, 3.0], ink: (n % 2 == 1).then(Look::stripe), kid: Box::new(kid) }).collect())
}
/// A headline number under its name. The same ones stand in the same places on every card of a kind.
pub(crate) fn tile(name: impl Into<String>, value: impl Into<String>, look: TextLook, about: Tip) -> E {
    fill(El::Shade { pad: [8.0, 5.0], ink: Some(Look::stripe()), kid: Box::new(column(0.0, vec![term(name, TextLook::Faint, about.clone()), term(value, look, about)])) })
}
/// Something out of the ordinary, that whoever opens the card should see first.
pub(crate) fn alert(t: impl Into<String>, about: Tip) -> E { El::Shade { pad: [8.0, 5.0], ink: Some(Look::warning()), kid: Box::new(term(t, TextLook::Bad, about)) } }

/// One of several, side by side.
pub(crate) fn choices(name: &str, all: Vec<(String, Act, bool)>) -> E { El::Choices { id: id(name), choices: all, hang: false } }
/// The same in a list that hangs open when it is clicked, where there is no room for all.
pub(crate) fn hanging(name: &str, all: Vec<(String, Act, bool)>) -> E { El::Choices { id: id(name), choices: all, hang: true } }
/// A number at the right end of a column of its own, so that those under one another line up.
pub(crate) fn right(w: f32, kid: E) -> E { wide(w, row(0.0, vec![spring(), kid])) }

pub(crate) fn fold(name: &str, head: E, open_at_first: bool, kid: E) -> E {
    El::Fold { id: id(name), head: Box::new(head), open_at_first, kid: Box::new(kid) }
}

/// Parts of a whole as one bar, in their inks.
pub(crate) fn bar(parts: Vec<(f64, Ink, Option<Tip>)>, high: f32) -> E {
    let whole: f64 = parts.iter().map(|p| p.0.max(0.0)).sum();
    if whole <= 0.0 { return El::Bar { parts: vec![(1.0, inks::pale(), None)], high }; }
    El::Bar { parts: parts.into_iter().filter(|p| p.0 > 0.0).map(|(n, ink, tip)| ((n / whole) as f32, ink, tip)).collect(), high }
}
/// How far something is along, from nothing to all of it.
pub(crate) fn gauge(share: f64, ink: Ink, high: f32) -> E {
    let s = share.clamp(0.0, 1.0) as f32;
    El::Bar { parts: vec![(s, ink, None), (1.0 - s, inks::pale(), None)], high }
}

/// Rows of boxes that go on in the next line when one is full.
pub(crate) fn lines_of(gap: f32, in_a_row: usize, kids: Vec<E>) -> E {
    let mut rows = Vec::new();
    let mut kids = kids.into_iter().peekable();
    while kids.peek().is_some() { rows.push(row(gap, kids.by_ref().take(in_a_row.max(1)).collect())); }
    column(gap, rows)
}
/// The same for words of many lengths, by about how many letters fit into a line.
pub(crate) fn flowing(gap: f32, letters: usize, kids: Vec<(String, E)>) -> E {
    let mut rows: Vec<E> = Vec::new();
    let (mut line, mut used) = (Vec::new(), 0);
    for (text, kid) in kids {
        let long = text.chars().count() + 3;
        if used > 0 && used + long > letters { rows.push(row(gap, std::mem::take(&mut line))); used = 0; }
        used += long;
        line.push(kid);
    }
    if !line.is_empty() { rows.push(row(gap, line)); }
    column(gap * 0.6, rows)
}

// ---------------------------------------------------------------- tooltips

/// A tooltip in the making. What it holds is always shown in the same order: term, value,
/// line, parts, sentences, links (design page 18). `about` carries the last two: each entry
/// says by its word what it is, and `tips` reads them.
pub(crate) fn tip(term: impl Into<Word>) -> Tip { Tip { term: term.into(), value: None, figure: None, parts: Vec::new(), about: Vec::new() } }

/// What an entry of [`Tip::about`] is.
pub(crate) const TITLE: &str = "tip.is.title";
pub(crate) const SAYS: &str = "tip.is.sentence";
pub(crate) const PLACE: &str = "tip.is.place";
pub(crate) const TERM: &str = "tip.is.term";
pub(crate) const WEB: &str = "tip.is.web";

pub(crate) trait Told: Sized {
    fn number(self, n: impl Counted, of: Unit) -> Self;
    fn said(self, value: Said) -> Self;
    fn figure(self, figure: Option<Figure>) -> Self;
    fn part(self, word: impl Into<Word>, n: impl Counted, of: Unit) -> Self;
    /// In place of the word for its term: the name of a town, a works, a good.
    fn title(self, name: Arg) -> Self;
    /// One more sentence, under the one that every term has of its own.
    fn says(self, said: Said) -> Self;
    fn place(self, thing: Thing) -> Self;
    /// Another term that has a tooltip of its own.
    fn see(self, term: &'static str) -> Self;
    fn web(self, page: &Option<String>) -> Self;
}

impl Told for Tip {
    fn number(mut self, n: impl Counted, of: Unit) -> Tip { self.value = Some(Said::new("a.number").with(Arg::number(n, of))); self }
    fn said(mut self, value: Said) -> Tip { self.value = Some(value); self }
    fn figure(mut self, figure: Option<Figure>) -> Tip { self.figure = figure.map(figures::pack); self }
    fn part(mut self, word: impl Into<Word>, n: impl Counted, of: Unit) -> Tip { let (n, unit) = n.counted(of); self.parts.push((word.into(), n, unit)); self }
    fn title(mut self, name: Arg) -> Tip { self.about.push((Word::new(TITLE), Said::new("a.name").with(name))); self }
    fn says(mut self, said: Said) -> Tip { self.about.push((Word::new(SAYS), said)); self }
    fn place(mut self, thing: Thing) -> Tip {
        if let Some(arg) = crate::naming::arg_of(thing) { self.about.push((Word::new(PLACE), Said::new("a.name").with(arg))); }
        self
    }
    fn see(mut self, term: &'static str) -> Tip { self.about.push((Word::new(TERM), Said::new(term))); self }
    fn web(mut self, page: &Option<String>) -> Tip {
        if let Some(page) = page { self.about.push((Word::new(WEB), Said::new("a.name").with(Arg::Name(page.clone())))); }
        self
    }
}

/// The address of a page of Wikipedia.
pub(crate) fn wikipedia(page: &str) -> String {
    let mut out = String::from("https://en.wikipedia.org/wiki/");
    for b in page.replace(' ', "_").bytes() {
        if b.is_ascii_alphanumeric() || b"_-().,'".contains(&b) { out.push(b as char); } else { out.push_str(&format!("%{b:02X}")); }
    }
    out
}
