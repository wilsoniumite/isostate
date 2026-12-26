//! All that the pages say, written out with what each tooltip would answer: for reading the
//! words of the game through as a player meets them (`iso-run view --script "... tree NAME"`).
//!
//! With words that are marked ([`ui::Words::marked`]) each text also tells of which phrases it
//! was put together. What is scrolled away, folded in or not in view is written as well.

use crate::act::Act;
use crate::pages::{State, tips};
use std::collections::HashSet;
use std::fmt::Write;
use ui::{El, Tip};

/// Of a long list the first rows are enough, since the others say the same of other things.
const ROWS: usize = 60;
const ROWS_WITH_TIPS: usize = 5;
/// A tooltip within a tooltip within a tooltip is met on another page anyway.
const DEEP: usize = 3;

pub(crate) struct Teller<'a> { st: &'a State, out: String, rows: usize, told: HashSet<String>, quiet: bool }

pub(crate) fn told(st: &State, els: &[&El<Act>]) -> String {
    let mut t = Teller { st, out: String::new(), rows: 0, told: HashSet::new(), quiet: false };
    for el in els { t.el(el, 0, 0); }
    t.out
}

fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 32 => { let _ = write!(out, "\\u{:04x}", c as u32); }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

impl Teller<'_> {
    /// One line for one text: how deep in tooltips, which row it stands in, what it is.
    fn say(&mut self, kind: &str, text: &str, deep: usize, row: usize, tip: Option<&Tip>) {
        if text.is_empty() && tip.is_none() { return; }
        let term = tip.map_or("null".to_string(), |t| quoted(&t.term.0));
        let _ = writeln!(self.out, "{{\"deep\":{deep},\"row\":{row},\"kind\":{},\"text\":{},\"term\":{term}}}", quoted(kind), quoted(text));
        let Some(tip) = tip else { return };
        // The same term with other sentences is another tooltip.
        let what = format!("{} {}", tip.term.0, tip.about.iter().map(|(w, s)| format!("{} {}", w.0, s.word.0)).collect::<Vec<_>>().join(" "));
        if self.quiet || deep >= DEEP || !self.told.insert(what) { return; }
        let el = tips::tell(self.st, tip);
        self.el(&el, deep + 1, row);
    }

    fn all(&mut self, kids: &[El<Act>], deep: usize, row: usize) { for k in kids { self.el(k, deep, row); } }

    fn el(&mut self, el: &El<Act>, deep: usize, row: usize) {
        match el {
            El::Column { kids, .. } => self.all(kids, deep, row),
            El::Row { kids, .. } => { self.rows += 1; let row = self.rows; self.all(kids, deep, row); }
            El::Fill(kid) | El::Sized { kid, .. } | El::Panel { kid, .. } | El::Shade { kid, .. } | El::Change { kid, .. } | El::Scroll { kid, .. } => self.el(kid, deep, row),
            El::Table(t) => {
                self.rows += 1;
                let heads = self.rows;
                for h in &t.heads { self.say("head", &h.text, deep, heads, h.tip.as_ref()); }
                for (n, r) in t.rows.iter().take(ROWS).enumerate() {
                    self.rows += 1;
                    let row = self.rows;
                    let was = std::mem::replace(&mut self.quiet, n >= ROWS_WITH_TIPS);
                    self.all(&r.cells, deep, row);
                    self.quiet = was;
                }
            }
            El::Text { text, look } => self.say(&format!("text {look:?}"), text, deep, row, None),
            El::Term { text, look, tip, .. } => self.say(&format!("text {look:?}"), text, deep, row, Some(tip)),
            El::Link { text, tip, .. } => self.say("link", text, deep, row, tip.as_ref()),
            El::Button { text, tip, .. } => self.say("button", text, deep, row, tip.as_ref()),
            El::Check { text, tip, .. } => self.say("check", text, deep, row, tip.as_ref()),
            El::Icon { tip, .. } => self.say("icon", "", deep, row, tip.as_ref()),
            El::Picture { tip, .. } => self.say("picture", "", deep, row, tip.as_ref()),
            El::Bar { parts, .. } => for p in parts { self.say("bar", "", deep, row, p.2.as_ref()); },
            El::Graph { graph, .. } => {
                for l in &graph.lines { self.say("line", &l.name, deep, row, None); }
                for t in graph.ticks.iter().take(ROWS) { self.say("tick", &t.what, deep, row, None); }
            }
            El::Flows { flows, .. } => for k in flows.left.iter().chain(&flows.middle).chain(&flows.right) { self.say("flow", &k.text, deep, row, k.tip.as_ref()); },
            El::Tree(t) => for b in &t.boxes {
                self.say("box", &b.text, deep, row, b.tip.as_ref());
                self.say("under a box", &b.under, deep, row, None);
            },
            El::Input { text, hint, .. } => { self.say("typed", text, deep, row, None); self.say("hint", hint, deep, row, None); }
            El::Choices { choices, .. } => for c in choices { self.say("choice", &c.0, deep, row, None); },
            El::Fold { head, kid, .. } => { self.el(head, deep, row); self.el(kid, deep, row); }
            El::Pair { .. } | El::Slider { .. } | El::Space(_) | El::Rule | El::Nothing => {}
        }
    }
}
